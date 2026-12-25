use crate::{
    architecture::{BuildingKind, FoundationSeat, compute_foundation_seat, footprint_corners},
    coordinates::{MapPoint, landmarks},
    hillfort::{GateTowerSpec, RampartSpan},
    terrain::TerrainSampler,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum District {
    Targowisko,
    Podgrodzie,
    NobleZagroda,
    Site3b,
    OutlyingFarmstead,
    Site12,
    Outpost,
}

#[derive(Debug, Clone, Copy)]
pub struct PlacedBuilding {
    pub id: &'static str,
    pub district: District,
    pub kind: BuildingKind,
    pub center: MapPoint,
    pub yaw_rad: f32,
    pub variant: u8,
    pub seat: FoundationSeat,
    pub pile_supported_over_water: bool,
}

#[derive(Debug, Clone)]
pub struct FencedYard {
    pub id: &'static str,
    pub district: District,
    pub corners: Vec<MapPoint>,
    pub gate_side: usize,
    pub is_palisade: bool,
    pub haystack: Option<MapPoint>,
    pub woodpile: Option<(MapPoint, f32)>,
    pub garden_plot: Option<(MapPoint, f32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Boardwalk,
    DirtTrack,
    DrainageDitch,
    TimberJetty,
    CausewayPilings,
}

#[derive(Debug, Clone)]
pub struct PathStrip {
    pub id: &'static str,
    pub kind: PathKind,
    pub width_m: f32,
    pub points: Vec<MapPoint>,
}

#[derive(Debug, Clone)]
pub struct Site12RampartPlan {
    pub spans: Vec<RampartSpan>,
    pub gate: GateTowerSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CropKind {
    Barley,
    Rye,
    Oats,
    Fallow,
}

#[derive(Debug, Clone, Copy)]
pub struct BeehivePlacement {
    pub id: &'static str,
    pub center: MapPoint,
    pub yaw_rad: f32,
    pub is_horizontal: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct CropField {
    pub center: MapPoint,
    pub width_m: f32,
    pub depth_m: f32,
    pub yaw_rad: f32,
    pub crop: CropKind,
}

#[derive(Debug, Clone, Copy)]
pub struct CremationStoneSetting {
    pub center: MapPoint,
    pub radius_m: f32,
    pub stone_count: usize,
}

#[derive(Debug, Clone)]
pub struct SettlementPlan {
    pub buildings: Vec<PlacedBuilding>,
    pub yards: Vec<FencedYard>,
    pub paths: Vec<PathStrip>,
    pub site12_rampart: Site12RampartPlan,
    pub crop_fields: Vec<CropField>,
    pub beehives: Vec<BeehivePlacement>,
    pub cremation_settings: Vec<CremationStoneSetting>,
}

pub fn plan_settlement(sampler: &TerrainSampler) -> SettlementPlan {
    let marks = landmarks();

    // 1. Walkable boardwalks, Site 3b track, drainage ditches, boat jetty & Pustelnia causeway
    let paths = vec![
        PathStrip {
            id: "boardwalk-main-spine",
            kind: PathKind::Boardwalk,
            width_m: 2.8,
            points: vec![
                MapPoint::new(-150.0, -124.0),
                MapPoint::new(-138.0, -96.0),
                MapPoint::new(-126.0, -68.0),
                MapPoint::new(-114.0, -40.0),
                MapPoint::new(-100.0, -14.0),
                MapPoint::new(-91.0, 10.0),
                MapPoint::new(-78.0, 34.0),
                MapPoint::new(-64.0, 56.0),
                MapPoint::new(-54.0, 76.0),
            ],
        },
        PathStrip {
            id: "boardwalk-noble-branch",
            kind: PathKind::Boardwalk,
            width_m: 2.3,
            points: vec![
                MapPoint::new(-114.0, -40.0),
                MapPoint::new(-129.0, -34.0),
                MapPoint::new(-142.8, -29.0),
            ],
        },
        PathStrip {
            id: "boardwalk-west-podgrodzie",
            kind: PathKind::Boardwalk,
            width_m: 2.2,
            points: vec![
                MapPoint::new(-138.0, -96.0),
                MapPoint::new(-156.0, -84.0),
                MapPoint::new(-166.0, -62.0),
            ],
        },
        PathStrip {
            id: "boardwalk-kluczysko-approach",
            kind: PathKind::Boardwalk,
            width_m: 2.2,
            points: vec![
                MapPoint::new(-91.0, 10.0),
                MapPoint::new(-103.0, 19.0),
                MapPoint::new(-115.0, 29.0),
            ],
        },
        PathStrip {
            id: "kluczysko-boat-jetty",
            kind: PathKind::TimberJetty,
            width_m: 2.6,
            points: vec![
                MapPoint::new(-115.0, 29.0),
                MapPoint::new(-122.0, 38.0),
                MapPoint::new(-129.0, 47.0),
            ],
        },
        PathStrip {
            id: "targowisko-rynsztok-west",
            kind: PathKind::DrainageDitch,
            width_m: 1.1,
            points: vec![
                MapPoint::new(-108.0, 4.0),
                MapPoint::new(-118.0, 18.0),
                MapPoint::new(-128.0, 34.0),
            ],
        },
        PathStrip {
            id: "targowisko-rynsztok-north",
            kind: PathKind::DrainageDitch,
            width_m: 1.0,
            points: vec![
                MapPoint::new(-94.0, 20.0),
                MapPoint::new(-104.0, 32.0),
                MapPoint::new(-112.0, 43.0),
            ],
        },
        PathStrip {
            id: "site3b-se-gate-track",
            kind: PathKind::DirtTrack,
            width_m: 2.6,
            points: vec![
                marks.lower_se_gate,
                MapPoint::new(112.0, 174.0),
                MapPoint::new(134.0, 194.0),
                MapPoint::new(149.0, 218.0),
                MapPoint::new(156.0, 234.0),
            ],
        },
        PathStrip {
            id: "site3b-pond-water-deck",
            kind: PathKind::TimberJetty,
            width_m: 2.4,
            points: vec![MapPoint::new(156.0, 234.0), MapPoint::new(161.5, 242.5)],
        },
        PathStrip {
            id: "site3b-to-site12-track",
            kind: PathKind::DirtTrack,
            width_m: 2.4,
            points: vec![
                MapPoint::new(156.0, 234.0),
                MapPoint::new(182.0, 224.0),
                MapPoint::new(218.0, 212.0),
                MapPoint::new(265.0, 200.0),
                MapPoint::new(292.0, 194.0),
            ],
        },
        PathStrip {
            id: "pustelnia-causeway",
            kind: PathKind::CausewayPilings,
            width_m: 2.4,
            points: vec![
                MapPoint::new(102.0, -172.0),
                MapPoint::new(136.0, -178.0),
                MapPoint::new(176.0, -182.0),
            ],
        },
    ];

    let mut buildings: Vec<PlacedBuilding> = Vec::new();
    let mut yards: Vec<FencedYard> = Vec::new();

    // 2. Targowisko Market & Craft Quarter (11 varied stalls + Smithy + Pottery Kiln)
    let market_specs: &[(&'static str, BuildingKind, MapPoint, f32, u8)] = &[
        // West curving arc facing east/southeast into plaza
        ("mkt-stall-01", BuildingKind::MarketStall, MapPoint::new(-110.0, -16.0), 1.24, 0),
        ("mkt-stall-02", BuildingKind::MarketStall, MapPoint::new(-107.0, -8.5), 1.15, 1),
        ("mkt-stall-03", BuildingKind::MarketStall, MapPoint::new(-103.5, -1.0), 1.05, 2),
        ("mkt-stall-04", BuildingKind::MarketStall, MapPoint::new(-100.5, 7.5), 0.88, 0),
        ("mkt-stall-05", BuildingKind::MarketStall, MapPoint::new(-114.5, -2.5), 1.38, 1),
        // East curving arc facing west/northwest into plaza (staying west of eastern shore palisade)
        ("mkt-stall-06", BuildingKind::MarketStall, MapPoint::new(-88.0, -18.0), -1.85, 2),
        ("mkt-stall-07", BuildingKind::MarketStall, MapPoint::new(-84.5, -10.5), -1.94, 0),
        ("mkt-stall-08", BuildingKind::MarketStall, MapPoint::new(-81.0, -2.5), -2.02, 1),
        ("mkt-stall-09", BuildingKind::MarketStall, MapPoint::new(-78.0, 5.5), -2.14, 2),
        ("mkt-stall-10", BuildingKind::MarketStall, MapPoint::new(-74.0, 14.0), -2.25, 0),
        // North trade stalls flanking bridge approach + artisan dwellings behind Smithy & Kiln
        ("mkt-stall-11", BuildingKind::MarketStall, MapPoint::new(-88.5, 24.5), 0.78, 1),
        ("mkt-stall-12", BuildingKind::MarketStall, MapPoint::new(-94.0, -24.5), -0.45, 2),
        // Craft quarter: Blacksmith Smithy & Potter's Shed/Kiln firmly on plaza terrace
        ("targowisko-smithy", BuildingKind::Smithy, MapPoint::new(-72.0, 26.0), -2.20, 0),
        ("targowisko-pottery-kiln", BuildingKind::PotteryKiln, MapPoint::new(-114.0, 3.0), 0.72, 0),
        ("targowisko-smith-house", BuildingKind::LogHouse, MapPoint::new(-64.0, 14.0), -1.78, 1),
        ("targowisko-potter-house", BuildingKind::LogHouse, MapPoint::new(-124.0, -5.0), 0.92, 2),
    ];

    for &(id, kind, pt, yaw, variant) in market_specs {
        try_place(
            sampler,
            &paths,
            &mut buildings,
            id,
            District::Targowisko,
            kind,
            pt,
            yaw,
            variant,
            false,
        );
    }

    // 3. Noble Zagroda (prominent palisaded compound west of Targowisko)
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "noble-hall",
        District::NobleZagroda,
        BuildingKind::NobleHall,
        MapPoint::new(-166.0, -28.0),
        0.24,
        0,
        false,
    );
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "noble-granary",
        District::NobleZagroda,
        BuildingKind::Granary,
        MapPoint::new(-155.0, -16.5),
        -0.36,
        0,
        false,
    );
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "noble-stables",
        District::NobleZagroda,
        BuildingKind::Barn,
        MapPoint::new(-157.0, -40.0),
        0.44,
        1,
        false,
    );
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "noble-retainers-house",
        District::NobleZagroda,
        BuildingKind::LogHouse,
        MapPoint::new(-174.0, -17.0),
        -0.54,
        2,
        false,
    );
    yards.push(FencedYard {
        id: "noble-zagroda-palisade",
        district: District::NobleZagroda,
        corners: vec![
            MapPoint::new(-145.0, -45.5),
            MapPoint::new(-144.0, -11.5),
            MapPoint::new(-179.0, -10.5),
            MapPoint::new(-182.0, -43.0),
        ],
        gate_side: 0,
        is_palisade: true,
        haystack: Some(MapPoint::new(-164.0, -16.5)),
        woodpile: Some((MapPoint::new(-173.5, -38.5), 0.25)),
        garden_plot: None,
    });

    // 4. Podgrodzie Organic Fenced Homestead Yards (15 yards, 21 log houses, 14 outbuildings)
    struct HomesteadDef {
        id: &'static str,
        house_id: &'static str,
        house_pos: MapPoint,
        yaw: f32,
        second_house: Option<(&'static str, MapPoint, f32)>,
        outbuilding: Option<(&'static str, BuildingKind, MapPoint, f32)>,
        yard_half_w: f32,
        yard_half_d: f32,
        yard_center: MapPoint,
        gate_side: usize,
        has_garden: bool,
    }

    let podgrodzie_yards: &[HomesteadDef] = &[
        // East side of main boardwalk spine (hugging gentle ridge toward eastern palisade)
        HomesteadDef {
            id: "pod-yard-01",
            house_id: "pod-house-01",
            house_pos: MapPoint::new(-102.0, -42.0),
            yaw: -0.44,
            second_house: None,
            outbuilding: Some(("pod-barn-01", BuildingKind::Barn, MapPoint::new(-91.5, -36.5), -0.52)),
            yard_half_w: 11.5,
            yard_half_d: 8.5,
            yard_center: MapPoint::new(-96.5, -39.0),
            gate_side: 3,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-02",
            house_id: "pod-house-02",
            house_pos: MapPoint::new(-78.0, -34.0),
            yaw: -1.18,
            second_house: None,
            outbuilding: Some(("pod-gran-02", BuildingKind::Granary, MapPoint::new(-68.0, -28.0), -0.34)),
            yard_half_w: 10.5,
            yard_half_d: 8.0,
            yard_center: MapPoint::new(-73.0, -31.0),
            gate_side: 3,
            has_garden: false,
        },
        HomesteadDef {
            id: "pod-yard-03",
            house_id: "pod-house-03",
            house_pos: MapPoint::new(-113.0, -64.0),
            yaw: -0.48,
            second_house: Some(("pod-house-03b", MapPoint::new(-100.5, -60.0), 0.94)),
            outbuilding: Some(("pod-barn-03", BuildingKind::Barn, MapPoint::new(-106.0, -51.5), -0.44)),
            yard_half_w: 10.5,
            yard_half_d: 9.5,
            yard_center: MapPoint::new(-105.5, -58.5),
            gate_side: 3,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-04",
            house_id: "pod-house-04",
            house_pos: MapPoint::new(-85.0, -58.0),
            yaw: 0.78,
            second_house: None,
            outbuilding: Some(("pod-gran-04", BuildingKind::Granary, MapPoint::new(-74.0, -52.5), -0.18)),
            yard_half_w: 11.0,
            yard_half_d: 8.5,
            yard_center: MapPoint::new(-79.5, -55.0),
            gate_side: 3,
            has_garden: false,
        },
        HomesteadDef {
            id: "pod-yard-05",
            house_id: "pod-house-05",
            house_pos: MapPoint::new(-122.0, -86.0),
            yaw: -1.24,
            second_house: Some(("pod-house-05b", MapPoint::new(-109.5, -82.0), -0.42)),
            outbuilding: Some(("pod-barn-05", BuildingKind::Barn, MapPoint::new(-115.0, -74.5), -0.46)),
            yard_half_w: 9.0,
            yard_half_d: 9.5,
            yard_center: MapPoint::new(-114.5, -82.0),
            gate_side: 3,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-06",
            house_id: "pod-house-06",
            house_pos: MapPoint::new(-95.0, -80.0),
            yaw: 0.86,
            second_house: None,
            outbuilding: Some(("pod-barn-06", BuildingKind::Barn, MapPoint::new(-84.0, -76.5), -0.26)),
            yard_half_w: 11.0,
            yard_half_d: 8.5,
            yard_center: MapPoint::new(-89.5, -78.5),
            gate_side: 3,
            has_garden: false,
        },
        HomesteadDef {
            id: "pod-yard-07",
            house_id: "pod-house-07",
            house_pos: MapPoint::new(-75.0, -92.0),
            yaw: -0.19,
            second_house: None,
            outbuilding: Some(("pod-gran-07", BuildingKind::Granary, MapPoint::new(-77.5, -103.0), -0.24)),
            yard_half_w: 9.5,
            yard_half_d: 10.5,
            yard_center: MapPoint::new(-76.5, -97.5),
            gate_side: 3,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-08",
            house_id: "pod-house-08",
            house_pos: MapPoint::new(-132.0, -112.0),
            yaw: -0.46,
            second_house: Some(("pod-house-08b", MapPoint::new(-119.0, -106.0), -0.38)),
            outbuilding: Some(("pod-barn-08", BuildingKind::Barn, MapPoint::new(-125.0, -121.0), -0.41)),
            yard_half_w: 12.5,
            yard_half_d: 10.5,
            yard_center: MapPoint::new(-125.5, -113.0),
            gate_side: 3,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-09",
            house_id: "pod-house-09",
            house_pos: MapPoint::new(-103.0, -106.0),
            yaw: -0.28,
            second_house: None,
            outbuilding: Some(("pod-gran-09", BuildingKind::Granary, MapPoint::new(-94.0, -115.0), -0.32)),
            yard_half_w: 10.5,
            yard_half_d: 9.5,
            yard_center: MapPoint::new(-98.5, -110.5),
            gate_side: 3,
            has_garden: false,
        },
        // West side of main boardwalk spine (hugging west lane & sloping gently toward west pastures)
        HomesteadDef {
            id: "pod-yard-10",
            house_id: "pod-house-10",
            house_pos: MapPoint::new(-132.0, -52.0),
            yaw: 0.36,
            second_house: None,
            outbuilding: Some(("pod-barn-10", BuildingKind::Barn, MapPoint::new(-144.0, -56.0), 0.44)),
            yard_half_w: 11.5,
            yard_half_d: 8.5,
            yard_center: MapPoint::new(-138.0, -54.0),
            gate_side: 1,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-11",
            house_id: "pod-house-11",
            house_pos: MapPoint::new(-142.0, -72.0),
            yaw: 0.42,
            second_house: Some(("pod-house-11b", MapPoint::new(-155.0, -68.0), 0.56)),
            outbuilding: Some(("pod-gran-11", BuildingKind::Granary, MapPoint::new(-149.0, -79.5), 0.38)),
            yard_half_w: 9.0,
            yard_half_d: 7.4,
            yard_center: MapPoint::new(-146.0, -72.0),
            gate_side: 1,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-12",
            house_id: "pod-house-12",
            house_pos: MapPoint::new(-176.0, -62.0),
            yaw: 0.68,
            second_house: None,
            outbuilding: Some(("pod-barn-12", BuildingKind::Barn, MapPoint::new(-185.0, -72.0), 0.62)),
            yard_half_w: 10.5,
            yard_half_d: 10.0,
            yard_center: MapPoint::new(-180.5, -67.0),
            gate_side: 1,
            has_garden: false,
        },
        HomesteadDef {
            id: "pod-yard-13",
            house_id: "pod-house-13",
            house_pos: MapPoint::new(-165.0, -96.0),
            yaw: 0.54,
            second_house: Some(("pod-house-13b", MapPoint::new(-178.0, -91.0), 0.48)),
            outbuilding: Some(("pod-barn-13", BuildingKind::Barn, MapPoint::new(-170.0, -106.0), 0.50)),
            yard_half_w: 12.5,
            yard_half_d: 10.5,
            yard_center: MapPoint::new(-171.0, -98.0),
            gate_side: 1,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-14",
            house_id: "pod-house-14",
            house_pos: MapPoint::new(-156.0, -114.0),
            yaw: 0.38,
            second_house: None,
            outbuilding: Some(("pod-gran-14", BuildingKind::Granary, MapPoint::new(-167.0, -122.0), 0.32)),
            yard_half_w: 9.5,
            yard_half_d: 8.6,
            yard_center: MapPoint::new(-164.5, -118.0),
            gate_side: 1,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-15",
            house_id: "pod-house-15",
            house_pos: MapPoint::new(-140.0, -134.0),
            yaw: -0.26,
            second_house: Some(("pod-house-15b", MapPoint::new(-126.0, -136.0), -0.94)),
            outbuilding: Some(("pod-barn-15", BuildingKind::Barn, MapPoint::new(-133.0, -144.0), -0.32)),
            yard_half_w: 12.5,
            yard_half_d: 9.5,
            yard_center: MapPoint::new(-133.0, -138.0),
            gate_side: 0,
            has_garden: false,
        },
        // Expanded Podgrodzie South & West homestead yards matching ~420-500 complex population
        HomesteadDef {
            id: "pod-yard-16",
            house_id: "pod-house-16",
            house_pos: MapPoint::new(-112.0, -128.0),
            yaw: 0.64,
            second_house: Some(("pod-house-16b", MapPoint::new(-100.0, -132.0), -0.48)),
            outbuilding: Some(("pod-gran-16", BuildingKind::Granary, MapPoint::new(-106.0, -120.0), 0.52)),
            yard_half_w: 11.5,
            yard_half_d: 9.5,
            yard_center: MapPoint::new(-106.0, -128.0),
            gate_side: 3,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-17",
            house_id: "pod-house-17",
            house_pos: MapPoint::new(-84.0, -124.0),
            yaw: -0.82,
            second_house: None,
            outbuilding: Some(("pod-barn-17", BuildingKind::Barn, MapPoint::new(-73.0, -120.0), -0.68)),
            yard_half_w: 10.5,
            yard_half_d: 8.5,
            yard_center: MapPoint::new(-78.5, -122.0),
            gate_side: 3,
            has_garden: false,
        },
        HomesteadDef {
            id: "pod-yard-18",
            house_id: "pod-house-18",
            house_pos: MapPoint::new(-158.0, -138.0),
            yaw: 0.72,
            second_house: Some(("pod-house-18b", MapPoint::new(-169.0, -142.0), 0.36)),
            outbuilding: Some(("pod-barn-18", BuildingKind::Barn, MapPoint::new(-161.0, -149.0), 0.58)),
            yard_half_w: 12.0,
            yard_half_d: 9.5,
            yard_center: MapPoint::new(-163.0, -143.0),
            gate_side: 1,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-19",
            house_id: "pod-house-19",
            house_pos: MapPoint::new(-188.0, -116.0),
            yaw: 1.08,
            second_house: Some(("pod-house-19b", MapPoint::new(-196.0, -104.0), 0.52)),
            outbuilding: Some(("pod-gran-19", BuildingKind::Granary, MapPoint::new(-183.0, -106.0), 0.84)),
            yard_half_w: 11.5,
            yard_half_d: 10.0,
            yard_center: MapPoint::new(-190.0, -110.0),
            gate_side: 1,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-20",
            house_id: "pod-house-20",
            house_pos: MapPoint::new(-196.0, -68.0),
            yaw: 0.94,
            second_house: None,
            outbuilding: Some(("pod-barn-20", BuildingKind::Barn, MapPoint::new(-204.0, -58.0), 0.62)),
            yard_half_w: 10.5,
            yard_half_d: 9.0,
            yard_center: MapPoint::new(-200.0, -63.0),
            gate_side: 1,
            has_garden: false,
        },
        HomesteadDef {
            id: "pod-yard-21",
            house_id: "pod-house-21",
            house_pos: MapPoint::new(-146.0, -155.0),
            yaw: -0.58,
            second_house: Some(("pod-house-21b", MapPoint::new(-132.0, -157.0), 0.44)),
            outbuilding: Some(("pod-barn-21", BuildingKind::Barn, MapPoint::new(-139.0, -165.0), -0.24)),
            yard_half_w: 12.5,
            yard_half_d: 9.0,
            yard_center: MapPoint::new(-139.0, -159.0),
            gate_side: 0,
            has_garden: true,
        },
        HomesteadDef {
            id: "pod-yard-22",
            house_id: "pod-house-22",
            house_pos: MapPoint::new(-114.0, -152.0),
            yaw: -0.96,
            second_house: None,
            outbuilding: Some(("pod-gran-22", BuildingKind::Granary, MapPoint::new(-105.0, -160.0), -0.44)),
            yard_half_w: 10.5,
            yard_half_d: 8.5,
            yard_center: MapPoint::new(-109.5, -156.0),
            gate_side: 0,
            has_garden: false,
        },
    ];

    for (idx, yd) in podgrodzie_yards.iter().enumerate() {
        let variant = (idx % 3) as u8;
        try_place(
            sampler,
            &paths,
            &mut buildings,
            yd.house_id,
            District::Podgrodzie,
            BuildingKind::LogHouse,
            yd.house_pos,
            yd.yaw,
            variant,
            false,
        );
        if let Some((h2_id, h2_pos, h2_yaw)) = yd.second_house {
            try_place(
                sampler,
                &paths,
                &mut buildings,
                h2_id,
                District::Podgrodzie,
                BuildingKind::LogHouse,
                h2_pos,
                h2_yaw,
                (variant + 1) % 3,
                false,
            );
        }
        if let Some((ob_id, ob_kind, ob_pos, ob_yaw)) = yd.outbuilding {
            try_place(
                sampler,
                &paths,
                &mut buildings,
                ob_id,
                District::Podgrodzie,
                ob_kind,
                ob_pos,
                ob_yaw,
                variant,
                false,
            );
        }

        let corners = rotated_rect_corners(yd.yard_center, yd.yard_half_w, yd.yard_half_d, yd.yaw);
        let haystack_candidates = [
            offset_local(yd.yard_center, yd.yaw, yd.yard_half_w * 0.56, -yd.yard_half_d * 0.48),
            offset_local(yd.yard_center, yd.yaw, -yd.yard_half_w * 0.56, -yd.yard_half_d * 0.48),
            offset_local(yd.yard_center, yd.yaw, yd.yard_half_w * 0.56, yd.yard_half_d * 0.48),
            offset_local(yd.yard_center, yd.yaw, -yd.yard_half_w * 0.56, yd.yard_half_d * 0.48),
            offset_local(yd.yard_center, yd.yaw, 0.0, -yd.yard_half_d * 0.62),
        ];
        let haystack = haystack_candidates.into_iter().find(|&cand| {
            !sampler.is_water(cand)
                && buildings.iter().all(|b| {
                    let min_clear = b.kind.spec().width_m.max(b.kind.spec().depth_m) * 0.55;
                    cand.distance_to(b.center) >= min_clear
                })
        });
        let woodpile = Some((
            offset_local(
                yd.yard_center,
                yd.yaw,
                -yd.yard_half_w * 0.58,
                yd.yard_half_d * 0.48,
            ),
            yd.yaw,
        ));
        let garden_plot = if yd.has_garden {
            Some((
                offset_local(
                    yd.yard_center,
                    yd.yaw,
                    0.0,
                    yd.yard_half_d * 0.56,
                ),
                yd.yaw,
            ))
        } else {
            None
        };

        yards.push(FencedYard {
            id: yd.id,
            district: District::Podgrodzie,
            corners: corners.to_vec(),
            gate_side: yd.gate_side,
            is_palisade: false,
            haystack,
            woodpile,
            garden_plot,
        });
    }

    // 5. Outlying Satellite Farmsteads (6 satellite farmstead clusters around the lakes & fields)
    let outlying: &[(&'static str, &'static str, MapPoint, BuildingKind, MapPoint, f32)] = &[
        (
            "outlying-house-sw",
            "outlying-barn-sw",
            MapPoint::new(-192.0, -146.0),
            BuildingKind::Barn,
            MapPoint::new(-182.0, -156.0),
            0.52,
        ),
        (
            "outlying-house-west",
            "outlying-gran-west",
            MapPoint::new(-214.0, -82.0),
            BuildingKind::Granary,
            MapPoint::new(-205.0, -91.0),
            0.78,
        ),
        (
            "outlying-house-south",
            "outlying-barn-south",
            MapPoint::new(-94.0, -148.0),
            BuildingKind::Barn,
            MapPoint::new(-83.0, -155.0),
            -0.64,
        ),
        (
            "outlying-house-se-shore",
            "outlying-barn-se-shore",
            MapPoint::new(-74.0, -140.0),
            BuildingKind::Barn,
            MapPoint::new(-68.0, -151.0),
            -1.15,
        ),
        (
            "outlying-house-kluczysko-west",
            "outlying-gran-kluczysko-west",
            MapPoint::new(-238.0, 166.0),
            BuildingKind::Granary,
            MapPoint::new(-248.0, 174.0),
            0.46,
        ),
        (
            "outlying-house-czajewszczyzna",
            "outlying-barn-czajewszczyzna",
            MapPoint::new(236.0, 224.0),
            BuildingKind::Barn,
            MapPoint::new(244.0, 234.0),
            -1.36,
        ),
    ];

    for (idx, &(hid, oid, hpos, okind, opos, yaw)) in outlying.iter().enumerate() {
        try_place(
            sampler,
            &paths,
            &mut buildings,
            hid,
            District::OutlyingFarmstead,
            BuildingKind::LogHouse,
            hpos,
            yaw,
            (idx % 3) as u8,
            false,
        );
        try_place(
            sampler,
            &paths,
            &mut buildings,
            oid,
            District::OutlyingFarmstead,
            okind,
            opos,
            yaw + 0.14,
            (idx % 3) as u8,
            false,
        );
        let center = MapPoint::new((hpos.east_m + opos.east_m) * 0.5, (hpos.north_m + opos.north_m) * 0.5);
        let haystack_candidates = [
            offset_local(center, yaw, 6.2, 4.2),
            offset_local(center, yaw, -6.2, 4.2),
            offset_local(center, yaw, 6.2, -4.2),
            offset_local(center, yaw, -6.2, -4.2),
        ];
        let haystack = haystack_candidates.into_iter().find(|&cand| {
            !sampler.is_water(cand)
                && buildings.iter().all(|b| {
                    let min_clear = b.kind.spec().width_m.max(b.kind.spec().depth_m) * 0.55;
                    cand.distance_to(b.center) >= min_clear
                })
        });
        yards.push(FencedYard {
            id: match idx {
                0 => "outlying-yard-sw",
                1 => "outlying-yard-west",
                2 => "outlying-yard-south",
                3 => "outlying-yard-se-shore",
                4 => "outlying-yard-kluczysko-west",
                _ => "outlying-yard-czajewszczyzna",
            },
            district: District::OutlyingFarmstead,
            corners: rotated_rect_corners(center, 11.5, 9.5, yaw).to_vec(),
            gate_side: 0,
            is_palisade: false,
            haystack,
            woodpile: Some((offset_local(center, yaw, -6.5, -4.0), yaw)),
            garden_plot: Some((offset_local(center, yaw, -4.5, 5.2), yaw)),
        });
    }

    // 6. Site 3b Eastern Multi-Homestead Settlement (13 log dwellings + 8 outbuildings around kettle pond)
    let site3b_specs: &[(&'static str, BuildingKind, MapPoint, f32, u8)] = &[
        // South & SW arc looking toward the kettle pond (164, 247)
        ("site3b-house-01", BuildingKind::LogHouse, MapPoint::new(136.0, 224.0), 0.62, 0),
        ("site3b-house-02", BuildingKind::LogHouse, MapPoint::new(146.0, 200.0), 0.34, 1),
        ("site3b-house-03", BuildingKind::LogHouse, MapPoint::new(164.0, 198.0), -0.18, 2),
        ("site3b-house-04", BuildingKind::LogHouse, MapPoint::new(182.0, 204.0), -0.44, 0),
        ("site3b-house-05", BuildingKind::LogHouse, MapPoint::new(196.0, 228.0), -1.12, 1),
        // East & North arc encircling the kettle pond
        ("site3b-house-06", BuildingKind::LogHouse, MapPoint::new(202.0, 250.0), -1.48, 2),
        ("site3b-house-07", BuildingKind::LogHouse, MapPoint::new(192.0, 272.0), -2.24, 0),
        ("site3b-house-08", BuildingKind::LogHouse, MapPoint::new(168.0, 282.0), 2.86, 1),
        ("site3b-house-09", BuildingKind::LogHouse, MapPoint::new(138.0, 260.0), 1.32, 2),
        // Outer eastern saddle homesteads linking toward Site 12
        ("site3b-house-10", BuildingKind::LogHouse, MapPoint::new(198.0, 188.0), -0.74, 1),
        ("site3b-house-11", BuildingKind::LogHouse, MapPoint::new(216.0, 194.0), -0.32, 2),
        ("site3b-house-12", BuildingKind::LogHouse, MapPoint::new(220.0, 246.0), -1.62, 0),
        ("site3b-house-13", BuildingKind::LogHouse, MapPoint::new(152.0, 284.0), 2.48, 1),
        // 8 outbuildings paired organically behind dwellings
        ("site3b-barn-01", BuildingKind::Barn, MapPoint::new(127.0, 214.0), 0.58, 0),
        ("site3b-gran-02", BuildingKind::Granary, MapPoint::new(155.0, 188.0), 0.16, 1),
        ("site3b-barn-03", BuildingKind::Barn, MapPoint::new(176.0, 190.0), -0.36, 0),
        ("site3b-barn-04", BuildingKind::Barn, MapPoint::new(208.0, 236.0), -1.28, 1),
        ("site3b-gran-05", BuildingKind::Granary, MapPoint::new(182.0, 284.0), -2.42, 0),
        ("site3b-barn-06", BuildingKind::Barn, MapPoint::new(146.0, 276.0), 2.15, 1),
        ("site3b-gran-07", BuildingKind::Granary, MapPoint::new(209.0, 182.0), -0.52, 0),
        ("site3b-barn-08", BuildingKind::Barn, MapPoint::new(226.0, 258.0), -1.44, 1),
    ];

    for &(id, kind, pt, yaw, variant) in site3b_specs {
        try_place(
            sampler,
            &paths,
            &mut buildings,
            id,
            District::Site3b,
            kind,
            pt,
            yaw,
            variant,
            false,
        );
    }

    // Site 3b fenced livestock pens & yard stacks
    yards.push(FencedYard {
        id: "site3b-yard-south",
        district: District::Site3b,
        corners: rotated_rect_corners(MapPoint::new(170.0, 194.0), 14.0, 8.0, -0.26).to_vec(),
        gate_side: 0,
        is_palisade: false,
        haystack: Some(MapPoint::new(169.0, 206.0)),
        woodpile: Some((MapPoint::new(153.0, 196.0), 0.2)),
        garden_plot: None,
    });
    yards.push(FencedYard {
        id: "site3b-yard-east",
        district: District::Site3b,
        corners: rotated_rect_corners(MapPoint::new(199.0, 240.0), 10.5, 12.0, -1.30).to_vec(),
        gate_side: 3,
        is_palisade: false,
        haystack: Some(MapPoint::new(192.0, 244.0)),
        woodpile: Some((MapPoint::new(203.0, 260.0), -1.4)),
        garden_plot: None,
    });

    // 7. Outpost Watchtowers (Lake Jegłówek pile-supported island + west promontory + eastern ridge)
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "watchtower-jeglowek-island",
        District::Outpost,
        BuildingKind::Watchtower,
        marks.jeglowek_watchtower_island,
        0.35,
        0,
        true,
    );
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "watchtower-jeglowek-point",
        District::Outpost,
        BuildingKind::Watchtower,
        MapPoint::new(4.0, 410.0),
        -0.42,
        1,
        false,
    );
    try_place(
        sampler,
        &paths,
        &mut buildings,
        "watchtower-eastern-ridge",
        District::Outpost,
        BuildingKind::Watchtower,
        MapPoint::new(255.0, 322.0),
        -0.68,
        0,
        false,
    );

    // 8. Site 12 Eastern Stone-Earth Rampart (Czajewszczyzna) spanning Lake Szurpiły -> Lake Jegłówek
    let site12_rampart = build_site12_rampart();

    // 9. Extensive Patchwork Cleared Agricultural Strip Fields (30 strips: barley, rye, oats &
    //    ploughed three-field fallow — scaled realistically for ~400-500 residents of 1270 Szurpiły).
    let crop_fields = vec![
        // Southwest & West slopes behind Podgrodzie
        CropField {
            center: MapPoint::new(-228.0, -138.0),
            width_m: 40.0,
            depth_m: 22.0,
            yaw_rad: 0.34,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-256.0, -108.0),
            width_m: 38.0,
            depth_m: 22.0,
            yaw_rad: 0.48,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(-214.0, -172.0),
            width_m: 36.0,
            depth_m: 21.0,
            yaw_rad: 0.22,
            crop: CropKind::Oats,
        },
        CropField {
            center: MapPoint::new(-268.0, -148.0),
            width_m: 36.0,
            depth_m: 20.0,
            yaw_rad: 0.42,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(-244.0, -76.0),
            width_m: 34.0,
            depth_m: 18.0,
            yaw_rad: 0.56,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-296.0, -98.0),
            width_m: 40.0,
            depth_m: 22.0,
            yaw_rad: 0.46,
            crop: CropKind::Oats,
        },
        CropField {
            center: MapPoint::new(-308.0, -138.0),
            width_m: 42.0,
            depth_m: 22.0,
            yaw_rad: 0.38,
            crop: CropKind::Fallow,
        },
        CropField {
            center: MapPoint::new(-252.0, -184.0),
            width_m: 38.0,
            depth_m: 22.0,
            yaw_rad: 0.28,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-298.0, -190.0),
            width_m: 36.0,
            depth_m: 20.0,
            yaw_rad: 0.32,
            crop: CropKind::Rye,
        },
        // Extensive southern agricultural terraces below Podgrodzie (2 tiers of strip fields)
        CropField {
            center: MapPoint::new(-168.0, -186.0),
            width_m: 38.0,
            depth_m: 20.0,
            yaw_rad: -0.18,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-122.0, -188.0),
            width_m: 36.0,
            depth_m: 20.0,
            yaw_rad: -0.28,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(-82.0, -184.0),
            width_m: 32.0,
            depth_m: 19.0,
            yaw_rad: -0.36,
            crop: CropKind::Oats,
        },
        CropField {
            center: MapPoint::new(-214.0, -218.0),
            width_m: 40.0,
            depth_m: 22.0,
            yaw_rad: 0.14,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(-164.0, -220.0),
            width_m: 40.0,
            depth_m: 22.0,
            yaw_rad: -0.12,
            crop: CropKind::Oats,
        },
        CropField {
            center: MapPoint::new(-116.0, -222.0),
            width_m: 38.0,
            depth_m: 22.0,
            yaw_rad: -0.22,
            crop: CropKind::Fallow,
        },
        CropField {
            center: MapPoint::new(-72.0, -218.0),
            width_m: 34.0,
            depth_m: 20.0,
            yaw_rad: -0.32,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-194.0, -254.0),
            width_m: 42.0,
            depth_m: 22.0,
            yaw_rad: 0.08,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-142.0, -256.0),
            width_m: 42.0,
            depth_m: 22.0,
            yaw_rad: -0.16,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(-92.0, -252.0),
            width_m: 36.0,
            depth_m: 20.0,
            yaw_rad: -0.26,
            crop: CropKind::Oats,
        },
        // Sunlit western hillside across Lake Kluczysko (visible in aerial, Podgrodzie, and Noble Zagroda views)
        CropField {
            center: MapPoint::new(-264.0, 146.0),
            width_m: 32.0,
            depth_m: 18.0,
            yaw_rad: 0.32,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-270.0, 192.0),
            width_m: 32.0,
            depth_m: 18.0,
            yaw_rad: 0.24,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(-244.0, 224.0),
            width_m: 32.0,
            depth_m: 18.0,
            yaw_rad: 0.44,
            crop: CropKind::Oats,
        },
        CropField {
            center: MapPoint::new(-312.0, 164.0),
            width_m: 34.0,
            depth_m: 19.0,
            yaw_rad: 0.26,
            crop: CropKind::Fallow,
        },
        CropField {
            center: MapPoint::new(-314.0, 200.0),
            width_m: 34.0,
            depth_m: 19.0,
            yaw_rad: 0.30,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(-292.0, 236.0),
            width_m: 34.0,
            depth_m: 19.0,
            yaw_rad: 0.38,
            crop: CropKind::Rye,
        },
        // Eastern agricultural slopes framing Site 3b & Site 12
        CropField {
            center: MapPoint::new(158.0, 152.0),
            width_m: 32.0,
            depth_m: 18.0,
            yaw_rad: -0.35,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(194.0, 158.0),
            width_m: 30.0,
            depth_m: 17.0,
            yaw_rad: -0.18,
            crop: CropKind::Rye,
        },
        CropField {
            center: MapPoint::new(232.0, 168.0),
            width_m: 28.0,
            depth_m: 16.0,
            yaw_rad: -0.46,
            crop: CropKind::Oats,
        },
        CropField {
            center: MapPoint::new(288.0, 224.0),
            width_m: 36.0,
            depth_m: 20.0,
            yaw_rad: -0.58,
            crop: CropKind::Barley,
        },
        CropField {
            center: MapPoint::new(304.0, 256.0),
            width_m: 36.0,
            depth_m: 20.0,
            yaw_rad: -0.48,
            crop: CropKind::Rye,
        },
    ];

    // 9b. Yotvingian Log-Hive Apiary (Pasieka Kłodowa — hollowed-log upright & horizontal hives
    //     for forest honey and beeswax, one of 1270 Szurpiły's signature trade exports).
    let beehives = vec![
        // Main sunny meadow apiary west of Targowisko & north of Noble Zagroda
        BeehivePlacement {
            id: "beehive-main-01",
            center: MapPoint::new(-144.0, -4.5),
            yaw_rad: 0.42,
            is_horizontal: false,
        },
        BeehivePlacement {
            id: "beehive-main-02",
            center: MapPoint::new(-147.2, -3.6),
            yaw_rad: 0.52,
            is_horizontal: true,
        },
        BeehivePlacement {
            id: "beehive-main-03",
            center: MapPoint::new(-150.5, -2.5),
            yaw_rad: 0.35,
            is_horizontal: false,
        },
        BeehivePlacement {
            id: "beehive-main-04",
            center: MapPoint::new(-153.8, -1.8),
            yaw_rad: 0.48,
            is_horizontal: false,
        },
        BeehivePlacement {
            id: "beehive-main-05",
            center: MapPoint::new(-145.6, -0.8),
            yaw_rad: 0.60,
            is_horizontal: true,
        },
        BeehivePlacement {
            id: "beehive-main-06",
            center: MapPoint::new(-149.2, 0.2),
            yaw_rad: 0.30,
            is_horizontal: false,
        },
        BeehivePlacement {
            id: "beehive-main-07",
            center: MapPoint::new(-152.5, 1.0),
            yaw_rad: 0.45,
            is_horizontal: true,
        },
        // Eastern orchard/forest-edge hives near Site 3b
        BeehivePlacement {
            id: "beehive-site3b-01",
            center: MapPoint::new(212.0, 206.0),
            yaw_rad: -0.95,
            is_horizontal: false,
        },
        BeehivePlacement {
            id: "beehive-site3b-02",
            center: MapPoint::new(214.8, 208.2),
            yaw_rad: -0.82,
            is_horizontal: true,
        },
        BeehivePlacement {
            id: "beehive-site3b-03",
            center: MapPoint::new(217.2, 210.5),
            yaw_rad: -1.05,
            is_horizontal: false,
        },
    ];

    // 10. Mosiężysko Cremation Ground (Site 8a: subtle fieldstone rings & settings)
    let cremation_settings = vec![
        CremationStoneSetting {
            center: marks.mosiezysko,
            radius_m: 3.4,
            stone_count: 14,
        },
        CremationStoneSetting {
            center: MapPoint::new(marks.mosiezysko.east_m - 8.5, marks.mosiezysko.north_m + 4.5),
            radius_m: 2.6,
            stone_count: 11,
        },
        CremationStoneSetting {
            center: MapPoint::new(marks.mosiezysko.east_m + 7.5, marks.mosiezysko.north_m + 6.0),
            radius_m: 2.9,
            stone_count: 12,
        },
        CremationStoneSetting {
            center: MapPoint::new(marks.mosiezysko.east_m - 5.0, marks.mosiezysko.north_m - 7.5),
            radius_m: 2.2,
            stone_count: 10,
        },
        CremationStoneSetting {
            center: MapPoint::new(marks.mosiezysko.east_m + 9.0, marks.mosiezysko.north_m - 6.0),
            radius_m: 2.5,
            stone_count: 10,
        },
    ];

    SettlementPlan {
        buildings,
        yards,
        paths,
        site12_rampart,
        crop_fields,
        beehives,
        cremation_settings,
    }
}

