use crate::{i18n::Language, npcs::NpcRole};

/// Canonical NPC ID of Chief Šjurpa (Kunigas of Szurpiły).
pub const CHIEF_SJURPA_ID: &str = "sjurpa-kunigas-chief";

/// All 18 Core Named Characters rendered as live minimap pins with bespoke bilingual dialogues.
pub const CORE_NAMED_NPC_IDS: &[&str] = &[
    CHIEF_SJURPA_ID,
    "gintaras-blacksmith",
    "child-chore-smithy-helper",
    "tautvydas-fur-trader",
    "msciwoj-mazovian-merchant",
    "danylo-ruthenian-merchant",
    "potter-targowisko",
    "stallholder-grain",
    "vykintas-noble-elder",
    "zygimantas-beekeeper",
    "dobrawa-captive-laborer",
    "kestutis-bridge-sentry",
    "skirgaila-majdan-retinue",
    "cavalry-daumantas",
    "cavalry-algirdas",
    "cavalry-mindaugas",
    "fisherman-szurpily-pier",
    "fisherman-kluczysko-pier",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalizedText {
    pub pl: &'static str,
    pub en: &'static str,
}

impl LocalizedText {
    pub const fn new(pl: &'static str, en: &'static str) -> Self {
        Self { pl, en }
    }

    pub const fn get(self, lang: Language) -> &'static str {
        match lang {
            Language::Pl => self.pl,
            Language::En => self.en,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogueChoice {
    pub prompt: LocalizedText,
    pub reply: LocalizedText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogueScript {
    pub speaker_title: LocalizedText,
    pub greeting: LocalizedText,
    pub choices: [DialogueChoice; 2],
    pub is_chief: bool,
}

pub fn is_core_named_npc(npc_id: &str) -> bool {
    CORE_NAMED_NPC_IDS.contains(&npc_id)
}

/// Extracts the personal first name from a secondary named NPC's `display_name` (e.g.
/// `"Tautmantas (South Wall Sentry)"` -> `Some("Tautmantas")`), returning `None` for generic ambient roles.
pub fn personal_first_name(npc_id: &str, display_name: &str) -> Option<&'static str> {
    match npc_id {
        CHIEF_SJURPA_ID => Some("Sjurpa"),
        "gintaras-blacksmith" => Some("Gintaras"),
        "child-chore-smithy-helper" => Some("Kęstis"),
        "tautvydas-fur-trader" => Some("Tautvydas"),
        "msciwoj-mazovian-merchant" => Some("Mściwój"),
        "danylo-ruthenian-merchant" => Some("Danylo"),
        "potter-targowisko" => Some("Jurgis"),
        "stallholder-grain" => Some("Birutė"),
        "vykintas-noble-elder" => Some("Vykintas"),
        "zygimantas-beekeeper" => Some("Žygimantas"),
        "dobrawa-captive-laborer" => Some("Dobrawa"),
        "kestutis-bridge-sentry" => Some("Kęstutis"),
        "skirgaila-majdan-retinue" => Some("Skirgaila"),
        "cavalry-daumantas" => Some("Daumantas"),
        "cavalry-algirdas" => Some("Algirdas"),
        "cavalry-mindaugas" => Some("Mindaugas"),
        "fisherman-szurpily-pier" => Some("Naras"),
        "fisherman-kluczysko-pier" => Some("Gediminas"),
        _ => {
            if let Some((prefix, _)) = display_name.split_once(" (") {
                let first = prefix.trim();
                // Verify it's a single personal name rather than a generic title
                if !first.is_empty() && !first.contains(' ') {
                    return match first {
                        "Tautmantas" => Some("Tautmantas"),
                        "Rimgaudas" => Some("Rimgaudas"),
                        "Narimantas" => Some("Narimantas"),
                        "Butvydas" => Some("Butvydas"),
                        "Žvelgaitis" => Some("Žvelgaitis"),
                        "Vaišvilkas" => Some("Vaišvilkas"),
                        "Karijotas" => Some("Karijotas"),
                        "Girdenis" => Some("Girdenis"),
                        "Tautvilas" => Some("Tautvilas"),
                        "Mantvydas" => Some("Mantvydas"),
                        "Giedrius" => Some("Giedrius"),
                        "Šarūnas" => Some("Šarūnas"),
                        "Vytenis" => Some("Vytenis"),
                        "Butegeidis" => Some("Butegeidis"),
                        "Vykis" => Some("Vykis"),
                        "Kęsgaila" => Some("Kęsgaila"),
                        "Jaunutis" => Some("Jaunutis"),
                        "Lubartas" => Some("Lubartas"),
                        "Vytautas" => Some("Vytautas"),
                        "Aldona" => Some("Aldona"),
                        "Dovydas" => Some("Dovydas"),
                        "Laima" => Some("Laima"),
                        "Žygis" => Some("Žygis"),
                        "Danutė" => Some("Danutė"),
                        "Rasa" => Some("Rasa"),
                        "Eglė" => Some("Eglė"),
                        "Povilas" => Some("Povilas"),
                        "Giedrė" => Some("Giedrė"),
                        "Lukas" => Some("Lukas"),
                        "Aušra" => Some("Aušra"),
                        "Tomas" => Some("Tomas"),
                        _ => None,
                    };
                }
            }
            None
        }
    }
}

/// Writes the localized speaker header (`<Name> — <Role>`) into `out` with zero extra allocations.
pub fn write_localized_speaker_header(
    npc_id: &str,
    display_name: &str,
    role: NpcRole,
    topic_id: &str,
    lang: Language,
    out: &mut String,
) {
    out.clear();
    let script = resolve_dialogue(npc_id, role, topic_id);
    if is_core_named_npc(npc_id) {
        out.push_str(script.speaker_title.get(lang));
        return;
    }
    if let Some(name) = personal_first_name(npc_id, display_name) {
        out.push_str(name);
        out.push_str(" — ");
        out.push_str(script.speaker_title.get(lang));
    } else {
        out.push_str(script.speaker_title.get(lang));
    }
}

/// Writes a compact localized short name (used for proximity prompt & minimap highlight tag) into `out`.
pub fn write_localized_short_name(
    npc_id: &str,
    display_name: &str,
    role: NpcRole,
    topic_id: &str,
    lang: Language,
    out: &mut String,
) {
    out.clear();
    match (npc_id, lang) {
        (CHIEF_SJURPA_ID, Language::Pl) => out.push_str("Kunigas Szjurpa"),
        (CHIEF_SJURPA_ID, Language::En) => out.push_str("Kunigas Sjurpa"),
        ("danylo-ruthenian-merchant", Language::Pl) => out.push_str("Danyło"),
        ("danylo-ruthenian-merchant", Language::En) => out.push_str("Danylo"),
        _ => {
            if let Some(name) = personal_first_name(npc_id, display_name) {
                out.push_str(name);
            } else {
                let script = resolve_dialogue(npc_id, role, topic_id);
                out.push_str(script.speaker_title.get(lang));
            }
        }
    }
}

fn stable_variant_index(id: &str, len: usize) -> usize {
    let mut h: u32 = 2166136261;
    for b in id.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    (h as usize) % len.max(1)
}

/// Resolves any NPC in `plan_npcs()` to a grounded, humorous-educational bilingual dialogue script.
pub fn resolve_dialogue(npc_id: &str, role: NpcRole, topic_id: &str) -> DialogueScript {
    // 1. Bespoke dialogues for the 18 Core Named Characters (Section 4.3)
    match npc_id {
        CHIEF_SJURPA_ID => return CORE_SJURPA,
        "gintaras-blacksmith" => return CORE_GINTARAS,
        "child-chore-smithy-helper" => return CORE_KESTIS,
        "tautvydas-fur-trader" => return CORE_TAUTVYDAS,
        "msciwoj-mazovian-merchant" => return CORE_MSCIWOJ,
        "danylo-ruthenian-merchant" => return CORE_DANYLO,
        "potter-targowisko" => return CORE_JURGIS,
        "stallholder-grain" => return CORE_BIRUTE,
        "vykintas-noble-elder" => return CORE_VYKINTAS,
        "zygimantas-beekeeper" => return CORE_ZYGIMANTAS,
        "dobrawa-captive-laborer" => return CORE_DOBRAWA,
        "kestutis-bridge-sentry" => return CORE_KESTUTIS,
        "skirgaila-majdan-retinue" => return CORE_SKIRGAILA,
        "cavalry-daumantas" => return CORE_DAUMANTAS,
        "cavalry-algirdas" => return CORE_ALGIRDAS,
        "cavalry-mindaugas" => return CORE_MINDAUGAS,
        "fisherman-szurpily-pier" => return CORE_NARAS,
        "fisherman-kluczysko-pier" => return CORE_GEDIMINAS,
        _ => {}
    }

    // 2. Secondary Named NPC Pools (Section 4.4)
    match topic_id {
        "lower_wall_watch_1270" | "upper_wall_watch_1270" | "site12_wall_watch_1270" => {
            return POOL_RAMPART_SENTRIES[stable_variant_index(npc_id, POOL_RAMPART_SENTRIES.len())];
        }
        "watchtower_beacon_1270" => {
            return POOL_WATCHTOWER_LOOKOUTS
                [stable_variant_index(npc_id, POOL_WATCHTOWER_LOOKOUTS.len())];
        }
        "outer_cavalry_patrol_1270" => {
            return POOL_OUTER_CAVALRY[stable_variant_index(npc_id, POOL_OUTER_CAVALRY.len())];
        }
        "village_children_play_1270" | "village_children_chores_1270" => {
            return POOL_CHILDREN[stable_variant_index(npc_id, POOL_CHILDREN.len())];
        }
        _ => {}
    }

    // 3. Ambient settlement/waterfront/garrison fallbacks so zero NPCs are ever silent
    match role {
        NpcRole::Chief => CORE_SJURPA,
        NpcRole::Blacksmith => CORE_GINTARAS,
        NpcRole::Potter => CORE_JURGIS,
        NpcRole::Beekeeper => CORE_ZYGIMANTAS,
        NpcRole::Merchant => CORE_TAUTVYDAS,
        NpcRole::NobleElder => CORE_VYKINTAS,
        NpcRole::Child => POOL_CHILDREN[stable_variant_index(npc_id, POOL_CHILDREN.len())],
        NpcRole::MountedWarrior => {
            POOL_OUTER_CAVALRY[stable_variant_index(npc_id, POOL_OUTER_CAVALRY.len())]
        }
        NpcRole::Guard | NpcRole::RetinueWarrior => {
            POOL_RAMPART_SENTRIES[stable_variant_index(npc_id, POOL_RAMPART_SENTRIES.len())]
        }
        NpcRole::FishermanPier | NpcRole::FishermanNet | NpcRole::FishermanBoat => {
            AMBIENT_FISHERMAN
        }
        NpcRole::Villager => {
            AMBIENT_VILLAGERS[stable_variant_index(npc_id, AMBIENT_VILLAGERS.len())]
        }
    }
}

// =========================================================================
// 18 CORE NAMED CHARACTER SCRIPTS (PL & EN, grounded in Section 4.3)
// =========================================================================

const CORE_SJURPA: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Kunigas Szjurpa",
        "Kunigas Sjurpa",
    ),
    greeting: LocalizedText::new(
        "Witaj na szczycie! Niektórzy mówią, że Szurpiły to gród Szjurpy. Inni łączą tę nazwę ze słowem šiurpus, czyli straszny.",
        "Welcome to the top! Some say Szurpiły means Sjurpa's hillfort. Others connect the name to šiurpus, meaning scary.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kunigas? Czyli jesteś kapłanem?",
                "Kunigas? Does that mean you're a priest?",
            ),
            reply: LocalizedText::new(
                "U nas kunigas to wódz. Prowadzę wojowników i pilnuję zapasów zboża.",
                "Here, kunigas means chief. I lead the warriors and guard our grain.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Nieźle się tu okopaliście. Po co aż przekop między jeziorami?",
                "Impressive walls — why dig a whole canal between two lakes?",
            ),
            reply: LocalizedText::new(
                "Połączyliśmy jeziora kanałem. Od południa do grodu prowadzi teraz tylko most!",
                "We joined the lakes with a channel. Now the only way in from the south is across our bridge!",
            ),
        },
    ],
    is_chief: true,
};

