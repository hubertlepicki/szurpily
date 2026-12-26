use crate::{
    architecture::{BuildingKind, compute_foundation_seat},
    coordinates::{MapPoint, WorldPoint, world_to_map},
    hillfort::HillfortPlan,
    props::{MicroPropPlan, PropKind, walkable_surface_y},
    settlement::SettlementPlan,
    terrain::TerrainSampler,
};

/// Extra meters kept above the rendered terrain triangle, deck, or water plane.
pub const FLY_GROUND_CLEARANCE_M: f32 = 1.25;
/// Explicit Walk/Swim → Free-Fly lift. Digit presets do not use this.
pub const FLY_TAKEOFF_LIFT_M: f32 = 10.0;
pub const FLY_MAX_ALTITUDE_M: f32 = 320.0;
pub const FLY_HORIZONTAL_LIMIT_M: f32 = 2048.0;
/// Core terrain mesh is 1024 m / 256 quads.
pub const CORE_MESH_CELL_M: f32 = 4.0;
/// Outer horizon mesh is 4096 m / 128 quads.
pub const OUTER_MESH_CELL_M: f32 = 32.0;
/// Gatehouse beam soffit above local ground, matching the spawned lintel.
const GATE_LINTEL_BOTTOM_M: f32 = 4.1;
const GATE_LINTEL_TOP_M: f32 = 6.4;

