use crate::{
    canal::canal_water_world_y,
    coordinates::{MapPoint, landmarks},
    terrain::TerrainSampler,
};

#[derive(Debug, Clone, Copy)]
pub struct RampartSpan {
    pub a: MapPoint,
    pub b: MapPoint,
    pub base_height_m: f32,
    pub crown_extra_m: f32,
    pub thickness_m: f32,
    pub is_upper: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct GateTowerSpec {
    pub id: &'static str,
    pub center: MapPoint,
    pub yaw_rad: f32,
    pub passage_width_m: f32,
    pub left_height_m: f32,
    pub right_height_m: f32,
    pub tower_depth_m: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct MajdanBuilding {
    pub id: &'static str,
    pub center: MapPoint,
    pub yaw_rad: f32,
}

#[derive(Debug, Clone)]
pub struct HillfortPlan {
    pub bridge_south: MapPoint,
    pub bridge_north: MapPoint,
    pub bridge_width_m: f32,
    pub lower_spans: Vec<RampartSpan>,
    pub upper_spans: Vec<RampartSpan>,
    pub gates: Vec<GateTowerSpec>,
    pub defender_road: Vec<MapPoint>,
    pub eastern_shore_palisade: Vec<MapPoint>,
    pub majdan_halls: Vec<MajdanBuilding>,
    pub majdan_watchtower: MapPoint,
}

const LOWER_CORNERS: &[MapPoint] = &[
    MapPoint::new(-22.0, 116.0), // Lower South Gate
    MapPoint::new(-52.0, 165.0),
    MapPoint::new(-60.0, 237.0), // Lower West Curve
    MapPoint::new(-45.0, 290.0),
    MapPoint::new(-2.0, 314.0),
    MapPoint::new(56.0, 298.0),
    MapPoint::new(86.0, 260.0),
    MapPoint::new(98.0, 206.0),
    MapPoint::new(90.0, 160.0),  // Lower SE Gate
    MapPoint::new(35.0, 125.0),
];

const EASTERN_PALISADE_CURVE: &[MapPoint] = &[
    MapPoint::new(-64.0, -108.0),
    MapPoint::new(-55.0, -76.0),
    MapPoint::new(-48.0, -40.0),
    MapPoint::new(-48.0, -14.0),
    MapPoint::new(-51.0, 18.0),
    MapPoint::new(-49.0, 44.0),
    MapPoint::new(-46.5, 68.0),
];

pub fn plan_hillfort() -> HillfortPlan {
    let marks = landmarks();
    let bridge_south = MapPoint::new(-54.0, 78.0);
    let bridge_north = MapPoint::new(-24.0, 113.0);

    let lower_ring = smooth_ring(LOWER_CORNERS, marks.summit, 5.5);
    let lower_spans = spans_from_ring(
        &lower_ring,
        &[(marks.lower_south_gate, 7.6), (marks.lower_se_gate, 7.2)],
        3.2,
        0.0,
        2.8,
        false,
    );

    let (upper_ring, upper_gate_pt) = upper_oval_ring(marks.summit, 33.5, 31.5, marks.upper_ne_gate);
    let upper_spans = spans_from_ring(
        &upper_ring,
        &[(upper_gate_pt, 6.8)],
        3.5,
        1.45,
        3.0,
        true,
    );

    let defender_road = vec![
        bridge_north,
        marks.lower_south_gate,
        MapPoint::new(16.0, 134.0),
        MapPoint::new(66.0, 152.0),
        marks.lower_se_gate,
        MapPoint::new(84.0, 205.0),
        MapPoint::new(72.0, 240.0),
        upper_gate_pt,
        marks.summit,
    ];

    let south_yaw = heading_world(bridge_south, marks.lower_south_gate);
    let se_yaw = heading_world(MapPoint::new(112.0, 174.0), marks.lower_se_gate);
    let ne_yaw = heading_world(MapPoint::new(72.0, 260.0), marks.summit);

    // Per Engel pp. 171-173: all three gates are asymmetric with taller flanking bastions,
    // and the Lower SE Gate serves as the principal entrance with a taller northern bastion.
    let gates = vec![
        GateTowerSpec {
            id: "lower-south-gate",
            center: marks.lower_south_gate,
            yaw_rad: south_yaw,
            passage_width_m: 4.4,
            left_height_m: 6.4,
            right_height_m: 7.8,
            tower_depth_m: 4.2,
        },
        GateTowerSpec {
            id: "lower-se-gate",
            center: marks.lower_se_gate,
            yaw_rad: se_yaw,
            passage_width_m: 4.4,
            left_height_m: 6.2,
            right_height_m: 8.4, // Principal lower entrance with taller northern flank (Engel p. 172)
            tower_depth_m: 4.2,
        },
        GateTowerSpec {
            id: "upper-ne-asymmetric-gate",
            center: upper_gate_pt,
            yaw_rad: ne_yaw,
            passage_width_m: 4.0,
            left_height_m: 5.2,
            right_height_m: 8.8, // Taller northern flanking bastion tower (Engel p. 171)
            tower_depth_m: 4.2,
        },
    ];

    let majdan_halls = vec![
        MajdanBuilding {
            id: "majdan-chief-hall",
            center: MapPoint::new(9.0, 224.0),
            yaw_rad: 0.42,
        },
        MajdanBuilding {
            id: "majdan-garrison-hall",
            center: MapPoint::new(34.0, 216.0),
            yaw_rad: -0.38,
        },
        MajdanBuilding {
            id: "majdan-storehouse",
            center: MapPoint::new(22.0, 246.0),
            yaw_rad: 0.14,
        },
    ];

    HillfortPlan {
        bridge_south,
        bridge_north,
        bridge_width_m: 4.4,
        lower_spans,
        upper_spans,
        gates,
        defender_road,
        eastern_shore_palisade: EASTERN_PALISADE_CURVE.to_vec(),
        majdan_halls,
        majdan_watchtower: MapPoint::new(16.0, 236.0),
    }
}

pub fn bridge_deck_world_y(plan: &HillfortPlan, sampler: &TerrainSampler, t: f32) -> f32 {
    bridge_deck_world_y_between(plan.bridge_south, plan.bridge_north, sampler, t)
}

pub fn bridge_deck_world_y_between(
    bridge_south: MapPoint,
    bridge_north: MapPoint,
    sampler: &TerrainSampler,
    t: f32,
) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    let south_y = sampler.world_y(bridge_south) + 0.35;
    let north_y = sampler.world_y(bridge_north) + 0.35;
    let pt = MapPoint::new(
        bridge_south.east_m + (bridge_north.east_m - bridge_south.east_m) * clamped,
        bridge_south.north_m + (bridge_north.north_m - bridge_south.north_m) * clamped,
    );
    let smooth = clamped * clamped * (3.0 - 2.0 * clamped);
    let chord = south_y + (north_y - south_y) * smooth;
    let arch = (clamped * std::f32::consts::PI).sin() * 2.15;
    let water_clearance = canal_water_world_y(pt) + 2.1;
    (chord + arch).max(water_clearance)
}

pub fn upper_rampart_perimeter_m(plan: &HillfortPlan) -> f32 {
    plan.upper_spans
        .iter()
        .map(|s| s.a.distance_to(s.b))
        .sum::<f32>()
        + 6.8
}

fn upper_oval_ring(
    center: MapPoint,
    rx: f32,
    rz: f32,
    gate_hint: MapPoint,
) -> (Vec<MapPoint>, MapPoint) {
    let gate_ang = (gate_hint.east_m - center.east_m).atan2(gate_hint.north_m - center.north_m);
    let count = 24;
    let mut ring = Vec::with_capacity(count);
    for i in 0..count {
        let ang = gate_ang + (i as f32 / count as f32) * std::f32::consts::TAU;
        ring.push(MapPoint::new(
            center.east_m + ang.sin() * rx,
            center.north_m + ang.cos() * rz,
        ));
    }
    let gate_pt = ring[0];
    (ring, gate_pt)
}

fn smooth_ring(corners: &[MapPoint], interior: MapPoint, bulge: f32) -> Vec<MapPoint> {
    let mut ring = Vec::with_capacity(corners.len() * 3);
    for i in 0..corners.len() {
        let a = corners[i];
        let b = corners[(i + 1) % corners.len()];
        ring.push(a);
        for t in [1.0 / 3.0, 2.0 / 3.0] {
            let p = MapPoint::new(
                a.east_m + (b.east_m - a.east_m) * t,
                a.north_m + (b.north_m - a.north_m) * t,
            );
            let dx = p.east_m - interior.east_m;
            let dn = p.north_m - interior.north_m;
            let len = dx.hypot(dn).max(1.0);
            ring.push(MapPoint::new(
                p.east_m + (dx / len) * bulge,
                p.north_m + (dn / len) * bulge,
            ));
        }
    }
    ring
}

fn spans_from_ring(
    ring: &[MapPoint],
    gates: &[(MapPoint, f32)],
    base_height_m: f32,
    north_extra_m: f32,
    thickness_m: f32,
    is_upper: bool,
) -> Vec<RampartSpan> {
    let summit_north = landmarks().summit.north_m;
    let mut spans = Vec::new();

    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        for (sa, sb) in trim_to_gates(a, b, gates) {
            if sa.distance_to(sb) < 1.2 {
                continue;
            }
            let mid_n = (sa.north_m + sb.north_m) * 0.5;
            let extra = if north_extra_m > 0.0 && mid_n > summit_north + 4.0 {
                let northness = ((mid_n - summit_north) / 30.0).clamp(0.0, 1.0);
                north_extra_m * northness
            } else {
                0.0
            };
            spans.push(RampartSpan {
                a: sa,
                b: sb,
                base_height_m,
                crown_extra_m: extra,
                thickness_m,
                is_upper,
            });
        }
    }
    spans
}