#[allow(clippy::too_many_arguments)]
fn try_place(
    sampler: &TerrainSampler,
    paths: &[PathStrip],
    buildings: &mut Vec<PlacedBuilding>,
    id: &'static str,
    district: District,
    kind: BuildingKind,
    desired: MapPoint,
    yaw_rad: f32,
    variant: u8,
    pile_supported_over_water: bool,
) {
    let spec = kind.spec();
    // Try desired point first, then gentle radial spiral nudges if slope/water/corridor/overlap fails
    let mut chosen = desired;
    if !pile_supported_over_water && !is_valid_site(sampler, paths, buildings, desired, spec, yaw_rad)
    {
        'search: for ring in 1..=8 {
            let r = ring as f32 * 1.6;
            for step in 0..16 {
                let a = step as f32 * std::f32::consts::TAU / 16.0;
                let cand = MapPoint::new(desired.east_m + a.cos() * r, desired.north_m + a.sin() * r);
                if is_valid_site(sampler, paths, buildings, cand, spec, yaw_rad) {
                    chosen = cand;
                    break 'search;
                }
            }
        }
    }

    let seat = compute_foundation_seat(sampler, chosen, spec, yaw_rad);
    buildings.push(PlacedBuilding {
        id,
        district,
        kind,
        center: chosen,
        yaw_rad,
        variant,
        seat,
        pile_supported_over_water,
    });
}