#[derive(Debug, Clone, Copy)]
pub struct ObbCollider {
    pub center: MapPoint,
    pub half_w: f32,
    pub half_d: f32,
    pub cos_yaw: f32,
    pub sin_yaw: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct WallCollider {
    pub a: MapPoint,
    pub b: MapPoint,
    pub half_thickness: f32,
}

/// Finite-height solid used only by free-fly. Ground-walk ignores these.
#[derive(Debug, Clone, Copy)]
pub struct FlyBox {
    pub obb: ObbCollider,
    pub bottom_y: f32,
    pub top_y: f32,
}

/// Pure-Rust obstacle map. Ground-walk and NPCs use the 2D `obbs`/`walls`.
/// Free-fly uses `fly_boxes`, which add roof, rampart, palisade, and gate-lintel heights.
#[derive(Debug, Clone)]
pub struct WorldColliders {
    pub obbs: Vec<ObbCollider>,
    pub walls: Vec<WallCollider>,
    pub fly_boxes: Vec<FlyBox>,
}

impl WorldColliders {
    pub fn build(
        sampler: &TerrainSampler,
        settlement: &SettlementPlan,
        hillfort: &HillfortPlan,
        micro: &MicroPropPlan,
    ) -> Self {
        let mut obbs = Vec::with_capacity(settlement.buildings.len() + 24);
        let mut walls = Vec::with_capacity(settlement.yards.len() * 5 + 80);
        let mut fly_boxes = Vec::with_capacity(settlement.buildings.len() + 80);

        // 1. Settlement buildings & market stalls
        for b in &settlement.buildings {
            let spec = b.kind.spec();
            // Market stalls have open fronts/eaves; keep solid counter/post core slightly inset
            let inset = if b.kind == BuildingKind::MarketStall {
                0.20
            } else {
                0.0
            };
            // Outpost watchtowers are spawned axis-aligned in spawn_watchtower_beacon
            let (cos_yaw, sin_yaw) = if b.kind == BuildingKind::Watchtower {
                (1.0, 0.0)
            } else {
                (b.yaw_rad.cos(), b.yaw_rad.sin())
            };
            let obb = ObbCollider {
                center: b.center,
                half_w: (spec.width_m * 0.5 - inset).max(0.5),
                half_d: (spec.depth_m * 0.5 - inset).max(0.5),
                cos_yaw,
                sin_yaw,
            };
            obbs.push(obb);
            let seat = compute_foundation_seat(sampler, b.center, spec, b.yaw_rad);
            fly_boxes.push(FlyBox {
                obb,
                bottom_y: seat.min_ground_y - 1.5,
                top_y: seat.floor_y + spec.ridge_height_m,
            });
        }

        // 2. Hillfort majdan garrison halls & central watchtower
        let hall_spec = BuildingKind::GarrisonHall.spec();
        for h in &hillfort.majdan_halls {
            let obb = ObbCollider {
                center: h.center,
                half_w: hall_spec.width_m * 0.5,
                half_d: hall_spec.depth_m * 0.5,
                cos_yaw: h.yaw_rad.cos(),
                sin_yaw: h.yaw_rad.sin(),
            };
            obbs.push(obb);
            let seat = compute_foundation_seat(sampler, h.center, hall_spec, h.yaw_rad);
            fly_boxes.push(FlyBox {
                obb,
                bottom_y: seat.min_ground_y - 1.5,
                top_y: seat.floor_y + hall_spec.ridge_height_m,
            });
        }
        let tower = ObbCollider {
            center: hillfort.majdan_watchtower,
            half_w: 2.0,
            half_d: 2.0,
            cos_yaw: 1.0,
            sin_yaw: 0.0,
        };
        obbs.push(tower);
        let tower_gy = sampler.world_y(hillfort.majdan_watchtower);
        fly_boxes.push(FlyBox {
            obb: tower,
            bottom_y: tower_gy - 1.5,
            top_y: tower_gy + BuildingKind::Watchtower.spec().ridge_height_m,
        });

        // 3. Flanking bastion towers of all gatehouses (leaving the central gate passage open!)
        let all_gates = hillfort
            .gates
            .iter()
            .chain(std::iter::once(&settlement.site12_rampart.gate));
        for gate in all_gates {
            let half_pass = gate.passage_width_m * 0.5;
            let tower_w = 2.8_f32;
            let c = gate.yaw_rad.cos();
            let s = gate.yaw_rad.sin();
            for side in [-1.0_f32, 1.0] {
                let lx = side * (half_pass + tower_w * 0.5);
                // Matches Bevy Quat::from_rotation_y(yaw): world_x = lx*c, world_z = -lx*s => north = +lx*s
                let tower_center = MapPoint::new(
                    gate.center.east_m + lx * c,
                    gate.center.north_m + lx * s,
                );
                let obb = ObbCollider {
                    center: tower_center,
                    half_w: tower_w * 0.5 + 0.15,
                    half_d: gate.tower_depth_m * 0.5 + 0.15,
                    cos_yaw: c,
                    sin_yaw: s,
                };
                obbs.push(obb);
                let height = if side < 0.0 {
                    gate.left_height_m
                } else {
                    gate.right_height_m
                };
                let gy = sampler.world_y(tower_center);
                fly_boxes.push(FlyBox {
                    obb,
                    bottom_y: gy - 2.0,
                    top_y: gy + height + 3.2,
                });
            }
            let gy = sampler.world_y(gate.center);
            fly_boxes.push(FlyBox {
                obb: ObbCollider {
                    center: gate.center,
                    half_w: half_pass,
                    half_d: gate.tower_depth_m * 0.5,
                    cos_yaw: c,
                    sin_yaw: s,
                },
                bottom_y: gy + GATE_LINTEL_BOTTOM_M,
                top_y: gy + GATE_LINTEL_TOP_M,
            });
        }

        // 4. Parked wooden carts (including wheel rims and pull-shaft footprint) & solid yard props
        for p in &micro.props {
            if p.kind == PropKind::WoodenCart {
                let obb = ObbCollider {
                    center: p.point,
                    half_w: 1.65,
                    half_d: 0.85,
                    cos_yaw: p.yaw_rad.cos(),
                    sin_yaw: p.yaw_rad.sin(),
                };
                obbs.push(obb);
                let gy = sampler.world_y(p.point);
                fly_boxes.push(FlyBox {
                    obb,
                    bottom_y: gy - 0.4,
                    top_y: gy + 1.7,
                });
            }
        }
        for yard in &settlement.yards {
            if let Some(hay) = yard.haystack {
                let obb = ObbCollider {
                    center: hay,
                    half_w: 1.25,
                    half_d: 1.25,
                    cos_yaw: 1.0,
                    sin_yaw: 0.0,
                };
                obbs.push(obb);
                let gy = sampler.world_y(hay);
                fly_boxes.push(FlyBox {
                    obb,
                    bottom_y: gy - 0.3,
                    top_y: gy + 2.4,
                });
            }
            if let Some((wp, yaw)) = yard.woodpile {
                obbs.push(ObbCollider {
                    center: wp,
                    half_w: 1.15,
                    half_d: 0.70,
                    cos_yaw: yaw.cos(),
                    sin_yaw: yaw.sin(),
                });
            }
        }
        for hive in &settlement.beehives {
            obbs.push(ObbCollider {
                center: hive.center,
                half_w: 0.38,
                half_d: 0.38,
                cos_yaw: 1.0,
                sin_yaw: 0.0,
            });
        }

        // 4b. Przekop oak trestle bridge side handrails (prevent walking sideways off the bridge)
        {
            let a = hillfort.bridge_south;
            let b = hillfort.bridge_north;
            let de = b.east_m - a.east_m;
            let dn = b.north_m - a.north_m;
            let len = de.hypot(dn).max(1e-4);
            let pe = -dn / len;
            let pn = de / len;
            let rail_off = hillfort.bridge_width_m * 0.5 - 0.12;
            for side in [-1.0_f32, 1.0] {
                walls.push(WallCollider {
                    a: MapPoint::new(a.east_m + pe * rail_off * side, a.north_m + pn * rail_off * side),
                    b: MapPoint::new(b.east_m + pe * rail_off * side, b.north_m + pn * rail_off * side),
                    half_thickness: 0.14,
                });
            }
        }

        // 5. Fenced homestead yards & Noble Zagroda palisade (leaving open gate gaps matching spawn_yard!)
        for yard in &settlement.yards {
            let n = yard.corners.len();
            let half_thick = if yard.is_palisade { 0.35 } else { 0.18 };
            for i in 0..n {
                let a = yard.corners[i];
                let b = yard.corners[(i + 1) % n];
                let len = a.distance_to(b);
                if len < 2.0 {
                    continue;
                }
                let is_gate_edge = i == yard.gate_side % n;
                if yard.is_palisade && is_gate_edge && len > 6.5 {
                    let gate_half = 1.85 / len;
                    let g0 = lerp_pt(a, b, (0.5 - gate_half).clamp(0.1, 0.45));
                    let g1 = lerp_pt(a, b, (0.5 + gate_half).clamp(0.55, 0.9));
                    walls.push(WallCollider { a, b: g0, half_thickness: half_thick });
                    walls.push(WallCollider { a: g1, b, half_thickness: half_thick });
                    push_wall_fly(&mut fly_boxes, sampler, a, g0, half_thick, 2.6);
                    push_wall_fly(&mut fly_boxes, sampler, g1, b, half_thick, 2.6);
                    let cap = sampler.world_y(g0).max(sampler.world_y(g1));
                    push_span_box(&mut fly_boxes, g0, g1, half_thick, cap + 2.85, cap + 3.7);
                } else if !yard.is_palisade && is_gate_edge && len > 5.2 {
                    let gate_half = 1.55 / len;
                    let g0 = lerp_pt(a, b, (0.5 - gate_half).clamp(0.12, 0.44));
                    let g1 = lerp_pt(a, b, (0.5 + gate_half).clamp(0.56, 0.88));
                    walls.push(WallCollider { a, b: g0, half_thickness: half_thick });
                    walls.push(WallCollider { a: g1, b, half_thickness: half_thick });
                    push_wall_fly(&mut fly_boxes, sampler, a, g0, half_thick, 1.35);
                    push_wall_fly(&mut fly_boxes, sampler, g1, b, half_thick, 1.35);
                } else {
                    walls.push(WallCollider { a, b, half_thickness: half_thick });
                    let height = if yard.is_palisade { 2.6 } else { 1.35 };
                    push_wall_fly(&mut fly_boxes, sampler, a, b, half_thick, height);
                }
            }
        }

        // 6. Eastern shore palisade
        for pair in hillfort.eastern_shore_palisade.windows(2) {
            walls.push(WallCollider {
                a: pair[0],
                b: pair[1],
                half_thickness: 0.65,
            });
            push_wall_fly(&mut fly_boxes, sampler, pair[0], pair[1], 0.65, 3.2);
        }

        // 7. Góra Zamkowa lower & upper ramparts + Site 12 Czajewszczyzna rampart
        for span in hillfort
            .lower_spans
            .iter()
            .chain(hillfort.upper_spans.iter())
            .chain(settlement.site12_rampart.spans.iter())
        {
            walls.push(WallCollider {
                a: span.a,
                b: span.b,
                half_thickness: span.thickness_m * 0.5 + 0.25,
            });
            push_wall_fly(
                &mut fly_boxes,
                sampler,
                span.a,
                span.b,
                span.thickness_m * 0.5 + 0.25,
                span.base_height_m + span.crown_extra_m + 2.7,
            );
        }

        Self {
            obbs,
            walls,
            fly_boxes,
        }
    }

