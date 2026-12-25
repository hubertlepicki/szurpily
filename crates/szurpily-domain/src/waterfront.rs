use crate::{
    coordinates::{MapPoint, lake_water_world_y, lakes},
    terrain::TerrainSampler,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PierKind {
    MainTimberPier,
    PierTHead,
}

#[derive(Debug, Clone, Copy)]
pub struct FishingPier {
    pub id: &'static str,
    pub kind: PierKind,
    pub start: MapPoint,
    pub end: MapPoint,
    pub width_m: f32,
    pub deck_world_y: f32,
    pub water_world_y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct NetDryingRack {
    pub id: &'static str,
    pub center: MapPoint,
    pub ground_y: f32,
    pub yaw_rad: f32,
    pub length_m: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct FishingBoat {
    pub id: &'static str,
    pub center: MapPoint,
    pub world_y: f32,
    pub yaw_rad: f32,
    pub on_water: bool,
    pub has_net_bundle: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FishSmokeHearth {
    pub id: &'static str,
    pub center: MapPoint,
    pub ground_y: f32,
    pub yaw_rad: f32,
}

#[derive(Debug, Clone)]
pub struct WaterfrontPlan {
    pub piers: Vec<FishingPier>,
    pub net_racks: Vec<NetDryingRack>,
    pub boats: Vec<FishingBoat>,
    pub smoke_hearths: Vec<FishSmokeHearth>,
}

pub fn plan_waterfront(sampler: &TerrainSampler) -> WaterfrontPlan {
    let szurpily_y = lake_water_world_y(lakes()[0]); // 0.0 m
    let kluczysko_y = lake_water_world_y(lakes()[2]); // +3.31 m

    let piers = vec![
        // Expanded T-head mooring dock at the tip of the Lake Kluczysko Targowisko jetty (-129, 47)
        FishingPier {
            id: "kluczysko-pier-thead",
            kind: PierKind::PierTHead,
            start: MapPoint::new(-133.5, 43.5),
            end: MapPoint::new(-124.5, 50.5),
            width_m: 2.8,
            deck_world_y: kluczysko_y + 0.62,
            water_world_y: kluczysko_y,
        },
        // Eastern Podgrodzie waterfront fishing pier jutting into Lake Szurpiły
        FishingPier {
            id: "szurpily-east-pier",
            kind: PierKind::MainTimberPier,
            start: MapPoint::new(-22.0, -26.0),
            end: MapPoint::new(-2.0, -26.0),
            width_m: 2.6,
            deck_world_y: szurpily_y + 0.64,
            water_world_y: szurpily_y,
        },
        FishingPier {
            id: "szurpily-east-pier-thead",
            kind: PierKind::PierTHead,
            start: MapPoint::new(-2.0, -31.5),
            end: MapPoint::new(-2.0, -20.5),
            width_m: 2.6,
            deck_world_y: szurpily_y + 0.64,
            water_world_y: szurpily_y,
        },
        // Northern Lake Szurpiły fishing pier right below Site 3b
        FishingPier {
            id: "szurpily-site3b-pier",
            kind: PierKind::MainTimberPier,
            start: MapPoint::new(144.0, 123.5),
            end: MapPoint::new(144.0, 105.5),
            width_m: 2.5,
            deck_world_y: szurpily_y + 0.64,
            water_world_y: szurpily_y,
        },
        FishingPier {
            id: "szurpily-site3b-pier-thead",
            kind: PierKind::PierTHead,
            start: MapPoint::new(139.0, 105.5),
            end: MapPoint::new(149.0, 105.5),
            width_m: 2.5,
            deck_world_y: szurpily_y + 0.64,
            water_world_y: szurpily_y,
        },
    ];

    let raw_racks: &[(&'static str, MapPoint, f32, f32)] = &[
        // Lake Kluczysko shore drying racks
        ("net-rack-kluczysko-01", MapPoint::new(-144.0, 21.0), 0.35, 4.4),
        ("net-rack-kluczysko-02", MapPoint::new(-135.0, 25.5), 0.42, 4.2),
        ("net-rack-kluczysko-03", MapPoint::new(-104.0, 35.5), 0.62, 4.0),
        // Lake Szurpiły East landing drying racks (below Podgrodzie)
        ("net-rack-szurpily-east-01", MapPoint::new(-21.5, -18.0), 1.48, 4.6),
        ("net-rack-szurpily-east-02", MapPoint::new(-22.5, -34.5), 1.62, 4.4),
        // Lake Szurpiły North shore drying racks (below Site 3b)
        ("net-rack-szurpily-3b-01", MapPoint::new(135.0, 123.0), 0.14, 4.5),
        ("net-rack-szurpily-3b-02", MapPoint::new(153.0, 124.5), -0.18, 4.5),
    ];
    let net_racks = raw_racks
        .iter()
        .map(|&(id, pt, yaw, len)| NetDryingRack {
            id,
            center: pt,
            ground_y: sampler.world_y(pt),
            yaw_rad: yaw,
            length_m: len,
        })
        .collect();

    let raw_hearths: &[(&'static str, MapPoint, f32)] = &[
        ("fish-smoker-kluczysko", MapPoint::new(-129.0, 25.0), 0.5),
        ("fish-smoker-szurpily-east", MapPoint::new(-25.0, -21.0), 0.1),
        ("fish-smoker-szurpily-3b", MapPoint::new(149.5, 125.0), -0.3),
    ];
    let smoke_hearths = raw_hearths
        .iter()
        .map(|&(id, pt, yaw)| FishSmokeHearth {
            id,
            center: pt,
            ground_y: sampler.world_y(pt),
            yaw_rad: yaw,
        })
        .collect();

    let raw_boats: &[(&'static str, MapPoint, f32, bool, bool)] = &[
        // Moored & offshore fishing dugout boats on Lake Kluczysko
        ("boat-kluczysko-pier-n", MapPoint::new(-126.5, 53.0), 0.65, true, true),
        ("boat-kluczysko-offshore", MapPoint::new(-144.0, 56.0), -0.35, true, true),
        ("boat-kluczysko-beached", MapPoint::new(-139.0, 23.0), 1.12, false, false),
        // Moored, offshore & beached dugout boats on Lake Szurpiły East landing
        ("boat-szurpily-east-01", MapPoint::new(1.5, -23.0), 1.52, true, true),
        ("boat-szurpily-east-02", MapPoint::new(2.0, -29.5), 1.38, true, false),
        ("boat-szurpily-east-offshore", MapPoint::new(14.0, -18.0), 0.42, true, true),
        ("boat-szurpily-east-beached", MapPoint::new(-18.5, -32.0), -0.18, false, true),
        // Moored & beached dugout boats below Site 3b
        ("boat-szurpily-3b-01", MapPoint::new(141.0, 102.5), 0.12, true, true),
        ("boat-szurpily-3b-beached", MapPoint::new(138.5, 121.0), -1.42, false, false),
    ];

    let boats = raw_boats
        .iter()
        .map(|&(id, pt, yaw, on_water, has_net_bundle)| {
            let world_y = if on_water {
                sampler
                    .water_surface_world_y(pt)
                    .unwrap_or_else(|| if pt.east_m < -40.0 { kluczysko_y } else { szurpily_y })
            } else {
                sampler.world_y(pt)
            };
            FishingBoat {
                id,
                center: pt,
                world_y,
                yaw_rad: yaw,
                on_water,
                has_net_bundle,
            }
        })
        .collect();

    WaterfrontPlan {
        piers,
        net_racks,
        boats,
        smoke_hearths,
    }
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
    fn builds_fishing_piers_and_landings_on_both_kluczysko_and_szurpily() {
        let sampler = load_sampler();
        let plan = plan_waterfront(&sampler);

        assert!(
            plan.piers.len() >= 4,
            "expected piers + T-heads across Kluczysko and Szurpiły, got {}",
            plan.piers.len()
        );
        assert!(
            plan.piers.iter().any(|p| p.id.contains("szurpily")),
            "expected fishing pier on Lake Szurpiły"
        );
        assert!(
            plan.piers.iter().any(|p| p.id.contains("kluczysko")),
            "expected expanded boat landing head on Lake Kluczysko"
        );

        for pier in &plan.piers {
            assert!(
                pier.deck_world_y > pier.water_world_y + 0.35,
                "pier {} deck ({:.2}) must clear water surface ({:.2})",
                pier.id,
                pier.deck_world_y,
                pier.water_world_y
            );
            assert!(
                sampler.is_water(pier.end),
                "pier {} outer end ({:?}) must reach lake water",
                pier.id,
                pier.end
            );
        }
    }

    #[test]
    fn places_net_racks_and_smoke_hearths_on_dry_shore_and_boats_at_valid_levels() {
        let sampler = load_sampler();
        let plan = plan_waterfront(&sampler);

        assert!(
            plan.net_racks.len() >= 6,
            "expected >= 6 lakeside fishing-net drying racks, got {}",
            plan.net_racks.len()
        );
        assert!(
            plan.smoke_hearths.len() >= 2,
            "expected >= 2 lakeside fish-smoking hearths, got {}",
            plan.smoke_hearths.len()
        );
        assert!(
            plan.boats.len() >= 6,
            "expected >= 6 additional fishing boats/canoes, got {}",
            plan.boats.len()
        );

        for rack in &plan.net_racks {
            assert!(
                !sampler.is_water(rack.center),
                "net drying rack {} must sit on dry shore, not in water at {:?}",
                rack.id,
                rack.center
            );
            assert!((rack.ground_y - sampler.world_y(rack.center)).abs() < 0.05);
        }

        for hearth in &plan.smoke_hearths {
            assert!(
                !sampler.is_water(hearth.center),
                "smoke hearth {} must sit on dry shore at {:?}",
                hearth.id,
                hearth.center
            );
        }

        let water_boats = plan.boats.iter().filter(|b| b.on_water).count();
        let beached_boats = plan.boats.iter().filter(|b| !b.on_water).count();
        assert!(water_boats >= 4, "expected >= 4 boats floating on water");
        assert!(beached_boats >= 2, "expected >= 2 boats pulled onto shore");

        for boat in &plan.boats {
            if boat.on_water {
                let water_y = sampler
                    .water_surface_world_y(boat.center)
                    .unwrap_or_else(|| {
                        panic!("water boat {} not over lake at {:?}", boat.id, boat.center)
                    });
                assert!(
                    (boat.world_y - water_y).abs() <= 0.15,
                    "water boat {} height ({:.2}) must sit on lake surface ({:.2})",
                    boat.id,
                    boat.world_y,
                    water_y
                );
            } else {
                assert!(
                    !sampler.is_water(boat.center),
                    "beached boat {} should sit on dry bank at {:?}",
                    boat.id,
                    boat.center
                );
            }
        }
    }
}