const CORE_GINTARAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Kowal Gintaras", "Gintaras the Blacksmith"),
    greeting: LocalizedText::new(
        "Uważaj na iskry! Skomand zbiera jeźdźców na wyprawę, a każdy chce nowych grotów.",
        "Watch the sparks! Skomand is gathering riders for a raid. Everyone wants new spearheads.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kujesz głównie broń, czy też narzędzia?",
                "Do you forge mostly weapons or farm tools?",
            ),
            reply: LocalizedText::new(
                "Rano kuję siekiery i groty. Po południu sierpy do żniw i części końskiej uprzęży.",
                "Axes and spearheads in the morning. Then I make tools for cutting grain and gear for horses.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kęstis mówi, że to on tu robi najcięższą robotę.",
                "Kęstis claims he does all the real work in here.",
            ),
            reply: LocalizedText::new(
                "Kęstis dmucha miechami w ogień. Bez niego żelazo nie rozgrzałoby się do białości!",
                "Kęstis pumps air into the fire with bellows. Without him, the iron would never glow white!",
            ),
        },
    ],
    is_chief: false,
};

const CORE_KESTIS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Kęstis — pomocnik kowala",
        "Kęstis — Smithy Bellows Boy",
    ),
    greeting: LocalizedText::new(
        "Fiu, fiu! Gintaras uderza młotem, a ja pilnuję ognia. Mam sadzę nawet za uszami!",
        "Whoosh! Gintaras swings the hammer. I keep the fire hot. I’ve got soot behind my ears!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Nie męczy cię to dmuchanie?",
                "Doesn't pumping those bellows wear you out?",
            ),
            reply: LocalizedText::new(
                "W przyszłym roku nauczę się kuć noże. Przydają się do krojenia chleba i rzeźbienia w drewnie.",
                "Next year I’ll learn to make knives. They’re handy for slicing bread and carving wood.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "A jak kowal patrzy w drugą stronę?",
                "What happens when Gintaras looks away?",
            ),
            reply: LocalizedText::new(
                "Dmucham mocniej, aż lecą iskry! Raz przypaliłem mu brodę. Przez tydzień nosiłem wodę z jeziora.",
                "I pump harder and sparks fly! I once singed his beard. I had to fetch water for a week.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_TAUTVYDAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Tautvydas z Szurpił — kupiec futer i wosku",
        "Tautvydas — Fur & Beeswax Trader",
    ),
    greeting: LocalizedText::new(
        "Skóry bobrów, futra kun i złoty wosk! Kupujcie, zanim kupcy zabiorą wosk na świece do kościołów.",
        "Beaver skins, marten furs and golden wax! Buy some before traders take the wax to make church candles.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kościoły kupują wosk od pogańskich Jaćwingów?",
                "Christian churches buy beeswax from pagan Yotvingians?",
            ),
            reply: LocalizedText::new(
                "Nawet w dalekich kościołach palą świece z naszego wosku. Naszym pszczołom to nie przeszkadza!",
                "Even faraway churches burn candles made with our wax. Our bees don’t mind!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Ile srebra kosztuje dobra skóra bobrowa?",
                "How much does a good beaver pelt cost?",
            ),
            reply: LocalizedText::new(
                "To zależy od futra! Kładziemy kawałki srebra na wadze. Tak ustalamy, ile trzeba zapłacić.",
                "Depends on the fur! We weigh bits of silver to work out how much to pay.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_MSCIWOJ: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Mściwój z Płocka — kupiec mazowiecki",
        "Mściwój of Płock — Mazovian Merchant",
    ),
    greeting: LocalizedText::new(
        "Sól, kolorowa wełna i żelazo prosto z Mazowsza! Mamy rozejm, więc mogę tu handlować.",
        "Salt, dyed wool and iron from Mazovia! There’s a truce, so I can trade here.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Nie boisz się przyjeżdżać po tylu najazdach?",
                "Aren't you nervous coming here after all the border raids?",
            ),
            reply: LocalizedText::new(
                "Wy chcecie soli i tkanin, a w Płocku chcą futer i miodu. Handel pomaga nam żyć w zgodzie.",
                "You need salt and cloth. Płock needs furs and honey. Trading helps us get along.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czemu tak mrużysz oczy nad tą wagą?",
                "Why are you squinting so hard at those little scales?",
            ),
            reply: LocalizedText::new(
                "Zamiast liczyć monety, ważymy kawałki srebra. Uważaj, żeby żaden nie wpadł w błoto!",
                "We weigh pieces of silver to pay for things. Careful you don’t drop any in the mud!",
            ),
        },
    ],
    is_chief: false,
};

