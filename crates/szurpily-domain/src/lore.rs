use crate::{
    collision::{WorldColliders, rendered_mesh_support_y},
    coordinates::{MapPoint, lake_water_world_y, lakes, landmarks},
    hillfort::HillfortPlan,
    i18n::{Language, ZoneId},
    props::walkable_surface_y,
    settlement::{SettlementPlan, point_to_segment_distance},
    terrain::{LAKE_WATER_RENDER_LIFT_M, SITE_3B_POND_RADIUS_M, TerrainSampler},
};

/// Archaeologically grounded historical summary and primary-source citation for a 1270 AD zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneLore {
    pub zone: ZoneId,
    pub summary_pl: &'static str,
    pub summary_en: &'static str,
    pub source_pl: &'static str,
    pub source_en: &'static str,
}

impl ZoneLore {
    pub const fn summary(self, lang: Language) -> &'static str {
        match lang {
            Language::Pl => self.summary_pl,
            Language::En => self.summary_en,
        }
    }

    pub const fn source(self, lang: Language) -> &'static str {
        match lang {
            Language::Pl => self.source_pl,
            Language::En => self.source_en,
        }
    }
}

pub const fn zone_lore(zone: ZoneId) -> ZoneLore {
    match zone {
        ZoneId::UpperCitadel => ZoneLore {
            zone,
            summary_pl: "To szczyt Góry Zamkowej. Owalny plac miał około 200 m obwodu. Drewniane skrzynie wypełnione ziemią tworzyły wokół niego wał obronny.",
            summary_en: "You’re on Castle Hill! The oval yard was about 200 metres around. Timber boxes filled with earth formed its defensive bank.",
            source_pl: "Źródła: M. Engel, Jaćwieskie ośrodki grodowe (2020), ryc. s. 171; LiDAR GUGiK.",
            source_en: "Sources: M. Engel, Jaćwieskie ośrodki grodowe (2020), pl. p. 171; GUGiK 1m LiDAR.",
        },
        ZoneId::LowerBailey => ZoneLore {
            zone,
            summary_pl: "Drugi wał otaczał zbocze. W naszej rekonstrukcji strażnicy chodzą po kamiennej drodze i pilnują dwóch bram.",
            summary_en: "A second bank wrapped around the hillside. In this reconstruction, guards follow the stone road between two gates.",
            source_pl: "Źródła: M. Engel (2020), ryc. s. 170–171; rekonstrukcja T. Żebrowskiego i C. Sobczaka.",
            source_en: "Sources: M. Engel (2020), pl. pp. 170–171; T. Żebrowski & C. Sobczak reconstruction.",
        },
        ZoneId::DefensiveCanalBridge => ZoneLore {
            zone,
            summary_pl: "Przekop to kanał wykopany między jeziorami. Oddzielał górę od lądu. Od południa do grodu prowadził most.",
            summary_en: "People dug this channel between two lakes. It cut the hill off from the land. A bridge led to the fort from the south.",
            source_pl: "Źródła: M. Engel (2020), ryc. s. 162 i 173; model NMT 1 m GUGiK.",
            source_en: "Sources: M. Engel (2020), pl. pp. 162, 173; GUGiK 1m LiDAR DTM.",
        },
        ZoneId::MarketCraftQuarter => ZoneLore {
            zone,
            summary_pl: "Na naszym targu kowale kują żelazo, a garncarze wypalają naczynia. Przy straganach można wymienić wosk, sól i inne towary.",
            summary_en: "At our market, smiths hammer iron and potters fire clay pots. At the stalls, people trade wax, salt and other goods.",
            source_pl: "Źródła: M. Engel (2020), stan. 4; Kronika halicko-wołyńska; Piotr z Dusburga.",
            source_en: "Sources: M. Engel (2020), Site 4; Galician-Volhynian Chronicle; Peter of Dusburg.",
        },
        ZoneId::NobleEstate => ZoneLore {
            zone,
            summary_pl: "Tak mogła wyglądać zagroda bogatego Jaćwinga. Obok dużego domu stoją stajnie i spichlerz, czyli budynek na zboże.",
            summary_en: "This is how a wealthy Yotvingian’s yard might have looked. Next to the big house are stables and a storehouse for grain.",
            source_pl: "Źródła: M. Engel (2020); wizualizacja T. Żebrowskiego i C. Sobczaka.",
            source_en: "Sources: M. Engel (2020); T. Żebrowski & C. Sobczak visualization.",
        },
        ZoneId::LowerSettlement => ZoneLore {
            zone,
            summary_pl: "Podgrodzie to osada pod grodem. W naszej wersji domy z bali mają dachy ze słomy. Drewniane ścieżki łączą zagrody z targiem.",
            summary_en: "This village sat below the fort. In our version, log houses have straw roofs, and wooden paths lead from the yards to the market.",
            source_pl: "Źródła: M. Engel (2020), stan. 4; T. Żebrowski i C. Sobczak (rekonstrukcja podgrodzia).",
            source_en: "Sources: M. Engel (2020), Site 4; T. Żebrowski & C. Sobczak (lower settlement plate).",
        },
        ZoneId::EasternPondSettlement => ZoneLore {
            zone,
            summary_pl: "Staw powstał po stopieniu lodu. Wokół niego mieszkali ludzie. Ścieżka w naszej rekonstrukcji prowadzi stąd do bramy grodu.",
            summary_en: "This pond formed when ice melted. People lived around it. In our reconstruction, a path leads from here to the fort gate.",
            source_pl: "Źródła: M. Engel (2020), stan. 3b; NMT LiDAR GUGiK.",
            source_en: "Sources: M. Engel (2020), Site 3b; GUGiK 1m LiDAR DTM.",
        },
        ZoneId::EasternFrontierRampart => ZoneLore {
            zone,
            summary_pl: "Między dwoma jeziorami jest wąski pas lądu. Wał z ziemi i kamieni blokował tę drogę do osady od wschodu.",
            summary_en: "A narrow strip of land runs between two lakes. A bank of earth and stone blocked this route into the settlement from the east.",
            source_pl: "Źródła: M. Engel (2020), stan. 12; NMT LiDAR GUGiK.",
            source_en: "Sources: M. Engel (2020), Site 12; GUGiK 1m LiDAR DTM.",
        },
        ZoneId::MosiezyskoCremationGround => ZoneLore {
            zone,
            summary_pl: "To cmentarzysko bez zwykłych grobów. Archeolodzy znaleźli wśród kamieni spalone szczątki, pogięte ozdoby i fragmenty broni.",
            summary_en: "This cemetery had no ordinary graves. Among the stones, archaeologists found burned remains, bent jewellery and pieces of weapons.",
            source_pl: "Źródła: M. Engel (stan. 8a); badania archeologiczne Mosiężyska (2026).",
            source_en: "Sources: M. Engel (Site 8a); Mosiężysko archaeological excavations (2026).",
        },
        ZoneId::PustelniaPeninsula => ZoneLore {
            zone,
            summary_pl: "Pustelnia to kawałek lądu, który wrzyna się w jezioro. W naszej rekonstrukcji prowadzi tu drewniana grobla na palach.",
            summary_en: "Pustelnia is a piece of land that sticks out into the lake. In our reconstruction, a wooden walkway on posts leads here.",
            source_pl: "Źródła: M. Engel (2020); Piotr z Dusburga, Chronicon terrae Prussiae (1326).",
            source_en: "Sources: M. Engel (2020); Peter of Dusburg, Chronicon terrae Prussiae (1326).",
        },
        ZoneId::LakeSzurpily => ZoneLore {
            zone,
            summary_pl: "Lodowiec wyrzeźbił to długie jezioro. Woda osłaniała gród, a rybacy łowili z pomostów i łodzi zrobionych z pni.",
            summary_en: "A glacier carved this long lake. The water helped protect the fort. Fishers used piers and canoes carved from tree trunks.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020); Kronika halicko-wołyńska.",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020); Galician-Volhynian Chronicle.",
        },
        ZoneId::LakeJeglowek => ZoneLore {
            zone,
            summary_pl: "To jezioro osłaniało gród od północy. W naszej rekonstrukcji strażnicy z wyspy wypatrują ludzi idących w stronę przesmyku.",
            summary_en: "This lake helped protect the fort from the north. In our reconstruction, guards on the island watch the narrow strip of land between the lakes.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020).",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020).",
        },
        ZoneId::LakeKluczysko => ZoneLore {
            zone,
            summary_pl: "To głębokie jezioro na zachód od targu. Kanał łączy je z jeziorem Szurpiły. W naszej rekonstrukcji na brzegu schną sieci.",
            summary_en: "This deep lake lies west of the market. A channel connects it to Lake Szurpiły. In our reconstruction, fishing nets dry on the shore.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020), ryc. s. 162.",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020), pl. p. 162.",
        },
        ZoneId::LakeTchliczysko => ZoneLore {
            zone,
            summary_pl: "To małe jezioro powstało po stopieniu lodu. Mokre brzegi i las utrudniały obejście grodu od zachodu.",
            summary_en: "This small lake formed when ice melted. Its muddy banks and woodland made it hard to go around the fort from the west.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020).",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020).",
        },
        ZoneId::WoodlandFarmland => ZoneLore {
            zone,
            summary_pl: "Na polach rosły zboża, takie jak żyto i jęczmień. Las dawał drewno na domy i wały, a pszczoły dostarczały miodu i wosku.",
            summary_en: "Rye and barley grew in the fields. People got wood for homes and walls from the forest, and gathered honey and wax from bees.",
            source_pl: "Źródła: M. Engel (2020); Kronika halicko-wołyńska; NMT LiDAR GUGiK.",
            source_en: "Sources: M. Engel (2020); Galician-Volhynian Chronicle; GUGiK 1m LiDAR.",
        },
    }
}

