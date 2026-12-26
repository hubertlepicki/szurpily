use std::path::Path;

use crate::{coordinates::MapPoint, terrain::TerrainSampler};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NpcFaction {
    Yotvingian,
    Mazovian,
    Ruthenian,
    CaptiveLaborer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NpcRole {
    Chief,
    Blacksmith,
    Potter,
    Beekeeper,
    Merchant,
    NobleElder,
    Guard,
    RetinueWarrior,
    MountedWarrior,
    Villager,
    Child,
    FishermanPier,
    FishermanNet,
    FishermanBoat,
}

impl NpcRole {
    pub const fn override_slug(self) -> &'static str {
        match self {
            Self::Chief => "chief",
            Self::Blacksmith => "blacksmith",
            Self::Potter => "potter",
            Self::Beekeeper => "beekeeper",
            Self::Merchant => "merchant",
            Self::NobleElder => "noble_elder",
            Self::Guard => "guard",
            Self::RetinueWarrior => "retinue_warrior",
            Self::MountedWarrior => "mounted_warrior",
            Self::Villager => "villager",
            Self::Child => "child",
            Self::FishermanPier => "fisherman_pier",
            Self::FishermanNet => "fisherman_net",
            Self::FishermanBoat => "fisherman_boat",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadgearKind {
    BareHead,
    LinenHeadscarf,
    WoolCap,
    FurTrimmedCap,
    ConicalHelmet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarriedItem {
    None,
    ChiefStaff,
    BlacksmithHammer,
    SpearAndShield,
    FishingRod,
    NetBundle,
    WoodenPaddle,
    WovenBasket,
    BeeSmoker,
}

#[derive(Debug, Clone, Copy)]
pub struct PeriodAttire {
    pub tunic_rgb: [f32; 3],
    pub cloak_rgb: Option<[f32; 3]>,
    pub trousers_rgb: [f32; 3],
    pub headgear: HeadgearKind,
    pub has_mail_hauberk: bool,
    pub has_beard: bool,
    pub carried_item: CarriedItem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    HammeringAnvil,
    TendingKiln,
    TradingAtStall,
    FishingWithRod,
    HaulingNets,
    TendingBeehives,
    ChildChores,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElevatedDeck {
    /// Sloped rampart fighting-gallery walkway matching `spawn_rampart_ring`'s ~4.2 m piecewise chord.
    RampartGallery {
        span_a: MapPoint,
        span_b: MapPoint,
        total_height_m: f32,
    },
    /// Level watchtower lookout platform (`sampler.world_y(tower_center) + deck_offset_m`).
    WatchtowerPlatform {
        tower_center: MapPoint,
        deck_offset_m: f32,
    },
}

impl ElevatedDeck {
    pub fn surface_y(&self, sampler: &TerrainSampler, pt: MapPoint) -> f32 {
        match *self {
            Self::RampartGallery {
                span_a,
                span_b,
                total_height_m,
            } => {
                let de = span_b.east_m - span_a.east_m;
                let dn = span_b.north_m - span_a.north_m;
                let len = de.hypot(dn).max(1e-4);
                let t = (((pt.east_m - span_a.east_m) * de + (pt.north_m - span_a.north_m) * dn)
                    / (len * len))
                    .clamp(0.0, 1.0);
                let steps = (len / 4.2).ceil().max(1.0) as usize;
                let sf = (t * steps as f32).min(steps as f32 - 1e-4);
                let s = (sf.floor() as usize).min(steps - 1);
                let t0 = s as f32 / steps as f32;
                let t1 = (s + 1) as f32 / steps as f32;
                let u = ((t - t0) / (t1 - t0).max(1e-4)).clamp(0.0, 1.0);
                let p0 = MapPoint::new(span_a.east_m + de * t0, span_a.north_m + dn * t0);
                let p1 = MapPoint::new(span_a.east_m + de * t1, span_a.north_m + dn * t1);
                let y0 = sampler.world_y(p0);
                let y1 = sampler.world_y(p1);
                let seg_len = p0.distance_to(p1).max(1e-4);
                let slope_pitch = ((y1 - y0) / seg_len).atan();
                // Exact top of `spawn_rampart_ring` 0.18 m plank deck centered at deck_y + 0.08
                y0 + (y1 - y0) * u + total_height_m + 0.08 + 0.09 / slope_pitch.cos().max(0.7)
            }
            Self::WatchtowerPlatform {
                tower_center,
                deck_offset_m,
            } => sampler.world_y(tower_center) + deck_offset_m,
        }
    }
}

#[derive(Debug, Clone)]
pub enum NpcBehavior {
    WorkLoop {
        station: MapPoint,
        facing_yaw: f32,
        work_kind: WorkKind,
    },
    IndoorWorkLoop {
        building_id: &'static str,
        station: MapPoint,
        floor_y: f32,
        facing_yaw: f32,
        work_kind: WorkKind,
    },
    PatrolLoop {
        waypoints: Vec<MapPoint>,
        speed_m_s: f32,
        pause_secs: f32,
    },
    ElevatedWatch {
        station: MapPoint,
        facing_yaw: f32,
        deck: ElevatedDeck,
    },
    ElevatedPatrol {
        waypoints: Vec<MapPoint>,
        speed_m_s: f32,
        pause_secs: f32,
        deck: ElevatedDeck,
    },
    BoatLoop {
        waypoints: Vec<MapPoint>,
        speed_m_s: f32,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct DialogueHook {
    pub topic_id: &'static str,
    pub interaction_radius_m: f32,
    pub greeting_hint: &'static str,
}

#[derive(Debug, Clone)]
pub struct NpcActor {
    pub id: &'static str,
    pub display_name: &'static str,
    pub role: NpcRole,
    pub faction: NpcFaction,
    pub district: &'static str,
    pub dialogue: DialogueHook,
    pub attire: PeriodAttire,
    pub behavior: NpcBehavior,
    pub mounted: bool,
    pub horse_coat_rgb: [f32; 3],
    pub phase_offset: f32,
}

impl NpcActor {
    /// Body scale factor (`1.07` for Chief Šjurpa; `1.0` for adults; `0.62..=0.74` for children).
    pub fn body_scale(&self) -> f32 {
        match self.role {
            NpcRole::Chief => 1.07,
            NpcRole::Child => 0.62 + (self.phase_offset.abs().fract()) * 0.12,
            _ => 1.0,
        }
    }
}

/// Checks if a drop-in `.glb` character model exists at `assets/models/npcs/<role_slug>.glb`.
pub fn resolve_npc_override(assets_dir: &Path, role: NpcRole) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (assets_dir, role);
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rel = format!("models/npcs/{}.glb", role.override_slug());
        if assets_dir.join(&rel).is_file() {
            Some(rel)
        } else {
            None
        }
    }
}

pub fn plan_npcs(sampler: &TerrainSampler) -> Vec<NpcActor> {
    let default_bay = [0.36, 0.22, 0.13];
    let settlement = crate::settlement::plan_settlement(sampler);

    // Derive exact smithy interior floor elevation & world coordinates for Gintaras and his helper
    let smithy = settlement
        .buildings
        .iter()
        .find(|b| b.id == "targowisko-smithy")
        .expect("targowisko-smithy must exist");
    let smithy_seat = crate::architecture::compute_foundation_seat(
        sampler,
        smithy.center,
        smithy.kind.spec(),
        smithy.yaw_rad,
    );
    let smithy_floor_y = smithy_seat.floor_y + 0.02;
    let smithy_local_to_map = |lx: f32, lz: f32| {
        crate::architecture::building_local_to_map(smithy.center, smithy.yaw_rad, lx, lz)
    };
    // Stand at (0.60, 0.94) facing straight along smithy -Z so Gintaras's right arm (-0.26 NPC X -> +0.26 smithy X)
    // aligns within 1 cm of the iron anvil center (0.85, 0.35) at the bottom of the hammer strike.
    let smith_station = smithy_local_to_map(0.60, 0.94);
    let smith_yaw = segment_yaw(smith_station, smithy_local_to_map(0.60, 0.35));
    let hearth_pt = smithy_local_to_map(-1.35, -0.78);
    let helper_station = smithy_local_to_map(-1.35, 0.58);
    let helper_yaw = segment_yaw(helper_station, hearth_pt);

    let mut npcs = vec![
        // =========================================================================
        // 0. HERO NPC: CHIEF ŠJURPA (KUNIGAS) ON GÓRA ZAMKOWA UPPER CITADEL (MAJDAN)
        // =========================================================================
        NpcActor {
            id: "sjurpa-kunigas-chief",
            display_name: "Chief Šjurpa",
            role: NpcRole::Chief,
            faction: NpcFaction::Yotvingian,
            district: "Castle Hill — Upper Citadel",
            dialogue: DialogueHook {
                topic_id: "sjurpa_kunigas_chief_1270",
                interaction_radius_m: 4.0,
                greeting_hint: "Yotvingian chief (kunigas) commanding Szurpiły from the Upper Citadel.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.54, 0.11, 0.13],
                cloak_rgb: Some([0.18, 0.12, 0.10]),
                trousers_rgb: [0.22, 0.17, 0.14],
                headgear: HeadgearKind::FurTrimmedCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::ChiefStaff,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(19.0, 226.5),
                    MapPoint::new(23.5, 228.5),
                    MapPoint::new(23.8, 235.0),
                    MapPoint::new(20.5, 232.5),
                ],
                speed_m_s: 0.72,
                pause_secs: 4.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.0,
        },
        // =========================================================================
        // 1. TARGOWISKO MARKET & CRAFT QUARTER (Blacksmith, Potter, Merchants, Shoppers)
        // =========================================================================
        NpcActor {
            id: "gintaras-blacksmith",
            display_name: "Gintaras the Blacksmith",
            role: NpcRole::Blacksmith,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "gintaras_smithy_raid_1270",
                interaction_radius_m: 3.5,
                greeting_hint: "Forging spearheads and horse bits for Skomand's campaign.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.24, 0.20, 0.18],
                cloak_rgb: None,
                trousers_rgb: [0.18, 0.15, 0.13],
                headgear: HeadgearKind::BareHead,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::BlacksmithHammer,
            },
            behavior: NpcBehavior::IndoorWorkLoop {
                building_id: "targowisko-smithy",
                station: smith_station,
                floor_y: smithy_floor_y,
                facing_yaw: smith_yaw,
                work_kind: WorkKind::HammeringAnvil,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.0,
        },
        NpcActor {
            id: "tautvydas-fur-trader",
            display_name: "Tautvydas of Szurpiły",
            role: NpcRole::Merchant,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "tautvydas_beeswax_trade",
                interaction_radius_m: 3.2,
                greeting_hint: "Trades beaver pelts, marten furs, and beeswax cakes.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.32, 0.42, 0.24],
                cloak_rgb: Some([0.48, 0.34, 0.20]),
                trousers_rgb: [0.28, 0.24, 0.18],
                headgear: HeadgearKind::FurTrimmedCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-104.0, -7.8),
                facing_yaw: 1.25,
                work_kind: WorkKind::TradingAtStall,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.7,
        },
        NpcActor {
            id: "msciwoj-mazovian-merchant",
            display_name: "Mściwój of Płock",
            role: NpcRole::Merchant,
            faction: NpcFaction::Mazovian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "msciwoj_plock_truce",
                interaction_radius_m: 3.2,
                greeting_hint: "Weighs hack-silver for Mazovian salt and woven wool.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.64, 0.22, 0.18],
                cloak_rgb: Some([0.36, 0.20, 0.16]),
                trousers_rgb: [0.32, 0.28, 0.24],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-85.0, -3.5),
                facing_yaw: -1.85,
                work_kind: WorkKind::TradingAtStall,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.4,
        },
        NpcActor {
            id: "danylo-ruthenian-merchant",
            display_name: "Danylo of Brest",
            role: NpcRole::Merchant,
            faction: NpcFaction::Ruthenian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "danylo_brest_amber",
                interaction_radius_m: 3.2,
                greeting_hint: "Brings Volhynian glassware and spindle whorls to barter for amber.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.22, 0.34, 0.56],
                cloak_rgb: Some([0.62, 0.48, 0.24]),
                trousers_rgb: [0.26, 0.24, 0.22],
                headgear: HeadgearKind::FurTrimmedCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-82.5, 4.8),
                facing_yaw: -2.05,
                work_kind: WorkKind::TradingAtStall,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.1,
        },
        NpcActor {
            id: "potter-targowisko",
            display_name: "Jurgis the Potter",
            role: NpcRole::Potter,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "jurgis_wave_pottery",
                interaction_radius_m: 3.0,
                greeting_hint: "Fires wheel-thrown wave-decorated vessels in the clay kiln.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.58, 0.50, 0.38],
                cloak_rgb: None,
                trousers_rgb: [0.34, 0.28, 0.22],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-109.0, 4.2),
                facing_yaw: -1.45,
                work_kind: WorkKind::TendingKiln,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.8,
        },
        NpcActor {
            id: "stallholder-grain",
            display_name: "Birutė of Targowisko",
            role: NpcRole::Merchant,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "birute_grain_honey",
                interaction_radius_m: 3.0,
                greeting_hint: "Sells barley flour, rye loaves, and wild forest honey.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.76, 0.68, 0.50],
                cloak_rgb: Some([0.56, 0.26, 0.20]),
                trousers_rgb: [0.40, 0.32, 0.24],
                headgear: HeadgearKind::LinenHeadscarf,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-98.0, 6.2),
                facing_yaw: 1.0,
                work_kind: WorkKind::TradingAtStall,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 3.4,
        },
        // Market shoppers walking smooth loops along the plaza & boardwalk
        NpcActor {
            id: "market-shopper-01",
            display_name: "Targowisko Trader",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "market_gossip_01",
                interaction_radius_m: 2.8,
                greeting_hint: "Browsing the linen and ironware stalls.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.54, 0.44, 0.30],
                cloak_rgb: None,
                trousers_rgb: [0.30, 0.26, 0.20],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-94.0, -10.0),
                    MapPoint::new(-91.5, 0.0),
                    MapPoint::new(-89.0, 12.0),
                    MapPoint::new(-93.5, 16.0),
                    MapPoint::new(-93.0, 4.0),
                ],
                speed_m_s: 1.25,
                pause_secs: 2.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.4,
        },
        NpcActor {
            id: "market-shopper-02",
            display_name: "Podgrodzie Woman",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "market_gossip_02",
                interaction_radius_m: 2.8,
                greeting_hint: "Carrying woven goods from Podgrodzie to the stalls.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.68, 0.34, 0.24],
                cloak_rgb: None,
                trousers_rgb: [0.36, 0.28, 0.22],
                headgear: HeadgearKind::LinenHeadscarf,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-114.0, -34.0),
                    MapPoint::new(-100.0, -14.0),
                    MapPoint::new(-90.5, -2.0),
                    MapPoint::new(-89.5, 12.0),
                    MapPoint::new(-86.0, 18.0),
                    MapPoint::new(-90.0, 2.0),
                    MapPoint::new(-100.0, -14.0),
                ],
                speed_m_s: 1.15,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.9,
        },
        NpcActor {
            id: "market-shopper-03",
            display_name: "Woodsman Trader",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "woodsman_forest_wealth",
                interaction_radius_m: 2.8,
                greeting_hint: "Brings beeswax and furs from the Suwałki forest.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.28, 0.38, 0.24],
                cloak_rgb: Some([0.36, 0.28, 0.20]),
                trousers_rgb: [0.24, 0.22, 0.18],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-78.0, 32.0),
                    MapPoint::new(-89.0, 16.0),
                    MapPoint::new(-92.0, -6.0),
                    MapPoint::new(-89.5, 10.0),
                ],
                speed_m_s: 1.30,
                pause_secs: 1.8,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 3.1,
        },

        // =========================================================================
        // 2. NOBLE ZAGRODA & PODGRODZIE RESIDENTS
        // =========================================================================
        NpcActor {
            id: "vykintas-noble-elder",
            display_name: "Vykintas the Elder",
            role: NpcRole::NobleElder,
            faction: NpcFaction::Yotvingian,
            district: "Noble Zagroda Compound",
            dialogue: DialogueHook {
                topic_id: "vykintas_wlosc_assembly",
                interaction_radius_m: 3.4,
                greeting_hint: "Head of the Noble Zagroda; speaks of the włość assembly and granaries.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.58, 0.18, 0.16],
                cloak_rgb: Some([0.24, 0.30, 0.42]),
                trousers_rgb: [0.24, 0.20, 0.18],
                headgear: HeadgearKind::FurTrimmedCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-155.0, -28.0),
                    MapPoint::new(-147.0, -29.0),
                    MapPoint::new(-152.0, -23.0),
                    MapPoint::new(-158.0, -32.0),
                ],
                speed_m_s: 0.95,
                pause_secs: 3.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.2,
        },
        NpcActor {
            id: "dobrawa-captive-laborer",
            display_name: "Dobrawa",
            role: NpcRole::Villager,
            faction: NpcFaction::CaptiveLaborer,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "dobrawa_podgrodzie_chores",
                interaction_radius_m: 3.0,
                greeting_hint: "Tends livestock and carries water along the Podgrodzie boardwalk.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.64, 0.58, 0.46],
                cloak_rgb: None,
                trousers_rgb: [0.42, 0.36, 0.28],
                headgear: HeadgearKind::LinenHeadscarf,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-142.0, -30.0),
                    MapPoint::new(-128.0, -35.0),
                    MapPoint::new(-115.0, -42.0),
                    MapPoint::new(-126.0, -68.0),
                    MapPoint::new(-116.0, -45.0),
                ],
                speed_m_s: 1.15,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.1,
        },
        NpcActor {
            id: "podgrodzie-villager-01",
            display_name: "Podgrodzie Householder",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "podgrodzie_daily_life_01",
                interaction_radius_m: 2.8,
                greeting_hint: "Walking along the timber boardwalk between homesteads.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.56, 0.48, 0.32],
                cloak_rgb: None,
                trousers_rgb: [0.30, 0.25, 0.20],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-147.0, -116.0),
                    MapPoint::new(-139.0, -104.0),
                    MapPoint::new(-140.0, -96.0),
                    MapPoint::new(-133.5, -80.0),
                    MapPoint::new(-128.5, -68.0),
                    MapPoint::new(-133.5, -80.0),
                    MapPoint::new(-140.0, -96.0),
                    MapPoint::new(-139.0, -104.0),
                ],
                speed_m_s: 1.25,
                pause_secs: 1.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.3,
        },
        NpcActor {
            id: "podgrodzie-villager-02",
            display_name: "Podgrodzie Weaver",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "podgrodzie_weaving",
                interaction_radius_m: 2.8,
                greeting_hint: "Spinning flax and wool in the western homestead lane.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.36, 0.46, 0.52],
                cloak_rgb: None,
                trousers_rgb: [0.32, 0.28, 0.24],
                headgear: HeadgearKind::LinenHeadscarf,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-140.0, -96.0),
                    MapPoint::new(-158.0, -92.0),
                    MapPoint::new(-170.0, -76.0),
                    MapPoint::new(-158.0, -92.0),
                ],
                speed_m_s: 1.12,
                pause_secs: 2.2,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 3.7,
        },
        NpcActor {
            id: "podgrodzie-villager-03",
            display_name: "Podgrodzie Farmer",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "podgrodzie_harvest",
                interaction_radius_m: 2.8,
                greeting_hint: "Bringing flax bundles along the western Noble Zagroda boardwalk.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.46, 0.42, 0.28],
                cloak_rgb: None,
                trousers_rgb: [0.28, 0.24, 0.18],
                headgear: HeadgearKind::BareHead,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-142.0, -29.0),
                    MapPoint::new(-128.0, -34.0),
                    MapPoint::new(-115.0, -40.0),
                    MapPoint::new(-128.0, -34.0),
                ],
                speed_m_s: 1.20,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 4.5,
        },
        NpcActor {
            id: "podgrodzie-villager-04",
            display_name: "Podgrodzie Youth",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "podgrodzie_youth",
                interaction_radius_m: 2.8,
                greeting_hint: "Running errands between the market and eastern yards.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.72, 0.62, 0.42],
                cloak_rgb: None,
                trousers_rgb: [0.34, 0.30, 0.24],
                headgear: HeadgearKind::BareHead,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-117.0, -38.0),
                    MapPoint::new(-120.5, -54.0),
                    MapPoint::new(-128.5, -68.0),
                    MapPoint::new(-133.5, -82.0),
                    MapPoint::new(-128.5, -68.0),
                    MapPoint::new(-120.5, -54.0),
                ],
                speed_m_s: 1.40,
                pause_secs: 1.2,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.9,
        },
        NpcActor {
            id: "podgrodzie-villager-05",
            display_name: "Podgrodzie Elder Woman",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "podgrodzie_ancestors",
                interaction_radius_m: 2.8,
                greeting_hint: "Remembers the old peace before the Teutonic crusades.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.42, 0.26, 0.22],
                cloak_rgb: Some([0.52, 0.44, 0.34]),
                trousers_rgb: [0.30, 0.24, 0.20],
                headgear: HeadgearKind::LinenHeadscarf,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-126.0, -68.0),
                    MapPoint::new(-114.0, -40.0),
                    MapPoint::new(-100.0, -14.0),
                    MapPoint::new(-115.0, -42.0),
                ],
                speed_m_s: 1.0,
                pause_secs: 2.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 5.1,
        },

        // =========================================================================
        // 3. GUARDS, BRIDGE SENTRIES & HILLFORT RETINUE WARRIORS
        // =========================================================================
        NpcActor {
            id: "kestutis-bridge-sentry",
            display_name: "Kęstutis the Bridge Sentry",
            role: NpcRole::Guard,
            faction: NpcFaction::Yotvingian,
            district: "Przekop Canal & Oak Trestle Bridge",
            dialogue: DialogueHook {
                topic_id: "kestutis_bridge_guard",
                interaction_radius_m: 3.4,
                greeting_hint: "Guards the arched oak trestle bridge and Lower South Gate.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.44, 0.22, 0.18],
                cloak_rgb: Some([0.28, 0.24, 0.20]),
                trousers_rgb: [0.24, 0.20, 0.18],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-53.0, 79.0),
                    MapPoint::new(-39.0, 95.5),
                    MapPoint::new(-24.0, 113.0),
                    MapPoint::new(-39.0, 95.5),
                ],
                speed_m_s: 1.20,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.0,
        },
        NpcActor {
            id: "skirgaila-majdan-retinue",
            display_name: "Skirgaila of the Retinue",
            role: NpcRole::RetinueWarrior,
            faction: NpcFaction::Yotvingian,
            district: "Góra Zamkowa — Upper Majdan",
            dialogue: DialogueHook {
                topic_id: "skirgaila_majdan_watch",
                interaction_radius_m: 3.4,
                greeting_hint: "Armed hillfort retinue warrior keeping watch over the four lakes.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.56, 0.16, 0.14],
                cloak_rgb: Some([0.26, 0.22, 0.18]),
                trousers_rgb: [0.22, 0.20, 0.18],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(16.0, 224.0),
                    MapPoint::new(30.0, 228.0),
                    MapPoint::new(40.0, 240.0),
                    MapPoint::new(24.0, 236.0),
                ],
                speed_m_s: 1.18,
                pause_secs: 2.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.2,
        },
        NpcActor {
            id: "guard-south-gate-east",
            display_name: "Lower Gate Spearman",
            role: NpcRole::Guard,
            faction: NpcFaction::Yotvingian,
            district: "Góra Zamkowa — Lower Bailey & Ramparts",
            dialogue: DialogueHook {
                topic_id: "lower_gate_watch",
                interaction_radius_m: 3.0,
                greeting_hint: "Patrols the cobblestone defender's road between South and SE gates.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.34, 0.36, 0.24],
                cloak_rgb: None,
                trousers_rgb: [0.26, 0.22, 0.18],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-16.0, 120.0),
                    MapPoint::new(16.0, 134.0),
                    MapPoint::new(66.0, 152.0),
                    MapPoint::new(86.0, 160.0),
                    MapPoint::new(66.0, 152.0),
                    MapPoint::new(16.0, 134.0),
                ],
                speed_m_s: 1.32,
                pause_secs: 1.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.6,
        },
        NpcActor {
            id: "guard-se-gate-ascent",
            display_name: "Bastion Road Watchman",
            role: NpcRole::Guard,
            faction: NpcFaction::Yotvingian,
            district: "Góra Zamkowa — Lower Bailey & Ramparts",
            dialogue: DialogueHook {
                topic_id: "bastion_road_watch",
                interaction_radius_m: 3.0,
                greeting_hint: "Guards the steep cobbled climb to the asymmetric NE Upper Gate.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.42, 0.32, 0.22],
                cloak_rgb: None,
                trousers_rgb: [0.24, 0.22, 0.18],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(88.0, 166.0),
                    MapPoint::new(84.0, 205.0),
                    MapPoint::new(72.0, 240.0),
                    MapPoint::new(56.0, 248.0),
                    MapPoint::new(72.0, 240.0),
                    MapPoint::new(84.0, 205.0),
                ],
                speed_m_s: 1.25,
                pause_secs: 1.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.8,
        },
        NpcActor {
            id: "guard-majdan-hall",
            display_name: "Majdan Garrison Guard",
            role: NpcRole::RetinueWarrior,
            faction: NpcFaction::Yotvingian,
            district: "Góra Zamkowa — Upper Majdan",
            dialogue: DialogueHook {
                topic_id: "majdan_garrison_duty",
                interaction_radius_m: 3.0,
                greeting_hint: "Watches the weapon racks and central signal beacon.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.36, 0.24, 0.18],
                cloak_rgb: Some([0.44, 0.22, 0.18]),
                trousers_rgb: [0.24, 0.20, 0.16],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(22.0, 218.0),
                    MapPoint::new(30.0, 232.0),
                    MapPoint::new(24.0, 240.0),
                    MapPoint::new(22.0, 228.0),
                ],
                speed_m_s: 1.05,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 3.3,
        },
        NpcActor {
            id: "guard-site12-gate",
            display_name: "Czajewszczyzna Rampart Guard",
            role: NpcRole::Guard,
            faction: NpcFaction::Yotvingian,
            district: "Site 12 — Czajewszczyzna Rampart",
            dialogue: DialogueHook {
                topic_id: "site12_eastern_watch",
                interaction_radius_m: 3.2,
                greeting_hint: "Watches the eastern approach across the Site 12 barrier wall.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.32, 0.34, 0.26],
                cloak_rgb: Some([0.30, 0.24, 0.18]),
                trousers_rgb: [0.24, 0.22, 0.18],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(258.0, 202.0),
                    MapPoint::new(274.0, 198.0),
                    MapPoint::new(266.0, 200.0),
                ],
                speed_m_s: 1.15,
                pause_secs: 2.5,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.7,
        },
        NpcActor {
            id: "guard-targowisko-bridgehead",
            display_name: "Bridgehead Watchman",
            role: NpcRole::Guard,
            faction: NpcFaction::Yotvingian,
            district: "Targowisko Market & Craft Quarter",
            dialogue: DialogueHook {
                topic_id: "bridgehead_palisade_watch",
                interaction_radius_m: 3.0,
                greeting_hint: "Checks carts approaching the canal bridge from Targowisko.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.46, 0.34, 0.22],
                cloak_rgb: None,
                trousers_rgb: [0.28, 0.24, 0.18],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-64.0, 56.0),
                    MapPoint::new(-60.5, 72.0),
                    MapPoint::new(-72.0, 44.0),
                ],
                speed_m_s: 1.15,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 4.1,
        },

        // =========================================================================
        // 4. MOUNTED YOTVINGIAN WARRIORS (JAZDA JAĆWIESKA ON HORSEBACK!)
        // =========================================================================
        NpcActor {
            id: "cavalry-daumantas",
            display_name: "Daumantas (Mounted Retinue)",
            role: NpcRole::MountedWarrior,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "daumantas_cavalry_patrol",
                interaction_radius_m: 3.8,
                greeting_hint: "Mounted Yotvingian horseman patrolling the western ridge & boardwalk.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.58, 0.18, 0.15],
                cloak_rgb: Some([0.24, 0.22, 0.18]),
                trousers_rgb: [0.22, 0.18, 0.14],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-147.0, -118.0),
                    MapPoint::new(-139.0, -104.0),
                    MapPoint::new(-140.0, -96.0),
                    MapPoint::new(-133.5, -80.0),
                    MapPoint::new(-128.5, -68.0),
                    MapPoint::new(-120.5, -54.0),
                    MapPoint::new(-117.0, -38.0),
                    MapPoint::new(-102.0, -14.0),
                    MapPoint::new(-91.0, -2.0),
                    MapPoint::new(-89.0, 14.0),
                    MapPoint::new(-76.0, 34.0),
                    MapPoint::new(-90.0, 14.0),
                    MapPoint::new(-91.0, -4.0),
                    MapPoint::new(-106.0, -20.0),
                    MapPoint::new(-117.0, -38.0),
                    MapPoint::new(-120.5, -54.0),
                    MapPoint::new(-128.5, -68.0),
                    MapPoint::new(-133.5, -80.0),
                    MapPoint::new(-140.0, -96.0),
                    MapPoint::new(-139.0, -104.0),
                ],
                speed_m_s: 3.4,
                pause_secs: 0.0,
            },
            mounted: true,
            horse_coat_rgb: [0.36, 0.21, 0.12], // Warm bay konik
            phase_offset: 0.0,
        },
        NpcActor {
            id: "cavalry-algirdas",
            display_name: "Algirdas (Mounted Scout)",
            role: NpcRole::MountedWarrior,
            faction: NpcFaction::Yotvingian,
            district: "Podgrodzie Homesteads",
            dialogue: DialogueHook {
                topic_id: "algirdas_west_fields_patrol",
                interaction_radius_m: 3.8,
                greeting_hint: "Scouts the western fields, Noble Zagroda, and Mosiężysko meadow.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.26, 0.38, 0.24],
                cloak_rgb: Some([0.46, 0.34, 0.22]),
                trousers_rgb: [0.24, 0.20, 0.16],
                headgear: HeadgearKind::FurTrimmedCap,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(-190.0, -30.0),
                    MapPoint::new(-206.0, -14.0),
                    MapPoint::new(-224.0, -12.0),
                    MapPoint::new(-234.0, -24.0),
                    MapPoint::new(-218.0, -32.0),
                    MapPoint::new(-198.0, -34.0),
                ],
                speed_m_s: 3.6,
                pause_secs: 0.0,
            },
            mounted: true,
            horse_coat_rgb: [0.48, 0.36, 0.22], // Dun / buckskin Baltic tarpan
            phase_offset: 4.5,
        },
        NpcActor {
            id: "cavalry-mindaugas",
            display_name: "Mindaugas (Eastern Outrider)",
            role: NpcRole::MountedWarrior,
            faction: NpcFaction::Yotvingian,
            district: "Site 3b — Eastern Kettle-Pond Settlement",
            dialogue: DialogueHook {
                topic_id: "mindaugas_site12_outrider",
                interaction_radius_m: 3.8,
                greeting_hint: "Rides between the Lower SE Gate, Site 3b, and Site 12 rampart.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.28, 0.32, 0.48],
                cloak_rgb: Some([0.52, 0.22, 0.18]),
                trousers_rgb: [0.22, 0.20, 0.18],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: true,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(104.0, 168.0),
                    MapPoint::new(134.0, 194.0),
                    MapPoint::new(156.0, 224.0),
                    MapPoint::new(186.0, 222.0),
                    MapPoint::new(226.0, 210.0),
                    MapPoint::new(260.0, 200.0),
                    MapPoint::new(222.0, 212.0),
                    MapPoint::new(182.0, 222.0),
                    MapPoint::new(146.0, 212.0),
                ],
                speed_m_s: 3.5,
                pause_secs: 0.0,
            },
            mounted: true,
            horse_coat_rgb: [0.20, 0.16, 0.14], // Dark raven/black warhorse
            phase_offset: 2.2,
        },
        NpcActor {
            id: "cavalry-skomand-rider",
            display_name: "Skomand's Horseman",
            role: NpcRole::MountedWarrior,
            faction: NpcFaction::Yotvingian,
            district: "Site 3b — Eastern Kettle-Pond Settlement",
            dialogue: DialogueHook {
                topic_id: "skomand_lakeshore_scout",
                interaction_radius_m: 3.8,
                greeting_hint: "Patrols the sunlit eastern slopes above Lake Szurpiły.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.50, 0.38, 0.22],
                cloak_rgb: Some([0.34, 0.28, 0.20]),
                trousers_rgb: [0.26, 0.22, 0.18],
                headgear: HeadgearKind::ConicalHelmet,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::SpearAndShield,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(136.0, 178.0),
                    MapPoint::new(168.0, 178.0),
                    MapPoint::new(198.0, 176.0),
                    MapPoint::new(194.0, 171.0),
                    MapPoint::new(164.0, 170.0),
                    MapPoint::new(138.0, 171.0),
                ],
                speed_m_s: 3.2,
                pause_secs: 0.0,
            },
            mounted: true,
            horse_coat_rgb: [0.62, 0.56, 0.48], // Dapple grey Baltic horse
            phase_offset: 6.1,
        },

        // =========================================================================
        // 5. FISHERMEN (PIERS, SHORELINE NET RACKS & PADDLING DUGOUT BOATS!)
        // =========================================================================
        NpcActor {
            id: "fisherman-szurpily-pier",
            display_name: "Naras the Fisherman",
            role: NpcRole::FishermanPier,
            faction: NpcFaction::Yotvingian,
            district: "Lake Szurpiły",
            dialogue: DialogueHook {
                topic_id: "naras_szurpily_pike",
                interaction_radius_m: 3.2,
                greeting_hint: "Fishing for pike and perch from the Lake Szurpiły East Pier.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.46, 0.44, 0.34],
                cloak_rgb: None,
                trousers_rgb: [0.28, 0.26, 0.22],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::FishingRod,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-2.0, -23.5),
                facing_yaw: std::f32::consts::FRAC_PI_2, // Facing East over Lake Szurpiły
                work_kind: WorkKind::FishingWithRod,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.3,
        },
        NpcActor {
            id: "fisherman-kluczysko-pier",
            display_name: "Gediminas of Kluczysko",
            role: NpcRole::FishermanPier,
            faction: NpcFaction::Yotvingian,
            district: "Lake Kluczysko",
            dialogue: DialogueHook {
                topic_id: "gediminas_kluczysko_catch",
                interaction_radius_m: 3.2,
                greeting_hint: "Angling from the Lake Kluczysko boat landing T-head.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.38, 0.44, 0.36],
                cloak_rgb: None,
                trousers_rgb: [0.26, 0.24, 0.20],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::FishingRod,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-129.0, 47.0),
                facing_yaw: -2.4, // Facing NW over Lake Kluczysko
                work_kind: WorkKind::FishingWithRod,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.5,
        },
        NpcActor {
            id: "fisherman-site3b-pier",
            display_name: "Site 3b Angler",
            role: NpcRole::FishermanPier,
            faction: NpcFaction::Yotvingian,
            district: "Site 3b — Eastern Kettle-Pond Settlement",
            dialogue: DialogueHook {
                topic_id: "site3b_pier_fishing",
                interaction_radius_m: 3.2,
                greeting_hint: "Casting a line from the northern Lake Szurpiły pier.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.52, 0.46, 0.36],
                cloak_rgb: None,
                trousers_rgb: [0.28, 0.25, 0.20],
                headgear: HeadgearKind::BareHead,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::FishingRod,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(144.0, 105.5),
                facing_yaw: 0.0, // Facing South over Lake Szurpiły
                work_kind: WorkKind::FishingWithRod,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.7,
        },
        NpcActor {
            id: "fisherman-net-szurpily",
            display_name: "Szurpiły Net Mender",
            role: NpcRole::FishermanNet,
            faction: NpcFaction::Yotvingian,
            district: "Lake Szurpiły",
            dialogue: DialogueHook {
                topic_id: "net_mender_szurpily",
                interaction_radius_m: 3.0,
                greeting_hint: "Spreading wet hemp fishing nets across the wooden kozły to dry.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.60, 0.54, 0.42],
                cloak_rgb: None,
                trousers_rgb: [0.32, 0.28, 0.22],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::NetBundle,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-22.5, -18.5),
                facing_yaw: 1.5,
                work_kind: WorkKind::HaulingNets,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.8,
        },
        NpcActor {
            id: "fisherman-net-kluczysko",
            display_name: "Kluczysko Net Setter",
            role: NpcRole::FishermanNet,
            faction: NpcFaction::Yotvingian,
            district: "Lake Kluczysko",
            dialogue: DialogueHook {
                topic_id: "net_setter_kluczysko",
                interaction_radius_m: 3.0,
                greeting_hint: "Tying glacial stone sinkers onto the fishing net along the shore.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.42, 0.36, 0.28],
                cloak_rgb: None,
                trousers_rgb: [0.26, 0.22, 0.18],
                headgear: HeadgearKind::BareHead,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::NetBundle,
            },
            behavior: NpcBehavior::WorkLoop {
                station: MapPoint::new(-135.5, 24.5),
                facing_yaw: 2.68,
                work_kind: WorkKind::HaulingNets,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.1,
        },
        // Active fishermen paddling dugout canoes in loops on open lake water!
        NpcActor {
            id: "fisherman-boat-szurpily",
            display_name: "Szurpiły Boatman",
            role: NpcRole::FishermanBoat,
            faction: NpcFaction::Yotvingian,
            district: "Lake Szurpiły",
            dialogue: DialogueHook {
                topic_id: "szurpily_boat_netting",
                interaction_radius_m: 4.5,
                greeting_hint: "Paddling a carved oak dugout to lay drag-nets across the bay.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.44, 0.38, 0.28],
                cloak_rgb: None,
                trousers_rgb: [0.26, 0.22, 0.18],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::WoodenPaddle,
            },
            behavior: NpcBehavior::BoatLoop {
                waypoints: vec![
                    MapPoint::new(10.0, -24.0),
                    MapPoint::new(28.0, -14.0),
                    MapPoint::new(36.0, -32.0),
                    MapPoint::new(16.0, -40.0),
                ],
                speed_m_s: 1.65,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 0.0,
        },
        NpcActor {
            id: "fisherman-boat-kluczysko",
            display_name: "Kluczysko Boatman",
            role: NpcRole::FishermanBoat,
            faction: NpcFaction::Yotvingian,
            district: "Lake Kluczysko",
            dialogue: DialogueHook {
                topic_id: "kluczysko_boat_netting",
                interaction_radius_m: 4.5,
                greeting_hint: "Checking fish traps along the quiet reeds of Lake Kluczysko.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.34, 0.42, 0.32],
                cloak_rgb: None,
                trousers_rgb: [0.24, 0.22, 0.18],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::WoodenPaddle,
            },
            behavior: NpcBehavior::BoatLoop {
                waypoints: vec![
                    MapPoint::new(-150.0, 62.0),
                    MapPoint::new(-166.0, 72.0),
                    MapPoint::new(-156.0, 88.0),
                    MapPoint::new(-138.0, 74.0),
                ],
                speed_m_s: 1.55,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 3.2,
        },

        // =========================================================================
        // 6. SITE 3B EASTERN KETTLE-POND SETTLEMENT RESIDENTS
        // =========================================================================
        NpcActor {
            id: "site3b-villager-01",
            display_name: "Site 3b Settler",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Site 3b — Eastern Kettle-Pond Settlement",
            dialogue: DialogueHook {
                topic_id: "site3b_pond_life",
                interaction_radius_m: 2.8,
                greeting_hint: "Drawing fresh water from the glacial kettle pond.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.64, 0.56, 0.42],
                cloak_rgb: None,
                trousers_rgb: [0.34, 0.28, 0.22],
                headgear: HeadgearKind::LinenHeadscarf,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(152.0, 224.0),
                    MapPoint::new(146.0, 212.0),
                    MapPoint::new(166.0, 212.0),
                    MapPoint::new(184.0, 224.0),
                    MapPoint::new(166.0, 216.0),
                ],
                speed_m_s: 1.15,
                pause_secs: 2.0,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 1.3,
        },
        NpcActor {
            id: "site3b-villager-02",
            display_name: "Site 3b Herdsman",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Site 3b — Eastern Kettle-Pond Settlement",
            dialogue: DialogueHook {
                topic_id: "site3b_livestock",
                interaction_radius_m: 2.8,
                greeting_hint: "Walking along the eastern pond track toward the Lower SE Gate.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.42, 0.36, 0.26],
                cloak_rgb: None,
                trousers_rgb: [0.28, 0.24, 0.18],
                headgear: HeadgearKind::WoolCap,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(134.0, 194.0),
                    MapPoint::new(149.0, 218.0),
                    MapPoint::new(178.0, 224.0),
                    MapPoint::new(149.0, 218.0),
                ],
                speed_m_s: 1.25,
                pause_secs: 1.8,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 2.9,
        },
        NpcActor {
            id: "site3b-villager-03",
            display_name: "Site 3b Farmer",
            role: NpcRole::Villager,
            faction: NpcFaction::Yotvingian,
            district: "Site 3b — Eastern Kettle-Pond Settlement",
            dialogue: DialogueHook {
                topic_id: "site3b_grain_fields",
                interaction_radius_m: 2.8,
                greeting_hint: "Tending the barley and rye plots overlooking Lake Szurpiły.",
            },
            attire: PeriodAttire {
                tunic_rgb: [0.54, 0.44, 0.28],
                cloak_rgb: None,
                trousers_rgb: [0.30, 0.26, 0.20],
                headgear: HeadgearKind::BareHead,
                has_mail_hauberk: false,
                has_beard: true,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: vec![
                    MapPoint::new(148.0, 178.0),
                    MapPoint::new(172.0, 176.0),
                    MapPoint::new(192.0, 176.0),
                    MapPoint::new(170.0, 178.0),
                ],
                speed_m_s: 1.18,
                pause_secs: 2.2,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: 4.2,
        },
    ];

    // Add 3 more Podgrodzie/waterfront walkers so the streets and landings feel richly inhabited
    npcs.push(NpcActor {
        id: "waterfront-fish-carrier",
        display_name: "Fish Carrier",
        role: NpcRole::Villager,
        faction: NpcFaction::Yotvingian,
        district: "Lake Szurpiły",
        dialogue: DialogueHook {
            topic_id: "fish_carrier_szurpily",
            interaction_radius_m: 2.8,
            greeting_hint: "Hauling baskets of fresh pike from the Lake Szurpiły pier.",
        },
        attire: PeriodAttire {
            tunic_rgb: [0.48, 0.42, 0.32],
            cloak_rgb: None,
            trousers_rgb: [0.28, 0.24, 0.18],
            headgear: HeadgearKind::WoolCap,
            has_mail_hauberk: false,
            has_beard: true,
            carried_item: CarriedItem::WovenBasket,
        },
        behavior: NpcBehavior::PatrolLoop {
            waypoints: vec![
                MapPoint::new(-22.0, -26.0),
                MapPoint::new(-6.0, -26.0),
                MapPoint::new(-22.0, -26.0),
                MapPoint::new(-26.0, -22.0),
            ],
            speed_m_s: 1.15,
            pause_secs: 2.0,
        },
        mounted: false,
        horse_coat_rgb: default_bay,
        phase_offset: 1.6,
    });

    // Yotvingian Beekeeper (Bartnik) tending hollowed-log beehives & harvesting beeswax cakes
    npcs.push(NpcActor {
        id: "zygimantas-beekeeper",
        display_name: "Žygimantas the Beekeeper",
        role: NpcRole::Beekeeper,
        faction: NpcFaction::Yotvingian,
        district: "Noble Zagroda & Apiary Meadow",
        dialogue: DialogueHook {
            topic_id: "zygi_beekeeping_wax",
            interaction_radius_m: 3.2,
            greeting_hint: "Tending hollowed-log beehives and smoking combs for beeswax trade.",
        },
        attire: PeriodAttire {
            tunic_rgb: [0.68, 0.58, 0.36],
            cloak_rgb: Some([0.46, 0.38, 0.24]),
            trousers_rgb: [0.30, 0.26, 0.20],
            headgear: HeadgearKind::LinenHeadscarf,
            has_mail_hauberk: false,
            has_beard: true,
            carried_item: CarriedItem::BeeSmoker,
        },
        behavior: NpcBehavior::WorkLoop {
            station: MapPoint::new(-147.2, -1.6),
            facing_yaw: 0.35,
            work_kind: WorkKind::TendingBeehives,
        },
        mounted: false,
        horse_coat_rgb: default_bay,
        phase_offset: 2.3,
    });

    // =========================================================================
    // 7. WALL & WATCHTOWER GUARDS (Góra Zamkowa Lower & Upper Galleries, Watchtowers, Site 12)
    // =========================================================================
    let hillfort = crate::hillfort::plan_hillfort();
    let marks = crate::coordinates::landmarks();

    let span_lerp = |s: &crate::hillfort::RampartSpan, t: f32| {
        MapPoint::new(
            s.a.east_m + (s.b.east_m - s.a.east_m) * t,
            s.a.north_m + (s.b.north_m - s.a.north_m) * t,
        )
    };
    let outward_yaw = |pt: MapPoint, interior: MapPoint| {
        let dx = pt.east_m - interior.east_m;
        let dz = -(pt.north_m - interior.north_m);
        dx.atan2(dz)
    };

    let guard_attire = |tunic_rgb: [f32; 3], cloak_rgb: Option<[f32; 3]>, mail: bool| PeriodAttire {
        tunic_rgb,
        cloak_rgb,
        trousers_rgb: [0.22, 0.20, 0.17],
        headgear: HeadgearKind::ConicalHelmet,
        has_mail_hauberk: mail,
        has_beard: true,
        carried_item: CarriedItem::SpearAndShield,
    };

    // Helper to pick the rampart span nearest a target landmark coordinate
    let nearest_span = |spans: &[crate::hillfort::RampartSpan], target: MapPoint| {
        spans
            .iter()
            .min_by(|a, b| {
                let ma = span_lerp(a, 0.5).distance_to(target);
                let mb = span_lerp(b, 0.5).distance_to(target);
                ma.total_cmp(&mb)
            })
            .copied()
    };

    let mut push_wall_guard = |spans: &[crate::hillfort::RampartSpan],
                               id: &'static str,
                               name: &'static str,
                               role: NpcRole,
                               district: &'static str,
                               topic_id: &'static str,
                               greeting: &'static str,
                               hint: MapPoint,
                               patrol: bool,
                               attire: PeriodAttire,
                               phase: f32| {
        if let Some(span) = nearest_span(spans, hint) {
            let deck = ElevatedDeck::RampartGallery {
                span_a: span.a,
                span_b: span.b,
                total_height_m: span.base_height_m + span.crown_extra_m,
            };
            let mid = span_lerp(&span, 0.5);
            let behavior = if patrol && span.a.distance_to(span.b) >= 4.0 {
                NpcBehavior::ElevatedPatrol {
                    waypoints: vec![span_lerp(&span, 0.20), span_lerp(&span, 0.80)],
                    speed_m_s: 1.05,
                    pause_secs: 2.3,
                    deck,
                }
            } else {
                NpcBehavior::ElevatedWatch {
                    station: mid,
                    facing_yaw: outward_yaw(mid, marks.summit),
                    deck,
                }
            };
            npcs.push(NpcActor {
                id,
                display_name: name,
                role,
                faction: NpcFaction::Yotvingian,
                district,
                dialogue: DialogueHook {
                    topic_id,
                    interaction_radius_m: 3.5,
                    greeting_hint: greeting,
                },
                attire,
                behavior,
                mounted: false,
                horse_coat_rgb: default_bay,
                phase_offset: phase,
            });
        }
    };

    // Lower rampart fighting-gallery sentries & wall patrols
    let lower_posts: &[(&'static str, &'static str, MapPoint, bool, f32)] = &[
        ("wall-guard-lower-south-west", "Tautmantas (South Wall Sentry)", MapPoint::new(-38.0, 140.0), true, 0.4),
        ("wall-guard-lower-south-east", "Rimgaudas (Bridgehead Wall Guard)", MapPoint::new(8.0, 120.0), false, 1.8),
        ("wall-guard-lower-west", "Narimantas (Kluczysko Wall Patrol)", MapPoint::new(-60.0, 237.0), true, 3.1),
        ("wall-guard-lower-se-gate", "Butvydas (SE Gate Wall Sentry)", MapPoint::new(94.0, 182.0), false, 4.5),
        ("wall-guard-lower-north", "Žvelgaitis (North Rampart Sentry)", MapPoint::new(10.0, 310.0), true, 5.7),
    ];
    for &(id, name, hint, patrol, phase) in lower_posts {
        push_wall_guard(
            &hillfort.lower_spans,
            id,
            name,
            NpcRole::Guard,
            "Góra Zamkowa — Lower Rampart Gallery",
            "lower_wall_watch_1270",
            "Watching the canal bridge and approaches from the timber gallery.",
            hint,
            patrol,
            guard_attire([0.46, 0.22, 0.18], Some([0.24, 0.28, 0.22]), true),
            phase,
        );
    }

    // Upper rampart fighting-gallery sentries & patrols (each inherits its span's true crown_extra_m)
    let upper_posts: &[(&'static str, &'static str, MapPoint, bool, f32)] = &[
        ("wall-guard-upper-south", "Vaišvilkas (Upper South Rampart)", MapPoint::new(10.0, 198.0), true, 0.9),
        ("wall-guard-upper-ne-left", "Karijotas (Upper NE Gate Flank)", MapPoint::new(48.0, 240.0), false, 2.4),
        ("wall-guard-upper-west", "Girdenis (Upper West Crest)", MapPoint::new(-16.0, 232.0), true, 3.8),
    ];
    for &(id, name, hint, patrol, phase) in upper_posts {
        push_wall_guard(
            &hillfort.upper_spans,
            id,
            name,
            NpcRole::RetinueWarrior,
            "Góra Zamkowa — Upper Rampart Gallery",
            "upper_wall_watch_1270",
            "Guarding the inner citadel rampart above the majdan.",
            hint,
            patrol,
            guard_attire([0.56, 0.16, 0.14], Some([0.22, 0.20, 0.24]), true),
            phase,
        );
    }

    // Site 12 Eastern Frontier Rampart guards
    let site12_posts: &[(&'static str, &'static str, MapPoint, f32)] = &[
        ("wall-guard-site12-south", "Tautvilas (Site 12 South Wall)", MapPoint::new(263.0, 178.0), 1.2),
        ("wall-guard-site12-north", "Mantvydas (Site 12 North Wall)", MapPoint::new(267.0, 222.0), 4.1),
    ];
    for &(id, name, hint, phase) in site12_posts {
        push_wall_guard(
            &settlement.site12_rampart.spans,
            id,
            name,
            NpcRole::Guard,
            "Site 12 Eastern Rampart",
            "site12_wall_watch_1270",
            "Watching the eastern isthmus between Szurpiły and Jegłówek.",
            hint,
            true,
            guard_attire([0.34, 0.30, 0.20], Some([0.24, 0.22, 0.18]), false),
            phase,
        );
    }

    // Watchtower platform lookouts resolved directly from placed watchtower centers, facing outward
    let find_tower = |id: &str, fallback: MapPoint| {
        settlement
            .buildings
            .iter()
            .find(|b| b.id == id)
            .map(|b| b.center)
            .unwrap_or(fallback)
    };
    let jeglowek_tower = find_tower("watchtower-jeglowek-island", marks.jeglowek_watchtower_island);
    let eastern_ridge_tower = find_tower("watchtower-eastern-ridge", MapPoint::new(255.0, 322.0));

    type LookoutSpec = (&'static str, &'static str, MapPoint, (f32, f32), f32);
    let tower_lookouts: &[LookoutSpec] = &[
        (
            "tower-guard-majdan-south",
            "Giedrius (Majdan Signal Lookout)",
            hillfort.majdan_watchtower,
            (0.95, -0.85),
            0.6,
        ),
        (
            "tower-guard-majdan-north",
            "Šarūnas (Majdan Beacon Keeper)",
            hillfort.majdan_watchtower,
            (-0.90, 0.90),
            3.3,
        ),
        (
            "tower-guard-jeglowek-island",
            "Vytenis (Jegłówek Island Watch)",
            jeglowek_tower,
            (0.85, -0.75),
            2.1,
        ),
        (
            "tower-guard-eastern-ridge",
            "Butegeidis (Eastern Ridge Watch)",
            eastern_ridge_tower,
            (0.85, -0.85),
            5.0,
        ),
    ];
    for &(id, name, tower_center, (oe, on), phase) in tower_lookouts {
        let station = MapPoint::new(tower_center.east_m + oe, tower_center.north_m + on);
        npcs.push(NpcActor {
            id,
            display_name: name,
            role: NpcRole::Guard,
            faction: NpcFaction::Yotvingian,
            district: "Watchtower Signal Network",
            dialogue: DialogueHook {
                topic_id: "watchtower_beacon_1270",
                interaction_radius_m: 3.5,
                greeting_hint: "Ready to light the signal beacon at the first sight of riders.",
            },
            attire: guard_attire([0.48, 0.18, 0.15], Some([0.28, 0.22, 0.16]), true),
            behavior: NpcBehavior::ElevatedWatch {
                station,
                facing_yaw: outward_yaw(station, tower_center),
                deck: ElevatedDeck::WatchtowerPlatform {
                    tower_center,
                    deck_offset_m: 6.31,
                },
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: phase,
        });
    }

    // =========================================================================
    // 8. OUTER MOUNTED HORSE GUARDS PATROLLING OUTSIDE THE WALLS (4 gentle, wide loops)
    // =========================================================================
    type CavalrySpec = (
        &'static str,
        &'static str,
        &'static str,
        Vec<MapPoint>,
        [f32; 3],
        [f32; 3],
        f32,
    );
    let outer_cavalry: &[CavalrySpec] = &[
        (
            "cavalry-outer-east-site12",
            "Vykis (Outer Site 12 Rider)",
            "Eastern Frontier Outside Site 12",
            vec![
                MapPoint::new(288.0, 178.0),
                MapPoint::new(304.0, 184.0),
                MapPoint::new(302.0, 200.0),
                MapPoint::new(288.0, 196.0),
            ],
            [0.44, 0.16, 0.14],
            [0.32, 0.20, 0.12],
            0.7,
        ),
        (
            "cavalry-outer-hillfort-se",
            "Kęsgaila (Outer Eastern Patrol)",
            "Site 3b to Site 12 Outer Meadow",
            vec![
                MapPoint::new(232.0, 194.0),
                MapPoint::new(252.0, 196.0),
                MapPoint::new(250.0, 212.0),
                MapPoint::new(230.0, 210.0),
            ],
            [0.24, 0.34, 0.22],
            [0.78, 0.75, 0.70],
            2.4,
        ),
        (
            "cavalry-outer-west-approaches",
            "Jaunutis (Outer Western Patrol)",
            "Podgrodzie Outer Western Perimeter",
            vec![
                MapPoint::new(-194.0, -22.0),
                MapPoint::new(-208.0, -32.0),
                MapPoint::new(-206.0, -48.0),
                MapPoint::new(-192.0, -40.0),
            ],
            [0.36, 0.26, 0.16],
            [0.30, 0.18, 0.11],
            4.2,
        ),
        (
            "cavalry-outer-south-meadow",
            "Lubartas (Outer Southern Rider)",
            "Podgrodzie Outer SE Lakeshore",
            vec![
                MapPoint::new(-56.0, -158.0),
                MapPoint::new(-42.0, -162.0),
                MapPoint::new(-44.0, -178.0),
                MapPoint::new(-58.0, -172.0),
            ],
            [0.52, 0.22, 0.16],
            [0.76, 0.73, 0.68],
            5.5,
        ),
    ];
    for (id, name, district, waypoints, tunic, horse_coat, phase) in outer_cavalry {
        npcs.push(NpcActor {
            id,
            display_name: name,
            role: NpcRole::MountedWarrior,
            faction: NpcFaction::Yotvingian,
            district,
            dialogue: DialogueHook {
                topic_id: "outer_cavalry_patrol_1270",
                interaction_radius_m: 4.0,
                greeting_hint: "Scouting the outer approaches beyond the ramparts on horseback.",
            },
            attire: guard_attire(*tunic, Some([0.24, 0.20, 0.16]), true),
            behavior: NpcBehavior::PatrolLoop {
                waypoints: waypoints.clone(),
                speed_m_s: 3.3,
                pause_secs: 0.0,
            },
            mounted: true,
            horse_coat_rgb: *horse_coat,
            phase_offset: *phase,
        });
    }

    // =========================================================================
    // 9. VILLAGE CHILDREN PLAYING & DOING CHORES (14 kids across all districts)
    // =========================================================================
    type PlayingChildSpec = (
        &'static str,
        &'static str,
        &'static str,
        Vec<MapPoint>,
        [f32; 3],
        HeadgearKind,
        f32,
    );
    let playing_children: &[PlayingChildSpec] = &[
        (
            "child-play-targowisko-1",
            "Vytautas (Playing Tag)",
            "Targowisko Market & Craft Quarter",
            vec![
                MapPoint::new(-98.0, -16.0),
                MapPoint::new(-93.5, -11.0),
                MapPoint::new(-96.0, -5.5),
                MapPoint::new(-100.5, -11.0),
            ],
            [0.64, 0.34, 0.18],
            HeadgearKind::BareHead,
            0.22,
        ),
        (
            "child-play-targowisko-2",
            "Aldona (Chasing Friend)",
            "Targowisko Market & Craft Quarter",
            vec![
                MapPoint::new(-96.0, -5.5),
                MapPoint::new(-100.5, -11.0),
                MapPoint::new(-98.0, -16.0),
                MapPoint::new(-93.5, -11.0),
            ],
            [0.58, 0.24, 0.28],
            HeadgearKind::LinenHeadscarf,
            1.65,
        ),
        (
            "child-play-podgrodzie-1",
            "Dovydas (Street Tag)",
            "Podgrodzie Homesteads",
            vec![
                MapPoint::new(-118.0, -48.0),
                MapPoint::new(-122.0, -56.0),
                MapPoint::new(-126.0, -64.0),
                MapPoint::new(-121.0, -54.0),
            ],
            [0.34, 0.46, 0.30],
            HeadgearKind::BareHead,
            0.48,
        ),
        (
            "child-play-podgrodzie-2",
            "Laima (Street Tag)",
            "Podgrodzie Homesteads",
            vec![
                MapPoint::new(-126.0, -64.0),
                MapPoint::new(-121.0, -54.0),
                MapPoint::new(-118.0, -48.0),
                MapPoint::new(-122.0, -56.0),
            ],
            [0.68, 0.52, 0.24],
            HeadgearKind::LinenHeadscarf,
            2.12,
        ),
        (
            "child-play-noble-yard",
            "Žygis (Nobleman's Son)",
            "Noble Zagroda Compound",
            vec![
                MapPoint::new(-156.0, -23.0),
                MapPoint::new(-149.0, -26.0),
                MapPoint::new(-152.0, -32.0),
                MapPoint::new(-157.0, -29.0),
            ],
            [0.54, 0.18, 0.20],
            HeadgearKind::WoolCap,
            0.85,
        ),
        (
            "child-play-site3b",
            "Danutė (Pondside Play)",
            "Site 3b Eastern Settlement",
            vec![
                MapPoint::new(150.0, 224.0),
                MapPoint::new(146.5, 231.0),
                MapPoint::new(152.5, 234.0),
                MapPoint::new(155.0, 227.0),
            ],
            [0.38, 0.48, 0.54],
            HeadgearKind::LinenHeadscarf,
            3.35,
        ),
    ];
    for (id, name, district, waypoints, tunic, headgear, phase) in playing_children {
        npcs.push(NpcActor {
            id,
            display_name: name,
            role: NpcRole::Child,
            faction: NpcFaction::Yotvingian,
            district,
            dialogue: DialogueHook {
                topic_id: "village_children_play_1270",
                interaction_radius_m: 3.0,
                greeting_hint: "Laughing and racing friends across the settlement green.",
            },
            attire: PeriodAttire {
                tunic_rgb: *tunic,
                cloak_rgb: None,
                trousers_rgb: [0.34, 0.29, 0.23],
                headgear: *headgear,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::None,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: waypoints.clone(),
                speed_m_s: 2.45,
                pause_secs: 0.45,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: *phase,
        });
    }

    // Smithy bellows boy stationed cleanly inside the smithy pavilion beside the glowing forge hearth
    npcs.push(NpcActor {
        id: "child-chore-smithy-helper",
        display_name: "Kęstis (Smithy Bellows Boy)",
        role: NpcRole::Child,
        faction: NpcFaction::Yotvingian,
        district: "Targowisko Market & Craft Quarter",
        dialogue: DialogueHook {
            topic_id: "village_children_chores_1270",
            interaction_radius_m: 3.0,
            greeting_hint: "Pumping the leather bellows to keep Gintaras's charcoal glowing white-hot.",
        },
        attire: PeriodAttire {
            tunic_rgb: [0.36, 0.31, 0.25],
            cloak_rgb: None,
            trousers_rgb: [0.30, 0.26, 0.21],
            headgear: HeadgearKind::BareHead,
            has_mail_hauberk: false,
            has_beard: false,
            carried_item: CarriedItem::None,
        },
        behavior: NpcBehavior::IndoorWorkLoop {
            building_id: "targowisko-smithy",
            station: helper_station,
            floor_y: smithy_floor_y,
            facing_yaw: helper_yaw,
            work_kind: WorkKind::ChildChores,
        },
        mounted: false,
        horse_coat_rgb: default_bay,
        phase_offset: 1.74,
    });

    // 7 outdoor children doing daily village chores (carrying baskets, feeding chickens, fetching water)
    type WorkChildSpec = (
        &'static str,
        &'static str,
        &'static str,
        MapPoint,
        f32,
        [f32; 3],
        HeadgearKind,
        CarriedItem,
        f32,
    );
    let chore_work_children: &[WorkChildSpec] = &[
        (
            "child-chore-chickens-mkt",
            "Rasa (Feeding Market Chickens)",
            "Targowisko Market & Craft Quarter",
            MapPoint::new(-103.0, -21.0),
            0.85,
            [0.52, 0.36, 0.26],
            HeadgearKind::LinenHeadscarf,
            CarriedItem::WovenBasket,
            0.31,
        ),
        (
            "child-chore-potter-clay",
            "Eglė (Fetching Potter's Clay)",
            "Targowisko Market & Craft Quarter",
            MapPoint::new(-110.5, 6.5),
            -0.75,
            [0.46, 0.38, 0.28],
            HeadgearKind::LinenHeadscarf,
            CarriedItem::WovenBasket,
            2.58,
        ),
        (
            "child-chore-site3b-water",
            "Povilas (Drawing Pond Water)",
            "Site 3b Eastern Settlement",
            MapPoint::new(155.5, 232.0),
            0.55,
            [0.36, 0.44, 0.32],
            HeadgearKind::WoolCap,
            CarriedItem::WovenBasket,
            3.12,
        ),
        (
            "child-chore-podgrodzie-yard",
            "Giedrė (Sweeping Homestead)",
            "Podgrodzie Homesteads",
            MapPoint::new(-112.0, -34.0),
            -0.45,
            [0.58, 0.42, 0.26],
            HeadgearKind::LinenHeadscarf,
            CarriedItem::WovenBasket,
            4.67,
        ),
    ];
    for &(id, name, district, station, yaw, tunic, headgear, item, phase) in chore_work_children {
        npcs.push(NpcActor {
            id,
            display_name: name,
            role: NpcRole::Child,
            faction: NpcFaction::Yotvingian,
            district,
            dialogue: DialogueHook {
                topic_id: "village_children_chores_1270",
                interaction_radius_m: 3.0,
                greeting_hint: "Helping the family with daily chores around the homestead.",
            },
            attire: PeriodAttire {
                tunic_rgb: tunic,
                cloak_rgb: None,
                trousers_rgb: [0.30, 0.26, 0.21],
                headgear,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: item,
            },
            behavior: NpcBehavior::WorkLoop {
                station,
                facing_yaw: yaw,
                work_kind: WorkKind::ChildChores,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: phase,
        });
    }

    let chore_errand_children: &[PlayingChildSpec] = &[
        (
            "child-errand-boardwalk-north",
            "Lukas (Grain Basket Errand)",
            "Podgrodzie Homesteads",
            vec![
                MapPoint::new(-114.0, -40.0),
                MapPoint::new(-100.0, -14.0),
                MapPoint::new(-93.2, -5.0),
                MapPoint::new(-91.2, 4.0),
                MapPoint::new(-93.2, -5.0),
                MapPoint::new(-100.0, -14.0),
            ],
            [0.42, 0.36, 0.24],
            HeadgearKind::WoolCap,
            0.55,
        ),
        (
            "child-errand-noble-road",
            "Aušra (Carrying Linen Bundle)",
            "Podgrodzie Homesteads",
            vec![
                MapPoint::new(-114.0, -40.0),
                MapPoint::new(-129.0, -34.0),
                MapPoint::new(-141.0, -29.5),
                MapPoint::new(-129.0, -34.0),
            ],
            [0.62, 0.38, 0.34],
            HeadgearKind::LinenHeadscarf,
            1.91,
        ),
        (
            "child-errand-west-podgrodzie",
            "Tomas (Carrying Kindling)",
            "Podgrodzie Homesteads",
            vec![
                MapPoint::new(-138.0, -96.0),
                MapPoint::new(-155.0, -84.0),
                MapPoint::new(-164.0, -64.0),
                MapPoint::new(-155.0, -84.0),
            ],
            [0.36, 0.42, 0.34],
            HeadgearKind::BareHead,
            2.83,
        ),
    ];
    for (id, name, district, waypoints, tunic, headgear, phase) in chore_errand_children {
        npcs.push(NpcActor {
            id,
            display_name: name,
            role: NpcRole::Child,
            faction: NpcFaction::Yotvingian,
            district,
            dialogue: DialogueHook {
                topic_id: "village_children_chores_1270",
                interaction_radius_m: 3.0,
                greeting_hint: "Carrying baskets along the timber boardwalk for mother.",
            },
            attire: PeriodAttire {
                tunic_rgb: *tunic,
                cloak_rgb: None,
                trousers_rgb: [0.30, 0.26, 0.21],
                headgear: *headgear,
                has_mail_hauberk: false,
                has_beard: false,
                carried_item: CarriedItem::WovenBasket,
            },
            behavior: NpcBehavior::PatrolLoop {
                waypoints: waypoints.clone(),
                speed_m_s: 1.25,
                pause_secs: 1.6,
            },
            mounted: false,
            horse_coat_rgb: default_bay,
            phase_offset: *phase,
        });
    }

    npcs
}

fn segment_yaw(a: MapPoint, b: MapPoint) -> f32 {
    // Align local +Z (facing forward) along world travel vector (dx, 0, -dn)
    let dx = b.east_m - a.east_m;
    let dz = -(b.north_m - a.north_m);
    dx.atan2(dz)
}

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut diff = (b - a).rem_euclid(std::f32::consts::TAU);
    if diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    }
    a + diff * t.clamp(0.0, 1.0)
}

/// Evaluates a looping waypoint path with zero heap allocations, optional waypoint pauses,
/// and smooth corner yaw blending. Returns `(position, facing_yaw, is_moving)`.
pub fn evaluate_patrol_pose(
    waypoints: &[MapPoint],
    speed_m_s: f32,
    pause_secs: f32,
    elapsed_secs: f32,
) -> (MapPoint, f32, bool) {
    let n = waypoints.len();
    if n == 0 {
        return (MapPoint::new(0.0, 0.0), 0.0, false);
    }
    if n == 1 {
        return (waypoints[0], 0.0, false);
    }

    let speed = speed_m_s.max(0.05);
    let pause = pause_secs.max(0.0);
    let mut total_secs = 0.0_f32;
    for i in 0..n {
        let a = waypoints[i];
        let b = waypoints[(i + 1) % n];
        total_secs += a.distance_to(b).max(0.01) / speed + pause;
    }

    let mut t_rem = elapsed_secs.rem_euclid(total_secs.max(0.01));
    for i in 0..n {
        let a = waypoints[i];
        let b = waypoints[(i + 1) % n];
        let move_secs = a.distance_to(b).max(0.01) / speed;
        let seg_yaw = segment_yaw(a, b);
        let next_b = waypoints[(i + 2) % n];
        let next_yaw = segment_yaw(b, next_b);

        if t_rem <= move_secs {
            let frac = (t_rem / move_secs).clamp(0.0, 1.0);
            let pos = MapPoint::new(
                a.east_m + (b.east_m - a.east_m) * frac,
                a.north_m + (b.north_m - a.north_m) * frac,
            );
            // Smoothly blend yaw across the last 18% of a segment when there is no dwell pause
            // (so horses & boats carve organic turns instead of snapping 90-180 degrees).
            let yaw = if pause < 0.05 && frac > 0.82 {
                let blend = ((frac - 0.82) / 0.18).clamp(0.0, 1.0);
                let smooth = blend * blend * (3.0 - 2.0 * blend);
                lerp_angle(seg_yaw, next_yaw, smooth * 0.5)
            } else if pause < 0.05 && frac < 0.18 {
                let prev_a = waypoints[(i + n - 1) % n];
                let prev_yaw = segment_yaw(prev_a, a);
                let blend = (frac / 0.18).clamp(0.0, 1.0);
                let smooth = blend * blend * (3.0 - 2.0 * blend);
                lerp_angle(prev_yaw, seg_yaw, 0.5 + smooth * 0.5)
            } else {
                seg_yaw
            };
            return (pos, yaw, true);
        }
        t_rem -= move_secs;

        if t_rem <= pause || i + 1 == n {
            // Smoothly turn from incoming heading toward outgoing heading during the pause dwell
            let pause_frac = if pause > 1e-4 {
                (t_rem / pause).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let turn_t = ((pause_frac - 0.55) / 0.45).clamp(0.0, 1.0);
            let smooth = turn_t * turn_t * (3.0 - 2.0 * turn_t);
            let yaw = lerp_angle(seg_yaw, next_yaw, smooth);
            return (b, yaw, false);
        }
        t_rem -= pause;
    }
    (waypoints[0], segment_yaw(waypoints[0], waypoints[1]), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::props::walkable_surface_y;
    use std::{collections::HashSet, fs, path::PathBuf};

    fn load_sampler() -> TerrainSampler {
        let gis = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(gis).unwrap()
    }

    #[test]
    fn populates_all_required_1270_roles_mounted_warriors_fishermen_and_dialogue_hooks() {
        let sampler = load_sampler();
        let npcs = plan_npcs(&sampler);

        assert!(
            npcs.len() >= 30,
            "expected >= 30 living 1270 NPCs, got {}",
            npcs.len()
        );
        assert!(npcs.iter().any(|n| n.role == NpcRole::Blacksmith));
        assert!(npcs.iter().any(|n| n.role == NpcRole::Potter));
        assert!(npcs.iter().any(|n| n.role == NpcRole::Beekeeper));
        assert!(
            npcs.iter().filter(|n| n.role == NpcRole::Merchant).count() >= 3,
            "expected >= 3 Targowisko merchants"
        );
        assert!(
            npcs.iter()
                .filter(|n| matches!(n.role, NpcRole::Guard | NpcRole::RetinueWarrior))
                .count()
                >= 5,
            "expected >= 5 guards & retinue warriors"
        );
        assert!(
            npcs.iter()
                .filter(|n| n.mounted && n.role == NpcRole::MountedWarrior)
                .count()
                >= 3,
            "expected >= 3 mounted Yotvingian warriors"
        );
        assert!(
            npcs.iter().any(|n| n.role == NpcRole::FishermanPier),
            "expected pier fishermen"
        );
        assert!(
            npcs.iter().any(|n| n.role == NpcRole::FishermanNet),
            "expected shore net-tending fishermen"
        );
        assert!(
            npcs.iter().filter(|n| n.role == NpcRole::FishermanBoat).count() >= 2,
            "expected >= 2 fishermen paddling dugout boats"
        );

        let mut ids = HashSet::new();
        for npc in &npcs {
            assert!(ids.insert(npc.id), "duplicate NPC id: {}", npc.id);
            assert!(!npc.display_name.is_empty());
            assert!(
                !npc.dialogue.topic_id.is_empty(),
                "NPC {} must have a dialogue topic_id ready for future dialogue",
                npc.id
            );
            assert!(
                npc.dialogue.interaction_radius_m >= 2.0,
                "NPC {} interaction radius too small",
                npc.id
            );
        }
    }

    #[test]
    fn keeps_all_land_and_mounted_routes_on_walkable_dry_surfaces_and_boats_on_water() {
        let sampler = load_sampler();
        let npcs = plan_npcs(&sampler);
        assert!(!npcs.is_empty());

        for npc in &npcs {
            match &npc.behavior {
                NpcBehavior::WorkLoop { station, .. } => {
                    let walk_y = walkable_surface_y(&sampler, *station);
                    if let Some(wy) = sampler.water_surface_world_y(*station) {
                        assert!(
                            walk_y > wy + 0.35,
                            "work NPC {} stands in water at {:?} (walk_y={walk_y:.2}, water_y={wy:.2})",
                            npc.id,
                            station
                        );
                    }
                }
                NpcBehavior::IndoorWorkLoop {
                    station, floor_y, ..
                } => {
                    assert!(
                        *floor_y >= sampler.world_y(*station) - 0.1,
                        "indoor NPC {} floor_y ({floor_y:.2}) sits below ground ({:.2})",
                        npc.id,
                        sampler.world_y(*station)
                    );
                }
                NpcBehavior::PatrolLoop {
                    waypoints,
                    speed_m_s,
                    ..
                } => {
                    assert!(waypoints.len() >= 2 && *speed_m_s > 0.2);
                    for i in 0..waypoints.len() {
                        let a = waypoints[i];
                        let b = waypoints[(i + 1) % waypoints.len()];
                        for step in 0..=4 {
                            let t = step as f32 / 4.0;
                            let pt = MapPoint::new(
                                a.east_m + (b.east_m - a.east_m) * t,
                                a.north_m + (b.north_m - a.north_m) * t,
                            );
                            let walk_y = walkable_surface_y(&sampler, pt);
                            if let Some(wy) = sampler.water_surface_world_y(pt) {
                                assert!(
                                    walk_y > wy + 0.35,
                                    "patrol NPC {} crosses open water at {:?} (walk_y={walk_y:.2}, water_y={wy:.2})",
                                    npc.id,
                                    pt
                                );
                            }
                        }
                    }
                }
                NpcBehavior::ElevatedWatch { station, deck, .. } => {
                    let y = deck.surface_y(&sampler, *station);
                    assert!(
                        y > sampler.world_y(*station) + 2.0,
                        "elevated guard {} must stand on an elevated wall or tower deck",
                        npc.id
                    );
                }
                NpcBehavior::ElevatedPatrol {
                    waypoints,
                    speed_m_s,
                    deck,
                    ..
                } => {
                    assert!(waypoints.len() >= 2 && *speed_m_s > 0.2);
                    for &pt in waypoints {
                        let y = deck.surface_y(&sampler, pt);
                        assert!(
                            y > sampler.world_y(pt) + 2.0,
                            "elevated patrol guard {} must stand on an elevated rampart gallery",
                            npc.id
                        );
                    }
                }
                NpcBehavior::BoatLoop {
                    waypoints,
                    speed_m_s,
                } => {
                    assert!(waypoints.len() >= 3 && *speed_m_s > 0.2);
                    for i in 0..waypoints.len() {
                        let a = waypoints[i];
                        let b = waypoints[(i + 1) % waypoints.len()];
                        for step in 0..=4 {
                            let t = step as f32 / 4.0;
                            let pt = MapPoint::new(
                                a.east_m + (b.east_m - a.east_m) * t,
                                a.north_m + (b.north_m - a.north_m) * t,
                            );
                            assert!(
                                sampler.is_water(pt),
                                "boat fisherman {} segment {:?} -> {:?} (t={t:.2}) must stay on lake water",
                                npc.id,
                                a,
                                b
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn keeps_npc_stations_and_patrol_paths_clear_of_buildings_watchtower_carts_palisades_yards_and_boats() {
        let sampler = load_sampler();
        let npcs = plan_npcs(&sampler);
        let settlement = crate::settlement::plan_settlement(&sampler);
        let hillfort = crate::hillfort::plan_hillfort();
        let props = crate::props::plan_micro_props(&sampler, &settlement);
        let waterfront = crate::waterfront::plan_waterfront(&sampler);
        let colliders = crate::collision::WorldColliders::build(&sampler, &settlement, &hillfort, &props);

        let point_inside_obb = |pt: MapPoint, center: MapPoint, yaw_rad: f32, w: f32, d: f32| {
            let de = pt.east_m - center.east_m;
            let dn = pt.north_m - center.north_m;
            let dz = -dn;
            let c = yaw_rad.cos();
            let s = yaw_rad.sin();
            let lx = de * c - dz * s;
            let lz = de * s + dz * c;
            lx.abs() < w * 0.5 + 0.25 && lz.abs() < d * 0.5 + 0.25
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

        let mut collisions = Vec::new();
        let check_land_clear = |collisions: &mut Vec<String>, npc_id: &str, mounted: bool, pt: MapPoint| {
            for b in &settlement.buildings {
                let spec = b.kind.spec();
                if point_inside_obb(pt, b.center, b.yaw_rad, spec.width_m, spec.depth_m) {
                    collisions.push(format!(
                        "NPC {npc_id} at ({:.1}, {:.1}) clips building {} ({:?}) at ({:.1}, {:.1})",
                        pt.east_m, pt.north_m, b.id, b.kind, b.center.east_m, b.center.north_m
                    ));
                }
            }
            let hall_spec = crate::architecture::BuildingKind::GarrisonHall.spec();
            for h in &hillfort.majdan_halls {
                if point_inside_obb(pt, h.center, h.yaw_rad, hall_spec.width_m, hall_spec.depth_m) {
                    collisions.push(format!(
                        "NPC {npc_id} at ({:.1}, {:.1}) clips hillfort hall {} at ({:.1}, {:.1})",
                        pt.east_m, pt.north_m, h.id, h.center.east_m, h.center.north_m
                    ));
                }
            }
            // Central majdan watchtower (4.2 x 4.2 m)
            if point_inside_obb(pt, hillfort.majdan_watchtower, 0.0, 4.2, 4.2) {
                collisions.push(format!(
                    "NPC {npc_id} at ({:.1}, {:.1}) clips majdan watchtower at ({:.1}, {:.1})",
                    pt.east_m, pt.north_m, hillfort.majdan_watchtower.east_m, hillfort.majdan_watchtower.north_m
                ));
            }
            // Eastern shore palisade segments
            for pair in hillfort.eastern_shore_palisade.windows(2) {
                if dist_to_segment(pt, pair[0], pair[1]) < 0.85 {
                    collisions.push(format!(
                        "NPC {npc_id} at ({:.1}, {:.1}) clips eastern_shore_palisade",
                        pt.east_m, pt.north_m
                    ));
                }
            }
            // Parked wooden carts (bed 2.15 x 1.24 m + pull shafts to +2.35 m and wheels ±0.82 m)
            for p in &props.props {
                if p.kind == crate::props::PropKind::WoodenCart
                    && point_inside_obb(pt, p.point, p.yaw_rad, 3.6, 1.8)
                {
                    collisions.push(format!(
                        "NPC {npc_id} at ({:.1}, {:.1}) clips wooden cart at ({:.1}, {:.1})",
                        pt.east_m, pt.north_m, p.point.east_m, p.point.north_m
                    ));
                }
            }
            // Same physical solid-obstacle rules as the player (wider clearance for outer cavalry)
            let radius = if mounted && npc_id.starts_with("cavalry-outer-") {
                0.70
            } else {
                0.28
            };
            if colliders.is_blocked(pt, radius) {
                collisions.push(format!(
                    "NPC {npc_id} at ({:.1}, {:.1}) violates WorldColliders solid obstacle (r={radius:.2})",
                    pt.east_m, pt.north_m
                ));
            }
            if mounted && npc_id.starts_with("cavalry-outer-") {
                let slope = sampler.slope_radians(pt);
                if slope > 0.38 {
                    collisions.push(format!(
                        "Outer cavalry {npc_id} at ({:.1}, {:.1}) rides too steep slope ({:.2} rad)",
                        pt.east_m, pt.north_m, slope
                    ));
                }
            }
            // No NPC walking or riding across standing grain crop fields (including boundary rails)
            for field in &settlement.crop_fields {
                if point_inside_obb(
                    pt,
                    field.center,
                    field.yaw_rad,
                    field.width_m + 0.6,
                    field.depth_m + 0.6,
                ) {
                    collisions.push(format!(
                        "NPC {npc_id} at ({:.1}, {:.1}) walks across crop field at ({:.1}, {:.1})",
                        pt.east_m, pt.north_m, field.center.east_m, field.center.north_m
                    ));
                }
            }
            // No NPC walking or riding across sacred Mosiężysko cremation stone rings
            for ring in &settlement.cremation_settings {
                if pt.distance_to(ring.center) < ring.radius_m + 1.5 {
                    collisions.push(format!(
                        "NPC {npc_id} at ({:.1}, {:.1}) crosses Mosiężysko cremation ring at ({:.1}, {:.1})",
                        pt.east_m, pt.north_m, ring.center.east_m, ring.center.north_m
                    ));
                }
            }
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

        for npc in &npcs {
            assert!(
                !npc.display_name.contains("Komat"),
                "NPC {} uses anachronistic 1264 leader Komat in 1270 AD",
                npc.id
            );
            match &npc.behavior {
                NpcBehavior::WorkLoop { station, .. } => {
                    check_land_clear(&mut collisions, npc.id, npc.mounted, *station)
                }
                NpcBehavior::IndoorWorkLoop {
                    building_id,
                    station,
                    floor_y,
                    ..
                } => {
                    let Some(host) = settlement.buildings.iter().find(|b| b.id == *building_id)
                    else {
                        collisions.push(format!(
                            "Indoor NPC {} references missing building {building_id}",
                            npc.id
                        ));
                        continue;
                    };
                    let spec = host.kind.spec();
                    let seat = crate::architecture::compute_foundation_seat(
                        &sampler,
                        host.center,
                        spec,
                        host.yaw_rad,
                    );
                    if (*floor_y - (seat.floor_y + 0.02)).abs() > 0.02 {
                        collisions.push(format!(
                            "Indoor NPC {} floor_y {floor_y:.2} != building {building_id} floor {:.2}",
                            npc.id,
                            seat.floor_y + 0.02
                        ));
                    }
                    if !point_inside_obb(
                        *station,
                        host.center,
                        host.yaw_rad,
                        spec.width_m - 1.0,
                        spec.depth_m - 1.0,
                    ) {
                        collisions.push(format!(
                            "Indoor NPC {} at ({:.1},{:.1}) is outside building {building_id}",
                            npc.id, station.east_m, station.north_m
                        ));
                    }
                }
                NpcBehavior::PatrolLoop { waypoints, .. } => {
                    for i in 0..waypoints.len() {
                        let a = waypoints[i];
                        let b = waypoints[(i + 1) % waypoints.len()];
                        let steps = ((a.distance_to(b) / 0.45).ceil() as usize).max(8);
                        for step in 0..=steps {
                            let t = step as f32 / steps as f32;
                            let pt = MapPoint::new(
                                a.east_m + (b.east_m - a.east_m) * t,
                                a.north_m + (b.north_m - a.north_m) * t,
                            );
                            check_land_clear(&mut collisions, npc.id, npc.mounted, pt);
                        }
                        // Ensure patrol paths don't walk through closed yard fence walls
                        for yard in &settlement.yards {
                            let n = yard.corners.len();
                            for side in 0..n {
                                if side == yard.gate_side {
                                    continue;
                                }
                                let c = yard.corners[side];
                                let d = yard.corners[(side + 1) % n];
                                if segs_intersect(a, b, c, d) {
                                    collisions.push(format!(
                                        "NPC {} segment ({:.1},{:.1})->({:.1},{:.1}) crosses fenced yard {} wall {}",
                                        npc.id, a.east_m, a.north_m, b.east_m, b.north_m, yard.id, side
                                    ));
                                }
                            }
                        }
                    }
                }
                NpcBehavior::ElevatedWatch {
                    station,
                    facing_yaw,
                    deck,
                } => match deck {
                    ElevatedDeck::RampartGallery {
                        total_height_m, ..
                    } => {
                        let matched = hillfort
                            .lower_spans
                            .iter()
                            .chain(hillfort.upper_spans.iter())
                            .chain(settlement.site12_rampart.spans.iter())
                            .find(|s| dist_to_segment(*station, s.a, s.b) <= 0.65);
                        match matched {
                            None => collisions.push(format!(
                                "Wall guard {} at ({:.1},{:.1}) is not on any rampart span",
                                npc.id, station.east_m, station.north_m
                            )),
                            Some(s) => {
                                let expected_h = s.base_height_m + s.crown_extra_m;
                                if (*total_height_m - expected_h).abs() > 0.02 {
                                    collisions.push(format!(
                                        "Wall guard {} deck height {total_height_m:.2} != span height {expected_h:.2}",
                                        npc.id
                                    ));
                                }
                            }
                        }
                    }
                    ElevatedDeck::WatchtowerPlatform { tower_center, .. } => {
                        let valid_tower = *tower_center == hillfort.majdan_watchtower
                            || settlement.buildings.iter().any(|b| {
                                b.kind == crate::architecture::BuildingKind::Watchtower
                                    && b.center.distance_to(*tower_center) < 0.05
                            });
                        if !valid_tower {
                            collisions.push(format!(
                                "Watchtower guard {} tower_center {:?} does not match any placed watchtower",
                                npc.id, tower_center
                            ));
                        }
                        let dist = station.distance_to(*tower_center);
                        if dist > 1.65 {
                            collisions.push(format!(
                                "Watchtower guard {} is {:.2}m off platform center {:?}",
                                npc.id, dist, tower_center
                            ));
                        }
                        if *tower_center == hillfort.majdan_watchtower {
                            let de = (station.east_m - tower_center.east_m).abs();
                            let dn = (station.north_m - tower_center.north_m).abs();
                            if de < 0.72 && dn < 0.72 {
                                collisions.push(format!(
                                    "Watchtower guard {} overlaps Majdan beacon fire",
                                    npc.id
                                ));
                            }
                        }
                        let out_e = station.east_m - tower_center.east_m;
                        let out_z = -(station.north_m - tower_center.north_m);
                        let face_dot = facing_yaw.sin() * out_e + facing_yaw.cos() * out_z;
                        if face_dot <= 0.0 {
                            collisions.push(format!(
                                "Watchtower guard {} faces inward (dot={face_dot:.2})",
                                npc.id
                            ));
                        }
                    }
                },
                NpcBehavior::ElevatedPatrol {
                    waypoints, deck, ..
                } => {
                    if let ElevatedDeck::RampartGallery {
                        total_height_m, ..
                    } = deck
                    {
                        for &pt in waypoints {
                            let matched = hillfort
                                .lower_spans
                                .iter()
                                .chain(hillfort.upper_spans.iter())
                                .chain(settlement.site12_rampart.spans.iter())
                                .find(|s| dist_to_segment(pt, s.a, s.b) <= 0.65);
                            match matched {
                                None => collisions.push(format!(
                                    "Wall patrol guard {} waypoint ({:.1},{:.1}) is not on a rampart span",
                                    npc.id, pt.east_m, pt.north_m
                                )),
                                Some(s) => {
                                    let expected_h = s.base_height_m + s.crown_extra_m;
                                    if (*total_height_m - expected_h).abs() > 0.02 {
                                        collisions.push(format!(
                                            "Wall patrol guard {} deck height {total_height_m:.2} != span height {expected_h:.2}",
                                            npc.id
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                NpcBehavior::BoatLoop { waypoints, .. } => {
                    for i in 0..waypoints.len() {
                        let a = waypoints[i];
                        let b = waypoints[(i + 1) % waypoints.len()];
                        let steps = ((a.distance_to(b) / 0.45).ceil() as usize).max(8);
                        for step in 0..=steps {
                            let t = step as f32 / steps as f32;
                            let pt = MapPoint::new(
                                a.east_m + (b.east_m - a.east_m) * t,
                                a.north_m + (b.north_m - a.north_m) * t,
                            );
                            for boat in &waterfront.boats {
                                if pt.distance_to(boat.center) < 3.2 {
                                    collisions.push(format!(
                                        "Boat NPC {} at ({:.1}, {:.1}) collides with static boat {} at ({:.1}, {:.1})",
                                        npc.id, pt.east_m, pt.north_m, boat.id, boat.center.east_m, boat.center.north_m
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(
            collisions.is_empty(),
            "NPC obstacle collisions:\n{}",
            collisions.join("\n")
        );
    }

    #[test]
    fn populates_wall_and_tower_guards_outer_mounted_cavalry_and_children() {
        let sampler = load_sampler();
        let npcs = plan_npcs(&sampler);

        let wall_and_tower_guards = npcs
            .iter()
            .filter(|n| {
                matches!(
                    n.behavior,
                    NpcBehavior::ElevatedWatch { .. } | NpcBehavior::ElevatedPatrol { .. }
                )
            })
            .count();
        assert!(
            wall_and_tower_guards >= 10,
            "expected >= 10 guards on outer walls and watchtowers, got {wall_and_tower_guards}"
        );

        let watchtower_guards = npcs
            .iter()
            .filter(|n| {
                matches!(
                    n.behavior,
                    NpcBehavior::ElevatedWatch {
                        deck: ElevatedDeck::WatchtowerPlatform { .. },
                        ..
                    }
                )
            })
            .count();
        assert!(
            watchtower_guards >= 3,
            "expected >= 3 watchtower lookouts, got {watchtower_guards}"
        );

        let mounted_count = npcs
            .iter()
            .filter(|n| n.mounted && n.role == NpcRole::MountedWarrior)
            .count();
        assert!(
            mounted_count >= 6,
            "expected >= 6 mounted warriors (including outer wall patrols), got {mounted_count}"
        );

        let children: Vec<&NpcActor> = npcs.iter().filter(|n| n.role == NpcRole::Child).collect();
        assert!(
            children.len() >= 12,
            "expected >= 12 children playing and doing chores, got {}",
            children.len()
        );
        let playing_children = children
            .iter()
            .filter(|c| {
                matches!(
                    c.behavior,
                    NpcBehavior::PatrolLoop { speed_m_s, .. } if speed_m_s >= 2.1
                )
            })
            .count();
        let chore_children = children.len() - playing_children;
        assert!(
            playing_children >= 5 && chore_children >= 5,
            "expected >= 5 playing children and >= 5 chore children, got {playing_children} playing / {chore_children} chores"
        );
        for child in &children {
            let s = child.body_scale();
            assert!(
                (0.58..=0.76).contains(&s),
                "child {} scale {s:.2} out of child proportion range",
                child.id
            );
            assert!(
                !child.attire.has_beard,
                "child {} must not have a beard",
                child.id
            );
        }
    }

    #[test]
    fn blacksmith_and_helper_work_inside_smithy_facing_anvil_and_hearth() {
        let sampler = load_sampler();
        let settlement = crate::settlement::plan_settlement(&sampler);
        let npcs = plan_npcs(&sampler);

        let smithy = settlement
            .buildings
            .iter()
            .find(|b| b.id == "targowisko-smithy")
            .expect("targowisko-smithy must exist");
        let seat = crate::architecture::compute_foundation_seat(
            &sampler,
            smithy.center,
            smithy.kind.spec(),
            smithy.yaw_rad,
        );

        let local_to_map = |lx: f32, lz: f32| {
            crate::architecture::building_local_to_map(smithy.center, smithy.yaw_rad, lx, lz)
        };
        let anvil_pt = local_to_map(0.85, 0.35);
        let hearth_pt = local_to_map(-1.35, -0.78);
        let tub_pt = local_to_map(1.85, -0.45);
        let posts = [
            local_to_map(-3.1, -2.1),
            local_to_map(0.0, -2.1),
            local_to_map(3.1, -2.1),
            local_to_map(-3.1, 2.1),
            local_to_map(0.0, 2.1),
            local_to_map(3.1, 2.1),
        ];

        let smith = npcs
            .iter()
            .find(|n| n.id == "gintaras-blacksmith")
            .expect("gintaras-blacksmith must exist");
        let NpcBehavior::IndoorWorkLoop {
            building_id,
            station: smith_pt,
            floor_y: smith_y,
            facing_yaw: smith_yaw,
            work_kind,
        } = smith.behavior
        else {
            panic!(
                "gintaras-blacksmith must use IndoorWorkLoop inside targowisko-smithy, got {:?}",
                smith.behavior
            );
        };
        assert_eq!(building_id, "targowisko-smithy");
        assert_eq!(work_kind, WorkKind::HammeringAnvil);
        assert!(
            (smith_y - (seat.floor_y + 0.02)).abs() < 0.01,
            "blacksmith floor_y {smith_y:.2} must match smithy pad {:.2}",
            seat.floor_y + 0.02
        );
        let anvil_dist = smith_pt.distance_to(anvil_pt);
        assert!(
            (0.45..=0.80).contains(&anvil_dist),
            "blacksmith must stand within hammer reach (0.45..=0.80m) of anvil, got {anvil_dist:.2}m"
        );
        let to_anvil_e = anvil_pt.east_m - smith_pt.east_m;
        let to_anvil_z = -(anvil_pt.north_m - smith_pt.north_m);
        let to_len = to_anvil_e.hypot(to_anvil_z).max(1e-4);
        let dot = smith_yaw.sin() * (to_anvil_e / to_len) + smith_yaw.cos() * (to_anvil_z / to_len);
        assert!(
            dot > 0.85,
            "blacksmith must face the iron anvil (dot={dot:.2})"
        );

        let helper = npcs
            .iter()
            .find(|n| n.id == "child-chore-smithy-helper")
            .expect("child-chore-smithy-helper must exist");
        let NpcBehavior::IndoorWorkLoop {
            building_id: h_bld,
            station: helper_pt,
            floor_y: helper_y,
            facing_yaw: helper_yaw,
            ..
        } = helper.behavior
        else {
            panic!("smithy bellows helper must work inside targowisko-smithy");
        };
        assert_eq!(h_bld, "targowisko-smithy");
        assert!((helper_y - (seat.floor_y + 0.02)).abs() < 0.01);
        assert!(
            helper_pt.distance_to(smith_pt) >= 1.5,
            "smithy helper must stay clear of blacksmith"
        );
        assert!(
            helper_pt.distance_to(hearth_pt) >= 1.15,
            "smithy helper must stand clear of the stone forge hearth box"
        );
        for &npc_pt in &[smith_pt, helper_pt] {
            assert!(
                npc_pt.distance_to(tub_pt) >= 0.85,
                "smithy NPC at {npc_pt:?} clips water quenching tub"
            );
            for post in posts {
                assert!(
                    npc_pt.distance_to(post) >= 0.65,
                    "smithy NPC at {npc_pt:?} clips pavilion post at {post:?}"
                );
            }
        }
        let to_h_e = hearth_pt.east_m - helper_pt.east_m;
        let to_h_z = -(hearth_pt.north_m - helper_pt.north_m);
        let to_h_len = to_h_e.hypot(to_h_z).max(1e-4);
        let h_dot =
            helper_yaw.sin() * (to_h_e / to_h_len) + helper_yaw.cos() * (to_h_z / to_h_len);
        assert!(h_dot > 0.85, "smithy helper must face the forge hearth (dot={h_dot:.2})");
    }

    #[test]
    fn evaluates_patrol_pose_with_pause_dwell_and_smooth_facing_yaw() {
        let waypoints = [
            MapPoint::new(0.0, 0.0),
            MapPoint::new(10.0, 0.0),
            MapPoint::new(10.0, 10.0),
        ];
        // Moving +East (+X in Bevy) at 2 m/s with 1.5 s pause -> at t=2.5s we are halfway along seg 0
        let (p_east, yaw_east, moving_1) = evaluate_patrol_pose(&waypoints, 2.0, 1.5, 2.5);
        assert!(moving_1);
        assert!((p_east.east_m - 5.0).abs() < 0.05);
        assert!(p_east.north_m.abs() < 0.05);
        assert!((yaw_east - std::f32::consts::FRAC_PI_2).abs() < 0.05);

        // Pausing at (10, 0) during t in [5.0, 6.5]
        let (p_pause, _yaw_pause, moving_pause) = evaluate_patrol_pose(&waypoints, 2.0, 1.5, 5.5);
        assert!(!moving_pause);
        assert!((p_pause.east_m - 10.0).abs() < 0.05);
        assert!(p_pause.north_m.abs() < 0.05);

        // Moving +North (-Z in Bevy) along seg 1 -> at t=9.0s (5.0 + 1.5 + 2.5) we are at (10, 5)
        let (p_north, yaw_north, moving_2) = evaluate_patrol_pose(&waypoints, 2.0, 1.5, 9.0);
        assert!(moving_2);
        assert!((p_north.east_m - 10.0).abs() < 0.05);
        assert!((p_north.north_m - 5.0).abs() < 0.05);
        assert!((yaw_north.abs() - std::f32::consts::PI).abs() < 0.05);
    }

    #[test]
    fn resolves_drop_in_npc_glb_override_when_present() {
        let tmp = std::env::temp_dir().join("szurpily_npc_override_test");
        let dir = tmp.join("models/npcs");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("blacksmith.glb"), b"glTF").unwrap();

        assert_eq!(
            resolve_npc_override(&tmp, NpcRole::Blacksmith).as_deref(),
            Some("models/npcs/blacksmith.glb")
        );
        assert_eq!(resolve_npc_override(&tmp, NpcRole::Merchant), None);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn chief_sjurpa_patrols_upper_citadel_clear_of_structures_with_elite_regalia() {
        let sampler = load_sampler();
        let npcs = plan_npcs(&sampler);
        let chief = npcs
            .iter()
            .find(|n| n.id == "sjurpa-kunigas-chief")
            .expect("Chief Šjurpa must be spawned in plan_npcs");
        assert_eq!(chief.role, NpcRole::Chief);
        assert_eq!(chief.role.override_slug(), "chief");
        assert!((chief.body_scale() - 1.07).abs() < 1e-4);
        assert_eq!(chief.attire.headgear, HeadgearKind::FurTrimmedCap);
        assert_eq!(chief.attire.carried_item, CarriedItem::ChiefStaff);
        assert!(chief.attire.cloak_rgb.is_some());
        assert!(chief.attire.has_beard);

        let NpcBehavior::PatrolLoop { waypoints, .. } = &chief.behavior else {
            panic!("Chief Šjurpa must patrol the Upper Citadel");
        };
        let weapon_racks = [MapPoint::new(15.0, 229.0), MapPoint::new(28.0, 232.0)];
        for &wp in waypoints {
            assert!(
                (18.5..=24.0).contains(&wp.east_m) && (226.0..=235.5).contains(&wp.north_m),
                "Chief Šjurpa waypoint {wp:?} outside Upper Citadel court bounds"
            );
            for rack in weapon_racks {
                assert!(
                    wp.distance_to(rack) >= 2.5,
                    "Chief Šjurpa waypoint {wp:?} too close to Majdan weapon rack {rack:?}"
                );
            }
        }
    }
}