const CORE_DANYLO: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Danyło z Brześcia — kupiec ruski",
        "Danylo of Brest — Ruthenian Merchant",
    ),
    greeting: LocalizedText::new(
        "Przywiozłem z Wołynia szklane bransoletki i różowe kamienie do przędzenia. Wracam z bursztynem!",
        "I brought glass bracelets and pink spinning weights from Volhynia. I’ll take amber home!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Długa droga z Brześcia — nie było po drodze wojów?",
                "Long road from Brest — any trouble along the frontier?",
            ),
            reply: LocalizedText::new(
                "Pamiętam zimowe wyprawy księcia Daniela. Mróz aż szczypał! Wolę latem wozić szklane paciorki.",
                "I remember Prince Daniel’s winter raids. It was freezing! I’d rather haul glass beads in summer.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Do czego właściwie służą te różowe kamienne kółka?",
                "What are those little pink stone rings for?",
            ),
            reply: LocalizedText::new(
                "To przęśliki. Takie ciężarki pomagają kręcić wrzecionem, gdy robisz nić z lnu albo wełny.",
                "They’re spindle weights. They help a spindle turn as you twist flax or wool into thread.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_JURGIS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Garncarz Jurgis", "Jurgis the Potter"),
    greeting: LocalizedText::new(
        "Ostrożnie, dzban jest prosto z pieca! Te fale narysowałem, gdy glina była jeszcze miękka.",
        "Careful, that pot just came out of the kiln! I drew the waves while the clay was soft.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Robisz je ręcznie czy na kole garncarskim?",
                "Are these hand-coiled or wheel-thrown?",
            ),
            reply: LocalizedText::new(
                "Dzbany robię na kole. Potem żłobię fale grzebieniem. Podobne wzory robią garncarze na Mazowszu i Podlasiu.",
                "I shape pots on a wheel and draw waves with a comb. Potters in Mazovia and Podlasie make similar patterns.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Często coś pęka przy wypale?",
                "Do many pots crack in the kiln?",
            ),
            reply: LocalizedText::new(
                "Jeśli w glinie zostanie powietrze, dzban może pęknąć w piecu. Huk jak piorun!",
                "If air gets trapped in the clay, the pot can crack in the kiln. Bang!",
            ),
        },
    ],
    is_chief: false,
};

