#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapPoint {
    pub east_m: f32,
    pub north_m: f32,
}

impl MapPoint {
    pub const fn new(east_m: f32, north_m: f32) -> Self {
        Self { east_m, north_m }
    }

    pub fn distance_to(self, other: Self) -> f32 {
        (self.east_m - other.east_m).hypot(self.north_m - other.north_m)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl WorldPoint {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

pub const EPSG2180_ORIGIN_EASTING: f64 = 753_012.0;
pub const EPSG2180_ORIGIN_NORTHING: f64 = 714_512.0;
pub const LAKE_SZURPILY_ELEVATION_M: f32 = 183.34;
pub const CORE_WORLD_SIZE_M: f32 = 1024.0;
pub const OUTER_WORLD_SIZE_M: f32 = 4096.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LakeSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub elevation_m: f32,
    pub seed: MapPoint,
}

pub fn map_to_world(point: MapPoint, elevation_m: f32) -> WorldPoint {
    map_height_to_world(point, elevation_m - LAKE_SZURPILY_ELEVATION_M)
}

pub fn map_height_to_world(point: MapPoint, height_above_datum_m: f32) -> WorldPoint {
    WorldPoint {
        x: point.east_m,
        y: height_above_datum_m,
        z: -point.north_m,
    }
}

pub fn world_to_map(world: WorldPoint) -> MapPoint {
    MapPoint {
        east_m: world.x,
        north_m: -world.z,
    }
}

pub fn epsg2180_to_map(easting: f64, northing: f64) -> MapPoint {
    MapPoint {
        east_m: (easting - EPSG2180_ORIGIN_EASTING) as f32,
        north_m: (northing - EPSG2180_ORIGIN_NORTHING) as f32,
    }
}

pub fn lake_water_world_y(lake: LakeSpec) -> f32 {
    lake.elevation_m - LAKE_SZURPILY_ELEVATION_M
}

#[derive(Debug, Clone, Copy)]
pub struct Landmarks {
    pub summit: MapPoint,
    pub upper_ne_gate: MapPoint,
    pub lower_south_gate: MapPoint,
    pub lower_se_gate: MapPoint,
    pub lower_west_curve: MapPoint,
    pub canal_crossing: MapPoint,
    pub south_bridgehead: MapPoint,
    pub targowisko_market: MapPoint,
    pub market_east_rampart: MapPoint,
    pub podgrodzie_homesteads: MapPoint,
    pub noble_zagroda: MapPoint,
    pub site_3b_pond: MapPoint,
    pub site_12_rampart: MapPoint,
    pub mosiezysko: MapPoint,
    pub jeglowek_watchtower_island: MapPoint,
    pub pustelnia: MapPoint,
}

const LANDMARKS: Landmarks = Landmarks {
    summit: MapPoint::new(23.0, 230.0),
    upper_ne_gate: MapPoint::new(48.0, 247.0),
    lower_south_gate: MapPoint::new(-22.0, 116.0),
    lower_se_gate: MapPoint::new(90.0, 160.0),
    lower_west_curve: MapPoint::new(-60.0, 237.0),
    canal_crossing: MapPoint::new(-42.0, 94.0),
    south_bridgehead: MapPoint::new(-52.0, 82.0),
    targowisko_market: MapPoint::new(-104.0, -13.0),
    market_east_rampart: MapPoint::new(-50.0, -18.0),
    podgrodzie_homesteads: MapPoint::new(-127.0, -78.0),
    noble_zagroda: MapPoint::new(-162.0, -28.0),
    site_3b_pond: MapPoint::new(164.0, 247.0),
    site_12_rampart: MapPoint::new(265.0, 255.0),
    mosiezysko: MapPoint::new(-235.0, -42.0),
    jeglowek_watchtower_island: MapPoint::new(42.0, 428.0),
    pustelnia: MapPoint::new(210.0, -195.0),
};

const LAKES: &[LakeSpec] = &[
    LakeSpec {
        id: "szurpily_czarne",
        name: "Lake Szurpiły / Czarne",
        elevation_m: 183.34,
        seed: MapPoint::new(108.0, 32.0),
    },
    LakeSpec {
        id: "jeglowek",
        name: "Lake Jegłówek",
        elevation_m: 185.28,
        seed: MapPoint::new(68.0, 462.0),
    },
    LakeSpec {
        id: "kluczysko",
        name: "Lake Kluczysko",
        elevation_m: 186.65,
        seed: MapPoint::new(-162.0, 122.0),
    },
    LakeSpec {
        id: "tchliczysko",
        name: "Lake Tchliczysko",
        elevation_m: 186.70,
        seed: MapPoint::new(-292.0, 482.0),
    },
];

pub const fn landmarks() -> Landmarks {
    LANDMARKS
}

pub fn lakes() -> &'static [LakeSpec] {
    LAKES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_domain_east_north_into_right_handed_world_coordinates() {
        let gora_zamkowa = MapPoint {
            east_m: 23.0,
            north_m: 230.0,
        };
        let world = map_to_world(gora_zamkowa, 230.84);
        assert!((world.x - 23.0).abs() < 1e-4);
        assert!((world.y - 47.5).abs() < 1e-3);
        assert!((world.z - (-230.0)).abs() < 1e-4);
        assert_eq!(world_to_map(world), gora_zamkowa);
    }

    #[test]
    fn converts_epsg2180_origin_to_local_zero() {
        let origin = epsg2180_to_map(EPSG2180_ORIGIN_EASTING, EPSG2180_ORIGIN_NORTHING);
        assert!((origin.east_m).abs() < 1e-4);
        assert!((origin.north_m).abs() < 1e-4);

        let northeast_corner = epsg2180_to_map(753_524.0, 715_024.0);
        assert!((northeast_corner.east_m - 512.0).abs() < 1e-4);
        assert!((northeast_corner.north_m - 512.0).abs() < 1e-4);
    }

    #[test]
    fn surveyed_lakes_report_true_relative_water_heights() {
        let surveyed = lakes();
        assert_eq!(surveyed.len(), 4);
        let szurpily = surveyed.iter().find(|l| l.id == "szurpily_czarne").unwrap();
        let kluczysko = surveyed.iter().find(|l| l.id == "kluczysko").unwrap();
        let jeglowek = surveyed.iter().find(|l| l.id == "jeglowek").unwrap();
        let tchliczysko = surveyed.iter().find(|l| l.id == "tchliczysko").unwrap();

        assert!((lake_water_world_y(*szurpily) - 0.0).abs() < 1e-3);
        assert!((lake_water_world_y(*kluczysko) - 3.31).abs() < 1e-2);
        assert!((lake_water_world_y(*jeglowek) - 1.94).abs() < 1e-2);
        assert!((lake_water_world_y(*tchliczysko) - 3.36).abs() < 1e-2);
    }

    #[test]
    fn looking_north_from_targowisko_places_kluczysko_west_and_szurpily_east() {
        let marks = landmarks();
        let surveyed = lakes();
        let kluczysko = surveyed.iter().find(|l| l.id == "kluczysko").unwrap();
        let szurpily = surveyed.iter().find(|l| l.id == "szurpily_czarne").unwrap();

        assert!(marks.summit.north_m > marks.targowisko_market.north_m);
        assert!(kluczysko.seed.east_m < marks.canal_crossing.east_m);
        assert!(szurpily.seed.east_m > marks.canal_crossing.east_m);
    }
}
