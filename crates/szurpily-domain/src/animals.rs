use crate::{coordinates::MapPoint, terrain::TerrainSampler};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimalSpecies {
    Horse,
    Cow,
    Sheep,
    Pig,
    Chicken,
    Waterbird,
}

#[derive(Debug, Clone, Copy)]
pub struct AnimalActor {
    pub id: &'static str,
    pub species: AnimalSpecies,
    pub home_center: MapPoint,
    pub roam_radius_m: f32,
    pub speed_m_s: f32,
    pub coat_rgb: [f32; 3],
    pub scale: f32,
    pub phase_offset: f32,
    pub altitude_above_water_m: f32,
}

pub fn plan_animals(_sampler: &TerrainSampler) -> Vec<AnimalActor> {
    vec![
        // =========================================================================
        // 1. GRAZING HORSES (Baltic koniki — Noble Zagroda, West Meadow & Site 3b)
        // =========================================================================
        AnimalActor {
            id: "horse-noble-01",
            species: AnimalSpecies::Horse,
            home_center: MapPoint::new(-188.0, -24.0),
            roam_radius_m: 4.2,
            speed_m_s: 0.78,
            coat_rgb: [0.46, 0.34, 0.22], // Dun konik
            scale: 1.0,
            phase_offset: 0.0,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "horse-noble-02",
            species: AnimalSpecies::Horse,
            home_center: MapPoint::new(-198.0, -32.0),
            roam_radius_m: 4.5,
            speed_m_s: 0.72,
            coat_rgb: [0.34, 0.20, 0.12], // Warm bay
            scale: 0.96,
            phase_offset: 2.4,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "horse-west-03",
            species: AnimalSpecies::Horse,
            home_center: MapPoint::new(-218.0, -34.0),
            roam_radius_m: 5.0,
            speed_m_s: 0.80,
            coat_rgb: [0.58, 0.56, 0.52], // Dappled grey
            scale: 1.02,
            phase_offset: 4.7,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "horse-west-04",
            species: AnimalSpecies::Horse,
            home_center: MapPoint::new(-214.0, -24.0),
            roam_radius_m: 3.8,
            speed_m_s: 0.74,
            coat_rgb: [0.24, 0.17, 0.13], // Dark chestnut
            scale: 0.95,
            phase_offset: 1.3,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "horse-site3b-05",
            species: AnimalSpecies::Horse,
            home_center: MapPoint::new(131.0, 162.0),
            roam_radius_m: 3.6,
            speed_m_s: 0.76,
            coat_rgb: [0.48, 0.36, 0.24],
            scale: 1.0,
            phase_offset: 3.1,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "horse-site3b-06",
            species: AnimalSpecies::Horse,
            home_center: MapPoint::new(142.0, 174.0),
            roam_radius_m: 3.6,
            speed_m_s: 0.70,
            coat_rgb: [0.32, 0.20, 0.12],
            scale: 0.94,
            phase_offset: 5.5,
            altitude_above_water_m: 0.0,
        },
        // =========================================================================
        // 2. BALTIC CATTLE / COWS (Podgrodzie East/South Pastures & Site 3b Slope)
        // =========================================================================
        AnimalActor {
            id: "cow-podgrodzie-01",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(-70.0, -70.0),
            roam_radius_m: 3.2,
            speed_m_s: 0.52,
            coat_rgb: [0.42, 0.24, 0.14], // Red-brown Baltic cow
            scale: 1.0,
            phase_offset: 0.4,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "cow-podgrodzie-02",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(-64.0, -80.0),
            roam_radius_m: 3.2,
            speed_m_s: 0.48,
            coat_rgb: [0.30, 0.22, 0.16],
            scale: 0.96,
            phase_offset: 2.9,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "cow-podgrodzie-03",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(-198.0, -16.0),
            roam_radius_m: 3.2,
            speed_m_s: 0.50,
            coat_rgb: [0.56, 0.46, 0.34], // Pale dun
            scale: 1.02,
            phase_offset: 5.2,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "cow-south-04",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(-206.0, -10.0),
            roam_radius_m: 3.2,
            speed_m_s: 0.50,
            coat_rgb: [0.38, 0.22, 0.14],
            scale: 1.0,
            phase_offset: 1.7,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "cow-south-05",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(-192.0, -6.0),
            roam_radius_m: 3.0,
            speed_m_s: 0.46,
            coat_rgb: [0.24, 0.19, 0.16],
            scale: 0.94,
            phase_offset: 4.1,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "cow-site3b-06",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(196.0, 178.0),
            roam_radius_m: 3.4,
            speed_m_s: 0.52,
            coat_rgb: [0.44, 0.26, 0.16],
            scale: 1.0,
            phase_offset: 0.9,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "cow-site3b-07",
            species: AnimalSpecies::Cow,
            home_center: MapPoint::new(208.0, 176.0),
            roam_radius_m: 3.4,
            speed_m_s: 0.48,
            coat_rgb: [0.54, 0.44, 0.32],
            scale: 0.97,
            phase_offset: 3.6,
            altitude_above_water_m: 0.0,
        },
        // =========================================================================
        // 3. WOOL SHEEP FLOCKS (Podgrodzie Slopes, Waterfront Meadow & Site 3b)
        // =========================================================================
        AnimalActor {
            id: "sheep-podgrodzie-01",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(-120.0, -16.0),
            roam_radius_m: 2.4,
            speed_m_s: 0.56,
            coat_rgb: [0.80, 0.76, 0.66], // Cream wool
            scale: 1.0,
            phase_offset: 0.2,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-podgrodzie-02",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(-72.0, -8.0),
            roam_radius_m: 2.2,
            speed_m_s: 0.52,
            coat_rgb: [0.74, 0.70, 0.60],
            scale: 0.94,
            phase_offset: 1.8,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-podgrodzie-03",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(-80.0, -14.0),
            roam_radius_m: 2.2,
            speed_m_s: 0.54,
            coat_rgb: [0.46, 0.42, 0.36], // Grey-brown archaic Baltic wool
            scale: 0.96,
            phase_offset: 3.5,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-podgrodzie-04",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(-72.0, -64.0),
            roam_radius_m: 2.2,
            speed_m_s: 0.50,
            coat_rgb: [0.82, 0.78, 0.68],
            scale: 0.92,
            phase_offset: 5.0,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-meadow-05",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(-126.0, -18.0),
            roam_radius_m: 2.6,
            speed_m_s: 0.55,
            coat_rgb: [0.78, 0.74, 0.64],
            scale: 1.0,
            phase_offset: 1.1,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-meadow-06",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(-132.0, -24.0),
            roam_radius_m: 2.4,
            speed_m_s: 0.52,
            coat_rgb: [0.50, 0.46, 0.40],
            scale: 0.95,
            phase_offset: 2.7,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-site3b-07",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(158.0, 174.0),
            roam_radius_m: 2.6,
            speed_m_s: 0.54,
            coat_rgb: [0.80, 0.76, 0.66],
            scale: 1.0,
            phase_offset: 0.6,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-site3b-08",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(166.0, 172.0),
            roam_radius_m: 2.5,
            speed_m_s: 0.52,
            coat_rgb: [0.74, 0.68, 0.58],
            scale: 0.95,
            phase_offset: 2.2,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-site3b-09",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(174.0, 174.0),
            roam_radius_m: 2.5,
            speed_m_s: 0.50,
            coat_rgb: [0.48, 0.44, 0.38],
            scale: 0.92,
            phase_offset: 4.3,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "sheep-site3b-10",
            species: AnimalSpecies::Sheep,
            home_center: MapPoint::new(166.0, 180.0),
            roam_radius_m: 2.4,
            speed_m_s: 0.56,
            coat_rgb: [0.82, 0.78, 0.68],
            scale: 0.98,
            phase_offset: 5.8,
            altitude_above_water_m: 0.0,
        },
        // =========================================================================
        // 4. MEDIEVAL WOODLAND SWINE / PIGS (Podgrodzie & Site 3b Courtyards)
        // =========================================================================
        AnimalActor {
            id: "pig-podgrodzie-01",
            species: AnimalSpecies::Pig,
            home_center: MapPoint::new(-170.0, -36.0),
            roam_radius_m: 1.8,
            speed_m_s: 0.58,
            coat_rgb: [0.36, 0.25, 0.20], // Shaggy russet-brown medieval swine
            scale: 1.0,
            phase_offset: 0.5,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "pig-podgrodzie-02",
            species: AnimalSpecies::Pig,
            home_center: MapPoint::new(-91.0, -112.0),
            roam_radius_m: 1.8,
            speed_m_s: 0.54,
            coat_rgb: [0.46, 0.34, 0.28],
            scale: 0.88,
            phase_offset: 2.8,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "pig-podgrodzie-03",
            species: AnimalSpecies::Pig,
            home_center: MapPoint::new(-188.0, -40.0),
            roam_radius_m: 1.8,
            speed_m_s: 0.56,
            coat_rgb: [0.32, 0.24, 0.20],
            scale: 0.96,
            phase_offset: 4.1,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "pig-podgrodzie-04",
            species: AnimalSpecies::Pig,
            home_center: MapPoint::new(-174.0, -42.0),
            roam_radius_m: 1.8,
            speed_m_s: 0.52,
            coat_rgb: [0.52, 0.38, 0.32],
            scale: 0.85,
            phase_offset: 1.4,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "pig-site3b-05",
            species: AnimalSpecies::Pig,
            home_center: MapPoint::new(130.0, 192.0),
            roam_radius_m: 2.0,
            speed_m_s: 0.58,
            coat_rgb: [0.38, 0.26, 0.20],
            scale: 1.0,
            phase_offset: 3.3,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "pig-site3b-06",
            species: AnimalSpecies::Pig,
            home_center: MapPoint::new(136.0, 196.0),
            roam_radius_m: 1.9,
            speed_m_s: 0.54,
            coat_rgb: [0.48, 0.36, 0.30],
            scale: 0.90,
            phase_offset: 5.1,
            altitude_above_water_m: 0.0,
        },
        // =========================================================================
        // 5. PECKING CHICKENS (Targowisko Apron, Podgrodzie & Site 3b Yards)
        // =========================================================================
        AnimalActor {
            id: "chicken-targowisko-01",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(-93.0, -10.0),
            roam_radius_m: 1.5,
            speed_m_s: 0.62,
            coat_rgb: [0.76, 0.42, 0.22], // Russet hen
            scale: 1.0,
            phase_offset: 0.3,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "chicken-targowisko-02",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(-96.0, -13.0),
            roam_radius_m: 1.4,
            speed_m_s: 0.58,
            coat_rgb: [0.84, 0.80, 0.72], // Speckled white hen
            scale: 0.95,
            phase_offset: 1.9,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "chicken-podgrodzie-03",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(-112.0, -20.0),
            roam_radius_m: 1.5,
            speed_m_s: 0.64,
            coat_rgb: [0.68, 0.36, 0.18],
            scale: 1.0,
            phase_offset: 3.1,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "chicken-podgrodzie-04",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(-115.5, -24.0),
            roam_radius_m: 1.5,
            speed_m_s: 0.60,
            coat_rgb: [0.82, 0.76, 0.64],
            scale: 0.94,
            phase_offset: 4.5,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "chicken-podgrodzie-05",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(-144.0, -86.0),
            roam_radius_m: 1.4,
            speed_m_s: 0.60,
            coat_rgb: [0.52, 0.34, 0.22],
            scale: 1.0,
            phase_offset: 0.8,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "chicken-site3b-06",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(146.0, 178.0),
            roam_radius_m: 1.7,
            speed_m_s: 0.62,
            coat_rgb: [0.74, 0.40, 0.20],
            scale: 1.0,
            phase_offset: 2.4,
            altitude_above_water_m: 0.0,
        },
        AnimalActor {
            id: "chicken-site3b-07",
            species: AnimalSpecies::Chicken,
            home_center: MapPoint::new(150.0, 181.0),
            roam_radius_m: 1.6,
            speed_m_s: 0.58,
            coat_rgb: [0.84, 0.80, 0.74],
            scale: 0.95,
            phase_offset: 5.2,
            altitude_above_water_m: 0.0,
        },
        // =========================================================================
        // 6. LAKESIDE WATERBIRDS (Gulls & Herons gliding over Szurpiły & Kluczysko)
        // =========================================================================
        AnimalActor {
            id: "waterbird-szurpily-01",
            species: AnimalSpecies::Waterbird,
            home_center: MapPoint::new(34.0, -18.0),
            roam_radius_m: 26.0,
            speed_m_s: 6.2,
            coat_rgb: [0.92, 0.92, 0.90], // Gull white
            scale: 1.0,
            phase_offset: 0.0,
            altitude_above_water_m: 9.5,
        },
        AnimalActor {
            id: "waterbird-szurpily-02",
            species: AnimalSpecies::Waterbird,
            home_center: MapPoint::new(52.0, 18.0),
            roam_radius_m: 32.0,
            speed_m_s: 6.8,
            coat_rgb: [0.86, 0.88, 0.90],
            scale: 1.08,
            phase_offset: 1.9,
            altitude_above_water_m: 13.0,
        },
        AnimalActor {
            id: "waterbird-szurpily-03",
            species: AnimalSpecies::Waterbird,
            home_center: MapPoint::new(124.0, 62.0),
            roam_radius_m: 28.0,
            speed_m_s: 6.0,
            coat_rgb: [0.76, 0.80, 0.84], // Grey heron tone
            scale: 1.25,
            phase_offset: 3.7,
            altitude_above_water_m: 11.5,
        },
        AnimalActor {
            id: "waterbird-kluczysko-04",
            species: AnimalSpecies::Waterbird,
            home_center: MapPoint::new(-162.0, 74.0),
            roam_radius_m: 22.0,
            speed_m_s: 5.8,
            coat_rgb: [0.92, 0.92, 0.90],
            scale: 1.0,
            phase_offset: 1.1,
            altitude_above_water_m: 8.5,
        },
        AnimalActor {
            id: "waterbird-kluczysko-05",
            species: AnimalSpecies::Waterbird,
            home_center: MapPoint::new(-188.0, 108.0),
            roam_radius_m: 26.0,
            speed_m_s: 6.4,
            coat_rgb: [0.84, 0.86, 0.88],
            scale: 1.15,
            phase_offset: 4.4,
            altitude_above_water_m: 12.0,
        },
        AnimalActor {
            id: "waterbird-szurpily-east-06",
            species: AnimalSpecies::Waterbird,
            home_center: MapPoint::new(190.0, 56.0),
            roam_radius_m: 34.0,
            speed_m_s: 6.5,
            coat_rgb: [0.90, 0.91, 0.92],
            scale: 1.10,
            phase_offset: 2.6,
            altitude_above_water_m: 14.0,
        },
    ]
}