const CORE_BIRUTE: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Birutė z Targowiska — kram ze zbożem i miodem",
        "Birutė — Grain & Honey Stallholder",
    ),
    greeting: LocalizedText::new(
        "Siejemy jęczmień, żyto, pszenicę, owies i proso. Miód też się przydaje. Sama odwaga nie nakarmi jeźdźca!",
        "We grow barley, rye, wheat, oats and millet. Honey helps too. Courage alone won’t feed a rider!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Mówią, że Jaćwingowie tylko polują i walczą.",
                "Foreign chronicles make it sound like Yotvingians only hunt and raid.",
            ),
            reply: LocalizedText::new(
                "Popatrz na nasze pola! Ziarno trzymamy w spichlerzach. Kto by dźwigał kłody z pustym brzuchem?",
                "Look at our fields! We keep grain in storehouses. Who could lift logs on an empty stomach?",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Co najczęściej gotujecie na co dzień?",
                "What's on a typical dinner table in Szurpiły?",
            ),
            reply: LocalizedText::new(
                "Jemy kaszę, placki żytnie, groch, rzepę i wędzone ryby. Na ucztę dorośli mają miód pitny.",
                "We eat porridge, rye flatbread, peas, turnips and smoked fish. Adults drink mead at feasts.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_VYKINTAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Starszy Vykintas — gospodarz zagrody możnego",
        "Vykintas the Elder — Nobleman's Estate",
    ),
    greeting: LocalizedText::new(
        "Witaj na dziedzińcu! Właśnie skończyliśmy naradę. W końcu wszyscy przyznali rację Szjurpie.",
        "Welcome to the yard! We just finished a meeting. In the end, everyone agreed with Sjurpa.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Po co wam aż taki duży spichlerz na palach?",
                "Why build your granary up on stout timber posts?",
            ),
            reply: LocalizedText::new(
                "Spichlerz chroni ziarno przed wilgocią i myszami. Dzięki zapasom mamy co jeść zimą.",
                "The storehouse keeps grain dry and away from mice. Those supplies help us through winter.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Co to za kamienne kręgi na zachodzie, w Mosiężysku?",
                "What are those stone settings out west at Mosiężysko?",
            ),
            reply: LocalizedText::new(
                "To cmentarzysko naszych przodków. Rozsypujemy spalone szczątki wśród kamieni. Czasem zostawiamy pogięte ozdoby.",
                "This is our ancestors’ cemetery. We scatter ashes among stones. Sometimes we leave bent ornaments.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_ZYGIMANTAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Bartnik Žygimantas", "Žygimantas the Beekeeper"),
    greeting: LocalizedText::new(
        "Cicho, nie machaj rękami przy ulach. Trochę dymu uspokaja nawet królową pszczół!",
        "Quiet, don’t wave your hands near the hives. A little smoke calms even the queen bee!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Trzymasz pszczoły w wydrążonych pniach?",
                "You keep your hives inside hollowed-out tree logs?",
            ),
            reply: LocalizedText::new(
                "W lesie wspinam się do barci, czyli uli w pniach żywych drzew. Tutaj pszczoły mieszkają w wydrążonych kłodach.",
                "In the woods, I climb to hives in living trees. Here the bees live in hollow logs.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Ile razy w tygodniu cię użądlą?",
                "How many stings do you take in a week?",
            ),
            reply: LocalizedText::new(
                "Po stu użądleniach przestałem liczyć! Przynajmniej nikt nie próbuje kraść miodu.",
                "I stopped counting stings after a hundred! At least nobody tries to steal the honey.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_DOBRAWA: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Dobrawa — branka z Mazowsza",
        "Dobrawa — Mazovian Captive Laborer",
    ),
    greeting: LocalizedText::new(
        "Pojmano mnie podczas najazdu nad Narwią. Teraz muszę tu pracować, choć wcale tego nie chcę.",
        "I was captured in a raid by the Narew River. Now I have to work here, even though I don’t want to.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czym zajmujesz się tu na podgrodziu?",
                "What sort of work do you do here in the lower settlement?",
            ),
            reply: LocalizedText::new(
                "Pilnuję bydła, noszę wodę, mielę zboże i przędę len. Inni jeńcy też tak pracują.",
                "I tend cattle, carry water, grind grain and spin flax. Other captives do this work too.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Dobrze cię tu traktują?",
                "Do the locals treat you fairly?",
            ),
            reply: LocalizedText::new(
                "Zimą dostaję ciepłą kaszę i wełnianą chustę. I tak tęsknię za domem nad Narwią.",
                "In winter I get warm porridge and a wool shawl. I still miss my home by the Narew.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_KESTUTIS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Kęstutis — strażnik mostu i bramy dolnej",
        "Kęstutis — Bridge & Lower Gate Sentry",
    ),
    greeting: LocalizedText::new(
        "Stój! To most do grodu. Kanał pod nim oddziela wzgórze od lądu.",
        "Halt! This bridge leads into the fort. The channel below cuts the hill off from the land.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "A co, jeśli wróg zaatakuje zimą po lodzie?",
                "What if raiders march across the frozen lakes in winter?",
            ),
            reply: LocalizedText::new(
                "Gdy jeziora zamarzną, wbijamy w lód ostre pale. Trudniej wtedy podejść pod gród.",
                "When the lakes freeze, we drive sharp poles into the ice. That makes it harder to reach the fort.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Po co ta kamienna droga tuż za dolnym wałem?",
                "Why is there a stone-paved road right behind the lower rampart?",
            ),
            reply: LocalizedText::new(
                "To droga dla straży. Po kamieniach szybko dotrzemy do drugiej bramy, nawet po deszczu.",
                "It’s the guards’ road. The stones let us reach the other gate quickly, even after rain.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_SKIRGAILA: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Skirgaila z drużyny grodowej",
        "Skirgaila of the Hillfort Retinue",
    ),
    greeting: LocalizedText::new(
        "To kolczuga, czyli zbroja z metalowych kółek. Jest ciężka i droga, ale chroni mnie w walce.",
        "This is mail, armour made of metal rings. It’s heavy and expensive, but it protects me in battle.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czemu północno-wschodnia brama górna jest krzywa?",
                "Why is the northeast upper gate built crooked?",
            ),
            reply: LocalizedText::new(
                "Ta wyższa wieża pomaga pilnować bramy. Z góry widać, kto podchodzi pod wały.",
                "That taller tower helps us guard the gate. From up there, we can see who’s coming.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Wypatrujecie tu Zakonu Krzyżackiego?",
                "Are you watching the west for the Teutonic Knights?",
            ),
            reply: LocalizedText::new(
                "Na zachodzie Prusowie walczą z Krzyżakami. Tutaj chronią nas dwa wały i jeziora.",
                "To the west, the Prussians are fighting the Teutonic Knights. Here, two banks and lakes protect us.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_DAUMANTAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Daumantas — konny drużynnik",
        "Daumantas — Mounted Retinue",
    ),
    greeting: LocalizedText::new(
        "Uwaga, jadę! Mój koń zna każdą deskę na drodze z targu do osady.",
        "Make way! My horse knows every plank between the market and the village.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czemu wasze konie są mniejsze od rycerskich rumaków?",
                "Why are Yotvingian horses smaller than Western knights' chargers?",
            ),
            reply: LocalizedText::new(
                "Ciężki koń ugrzązłby w bagnie. Nasze konie są zwinne i dobrze znoszą długą jazdę.",
                "A heavy horse would get stuck in the bog. Our horses are nimble and can ride a long way.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czym walczy jaćwieska jazda?",
                "How does Yotvingian cavalry fight?",
            ),
            reply: LocalizedText::new(
                "Mam lekkie oszczepy do rzucania, włócznię, drewnianą tarczę i siekierę. Z tym da się szybko jechać.",
                "I carry light throwing spears, a lance, a wooden shield and an axe. I can still ride fast.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_ALGIRDAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Algirdas — konny zwiadowca",
        "Algirdas — Mounted Scout",
    ),
    greeting: LocalizedText::new(
        "We mgle wypatrzyłem najeźdźców. A to trzy krowy w jęczmieniu! Dobrze, że nie dałem sygnału.",
        "I spotted raiders in the fog. They turned out to be three cows in the barley! Good thing I didn’t sound the alarm.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czego pilnujesz na tych zachodnich polach?",
                "What are you watching out here on the western slopes?",
            ),
            reply: LocalizedText::new(
                "Pilnuję pól, drogi do zagrody i spokoju przy cmentarzysku. Gdy zobaczę obcych, zawiadomię straż.",
                "I watch the fields, the road to the estate and the cemetery. If I see strangers, I tell the guards.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Dlaczego zwalniasz konia przy Mosiężysku?",
                "Why do you slow your horse near Mosiężysko?",
            ),
            reply: LocalizedText::new(
                "Tu spoczywają prochy przodków. Nawet gdy się spieszę, omijam cmentarzysko.",
                "Our ancestors’ ashes rest here. Even in a hurry, I ride around the cemetery.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_MINDAUGAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Mindaugas — wschodni podjazd",
        "Mindaugas — Eastern Outrider",
    ),
    greeting: LocalizedText::new(
        "Wróciłem spod wschodniego wału, przez osadę nad stawem. Cisza, jeśli nie liczyć kaczek!",
        "I rode back from the eastern bank past the pond village. All quiet, apart from the ducks!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Po co wam osobny wał aż na stanowisku 12?",
                "Why build a whole separate rampart way out at Site 12?",
            ),
            reply: LocalizedText::new(
                "Spójrz na mapę. Między jeziorami widać wąski pas lądu. Kamienno-ziemny wał zamyka tę drogę.",
                "Look at the map. There’s a narrow strip of land between the lakes. A bank of stone and earth blocks that path.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Jak żyje się ludziom w osadzie wschodniej?",
                "What's life like in the Eastern Pond Settlement?",
            ),
            reply: LocalizedText::new(
                "Mają staw dla zwierząt i pola tuż obok. Gdy zabrzmi róg, do bramy grodu jest blisko.",
                "They have a pond for their animals and fields nearby. When the horn sounds, the fort gate is close.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_NARAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new(
        "Rybak Naras — pomost nad jeziorem Szurpiły",
        "Naras — Lake Szurpiły Fisherman",
    ),
    greeting: LocalizedText::new(
        "Cicho! Brał mi szczupak wielki jak łódź! No, może jak pół łodzi. Już uciekł.",
        "Shh! I nearly caught a pike as big as a boat! Well, half a boat. It got away.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czym jeszcze łowicie ryby poza wędką?",
                "Do you fish mostly with rods, or with nets too?",
            ),
            reply: LocalizedText::new(
                "Kamienie obciążają sieci, żeby tonęły. Na brzegu suszymy sieci i wędzimy ryby.",
                "Stones weigh the nets down. On shore, we hang up the nets to dry and smoke the fish.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Co to za zalesiony półwysep tam w wodzie?",
                "What's that wooded peninsula jutting into the lake?",
            ),
            reply: LocalizedText::new(
                "To Pustelnia. Przejdź po drewnianej grobli. Spomiędzy drzew najlepiej widać jezioro.",
                "That’s Pustelnia. Cross the wooden walkway. You can get a good view of the lake between the trees.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_GEDIMINAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Gediminas z Kluczyska", "Gediminas of Kluczysko"),
    greeting: LocalizedText::new(
        "Tutaj woda jest ciemna, głęboka i wyżej niż w jeziorze Szurpiły. Może dlatego ryby nie biorą!",
        "The water here is dark, deep and higher than Lake Szurpiły. Maybe that’s why nothing’s biting!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Naprawdę Kluczysko leży trzy metry wyżej niż Szurpiły?",
                "Is Lake Kluczysko really three meters higher than Lake Szurpiły?",
            ),
            reply: LocalizedText::new(
                "Kluczysko leży ponad trzy metry wyżej. Dlatego woda płynie kanałem w dół, do jeziora Szurpiły.",
                "Kluczysko is over three metres higher. That’s why water flows down the channel into Lake Szurpiły.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Sam wydrążyłeś te łodzie przy pomoście?",
                "Did you carve those canoes tied to the jetty?",
            ),
            reply: LocalizedText::new(
                "To dłubanka, łódź z jednego pnia. Wnętrze wypalamy i wygładzamy. Tylko nie wstawaj w niej za szybko!",
                "It’s a dugout canoe made from one trunk. We burn and smooth the inside. Don’t stand up too fast!",
            ),
        },
    ],
    is_chief: false,
};