/// A sightseeing stop placed beside its landmark, with room to approach on dry ground.
#[derive(Debug, Clone, Copy)]
pub struct BoardSite {
    pub zone: ZoneId,
    pub point: MapPoint,
    pub toward: MapPoint,
}

pub fn board_sites(
    terrain: &TerrainSampler,
    colliders: &WorldColliders,
    settlement: &SettlementPlan,
    hillfort: &HillfortPlan,
) -> Vec<BoardSite> {
    use ZoneId::*;
    let marks = landmarks();
    let stops = [
        (UpperCitadel, marks.summit, None),
        (LowerBailey, marks.lower_se_gate, None),
        (DefensiveCanalBridge, marks.south_bridgehead, None),
        (MarketCraftQuarter, marks.targowisko_market, None),
        (NobleEstate, marks.noble_zagroda, None),
        (LowerSettlement, marks.podgrodzie_homesteads, None),
        (EasternPondSettlement, marks.site_3b_pond, None),
        (EasternFrontierRampart, marks.site_12_rampart, None),
        (MosiezyskoCremationGround, marks.mosiezysko, None),
        (PustelniaPeninsula, marks.pustelnia, None),
        (
            LakeSzurpily,
            MapPoint::new(-16.0, -26.0),
            Some("szurpily_czarne"),
        ),
        (LakeJeglowek, MapPoint::new(37.0, 340.0), Some("jeglowek")),
        (
            LakeKluczysko,
            MapPoint::new(-137.0, 31.0),
            Some("kluczysko"),
        ),
        (
            LakeTchliczysko,
            MapPoint::new(-259.0, 445.0),
            Some("tchliczysko"),
        ),
        (WoodlandFarmland, MapPoint::new(-119.0, -150.0), None),
    ];
    let mut sites: Vec<BoardSite> = Vec::new();
    for (zone, anchor, lake) in stops {
        let start = match zone {
            MosiezyskoCremationGround => 20,
            EasternPondSettlement => (SITE_3B_POND_RADIUS_M + 6.0) as i32,
            MarketCraftQuarter => 12,
            _ => 6,
        };
        let site = (start..=100).step_by(2).find_map(|radius| {
            (0..32).find_map(|step| {
                let angle = step as f32 * std::f32::consts::TAU / 32.0;
                let (east, north) = angle.sin_cos();
                let point = MapPoint::new(
                    anchor.east_m + east * radius as f32,
                    anchor.north_m + north * radius as f32,
                );
                // Keep the crossing board on the south approach above the canal bank.
                if zone == DefensiveCanalBridge
                    && point.north_m > hillfort.bridge_south.north_m - 4.0
                {
                    return None;
                }
                let toward = MapPoint::new(point.east_m + east * 2.5, point.north_m + north * 2.5);
                let offset = |distance: f32, step| {
                    let angle = step as f32 * std::f32::consts::TAU / 16.0;
                    let (east, north) = angle.sin_cos();
                    MapPoint::new(
                        point.east_m + east * distance,
                        point.north_m + north * distance,
                    )
                };
                let coast = (0..16)
                    .flat_map(|step| [offset(7.0, step), offset(18.0, step), offset(24.0, step)])
                    .filter_map(|p| terrain.lake_index_at(p))
                    .collect::<Vec<_>>();
                let same_lake = lake.is_none_or(|id| coast.iter().any(|&i| lakes()[i].id == id));
                if !same_lake {
                    return None;
                }

                let dry = |p| {
                    let ground = rendered_mesh_support_y(terrain, p);
                    !terrain.is_water(p)
                        && terrain
                            .rendered_water_surface_world_y(p)
                            .is_none_or(|water| ground > water + 0.15)
                        && coast.iter().all(|&i| {
                            ground
                                > lake_water_world_y(lakes()[i]) + LAKE_WATER_RENDER_LIFT_M + 0.30
                        })
                };
                let near_path = |path: &[MapPoint], clearance: f32| {
                    path.windows(2).any(|segment| {
                        point_to_segment_distance(point, segment[0], segment[1]) < clearance
                    })
                };
                if !dry(point)
                    || !dry(toward)
                    || !(0..8).all(|step| dry(offset(1.0, step * 2)))
                    || terrain.slope_radians(point) >= 0.30
                    || terrain.slope_radians(toward) >= 0.30
                    || colliders.is_blocked(point, 1.15)
                    || colliders.is_blocked(toward, 0.8)
                    || !colliders.has_line_of_sight(toward, point)
                    || placement_on_deck(terrain, point)
                    || settlement
                        .paths
                        .iter()
                        .any(|path| near_path(&path.points, path.width_m * 0.5 + 1.0))
                    || near_path(&hillfort.defender_road, 2.5)
                    || near_path(
                        &[hillfort.bridge_south, hillfort.bridge_north],
                        hillfort.bridge_width_m * 0.5 + 1.0,
                    )
                    || settlement
                        .cremation_settings
                        .iter()
                        .any(|setting| point.distance_to(setting.center) < setting.radius_m + 2.0)
                    || sites.iter().any(|site| point.distance_to(site.point) < 6.0)
                {
                    return None;
                }
                Some(BoardSite {
                    zone,
                    point,
                    toward,
                })
            })
        });
        sites.extend(site);
    }
    sites
}

