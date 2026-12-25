use std::path::Path;

use crate::{
    architecture::BuildingKind,
    coordinates::{MapPoint, landmarks},
    hillfort::{bridge_deck_world_y_between, plan_hillfort},
    settlement::SettlementPlan,
    terrain::{SITE_3B_POND_WATER_WORLD_Y, TerrainSampler},
};

#[derive(Debug, Clone, PartialEq)]
pub enum PropAssetSource {
    CustomGlbOverride {
        rel_path: String,
        target_scale: f32,
        y_offset_m: f32,
    },
    Cc0Gltf {
        rel_path: String,
        scale: f32,
        y_offset_m: f32,
    },
    ParametricBuiltIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PropKind {
    DugoutCanoe,
    WoodenCart,
    Barrel,
    WickerBasket,
    CeramicPot,
    GrainSack,
    CharcoalHeap,
}

impl PropKind {
    pub const fn override_name(self) -> &'static str {
        match self {
            Self::DugoutCanoe => "dugout_canoe",
            Self::WoodenCart => "wooden_cart",
            Self::Barrel => "barrel",
            Self::WickerBasket => "wicker_basket",
            Self::CeramicPot => "ceramic_pot",
            Self::GrainSack => "grain_sack",
            Self::CharcoalHeap => "charcoal_heap",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PropPlacement {
    pub kind: PropKind,
    pub point: MapPoint,
    pub world_y: f32,
    pub yaw_rad: f32,
    pub scale: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct SmokeEmitter {
    pub point: MapPoint,
    pub world_y: f32,
    pub intensity: f32,
    pub is_forge_or_beacon: bool,
}

#[derive(Debug, Clone)]
pub struct MicroPropPlan {
    pub props: Vec<PropPlacement>,
    pub smoke_emitters: Vec<SmokeEmitter>,
}

/// Resolves a prop asset: any file dropped at `assets/models/props/<name>.glb` automatically
/// overrides the default CC0 Poly Haven glTF or parametric built-in prop with zero code changes.
pub fn resolve_prop_asset(assets_dir: &Path, kind: PropKind) -> PropAssetSource {
    let rel_override = format!("models/props/{}.glb", kind.override_name());
    if assets_dir.join(&rel_override).is_file() {
        return PropAssetSource::CustomGlbOverride {
            rel_path: rel_override,
            target_scale: 1.0,
            y_offset_m: 0.0,
        };
    }

    match kind {
        PropKind::CeramicPot => PropAssetSource::Cc0Gltf {
            rel_path: "cc0/models/ceramic_pot/ceramic_pot.gltf".to_string(),
            scale: 1.25,
            y_offset_m: 0.0,
        },
        // Lightweight PBR parametric props (Poly Haven barrel_01 is a modern steel drum;
        // wicker_basket_01 is 22k tris per instance which hurts Vega iGPU frame rate)
        PropKind::Barrel
        | PropKind::WickerBasket
        | PropKind::DugoutCanoe
        | PropKind::WoodenCart
        | PropKind::GrainSack
        | PropKind::CharcoalHeap => PropAssetSource::ParametricBuiltIn,
    }
}

/// Returns the walkable surface elevation (terrain, arched oak canal bridge deck, or fishing pier deck) at `point`.
pub fn walkable_surface_y(sampler: &TerrainSampler, point: MapPoint) -> f32 {
    let mut surface_y = sampler.world_y(point);

    // Check arched oak canal bridge deck
    let a = MapPoint::new(-54.0, 78.0);
    let b = MapPoint::new(-24.0, 113.0);
    let ab_e = b.east_m - a.east_m;
    let ab_n = b.north_m - a.north_m;
    let len_sq = ab_e * ab_e + ab_n * ab_n;
    let t = ((point.east_m - a.east_m) * ab_e + (point.north_m - a.north_m) * ab_n) / len_sq;
    if (-0.02..=1.02).contains(&t) {
        let proj = MapPoint::new(a.east_m + ab_e * t, a.north_m + ab_n * t);
        if point.distance_to(proj) <= 2.25 {
            let deck_y = bridge_deck_world_y_between(a, b, sampler, t.clamp(0.0, 1.0));
            surface_y = surface_y.max(deck_y);
        }
    }

    // Check waterfront fishing piers & Lake Kluczysko boat jetty
    let pier_spans: &[(MapPoint, MapPoint, f32, f32)] = &[
        (MapPoint::new(-115.0, 29.0), MapPoint::new(-129.0, 47.0), 1.4, 3.93),
        (MapPoint::new(-133.5, 43.5), MapPoint::new(-124.5, 50.5), 1.5, 3.93),
        (MapPoint::new(-22.0, -26.0), MapPoint::new(-2.0, -26.0), 1.4, 0.64),
        (MapPoint::new(-2.0, -31.5), MapPoint::new(-2.0, -20.5), 1.4, 0.64),
        (MapPoint::new(144.0, 123.5), MapPoint::new(144.0, 105.5), 1.35, 0.64),
        (MapPoint::new(139.0, 105.5), MapPoint::new(149.0, 105.5), 1.35, 0.64),
    ];
    for &(pa, pb, half_w, end_deck_y) in pier_spans {
        let de = pb.east_m - pa.east_m;
        let dn = pb.north_m - pa.north_m;
        let l2 = de * de + dn * dn;
        let pt_t = ((point.east_m - pa.east_m) * de + (point.north_m - pa.north_m) * dn) / l2;
        if (-0.03..=1.03).contains(&pt_t) {
            let proj = MapPoint::new(pa.east_m + de * pt_t, pa.north_m + dn * pt_t);
            if point.distance_to(proj) <= half_w {
                let start_y = (sampler.world_y(pa) + 0.20).max(end_deck_y);
                let frac = pt_t.clamp(0.0, 1.0);
                let deck_y = start_y + (end_deck_y - start_y) * frac;
                surface_y = surface_y.max(deck_y + 0.10);
            }
        }
    }

    surface_y
}

/// Identifies the historical 1270 Szurpiły district or landscape zone at `point`.
pub fn zone_name_at(sampler: &TerrainSampler, point: MapPoint) -> &'static str {
    let marks = landmarks();
    if point.distance_to(marks.summit) <= 38.0 {
        return "Góra Zamkowa — Upper Majdan";
    }
    if point.distance_to(marks.summit) <= 108.0 {
        return "Góra Zamkowa — Lower Bailey & Ramparts";
    }
    if point.distance_to(marks.canal_crossing) <= 28.0
        || point.distance_to(marks.south_bridgehead) <= 22.0
    {
        return "Przekop Canal & Oak Trestle Bridge";
    }
    if point.distance_to(marks.noble_zagroda) <= 26.0 {
        return "Noble Zagroda Compound";
    }
    if point.distance_to(marks.targowisko_market) <= 44.0 {
        return "Targowisko Market & Craft Quarter";
    }
    if point.distance_to(marks.site_3b_pond) <= 68.0 {
        return "Site 3b — Eastern Kettle-Pond Settlement";
    }
    if point.distance_to(marks.site_12_rampart) <= 46.0 {
        return "Site 12 — Czajewszczyzna Rampart";
    }
    if point.distance_to(marks.mosiezysko) <= 32.0 {
        return "Mosiężysko Cremation Ground (Site 8a)";
    }
    if point.distance_to(marks.podgrodzie_homesteads) <= 95.0 {
        return "Podgrodzie Homesteads";
    }
    if point.distance_to(marks.pustelnia) <= 90.0 {
        return "Pustelnia Wooded Peninsula";
    }
    if let Some(basin) = sampler.water_basin_id(point) {
        return match basin {
            "szurpily_czarne" => "Lake Szurpiły",
            "jeglowek" => "Lake Jegłówek",
            "kluczysko" => "Lake Kluczysko",
            "tchliczysko" => "Lake Tchliczysko",
            _ => "Glacial Lake",
        };
    }
    "Suwałki Baltic Woodland & Arable Slopes"
}

pub fn plan_micro_props(sampler: &TerrainSampler, settlement: &SettlementPlan) -> MicroPropPlan {
    let mut props = Vec::new();
    let mut smoke_emitters = Vec::new();

    // 1. Carved Oak Dugout Canoes (dłubanki) moored at Lake Kluczysko boat jetty & Site 3b pond
    let kluczysko_y = 3.31_f32;
    for &(pt, yaw, y) in &[
        (MapPoint::new(-125.0, 41.5), 0.92, kluczysko_y),
        (MapPoint::new(-131.0, 45.0), 1.15, kluczysko_y),
        (MapPoint::new(-120.0, 36.5), 0.78, kluczysko_y + 0.04),
        // Moored at the water surface along the Site 3b kettle pond bank
        (
            MapPoint::new(164.5, 239.0),
            -0.45,
            SITE_3B_POND_WATER_WORLD_Y.max(sampler.world_y(MapPoint::new(164.5, 239.0))),
        ),
    ] {
        props.push(PropPlacement {
            kind: PropKind::DugoutCanoe,
            point: pt,
            world_y: y,
            yaw_rad: yaw,
            scale: 1.0,
        });
    }

    // 2. Medieval Two-Wheeled Wooden Carts parked across Targowisko, Podgrodzie, Noble Zagroda & Site 3b
    let cart_sites: &[(MapPoint, f32)] = &[
        (MapPoint::new(-96.0, -2.0), 0.65),
        (MapPoint::new(-85.0, 14.0), -1.42),
        (MapPoint::new(-141.0, -37.0), 0.35),
        (MapPoint::new(-122.0, -76.0), -0.58),
        (MapPoint::new(-144.0, -104.0), 0.88),
        (MapPoint::new(146.0, 224.0), -0.32),
        (MapPoint::new(178.0, 214.0), 1.15),
    ];
    for &(pt, yaw) in cart_sites {
        if !sampler.is_water(pt) {
            props.push(PropPlacement {
                kind: PropKind::WoodenCart,
                point: pt,
                world_y: sampler.world_y(pt),
                yaw_rad: yaw,
                scale: 1.0,
            });
        }
    }

    // 3. Daily-life craft & trade clutter (CC0 barrels, baskets, pottery + grain sacks + charcoal heaps)
    for (idx, b) in settlement.buildings.iter().enumerate() {
        let cos = b.yaw_rad.cos();
        let sin = b.yaw_rad.sin();
        let offset = |lx: f32, lz: f32| -> MapPoint {
            let wx = lx * cos + lz * sin;
            let wz = -lx * sin + lz * cos;
            MapPoint::new(b.center.east_m + wx, b.center.north_m - wz)
        };

        match b.kind {
            BuildingKind::MarketStall => {
                // Place barrels, wicker baskets, pottery jars, and grain sacks right beside every stall
                for &(lx, lz, kind) in &[
                    (-1.9, 1.4, PropKind::Barrel),
                    (1.8, 1.3, PropKind::WickerBasket),
                    (0.4, 1.7, PropKind::GrainSack),
                    (-0.8, 1.6, PropKind::CeramicPot),
                ] {
                    let pt = offset(lx, lz);
                    if !sampler.is_water(pt) {
                        props.push(PropPlacement {
                            kind,
                            point: pt,
                            world_y: sampler.world_y(pt),
                            yaw_rad: b.yaw_rad + lx * 0.4,
                            scale: 0.92 + ((idx * 7) % 3) as f32 * 0.08,
                        });
                    }
                }
            }
            BuildingKind::Smithy => {
                let coal_pt = offset(3.6, 1.5);
                props.push(PropPlacement {
                    kind: PropKind::CharcoalHeap,
                    point: coal_pt,
                    world_y: sampler.world_y(coal_pt),
                    yaw_rad: b.yaw_rad,
                    scale: 1.0,
                });
                let barrel_pt = offset(-3.5, 1.8);
                props.push(PropPlacement {
                    kind: PropKind::Barrel,
                    point: barrel_pt,
                    world_y: sampler.world_y(barrel_pt),
                    yaw_rad: b.yaw_rad + 0.3,
                    scale: 1.05,
                });
                // Rising forge smoke
                smoke_emitters.push(SmokeEmitter {
                    point: b.center,
                    world_y: b.seat.floor_y + 4.3,
                    intensity: 1.35,
                    is_forge_or_beacon: true,
                });
            }
            BuildingKind::PotteryKiln => {
                for &(lx, lz, kind) in &[
                    (2.4, 1.8, PropKind::CeramicPot),
                    (2.9, 1.4, PropKind::CeramicPot),
                    (-2.3, 1.6, PropKind::WickerBasket),
                ] {
                    let pt = offset(lx, lz);
                    if !sampler.is_water(pt) {
                        props.push(PropPlacement {
                            kind,
                            point: pt,
                            world_y: sampler.world_y(pt),
                            yaw_rad: b.yaw_rad + lx,
                            scale: 1.0,
                        });
                    }
                }
                smoke_emitters.push(SmokeEmitter {
                    point: offset(1.6, 0.0),
                    world_y: b.seat.floor_y + 2.4,
                    intensity: 1.1,
                    is_forge_or_beacon: true,
                });
            }
            BuildingKind::NobleHall => {
                for &(lx, lz, kind) in &[
                    (-4.8, 3.8, PropKind::Barrel),
                    (-4.1, 4.1, PropKind::Barrel),
                    (4.6, 3.8, PropKind::GrainSack),
                ] {
                    let pt = offset(lx, lz);
                    if !sampler.is_water(pt) {
                        props.push(PropPlacement {
                            kind,
                            point: pt,
                            world_y: sampler.world_y(pt),
                            yaw_rad: b.yaw_rad,
                            scale: 1.05,
                        });
                    }
                }
                smoke_emitters.push(SmokeEmitter {
                    point: b.center,
                    world_y: b.seat.floor_y + b.kind.spec().ridge_height_m + 0.2,
                    intensity: 1.0,
                    is_forge_or_beacon: false,
                });
            }
            BuildingKind::LogHouse => {
                // Selected active hearth smoke plumes (~every 3rd house) + porch baskets/barrels
                if idx % 3 == 0 {
                    smoke_emitters.push(SmokeEmitter {
                        point: b.center,
                        world_y: b.seat.floor_y + b.kind.spec().ridge_height_m + 0.15,
                        intensity: 0.78,
                        is_forge_or_beacon: false,
                    });
                }
                if idx % 2 == 0 {
                    let pt = offset(2.6, 3.5);
                    if !sampler.is_water(pt) {
                        let kind = match idx % 6 {
                            0 => PropKind::Barrel,
                            2 => PropKind::WickerBasket,
                            _ => PropKind::GrainSack,
                        };
                        props.push(PropPlacement {
                            kind,
                            point: pt,
                            world_y: sampler.world_y(pt),
                            yaw_rad: b.yaw_rad + 0.5,
                            scale: 0.95,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    // 4. Góra Zamkowa Majdan watchtower signal beacon smoke + majdan garrison barrels
    let hillfort = plan_hillfort();
    let wt_y = sampler.world_y(hillfort.majdan_watchtower);
    smoke_emitters.push(SmokeEmitter {
        point: hillfort.majdan_watchtower,
        world_y: wt_y + 7.2,
        intensity: 1.45,
        is_forge_or_beacon: true,
    });
    for &(pt, kind) in &[
        (MapPoint::new(14.5, 226.0), PropKind::Barrel),
        (MapPoint::new(15.4, 225.2), PropKind::Barrel),
        (MapPoint::new(30.5, 220.0), PropKind::GrainSack),
    ] {
        props.push(PropPlacement {
            kind,
            point: pt,
            world_y: sampler.world_y(pt),
            yaw_rad: 0.3,
            scale: 1.0,
        });
    }

    // Subtle bee-smoker wisp at the main Yotvingian log-hive apiary
    let apiary_pt = MapPoint::new(-147.2, -1.8);
    smoke_emitters.push(SmokeEmitter {
        point: apiary_pt,
        world_y: sampler.world_y(apiary_pt) + 1.15,
        intensity: 0.45,
        is_forge_or_beacon: false,
    });

    MicroPropPlan {
        props,
        smoke_emitters,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::plan_settlement;
    use std::{fs, path::PathBuf};

    fn load_sampler() -> TerrainSampler {
        let gis = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(gis).unwrap()
    }

    #[test]
    fn resolves_drop_in_glb_override_when_file_exists_and_falls_back_cleanly() {
        let tmp = std::env::temp_dir().join("szurpily_prop_override_test");
        let props_dir = tmp.join("models/props");
        fs::create_dir_all(&props_dir).unwrap();
        let override_file = props_dir.join("wooden_cart.glb");
        fs::write(&override_file, b"glTF").unwrap();

        let overridden = resolve_prop_asset(&tmp, PropKind::WoodenCart);
        assert!(
            matches!(
                overridden,
                PropAssetSource::CustomGlbOverride { ref rel_path, .. }
                if rel_path == "models/props/wooden_cart.glb"
            ),
            "expected custom .glb override, got {overridden:?}"
        );

        let pot = resolve_prop_asset(&tmp, PropKind::CeramicPot);
        assert!(
            matches!(pot, PropAssetSource::Cc0Gltf { .. }),
            "expected CC0 glTF fallback for CeramicPot, got {pot:?}"
        );

        let barrel = resolve_prop_asset(&tmp, PropKind::Barrel);
        assert_eq!(barrel, PropAssetSource::ParametricBuiltIn);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn computes_walkable_bridge_deck_elevation_across_przekop_and_identifies_districts() {
        let sampler = load_sampler();
        let marks = landmarks();

        // Standing mid-span on the arched oak trestle bridge over the water-filled przekop
        let bridge_mid = MapPoint::new(-39.0, 95.5);
        let walk_y = walkable_surface_y(&sampler, bridge_mid);
        let ground_y = sampler.world_y(bridge_mid);
        assert!(
            walk_y > ground_y + 4.5,
            "walkable height on canal bridge ({walk_y:.2}) must follow elevated oak deck above canal bed ({ground_y:.2})"
        );

        // Standing in Targowisko market plaza returns terrain elevation
        let market_walk = walkable_surface_y(&sampler, marks.targowisko_market);
        assert!((market_walk - sampler.world_y(marks.targowisko_market)).abs() < 0.05);

        // District zone identification covers major historical landmarks
        assert!(zone_name_at(&sampler, marks.summit).contains("Majdan"));
        assert!(zone_name_at(&sampler, marks.targowisko_market).contains("Targowisko"));
        assert!(zone_name_at(&sampler, marks.noble_zagroda).contains("Zagroda"));
        assert!(zone_name_at(&sampler, marks.podgrodzie_homesteads).contains("Podgrodzie"));
        assert!(zone_name_at(&sampler, marks.site_3b_pond).contains("Site 3b"));
        assert!(zone_name_at(&sampler, marks.canal_crossing).contains("Bridge"));
        assert_eq!(
            zone_name_at(&sampler, MapPoint::new(-292.0, 482.0)),
            "Lake Tchliczysko"
        );
    }

    #[test]
    fn plans_moored_canoes_carts_clutter_and_smoke_emitters_on_valid_ground_and_water() {
        let sampler = load_sampler();
        let settlement = plan_settlement(&sampler);
        let micro = plan_micro_props(&sampler, &settlement);

        let canoes = micro
            .props
            .iter()
            .filter(|p| p.kind == PropKind::DugoutCanoe)
            .count();
        let carts = micro
            .props
            .iter()
            .filter(|p| p.kind == PropKind::WoodenCart)
            .count();
        let clutter = micro
            .props
            .iter()
            .filter(|p| {
                matches!(
                    p.kind,
                    PropKind::Barrel
                        | PropKind::WickerBasket
                        | PropKind::CeramicPot
                        | PropKind::GrainSack
                )
            })
            .count();

        assert!(canoes >= 3, "expected >= 3 moored dugout canoes, got {canoes}");
        assert!(carts >= 5, "expected >= 5 medieval wooden carts, got {carts}");
        assert!(clutter >= 40, "expected >= 40 barrels/baskets/pots/sacks, got {clutter}");
        assert!(
            micro.smoke_emitters.len() >= 10,
            "expected >= 10 rising wood-smoke plumes from houses/smithy/kiln/beacon, got {}",
            micro.smoke_emitters.len()
        );
        assert!(
            micro.smoke_emitters.iter().any(|s| s.is_forge_or_beacon),
            "expected forge/beacon smoke emitter"
        );
    }
}