fn is_valid_site(
    sampler: &TerrainSampler,
    paths: &[PathStrip],
    existing: &[PlacedBuilding],
    center: MapPoint,
    spec: crate::architecture::BuildingSpec,
    yaw_rad: f32,
) -> bool {
    if sampler.is_water(center) || sampler.slope_radians(center) > 0.45 {
        return false;
    }
    let fp = footprint_corners(
        center,
        spec.width_m * 0.5 + spec.plinth_margin_m,
        spec.depth_m * 0.5 + spec.plinth_margin_m,
        yaw_rad,
    );
    for c in fp {
        if sampler.is_water(c) {
            return false;
        }
    }

    let radius = (spec.width_m * 0.5).hypot(spec.depth_m * 0.5) * 0.68;
    for path in paths {
        if !matches!(path.kind, PathKind::Boardwalk | PathKind::DirtTrack) {
            continue;
        }
        for seg in path.points.windows(2) {
            let dist = point_to_segment_distance(center, seg[0], seg[1]);
            if dist < path.width_m * 0.5 + radius * 0.50 {
                return false;
            }
        }
    }

    for other in existing {
        let os = other.kind.spec();
        let ofp = footprint_corners(
            other.center,
            os.width_m * 0.5 + os.plinth_margin_m,
            os.depth_m * 0.5 + os.plinth_margin_m,
            other.yaw_rad,
        );
        if obbs_overlap(&fp, &ofp, 0.55) {
            return false;
        }
    }

    true
}