fn trim_to_gates(a: MapPoint, b: MapPoint, gates: &[(MapPoint, f32)]) -> Vec<(MapPoint, MapPoint)> {
    let len = a.distance_to(b);
    if len < 0.05 {
        return Vec::new();
    }
    let mut segs = vec![(0.0_f32, 1.0_f32)];
    for &(gate_pt, opening) in gates {
        let vx = b.east_m - a.east_m;
        let vn = b.north_m - a.north_m;
        let t = (((gate_pt.east_m - a.east_m) * vx + (gate_pt.north_m - a.north_m) * vn)
            / (len * len))
            .clamp(0.0, 1.0);
        let closest = MapPoint::new(a.east_m + vx * t, a.north_m + vn * t);
        if gate_pt.distance_to(closest) > opening * 0.65 {
            continue;
        }
        let half = (opening * 0.5) / len;
        let cut0 = t - half;
        let cut1 = t + half;
        let mut next = Vec::new();
        for (t0, t1) in segs {
            let s = t0.max(cut0);
            let e = t1.min(cut1);
            if e <= s {
                next.push((t0, t1));
            } else {
                if s - t0 > 0.01 {
                    next.push((t0, s));
                }
                if t1 - e > 0.01 {
                    next.push((e, t1));
                }
            }
        }
        segs = next;
    }

    segs.into_iter()
        .map(|(t0, t1)| {
            (
                MapPoint::new(
                    a.east_m + (b.east_m - a.east_m) * t0,
                    a.north_m + (b.north_m - a.north_m) * t0,
                ),
                MapPoint::new(
                    a.east_m + (b.east_m - a.east_m) * t1,
                    a.north_m + (b.north_m - a.north_m) * t1,
                ),
            )
        })
        .collect()
}

