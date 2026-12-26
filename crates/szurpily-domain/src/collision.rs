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
/// Majdan and outpost watchtowers (`spawn_watchtower_beacon`) reach 8.6 m eave + 1.9 m apex.
const WATCHTOWER_SPIRE_HEIGHT_M: f32 = 10.5;
/// Dwelling thatch roof eave overhangs in `spawn_log_dwelling`.
const DWELLING_EAVE_X_M: f32 = 0.72;
const DWELLING_EAVE_Z_M: f32 = 0.78;

#[derive(Debug, Clone, Copy)]
pub struct ObbCollider {
    pub center: MapPoint,
    pub half_w: f32,
    pub half_d: f32,
    pub cos_yaw: f32,
    pub sin_yaw: f32,
    /// True for open-sided structures (smithy pavilion, market stalls) whose interior is visible.
    pub open_pavilion: bool,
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
                open_pavilion: matches!(b.kind, BuildingKind::Smithy | BuildingKind::MarketStall),
            };
            obbs.push(obb);
            let seat = compute_foundation_seat(sampler, b.center, spec, b.yaw_rad);
            if b.kind == BuildingKind::Watchtower {
                let tower_gy = sampler.world_y(b.center);
                push_watchtower_fly_boxes(&mut fly_boxes, b.center, tower_gy);
            } else {
                fly_boxes.push(FlyBox {
                    obb,
                    bottom_y: seat.min_ground_y - 1.5,
                    top_y: seat.floor_y + spec.ridge_height_m,
                });
                if matches!(
                    b.kind,
                    BuildingKind::LogHouse | BuildingKind::NobleHall | BuildingKind::GarrisonHall
                ) {
                    fly_boxes.push(FlyBox {
                        obb: ObbCollider {
                            center: b.center,
                            half_w: spec.width_m * 0.5 + DWELLING_EAVE_X_M,
                            half_d: spec.depth_m * 0.5 + DWELLING_EAVE_Z_M,
                            cos_yaw,
                            sin_yaw,
                            open_pavilion: false,
                        },
                        bottom_y: seat.floor_y + spec.wall_height_m - 0.35,
                        top_y: seat.floor_y + spec.ridge_height_m + 0.55,
                    });
                }
            }
        }

        // 2. Hillfort majdan garrison halls & central watchtower
        let hall_spec = BuildingKind::GarrisonHall.spec();
        for h in &hillfort.majdan_halls {
            let cos_yaw = h.yaw_rad.cos();
            let sin_yaw = h.yaw_rad.sin();
            let obb = ObbCollider {
                center: h.center,
                half_w: hall_spec.width_m * 0.5,
                half_d: hall_spec.depth_m * 0.5,
                cos_yaw,
                sin_yaw,
                open_pavilion: false,
            };
            obbs.push(obb);
            let seat = compute_foundation_seat(sampler, h.center, hall_spec, h.yaw_rad);
            fly_boxes.push(FlyBox {
                obb,
                bottom_y: seat.min_ground_y - 1.5,
                top_y: seat.floor_y + hall_spec.ridge_height_m,
            });
            fly_boxes.push(FlyBox {
                obb: ObbCollider {
                    center: h.center,
                    half_w: hall_spec.width_m * 0.5 + DWELLING_EAVE_X_M,
                    half_d: hall_spec.depth_m * 0.5 + DWELLING_EAVE_Z_M,
                    cos_yaw,
                    sin_yaw,
                    open_pavilion: false,
                },
                bottom_y: seat.floor_y + hall_spec.wall_height_m - 0.35,
                top_y: seat.floor_y + hall_spec.ridge_height_m + 0.55,
            });
        }
        let tower = ObbCollider {
            center: hillfort.majdan_watchtower,
            half_w: 2.0,
            half_d: 2.0,
            cos_yaw: 1.0,
            sin_yaw: 0.0,
            open_pavilion: false,
        };
        obbs.push(tower);
        let tower_gy = sampler.world_y(hillfort.majdan_watchtower);
        push_watchtower_fly_boxes(&mut fly_boxes, hillfort.majdan_watchtower, tower_gy);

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
            let gate_gy = sampler.world_y(gate.center);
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
                    open_pavilion: false,
                };
                obbs.push(obb);
                let height = if side < 0.0 {
                    gate.left_height_m
                } else {
                    gate.right_height_m
                };
                let tower_gy = sampler.world_y(tower_center);
                fly_boxes.push(FlyBox {
                    obb,
                    bottom_y: gate_gy.min(tower_gy) - 2.4,
                    top_y: gate_gy + height + 3.2,
                });
                // Overhanging fighting gallery + pyramidal shingled roof eaves (+0.85 m on each side)
                fly_boxes.push(FlyBox {
                    obb: ObbCollider {
                        center: tower_center,
                        half_w: tower_w * 0.5 + 0.85,
                        half_d: gate.tower_depth_m * 0.5 + 0.85,
                        cos_yaw: c,
                        sin_yaw: s,
                        open_pavilion: false,
                    },
                    bottom_y: gate_gy + height - 0.15,
                    top_y: gate_gy + height + 3.2,
                });
            }
            fly_boxes.push(FlyBox {
                obb: ObbCollider {
                    center: gate.center,
                    half_w: half_pass,
                    half_d: gate.tower_depth_m * 0.5 + 0.4,
                    cos_yaw: c,
                    sin_yaw: s,
                    open_pavilion: false,
                },
                bottom_y: gate_gy + GATE_LINTEL_BOTTOM_M,
                top_y: gate_gy + GATE_LINTEL_TOP_M,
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
                    open_pavilion: true,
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
                    open_pavilion: false,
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
                let obb = ObbCollider {
                    center: wp,
                    half_w: 1.15,
                    half_d: 0.70,
                    cos_yaw: yaw.cos(),
                    sin_yaw: yaw.sin(),
                    open_pavilion: true,
                };
                obbs.push(obb);
                let gy = sampler.world_y(wp);
                fly_boxes.push(FlyBox {
                    obb,
                    bottom_y: gy - 0.3,
                    top_y: gy + 0.95,
                });
            }
        }
        for hive in &settlement.beehives {
            let (half_w, half_d, top_h) = if hive.is_horizontal {
                (0.78, 0.39, 1.1)
            } else {
                (0.48, 0.44, 1.6)
            };
            let obb = ObbCollider {
                center: hive.center,
                half_w,
                half_d,
                cos_yaw: hive.yaw_rad.cos(),
                sin_yaw: hive.yaw_rad.sin(),
                open_pavilion: true,
            };
            obbs.push(obb);
            let gy = sampler.world_y(hive.center);
            fly_boxes.push(FlyBox {
                obb,
                bottom_y: gy - 0.3,
                top_y: gy + top_h,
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

    /// Returns `true` when the horizontal segment `from -> to` is clear of solid walls and
    /// closed building OBBs (open-sided smithy pavilions, stalls, and low yard props do not block).
    pub fn has_line_of_sight(&self, from: MapPoint, to: MapPoint) -> bool {
        let dist = from.distance_to(to);
        if dist < 0.05 {
            return true;
        }
        let steps = ((dist / 0.25).ceil() as usize).clamp(2, 32);
        for obb in &self.obbs {
            if obb.open_pavilion {
                continue;
            }
            let p0 = [obb_local_x(from, obb), 0.0, obb_local_z(from, obb)];
            let p1 = [obb_local_x(to, obb), 0.0, obb_local_z(to, obb)];
            if segment_hits_aabb_slab(
                p0,
                p1,
                [-obb.half_w, -1.0, -obb.half_d],
                [obb.half_w, 1.0, obb.half_d],
            ) {
                return false;
            }
        }
        for s in 1..steps {
            let t = s as f32 / steps as f32;
            let pt = lerp_pt(from, to, t);
            for wall in &self.walls {
                if wall_penetration(pt, wall, 0.06).is_some() {
                    return false;
                }
            }
        }
        true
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
        let start_y = old_world.y.clamp(-20.0, FLY_MAX_ALTITUDE_M);
        let dist = (end_e - start_e)
            .hypot(end_n - start_n)
            .hypot(end_y - start_y);
        let substeps = ((dist / 0.22).ceil() as usize).clamp(1, 64);
        let step_e = (end_e - start_e) / substeps as f32;
        let step_n = (end_n - start_n) / substeps as f32;
        let step_y = (end_y - start_y) / substeps as f32;
        let mut cur_e = start_e;
        let mut cur_n = start_n;
        let mut cur_y = start_y;

        for _ in 0..substeps {
            let clamped_dy = if step_y > 0.0 {
                (cur_y + step_y).min(end_y) - cur_y
            } else if step_y < 0.0 {
                (cur_y + step_y).max(end_y) - cur_y
            } else {
                0.0
            };
            if let Some((ne, nn, ny)) = self.try_fly_substep(
                sampler,
                (cur_e, cur_n, cur_y),
                (step_e, step_n, clamped_dy),
                radius_m,
            ) {
                cur_e = ne;
                cur_n = nn;
                cur_y = ny;
                continue;
            }
            // Fall back to independent horizontal and vertical sliding axes so diagonal impacts
            // against walls, roofs, or lintels preserve tangential motion without tunneling.
            if (step_e != 0.0 || step_n != 0.0)
                && let Some((ne, nn, ny)) = self.try_fly_substep(
                    sampler,
                    (cur_e, cur_n, cur_y),
                    (step_e, step_n, 0.0),
                    radius_m,
                )
            {
                cur_e = ne;
                cur_n = nn;
                cur_y = ny;
            } else {
                if step_e != 0.0
                    && let Some((ne, nn, ny)) = self.try_fly_substep(
                        sampler,
                        (cur_e, cur_n, cur_y),
                        (step_e, 0.0, 0.0),
                        radius_m,
                    )
                {
                    cur_e = ne;
                    cur_n = nn;
                    cur_y = ny;
                }
                if step_n != 0.0
                    && let Some((ne, nn, ny)) = self.try_fly_substep(
                        sampler,
                        (cur_e, cur_n, cur_y),
                        (0.0, step_n, 0.0),
                        radius_m,
                    )
                {
                    cur_e = ne;
                    cur_n = nn;
                    cur_y = ny;
                }
            }
            if clamped_dy != 0.0
                && let Some((ne, nn, ny)) = self.try_fly_substep(
                    sampler,
                    (cur_e, cur_n, cur_y),
                    (0.0, 0.0, clamped_dy),
                    radius_m,
                )
            {
                cur_e = ne;
                cur_n = nn;
                cur_y = ny;
            }
        }
        WorldPoint::new(cur_e, cur_y, -cur_n)
    }

    fn try_fly_substep(
        &self,
        sampler: &TerrainSampler,
        cur: (f32, f32, f32),
        delta: (f32, f32, f32),
        radius_m: f32,
    ) -> Option<(f32, f32, f32)> {
        let (cur_e, cur_n, cur_y) = cur;
        let mut next_e = cur_e + delta.0;
        let mut next_n = cur_n + delta.1;
        let mut next_y = cur_y + delta.2;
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
                let Some((pe, pn)) = obb_penetration(pt, &solid.obb, radius_m) else {
                    continue;
                };
                let low = solid.bottom_y - radius_m;
                let high = solid.top_y + radius_m;
                // Only clamp under a lintel soffit when terrain floor leaves space below it;
                // if steep-slope flight_floor_y exceeds low, push horizontally out instead.
                if cur_y <= low + 0.04 && next_y > low && floor <= low {
                    next_y = low;
                } else if cur_y >= high - 0.04 && next_y < high {
                    next_y = high;
                } else if next_y > low && next_y < high {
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
            Some((next_e, next_n, next_y))
        } else {
            None
        }
    }

    fn crossed_fly_wall(&self, from: WorldPoint, to: WorldPoint, radius_m: f32) -> bool {
        let a = world_to_map(from);
        let b = world_to_map(to);
        let r_slab = (radius_m * 0.92).max(0.0);
        for solid in &self.fly_boxes {
            let hx = solid.obb.half_w + r_slab;
            let hz = solid.obb.half_d + r_slab;
            let y_lo = solid.bottom_y - radius_m + 0.02;
            let y_hi = solid.top_y + radius_m - 0.02;
            if y_hi <= y_lo {
                continue;
            }
            let p0 = [obb_local_x(a, &solid.obb), from.y, obb_local_z(a, &solid.obb)];
            let p1 = [obb_local_x(b, &solid.obb), to.y, obb_local_z(b, &solid.obb)];
            let min = [-hx, y_lo, -hz];
            let max = [hx, y_hi, hz];
            // If already trapped inside this box (e.g. steep-slope floor rose past a lintel soffit),
            // allow moving out of it while still testing all other solids.
            let start_inside = point_inside_aabb(p0, min, max);
            let end_inside = point_inside_aabb(p1, min, max);
            if start_inside && !end_inside {
                continue;
            }
            if segment_hits_aabb_slab(p0, p1, min, max) {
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

fn push_watchtower_fly_boxes(fly_boxes: &mut Vec<FlyBox>, center: MapPoint, tower_gy: f32) {
    // Timber shaft (4 canted posts)
    fly_boxes.push(FlyBox {
        obb: ObbCollider {
            center,
            half_w: 2.0,
            half_d: 2.0,
            cos_yaw: 1.0,
            sin_yaw: 0.0,
            open_pavilion: false,
        },
        bottom_y: tower_gy - 1.6,
        top_y: tower_gy + 8.6,
    });
    // Overhanging lookout deck + parapet (hw * 2.45 / 2 ~= 2.15 m)
    fly_boxes.push(FlyBox {
        obb: ObbCollider {
            center,
            half_w: 2.25,
            half_d: 2.25,
            cos_yaw: 1.0,
            sin_yaw: 0.0,
            open_pavilion: false,
        },
        bottom_y: tower_gy + 6.0,
        top_y: tower_gy + 7.4,
    });
    // Pyramidal shingled roof overhang (rw = 2.70 m) up to 10.5 m spire apex
    fly_boxes.push(FlyBox {
        obb: ObbCollider {
            center,
            half_w: 2.70,
            half_d: 2.70,
            cos_yaw: 1.0,
            sin_yaw: 0.0,
            open_pavilion: false,
        },
        bottom_y: tower_gy + 8.5,
        top_y: tower_gy + WATCHTOWER_SPIRE_HEIGHT_M,
    });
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
            open_pavilion: false,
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

fn point_inside_aabb(p: [f32; 3], min: [f32; 3], max: [f32; 3]) -> bool {
    p[0] >= min[0]
        && p[0] <= max[0]
        && p[1] >= min[1]
        && p[1] <= max[1]
        && p[2] >= min[2]
        && p[2] <= max[2]
}

fn segment_hits_aabb_slab(p0: [f32; 3], p1: [f32; 3], min: [f32; 3], max: [f32; 3]) -> bool {
    let mut t_min = 0.0_f32;
    let mut t_max = 1.0_f32;
    for axis in 0..3 {
        let d = p1[axis] - p0[axis];
        if d.abs() < 1e-7 {
            if p0[axis] < min[axis] || p0[axis] > max[axis] {
                return false;
            }
        } else {
            let inv = 1.0 / d;
            let mut t0 = (min[axis] - p0[axis]) * inv;
            let mut t1 = (max[axis] - p0[axis]) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_min > t_max {
                return false;
            }
        }
    }
    t_max >= 0.0 && t_min <= 1.0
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

    #[test]
    fn diagonal_corner_and_upward_diagonal_lintel_sweeps_do_not_tunnel() {
        let (sampler, _settlement, _hillfort, _) = load_world();
        let radius = 0.42;
        let center = MapPoint::new(0.0, 0.0);
        let base_y = flight_floor_y(&sampler, center) + 8.0;

        // Thin solid box to test diagonal corner sweep that never crosses z = 0
        let box_colliders = WorldColliders {
            obbs: Vec::new(),
            walls: Vec::new(),
            fly_boxes: vec![FlyBox {
                obb: ObbCollider {
                    center,
                    half_w: 1.0,
                    half_d: 1.0,
                    cos_yaw: 1.0,
                    sin_yaw: 0.0,
                    open_pavilion: false,
                },
                bottom_y: base_y - 2.0,
                top_y: base_y + 4.0,
            }],
        };

        // Direct slab test: diagonal segment clipping the (+x, +z) corner without crossing z = 0
        let from_corner = world_at(MapPoint::new(0.3, -1.6), base_y);
        let to_corner = world_at(MapPoint::new(1.6, -0.3), base_y);
        assert!(
            box_colliders.crossed_fly_wall(from_corner, to_corner, radius),
            "3-axis slab test must catch diagonal corner sweep that does not cross local z = 0"
        );

        // Upward-diagonal sweep through a gatehouse lintel without crossing local z = 0
        let lintel_colliders = WorldColliders {
            obbs: Vec::new(),
            walls: Vec::new(),
            fly_boxes: vec![FlyBox {
                obb: ObbCollider {
                    center,
                    half_w: 2.0,
                    half_d: 1.5,
                    cos_yaw: 1.0,
                    sin_yaw: 0.0,
                    open_pavilion: false,
                },
                bottom_y: base_y + 2.0,
                top_y: base_y + 4.0,
            }],
        };
        let from_below = world_at(MapPoint::new(0.0, -0.6), base_y + 1.0);
        let to_above = world_at(MapPoint::new(0.0, -2.4), base_y + 4.8);
        assert!(
            lintel_colliders.crossed_fly_wall(from_below, to_above, radius),
            "3-axis slab test must catch upward-diagonal lintel sweep"
        );

        // Incremental substep check: sweeping diagonally past a wall corner must never teleport through it
        let long_start = world_at(MapPoint::new(-3.0, -0.8), base_y);
        let long_end = world_at(MapPoint::new(3.0, -0.8), base_y);
        let resolved =
            box_colliders.resolve_fly_movement(&sampler, long_start, long_end, radius);
        let res_map = world_to_map(resolved);
        assert!(
            res_map.east_m < 0.0 || res_map.north_m < -1.35,
            "incremental substep sweep tunneled through solid box: {res_map:?}"
        );
    }

    #[test]
    fn fly_boxes_cover_gate_anchor_eaves_watchtower_spire_woodpiles_beehives_and_steep_escape() {
        let (sampler, settlement, hillfort, colliders) = load_world();
        let radius = 0.42;

        // 1. Majdan watchtower spire reaches 10.5 m above tower ground
        let tower_gy = sampler.world_y(hillfort.majdan_watchtower);
        let spire_top = colliders
            .fly_boxes
            .iter()
            .filter(|b| b.obb.center.distance_to(hillfort.majdan_watchtower) < 0.5)
            .map(|b| b.top_y)
            .fold(f32::MIN, f32::max);
        assert!(
            spire_top >= tower_gy + 10.5,
            "Majdan watchtower fly box top {spire_top} must cover 10.5 m spire (ground {tower_gy})"
        );

        // 2. Gatehouse flanking towers anchored to sampler.world_y(gate.center)
        for gate in hillfort
            .gates
            .iter()
            .chain(std::iter::once(&settlement.site12_rampart.gate))
        {
            let gate_gy = sampler.world_y(gate.center);
            let half_pass = gate.passage_width_m * 0.5;
            let c = gate.yaw_rad.cos();
            let s = gate.yaw_rad.sin();
            for (side, height) in [(-1.0_f32, gate.left_height_m), (1.0, gate.right_height_m)] {
                let lx = side * (half_pass + 1.4);
                let tc = MapPoint::new(gate.center.east_m + lx * c, gate.center.north_m + lx * s);
                let matched = colliders
                    .fly_boxes
                    .iter()
                    .find(|b| b.obb.center.distance_to(tc) < 0.15)
                    .expect("flanking tower fly box must exist");
                assert!(
                    (matched.top_y - (gate_gy + height + 3.2)).abs() < 0.05,
                    "gate {} tower top {} should anchor to gate.center ground {}",
                    gate.id,
                    matched.top_y,
                    gate_gy
                );
            }
        }

        // 3. Dwelling roof eaves extend beyond wall footprint in fly_boxes
        let house = settlement
            .buildings
            .iter()
            .find(|b| b.kind == BuildingKind::LogHouse)
            .unwrap();
        let spec = house.kind.spec();
        let has_eaves = colliders.fly_boxes.iter().any(|b| {
            b.obb.center.distance_to(house.center) < 0.1
                && b.obb.half_w >= spec.width_m * 0.5 + 0.65
                && b.obb.half_d >= spec.depth_m * 0.5 + 0.70
        });
        assert!(has_eaves, "dwelling fly_boxes must cover overhanging roof eaves");

        // 4. Woodpiles and beehives have FlyBoxes
        let (wp, _) = settlement
            .yards
            .iter()
            .find_map(|y| y.woodpile)
            .expect("at least one woodpile");
        assert!(
            colliders
                .fly_boxes
                .iter()
                .any(|b| b.obb.center.distance_to(wp) < 0.1),
            "woodpile must have a FlyBox"
        );
        let hive = settlement.beehives.first().expect("at least one beehive");
        assert!(
            colliders
                .fly_boxes
                .iter()
                .any(|b| b.obb.center.distance_to(hive.center) < 0.1),
            "beehive must have a FlyBox"
        );

        // 5. Steep-slope lintel escape: if flight_floor_y exceeds a lintel soffit, horizontal escape succeeds
        let pt = MapPoint::new(0.0, 0.0);
        let floor = flight_floor_y(&sampler, pt);
        let pinched = WorldColliders {
            obbs: Vec::new(),
            walls: Vec::new(),
            fly_boxes: vec![FlyBox {
                obb: ObbCollider {
                    center: pt,
                    half_w: 1.5,
                    half_d: 1.2,
                    cos_yaw: 1.0,
                    sin_yaw: 0.0,
                    open_pavilion: false,
                },
                // Soffit below flight_floor_y (simulating steep-slope 4m cell support exceeding lintel soffit)
                bottom_y: floor - 0.1,
                top_y: floor + 2.2,
            }],
        };
        let trapped = world_at(pt, floor);
        let escape_target = world_at(MapPoint::new(0.0, 3.0), floor);
        let escaped = pinched.resolve_fly_movement(&sampler, trapped, escape_target, radius);
        let esc_map = world_to_map(escaped);
        assert!(
            esc_map.north_m > 1.5,
            "flyer trapped where flight_floor_y > lintel soffit must escape horizontally, got {esc_map:?}"
        );

        // 6. Gatehouse flanking tower roof eaves (+0.85 m) and watchtower roof overhang (2.70 m)
        let first_gate = &hillfort.gates[0];
        let half_pass = first_gate.passage_width_m * 0.5;
        let gc = first_gate.yaw_rad.cos();
        let gs = first_gate.yaw_rad.sin();
        let lx = -(half_pass + 1.4);
        let tc = MapPoint::new(
            first_gate.center.east_m + lx * gc,
            first_gate.center.north_m + lx * gs,
        );
        assert!(
            colliders.fly_boxes.iter().any(|b| {
                b.obb.center.distance_to(tc) < 0.15
                    && b.obb.half_w >= 2.2
                    && b.obb.half_d >= first_gate.tower_depth_m * 0.5 + 0.80
            }),
            "gatehouse flanking tower roof eaves must be covered in fly_boxes"
        );
        assert!(
            colliders.fly_boxes.iter().any(|b| {
                b.obb.center.distance_to(hillfort.majdan_watchtower) < 0.15
                    && b.obb.half_w >= 2.65
                    && b.top_y >= tower_gy + 10.5
            }),
            "watchtower pyramidal roof overhang (2.70 m) must be covered in fly_boxes"
        );

        // 7. Horizontal beehive OBB uses full 0.78 m half-width and hive yaw_rad
        if let Some(horiz_hive) = settlement.beehives.iter().find(|h| h.is_horizontal) {
            let matched = colliders
                .fly_boxes
                .iter()
                .find(|b| b.obb.center.distance_to(horiz_hive.center) < 0.1)
                .expect("horizontal beehive FlyBox must exist");
            assert!(matched.obb.half_w >= 0.75);
            assert!((matched.obb.cos_yaw - horiz_hive.yaw_rad.cos()).abs() < 1e-4);
        }

        // 8. Diagonal tangential sliding along wall, roof, and lintel (including large >15m delta)
        let slide_center = MapPoint::new(0.0, 0.0);
        let slide_y = flight_floor_y(&sampler, slide_center) + 10.0;
        let wall_world = WorldColliders {
            obbs: Vec::new(),
            walls: Vec::new(),
            fly_boxes: vec![FlyBox {
                obb: ObbCollider {
                    center: slide_center,
                    half_w: 12.0,
                    half_d: 0.5,
                    cos_yaw: 1.0,
                    sin_yaw: 0.0,
                    open_pavilion: false,
                },
                bottom_y: slide_y - 3.0,
                top_y: slide_y + 3.0,
            }],
        };
        // Large diagonal sweep (20 m east + 4 m north into wall at north = 0) must slide east without crossing
        let wall_start = world_at(MapPoint::new(-8.0, -1.2), slide_y);
        let wall_end = world_at(MapPoint::new(12.0, 3.0), slide_y);
        let wall_res = wall_world.resolve_fly_movement(&sampler, wall_start, wall_end, radius);
        let wall_map = world_to_map(wall_res);
        assert!(
            wall_map.east_m > 0.0 && wall_map.north_m < -0.5,
            "diagonal wall sweep must slide tangentially without tunneling: {wall_map:?}"
        );

        // Upward-diagonal sweep under a lintel must slide horizontally beneath the soffit without crossing
        let lintel_start = world_at(MapPoint::new(-4.0, 0.0), slide_y - 3.5);
        let lintel_end = world_at(MapPoint::new(4.0, 0.0), slide_y + 1.0);
        let lintel_res =
            wall_world.resolve_fly_movement(&sampler, lintel_start, lintel_end, radius);
        let lintel_map = world_to_map(lintel_res);
        assert!(
            lintel_map.east_m > 0.0 && lintel_res.y <= slide_y - 3.0 - radius + 0.05,
            "upward-diagonal lintel sweep must slide along soffit without tunneling: {lintel_res:?}"
        );

        // 9. Line of sight is blocked by solid walls and buildings, open across clear space
        let house = settlement
            .buildings
            .iter()
            .find(|b| b.id == "pod-house-01")
            .unwrap();
        let left_side = MapPoint::new(house.center.east_m - 6.0, house.center.north_m);
        let right_side = MapPoint::new(house.center.east_m + 6.0, house.center.north_m);
        assert!(
            !colliders.has_line_of_sight(left_side, right_side),
            "line of sight must be blocked through a solid house"
        );
        let open_a = crate::props::default_market_spawn_preset(&sampler).eye_map;
        let open_b = MapPoint::new(open_a.east_m + 2.0, open_a.north_m + 2.0);
        assert!(colliders.has_line_of_sight(open_a, open_b));
    }
}