fn build_site12_rampart() -> Site12RampartPlan {
    // Runs from Lake Szurpiły north shore (252, 122) across Czajewszczyzna ridge to Lake Jegłówek (215, 398)
    let south_leg = [
        MapPoint::new(252.0, 122.0),
        MapPoint::new(258.0, 148.0),
        MapPoint::new(263.0, 174.0),
        MapPoint::new(264.6, 195.8),
    ];
    let north_leg = [
        MapPoint::new(265.4, 204.2),
        MapPoint::new(268.0, 232.0),
        MapPoint::new(267.0, 266.0),
        MapPoint::new(261.0, 302.0),
        MapPoint::new(248.0, 342.0),
        MapPoint::new(231.0, 376.0),
        MapPoint::new(215.0, 398.0),
    ];

    let mut spans = Vec::new();
    for seg in south_leg.windows(2) {
        spans.push(RampartSpan {
            a: seg[0],
            b: seg[1],
            base_height_m: 2.8,
            crown_extra_m: 0.0,
            thickness_m: 3.0,
            is_upper: false,
        });
    }
    for seg in north_leg.windows(2) {
        spans.push(RampartSpan {
            a: seg[0],
            b: seg[1],
            base_height_m: 2.8,
            crown_extra_m: 0.0,
            thickness_m: 3.0,
            is_upper: false,
        });
    }

    let gate = GateTowerSpec {
        id: "site12-czajewszczyzna-gate",
        center: MapPoint::new(265.0, 200.0),
        // GateTowerSpec passage runs along local +/-Z; rotate +PI/2 so passage aligns with East-West track
        yaw_rad: (-0.18_f32).atan2(1.0) + std::f32::consts::FRAC_PI_2,
        passage_width_m: 4.2,
        left_height_m: 5.6,
        right_height_m: 6.8,
        tower_depth_m: 3.6,
    };

    Site12RampartPlan { spans, gate }
}