// =========================================================================
// 4 SECONDARY NAMED NPC POOLS (Section 4.4)
// =========================================================================

const POOL_RAMPART_SENTRIES: &[DialogueScript] = &[
    DialogueScript {
        speaker_title: LocalizedText::new("Strażnik wału", "Rampart Gallery Sentry"),
        greeting: LocalizedText::new(
            "Stąd widać cztery jeziora, które zostawił lodowiec. Piękny widok, choć wieje aż pod płaszcz!",
            "You can see four lakes left by glaciers. What a view! The wind goes right through my cloak.",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Jak zbudowaliście te wały skrzyniowe?",
                    "How did you build these box-timber ramparts?",
                ),
                reply: LocalizedText::new(
                    "Wał zrobiono z dębowych skrzyń pełnych gliny i kamieni. Na górze jest zadaszona ścieżka dla straży.",
                    "The bank is made of oak boxes full of clay and stones. A covered path runs along the top.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Długo jeszcze do zmiany warty?",
                    "Much longer until the watch changes?",
                ),
                reply: LocalizedText::new(
                    "Aż słońce dotknie sosen nad Kluczyskiem — oby zmiennik przyniósł ciepłą kaszę i nie zaspał!",
                    "Until the sun touches the pines over Lake Kluczysko — here's hoping my relief brings hot barley porridge and doesn't oversleep!",
                ),
            },
        ],
        is_chief: false,
    },
    DialogueScript {
        speaker_title: LocalizedText::new("Strażnik wału", "Rampart Gallery Sentry"),
        greeting: LocalizedText::new(
            "Drewniane skrzynie wypchane ziemią i głazami nie boją się ani taranu, ani deszczu. Jedyny wróg na warcie? Zasnąć na stojąco!",
            "Earth-and-boulder timber cribs shrug off rams and rain alike. The only real enemy on gallery watch? Falling asleep standing up!",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Po co dwa pierścienie wałów na jednym wzgórzu?",
                    "Why build two rings of ramparts on one hill?",
                ),
                reply: LocalizedText::new(
                    "Za pierwszym wałem czeka strome zbocze. Z górnego wału straż ma na nie dobry widok.",
                    "Past the first bank is a steep slope. Guards up on the second bank can see it clearly.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Wszystko spokojne na jeziorach?",
                    "All quiet across the lakes?",
                ),
                reply: LocalizedText::new(
                    "Tylko rybacy w dłubankach i stado kaczek. Spokojna warta to najlepsza warta.",
                    "Only fishermen in dugout canoes and a noisy flock of ducks. A dull watch is the best kind of watch.",
                ),
            },
        ],
        is_chief: false,
    },
];