    pub fn is_blocked(&self, pt: MapPoint, radius_m: f32) -> bool {
        for obb in &self.obbs {
            if obb_penetration(pt, obb, radius_m).is_some() {
                return true;
            }
        }
        for wall in &self.walls {
            if wall_penetration(pt, wall, radius_m).is_some() {
                return true;
            }
        }
        false
    }

    /// Resolves horizontal movement from `from` to `desired` for a circle of `radius_m`,
    /// sliding smoothly along fences, palisades, ramparts, market stalls, and building walls.
    pub fn resolve_movement(&self, from: MapPoint, desired: MapPoint, radius_m: f32) -> MapPoint {
        let step_dist = from.distance_to(desired);
        let substeps = ((step_dist / 0.25).ceil() as usize).clamp(1, 16);
        let step_e = (desired.east_m - from.east_m) / substeps as f32;
        let step_n = (desired.north_m - from.north_m) / substeps as f32;
        let mut cur = from;

        for _ in 0..substeps {
            let mut next = MapPoint::new(cur.east_m + step_e, cur.north_m + step_n);
            for _iter in 0..4 {
                let mut pushed = false;
                for obb in &self.obbs {
                    if let Some((pe, pn)) = obb_penetration(next, obb, radius_m) {
                        next.east_m += pe;
                        next.north_m += pn;
                        pushed = true;
                    }
                }
                for wall in &self.walls {
                    if let Some((pe, pn)) = wall_penetration(next, wall, radius_m) {
                        next.east_m += pe;
                        next.north_m += pn;
                        pushed = true;
                    }
                }
                if !pushed {
                    break;
                }
            }
            if !self.is_blocked(next, radius_m * 0.90) {
                cur = next;
            }
        }
        cur
    }

    /// Slides a point that is inside a ground collider out to the nearest free side.
    /// Used when leaving free-fly over a roof so the walk snap does not drop into the interior.
    pub fn eject_to_walkable(&self, mut pt: MapPoint, radius_m: f32) -> MapPoint {
        for _ in 0..10 {
            if !self.is_blocked(pt, radius_m) {
                break;
            }
            let mut pushed = false;
            for obb in &self.obbs {
                if let Some((pe, pn)) = obb_penetration(pt, obb, radius_m) {
                    pt.east_m += pe;
                    pt.north_m += pn;
                    pushed = true;
                }
            }
            for wall in &self.walls {
                if let Some((pe, pn)) = wall_penetration(pt, wall, radius_m) {
                    pt.east_m += pe;
                    pt.north_m += pn;
                    pushed = true;
                }
            }
            if !pushed {
                break;
            }
        }
        pt
    }