fn rotated_rect_corners(center: MapPoint, hw: f32, hd: f32, yaw_rad: f32) -> [MapPoint; 4] {
    footprint_corners(center, hw, hd, yaw_rad)
}

fn offset_local(center: MapPoint, yaw_rad: f32, lx: f32, lz: f32) -> MapPoint {
    let cos = yaw_rad.cos();
    let sin = yaw_rad.sin();
    let wx = lx * cos + lz * sin;
    let wz = -lx * sin + lz * cos;
    MapPoint::new(center.east_m + wx, center.north_m - wz)
}

pub fn obbs_overlap(a: &[MapPoint; 4], b: &[MapPoint; 4], clearance_m: f32) -> bool {
    let axes = [
        edge_normal(a[0], a[1]),
        edge_normal(a[1], a[2]),
        edge_normal(b[0], b[1]),
        edge_normal(b[1], b[2]),
    ];
    for (ax, ay) in axes {
        let (min_a, max_a) = project_poly(a, ax, ay);
        let (min_b, max_b) = project_poly(b, ax, ay);
        if max_a + clearance_m <= min_b || max_b + clearance_m <= min_a {
            return false;
        }
    }
    true
}

fn edge_normal(p0: MapPoint, p1: MapPoint) -> (f32, f32) {
    let dx = p1.east_m - p0.east_m;
    let dy = p1.north_m - p0.north_m;
    let len = dx.hypot(dy).max(1e-5);
    (-dy / len, dx / len)
}

