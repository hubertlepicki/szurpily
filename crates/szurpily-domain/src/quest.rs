use std::fmt::Write as _;

use crate::{
    coordinates::MapPoint,
    dialogue::{CHIEF_SJURPA_ID, LocalizedText},
    i18n::Language,
};

pub const NPC_SJURPA: &str = CHIEF_SJURPA_ID;
pub const NPC_ZYGIMANTAS: &str = "zygimantas-beekeeper";
pub const NPC_MSCIWOJ: &str = "msciwoj-mazovian-merchant";
pub const NPC_NARAS: &str = "fisherman-szurpily-pier";
pub const NPC_MINDAUGAS: &str = "cavalry-mindaugas";
pub const NPC_GINTARAS: &str = "gintaras-blacksmith";

pub const PICKUP_INTERACTION_RADIUS_M: f32 = 2.6;
pub const SCOUT_SPEED_BONUS_MULTIPLIER: f32 = 1.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuestStage {
    #[default]
    NotStarted,
    GatheringComponents,
    ReadyToForge,
    DeliverSword,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestItem {
    LindenHoneyAndBeeswax,
    MazovianIronBillet,
    BalticAmberGem,
    GlacialSlateWhetstone,
    CeremonialSword,
    GoldPenannularBrooch,
}

impl QuestItem {
    pub const fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::LindenHoneyAndBeeswax, Language::Pl) => "Miód lipowy i wosk",
            (Self::LindenHoneyAndBeeswax, Language::En) => "Wild Linden Honey & Beeswax",
            (Self::MazovianIronBillet, Language::Pl) => "Kęs żelaza mazowieckiego",
            (Self::MazovianIronBillet, Language::En) => "Mazovian Iron Billet",
            (Self::BalticAmberGem, Language::Pl) => "Bałtycki bursztyn z Pustelni",
            (Self::BalticAmberGem, Language::En) => "Baltic Amber Gem",
            (Self::GlacialSlateWhetstone, Language::Pl) => "Osełka z łupku polodowcowego",
            (Self::GlacialSlateWhetstone, Language::En) => "Glacial Slate Whetstone",
            (Self::CeremonialSword, Language::Pl) => "Miecz ceremonialny Šjurpy",
            (Self::CeremonialSword, Language::En) => "Šjurpa's Ceremonial Sword",
            (Self::GoldPenannularBrooch, Language::Pl) => "Złota zapinka podkowiasta",
            (Self::GoldPenannularBrooch, Language::En) => "Gold Penannular Brooch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CurioId {
    MosiezyskoFibula,
    Site12Arrowhead,
    KluczyskoNetSinker,
}