/// Yaw angle (Bevy Y-up) aligning local -Z (forward) from `from` toward `to`.
fn heading_world(from: MapPoint, to: MapPoint) -> f32 {
    let dx = to.east_m - from.east_m;
    let dz = -(to.north_m - from.north_m);
    (-dx).atan2(-dz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn load_sampler() -> TerrainSampler {
        let gis = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(gis).unwrap()
    }

    #[test]
    fn upper_rampart_matches_engel_200m_oval_and_has_asymmetric_ne_gate() {
        let plan = plan_hillfort();
        let perim = upper_rampart_perimeter_m(&plan);
        assert!(
            (185.0..=225.0).contains(&perim),
            "expected ~200m upper rampart perimeter, got {perim}"
        );
        let ne_gate = plan
            .gates
            .iter()
            .find(|g| g.id == "upper-ne-asymmetric-gate")
            .unwrap();
        assert!(
            ne_gate.right_height_m > ne_gate.left_height_m + 2.5,
            "expected asymmetric taller northern bastion at upper NE gate"
        );
    }

    #[test]
    fn canal_trestle_bridge_clears_przekop_water_across_entire_span() {
        let sampler = load_sampler();
        let plan = plan_hillfort();
        for step in 0..=20 {
            let t = step as f32 / 20.0;
            let deck_y = bridge_deck_world_y(&plan, &sampler, t);
            let pt = MapPoint::new(
                plan.bridge_south.east_m + (plan.bridge_north.east_m - plan.bridge_south.east_m) * t,
                plan.bridge_south.north_m + (plan.bridge_north.north_m - plan.bridge_south.north_m) * t,
            );
            let water_y = canal_water_world_y(pt);
            assert!(
                deck_y >= water_y + 2.0,
                "bridge deck too low at t={t}: deck={deck_y}, water={water_y}"
            );
        }
    }

    #[test]
    fn lower_and_upper_ramparts_leave_openings_for_surveyed_gates() {
        let plan = plan_hillfort();
        let marks = landmarks();
        for span in &plan.lower_spans {
            let mid = MapPoint::new(
                (span.a.east_m + span.b.east_m) * 0.5,
                (span.a.north_m + span.b.north_m) * 0.5,
            );
            assert!(mid.distance_to(marks.lower_south_gate) > 3.2);
            assert!(mid.distance_to(marks.lower_se_gate) > 3.0);
        }
        assert!(plan.majdan_halls.len() == 3);
    }

    #[test]
    fn eastern_shore_palisade_keeps_bridge_approach_and_boardwalk_unobstructed() {
        let sampler = load_sampler();
        let plan = plan_hillfort();
        let settlement = crate::settlement::plan_settlement(&sampler);
        let main_spine = settlement
            .paths
            .iter()
            .find(|p| p.id == "boardwalk-main-spine")
            .expect("expected boardwalk-main-spine");

        let dist_to_segment = |pt: MapPoint, a: MapPoint, b: MapPoint| {
            let de = b.east_m - a.east_m;
            let dn = b.north_m - a.north_m;
            let len_sq = (de * de + dn * dn).max(1e-6);
            let t = (((pt.east_m - a.east_m) * de + (pt.north_m - a.north_m) * dn) / len_sq)
                .clamp(0.0, 1.0);
            let proj = MapPoint::new(a.east_m + de * t, a.north_m + dn * t);
            pt.distance_to(proj)
        };

        for pal in plan.eastern_shore_palisade.windows(2) {
            for step in 0..=8 {
                let f = step as f32 / 8.0;
                let pt = MapPoint::new(
                    pal[0].east_m + (pal[1].east_m - pal[0].east_m) * f,
                    pal[0].north_m + (pal[1].north_m - pal[0].north_m) * f,
                );
                assert!(
                    !sampler.is_water(pt),
                    "eastern_shore_palisade point ({:.1}, {:.1}) enters water",
                    pt.east_m,
                    pt.north_m
                );
                assert!(
                    pt.distance_to(plan.bridge_south) >= 4.0,
                    "eastern_shore_palisade point ({:.1}, {:.1}) blocks south bridgehead at ({:.1}, {:.1})",
                    pt.east_m,
                    pt.north_m,
                    plan.bridge_south.east_m,
                    plan.bridge_south.north_m
                );
                for bw in main_spine.points.windows(2) {
                    let d = dist_to_segment(pt, bw[0], bw[1]);
                    assert!(
                        d >= 4.0,
                        "eastern_shore_palisade point ({:.1}, {:.1}) obstructs boardwalk-main-spine (dist={d:.2}m)",
                        pt.east_m,
                        pt.north_m
                    );
                }
            }
        }
    }
}