fn project_poly(poly: &[MapPoint; 4], ax: f32, ay: f32) -> (f32, f32) {
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for p in poly {
        let d = p.east_m * ax + p.north_m * ay;
        min_v = min_v.min(d);
        max_v = max_v.max(d);
    }
    (min_v, max_v)
}

pub fn point_to_segment_distance(p: MapPoint, a: MapPoint, b: MapPoint) -> f32 {
    let abx = b.east_m - a.east_m;
    let aby = b.north_m - a.north_m;
    let len_sq = abx * abx + aby * aby;
    if len_sq < 1e-6 {
        return p.distance_to(a);
    }
    let t = (((p.east_m - a.east_m) * abx + (p.north_m - a.north_m) * aby) / len_sq).clamp(0.0, 1.0);
    let proj = MapPoint::new(a.east_m + abx * t, a.north_m + aby * t);
    p.distance_to(proj)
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
    fn builds_complete_1270_settlement_scale_with_organic_non_grid_orientations() {
        let sampler = load_sampler();
        let plan = plan_settlement(&sampler);

        let stalls = plan
            .buildings
            .iter()
            .filter(|b| b.district == District::Targowisko && b.kind == BuildingKind::MarketStall)
            .count();
        assert!(
            (10..=12).contains(&stalls),
            "expected 10-12 Targowisko stalls, got {stalls}"
        );
        assert!(plan.buildings.iter().any(|b| b.kind == BuildingKind::Smithy));
        assert!(plan.buildings.iter().any(|b| b.kind == BuildingKind::PotteryKiln));

        let pod_houses = plan
            .buildings
            .iter()
            .filter(|b| {
                matches!(b.district, District::Podgrodzie | District::OutlyingFarmstead)
                    && b.kind == BuildingKind::LogHouse
            })
            .count();
        assert!(
            pod_houses >= 36,
            "expected >= 36 Podgrodzie + satellite log houses for 350-550 population, got {pod_houses}"
        );

        let pod_outbuildings = plan
            .buildings
            .iter()
            .filter(|b| {
                matches!(b.district, District::Podgrodzie | District::OutlyingFarmstead)
                    && matches!(b.kind, BuildingKind::Barn | BuildingKind::Granary)
            })
            .count();
        assert!(
            pod_outbuildings >= 24,
            "expected >= 24 Podgrodzie + satellite outbuildings, got {pod_outbuildings}"
        );

        let pod_yards = plan
            .yards
            .iter()
            .filter(|y| y.district == District::Podgrodzie)
            .count();
        assert!(
            pod_yards >= 20,
            "expected at least 20 fenced Podgrodzie homestead yards, got {pod_yards}"
        );

        assert!(plan
            .buildings
            .iter()
            .any(|b| b.district == District::NobleZagroda && b.kind == BuildingKind::NobleHall));
        assert!(plan
            .yards
            .iter()
            .any(|y| y.district == District::NobleZagroda && y.is_palisade));

        let site3b_houses = plan
            .buildings
            .iter()
            .filter(|b| b.district == District::Site3b && b.kind == BuildingKind::LogHouse)
            .count();
        assert!(
            (10..=15).contains(&site3b_houses),
            "expected 10-15 Site 3b log dwellings around kettle pond, got {site3b_houses}"
        );
        let site3b_outbuildings = plan
            .buildings
            .iter()
            .filter(|b| {
                b.district == District::Site3b
                    && matches!(b.kind, BuildingKind::Barn | BuildingKind::Granary)
            })
            .count();
        assert!(
            site3b_outbuildings >= 7,
            "expected >= 7 Site 3b outbuildings, got {site3b_outbuildings}"
        );

        let total_dwellings = plan
            .buildings
            .iter()
            .filter(|b| matches!(b.kind, BuildingKind::LogHouse | BuildingKind::NobleHall))
            .count();
        assert!(
            total_dwellings >= 52,
            "expected >= 52 total residential dwellings (~350-500 residents), got {total_dwellings}"
        );

        assert!(
            plan.site12_rampart.spans.len() >= 6,
            "Site 12 eastern stone-earth rampart must span between Lake Szurpiły and Lake Jegłówek"
        );
        assert!(plan.paths.iter().any(|p| p.kind == PathKind::TimberJetty));
        assert!(plan.paths.iter().any(|p| p.kind == PathKind::DrainageDitch));
        assert!(plan.paths.iter().any(|p| p.kind == PathKind::CausewayPilings));
        assert!(plan.cremation_settings.len() >= 4);
        assert!(
            plan.crop_fields.len() >= 12,
            "expected >= 12 arable crop fields framing the settlements, got {}",
            plan.crop_fields.len()
        );
        let watchtowers = plan
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Watchtower)
            .count();
        assert!(watchtowers >= 2, "expected Jegłówek and eastern ridge watchtowers");

        // Anti-grid check: houses must follow terrain contours and curved boardwalks, never rotation = 0 rows
        let houses: Vec<&PlacedBuilding> = plan
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::LogHouse)
            .collect();
        let near_zero = houses
            .iter()
            .filter(|b| b.yaw_rad.abs() < 0.05)
            .count();
        assert!(
            near_zero * 6 < houses.len(),
            "too many houses aligned to artificial yaw=0 grid ({near_zero}/{})",
            houses.len()
        );
        let angle_buckets: HashSet<i32> = houses
            .iter()
            .map(|b| (b.yaw_rad.to_degrees() / 18.0).round() as i32)
            .collect();
        assert!(
            angle_buckets.len() >= 6,
            "expected diverse organic house orientations (>=6 buckets), got {}",
            angle_buckets.len()
        );
    }

    #[test]
    fn enforces_zero_overlapping_building_footprints_and_safe_dry_terrain() {
        let sampler = load_sampler();
        let plan = plan_settlement(&sampler);
        assert!(!plan.buildings.is_empty(), "plan must contain buildings");

        let footprints: Vec<[MapPoint; 4]> = plan
            .buildings
            .iter()
            .map(|b| {
                let s = b.kind.spec();
                footprint_corners(
                    b.center,
                    s.width_m * 0.5 + s.plinth_margin_m,
                    s.depth_m * 0.5 + s.plinth_margin_m,
                    b.yaw_rad,
                )
            })
            .collect();

        for i in 0..plan.buildings.len() {
            let b = &plan.buildings[i];
            assert!(
                b.seat.footing_bottom_y <= b.seat.min_ground_y - 0.75,
                "{} footing floats",
                b.id
            );

            if !b.pile_supported_over_water {
                assert!(
                    !sampler.is_water(b.center),
                    "land building {} is submerged at {:?}",
                    b.id,
                    b.center
                );
                for c in footprints[i] {
                    assert!(
                        !sampler.is_water(c),
                        "land building {} corner {c:?} touches water",
                        b.id
                    );
                }
                let slope = sampler.slope_radians(b.center);
                assert!(
                    slope <= 0.48,
                    "building {} sits on too steep slope ({:.2} rad) at {:?}",
                    b.id,
                    slope,
                    b.center
                );
            }

            for j in (i + 1)..plan.buildings.len() {
                assert!(
                    !obbs_overlap(&footprints[i], &footprints[j], 0.35),
                    "buildings {} ({:?}) and {} ({:?}) overlap!",
                    b.id,
                    b.center,
                    plan.buildings[j].id,
                    plan.buildings[j].center
                );
            }
        }

        // Verify no yard haystack sits inside the Noble Zagroda retainers' house or any dwelling
        for yard in &plan.yards {
            if let Some(hay) = yard.haystack {
                for b in &plan.buildings {
                    let min_clear = b.kind.spec().width_m.min(b.kind.spec().depth_m) * 0.45;
                    assert!(
                        hay.distance_to(b.center) >= min_clear,
                        "yard {} haystack ({hay:?}) collides with building {} ({:?})",
                        yard.id,
                        b.id,
                        b.center
                    );
                }
            }
        }
    }

    #[test]
    fn keeps_walkable_boardwalk_and_road_corridors_clear_of_buildings() {
        let sampler = load_sampler();
        let plan = plan_settlement(&sampler);
        let main_paths: Vec<&PathStrip> = plan
            .paths
            .iter()
            .filter(|p| matches!(p.kind, PathKind::Boardwalk | PathKind::DirtTrack))
            .collect();
        assert!(
            main_paths.len() >= 2,
            "expected walkable boardwalk and Site 3b track corridors"
        );

        for b in &plan.buildings {
            let s = b.kind.spec();
            let radius = (s.width_m * 0.5).hypot(s.depth_m * 0.5) * 0.68;
            for path in &main_paths {
                for seg in path.points.windows(2) {
                    let dist = point_to_segment_distance(b.center, seg[0], seg[1]);
                    assert!(
                        dist >= path.width_m * 0.5 + radius * 0.45,
                        "building {} ({:?}) blocks walkable corridor '{}' (dist={:.2}m)",
                        b.id,
                        b.center,
                        path.id,
                        dist
                    );
                }
            }
        }
    }

    #[test]
    fn keeps_walkable_boardwalk_and_road_corridors_clear_of_yard_fences() {
        let sampler = load_sampler();
        let plan = plan_settlement(&sampler);
        let main_paths: Vec<&PathStrip> = plan
            .paths
            .iter()
            .filter(|p| matches!(p.kind, PathKind::Boardwalk | PathKind::DirtTrack))
            .collect();

        let mut worst_per_yard: std::collections::BTreeMap<(&'static str, &'static str), (f32, usize, MapPoint)> =
            std::collections::BTreeMap::new();
        for yard in &plan.yards {
            let n = yard.corners.len();
            let gate_half_m = if yard.is_palisade { 1.85 } else { 1.55 };
            for side in 0..n {
                let a = yard.corners[side];
                let b = yard.corners[(side + 1) % n];
                let len = a.distance_to(b);
                let spans: Vec<(MapPoint, MapPoint)> = if side == yard.gate_side && len > gate_half_m * 2.0 + 0.5 {
                    let g = gate_half_m / len;
                    let t1 = (0.5 - g).max(0.05);
                    let t2 = (0.5 + g).min(0.95);
                    let p1 = MapPoint::new(a.east_m + (b.east_m - a.east_m) * t1, a.north_m + (b.north_m - a.north_m) * t1);
                    let p2 = MapPoint::new(a.east_m + (b.east_m - a.east_m) * t2, a.north_m + (b.north_m - a.north_m) * t2);
                    vec![(a, p1), (p2, b)]
                } else {
                    vec![(a, b)]
                };
                for (sa, sb) in spans {
                    let steps = (sa.distance_to(sb) / 0.5).ceil().max(2.0) as usize;
                    for s in 0..=steps {
                        let t = s as f32 / steps as f32;
                        let pt = MapPoint::new(
                            sa.east_m + (sb.east_m - sa.east_m) * t,
                            sa.north_m + (sb.north_m - sa.north_m) * t,
                        );
                        for path in &main_paths {
                            let min_clear = path.width_m * 0.5 + 0.35;
                            for pseg in path.points.windows(2) {
                                let d = point_to_segment_distance(pt, pseg[0], pseg[1]);
                                if d < min_clear {
                                    worst_per_yard
                                        .entry((yard.id, path.id))
                                        .and_modify(|e| {
                                            if d < e.0 {
                                                *e = (d, side, pt);
                                            }
                                        })
                                        .or_insert((d, side, pt));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(
            worst_per_yard.is_empty(),
            "Found {} yard fences encroaching on walkable roads:\n{}",
            worst_per_yard.len(),
            worst_per_yard
                .into_iter()
                .map(|((yid, pid), (d, side, pt))| format!(
                    "  yard {yid} side {side} pt ({:.1},{:.1}) encroaches on '{pid}' (min_dist={d:.2}m)",
                    pt.east_m, pt.north_m
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn expands_crop_fields_and_places_beehives_on_dry_land_clear_of_buildings_and_forest() {
        let sampler = load_sampler();
        let plan = plan_settlement(&sampler);

        assert!(
            plan.crop_fields.len() >= 28,
            "expected >= 28 agricultural strip fields for 400-500 residents, got {}",
            plan.crop_fields.len()
        );
        assert!(
            plan.crop_fields.iter().any(|f| f.crop == CropKind::Fallow),
            "expected three-field ploughed fallow strips"
        );
        assert!(
            plan.beehives.len() >= 8,
            "expected >= 8 Yotvingian log beehives, got {}",
            plan.beehives.len()
        );

        let field_obbs: Vec<[MapPoint; 4]> = plan
            .crop_fields
            .iter()
            .map(|f| footprint_corners(f.center, f.width_m * 0.5, f.depth_m * 0.5, f.yaw_rad))
            .collect();
        for (i, field) in plan.crop_fields.iter().enumerate() {
            let corners = field_obbs[i];
            assert!(
                !sampler.is_water(field.center),
                "crop field at {:?} enters water",
                field.center
            );
            assert!(
                crate::forest::is_in_1270_clearing(field.center),
                "crop field at {:?} is not cleared of forest",
                field.center
            );
            for c in corners {
                assert!(
                    !sampler.is_water(c),
                    "crop field {:?} corner {:?} enters water",
                    field.center,
                    c
                );
                assert!(
                    crate::forest::is_in_1270_clearing(c),
                    "crop field {:?} corner {:?} is not cleared of forest",
                    field.center,
                    c
                );
            }
            for j in (i + 1)..plan.crop_fields.len() {
                assert!(
                    !obbs_overlap(&field_obbs[i], &field_obbs[j], 0.2),
                    "crop fields {:?} and {:?} overlap",
                    field.center,
                    plan.crop_fields[j].center
                );
            }
            for b in &plan.buildings {
                let bs = b.kind.spec();
                let b_obb = footprint_corners(b.center, bs.width_m * 0.5, bs.depth_m * 0.5, b.yaw_rad);
                assert!(
                    !obbs_overlap(&field_obbs[i], &b_obb, 0.5),
                    "crop field {:?} overlaps building {}",
                    field.center,
                    b.id
                );
            }
            for ring in &plan.cremation_settings {
                assert!(
                    field.center.distance_to(ring.center)
                        > field.width_m.max(field.depth_m) * 0.5 + 3.0,
                    "crop field {:?} overlaps cremation ring {:?}",
                    field.center,
                    ring.center
                );
            }
        }

        for (hi, hive) in plan.beehives.iter().enumerate() {
            assert!(
                !sampler.is_water(hive.center),
                "beehive {} sits in water at {:?}",
                hive.id,
                hive.center
            );
            assert!(
                crate::forest::is_in_1270_clearing(hive.center),
                "beehive {} is not in clearing at {:?}",
                hive.id,
                hive.center
            );
            for other in &plan.beehives[(hi + 1)..] {
                assert!(
                    hive.center.distance_to(other.center) >= 1.8,
                    "beehives {} and {} are too close",
                    hive.id,
                    other.id
                );
            }
            for b in &plan.buildings {
                let s = b.kind.spec();
                let min_d = s.width_m.max(s.depth_m) * 0.55 + 1.0;
                assert!(
                    hive.center.distance_to(b.center) >= min_d,
                    "beehive {} clips building {}",
                    hive.id,
                    b.id
                );
            }
        }
    }
}