impl CurioId {
    pub const ALL: &'static [Self] = &[
        Self::MosiezyskoFibula,
        Self::Site12Arrowhead,
        Self::KluczyskoNetSinker,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::MosiezyskoFibula => 0,
            Self::Site12Arrowhead => 1,
            Self::KluczyskoNetSinker => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PickupKind {
    PustelniaAmber,
    Curio(CurioId),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPickupSpec {
    pub id: &'static str,
    pub kind: PickupKind,
    pub position: MapPoint,
    pub name: LocalizedText,
    pub discovery_blurb: LocalizedText,
    pub pickup_radius_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestDialogueBeat {
    pub choice_prompt: LocalizedText,
    pub reply: LocalizedText,
    pub triggers_forge_sparks: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QuestWaypointTarget {
    Npc(&'static str),
    MapLocation(MapPoint),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuestState {
    pub stage: QuestStage,
    pub has_honey: bool,
    pub has_iron_billet: bool,
    pub has_amber_gem: bool,
    pub has_slate_whetstone: bool,
    pub has_ceremonial_sword: bool,
    pub has_gold_brooch: bool,
    pub heard_naras_clue: bool,
    pub curios_found: [bool; 3],
}

pub const PUSTELNIA_AMBER_POS: MapPoint = MapPoint::new(206.0, -193.0);

const WORLD_PICKUPS: &[WorldPickupSpec] = &[
    WorldPickupSpec {
        id: "pustelnia-amber-gem",
        kind: PickupKind::PustelniaAmber,
        position: PUSTELNIA_AMBER_POS,
        name: LocalizedText::new("Bałtycki bursztyn z Pustelni", "Baltic Amber Gem"),
        discovery_blurb: LocalizedText::new(
            "Odkryto bałtycki bursztyn! Ciepła bryłka żywicy idealna do głowicy ceremonialnego miecza Kunigasa Šjurpy.",
            "Found the Baltic Amber Gem! A gleaming resin nugget worthy of Chief Šjurpa's ceremonial sword pommel.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
    WorldPickupSpec {
        id: "curio-mosiezysko-fibula",
        kind: PickupKind::Curio(CurioId::MosiezyskoFibula),
        position: MapPoint::new(-231.5, -38.0),
        name: LocalizedText::new(
            "Pogięta zapinka brązowa z Mosiężyska",
            "Mosiężysko Bent Bronze Fibula",
        ),
        discovery_blurb: LocalizedText::new(
            "Zabytek (stan. 8a): Jaćwingowie celowo gięli ozdoby po ciałopaleniu, by uwolnić przedmiot wraz z duchem zmarłego.",
            "Relic (Site 8a): Yotvingians ritually bent bronze dress pins after cremation to release the ornament with the spirit.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
    WorldPickupSpec {
        id: "curio-site12-arrowhead",
        kind: PickupKind::Curio(CurioId::Site12Arrowhead),
        position: MapPoint::new(255.0, 203.0),
        name: LocalizedText::new(
            "Grot strzały z wału wschodniego (stan. 12)",
            "Site 12 Frontier Arrowhead",
        ),
        discovery_blurb: LocalizedText::new(
            "Zabytek (stan. 12): Kuty żelazny grot z przedpola wału w Czajewszczyźnie, strzegącego wschodniego podejścia do Szurpił.",
            "Relic (Site 12): A forged iron arrowhead from the eastern frontier rampart guarding the approach to Szurpiły.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
    WorldPickupSpec {
        id: "curio-kluczysko-net-sinker",
        kind: PickupKind::Curio(CurioId::KluczyskoNetSinker),
        position: MapPoint::new(-132.5, 21.5),
        name: LocalizedText::new(
            "Rzeźbiony ciężarek sieciowy z Kluczyska",
            "Lake Kluczysko Carved Net Sinker",
        ),
        discovery_blurb: LocalizedText::new(
            "Zabytek (Jezioro Kluczysko): Kamienny ciężarek obciążający sieci rybackie na leszcze, szczupaki i sielawy.",
            "Relic (Lake Kluczysko): A grooved stone sinker used to weight flax fishing nets for bream, pike, and vendace.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
];

pub fn world_pickups() -> &'static [WorldPickupSpec] {
    WORLD_PICKUPS
}

pub fn find_pickup_spec(kind: PickupKind) -> &'static WorldPickupSpec {
    WORLD_PICKUPS
        .iter()
        .find(|p| p.kind == kind)
        .expect("every PickupKind must exist in WORLD_PICKUPS")
}

impl QuestState {
    /// Permanent `+25%` ground walk/sprint speed bonus unlocked upon completing Šjurpa's quest.
    pub fn scout_speed_multiplier(&self) -> f32 {
        if self.stage == QuestStage::Completed {
            SCOUT_SPEED_BONUS_MULTIPLIER
        } else {
            1.0
        }
    }

    pub fn has_item(&self, item: QuestItem) -> bool {
        match item {
            QuestItem::LindenHoneyAndBeeswax => self.has_honey,
            QuestItem::MazovianIronBillet => self.has_iron_billet,
            QuestItem::BalticAmberGem => self.has_amber_gem,
            QuestItem::GlacialSlateWhetstone => self.has_slate_whetstone,
            QuestItem::CeremonialSword => self.has_ceremonial_sword,
            QuestItem::GoldPenannularBrooch => self.has_gold_brooch,
        }
    }

    pub fn component_count(&self) -> usize {
        self.has_iron_billet as usize
            + self.has_amber_gem as usize
            + self.has_slate_whetstone as usize
    }

    pub fn curio_count(&self) -> usize {
        self.curios_found.iter().filter(|&&found| found).count()
    }

    pub fn is_pickup_collected(&self, kind: PickupKind) -> bool {
        match kind {
            PickupKind::PustelniaAmber => {
                self.has_amber_gem
                    || matches!(
                        self.stage,
                        QuestStage::DeliverSword | QuestStage::Completed
                    )
            }
            PickupKind::Curio(id) => self.curios_found[id.index()],
        }
    }

    /// Collects a world pickup, returning `true` if newly collected.
    /// Safe in any order (including discovering Pustelnia amber before speaking to Chief Šjurpa).
    pub fn collect_pickup(&mut self, kind: PickupKind) -> bool {
        if self.is_pickup_collected(kind) {
            return false;
        }
        match kind {
            PickupKind::PustelniaAmber => {
                self.has_amber_gem = true;
                self.refresh_gathering_stage();
            }
            PickupKind::Curio(id) => {
                self.curios_found[id.index()] = true;
            }
        }
        true
    }

    fn refresh_gathering_stage(&mut self) {
        if self.stage == QuestStage::GatheringComponents
            && self.has_iron_billet
            && self.has_amber_gem
            && self.has_slate_whetstone
        {
            self.stage = QuestStage::ReadyToForge;
        }
    }

    /// Returns the active highlighted gold quest choice & reply for `npc_id`, if any.
    pub fn quest_dialogue_for_npc(&self, npc_id: &str) -> Option<QuestDialogueBeat> {
        match (npc_id, self.stage) {
            (NPC_SJURPA, QuestStage::NotStarted) => Some(BEAT_SJURPA_ACCEPT),
            (NPC_SJURPA, QuestStage::GatheringComponents | QuestStage::ReadyToForge) => {
                Some(if self.stage == QuestStage::ReadyToForge {
                    BEAT_SJURPA_REMINDER_FORGE
                } else {
                    BEAT_SJURPA_REMINDER_GATHER
                })
            }
            (NPC_SJURPA, QuestStage::DeliverSword) => Some(BEAT_SJURPA_DELIVER),
            (NPC_SJURPA, QuestStage::Completed) => Some(BEAT_SJURPA_EPILOGUE),

            (NPC_ZYGIMANTAS, QuestStage::GatheringComponents)
                if !self.has_honey && !self.has_iron_billet =>
            {
                Some(BEAT_ZYGIMANTAS_HONEY)
            }
            (NPC_MSCIWOJ, QuestStage::GatheringComponents) if !self.has_iron_billet => {
                if self.has_honey {
                    Some(BEAT_MSCIWOJ_TRADE_IRON)
                } else {
                    Some(BEAT_MSCIWOJ_NEED_HONEY_HINT)
                }
            }
            (NPC_NARAS, QuestStage::GatheringComponents) if !self.has_amber_gem => {
                Some(BEAT_NARAS_AMBER_CLUE)
            }
            (NPC_MINDAUGAS, QuestStage::GatheringComponents) if !self.has_slate_whetstone => {
                Some(BEAT_MINDAUGAS_WHETSTONE)
            }
            (NPC_GINTARAS, QuestStage::GatheringComponents) => Some(self.gintaras_missing_hint()),
            (NPC_GINTARAS, QuestStage::ReadyToForge) => Some(BEAT_GINTARAS_FORGE_SWORD),
            _ => None,
        }
    }

    /// Applies the highlighted gold quest dialogue action for `npc_id` and returns the spoken beat.
    pub fn apply_quest_dialogue(&mut self, npc_id: &str) -> Option<QuestDialogueBeat> {
        let beat = self.quest_dialogue_for_npc(npc_id)?;
        match (npc_id, self.stage) {
            (NPC_SJURPA, QuestStage::NotStarted) => {
                self.stage = QuestStage::GatheringComponents;
                self.refresh_gathering_stage();
            }
            (NPC_SJURPA, QuestStage::DeliverSword) => {
                self.has_ceremonial_sword = false;
                self.has_gold_brooch = true;
                self.stage = QuestStage::Completed;
            }
            (NPC_ZYGIMANTAS, QuestStage::GatheringComponents)
                if !self.has_honey && !self.has_iron_billet =>
            {
                self.has_honey = true;
            }
            (NPC_MSCIWOJ, QuestStage::GatheringComponents)
                if !self.has_iron_billet && self.has_honey =>
            {
                self.has_honey = false;
                self.has_iron_billet = true;
                self.refresh_gathering_stage();
            }
            (NPC_NARAS, QuestStage::GatheringComponents) if !self.has_amber_gem => {
                self.heard_naras_clue = true;
            }
            (NPC_MINDAUGAS, QuestStage::GatheringComponents) if !self.has_slate_whetstone => {
                self.has_slate_whetstone = true;
                self.refresh_gathering_stage();
            }
            (NPC_GINTARAS, QuestStage::ReadyToForge) => {
                self.has_iron_billet = false;
                self.has_amber_gem = false;
                self.has_slate_whetstone = false;
                self.has_ceremonial_sword = true;
                self.stage = QuestStage::DeliverSword;
            }
            _ => {}
        }
        Some(beat)
    }

    fn gintaras_missing_hint(&self) -> QuestDialogueBeat {
        match (
            self.has_iron_billet,
            self.has_amber_gem,
            self.has_slate_whetstone,
        ) {
            (false, true, true) => BEAT_GINTARAS_HINT_IRON,
            (true, false, true) => BEAT_GINTARAS_HINT_AMBER,
            (true, true, false) => BEAT_GINTARAS_HINT_WHETSTONE,
            _ => BEAT_GINTARAS_HINT_MULTIPLE,
        }
    }

    /// Returns up to 4 active gold minimap quest waypoints with zero heap allocations.
    pub fn active_waypoints(&self) -> [Option<QuestWaypointTarget>; 4] {
        let mut out = [None; 4];
        let mut idx = 0;
        let mut push = |target: QuestWaypointTarget| {
            if idx < out.len() {
                out[idx] = Some(target);
                idx += 1;
            }
        };

        match self.stage {
            QuestStage::NotStarted => push(QuestWaypointTarget::Npc(NPC_SJURPA)),
            QuestStage::GatheringComponents => {
                if !self.has_iron_billet {
                    if !self.has_honey {
                        push(QuestWaypointTarget::Npc(NPC_ZYGIMANTAS));
                    } else {
                        push(QuestWaypointTarget::Npc(NPC_MSCIWOJ));
                    }
                }
                if !self.has_amber_gem {
                    if !self.heard_naras_clue {
                        push(QuestWaypointTarget::Npc(NPC_NARAS));
                    }
                    push(QuestWaypointTarget::MapLocation(PUSTELNIA_AMBER_POS));
                }
                if !self.has_slate_whetstone {
                    push(QuestWaypointTarget::Npc(NPC_MINDAUGAS));
                }
            }
            QuestStage::ReadyToForge => push(QuestWaypointTarget::Npc(NPC_GINTARAS)),
            QuestStage::DeliverSword => push(QuestWaypointTarget::Npc(NPC_SJURPA)),
            QuestStage::Completed => {}
        }
        out
    }

    /// Writes the active quest objective line into `out` without allocating.
    pub fn write_objective_summary(&self, lang: Language, out: &mut String) {
        out.clear();
        match (self.stage, lang) {
            (QuestStage::NotStarted, Language::Pl) => {
                out.push_str("Wejdź na Majdan Góry Zamkowej i porozmawiaj z Kunigasem Šjurpą.");
            }
            (QuestStage::NotStarted, Language::En) => {
                out.push_str("Climb to Castle Hill's Upper Citadel and speak with Chief Šjurpa.");
            }
            (QuestStage::GatheringComponents, Language::Pl) => {
                let count = self.component_count();
                let _ = write!(out, "Zbierz składniki na miecz ({count}/3): ");
                let mut first = true;
                if !self.has_iron_billet {
                    if self.has_honey {
                        out.push_str("wymień miód u Mściwoja na żelazo");
                    } else {
                        out.push_str("miód od Žygimantasa -> żelazo od Mściwoja");
                    }
                    first = false;
                }
                if !self.has_amber_gem {
                    if !first {
                        out.push_str(" · ");
                    }
                    if self.heard_naras_clue {
                        out.push_str("bursztyn na Półwyspie Pustelnia");
                    } else {
                        out.push_str("wskazówka Narasa / bursztyn na Pustelni");
                    }
                    first = false;
                }
                if !self.has_slate_whetstone {
                    if !first {
                        out.push_str(" · ");
                    }
                    out.push_str("osełka od Mindaugasa (stan. 3b)");
                }
            }
            (QuestStage::GatheringComponents, Language::En) => {
                let count = self.component_count();
                let _ = write!(out, "Gather sword components ({count}/3): ");
                let mut first = true;
                if !self.has_iron_billet {
                    if self.has_honey {
                        out.push_str("trade honey with Mściwój for iron");
                    } else {
                        out.push_str("honey from Žygimantas -> iron from Mściwój");
                    }
                    first = false;
                }
                if !self.has_amber_gem {
                    if !first {
                        out.push_str(" · ");
                    }
                    if self.heard_naras_clue {
                        out.push_str("amber gem on Pustelnia Peninsula");
                    } else {
                        out.push_str("Naras's clue / amber on Pustelnia");
                    }
                    first = false;
                }
                if !self.has_slate_whetstone {
                    if !first {
                        out.push_str(" · ");
                    }
                    out.push_str("whetstone from Mindaugas (Site 3b)");
                }
            }
            (QuestStage::ReadyToForge, Language::Pl) => {
                out.push_str(
                    "Zanieś żelazo, bursztyn i osełkę do kowala Gintarasa w kuźni na Targowisku.",
                );
            }
            (QuestStage::ReadyToForge, Language::En) => {
                out.push_str(
                    "Bring the iron billet, amber gem, and whetstone to Gintaras at the Market Square smithy.",
                );
            }
            (QuestStage::DeliverSword, Language::Pl) => {
                out.push_str(
                    "Zanieś wykuty Miecz Ceremonialny Kunigasowi Šjurpie na Górę Zamkową.",
                );
            }
            (QuestStage::DeliverSword, Language::En) => {
                out.push_str(
                    "Deliver the forged Ceremonial Sword to Chief Šjurpa on Castle Hill's Upper Citadel.",
                );
            }
            (QuestStage::Completed, Language::Pl) => {
                out.push_str("Misja ukończona · Drużynnik Szurpił (+25% prędkości chodu i biegu).");
            }
            (QuestStage::Completed, Language::En) => {
                out.push_str(
                    "Quest complete · Sworn Companion of Szurpiły (+25% ground walk & sprint speed).",
                );
            }
        }
    }

    /// Writes the compact carried-items strip into `out` without allocating.
    pub fn write_inventory_summary(&self, lang: Language, out: &mut String) {
        out.clear();
        let prefix = match lang {
            Language::Pl => "Sakwa: ",
            Language::En => "Satchel: ",
        };
        out.push_str(prefix);

        let items = [
            QuestItem::LindenHoneyAndBeeswax,
            QuestItem::MazovianIronBillet,
            QuestItem::BalticAmberGem,
            QuestItem::GlacialSlateWhetstone,
            QuestItem::CeremonialSword,
            QuestItem::GoldPenannularBrooch,
        ];
        let mut any = false;
        for item in items {
            if self.has_item(item) {
                if any {
                    out.push_str(", ");
                }
                out.push_str(item.label(lang));
                any = true;
            }
        }
        if !any {
            out.push_str(match lang {
                Language::Pl => "pusta",
                Language::En => "empty",
            });
        }
    }

    /// Writes the optional archaeological curio counter (`Relics: X/3` / `Zabytki: X/3`) into `out`.
    pub fn write_relic_counter(&self, lang: Language, out: &mut String) {
        out.clear();
        let count = self.curio_count();
        match lang {
            Language::Pl => {
                let _ = write!(out, "Zabytki: {count}/3");
            }
            Language::En => {
                let _ = write!(out, "Relics: {count}/3");
            }
        }
    }
}

const BEAT_SJURPA_ACCEPT: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Potrzebujesz nowego miecza, Kunigasie?",
        "Quest: Do you need a new sword, Chief?",
    ),
    reply: LocalizedText::new(
        "Cicho, bo Skomand i drużyna nie przestaną się śmiać! Pokazywałem wczoraj cięcie na dębowej belce i mój miecz ceremonialny pękł wpół. Kowal Gintaras wykuje godne ostrze, jeśli zdobędziesz 3 rzeczy w dowolnej kolejności: mazowieckie żelazo (wymień u Mściwoja za miód lipowy od bartnika Žygimantasa), bałtycki bursztyn z Półwyspu Pustelnia (zapytaj rybaka Narasa na przystani) oraz osełkę z łupku od zwiadowcy Mindaugasa w osadzie wschodniej!",
        "Keep your voice down or Skomand's men will never let me hear the end of it! Yesterday I demonstrated a war-blow on an oak beam and snapped my ceremonial blade clean in half. Gintaras can forge a worthy replacement if you gather 3 components in any order: a Mazovian iron billet (trade Mściwój some wild linden honey from Žygimantas at the estate apiary), a Baltic amber gem hidden on Pustelnia Peninsula (ask Naras at the Lake Szurpiły pier), and a glacial slate whetstone from Mindaugas out by Site 3b!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_REMINDER_GATHER: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Co jeszcze potrzeba na twój miecz?",
        "Quest: What do we still need for your sword?",
    ),
    reply: LocalizedText::new(
        "Gintaras potrzebuje trzech rzeczy: mazowieckiego kęsa żelaza od Mściwoja (za miód od Žygimantasa), bałtyckiego bursztynu z Półwyspu Pustelnia oraz osełki od Mindaugasa na wschodzie. Do tego czasu udaję, że walczę wyłącznie paradną włócznią!",
        "Gintaras needs three things: a Mazovian iron billet from Mściwój (traded for Žygimantas's honey), a Baltic amber gem from Pustelnia Peninsula, and a whetstone from Mindaugas to the east. Until then I am pretending a chief only ever needs his spear!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_REMINDER_FORGE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Mam już wszystkie trzy składniki!",
        "Quest: I have all three sword components!",
    ),
    reply: LocalizedText::new(
        "Znakomicie! Zanieś żelazo, bursztyn i osełkę prosto do kowala Gintarasa w kuźni na Targowisku. Niech Kęstis dmie w miechy, aż iskry posypią się nad całym placem!",
        "Splendid! Carry that iron, amber, and whetstone straight to Gintaras at the Market Square smithy. Tell young Kęstis to pump those bellows until the sparks shower the whole yard!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_DELIVER: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Oto wykuty Miecz Ceremonialny, Kunigasie!",
        "Quest: Here is your forged Ceremonial Sword, Chief!",
    ),
    reply: LocalizedText::new(
        "Na Perkuna, spójrz na to wyważenie i bursztynową głowicę! Tym razem przysięgam nie testować go na moich własnych belkach! Przyjmij Złotą Zapinkę Podkowiastą i tytuł Drużynnika Szurpił — a także zwinny krok jaćwieskiego zwiadowcy (+25% prędkości)! Kronika 1270 roku zapisze, że gdy włości ruszały na naradę, jeden wędrowiec ocalił honor Kunigasa (i jedną belkę w hali).",
        "By thunder, look at that balance and amber-set pommel! This time I swear not to test it on my own roof beams! Take this Gold Penannular Brooch and the title Sworn Companion of Szurpiły — along with the swift stride of a Yotvingian scout (+25% ground speed)! Our 1270 chronicle shall record that while the districts rallied, one traveler saved the Chief's honor (and at least one oak timber).",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_EPILOGUE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Kronika 1270: Przypomnij opowieść o mieczu.",
        "1270 Chronicle: Recall the tale of the sword.",
    ),
    reply: LocalizedText::new(
        "Cały gród już układa o tym pieśń: miód z zagrody, żelazo z Płocka, bursztyn z Pustelni i łupek ze wschodniej rubieży — a wszystko przez jedną zbyt twardą belkę! Noś z dumą Złotą Zapinkę, Drużynniku Szurpił!",
        "The whole citadel is already singing about it: apiary honey, Płock iron, Pustelnia amber, and eastern frontier slate — all because of one stubborn oak beam! Wear your Gold Penannular Brooch with pride, Sworn Companion of Szurpiły!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_ZYGIMANTAS_HONEY: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Potrzebuję miodu lipowego i wosku dla Mściwoja.",
        "Quest: I need wild linden honey and beeswax for Mściwój.",
    ),
    reply: LocalizedText::new(
        "Dla miecza samego Kunigasa? Oho, musiał znowu rąbać belki na pokaz! Bierz ten dzban złocistego miodu lipowego i krążek pachnącego wosku. Mściwój z Płocka odda za to najlepszy kęs żelaza na całym Targowisku!",
        "For the Chief's own sword? Ha — he must have been chopping roof beams again! Take this jar of wild linden honey and a fresh cake of forest beeswax. Mściwój of Płock will gladly trade his finest iron billet in Market Square for it!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_MSCIWOJ_NEED_HONEY_HINT: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Masz kęs dobrego żelaza na miecz dla Šjurpy?",
        "Quest: Do you have a fine iron billet for Šjurpa's sword?",
    ),
    reply: LocalizedText::new(
        "Mam wyśmienity kęs mazowieckiego żelaza, ale za sam uśmiech go nie oddam! Przynieś mi miód lipowy i wosk pszczeli od bartnika Žygimantasa z pasieki przy Zagrodzie możnego, a dobijemy targu bez ważenia srebra!",
        "I keep a prime Mazovian iron billet right under the counter, yet I won't part with it for a smile! Bring me wild linden honey and beeswax from Žygimantas at the Nobleman's Estate apiary, and we'll strike a fair bargain on the spot!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_MSCIWOJ_TRADE_IRON: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Wymień miód lipowy i wosk na kęs żelaza mazowieckiego.",
        "Quest: Trade the wild linden honey & beeswax for the Mazovian iron billet.",
    ),
    reply: LocalizedText::new(
        "Ach, cóż za zapach puszczańskiej lipy! W Płocku zapłacą za ten wosk czystym srebrem. Oto mój najlepszy kęs żelaza mazowieckiego — powiedz Gintarasowi, że sam książę nie wstydziłby się takiej stali!",
        "Ah, smell that forest linden blossom! Back in Płock they will pay pure silver for this wax. Here is my finest Mazovian iron billet — tell Gintaras not even a duke would scoff at steel like this!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_NARAS_AMBER_CLUE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Gdzie znajdę bałtycki bursztyn na głowicę miecza?",
        "Quest: Where can I find a Baltic amber gem for the sword pommel?",
    ),
    reply: LocalizedText::new(
        "Haha, szukasz złota północy? Przejdź drewnianą groblą na palach na Półwysep Pustelnia na południowym wschodzie! Wśród kamieni nadbrzeżnego gaju leży piękna bryłka bałtyckiego bursztynu — w zeszłym tygodniu błyszczała jaśniej niż moje wiadro okoni!",
        "Haha, hunting for northern gold? Cross the timber-piling causeway southeast onto Pustelnia Peninsula! Resting among the lakeside grove stones is a gleaming Baltic amber gem — last week it shone brighter than my bucket of fresh perch!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_MINDAUGAS_WHETSTONE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Kunigas Šjurpa potrzebuje dobrej osełki ze wschodu.",
        "Quest: Chief Šjurpa needs a fine whetstone from the eastern frontier.",
    ),
    reply: LocalizedText::new(
        "Dobrze, że przybywasz aż pod osadę wschodnią i wał na rubieży! Podniosłem z polodowcowego żwiru idealnie gładką osełkę z ciemnego łupku — wyostrzy nowe ostrze Šjurpy tak, że przetnie włos w locie. Bierz ją śmiało!",
        "Good riding all the way out to the Eastern Pond Settlement and frontier road! I picked up this smooth glacial slate whetstone from the moraine gravel — it will hone Šjurpa's new blade sharp enough to split a floating hair. Take it!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_IRON: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Możesz już wykuć miecz dla Kunigasa Šjurpy?",
        "Quest: Can you forge Chief Šjurpa's sword yet?",
    ),
    reply: LocalizedText::new(
        "Bursztyn i osełka pierwsza klasa, ale bez żelaza wykuję najwyżej drewniany kij! Odwiedź Žygimantasa po miód lipowy i wymień go u Mściwoja z Płocka na kęs mazowieckiego żelaza.",
        "That amber and whetstone are top notch, yet without iron I can only forge a wooden club! Fetch wild linden honey from Žygimantas and trade it with Mściwój of Płock for a Mazovian iron billet.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_AMBER: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Możesz już wykuć miecz dla Kunigasa Šjurpy?",
        "Quest: Can you forge Chief Šjurpa's sword yet?",
    ),
    reply: LocalizedText::new(
        "Żelazo i osełka gotowe, ale Šjurpa nigdy nie przyjmie miecza bez bałtyckiego bursztynu w głowicy! Zapytaj rybaka Narasa na przystani lub przejdź groblą na Półwysep Pustelnia.",
        "The iron and whetstone are ready, yet Šjurpa would never carry a ceremonial blade without Baltic amber in the pommel! Ask Naras on the Lake Szurpiły pier or cross the causeway to Pustelnia Peninsula.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_WHETSTONE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Możesz już wykuć miecz dla Kunigasa Šjurpy?",
        "Quest: Can you forge Chief Šjurpa's sword yet?",
    ),
    reply: LocalizedText::new(
        "Mamy żelazo i bursztyn, brakuje już tylko gładkiej osełki do wykończenia ostrza! Odszukaj zwiadowcę Mindaugasa za południowo-wschodnią bramą, przy osadzie wschodniej (stan. 3b).",
        "We have the iron and the amber — all that's left is a fine whetstone to dress the edge! Find outrider Mindaugas past the lower southeast gate by the Eastern Pond Settlement (Site 3b).",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_MULTIPLE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Możesz już wykuć miecz dla Kunigasa Šjurpy?",
        "Quest: Can you forge Chief Šjurpa's sword yet?",
    ),
    reply: LocalizedText::new(
        "Chętnie rozpalę kowadło, ale potrzebuję wszystkich trzech składników: kęsa żelaza mazowieckiego (od Mściwoja za miód od Žygimantasa), bałtyckiego bursztynu z Półwyspu Pustelnia i osełki z łupku od Mindaugasa!",
        "I'll gladly fire up the anvil, yet I need all three components first: a Mazovian iron billet (from Mściwój for Žygimantas's honey), a Baltic amber gem from Pustelnia Peninsula, and a glacial slate whetstone from Mindaugas!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_FORGE_SWORD: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Misja: Wykuj Miecz Ceremonialny Kunigasa Šjurpy!",
        "Quest: Forge Chief Šjurpa's Ceremonial Sword!",
    ),
    reply: LocalizedText::new(
        "Kęstis, dmij w miechy z całej siły! *DZYŃ! DZYŃ! SYKKK!* Iskry aż pod strzechę! Żelazo z Płocka skute na twardy rdzeń, krawędź lśni po łupkowej osełce, a bałtycki bursztyn płonie w głowicy jak słońce nad jeziorem. Zanieś ten Miecz Ceremonialny Kunigasowi Šjurpie na Górę Zamkową!",
        "Kęstis, pump those bellows with everything you've got! *CLANG! CLANG! HISSSS!* Sparks to the thatch! Mazovian iron hammered into a springy core, honed razor-bright on glacial slate, with Baltic amber glowing like sunset in the pommel. Carry this Ceremonial Sword back to Chief Šjurpa on Castle Hill!",
    ),
    triggers_forge_sparks: true,
};

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::{
        collision::WorldColliders,
        hillfort::plan_hillfort,
        minimap::world_to_minimap_uv,
        props::plan_micro_props,
        settlement::plan_settlement,
        terrain::TerrainSampler,
    };

    fn load_sampler() -> TerrainSampler {
        let gis = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(&gis).expect("LiDAR GIS assets must load")
    }

    #[test]
    fn completes_full_sword_of_sjurpa_quest_end_to_end_with_brooch_and_scout_speed() {
        let mut quest = QuestState::default();
        assert_eq!(quest.stage, QuestStage::NotStarted);
        assert_eq!(quest.scout_speed_multiplier(), 1.0);
        assert_eq!(
            quest.active_waypoints()[0],
            Some(QuestWaypointTarget::Npc(NPC_SJURPA))
        );

        // 1. Accept mission from Chief Šjurpa
        let accept = quest
            .apply_quest_dialogue(NPC_SJURPA)
            .expect("Šjurpa must offer the Sword mission");
        assert!(!accept.triggers_forge_sparks);
        assert_eq!(quest.stage, QuestStage::GatheringComponents);

        // 2. Trade chain: Žygimantas -> Honey & Beeswax -> Mściwój -> Mazovian Iron Billet
        assert!(quest.apply_quest_dialogue(NPC_ZYGIMANTAS).is_some());
        assert!(quest.has_item(QuestItem::LindenHoneyAndBeeswax));
        assert!(quest.apply_quest_dialogue(NPC_MSCIWOJ).is_some());
        assert!(!quest.has_item(QuestItem::LindenHoneyAndBeeswax));
        assert!(quest.has_item(QuestItem::MazovianIronBillet));

        // 3. Lakeside secret: Naras clue + Pustelnia amber pickup
        assert!(quest.apply_quest_dialogue(NPC_NARAS).is_some());
        assert!(quest.heard_naras_clue);
        assert!(quest.collect_pickup(PickupKind::PustelniaAmber));
        assert!(quest.has_item(QuestItem::BalticAmberGem));
        assert!(!quest.collect_pickup(PickupKind::PustelniaAmber));

        // 4. Eastern frontier: Mindaugas -> Glacial Slate Whetstone -> unlocks ReadyToForge
        assert!(quest.apply_quest_dialogue(NPC_MINDAUGAS).is_some());
        assert!(quest.has_item(QuestItem::GlacialSlateWhetstone));
        assert_eq!(quest.stage, QuestStage::ReadyToForge);
        assert_eq!(
            quest.active_waypoints()[0],
            Some(QuestWaypointTarget::Npc(NPC_GINTARAS))
        );

        // 5. Forging finale at Gintaras -> Ceremonial Sword + forge sparks
        let forge = quest
            .apply_quest_dialogue(NPC_GINTARAS)
            .expect("Gintaras must forge the sword once all 3 components are held");
        assert!(forge.triggers_forge_sparks);
        assert!(quest.has_item(QuestItem::CeremonialSword));
        assert_eq!(quest.stage, QuestStage::DeliverSword);
        assert_eq!(
            quest.active_waypoints()[0],
            Some(QuestWaypointTarget::Npc(NPC_SJURPA))
        );

        // 6. Delivery to Chief Šjurpa -> Completed + Gold Penannular Brooch + 1.25x Scout Speed
        let finish = quest
            .apply_quest_dialogue(NPC_SJURPA)
            .expect("Šjurpa must accept the forged ceremonial sword");
        assert!(!finish.triggers_forge_sparks);
        assert_eq!(quest.stage, QuestStage::Completed);
        assert!(!quest.has_item(QuestItem::CeremonialSword));
        assert!(quest.has_item(QuestItem::GoldPenannularBrooch));
        assert!((quest.scout_speed_multiplier() - 1.25).abs() < 1e-4);
        assert!(quest.active_waypoints().iter().all(Option::is_none));
    }

    #[test]
    fn supports_nonlinear_component_orders_early_amber_and_premature_hints_without_softlock() {
        // Order A: Early Pustelnia amber BEFORE talking to Šjurpa, then Mindaugas, then Trade Chain
        let mut q1 = QuestState::default();
        assert!(q1.collect_pickup(PickupKind::PustelniaAmber));
        assert!(q1.has_item(QuestItem::BalticAmberGem));
        assert_eq!(q1.stage, QuestStage::NotStarted);

        assert!(q1.apply_quest_dialogue(NPC_SJURPA).is_some());
        assert_eq!(q1.stage, QuestStage::GatheringComponents);

        // Premature visit to Mściwój without honey gives clear hint and never consumes anything
        let hint_msciwoj = q1
            .apply_quest_dialogue(NPC_MSCIWOJ)
            .expect("Mściwój must give a clear trade hint without honey");
        assert!(
            hint_msciwoj.reply.en.contains("honey") || hint_msciwoj.reply.en.contains("beeswax")
        );
        assert!(!q1.has_item(QuestItem::MazovianIronBillet));

        // Premature visit to Gintaras gives clear hint without softlock
        let hint_gintaras = q1
            .apply_quest_dialogue(NPC_GINTARAS)
            .expect("Gintaras must give a clear hint when components are incomplete");
        assert!(!hint_gintaras.triggers_forge_sparks);
        assert_eq!(q1.stage, QuestStage::GatheringComponents);

        // Mindaugas first, then Žygimantas + Mściwój -> ReadyToForge
        assert!(q1.apply_quest_dialogue(NPC_MINDAUGAS).is_some());
        assert_eq!(q1.stage, QuestStage::GatheringComponents);
        assert!(q1.apply_quest_dialogue(NPC_ZYGIMANTAS).is_some());
        assert!(q1.apply_quest_dialogue(NPC_MSCIWOJ).is_some());
        assert_eq!(q1.stage, QuestStage::ReadyToForge);

        // Order B: Mindaugas -> Trade Chain -> Pustelnia Amber LAST (without talking to Naras)
        let mut q2 = QuestState::default();
        assert!(q2.apply_quest_dialogue(NPC_SJURPA).is_some());
        assert!(q2.apply_quest_dialogue(NPC_MINDAUGAS).is_some());
        assert!(q2.apply_quest_dialogue(NPC_ZYGIMANTAS).is_some());
        assert!(q2.apply_quest_dialogue(NPC_MSCIWOJ).is_some());
        assert_eq!(q2.stage, QuestStage::GatheringComponents);
        assert!(q2.collect_pickup(PickupKind::PustelniaAmber));
        assert_eq!(q2.stage, QuestStage::ReadyToForge);

        // Optional curios can be collected in any order independently of main quest stage
        for (idx, &curio) in CurioId::ALL.iter().enumerate() {
            assert!(q2.collect_pickup(PickupKind::Curio(curio)));
            assert_eq!(q2.curio_count(), idx + 1);
            assert!(!q2.collect_pickup(PickupKind::Curio(curio)));
        }
        let mut relic_en = String::new();
        let mut relic_pl = String::new();
        q2.write_relic_counter(Language::En, &mut relic_en);
        q2.write_relic_counter(Language::Pl, &mut relic_pl);
        assert_eq!(relic_en, "Relics: 3/3");
        assert_eq!(relic_pl, "Zabytki: 3/3");
    }

    #[test]
    fn places_all_four_world_pickups_on_dry_walkable_terrain_clear_of_water_and_colliders() {
        let sampler = load_sampler();
        let settlement = plan_settlement(&sampler);
        let hillfort = plan_hillfort();
        let micro = plan_micro_props(&sampler, &settlement);
        let colliders = WorldColliders::build(&sampler, &settlement, &hillfort, &micro);

        let pickups = world_pickups();
        assert_eq!(pickups.len(), 4, "expected Pustelnia amber + 3 curios");
        assert!(pickups.iter().any(|p| p.kind == PickupKind::PustelniaAmber));
        for &curio in CurioId::ALL {
            assert!(
                pickups.iter().any(|p| p.kind == PickupKind::Curio(curio)),
                "missing pickup spec for curio {curio:?}"
            );
        }

        for pickup in pickups {
            let pt = pickup.position;
            let ground_y = sampler.world_y(pt);
            assert!(
                !sampler.is_water(pt),
                "pickup {} at {:?} must be on dry land, not water",
                pickup.id,
                pt
            );
            assert!(
                sampler.rendered_water_surface_world_y(pt).is_none(),
                "pickup {} at {:?} must be above rendered water surface",
                pickup.id,
                pt
            );
            assert!(
                ground_y > 0.2,
                "pickup {} at {:?} ground_y ({ground_y:.2}m) must be clearly above Lake Szurpiły datum",
                pickup.id,
                pt
            );
            assert!(
                !colliders.is_blocked(pt, 0.45),
                "pickup {} at {:?} must not overlap any solid collider",
                pickup.id,
                pt
            );
            let slope = sampler.slope_radians(pt).to_degrees();
            assert!(
                slope < 26.0,
                "pickup {} at {:?} slope ({slope:.1} deg) must be comfortably walkable",
                pickup.id,
                pt
            );
            let (u, v) = world_to_minimap_uv(pt);
            assert!(
                (0.03..=0.97).contains(&u) && (0.03..=0.97).contains(&v),
                "pickup {} at {:?} must sit cleanly inside minimap bounds: ({u:.2}, {v:.2})",
                pickup.id,
                pt
            );
            assert!((pickup.pickup_radius_m - PICKUP_INTERACTION_RADIUS_M).abs() < 1e-4);
        }

        // Verify all 6 quest-giving/trading NPCs exist in the live 1270 NPC roster
        let npcs = crate::npcs::plan_npcs(&sampler);
        for quest_npc_id in [
            NPC_SJURPA,
            NPC_ZYGIMANTAS,
            NPC_MSCIWOJ,
            NPC_NARAS,
            NPC_MINDAUGAS,
            NPC_GINTARAS,
        ] {
            assert!(
                npcs.iter().any(|n| n.id == quest_npc_id),
                "quest NPC '{quest_npc_id}' missing from plan_npcs()"
            );
        }
        assert_eq!(
            crate::props::zone_id_at(&sampler, PUSTELNIA_AMBER_POS),
            crate::i18n::ZoneId::PustelniaPeninsula,
            "Pustelnia amber pickup must sit inside ZoneId::PustelniaPeninsula"
        );
    }

    #[test]
    fn enforces_bilingual_localization_and_natural_english_with_zero_polish_hybrids() {
        let forbidden_en_hybrids = [
            "Targowisko",
            "Góra Zamkowa",
            "Majdan",
            "Zagroda",
            "Przekop",
            "Podgrodzie",
            "Zabytki",
            "Drużynnik",
            "Miecz Kunigasa",
        ];

        let check_en = |label: &str, text: &str| {
            assert!(!text.trim().is_empty(), "empty EN text for {label}");
            for hybrid in forbidden_en_hybrids {
                assert!(
                    !text.contains(hybrid),
                    "EN text for {label} contains untranslated Polish hybrid '{hybrid}': {text}"
                );
            }
        };

        for pickup in world_pickups() {
            assert!(!pickup.name.pl.trim().is_empty());
            assert!(!pickup.discovery_blurb.pl.trim().is_empty());
            check_en(pickup.id, pickup.name.en);
            check_en(pickup.id, pickup.discovery_blurb.en);
        }

        // Walk through every stage and check objective/inventory summaries & every active quest beat
        let mut q = QuestState::default();
        let mut buf_pl = String::new();
        let mut buf_en = String::new();
        let all_quest_npcs = [
            NPC_SJURPA,
            NPC_ZYGIMANTAS,
            NPC_MSCIWOJ,
            NPC_NARAS,
            NPC_MINDAUGAS,
            NPC_GINTARAS,
        ];

        let mut verify_snapshot = |stage_tag: &str, state: &QuestState| {
            state.write_objective_summary(Language::Pl, &mut buf_pl);
            state.write_objective_summary(Language::En, &mut buf_en);
            assert!(!buf_pl.trim().is_empty(), "empty PL objective at {stage_tag}");
            check_en(&format!("objective/{stage_tag}"), &buf_en);

            state.write_inventory_summary(Language::Pl, &mut buf_pl);
            state.write_inventory_summary(Language::En, &mut buf_en);
            assert!(!buf_pl.trim().is_empty(), "empty PL inventory at {stage_tag}");
            check_en(&format!("inventory/{stage_tag}"), &buf_en);

            for npc in all_quest_npcs {
                if let Some(beat) = state.quest_dialogue_for_npc(npc) {
                    assert!(!beat.choice_prompt.pl.trim().is_empty());
                    assert!(!beat.reply.pl.trim().is_empty());
                    check_en(&format!("choice/{stage_tag}/{npc}"), beat.choice_prompt.en);
                    check_en(&format!("reply/{stage_tag}/{npc}"), beat.reply.en);
                }
            }
        };

        verify_snapshot("not_started", &q);
        q.apply_quest_dialogue(NPC_SJURPA);
        verify_snapshot("gathering_initial", &q);
        q.apply_quest_dialogue(NPC_ZYGIMANTAS);
        verify_snapshot("gathering_with_honey", &q);
        q.apply_quest_dialogue(NPC_MSCIWOJ);
        q.apply_quest_dialogue(NPC_NARAS);
        q.collect_pickup(PickupKind::PustelniaAmber);
        q.apply_quest_dialogue(NPC_MINDAUGAS);
        verify_snapshot("ready_to_forge", &q);
        q.apply_quest_dialogue(NPC_GINTARAS);
        verify_snapshot("deliver_sword", &q);
        q.apply_quest_dialogue(NPC_SJURPA);
        verify_snapshot("completed", &q);
    }
}
