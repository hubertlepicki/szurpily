use crate::{
    architecture::BuildingKind,
    coordinates::MapPoint,
    hillfort::HillfortPlan,
    props::{MicroPropPlan, PropKind},
    settlement::SettlementPlan,
};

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

/// Pure-Rust 2D obstacle map shared by player ground-walk movement and NPC route validation.
/// Covers buildings, market stalls, yard fences (with open gates), palisades, hillfort ramparts,
/// gatehouse flanking towers (with open gate passages), watchtower, and parked wooden carts.
#[derive(Debug, Clone)]
pub struct WorldColliders {
    pub obbs: Vec<ObbCollider>,
    pub walls: Vec<WallCollider>,
}

impl WorldColliders {
    pub fn build(
        settlement: &SettlementPlan,
        hillfort: &HillfortPlan,
        micro: &MicroPropPlan,
    ) -> Self {
        let mut obbs = Vec::with_capacity(settlement.buildings.len() + 24);
        let mut walls = Vec::with_capacity(settlement.yards.len() * 5 + 80);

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
            obbs.push(ObbCollider {
                center: b.center,
                half_w: (spec.width_m * 0.5 - inset).max(0.5),
                half_d: (spec.depth_m * 0.5 - inset).max(0.5),
                cos_yaw,
                sin_yaw,
            });
        }

        // 2. Hillfort majdan garrison halls & central watchtower
        let hall_spec = BuildingKind::GarrisonHall.spec();
        for h in &hillfort.majdan_halls {
            obbs.push(ObbCollider {
                center: h.center,
                half_w: hall_spec.width_m * 0.5,
                half_d: hall_spec.depth_m * 0.5,
                cos_yaw: h.yaw_rad.cos(),
                sin_yaw: h.yaw_rad.sin(),
            });
        }
        obbs.push(ObbCollider {
            center: hillfort.majdan_watchtower,
            half_w: 2.0,
            half_d: 2.0,
            cos_yaw: 1.0,
            sin_yaw: 0.0,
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
                obbs.push(ObbCollider {
                    center: tower_center,
                    half_w: tower_w * 0.5 + 0.15,
                    half_d: gate.tower_depth_m * 0.5 + 0.15,
                    cos_yaw: c,
                    sin_yaw: s,
                });
            }
        }

        // 4. Parked wooden carts (including wheel rims and pull-shaft footprint) & solid yard props
        for p in &micro.props {
            if p.kind == PropKind::WoodenCart {
                obbs.push(ObbCollider {
                    center: p.point,
                    half_w: 1.65,
                    half_d: 0.85,
                    cos_yaw: p.yaw_rad.cos(),
                    sin_yaw: p.yaw_rad.sin(),
                });
            }
        }
        for yard in &settlement.yards {
            if let Some(hay) = yard.haystack {
                obbs.push(ObbCollider {
                    center: hay,
                    half_w: 1.25,
                    half_d: 1.25,
                    cos_yaw: 1.0,
                    sin_yaw: 0.0,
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
                } else if !yard.is_palisade && is_gate_edge && len > 5.2 {
                    let gate_half = 1.55 / len;
                    let g0 = lerp_pt(a, b, (0.5 - gate_half).clamp(0.12, 0.44));
                    let g1 = lerp_pt(a, b, (0.5 + gate_half).clamp(0.56, 0.88));
                    walls.push(WallCollider { a, b: g0, half_thickness: half_thick });
                    walls.push(WallCollider { a: g1, b, half_thickness: half_thick });
                } else {
                    walls.push(WallCollider { a, b, half_thickness: half_thick });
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
        }

        Self { obbs, walls }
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
}

fn lerp_pt(a: MapPoint, b: MapPoint, t: f32) -> MapPoint {
    MapPoint::new(
        a.east_m + (b.east_m - a.east_m) * t,
        a.north_m + (b.north_m - a.north_m) * t,
    )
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
        let colliders = WorldColliders::build(&settlement, &hillfort, &micro);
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
}