fn placement_on_deck(terrain: &TerrainSampler, point: MapPoint) -> bool {
    walkable_surface_y(terrain, point) - terrain.world_y(point) > 0.08
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_one_accessible_board_per_area() {
        let gis = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        let terrain = TerrainSampler::load_from_gis_dir(gis).unwrap();
        let settlement = crate::settlement::plan_settlement(&terrain);
        let hillfort = crate::hillfort::plan_hillfort();
        let props = crate::props::plan_micro_props(&terrain, &settlement);
        let colliders = WorldColliders::build(&terrain, &settlement, &hillfort, &props);
        let sites = board_sites(&terrain, &colliders, &settlement, &hillfort);
        for &zone in ZoneId::ALL {
            let matching: Vec<_> = sites.iter().filter(|site| site.zone == zone).collect();
            assert_eq!(matching.len(), 1, "{zone:?}");
            let site = matching[0];
            assert!(!terrain.is_water(site.point));
            assert!(!terrain.is_water(site.toward));
            assert!(colliders.has_line_of_sight(site.toward, site.point));
        }
    }

    #[test]
    fn every_zone_has_source_cited_bilingual_historical_description() {
        let valid_citations = [
            "Engel",
            "LiDAR",
            "GUGiK",
            "Żebrowski",
            "Sobczak",
            "Dusburg",
            "Kronika",
            "Chronicle",
            "Mosiężysk",
        ];
        for &zone in ZoneId::ALL {
            let lore = zone_lore(zone);
            assert_eq!(lore.zone, zone);
            let pl = lore.summary(Language::Pl);
            let en = lore.summary(Language::En);
            let src_pl = lore.source(Language::Pl);
            let src_en = lore.source(Language::En);

            assert!(
                (40..=180).contains(&pl.chars().count()),
                "PL historical summary for {zone:?} outside the reading length ({} bytes)",
                pl.len()
            );
            assert!(
                (40..=180).contains(&en.chars().count()),
                "EN historical summary for {zone:?} outside the reading length ({} bytes)",
                en.len()
            );
            assert!(
                valid_citations.iter().any(|c| src_pl.contains(c)),
                "PL source for {zone:?} must cite an authoritative archaeological/historical source: '{src_pl}'"
            );
            assert!(
                valid_citations.iter().any(|c| src_en.contains(c)),
                "EN source for {zone:?} must cite an authoritative archaeological/historical source: '{src_en}'"
            );
            for hybrid in [
                "Targowisko",
                "Góra Zamkowa",
                "Majdan",
                "Zagroda",
                "Przekop",
                "Podgrodzie",
            ] {
                assert!(
                    !en.contains(hybrid),
                    "EN summary for {zone:?} should use natural English instead of '{hybrid}'"
                );
            }
        }
    }
}