const POOL_WATCHTOWER_LOOKOUTS: &[DialogueScript] = &[
    DialogueScript {
        speaker_title: LocalizedText::new("Obserwator z wieży", "Watchtower Signal Lookout"),
        greeting: LocalizedText::new(
            "Gdy zbliżają się obcy jeźdźcy, zapalamy ogień na znak alarmu. Stos suchej sosny już czeka.",
            "If strange riders approach, we light a fire as a warning. A pile of dry pine is ready.",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Jak daleko widać dym z tej wieży?",
                    "How far can folk see smoke from this tower?",
                ),
                reply: LocalizedText::new(
                    "W pogodny dzień widać stąd jezioro Jegłówek i wschodni wał. Ogień ostrzeże ludzi w okolicznych zagrodach.",
                    "On a clear day I can see Lake Jegłówek and the eastern bank. Our fire warns the farms nearby.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Nie kołysze się ta wieża na wietrze?",
                    "Doesn't this tower sway in the wind?",
                ),
                reply: LocalizedText::new(
                    "Dębowe słupy stoją głęboko w ziemi. Ale na pierwszej warcie i tak mocno trzymałem się poręczy!",
                    "The oak posts go deep into the ground. I still gripped the rail on my first watch!",
                ),
            },
        ],
        is_chief: false,
    },
];

