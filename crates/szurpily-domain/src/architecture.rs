use crate::{coordinates::MapPoint, terrain::TerrainSampler};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    LogHouse,
    NobleHall,
    GarrisonHall,
    Barn,
    Granary,
    MarketStall,
    Smithy,
    PotteryKiln,
    Watchtower,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildingSpec {
    pub kind: BuildingKind,
    pub width_m: f32,
    pub depth_m: f32,
    pub wall_height_m: f32,
    pub ridge_height_m: f32,
    pub plinth_margin_m: f32,
}

impl BuildingKind {
    pub const fn spec(self) -> BuildingSpec {
        match self {
            // Standard 7 m x 6 m horizontal-log Podgrodzie dwelling (Engel / Żebrowski)
            Self::LogHouse => BuildingSpec {
                kind: self,
                width_m: 7.0,
                depth_m: 6.0,
                wall_height_m: 2.35,
                ridge_height_m: 5.15,
                plinth_margin_m: 0.35,
            },
            // Prominent Noble Zagroda chief's timber hall
            Self::NobleHall => BuildingSpec {
                kind: self,
                width_m: 11.0,
                depth_m: 7.0,
                wall_height_m: 2.85,
                ridge_height_m: 6.45,
                plinth_margin_m: 0.45,
            },
            // Upper majdan garrison / chief hall
            Self::GarrisonHall => BuildingSpec {
                kind: self,
                width_m: 9.2,
                depth_m: 5.6,
                wall_height_m: 2.55,
                ridge_height_m: 5.55,
                plinth_margin_m: 0.40,
            },
            // Post-built livestock byre / barn with plank roof
            Self::Barn => BuildingSpec {
                kind: self,
                width_m: 4.8,
                depth_m: 3.6,
                wall_height_m: 2.05,
                ridge_height_m: 3.85,
                plinth_margin_m: 0.25,
            },
            // Elevated timber-pier granary
            Self::Granary => BuildingSpec {
                kind: self,
                width_m: 4.2,
                depth_m: 3.4,
                wall_height_m: 2.10,
                ridge_height_m: 4.10,
                plinth_margin_m: 0.25,
            },
            // Open timber-framed market stall with linen/reed awning
            Self::MarketStall => BuildingSpec {
                kind: self,
                width_m: 4.2,
                depth_m: 2.6,
                wall_height_m: 2.35,
                ridge_height_m: 3.05,
                plinth_margin_m: 0.15,
            },
            // Open-sided blacksmith forge pavilion + stone hearth
            Self::Smithy => BuildingSpec {
                kind: self,
                width_m: 6.6,
                depth_m: 4.6,
                wall_height_m: 2.55,
                ridge_height_m: 4.55,
                plinth_margin_m: 0.30,
            },
            // Potter's drying shed + domed clay updraft kiln
            Self::PotteryKiln => BuildingSpec {
                kind: self,
                width_m: 4.6,
                depth_m: 3.6,
                wall_height_m: 2.20,
                ridge_height_m: 3.60,
                plinth_margin_m: 0.25,
            },
            // Timber watchtower / signal beacon
            Self::Watchtower => BuildingSpec {
                kind: self,
                width_m: 4.2,
                depth_m: 4.2,
                wall_height_m: 7.4,
                ridge_height_m: 9.8,
                plinth_margin_m: 0.35,
            },
        }
    }
}

/// Slope-seated foundation metrics so every building embeds cleanly into sloped terrain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundationSeat {
    pub center_ground_y: f32,
    pub min_ground_y: f32,
    pub max_ground_y: f32,
    /// Elevation where the timber walls start (always >= max_ground_y + plinth_clearance)
    pub floor_y: f32,
    /// Bottom elevation of the stone plinth / piers (always <= min_ground_y - 0.75 m)
    pub footing_bottom_y: f32,
    pub plinth_height_m: f32,
}

/// Converts building-local `(lx, lz)` offsets into a domain `MapPoint`, matching Bevy
/// `Quat::from_rotation_y(yaw_rad)` and `world_z = -north_m`.
pub fn building_local_to_map(center: MapPoint, yaw_rad: f32, lx: f32, lz: f32) -> MapPoint {
    let cos = yaw_rad.cos();
    let sin = yaw_rad.sin();
    let wx = lx * cos + lz * sin;
    let wz = -lx * sin + lz * cos;
    MapPoint::new(center.east_m + wx, center.north_m - wz)
}

