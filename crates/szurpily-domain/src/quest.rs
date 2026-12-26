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
            (Self::LindenHoneyAndBeeswax, Language::En) => "Honey and wax",
            (Self::MazovianIronBillet, Language::Pl) => "Żelazo z Płocka",
            (Self::MazovianIronBillet, Language::En) => "Iron from Płock",
            (Self::BalticAmberGem, Language::Pl) => "Bursztyn z Pustelni",
            (Self::BalticAmberGem, Language::En) => "Baltic amber",
            (Self::GlacialSlateWhetstone, Language::Pl) => "Osełka",
            (Self::GlacialSlateWhetstone, Language::En) => "Whetstone",
            (Self::CeremonialSword, Language::Pl) => "Miecz ceremonialny Szjurpy",
            (Self::CeremonialSword, Language::En) => "Sjurpa's Ceremonial Sword",
            (Self::GoldPenannularBrooch, Language::Pl) => "Złota zapinka",
            (Self::GoldPenannularBrooch, Language::En) => "Gold brooch",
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
        name: LocalizedText::new("Bursztyn z Pustelni", "Baltic amber"),
        discovery_blurb: LocalizedText::new(
            "Masz bursztyn! Ozdobi rękojeść miecza Szjurpy.",
            "You found amber! It will shine in the handle of Sjurpa’s sword.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
    WorldPickupSpec {
        id: "curio-mosiezysko-fibula",
        kind: PickupKind::Curio(CurioId::MosiezyskoFibula),
        position: MapPoint::new(-231.5, -38.0),
        name: LocalizedText::new("Zapinka z Mosiężyska", "Mosiężysko brooch"),
        discovery_blurb: LocalizedText::new(
            "To zapinka do ubrania. Takie pogięte ozdoby znaleziono na cmentarzysku.",
            "This pin held clothes together. Bent pins like it were found at the cemetery.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
    WorldPickupSpec {
        id: "curio-site12-arrowhead",
        kind: PickupKind::Curio(CurioId::Site12Arrowhead),
        position: MapPoint::new(255.0, 203.0),
        name: LocalizedText::new("Żelazny grot", "Iron arrowhead"),
        discovery_blurb: LocalizedText::new(
            "Żelazny grot z okolic wschodniego wału. Kiedyś tkwił na końcu strzały.",
            "This iron tip once sat on an arrow. It comes from near the eastern bank.",
        ),
        pickup_radius_m: PICKUP_INTERACTION_RADIUS_M,
    },
    WorldPickupSpec {
        id: "curio-kluczysko-net-sinker",
        kind: PickupKind::Curio(CurioId::KluczyskoNetSinker),
        position: MapPoint::new(-132.5, 21.5),
        name: LocalizedText::new("Ciężarek z Kluczyska", "Kluczysko net weight"),
        discovery_blurb: LocalizedText::new(
            "Taki kamień przywiązywano do sieci, żeby opadła pod wodę.",
            "Fishers tied stones like this to nets to sink them.",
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
                    || matches!(self.stage, QuestStage::DeliverSword | QuestStage::Completed)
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
                out.push_str("Porozmawiaj z wodzem Szjurpą na Górze Zamkowej.");
            }
            (QuestStage::NotStarted, Language::En) => {
                out.push_str("Talk to Chief Sjurpa on Castle Hill.");
            }
            (
                QuestStage::GatheringComponents
                | QuestStage::ReadyToForge
                | QuestStage::DeliverSword
                | QuestStage::Completed,
                lang,
            ) => {
                let mark = |done| if done { "✓" } else { "○" };
                let gathered = self.stage != QuestStage::GatheringComponents;
                let (honey, iron, amber, stone) = match lang {
                    Language::Pl => (
                        "Weź miód od Žygimantasa",
                        "Wymień miód u Mściwoja",
                        "Znajdź bursztyn na Pustelni",
                        "Weź osełkę od Mindaugasa",
                    ),
                    Language::En => (
                        "Get honey from Žygimantas",
                        "Trade honey with Mściwój",
                        "Find amber on Pustelnia",
                        "Get a whetstone from Mindaugas",
                    ),
                };
                let iron_done = gathered || self.has_iron_billet;
                let honey_done = iron_done || self.has_honey;
                let _ = write!(out, "{} {}", mark(honey_done), honey);
                if honey_done {
                    let _ = write!(out, "\n{} {}", mark(iron_done), iron);
                }
                let _ = write!(
                    out,
                    "\n{} {}\n{} {}",
                    mark(gathered || self.has_amber_gem),
                    amber,
                    mark(gathered || self.has_slate_whetstone),
                    stone,
                );
                if gathered {
                    let forged =
                        matches!(self.stage, QuestStage::DeliverSword | QuestStage::Completed);
                    let forge = match lang {
                        Language::Pl => "Poproś kowala Gintarasa o miecz",
                        Language::En => "Ask Gintaras the smith to forge the sword",
                    };
                    let _ = write!(out, "\n{} {}", mark(forged), forge);
                    if forged {
                        let deliver = match lang {
                            Language::Pl => "Zanieś miecz wodzowi Szjurpie",
                            Language::En => "Bring the sword to Chief Sjurpa",
                        };
                        let _ = write!(
                            out,
                            "\n{} {}",
                            mark(self.stage == QuestStage::Completed),
                            deliver
                        );
                    }
                }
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
        "Potrzebujesz nowego miecza, wodzu?",
        "Need a new sword, chief?",
    ),
    reply: LocalizedText::new(
        "Pękł mi miecz na pokazie! Zbierz żelazo, bursztyn i osełkę. Z tych rzeczy kowal Gintaras zrobi mi nowy miecz.",
        "My sword broke during a show! Find iron, amber and a whetstone. Gintaras the smith can use them to make a new sword.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_REMINDER_GATHER: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Czego jeszcze szukam?", "What do I still need?"),
    reply: LocalizedText::new(
        "Zajrzyj do listy zadań. Mściwój ma żelazo, na Pustelni jest bursztyn, a Mindaugas ma osełkę.",
        "Check your list. Mściwój has iron, Pustelnia has amber, and Mindaugas has a whetstone.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_REMINDER_FORGE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Mam już wszystko!", "I found everything!"),
    reply: LocalizedText::new(
        "Świetnie! Zanieś wszystko do Gintarasa. Jego kuźnia jest na targu.",
        "Great! Take it all to Gintaras. His smithy is at the market.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_DELIVER: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Oto twój miecz, wodzu!", "Here’s your sword, chief!"),
    reply: LocalizedText::new(
        "Świetny miecz! Tym razem oszczędzę belki w dachu. Weź złotą zapinkę. Od teraz chodzisz i biegasz o 25% szybciej.",
        "What a sword! I’ll spare the roof beams this time. Take this gold brooch. You can now walk and run 25% faster.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_SJURPA_EPILOGUE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Opowiesz o mieczu?", "Tell me about the sword?"),
    reply: LocalizedText::new(
        "Miód z zagrody, żelazo z Płocka, bursztyn z Pustelni i osełka ze wschodu. A wszystko przez jedną belkę!",
        "Honey from the farm, iron from Płock, amber from Pustelnia and a stone from the east. All because of one beam!",
    ),
    triggers_forge_sparks: false,
};

const BEAT_ZYGIMANTAS_HONEY: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Masz miód dla Mściwoja?", "Got any honey for Mściwój?"),
    reply: LocalizedText::new(
        "Weź dzban miodu lipowego i trochę wosku. Mściwój wymieni je na żelazo na targu.",
        "Take this jar of linden honey and some beeswax. Mściwój will trade them for iron at the market.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_MSCIWOJ_NEED_HONEY_HINT: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Masz żelazo na miecz?", "Got iron for a sword?"),
    reply: LocalizedText::new(
        "Przynieś mi miód i wosk. Žygimantas ma je przy ulach obok Zagrody możnego.",
        "Bring me honey and beeswax. Žygimantas has some at the hives by the Noble Estate.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_MSCIWOJ_TRADE_IRON: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new(
        "Wymień miód i wosk na żelazo",
        "Trade honey and wax for iron",
    ),
    reply: LocalizedText::new(
        "Co za zapach! Oto żelazo z Płocka. Zanieś je kowalowi Gintarasowi.",
        "That smells good! Here’s iron from Płock. Take it to Gintaras the smith.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_NARAS_AMBER_CLUE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Gdzie znajdę bursztyn?", "Where can I find amber?"),
    reply: LocalizedText::new(
        "Przejdź po drewnianej grobli na Pustelnię, na południowym wschodzie. Szukaj błyszczącej bryłki wśród kamieni nad wodą.",
        "Cross the wooden walkway to Pustelnia in the southeast. Look for something shiny among the stones by the water.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_MINDAUGAS_WHETSTONE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Masz osełkę do miecza?", "Got a whetstone for the sword?"),
    reply: LocalizedText::new(
        "Weź ten gładki kawałek ciemnego łupku. Osełka to kamień, którym naostrzysz miecz.",
        "Take this smooth piece of dark slate. A whetstone is a stone you use to sharpen a blade.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_IRON: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Możesz już wykuć miecz?", "Can you make the sword yet?"),
    reply: LocalizedText::new(
        "Brakuje żelaza! Weź miód od Žygimantasa i wymień go u Mściwoja na targu.",
        "We still need iron! Get honey from Žygimantas and trade it with Mściwój at the market.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_AMBER: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Możesz już wykuć miecz?", "Can you make the sword yet?"),
    reply: LocalizedText::new(
        "Brakuje bursztynu! Zapytaj Narasa na przystani albo przejdź groblą na Pustelnię.",
        "We still need amber! Ask Naras at the pier or cross the walkway to Pustelnia.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_WHETSTONE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Możesz już wykuć miecz?", "Can you make the sword yet?"),
    reply: LocalizedText::new(
        "Brakuje osełki! Znajdź Mindaugasa przy osadzie nad stawem, za południowo-wschodnią bramą.",
        "We still need a whetstone! Find Mindaugas at the pond village past the southeast gate.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_HINT_MULTIPLE: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Możesz już wykuć miecz?", "Can you make the sword yet?"),
    reply: LocalizedText::new(
        "Potrzebuję żelaza od Mściwoja, bursztynu z Pustelni i osełki od Mindaugasa. Sprawdź listę zadań.",
        "I need iron from Mściwój, amber from Pustelnia and a whetstone from Mindaugas. Check your list.",
    ),
    triggers_forge_sparks: false,
};

const BEAT_GINTARAS_FORGE_SWORD: QuestDialogueBeat = QuestDialogueBeat {
    choice_prompt: LocalizedText::new("Wykuj miecz Szjurpy", "Forge Sjurpa’s sword"),
    reply: LocalizedText::new(
        "Dzyń! Miecz gotowy, a bursztyn lśni w rękojeści. Zanieś go wodzowi Szjurpie na Górę Zamkową.",
        "Clang! The sword is ready, with amber shining in the handle. Take it to Chief Sjurpa on Castle Hill.",
    ),
    triggers_forge_sparks: true,
};

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::{
        collision::WorldColliders, hillfort::plan_hillfort, minimap::world_to_minimap_uv,
        props::plan_micro_props, settlement::plan_settlement, terrain::TerrainSampler,
    };

    fn load_sampler() -> TerrainSampler {
        let gis = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(&gis).expect("LiDAR GIS assets must load")
    }

    #[test]
    fn checklist_tracks_parallel_items_and_keeps_completed_steps() {
        let mut quest = QuestState::default();
        let mut text = String::new();
        quest.collect_pickup(PickupKind::PustelniaAmber);
        quest.apply_quest_dialogue(NPC_SJURPA);
        quest.write_objective_summary(Language::En, &mut text);
        assert!(text.contains("✓ Find amber"));
        assert!(text.contains("○ Get honey"));
        assert!(text.contains("○ Get a whetstone"));
        quest.apply_quest_dialogue(NPC_MINDAUGAS);
        quest.apply_quest_dialogue(NPC_ZYGIMANTAS);
        quest.write_objective_summary(Language::En, &mut text);
        assert!(text.contains("○ Trade honey"));
        assert!(text.contains("✓ Get a whetstone"));
        quest.apply_quest_dialogue(NPC_MSCIWOJ);
        quest.write_objective_summary(Language::En, &mut text);
        assert!(text.contains("✓ Trade honey"));
        assert!(text.contains("○ Ask Gintaras"));
        quest.apply_quest_dialogue(NPC_GINTARAS);
        quest.write_objective_summary(Language::En, &mut text);
        assert!(text.contains("✓ Ask Gintaras"));
        assert!(text.contains("○ Bring the sword"));
        quest.apply_quest_dialogue(NPC_SJURPA);
        quest.write_objective_summary(Language::En, &mut text);
        assert!(text.contains("✓ Bring the sword"));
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

        // 2. Trade chain: Žygimantas -> Honey & Beeswax -> Mściwój -> Iron from Płock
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

        // 4. Eastern frontier: Mindaugas -> Whetstone -> unlocks ReadyToForge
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

        // 6. Delivery to Chief Šjurpa -> Completed + Gold brooch + 1.25x Scout Speed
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
            assert!(
                !buf_pl.trim().is_empty(),
                "empty PL objective at {stage_tag}"
            );
            check_en(&format!("objective/{stage_tag}"), &buf_en);

            state.write_inventory_summary(Language::Pl, &mut buf_pl);
            state.write_inventory_summary(Language::En, &mut buf_en);
            assert!(
                !buf_pl.trim().is_empty(),
                "empty PL inventory at {stage_tag}"
            );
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