const POOL_OUTER_CAVALRY: &[DialogueScript] = &[
    DialogueScript {
        speaker_title: LocalizedText::new("Konny zwiadowca", "Outer Mounted Patrol"),
        greeting: LocalizedText::new(
            "Na patrolu jest cicho i pachnie sosnami. Gdyby tylko mój koń nie skręcał w owies!",
            "It’s quiet on patrol, and it smells of pine. If only my horse would stay out of the oats!",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Daleko sięgają wasze patrole?",
                    "How far out do your patrols ride?",
                ),
                reply: LocalizedText::new(
                    "Od wschodniego przesmyku po zachodnie lasy i brody między jeziorami. Dobra lekka jazda to oczy całej włości.",
                    "From the eastern isthmus to the western forest tracks and lake narrows. Nimble light cavalry are the eyes of the entire district.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Jaką broń wozisz przy siodle?",
                    "What weapons do you carry at the saddle?",
                ),
                reply: LocalizedText::new(
                    "Noszę włócznię, tarczę i lekkie oszczepy. Na koniu mogę szybko zniknąć w lesie.",
                    "I carry a spear, a shield and light throwing spears. On horseback, I can vanish into the woods.",
                ),
            },
        ],
        is_chief: false,
    },
];

const POOL_CHILDREN: &[DialogueScript] = &[
    DialogueScript {
        speaker_title: LocalizedText::new("Dziecko z osady", "Village Child"),
        greeting: LocalizedText::new(
            "Nie zatrzymuj mnie, bawimy się w berka — jak mnie dogonią, będę musiał nieść chrust do chaty!",
            "Don't block the boardwalk, we're playing tag — if they catch me, I have to haul kindling!",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Czego uczycie się w osadzie?",
                    "What do kids learn growing up here?",
                ),
                reply: LocalizedText::new(
                    "Uczymy się pleść kosze, pilnować gęsi i rzeźbić łódki. Starsi ćwiczą rzucanie patykami.",
                    "We learn to weave baskets, watch the geese and carve toy boats. The older kids practise throwing sticks.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Biegnij, nie zdradzę, gdzie się chowasz!",
                    "Go on — I won't tell them where you're hiding!",
                ),
                reply: LocalizedText::new(
                    "Dzięki! Za spichlerzem nikt mnie nigdy nie znajduje!",
                    "Thanks! Nobody ever thinks to look behind the granary!",
                ),
            },
        ],
        is_chief: false,
    },
    DialogueScript {
        speaker_title: LocalizedText::new("Dziecko z osady", "Village Child"),
        greeting: LocalizedText::new(
            "Teraz karmię kury i przynoszę glinę garncarzowi. Potem pobiegniemy popatrzeć na rybaków!",
            "I’m feeding the hens and taking clay to the potter. Then we’re going to watch the fishers!",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Pomagacie też w żniwach?",
                    "Do you help with the harvest too?",
                ),
                reply: LocalizedText::new(
                    "Jasne! Zbieramy kłosy jęczmienia i nosimy wodę żniwiarzom — a za to dostajemy słodkie placki z miodem!",
                    "Of course! We glean barley ears and carry water to the reapers — and get honey flatbreads afterward!",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Widziałeś kiedyś wodza Szjurpę?",
                    "Have you ever seen Chief Sjurpa up close?",
                ),
                reply: LocalizedText::new(
                    "Pewnie! Ma czerwony płaszcz i wielką srebrną zapinkę — z dołu widać go aż pod wieżą na szczycie wzgórza!",
                    "You bet! He wears a crimson cloak and a giant silver brooch — you can spot him all the way up by the summit watchtower!",
                ),
            },
        ],
        is_chief: false,
    },
];

const AMBIENT_FISHERMAN: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Rybak z Szurpił", "Szurpiły Fisherman"),
    greeting: LocalizedText::new(
        "Sieci ociekają, łódź się kołysze, a wędzarnia pachnie okoniem. Nasze jeziora potrafią nas wyżywić!",
        "The nets are dripping, the boat is rocking, and the smokehouse smells of perch. These lakes keep us fed!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Jakie ryby łowicie tu najczęściej?",
                "What fish do you catch most here?",
            ),
            reply: LocalizedText::new(
                "Szczupaki, okonie, liny i płocie — co nie trafi od razu do garnka, wędzimy nad kamiennym paleniskiem na zapas.",
                "Pike, perch, tench, and roach — whatever doesn't go straight into the stewpot gets smoked over stone hearths for winter stores.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Ciężko utrzymać w porządku konopne sieci?",
                "Is it hard keeping hemp nets in repair?",
            ),
            reply: LocalizedText::new(
                "Po każdym połowie trzeba je rozciągnąć na kozłach do wyschnięcia i połatać dziury po szczupakach — inaczej zgniją w tydzień!",
                "After every haul we drape them across wooden A-frames to dry and mend pike-tears — leave hemp wet and it rots inside a week!",
            ),
        },
    ],
    is_chief: false,
};

