use crate::{
    canal::canal_carve_weight,
    coordinates::{MapPoint, landmarks},
    terrain::TerrainSampler,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TreeSpecies {
    ScotsPine,
    NorwaySpruce,
    PedunculateOak,
    SilverBirch,
    BlackAlder,
}

#[derive(Debug, Clone, Copy)]
pub struct TreePlacement {
    pub point: MapPoint,
    pub ground_y: f32,
    pub species: TreeSpecies,
    pub height_m: f32,
    pub crown_radius_m: f32,
    pub yaw_rad: f32,
    pub variant: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct BoulderPlacement {
    pub point: MapPoint,
    pub ground_y: f32,
    pub scale: f32,
    pub yaw_rad: f32,
    pub kind: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct ReedPlacement {
    pub point: MapPoint,
    pub ground_y: f32,
    pub height_m: f32,
    pub yaw_rad: f32,
}

/// Returns true if a map point lies inside the 1270 AD cleared defensive, settlement, or crop zone.
pub fn is_in_1270_clearing(point: MapPoint) -> bool {
    let marks = landmarks();

    // Góra Zamkowa entire fortified slopes cleared for clear lines of fire
    if ellipse(point, marks.summit, 128.0, 122.0) <= 1.0 {
        return true;
    }
    // Targowisko Market & craft plaza + eastern shore palisade approach
    if ellipse(point, marks.targowisko_market, 88.0, 72.0) <= 1.0 {
        return true;
    }
    // Podgrodzie homesteads & Noble Zagroda + adjacent grazed pastures
    if ellipse(point, marks.podgrodzie_homesteads, 118.0, 96.0) <= 1.0 {
        return true;
    }
    if ellipse(point, marks.noble_zagroda, 64.0, 56.0) <= 1.0 {
        return true;
    }
    // Cleared arable fields (barley, wheat, rye, oats & fallow) southwest, west, south of Podgrodzie,
    // plus sunlit western hillside across Lake Kluczysko and eastern fields beyond Site 3b/Site 12
    if ellipse(point, MapPoint::new(-258.0, -142.0), 140.0, 120.0) <= 1.0 {
        return true;
    }
    if ellipse(point, MapPoint::new(-148.0, -216.0), 125.0, 88.0) <= 1.0 {
        return true;
    }
    if ellipse(point, MapPoint::new(-276.0, 188.0), 96.0, 88.0) <= 1.0 {
        return true;
    }
    // Site 3b eastern multi-homestead settlement around glacial kettle pond & lower arable slope
    if ellipse(point, MapPoint::new(178.0, 212.0), 104.0, 102.0) <= 1.0 {
        return true;
    }
    // Eastern agricultural terrace east of Site 12 rampart
    if ellipse(point, MapPoint::new(296.0, 240.0), 66.0, 62.0) <= 1.0 {
        return true;
    }
    // Site 12 eastern stone-earth rampart corridor from Lake Szurpiły to Lake Jegłówek
    if ellipse(point, MapPoint::new(252.0, 255.0), 42.0, 150.0) <= 1.0 {
        return true;
    }
    // Lake Jegłówek western promontory & island watchtowers kept cleared
    if point.distance_to(MapPoint::new(4.0, 410.0)) < 22.0 {
        return true;
    }
    // Przekop canal, bridgehead, and boardwalk corridor from Targowisko to Lower South Gate
    if ellipse(point, marks.canal_crossing, 66.0, 62.0) <= 1.0 {
        return true;
    }
    if ellipse(point, MapPoint::new(-74.0, 42.0), 52.0, 56.0) <= 1.0 {
        return true;
    }
    // Mosiężysko cremation meadow
    if ellipse(point, marks.mosiezysko, 32.0, 28.0) <= 1.0 {
        return true;
    }
    // Lake Jegłówek watchtower island kept cleared around tower
    if point.distance_to(marks.jeglowek_watchtower_island) < 22.0 {
        return true;
    }

    false
}

pub fn generate_baltic_forest(sampler: &TerrainSampler) -> Vec<TreePlacement> {
    let mut trees = Vec::new();
    let marks = landmarks();

    // Inner + mid-ground primeval Baltic woodland (dense near the complex, spaced wider further out)
    let bands: &[(f32, f32, f32, f32)] = &[
        // (min_dist_from_origin, max_extent, grid_step_m, keep_prob)
        (0.0, 540.0, 12.5, 0.72),
        (540.0, 1180.0, 24.0, 0.68),
    ];

    for &(min_r, max_r, step, prob) in bands {
        let count = ((max_r * 2.0) / step) as i32;
        for gy in 0..count {
            for gx in 0..count {
                let h = hash_u32(
                    (gx as u32)
                        .wrapping_mul(73856093)
                        ^ (gy as u32).wrapping_mul(19349663)
                        ^ (step.to_bits()),
                );
                let jx = (hash_f32(h ^ 0xA1) - 0.5) * step * 0.85;
                let jn = (hash_f32(h ^ 0xB2) - 0.5) * step * 0.85;
                let east = -max_r + (gx as f32 + 0.5) * step + jx;
                let north = -max_r + (gy as f32 + 0.5) * step + jn;
                let pt = MapPoint::new(east, north);

                let extent = east.abs().max(north.abs());
                if extent < min_r || extent > max_r {
                    continue;
                }
                if hash_f32(h ^ 0xC3) > prob {
                    continue;
                }
                if is_in_1270_clearing(pt) {
                    continue;
                }
                if sampler.is_water(pt) || canal_carve_weight(pt) > 0.15 {
                    continue;
                }

                let ground_y = sampler.world_y(pt);
                if ground_y < 0.45 {
                    continue;
                }
                let slope = sampler.slope_radians(pt);
                if slope > 0.62 {
                    continue;
                }

                // Ecological zoning for authentic Suwalki Baltic woodland
                let near_water = has_nearby_water(sampler, pt, 16.0);
                let near_clearing = is_near_clearing(pt);
                let species_roll = hash_f32(h ^ 0xD4);
                let species = if near_water && ground_y < 5.5 {
                    if species_roll < 0.68 {
                        TreeSpecies::BlackAlder
                    } else if species_roll < 0.90 {
                        TreeSpecies::SilverBirch
                    } else {
                        TreeSpecies::PedunculateOak
                    }
                } else if near_clearing {
                    if species_roll < 0.42 {
                        TreeSpecies::SilverBirch
                    } else if species_roll < 0.72 {
                        TreeSpecies::PedunculateOak
                    } else if species_roll < 0.88 {
                        TreeSpecies::ScotsPine
                    } else {
                        TreeSpecies::NorwaySpruce
                    }
                } else if pt.distance_to(marks.pustelnia) < 130.0 {
                    // Pustelnia wooded peninsula: classic pine + oak + birch + shoreline alder
                    if species_roll < 0.36 {
                        TreeSpecies::ScotsPine
                    } else if species_roll < 0.62 {
                        TreeSpecies::PedunculateOak
                    } else if species_roll < 0.84 {
                        TreeSpecies::NorwaySpruce
                    } else {
                        TreeSpecies::SilverBirch
                    }
                } else if species_roll < 0.34 {
                    TreeSpecies::ScotsPine
                } else if species_roll < 0.64 {
                    TreeSpecies::NorwaySpruce
                } else if species_roll < 0.84 {
                    TreeSpecies::PedunculateOak
                } else {
                    TreeSpecies::SilverBirch
                };

                let size_roll = hash_f32(h ^ 0xE5);
                let (min_h, max_h, radius_ratio) = match species {
                    TreeSpecies::ScotsPine => (13.0, 21.0, 0.28),
                    TreeSpecies::NorwaySpruce => (12.0, 20.0, 0.25),
                    TreeSpecies::PedunculateOak => (11.0, 17.5, 0.42),
                    TreeSpecies::SilverBirch => (10.0, 16.0, 0.27),
                    TreeSpecies::BlackAlder => (8.0, 13.5, 0.34),
                };
                let height_m = min_h + (max_h - min_h) * size_roll;
                let crown_radius_m = height_m * radius_ratio;
                let yaw_rad = hash_f32(h ^ 0xF6) * std::f32::consts::TAU;
                let variant = (h % 3) as u8;

                trees.push(TreePlacement {
                    point: pt,
                    ground_y,
                    species,
                    height_m,
                    crown_radius_m,
                    yaw_rad,
                    variant,
                });
            }
        }
    }

    trees
}

pub fn generate_glacial_boulders(sampler: &TerrainSampler) -> Vec<BoulderPlacement> {
    let mut boulders = Vec::new();
    let step = 22.0_f32;
    let half = 480.0_f32;
    let count = ((half * 2.0) / step) as i32;

    for gy in 0..count {
        for gx in 0..count {
            let h = hash_u32((gx as u32).wrapping_mul(2654435761) ^ (gy as u32).wrapping_mul(2246822519));
            let east = -half + (gx as f32 + hash_f32(h ^ 0x11)) * step;
            let north = -half + (gy as f32 + hash_f32(h ^ 0x22)) * step;
            let pt = MapPoint::new(east, north);

            if sampler.is_water(pt) {
                continue;
            }
            let slope = sampler.slope_radians(pt);
            let near_shore = has_nearby_water(sampler, pt, 12.0);
            let chance = if near_shore {
                0.30
            } else if slope > 0.22 {
                0.24
            } else {
                0.07
            };
            if hash_f32(h ^ 0x33) > chance {
                continue;
            }
            // Keep market plaza & canal bridgehead uncluttered by huge boulders
            if pt.distance_to(landmarks().targowisko_market) < 42.0
                || pt.distance_to(landmarks().canal_crossing) < 45.0
            {
                continue;
            }

            let ground_y = sampler.world_y(pt);
            let scale = 0.45 + hash_f32(h ^ 0x44) * 1.15;
            boulders.push(BoulderPlacement {
                point: pt,
                ground_y,
                scale,
                yaw_rad: hash_f32(h ^ 0x55) * std::f32::consts::TAU,
                kind: (h % 4) as u8,
            });
        }
    }

    boulders
}

pub fn generate_shoreline_reeds(sampler: &TerrainSampler) -> Vec<ReedPlacement> {
    let mut reeds = Vec::new();
    let step = 4.5_f32;
    let half = 460.0_f32;
    let count = ((half * 2.0) / step) as i32;

    for gy in 0..count {
        for gx in 0..count {
            let h = hash_u32((gx as u32).wrapping_mul(1597334677) ^ (gy as u32).wrapping_mul(3812015801));
            let east = -half + (gx as f32 + hash_f32(h ^ 0x71)) * step;
            let north = -half + (gy as f32 + hash_f32(h ^ 0x82)) * step;
            let pt = MapPoint::new(east, north);

            if !has_nearby_water(sampler, pt, 6.0) {
                continue;
            }
            // Must sit right in the shallow shoreline reed zone
            let Some(water_y) = nearest_water_y(sampler, pt, 8.0) else {
                continue;
            };
            let ground_y = sampler.world_y(pt);
            let rel = ground_y - water_y;
            if !(-0.25..=0.85).contains(&rel) {
                continue;
            }
            if hash_f32(h ^ 0x93) > 0.58 {
                continue;
            }

            reeds.push(ReedPlacement {
                point: pt,
                ground_y: ground_y.max(water_y - 0.15),
                height_m: 1.05 + hash_f32(h ^ 0xA4) * 0.75,
                yaw_rad: hash_f32(h ^ 0xB5) * std::f32::consts::TAU,
            });
        }
    }

    reeds
}

fn has_nearby_water(sampler: &TerrainSampler, point: MapPoint, radius: f32) -> bool {
    nearest_water_y(sampler, point, radius).is_some()
}

fn nearest_water_y(sampler: &TerrainSampler, point: MapPoint, radius: f32) -> Option<f32> {
    if let Some(y) = sampler.water_surface_world_y(point) {
        return Some(y);
    }
    for dir in 0..8 {
        let a = dir as f32 * std::f32::consts::FRAC_PI_4;
        let probe = MapPoint::new(point.east_m + a.cos() * radius, point.north_m + a.sin() * radius);
        if let Some(y) = sampler.water_surface_world_y(probe) {
            return Some(y);
        }
    }
    None
}

fn is_near_clearing(point: MapPoint) -> bool {
    for dir in 0..4 {
        let a = dir as f32 * std::f32::consts::FRAC_PI_2;
        if is_in_1270_clearing(MapPoint::new(
            point.east_m + a.cos() * 28.0,
            point.north_m + a.sin() * 28.0,
        )) {
            return true;
        }
    }
    false
}

fn ellipse(point: MapPoint, center: MapPoint, rx: f32, rz: f32) -> f32 {
    let dx = (point.east_m - center.east_m) / rx;
    let dz = (point.north_m - center.north_m) / rz;
    dx * dx + dz * dz
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

fn hash_f32(x: u32) -> f32 {
    (hash_u32(x) & 0x00ff_ffff) as f32 / 16_777_216.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashSet, path::PathBuf};

    fn load_sampler() -> TerrainSampler {
        let gis = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(gis).unwrap()
    }

    #[test]
    fn keeps_hillfort_market_podgrodzie_and_site_3b_free_of_forest_trees() {
        let sampler = load_sampler();
        let trees = generate_baltic_forest(&sampler);
        assert!(
            trees.len() > 1500,
            "expected lush surrounding Baltic forest (>1500 trees), got {}",
            trees.len()
        );

        let marks = landmarks();
        for tree in &trees {
            assert!(
                !sampler.is_water(tree.point),
                "tree submerged in water at {:?}",
                tree.point
            );
            assert!(
                tree.point.distance_to(marks.summit) > 100.0,
                "tree encroaching on Góra Zamkowa summit at {:?}",
                tree.point
            );
            assert!(
                tree.point.distance_to(marks.targowisko_market) > 60.0,
                "tree inside Targowisko market at {:?}",
                tree.point
            );
            assert!(
                tree.point.distance_to(marks.site_3b_pond) > 55.0,
                "tree inside Site 3b settlement at {:?}",
                tree.point
            );
            assert!((tree.ground_y - sampler.world_y(tree.point)).abs() < 1e-3);
        }
    }

    #[test]
    fn populates_all_five_native_baltic_tree_species_and_shoreline_reeds() {
        let sampler = load_sampler();
        let trees = generate_baltic_forest(&sampler);
        let species: HashSet<TreeSpecies> = trees.iter().map(|t| t.species).collect();
        assert_eq!(species.len(), 5, "all 5 Baltic tree species must appear");

        let reeds = generate_shoreline_reeds(&sampler);
        assert!(
            reeds.len() > 300,
            "expected dense lakeside reed beds, got {}",
            reeds.len()
        );

        let boulders = generate_glacial_boulders(&sampler);
        assert!(
            boulders.len() > 80,
            "expected scattered glacial boulders, got {}",
            boulders.len()
        );
    }
}