/// Evaluates an animal's smooth looping pose with zero heap allocations.
/// Returns `(position, facing_yaw, walk_weight)` where `walk_weight` smoothly ramps in `[0.0, 1.0]`
/// across walk/graze transitions so limb strides and head dips never snap on a single frame.
pub fn evaluate_animal_pose(actor: &AnimalActor, elapsed_secs: f32) -> (MapPoint, f32, f32) {
    let t = (elapsed_secs + actor.phase_offset).max(0.0);
    let rx = actor.roam_radius_m.max(0.5);
    let rn = rx * 0.78;
    let omega = actor.speed_m_s.max(0.1) / rx;

    if actor.species == AnimalSpecies::Waterbird {
        let theta = t * omega;
        let pos = MapPoint::new(
            actor.home_center.east_m + rx * theta.cos(),
            actor.home_center.north_m + rn * theta.sin(),
        );
        // Forward tangent in Bevy right-handed (+Z forward, z = -north)
        let de = -rx * theta.sin();
        let dz = -(rn * theta.cos());
        let yaw = de.atan2(dz);
        return (pos, yaw, 1.0);
    }

    // Land livestock alternates smoothly between walking along its pasture orbit and pausing to graze/peck
    let (walk_secs, pause_secs) = match actor.species {
        AnimalSpecies::Chicken => (3.2_f32, 2.8_f32),
        AnimalSpecies::Pig => (4.5, 3.5),
        _ => (6.0, 5.0),
    };
    let cycle = walk_secs + pause_secs;
    let completed_cycles = (t / cycle).floor();
    let in_cycle = t - completed_cycles * cycle;
    let walked_secs = completed_cycles * walk_secs + in_cycle.min(walk_secs);

    let ramp = 0.55_f32;
    let walk_weight = if in_cycle >= walk_secs {
        0.0
    } else if in_cycle < ramp {
        let u = (in_cycle / ramp).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    } else if in_cycle > walk_secs - ramp {
        let u = ((walk_secs - in_cycle) / ramp).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    } else {
        1.0
    };

    let theta = walked_secs * omega;
    let pos = MapPoint::new(
        actor.home_center.east_m + rx * theta.cos(),
        actor.home_center.north_m + rn * theta.sin(),
    );
    let de = -rx * theta.sin();
    let dz = -(rn * theta.cos());
    let yaw = de.atan2(dz);
    (pos, yaw, walk_weight)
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
    fn populates_all_six_1270_livestock_and_waterbird_species_with_unique_ids() {
        let sampler = load_sampler();
        let animals = plan_animals(&sampler);

        assert!(
            animals.len() >= 36,
            "expected >= 36 living 1270 animals, got {}",
            animals.len()
        );
        for species in [
            AnimalSpecies::Horse,
            AnimalSpecies::Cow,
            AnimalSpecies::Sheep,
            AnimalSpecies::Pig,
            AnimalSpecies::Chicken,
            AnimalSpecies::Waterbird,
        ] {
            assert!(
                animals.iter().any(|a| a.species == species),
                "missing 1270 species {:?}",
                species
            );
        }

        let mut ids = HashSet::new();
        for a in &animals {
            assert!(ids.insert(a.id), "duplicate animal id: {}", a.id);
            assert!(a.roam_radius_m > 0.4, "animal {} roam radius too small", a.id);
            assert!(a.speed_m_s > 0.1, "animal {} speed too small", a.id);
        }
    }

    #[test]
    fn keeps_all_land_livestock_clear_of_water_buildings_fences_crops_cremation_boardwalks_and_steep_slopes() {
        let sampler = load_sampler();
        let animals = plan_animals(&sampler);
        let settlement = crate::settlement::plan_settlement(&sampler);
        let hillfort = crate::hillfort::plan_hillfort();
        let props = crate::props::plan_micro_props(&sampler, &settlement);
        assert!(!animals.is_empty());

        let point_inside_obb = |pt: MapPoint, center: MapPoint, yaw_rad: f32, w: f32, d: f32, pad: f32| {
            let de = pt.east_m - center.east_m;
            let dn = pt.north_m - center.north_m;
            let dz = -dn;
            let c = yaw_rad.cos();
            let s = yaw_rad.sin();
            let lx = de * c - dz * s;
            let lz = de * s + dz * c;
            lx.abs() < w * 0.5 + pad && lz.abs() < d * 0.5 + pad
        };

        let dist_to_segment = |pt: MapPoint, a: MapPoint, b: MapPoint| {
            let de = b.east_m - a.east_m;
            let dn = b.north_m - a.north_m;
            let len_sq = (de * de + dn * dn).max(1e-6);
            let t = (((pt.east_m - a.east_m) * de + (pt.north_m - a.north_m) * dn) / len_sq)
                .clamp(0.0, 1.0);
            let proj = MapPoint::new(a.east_m + de * t, a.north_m + dn * t);
            pt.distance_to(proj)
        };

        let segs_intersect = |a: MapPoint, b: MapPoint, c: MapPoint, d: MapPoint| {
            let orient = |p: MapPoint, q: MapPoint, r: MapPoint| {
                (q.east_m - p.east_m) * (r.north_m - p.north_m)
                    - (q.north_m - p.north_m) * (r.east_m - p.east_m)
            };
            let o1 = orient(a, b, c);
            let o2 = orient(a, b, d);
            let o3 = orient(c, d, a);
            let o4 = orient(c, d, b);
            (o1 * o2 < 0.0) && (o3 * o4 < 0.0)
        };

        let mut issues = Vec::new();
        for a in &animals {
            if a.species == AnimalSpecies::Waterbird {
                continue;
            }
            assert!(
                a.altitude_above_water_m.abs() < 1e-4,
                "land animal {} must have zero flight altitude",
                a.id
            );
            let rx = a.roam_radius_m;
            let rn = rx * 0.78;
            let samples = 24usize;
            let pts: Vec<MapPoint> = (0..samples)
                .map(|step| {
                    let ang = (step as f32 / samples as f32) * std::f32::consts::TAU;
                    MapPoint::new(
                        a.home_center.east_m + ang.cos() * rx,
                        a.home_center.north_m + ang.sin() * rn,
                    )
                })
                .collect();

            for i in 0..samples {
                let pt = pts[i];
                let next_pt = pts[(i + 1) % samples];

                if sampler.is_water(pt) {
                    issues.push(format!(
                        "{} at ({:.1}, {:.1}) enters water",
                        a.id, pt.east_m, pt.north_m
                    ));
                }
                if sampler.slope_radians(pt) > 0.36 {
                    issues.push(format!(
                        "{} at ({:.1}, {:.1}) on steep slope {:.2} rad",
                        a.id,
                        pt.east_m,
                        pt.north_m,
                        sampler.slope_radians(pt)
                    ));
                }
                for b in &settlement.buildings {
                    let spec = b.kind.spec();
                    if point_inside_obb(pt, b.center, b.yaw_rad, spec.width_m, spec.depth_m, 0.5) {
                        issues.push(format!(
                            "{} at ({:.1}, {:.1}) clips building {} at ({:.1}, {:.1})",
                            a.id, pt.east_m, pt.north_m, b.id, b.center.east_m, b.center.north_m
                        ));
                    }
                }
                let hall_spec = crate::architecture::BuildingKind::GarrisonHall.spec();
                for h in &hillfort.majdan_halls {
                    if point_inside_obb(pt, h.center, h.yaw_rad, hall_spec.width_m, hall_spec.depth_m, 0.5) {
                        issues.push(format!("{} clips hillfort hall {}", a.id, h.id));
                    }
                }
                for pair in hillfort.eastern_shore_palisade.windows(2) {
                    if dist_to_segment(pt, pair[0], pair[1]) < 0.9 {
                        issues.push(format!(
                            "{} at ({:.1}, {:.1}) clips eastern_shore_palisade",
                            a.id, pt.east_m, pt.north_m
                        ));
                    }
                }
                for p in &props.props {
                    if p.kind == crate::props::PropKind::WoodenCart
                        && point_inside_obb(pt, p.point, p.yaw_rad, 2.2, 1.3, 0.4)
                    {
                        issues.push(format!(
                            "{} at ({:.1}, {:.1}) clips wooden cart at ({:.1}, {:.1})",
                            a.id, pt.east_m, pt.north_m, p.point.east_m, p.point.north_m
                        ));
                    }
                }
                // No livestock trampling standing grain crop fields
                for field in &settlement.crop_fields {
                    if point_inside_obb(pt, field.center, field.yaw_rad, field.width_m, field.depth_m, 0.6) {
                        issues.push(format!(
                            "{} at ({:.1}, {:.1}) enters crop field at ({:.1}, {:.1})",
                            a.id, pt.east_m, pt.north_m, field.center.east_m, field.center.north_m
                        ));
                    }
                }
                // No livestock trampling Mosiężysko sacred cremation stone rings
                for ring in &settlement.cremation_settings {
                    if pt.distance_to(ring.center) < ring.radius_m + 1.2 {
                        issues.push(format!(
                            "{} at ({:.1}, {:.1}) clips cremation ring at ({:.1}, {:.1})",
                            a.id, pt.east_m, pt.north_m, ring.center.east_m, ring.center.north_m
                        ));
                    }
                }
                // No livestock buried underneath elevated timber boardwalk planks
                for path in &settlement.paths {
                    if path.kind == crate::settlement::PathKind::Boardwalk {
                        for pair in path.points.windows(2) {
                            if dist_to_segment(pt, pair[0], pair[1]) < path.width_m * 0.5 + 0.4 {
                                issues.push(format!(
                                    "{} at ({:.1}, {:.1}) overlaps boardwalk {}",
                                    a.id, pt.east_m, pt.north_m, path.id
                                ));
                            }
                        }
                    }
                }
                // No livestock crossing fenced yard walls
                for yard in &settlement.yards {
                    let n = yard.corners.len();
                    for side in 0..n {
                        let c = yard.corners[side];
                        let d = yard.corners[(side + 1) % n];
                        if segs_intersect(pt, next_pt, c, d) {
                            issues.push(format!(
                                "{} crosses fenced yard {} wall {}",
                                a.id, yard.id, side
                            ));
                        }
                    }
                }
            }
        }
        assert!(issues.is_empty(), "animal placement issues:\n{}", issues.join("\n"));
    }

    #[test]
    fn keeps_waterbirds_gliding_above_lakes_and_evaluates_smooth_pose() {
        let sampler = load_sampler();
        let animals = plan_animals(&sampler);
        let birds: Vec<_> = animals
            .iter()
            .filter(|a| a.species == AnimalSpecies::Waterbird)
            .collect();
        assert!(birds.len() >= 5, "expected >= 5 lakeside waterbirds");

        for bird in birds {
            assert!(
                bird.altitude_above_water_m >= 6.0,
                "waterbird {} must fly above lake surface",
                bird.id
            );
            assert!(
                sampler.is_water(bird.home_center),
                "waterbird {} orbit center {:?} should be over lake water",
                bird.id,
                bird.home_center
            );
            let (p0, _y0, w0) = evaluate_animal_pose(bird, 0.0);
            let (p1, _y1, w1) = evaluate_animal_pose(bird, 2.0);
            assert!(w0 > 0.99 && w1 > 0.99, "waterbird {} must stay in continuous flight", bird.id);
            assert!(
                p0.distance_to(p1) > 1.0,
                "waterbird {} should advance smoothly along its lake orbit",
                bird.id
            );
        }

        // Verify land livestock alternates smoothly between walking (1.0), ramping, and grazing (0.0)
        let grazer = animals
            .iter()
            .find(|a| a.species == AnimalSpecies::Cow)
            .expect("expected cow");
        let mut saw_moving = false;
        let mut saw_ramping = false;
        let mut saw_grazing = false;
        for step in 0..120 {
            let (_pt, _yaw, weight) = evaluate_animal_pose(grazer, step as f32 * 0.15);
            if weight >= 0.99 {
                saw_moving = true;
            } else if weight <= 0.01 {
                saw_grazing = true;
            } else {
                saw_ramping = true;
            }
        }
        assert!(
            saw_moving && saw_ramping && saw_grazing,
            "grazing livestock should smoothly ramp between walking and grazing"
        );
    }
}