/// Rotated map footprint corners (in domain MapPoint space).
pub fn footprint_corners(
    center: MapPoint,
    half_width_m: f32,
    half_depth_m: f32,
    yaw_rad: f32,
) -> [MapPoint; 4] {
    let offsets = [
        (-half_width_m, -half_depth_m),
        (half_width_m, -half_depth_m),
        (half_width_m, half_depth_m),
        (-half_width_m, half_depth_m),
    ];
    offsets.map(|(lx, lz)| building_local_to_map(center, yaw_rad, lx, lz))
}

/// Computes exact stone plinth / timber pier seating across all corners + edge midpoints.
pub fn compute_foundation_seat(
    sampler: &TerrainSampler,
    center: MapPoint,
    spec: BuildingSpec,
    yaw_rad: f32,
) -> FoundationSeat {
    let hw = spec.width_m * 0.5 + spec.plinth_margin_m;
    let hd = spec.depth_m * 0.5 + spec.plinth_margin_m;
    let corners = footprint_corners(center, hw, hd, yaw_rad);

    let center_ground_y = sampler.world_y(center);
    let mut min_y = center_ground_y;
    let mut max_y = center_ground_y;

    for corner in corners {
        let y = sampler.world_y(corner);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let mid = MapPoint::new((a.east_m + b.east_m) * 0.5, (a.north_m + b.north_m) * 0.5);
        let y = sampler.world_y(mid);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }

    // Floor sits slightly above the uphill side (or modest plinth on flat ground) so ground never clips indoors
    let floor_y = max_y.max(center_ground_y) + 0.32;
    let footing_bottom_y = min_y - 0.85;
    let plinth_height_m = (floor_y - footing_bottom_y).max(1.1);

    FoundationSeat {
        center_ground_y,
        min_ground_y: min_y,
        max_ground_y: max_y,
        floor_y,
        footing_bottom_y,
        plinth_height_m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::landmarks;
    use std::path::PathBuf;

    fn load_sampler() -> TerrainSampler {
        let gis = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(gis).unwrap()
    }

    #[test]
    fn foundation_seating_embeds_below_lowest_corner_on_steep_hillfort_slopes() {
        let sampler = load_sampler();
        // Steep mid-slope of Góra Zamkowa and sloped Podgrodzie bank
        let test_sites = [
            (MapPoint::new(-40.0, 165.0), 0.7_f32),
            (landmarks().podgrodzie_homesteads, 0.35),
            (landmarks().noble_zagroda, -0.45),
            (MapPoint::new(145.0, 212.0), 1.1),
        ];

        for kind in [
            BuildingKind::LogHouse,
            BuildingKind::NobleHall,
            BuildingKind::Barn,
            BuildingKind::Granary,
            BuildingKind::MarketStall,
            BuildingKind::Smithy,
            BuildingKind::PotteryKiln,
            BuildingKind::Watchtower,
        ] {
            let spec = kind.spec();
            for &(pt, yaw) in &test_sites {
                let seat = compute_foundation_seat(&sampler, pt, spec, yaw);
                assert!(
                    seat.footing_bottom_y <= seat.min_ground_y - 0.75,
                    "{kind:?} footing floats at {pt:?}: bottom={} min_ground={}",
                    seat.footing_bottom_y,
                    seat.min_ground_y
                );
                assert!(
                    seat.floor_y >= seat.max_ground_y + 0.25,
                    "{kind:?} floor clips uphill terrain at {pt:?}"
                );
                assert!(seat.plinth_height_m >= 1.1);
            }
        }
    }

    #[test]
    fn canonical_log_house_matches_engel_7x6m_excavation_dimensions() {
        let house = BuildingKind::LogHouse.spec();
        assert!((house.width_m - 7.0).abs() < 1e-4);
        assert!((house.depth_m - 6.0).abs() < 1e-4);
        assert!(house.ridge_height_m > house.wall_height_m + 2.0);
    }
}