const AMBIENT_VILLAGERS: &[DialogueScript] = &[
    DialogueScript {
        speaker_title: LocalizedText::new("Mieszkaniec osady", "Settlement Resident"),
        greeting: LocalizedText::new(
            "Dzień dobry! Drewniane kładki ratują buty po deszczu, choć czasem trzeba uważać na rozpędzone dzieciaki i ciekawskie kury.",
            "Good day! Timber boardwalks save our leather boots after rain, though you still have to dodge racing kids and nosy chickens.",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Jak zbudowane są tutejsze chaty?",
                    "How are the houses here built?",
                ),
                reply: LocalizedText::new(
                    "Układamy bale na kamieniach. Szpary zatykamy mchem i gliną. Dach kryjemy trzciną.",
                    "We lay logs on stones. We fill the gaps with moss and clay. We cover the roof in reeds.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Co słychać na targu?",
                    "Any news from the market square?",
                ),
                reply: LocalizedText::new(
                    "Kupcy z Płocka i Brześcia znów ważą srebro za futra i wosk — zajrzyj na plac, zanim rozkupią najlepsze koraliki!",
                    "Traders from Płock and Brest are weighing hack-silver for furs and beeswax again — visit the square before the best beads are gone!",
                ),
            },
        ],
        is_chief: false,
    },
    DialogueScript {
        speaker_title: LocalizedText::new("Gospodarz z Szurpił", "Szurpiły Householder"),
        greeting: LocalizedText::new(
            "Żniwa idą pełną parą! W tym roku jęczmień i żyto wyrosły wyżej niż płot w zagrodzie.",
            "Harvest is in full swing! This year the barley and rye grew taller than our yard fence.",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Nie brakuje tu ziemi pod uprawę wśród lasów?",
                    "Is there enough cleared land among all these forests?",
                ),
                reply: LocalizedText::new(
                    "Karczujemy las na słonecznych zboczach. Z kamieni wybranych z pól budujemy podstawy domów i wały.",
                    "We clear trees from sunny slopes. Stones from the fields go into house foundations and banks.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Gdzie trzymacie zwierzęta na noc?",
                    "Where do you keep livestock overnight?",
                ),
                reply: LocalizedText::new(
                    "W ogrodzonych zagrodach i obórkach przy chatach — wilki z puszczy tylko czekają na nieuważnego pasterza.",
                    "Inside fenced yards and timber byres right beside the houses — forest wolves love a careless herder.",
                ),
            },
        ],
        is_chief: false,
    },
];

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, path::Path};

    use super::*;
    use crate::{npcs::plan_npcs, terrain::TerrainSampler};

    fn load_sampler() -> TerrainSampler {
        let gis = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(&gis).expect("LiDAR GIS assets must load")
    }

    #[test]
    fn every_npc_has_non_empty_bilingual_dialogue_and_unique_personal_names() {
        let sampler = load_sampler();
        let npcs = plan_npcs(&sampler);

        // All 18 Core Named NPCs must exist in plan_npcs()
        for &core_id in CORE_NAMED_NPC_IDS {
            assert!(
                npcs.iter().any(|n| n.id == core_id),
                "core named NPC '{core_id}' missing from plan_npcs()"
            );
        }

        let forbidden_en_hybrids = [
            "Targowisko",
            "Góra Zamkowa",
            "Majdan",
            "Zagroda",
            "Przekop",
            "Podgrodzie",
        ];

        let mut seen_first_names = HashSet::new();
        let mut header_buf = String::new();
        let mut short_buf = String::new();

        for npc in &npcs {
            if let Some(first) = personal_first_name(npc.id, npc.display_name) {
                assert!(
                    seen_first_names.insert(first),
                    "duplicate personal first name '{first}' on NPC '{}'",
                    npc.id
                );
            }

            let script = resolve_dialogue(npc.id, npc.role, npc.dialogue.topic_id);
            assert_eq!(script.is_chief, npc.id == CHIEF_SJURPA_ID);

            for lang in [Language::Pl, Language::En] {
                assert!(!script.speaker_title.get(lang).trim().is_empty());
                assert!(!script.greeting.get(lang).trim().is_empty());
                for choice in script.choices {
                    assert!(!choice.prompt.get(lang).trim().is_empty());
                    assert!(!choice.reply.get(lang).trim().is_empty());
                }
                write_localized_speaker_header(
                    npc.id,
                    npc.display_name,
                    npc.role,
                    npc.dialogue.topic_id,
                    lang,
                    &mut header_buf,
                );
                assert!(!header_buf.is_empty());
                write_localized_short_name(
                    npc.id,
                    npc.display_name,
                    npc.role,
                    npc.dialogue.topic_id,
                    lang,
                    &mut short_buf,
                );
                assert!(!short_buf.is_empty());
            }

            // Natural English check (no untranslated Polish-English hybrids)
            let en_fields = [
                script.speaker_title.en,
                script.greeting.en,
                script.choices[0].prompt.en,
                script.choices[0].reply.en,
                script.choices[1].prompt.en,
                script.choices[1].reply.en,
            ];
            for text in en_fields {
                for hybrid in forbidden_en_hybrids {
                    assert!(
                        !text.contains(hybrid),
                        "English dialogue for '{}' contains Polish hybrid '{hybrid}': {text}",
                        npc.id
                    );
                }
            }
        }
        assert!(
            seen_first_names.len() >= 45,
            "expected >= 45 unique named NPCs (18 core + 31 secondary), got {}",
            seen_first_names.len()
        );
    }
}