    /// Resolves a 3D free-fly segment. Roofs, ramparts, palisades, and gate lintels are solid
    /// only between their `bottom_y` and `top_y`. Movement is subdivided so a sprint step cannot
    /// tunnel a thin wall.
    pub fn resolve_fly_movement(
        &self,
        sampler: &TerrainSampler,
        old_world: WorldPoint,
        desired_world: WorldPoint,
        radius_m: f32,
    ) -> WorldPoint {
        let old_map = world_to_map(old_world);
        let desired_map = world_to_map(desired_world);
        let end_e = desired_map.east_m.clamp(-FLY_HORIZONTAL_LIMIT_M, FLY_HORIZONTAL_LIMIT_M);
        let end_n = desired_map.north_m.clamp(-FLY_HORIZONTAL_LIMIT_M, FLY_HORIZONTAL_LIMIT_M);
        let end_y = desired_world.y.clamp(-20.0, FLY_MAX_ALTITUDE_M);
        let start_e = old_map.east_m.clamp(-FLY_HORIZONTAL_LIMIT_M, FLY_HORIZONTAL_LIMIT_M);
        let start_n = old_map.north_m.clamp(-FLY_HORIZONTAL_LIMIT_M, FLY_HORIZONTAL_LIMIT_M);
        let dist = (end_e - start_e)
            .hypot(end_n - start_n)
            .hypot(end_y - old_world.y);
        let substeps = ((dist / 0.22).ceil() as usize).clamp(1, 64);
        let mut cur_e = start_e;
        let mut cur_n = start_n;
        let mut cur_y = old_world.y.clamp(-20.0, FLY_MAX_ALTITUDE_M);

        for step in 1..=substeps {
            let t = step as f32 / substeps as f32;
            let mut next_e = start_e + (end_e - start_e) * t;
            let mut next_n = start_n + (end_n - start_n) * t;
            let mut next_y = old_world.y + (end_y - old_world.y) * t;
            for _ in 0..5 {
                let floor = flight_floor_y(sampler, MapPoint::new(next_e, next_n));
                if next_y < floor {
                    next_y = floor;
                }
                if next_y > FLY_MAX_ALTITUDE_M {
                    next_y = FLY_MAX_ALTITUDE_M;
                }
                let mut pushed = false;
                for solid in &self.fly_boxes {
                    let pt = MapPoint::new(next_e, next_n);
                    if obb_penetration(pt, &solid.obb, radius_m).is_none() {
                        continue;
                    }
                    let low = solid.bottom_y - radius_m;
                    let high = solid.top_y + radius_m;
                    if cur_y <= low + 0.04 && next_y > low {
                        next_y = low;
                    } else if cur_y >= high - 0.04 && next_y < high {
                        next_y = high;
                    } else if next_y > low
                        && next_y < high
                        && let Some((pe, pn)) = obb_penetration(pt, &solid.obb, radius_m)
                    {
                        next_e += pe;
                        next_n += pn;
                        pushed = true;
                    }
                }
                if !pushed {
                    break;
                }
            }
            next_e = next_e.clamp(-FLY_HORIZONTAL_LIMIT_M, FLY_HORIZONTAL_LIMIT_M);
            next_n = next_n.clamp(-FLY_HORIZONTAL_LIMIT_M, FLY_HORIZONTAL_LIMIT_M);
            let floor = flight_floor_y(sampler, MapPoint::new(next_e, next_n));
            if next_y < floor {
                next_y = floor;
            }
            let crossed = self.crossed_fly_wall(
                WorldPoint::new(cur_e, cur_y, -cur_n),
                WorldPoint::new(next_e, next_y, -next_n),
                radius_m,
            );
            if !crossed && !self.fly_blocked(sampler, next_e, next_n, next_y, radius_m) {
                cur_e = next_e;
                cur_n = next_n;
                cur_y = next_y;
            }
        }
        WorldPoint::new(cur_e, cur_y, -cur_n)
    }

    fn crossed_fly_wall(&self, from: WorldPoint, to: WorldPoint, radius_m: f32) -> bool {
        let a = world_to_map(from);
        let b = world_to_map(to);
        let y0 = from.y;
        let y1 = to.y;
        for solid in &self.fly_boxes {
            let z0 = obb_local_z(a, &solid.obb);
            let z1 = obb_local_z(b, &solid.obb);
            if z0 * z1 >= 0.0 {
                continue;
            }
            let t = z0.abs() / (z0.abs() + z1.abs());
            let y_cross = y0 + (y1 - y0) * t;
            let low = solid.bottom_y - radius_m;
            let high = solid.top_y + radius_m;
            if y_cross < low || y_cross > high {
                continue;
            }
            let cross = MapPoint::new(
                a.east_m + (b.east_m - a.east_m) * t,
                a.north_m + (b.north_m - a.north_m) * t,
            );
            if obb_local_x(cross, &solid.obb).abs() <= solid.obb.half_w + radius_m {
                return true;
            }
        }
        false
    }

    fn fly_blocked(&self, sampler: &TerrainSampler, east: f32, north: f32, y: f32, radius_m: f32) -> bool {
        if y < flight_floor_y(sampler, MapPoint::new(east, north)) - 0.02 {
            return true;
        }
        let pt = MapPoint::new(east, north);
        for solid in &self.fly_boxes {
            if y >= solid.top_y + radius_m - 0.02 || y <= solid.bottom_y - radius_m + 0.02 {
                continue;
            }
            if obb_penetration(pt, &solid.obb, radius_m * 0.92).is_some() {
                return true;
            }
        }
        false
    }
}

fn push_wall_fly(
    fly_boxes: &mut Vec<FlyBox>,
    sampler: &TerrainSampler,
    a: MapPoint,
    b: MapPoint,
    half_thickness: f32,
    height_m: f32,
) {
    let de = b.east_m - a.east_m;
    let dn = b.north_m - a.north_m;
    let len = de.hypot(dn);
    if len < 0.4 {
        return;
    }
    let mid = MapPoint::new((a.east_m + b.east_m) * 0.5, (a.north_m + b.north_m) * 0.5);
    let gy_lo = sampler
        .world_y(a)
        .min(sampler.world_y(b))
        .min(sampler.world_y(mid));
    let gy_hi = sampler
        .world_y(a)
        .max(sampler.world_y(b))
        .max(sampler.world_y(mid));
    push_span_box(
        fly_boxes,
        a,
        b,
        half_thickness,
        gy_lo - 1.5,
        gy_hi + height_m,
    );
}

fn push_span_box(
    fly_boxes: &mut Vec<FlyBox>,
    a: MapPoint,
    b: MapPoint,
    half_thickness: f32,
    bottom_y: f32,
    top_y: f32,
) {
    let de = b.east_m - a.east_m;
    let dn = b.north_m - a.north_m;
    let len = de.hypot(dn);
    if len < 0.4 || top_y <= bottom_y {
        return;
    }
    fly_boxes.push(FlyBox {
        obb: ObbCollider {
            center: MapPoint::new((a.east_m + b.east_m) * 0.5, (a.north_m + b.north_m) * 0.5),
            half_w: len * 0.5,
            half_d: half_thickness,
            cos_yaw: de / len,
            sin_yaw: dn / len,
        },
        bottom_y,
        top_y,
    });
}

/// Highest rendered terrain-triangle corner under `point`, using the 4 m core or 32 m outer grid.
pub fn rendered_mesh_support_y(sampler: &TerrainSampler, point: MapPoint) -> f32 {
    let (cell, half) = if point.east_m.abs().max(point.north_m.abs()) >= 512.0 {
        (OUTER_MESH_CELL_M, FLY_HORIZONTAL_LIMIT_M)
    } else {
        (CORE_MESH_CELL_M, 512.0)
    };
    let col = ((point.east_m + half) / cell).floor();
    let row = ((half - point.north_m) / cell).floor();
    let mut support = f32::MIN;
    for dc in [0.0_f32, 1.0] {
        for dr in [0.0_f32, 1.0] {
            let east = (-half + (col + dc) * cell).clamp(-half, half);
            let north = (half - (row + dr) * cell).clamp(-half, half);
            support = support.max(sampler.world_y(MapPoint::new(east, north)));
        }
    }
    support
}

pub fn mesh_cell_m(point: MapPoint) -> f32 {
    if point.east_m.abs().max(point.north_m.abs()) >= 512.0 {
        OUTER_MESH_CELL_M
    } else {
        CORE_MESH_CELL_M
    }
}

/// Lowest legal free-fly altitude at `point`: above the rendered triangle, deck, and water.
pub fn flight_floor_y(sampler: &TerrainSampler, point: MapPoint) -> f32 {
    let mut floor = rendered_mesh_support_y(sampler, point).max(walkable_surface_y(sampler, point));
    if let Some(water) = sampler.rendered_water_surface_world_y(point) {
        floor = floor.max(water);
    }
    floor + FLY_GROUND_CLEARANCE_M
}

fn lerp_pt(a: MapPoint, b: MapPoint, t: f32) -> MapPoint {
    MapPoint::new(
        a.east_m + (b.east_m - a.east_m) * t,
        a.north_m + (b.north_m - a.north_m) * t,
    )
}

fn obb_local_x(pt: MapPoint, obb: &ObbCollider) -> f32 {
    let dx = pt.east_m - obb.center.east_m;
    let dz = -(pt.north_m - obb.center.north_m);
    dx * obb.cos_yaw - dz * obb.sin_yaw
}

fn obb_local_z(pt: MapPoint, obb: &ObbCollider) -> f32 {
    let dx = pt.east_m - obb.center.east_m;
    let dz = -(pt.north_m - obb.center.north_m);
    dx * obb.sin_yaw + dz * obb.cos_yaw
}

fn obb_penetration(pt: MapPoint, obb: &ObbCollider, radius_m: f32) -> Option<(f32, f32)> {
    // Convert offset to OBB local (lx, lz) where world x = east, world z = -north
    let dx = pt.east_m - obb.center.east_m;
    let dz = -(pt.north_m - obb.center.north_m);
    let lx = dx * obb.cos_yaw - dz * obb.sin_yaw;
    let lz = dx * obb.sin_yaw + dz * obb.cos_yaw;

    let clamped_x = lx.clamp(-obb.half_w, obb.half_w);
    let clamped_z = lz.clamp(-obb.half_d, obb.half_d);
    let ox = lx - clamped_x;
    let oz = lz - clamped_z;
    let dist_sq = ox * ox + oz * oz;

    let (push_lx, push_lz) = if dist_sq > 1e-8 {
        let dist = dist_sq.sqrt();
        if dist >= radius_m {
            return None;
        }
        let pen = radius_m - dist;
        (ox / dist * pen, oz / dist * pen)
    } else {
        // Point is deep inside OBB: push out along nearest face
        let pen_x = (obb.half_w - lx.abs()) + radius_m;
        let pen_z = (obb.half_d - lz.abs()) + radius_m;
        if pen_x < pen_z {
            (if lx >= 0.0 { pen_x } else { -pen_x }, 0.0)
        } else {
            (0.0, if lz >= 0.0 { pen_z } else { -pen_z })
        }
    };

    // Rotate local push back to world (east, north = -z)
    let wx = push_lx * obb.cos_yaw + push_lz * obb.sin_yaw;
    let wz = -push_lx * obb.sin_yaw + push_lz * obb.cos_yaw;
    Some((wx, -wz))
}

fn wall_penetration(pt: MapPoint, wall: &WallCollider, radius_m: f32) -> Option<(f32, f32)> {
    let ab_e = wall.b.east_m - wall.a.east_m;
    let ab_n = wall.b.north_m - wall.a.north_m;
    let len_sq = (ab_e * ab_e + ab_n * ab_n).max(1e-6);
    let t = (((pt.east_m - wall.a.east_m) * ab_e + (pt.north_m - wall.a.north_m) * ab_n) / len_sq)
        .clamp(0.0, 1.0);
    let closest = MapPoint::new(wall.a.east_m + ab_e * t, wall.a.north_m + ab_n * t);
    let de = pt.east_m - closest.east_m;
    let dn = pt.north_m - closest.north_m;
    let dist_sq = de * de + dn * dn;
    let min_dist = wall.half_thickness + radius_m;
    if dist_sq >= min_dist * min_dist {
        return None;
    }
    if dist_sq > 1e-8 {
        let dist = dist_sq.sqrt();
        let pen = min_dist - dist;
        Some((de / dist * pen, dn / dist * pen))
    } else {
        // Exactly on segment centerline: push perpendicular to wall
        let len = len_sq.sqrt();
        Some((-ab_n / len * min_dist, ab_e / len * min_dist))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        coordinates::landmarks,
        hillfort::plan_hillfort,
        props::plan_micro_props,
        settlement::plan_settlement,
        terrain::TerrainSampler,
    };
    use std::path::PathBuf;

    fn load_world() -> (TerrainSampler, SettlementPlan, HillfortPlan, WorldColliders) {
        let gis = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        let sampler = TerrainSampler::load_from_gis_dir(gis).unwrap();
        let settlement = plan_settlement(&sampler);
        let hillfort = plan_hillfort();
        let micro = plan_micro_props(&sampler, &settlement);
        let colliders = WorldColliders::build(&sampler, &settlement, &hillfort, &micro);
        (sampler, settlement, hillfort, colliders)
    }

    #[test]
    fn blocks_walking_through_buildings_stalls_fences_palisades_and_ramparts_while_allowing_gates() {
        let (_sampler, settlement, _hillfort, colliders) = load_world();

        // 1. Cannot walk into a log house interior
        let house = settlement
            .buildings
            .iter()
            .find(|b| b.id == "pod-house-01")
            .unwrap();
        let outside = MapPoint::new(house.center.east_m - 6.0, house.center.north_m);
        let resolved = colliders.resolve_movement(outside, house.center, 0.42);
        assert!(
            resolved.distance_to(house.center) >= 2.8,
            "player walked inside building {} -> {resolved:?}",
            house.id
        );

        // 2. Cannot walk through a market stall
        let stall = settlement
            .buildings
            .iter()
            .find(|b| b.id == "mkt-stall-01")
            .unwrap();
        let stall_out = MapPoint::new(stall.center.east_m + 4.0, stall.center.north_m);
        let stall_res = colliders.resolve_movement(stall_out, stall.center, 0.42);
        assert!(
            stall_res.distance_to(stall.center) >= 1.1,
            "player walked through market stall {} -> {stall_res:?}",
            stall.id
        );

        // 3. Noble Zagroda palisade blocks wall crossing, but gate_side=0 middle is open!
        let noble = settlement
            .yards
            .iter()
            .find(|y| y.id == "noble-zagroda-palisade")
            .unwrap();
        let gate_mid = lerp_pt(noble.corners[0], noble.corners[1], 0.5);
        assert!(
            !colliders.is_blocked(gate_mid, 0.42),
            "Noble Zagroda gateway at {gate_mid:?} should be walkable"
        );
        let closed_wall_mid = lerp_pt(noble.corners[1], noble.corners[2], 0.5);
        assert!(
            colliders.is_blocked(closed_wall_mid, 0.42),
            "Noble Zagroda closed palisade wall at {closed_wall_mid:?} must block player"
        );

        // 4. Lower South Gate passage on Góra Zamkowa is open, while adjacent rampart blocks
        let marks = landmarks();
        assert!(
            !colliders.is_blocked(marks.lower_south_gate, 0.42),
            "Lower South Gate passage should be open"
        );

        // 5. Default market road spawn point is completely unobstructed with generous cart clearance
        let spawn = crate::props::default_market_spawn_preset(&_sampler).eye_map;
        assert!(
            !colliders.is_blocked(spawn, 1.2),
            "default Targowisko road spawn ({spawn:?}) must have >1.2 m clearance from all stalls & carts"
        );

        // 6. Sprinting at low FPS (0.68 m single-frame jump) cannot tunnel through a thin homestead fence
        let pod_yard = settlement
            .yards
            .iter()
            .find(|y| y.id == "pod-yard-01")
            .unwrap();
        let fence_a = pod_yard.corners[0];
        let fence_b = pod_yard.corners[1];
        let mid = lerp_pt(fence_a, fence_b, 0.5);
        let de = fence_b.east_m - fence_a.east_m;
        let dn = fence_b.north_m - fence_a.north_m;
        let len = de.hypot(dn).max(1e-4);
        let nx = -dn / len;
        let nn = de / len;
        let before = MapPoint::new(mid.east_m + nx * 0.62, mid.north_m + nn * 0.62);
        let sprint_past = MapPoint::new(before.east_m - nx * 0.72, before.north_m - nn * 0.72);
        let resolved_fence = colliders.resolve_movement(before, sprint_past, 0.42);
        let signed_after = (resolved_fence.east_m - mid.east_m) * nx
            + (resolved_fence.north_m - mid.north_m) * nn;
        assert!(
            signed_after > 0.50,
            "sprinting player tunneled through homestead fence (signed side={signed_after:.2}m)"
        );
    }

    fn world_at(point: MapPoint, y: f32) -> WorldPoint {
        crate::coordinates::map_height_to_world(point, y)
    }

    #[test]
    fn takeoff_lifts_about_ten_meters_from_ground_and_water_but_stops_under_a_lintel() {
        let (sampler, _settlement, hillfort, colliders) = load_world();
        let radius = 0.42;
        let spawn = crate::props::default_market_spawn_preset(&sampler).eye_map;
        let ground = sampler.world_y(spawn);
        let start = world_at(spawn, ground + 1.72);
        let lifted = colliders.resolve_fly_movement(
            &sampler,
            start,
            world_at(spawn, start.y + FLY_TAKEOFF_LIFT_M),
            radius,
        );
        assert!(
            (lifted.y - (start.y + FLY_TAKEOFF_LIFT_M)).abs() < 0.15,
            "dry takeoff y {} expected {}",
            lifted.y,
            start.y + FLY_TAKEOFF_LIFT_M
        );
        assert!(lifted.y >= flight_floor_y(&sampler, spawn) - 0.02);

        let lake = crate::coordinates::lakes()
            .iter()
            .find(|lake| lake.id == "szurpily_czarne")
            .unwrap()
            .seed;
        let water = sampler
            .rendered_water_surface_world_y(lake)
            .expect("lake seed should be on rendered water");
        let wet = world_at(lake, water + 0.65);
        let wet_lift = colliders.resolve_fly_movement(
            &sampler,
            wet,
            world_at(lake, wet.y + FLY_TAKEOFF_LIFT_M),
            radius,
        );
        assert!((wet_lift.y - (wet.y + FLY_TAKEOFF_LIFT_M)).abs() < 0.2);
        assert!(wet_lift.y >= water + FLY_GROUND_CLEARANCE_M - 0.02);

        let gate = hillfort
            .gates
            .iter()
            .find(|gate| gate.id == "lower-south-gate")
            .unwrap();
        let gate_ground = sampler.world_y(gate.center);
        let under = world_at(gate.center, gate_ground + 1.72);
        let blocked = colliders.resolve_fly_movement(
            &sampler,
            under,
            world_at(gate.center, under.y + FLY_TAKEOFF_LIFT_M),
            radius,
        );
        let soffit = gate_ground + 4.1;
        assert!(
            blocked.y < under.y + 8.0 && blocked.y <= soffit - radius + 0.08,
            "takeoff under lintel rose to {} (soffit {soffit})",
            blocked.y
        );
        assert!(blocked.y > under.y + 1.0);

        let noble = _settlement
            .yards
            .iter()
            .find(|yard| yard.id == "noble-zagroda-palisade")
            .unwrap();
        let g0 = lerp_pt(noble.corners[0], noble.corners[1], 0.42);
        let g1 = lerp_pt(noble.corners[0], noble.corners[1], 0.58);
        let gap = lerp_pt(g0, g1, 0.5);
        let cap = sampler.world_y(g0).max(sampler.world_y(g1));
        let yard_under = world_at(gap, cap + 1.5);
        let yard_up = colliders.resolve_fly_movement(
            &sampler,
            yard_under,
            world_at(gap, yard_under.y + FLY_TAKEOFF_LIFT_M),
            radius,
        );
        assert!(
            yard_up.y <= cap + 2.85 - radius + 0.12,
            "yard lintel takeoff rose to {} (cap {cap})",
            yard_up.y
        );
    }

    #[test]
    fn descent_rests_on_terrain_slope_water_deck_and_roof_without_entering_them() {
        let (sampler, settlement, hillfort, colliders) = load_world();
        let radius = 0.42;
        let drop_to = |point: MapPoint, from_y: f32| {
            colliders.resolve_fly_movement(
                &sampler,
                world_at(point, from_y),
                world_at(point, -30.0),
                radius,
            )
        };

        let spawn = crate::props::default_market_spawn_preset(&sampler).eye_map;
        let landed = drop_to(spawn, 40.0);
        let spawn_floor = flight_floor_y(&sampler, spawn);
        assert!(landed.y + 0.05 >= spawn_floor);
        assert!(
            landed.y < spawn_floor + 2.0,
            "market landing {} floor {spawn_floor}",
            landed.y
        );

        let steep = crate::coordinates::landmarks().summit;
        let steep_land = drop_to(steep, 80.0);
        let support = rendered_mesh_support_y(&sampler, steep);
        assert!(support + 0.01 >= sampler.world_y(steep));
        assert!(steep_land.y + 0.05 >= support + FLY_GROUND_CLEARANCE_M);

        let lake = crate::coordinates::lakes()
            .iter()
            .find(|lake| lake.id == "kluczysko")
            .unwrap()
            .seed;
        let water = sampler.rendered_water_surface_world_y(lake).unwrap();
        let wet = drop_to(lake, 50.0);
        assert!(wet.y + 0.05 >= water + FLY_GROUND_CLEARANCE_M);

        let bridge = MapPoint::new(
            (hillfort.bridge_south.east_m + hillfort.bridge_north.east_m) * 0.5,
            (hillfort.bridge_south.north_m + hillfort.bridge_north.north_m) * 0.5,
        );
        let deck = crate::props::walkable_surface_y(&sampler, bridge);
        let on_deck = drop_to(bridge, 40.0);
        assert!(
            on_deck.y + 0.08 >= deck + FLY_GROUND_CLEARANCE_M,
            "bridge landing {} deck {deck}",
            on_deck.y
        );

        let house = settlement
            .buildings
            .iter()
            .find(|b| b.id == "pod-house-01")
            .unwrap();
        let roof = crate::architecture::compute_foundation_seat(
            &sampler,
            house.center,
            house.kind.spec(),
            house.yaw_rad,
        )
            .floor_y
            + house.kind.spec().ridge_height_m;
        let on_roof = drop_to(house.center, roof + 12.0);
        assert!(
            on_roof.y + 0.08 >= roof + radius,
            "descended into roof: {} ridge {roof}",
            on_roof.y
        );
        assert!(on_roof.y > sampler.world_y(house.center) + 3.0);
        let outside = colliders.eject_to_walkable(house.center, radius);
        assert!(
            outside.distance_to(house.center) >= 2.5,
            "walk exit stayed inside the house at {outside:?}"
        );
    }

    #[test]
    fn low_flight_stops_on_walls_but_clears_the_ridge_and_does_not_tunnel_or_leave_the_map() {
        let (sampler, settlement, _hillfort, colliders) = load_world();
        let radius = 0.42;
        let house = settlement
            .buildings
            .iter()
            .find(|b| b.id == "pod-house-01")
            .unwrap();
        let gy = sampler.world_y(house.center);
        let outside = MapPoint::new(house.center.east_m - 8.0, house.center.north_m);
        let low = colliders.resolve_fly_movement(
            &sampler,
            world_at(outside, gy + 1.7),
            world_at(house.center, gy + 1.7),
            radius,
        );
        let low_map = world_to_map(low);
        assert!(
            low_map.distance_to(house.center) >= 2.6,
            "low flight entered the house at {low_map:?}"
        );

        let ridge = gy + house.kind.spec().ridge_height_m;
        let over = colliders.resolve_fly_movement(
            &sampler,
            world_at(outside, ridge + 3.0),
            world_at(house.center, ridge + 3.0),
            radius,
        );
        assert!(
            world_to_map(over).distance_to(house.center) < 1.2,
            "high flight did not cross the ridge: {:?}",
            world_to_map(over)
        );

        let palisade = settlement
            .yards
            .iter()
            .find(|yard| yard.id == "noble-zagroda-palisade")
            .unwrap();
        let a = palisade.corners[1];
        let b = palisade.corners[2];
        let mid = lerp_pt(a, b, 0.5);
        let de = b.east_m - a.east_m;
        let dn = b.north_m - a.north_m;
        let len = de.hypot(dn).max(1e-4);
        let nx = -dn / len;
        let nn = de / len;
        let before = MapPoint::new(mid.east_m + nx * 3.0, mid.north_m + nn * 3.0);
        let past = MapPoint::new(before.east_m - nx * 8.0, before.north_m - nn * 8.0);
        let floor = flight_floor_y(&sampler, mid);
        let py = floor + 0.35;
        let swept = colliders.resolve_fly_movement(&sampler, world_at(before, py), world_at(past, py), radius);
        let swept_map = world_to_map(swept);
        let signed = (swept_map.east_m - mid.east_m) * nx + (swept_map.north_m - mid.north_m) * nn;
        assert!(
            signed > 0.4,
            "sprint diagonal tunneled the palisade, signed {signed} py {py} floor {floor}"
        );
        let climbed = colliders.resolve_fly_movement(
            &sampler,
            world_at(before, py),
            world_at(past, py + 1.4),
            radius,
        );
        let climbed_map = world_to_map(climbed);
        let climbed_side =
            (climbed_map.east_m - mid.east_m) * nx + (climbed_map.north_m - mid.north_m) * nn;
        assert!(
            climbed_side > 0.4,
            "pitched flight tunneled the palisade, signed {climbed_side}"
        );

        let span = _hillfort.lower_spans[0];
        let ramp_mid = lerp_pt(span.a, span.b, 0.5);
        let ramp_top = colliders
            .fly_boxes
            .iter()
            .filter(|solid| solid.obb.center.distance_to(ramp_mid) < 2.0)
            .map(|solid| solid.top_y)
            .fold(f32::MIN, f32::max);
        assert!(
            ramp_top >= sampler.world_y(ramp_mid) + span.base_height_m + 2.5,
            "rampart fly top {ramp_top} lacks the fighting gallery"
        );

        let outer = MapPoint::new(800.0, 40.0);
        assert_eq!(mesh_cell_m(outer), OUTER_MESH_CELL_M);
        assert_eq!(mesh_cell_m(MapPoint::new(10.0, 10.0)), CORE_MESH_CELL_M);
        let cell = OUTER_MESH_CELL_M;
        let half = FLY_HORIZONTAL_LIMIT_M;
        let col = ((outer.east_m + half) / cell).floor();
        let row = ((half - outer.north_m) / cell).floor();
        let mut corner_max = f32::MIN;
        for dc in [0.0_f32, 1.0] {
            for dr in [0.0_f32, 1.0] {
                let east = -half + (col + dc) * cell;
                let north = half - (row + dr) * cell;
                corner_max = corner_max.max(sampler.world_y(MapPoint::new(east, north)));
            }
        }
        let outer_land = colliders.resolve_fly_movement(
            &sampler,
            world_at(outer, 60.0),
            world_at(outer, -40.0),
            radius,
        );
        assert!(outer_land.y + 0.05 >= corner_max + FLY_GROUND_CLEARANCE_M);

        let escaped = colliders.resolve_fly_movement(
            &sampler,
            world_at(MapPoint::new(2000.0, 0.0), 30.0),
            world_at(MapPoint::new(3000.0, -3000.0), 900.0),
            radius,
        );
        let escaped_map = world_to_map(escaped);
        assert!(escaped_map.east_m.abs() <= FLY_HORIZONTAL_LIMIT_M + 0.01);
        assert!(escaped_map.north_m.abs() <= FLY_HORIZONTAL_LIMIT_M + 0.01);
        assert!(escaped.y <= FLY_MAX_ALTITUDE_M + 0.01);
    }
}
