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
        CHIEF_SJURPA_ID => Some("Šjurpa"),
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
        (CHIEF_SJURPA_ID, Language::Pl) => out.push_str("Kunigas Šjurpa"),
        (CHIEF_SJURPA_ID, Language::En) => out.push_str("Chief Šjurpa"),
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
        "Kunigas Šjurpa — Wódz Szurpił",
        "Chief Šjurpa — Kunigas of Szurpiły",
    ),
    greeting: LocalizedText::new(
        "Witaj na szczycie! Wszyscy się spierają, czy Szurpiły to gród Šjurpy, czy straszny gród od słowa šiurpus. Oba opisy świetnie oddają mój humor przed śniadaniem.",
        "Welcome to the summit! Folk argue whether Szurpiły means Šjurpa's hillfort or the fearsome fortress from šiurpus. Honestly, both describe my mood before breakfast.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kunigas? Czyli jesteś kapłanem?",
                "Kunigas? Does that mean you're a priest?",
            ),
            reply: LocalizedText::new(
                "Kapłanem?! Haha, zapytaj o to za pięćset lat na Litwie! Dziś kunigas znaczy wódz i pan włości — to samo stare słowo co książę. Modlić się potrafię, ale lepiej wychodzi mi pilnowanie spichlerzy i wałów.",
                "A priest?! Ask me again in five hundred years! In 1270, kunigas means chief and warlord — the same root as king. I respect the sacred groves, sure, but mostly I command the retinue and guard the granaries.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Nieźle się tu okopaliście. Po co aż przekop między jeziorami?",
                "Impressive walls — why dig a whole canal between two lakes?",
            ),
            reply: LocalizedText::new(
                "Jeśli masz dwa jeziora i górę, to aż prosi się połączyć wodę rowem i zrobić wyspę. Goście wchodzą grzecznie jednym mostem, a jak przyjdzie rok 1273, może sam pojadę na Wołyń układać pokój — ktoś musi dać kronikarzom robotę!",
                "When nature hands you a hilltop and two lakes, you connect the water and turn your castle into an island! Visitors cross one bridge on my terms — and if we keep this up, even the Volhynian chroniclers will have to write my name down by 1273.",
            ),
        },
    ],
    is_chief: true,
};

const CORE_GINTARAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Kowal Gintaras", "Gintaras the Blacksmith"),
    greeting: LocalizedText::new(
        "Ostrożnie, iskry gryzą! Skomand szykuje wyprawę na ziemię chełmińską, więc każdy woj chce dziesięć grotów na wczoraj. A żelazo z rudy darniowej nie rośnie na sosnach!",
        "Watch your cloak — sparks bite! Skomand is rallying riders for Chełmno Land, so every warrior wants ten spearheads by yesterday. Bog iron doesn't grow on pine trees!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kujesz głównie broń, czy też narzędzia?",
                "Do you forge mostly weapons or farm tools?",
            ),
            reply: LocalizedText::new(
                "Rano topór brodaty i grot włóczni, po południu sierp, krzesiwo i wędzidło dla konia. Na wojnie wygrywa ten, kto ma ostrą włócznię — ale po wojnie wszyscy i tak muszą czymś zżąć jęczmień.",
                "Bearded axes and spearheads before noon; sickles, fire-steels, and horse bits after. Sharp spears win a raid, sure — but someone still has to harvest the barley when the riders come home.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kęstis mówi, że to on tu robi najcięższą robotę.",
                "Kęstis claims he does all the real work in here.",
            ),
            reply: LocalizedText::new(
                "Ha! Mały ma płuca jak miech, ale gdyby nie dymił węglem drzewnym z dębiny, nie nagrzałbym żelaza do białości. Tylko mu tego nie powtarzaj, bo zażąda własnego konia!",
                "Hah! The lad has lungs like a bellows — and truth be told, without his steady oak-charcoal blast I'd never get bog iron white-hot. Just don't tell him I said that, or he'll demand a horse!",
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
        "Puff, puff! Widzisz? Gintaras tylko macha młotkiem, a ja tu naprawdę rządzę ogniem! Mam sadzę nawet za uszami — matka mówi, że wyglądam jak węgiel z mielerza.",
        "Whoosh, whoosh! See that? Gintaras just swings the hammer — I'm the one actually running the fire! I've got soot behind my ears; mother says I look like a charcoal pit.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Nie męczy cię to dmuchanie?",
                "Doesn't pumping those bellows wear you out?",
            ),
            reply: LocalizedText::new(
                "Trochę, ale za rok kowal obiecał nauczyć mnie kuć żelazne nożyki do pasa. Każdy Jaćwing nosi taki nóż od dziecka — do chleba, do strugania i żeby wyglądać bardzo poważnie!",
                "My arms ache, sure, but next year he promised to teach me how to forge belt knives. Every Yotvingian carries an iron knife at the belt — for bread, whittling, and looking very important!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "A jak kowal patrzy w drugą stronę?",
                "What happens when Gintaras looks away?",
            ),
            reply: LocalizedText::new(
                "To dmucham dwa razy mocniej, aż iskry lecą pod samą strzechę! Raz przypaliłem mu brodę i potem tydzień nosiłem wodę z Kluczyska. Nie polecam.",
                "I pump twice as fast until sparks shoot toward the thatch! Once I singed his beard and spent a whole week hauling water from Lake Kluczysko. Not worth it.",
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
        "Skórki bobrowe, kunie, złoty wosk pszczeli! Kupuj, póki krążki ciepłe — zanim znowu wykupią je kupcy dla chrześcijańskich kościołów.",
        "Prime beaver pelts, marten furs, and golden beeswax cakes! Buy them while they're fragrant — before the southern merchants haul every last cake away for Christian churches.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Kościoły kupują wosk od pogańskich Jaćwingów?",
                "Christian churches buy beeswax from pagan Yotvingians?",
            ),
            reply: LocalizedText::new(
                "A jakże! Biskupi na zachodzie i południu złoszczą się na nasze święte gaje, ale ich ołtarze uwielbiają nasz pachnący, puszczański wosk. Nasze pszczoły nie pytają nikogo o wyznanie — byle srebro się zgadzało!",
                "Every single season! Bishops frown at our sacred groves, yet their altar candles burn our forest wax. Turns out our bees don't care who you pray to — as long as the silver weighs true!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Ile srebra kosztuje dobra skóra bobrowa?",
                "How much does a good beaver pelt cost?",
            ),
            reply: LocalizedText::new(
                "Zależy, jak puszysty ogon i jak ostra zima! Nie bijemy własnych monet — kładziesz na szalkę srebro siekane albo kawałek bransolety i ważymy co do okruszka.",
                "Depends on the winter coat! We don't mint our own coins — drop cut hack-silver or a piece of arm-ring onto the balance pan, and we weigh it to the last crumb.",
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
        "Sól, sukno, żelazne okucia prosto z Mazowsza! Handluję tu na mocy rozejmu — a rozejm na pograniczu jest jak cienki lód w marcu: niby trzyma, ale lepiej mówić cicho i szybko ważyć.",
        "Fine salt, dyed wool, and iron fittings straight from Mazovia! I trade here under a border truce — which is rather like March lake ice: it holds your weight, provided you don't stomp.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Nie boisz się przyjeżdżać po tylu najazdach?",
                "Aren't you nervous coming here after all the border raids?",
            ),
            reply: LocalizedText::new(
                "Strach nie solił jeszcze żadnego śledzia! Jaćwingowie potrzebują soli i tkanin, a my w Płocku potrzebujemy ich futer i miodu. Handel godzi sąsiadów szybciej niż dziesięciu posłów.",
                "Nerves never salted a single herring! Yotvingians need salt and fine cloth, and Płock needs their furs and honey. Good trade makes neighbors polite faster than ten envoys.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czemu tak mrużysz oczy nad tą wagą?",
                "Why are you squinting so hard at those little scales?",
            ),
            reply: LocalizedText::new(
                "Bo w Szurpiłach płaci się srebrem siekanym! Utniesz srebrny drut albo arabski dirhem na ćwiartki i patrzysz, czy szalka drgnie. Jak okruszek wpadnie w błoto, człowiek płacze do wieczora.",
                "Because nobody here uses whole coins — it's all weighed hack-silver! Chop a silver arm-ring into bits and watch the balance beam. Drop one sliver in the mud and you'll weep till sundown.",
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
        "Z Wołynia przywiozłem różowe przęśliki z łupku owruckiego i szklane bransolety! Panie w Szurpiłach przepadają za nimi, a ja wracam na południe z bałtyckim bursztynem.",
        "All the way from Volhynia with pink Ovruch slate spindle whorls and glass bracelets! The ladies of Szurpiły love them, and I head south with pockets full of Baltic amber.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Długa droga z Brześcia — nie było po drodze wojów?",
                "Long road from Brest — any trouble along the frontier?",
            ),
            reply: LocalizedText::new(
                "Pamiętam, jak książę Daniel szedł tędy zimą ze swoimi pułkami — mróz taki, że wąsy pękały! Wolę przyjeżdżać latem z koralikami niż zimą z włócznią. Zdecydowanie cieplej i mniej siniaków.",
                "I still remember Prince Daniel's winter campaigns up this way — so cold your mustache snapped! Give me a summer cart full of glass beads over a winter raid with spears any day.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Do czego właściwie służą te różowe kamienne kółka?",
                "What are those little pink stone rings for?",
            ),
            reply: LocalizedText::new(
                "Przęśliki! Zakładasz je na wrzeciono, żeby równiej się kręciło przy przędzeniu lnu i wełny. Modne od Kijowa po Suwalszczyznę — i do tego nie tłuką się jak glina!",
                "Spindle whorls! Slip one onto a wooden spindle to weight it while spinning flax and wool. Fashionable from Kyiv all the way to Suwałki — and far tougher than clay!",
            ),
        },
    ],
    is_chief: false,
};

const CORE_JURGIS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Garncarz Jurgis", "Jurgis the Potter"),
    greeting: LocalizedText::new(
        "Nie dotykaj tego garnka, jeszcze gorący z pieca! I nie śmiej się z falistego wzoru — to nie drżące ręce, tylko najlepsza moda XIII wieku!",
        "Hands off that jar — fresh out of the kiln! And don't tease me about the wavy lines: that's not shaky hands, that's peak thirteenth-century Baltic craftsmanship!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Robisz je ręcznie czy na kole garncarskim?",
                "Are these hand-coiled or wheel-thrown?",
            ),
            reply: LocalizedText::new(
                "Na kole obtaczane, z chudzonej gliny i zdobione grzebykiem w fale i żłobki — podobne naczynia znają aż na Mazowszu i Podlasiu. Mówię ci, za siedemset lat badacze będą układać moje skorupy jak zagadkę!",
                "Shaped on the potter's wheel and combed with crisp wave grooves — closely akin to eastern Mazovian and Podlasie wares. Mark my words, diggers seven centuries from now will puzzle over every broken sherd!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Często coś pęka przy wypale?",
                "Do many pots crack in the kiln?",
            ),
            reply: LocalizedText::new(
                "Gdy w glinie zostanie bąbel powietrza, piec potrafi strzelić głośniej niż piorun Perkuna! Wtedy mam nowe skorupy na podsypkę pod palenisko i bardzo zły humor.",
                "Leave one tiny air bubble in the clay and the kiln pops louder than thunder! Leaves me with instant hearth-packing rubble and a thoroughly ruined afternoon.",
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
        "Jęczmień, żyto, pszenica, owies i proso — pięć zbóż z naszych wykarczowanych pagórków! A do tego miód lipowy, bo wojownicy na samej odwadze daleko nie zajadą.",
        "Barley, rye, wheat, oats, and millet — five good grains from our cleared moraine slopes! Plus wild linden honey, because warriors can't ride far on bravery alone.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Mówią, że Jaćwingowie tylko polują i walczą.",
                "Foreign chronicles make it sound like Yotvingians only hunt and raid.",
            ),
            reply: LocalizedText::new(
                "To mówią kronikarze, którzy nigdy nie widzieli naszych trzydziestu zagonów za osadą! Dobrze nakarmiona osada stawia potężne wały — z pustym brzuchem nikt nie podniesie dębowej kłody.",
                "That's because chroniclers never walked past our thirty ploughed crop strips! Well-fed granaries build mighty ramparts — nobody hauls oak timbers on an empty stomach.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Co najczęściej gotujecie na co dzień?",
                "What's on a typical dinner table in Szurpiły?",
            ),
            reply: LocalizedText::new(
                "Gęstą kaszę jęczmienną albo jaglaną, podpłomyki z żytniej mąki, groch, rzepę i wędzone ryby z jeziora. A w święta? Miód pitny taki mocny, że nawet kunigas śpiewa!",
                "Hearty barley or millet porridge, rye flatbreads, peas, turnips, and smoked pike from the lake. And on feast days? Mead strong enough to make even the kunigas sing!",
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
        "Wejdź na dziedziniec, tylko nie przestrasz ogierów! Właśnie skończyliśmy wiec naszej włości — trzy godziny krzyku, a na koniec i tak wszyscy przyznali rację Šjurpie.",
        "Step into the yard — just don't spook the stallions! We just wrapped up the district assembly: three hours of shouting, and in the end everyone agreed with Šjurpa anyway.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Po co wam aż taki duży spichlerz na palach?",
                "Why build your granary up on stout timber posts?",
            ),
            reply: LocalizedText::new(
                "Żeby myszy i wilgoć nie zeżarły zapasów dla czterystu dusz przed zimą! Kiedy włości żyją w zgodzie, nasze zagrody są bogate w zboże, bydło i konie — dlatego sąsiedzi patrzą na Szurpiły z zazdrością.",
                "To keep damp and mice out of the winter grain for four hundred souls! A prosperous district rests on full granaries, fat herds, and swift horses — that's why neighbors eye Szurpiły with envy.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Co to za kamienne kręgi na zachodzie, w Mosiężysku?",
                "What are those stone settings out west at Mosiężysko?",
            ),
            reply: LocalizedText::new(
                "Nasze święte cmentarzysko bez grobów. Zmarłych oddajemy ogniowi, a spalone kości z celowo pogiętymi brązowymi ozdobami rozsypujemy wśród kamieni. Duch nie potrzebuje trumny — potrzebuje wolności.",
                "Our ancestral cremation ground — a cemetery without graves. We commit the dead to fire, intentionally bend or cut their bronze ornaments, and scatter the ashes among stones so nothing binds the spirit.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_ZYGIMANTAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Bartnik Žygimantas", "Žygimantas the Beekeeper"),
    greeting: LocalizedText::new(
        "Ciiicho! Nie machaj rękami, pszczoły tego nie lubią. Wiesz, jaka jest różnica między królową pszczół a kunigasem? Królową przekonasz odrobiną dymu!",
        "Shhh! Don't wave your arms — the bees hate theatrics. Know the difference between a queen bee and a kunigas? A little smoke actually calms the queen down!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Trzymasz pszczoły w wydrążonych pniach?",
                "You keep your hives inside hollowed-out tree logs?",
            ),
            reply: LocalizedText::new(
                "Tak jest — to barcie i kłody bartne! W puszczy wspinamy się po leziwie wysoko na sosny, a tu przy zagrodzie mam kłody pod ręką. Dają złoty miód na uczty i wosk wart więcej niż niejeden wóz siana.",
                "Aye — traditional forest log-hives! Deep in the woods we climb pines with ropes to tend wild tree cavities, and here by the estate I keep hollowed logs close at hand. Honey for feasts, beeswax for silver!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Ile razy w tygodniu cię użądlą?",
                "How many stings do you take in a week?",
            ),
            reply: LocalizedText::new(
                "Przestałem liczyć po setce! Ale za to nigdy nie łamie mnie w kościach — no i żaden złodziej nie odważy się zakraść w nocy po mój miód.",
                "Stopped counting after a hundred! On the bright side, my joints never ache — and not a single thief dares sneak into my apiary after dark.",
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
        "Ciszej, strażnik patrzy... Oni nazywają to wyprawą po łupy, a ja nazywam to przymusową przeprowadzką znad Narwi. Przynajmniej powietrze nad jeziorami jest świeże.",
        "Keep your voice down, a guard's watching... They call it a 'border raid'; I call it an uninvited relocation from the Narew valley. At least the lake air is crisp.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czym zajmujesz się tu na podgrodziu?",
                "What sort of work do you do here in the lower settlement?",
            ),
            reply: LocalizedText::new(
                "Karmię bydło, noszę wodę po drewnianych pomostach, mielę ziarno i przędę len. W XIII wieku jeńcy z Mazowsza i Rusi utrzymywali na barkach pół gospodarstwa — choć nikt o nas pieśni nie układa.",
                "Tending cattle, hauling water along the timber boardwalks, grinding grain, and spinning flax. In the thirteenth century, Mazovian and Ruthenian captives kept half the farmsteads running — even if bards never sing about us.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Dobrze cię tu traktują?",
                "Do the locals treat you fairly?",
            ),
            reply: LocalizedText::new(
                "Gospodyni nie skąpi kaszy i ciepłej chusty na mróz, dopóki praca idzie żwawo. Ale czasem patrzę na południe za jezioro i myślę o domu... Cicho, już idą, wracam do wiadra!",
                "The mistress shares warm porridge and a wool shawl in winter, so long as the chores get done. Still, I catch myself looking south past the lake and thinking of home... Hush, back to my bucket!",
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
        "Stój! Wycieraj buty, zanim wejdziesz na nasz piękny, trzydziestoośmiometrowy dębowy most. Przekopaliśmy cały przesmyk, żeby każdy gość wiedział, kto tu rządzi!",
        "Halt! Wipe your boots before crossing our fine thirty-eight-meter oak trestle bridge. We dug an entire canal across this neck of land so guests arrive strictly on our schedule!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "A co, jeśli wróg zaatakuje zimą po lodzie?",
                "What if raiders march across the frozen lakes in winter?",
            ),
            reply: LocalizedText::new(
                "Ha, pomyśleliśmy o tym! Gdy Szurpiły i Kluczysko zamarzają, wbijamy w lód rzędy zaostrzonych pali. Kawaleria wroga albo łamie nogi, albo bierze bardzo zimną kąpiel!",
                "Hah, way ahead of them! Once Lakes Szurpiły and Kluczysko freeze, we drive rows of sharpened stakes right into the ice. Enemy horsemen either turn back or take an unforgettable cold bath!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Po co ta kamienna droga tuż za dolnym wałem?",
                "Why is there a stone-paved road right behind the lower rampart?",
            ),
            reply: LocalizedText::new(
                "To trzyipółmetrowy bruk dla obrońców! Gdy przeciwnik uderzy z drugiej strony wzgórza, możemy w mgnieniu oka przerzucić wojów z południowej bramy na wschodnią — bez grzęźnięcia w błocie.",
                "That's our three-and-a-half-meter defender's road! If attackers pivot from the South Gate to the Southeast Gate, we sprint armored spearmen across dry cobblestones without sinking ankle-deep in mud.",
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
        "Podoba ci się kolczuga i stożkowy hełm? Kosztuje tyle co małe stado krów, waży jak głaz polodowcowy, ale świetnie zatrzymuje krzyżackie bełty!",
        "Admiring the mail hauberk and conical helm? Costs as much as a small herd of cattle, weighs like a glacial boulder, and does wonders for keeping Teutonic crossbow bolts out of my ribs!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czemu północno-wschodnia brama górna jest krzywa?",
                "Why is the northeast upper gate built crooked?",
            ),
            reply: LocalizedText::new(
                "Nie krzywa, tylko genialna! Ta wyższa północna wieża zmusza napastnika, by odsłonił swój prawy bok — ten bez tarczy — prosto pod nasze oszczepy. Architektura obronna z prawdziwego zdarzenia!",
                "Not crooked — brilliant! That taller northern bastion tower forces attackers to expose their unshielded right flank straight under our javelins. Proper Yotvingian engineering!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Wypatrujecie tu Zakonu Krzyżackiego?",
                "Are you watching the west for the Teutonic Knights?",
            ),
            reply: LocalizedText::new(
                "Cały czas. Na zachodzie płonie wielkie powstanie pruskie, a Krzyżacy z roku na rok prą bliżej naszych lasów. Dopóki stoją oba wały skrzyniowe i cztery jeziora, nie oddamy Góry Zamkowej bez walki!",
                "Every single day. The Great Prussian Uprising is raging out west, and the Knights edge closer to our forests each year. So long as our twin box-timber ramparts and four lakes hold, Castle Hill stands!",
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
        "Prrr! Z drogi, piechurze! Na koniu jestem tu dwa razy szybszy, a mój wierzchowiec zna każdą kładkę od Targowiska po Podgrodzie.",
        "Whoa! Make way, foot-walker! On horseback I cover twice the ground, and my mount knows every plank and turn from the Market Square to the Lower Settlement.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czemu wasze konie są mniejsze od rycerskich rumaków?",
                "Why are Yotvingian horses smaller than Western knights' chargers?",
            ),
            reply: LocalizedText::new(
                "Bo ciężki koń w pełnej zbroi ugrzęźnie w pierwszym suwalskim bagnie po brzuch! Nasze lekkie, wytrzymałe konie przeskakują strumienie, przemykają lasem i są z powrotem na kolację.",
                "Because an armored warhorse sinks belly-deep in the first Suwałki bog! Our nimble, hardy horses leap creeks, weave through pine woods, and still make it home for supper.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czym walczy jaćwieska jazda?",
                "How does Yotvingian cavalry fight?",
            ),
            reply: LocalizedText::new(
                "Lekki oszczep do rzutu w galopie, włócznia, okrągła drewniana tarcza i topór. Zanim ciężka piechota zdąży ustawić szyk, my już znikamy za pagórkiem!",
                "Light javelins thrown at a gallop, spear, round wooden shield, and bearded axe. Before heavy infantry can even form a shield-wall, we're already over the next moraine ridge!",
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
        "O świcie we mgle już myślałem, że z zachodu idzie wrogi podjazd... ale okazało się, że to trzy krowy sąsiada uciekły na jęczmień. Na szczęście nie zapaliłem jeszcze ognia sygnałowego!",
        "In the dawn mist I swore a raiding column was coming from the west... turned out to be three runaway cows munching the barley. Good thing I didn't light the signal beacon!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czego pilnujesz na tych zachodnich polach?",
                "What are you watching out here on the western slopes?",
            ),
            reply: LocalizedText::new(
                "Zagonów ze zbożem, drogi do zagrody możnego i spokoju nad Mosiężyskiem. Jak obcy jeździec pojawi się przy Jeziorze Tchliczysko, mój koń pędzi do bramy, zanim zdążą zsiąść z siodeł.",
                "The grain strips, the approach to the Nobleman's Estate, and quiet over Mosiężysko. If strange riders skirt Lake Tchliczysko, my horse reaches the gate before they can even dismount.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Dlaczego zwalniasz konia przy Mosiężysku?",
                "Why do you slow your horse near Mosiężysko?",
            ),
            reply: LocalizedText::new(
                "Z szacunku dla przodków. Na tych kamiennych brukach spoczywają prochy naszych wojów i starszyzny — nawet najlepszy zwiadowca nie galopuje po świętym miejscu.",
                "Out of respect for the ancestors. Our warriors' and elders' ashes rest across those stone settings — even a scout in a hurry never gallops over sacred ground.",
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
        "Przejechałem właśnie od bramy południowo-wschodniej przez osadę nad oczkiem wodnym aż pod wał na przesmyku Czajewszczyzna. Spokój — tylko kaczki robią zamieszanie!",
        "Just rode from the Southeast Gate past the kettle-pond homesteads all the way to the frontier wall at Site 12. All quiet — unless you count some very loud ducks!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Po co wam osobny wał aż na stanowisku 12?",
                "Why build a whole separate rampart way out at Site 12?",
            ),
            reply: LocalizedText::new(
                "Spójrz na mapę: jezioro Szurpiły z południa, Jegłówek z północy, a między nimi wąski przesmyk lądu. Jeden kamienno-ziemny wał z bramą zamyka całą wschodnią drogę jak korek w dzbanie!",
                "Check the map: Lake Szurpiły to the south, Lake Jegłówek to the north, and one narrow land neck in between. A single stone-and-earth barrier with a gate plugs the entire eastern approach like a cork in a jug!",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Jak żyje się ludziom w osadzie wschodniej?",
                "What's life like in the Eastern Pond Settlement?",
            ),
            reply: LocalizedText::new(
                "Wygodnie! Mają własne polodowcowe oczko wodne dla bydła, blisko na pola jęczmienia i żyta, a w razie alarmu pięć minut drogi pod ochronę dolnej bramy grodu.",
                "Cozy! They have their own glacial kettle pond for livestock, barley and rye strips right next door, and a five-minute dash to the Lower Southeast Gate if the watchtower horn blows.",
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
        "Cii! Przed chwilą miałem na haku szczupaka taaakiego długiego — prawie jak dłubanka! No dobra, może jak pół dłubanki... ale uciekł, bo ktoś głośno tupał po pomoście!",
        "Shhh! Just had a pike THIS big on my line — nearly as long as a dugout canoe! Alright, maybe half a canoe... and it bolted because somebody stomped onto the pier!",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Czym jeszcze łowicie ryby poza wędką?",
                "Do you fish mostly with rods, or with nets too?",
            ),
            reply: LocalizedText::new(
                "Wielkimi konopnymi sieciami! Na dole wiążemy otoczaki polodowcowe jako ciężarki, a po połowie suszymy sieci na drewnianych kozłach i wędzimy okonie oraz szczupaki na kamiennych paleniskach.",
                "Big woven hemp drag-nets! We tie smooth glacial pebbles along the bottom as sinkers, dry the nets on wooden A-frames onshore, and smoke pike and perch over stone-ringed hearths.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Co to za zalesiony półwysep tam w wodzie?",
                "What's that wooded peninsula jutting into the lake?",
            ),
            reply: LocalizedText::new(
                "Pustelnia! Łączy go z lądem drewniana grobla na palach. Ciche miejsce między drzewami i wodą — idealne na schronienie, obserwację jeziora i zadumę w świętym gaju.",
                "Pustelnia! A timber-piling causeway links it to the mainland. Quiet trees surrounded by water — good for watching the lake approaches, taking shelter, or respecting the old lakeside grove.",
            ),
        },
    ],
    is_chief: false,
};

const CORE_GEDIMINAS: DialogueScript = DialogueScript {
    speaker_title: LocalizedText::new("Gediminas z Kluczyska", "Gediminas of Kluczysko"),
    greeting: LocalizedText::new(
        "Jezioro Szurpiły jest dla tych, co lubią tłumy. Tutaj nad Kluczyskiem woda jest głęboka, ciemna i trzy metry wyżej — dlatego ryby są tu bardziej tajemnicze, a przynajmniej tak mówię, gdy nic nie bierze.",
        "Lake Szurpiły is for folks who like crowds. Here on Kluczysko the water is deep, dark, and three meters higher — makes the fish moodier, or at least that's my excuse when nothing bites.",
    ),
    choices: [
        DialogueChoice {
            prompt: LocalizedText::new(
                "Naprawdę Kluczysko leży trzy metry wyżej niż Szurpiły?",
                "Is Lake Kluczysko really three meters higher than Lake Szurpiły?",
            ),
            reply: LocalizedText::new(
                "Dokładnie trzy metry i kawałek! To polodowcowe jezioro wytopiskowe — właśnie ta różnica poziomów pozwala wodzie spływać przekopem pod mostem w stronę jeziora Szurpiły.",
                "Three meters and a handspan! It's a glacial kettle lake — that exact height difference is why water flows down through the carved defensive canal beneath the bridge toward Lake Szurpiły.",
            ),
        },
        DialogueChoice {
            prompt: LocalizedText::new(
                "Sam wydrążyłeś te łodzie przy pomoście?",
                "Did you carve those canoes tied to the jetty?",
            ),
            reply: LocalizedText::new(
                "Dłubanki z jednego dębowego pnia! Wypala się środek żarem i wybiera ciosłem. Pływa lekko jak kaczka — tylko nie wstawaj w niej nagle, jeśli nie chcesz sprawdzić, jak zimne jest dno!",
                "Hollowed from a single oak trunk! We char the core with embers and adze it smooth. Glides like a duck — just don't stand up suddenly unless you fancy testing how cold the kettle bottom is!",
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
            "Z tej galerii na wale skrzyniowym widać cztery jeziora naraz — widok lepszy niż u niejednego księcia, tylko wiatr podwiewa pod płaszcz!",
            "Four glacial lakes in one sweep from this box-timber fighting gallery — best view in Yotvingia, though the wind bites right through a wool cloak!",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Jak zbudowaliście te wały skrzyniowe?",
                    "How did you build these box-timber ramparts?",
                ),
                reply: LocalizedText::new(
                    "Dębowe izby z belek na zrąb, nabite do pełna gliną i polodowcowymi głazami, a na górze kryta gontem galeria dla obrońców. Żaden taran łatwo tego nie ruszy!",
                    "Notched oak timber cribs packed solid with clay and glacial boulders, crowned with a shingled fighting gallery. No battering ram shakes that easily!",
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
                    "Gdy wróg jakimś cudem sforsuje dolny wał, wpada w stromą pułapkę pod ostrzałem z górnego grodu. Nawet kruk musi tu dobrze planować lądowanie!",
                    "If an enemy somehow breaches the lower wall, they're trapped on a steep slope under javelins from the upper citadel. Even a crow plans its landing carefully here!",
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
            "Mam tu stos suchej smolnej sosny na ogień sygnałowy. Zasada jest prosta: jak widzisz obcych jeźdźców — podpalasz. Jak przypadkiem podpalisz przez wronę — sprzątasz majdan przez miesiąc!",
            "Dry resinous pine stacked and ready for the signal beacon. Simple rule: spot enemy riders, light the fire. Light it by mistake over a flock of crows, sweep the citadel yard for a month!",
        ),
        choices: [
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Jak daleko widać dym z tej wieży?",
                    "How far can folk see smoke from this tower?",
                ),
                reply: LocalizedText::new(
                    "W pogodny dzień aż za jezioro Jegłówek i wschodni wał! W parę chwil każda wieś w okolicy wie, żeby pędzić stada za palisadę.",
                    "On a clear day all the way past Lake Jegłówek and the eastern frontier wall! In moments every nearby homestead knows to drive the herds inside the palisade.",
                ),
            },
            DialogueChoice {
                prompt: LocalizedText::new(
                    "Nie kołysze się ta wieża na wietrze?",
                    "Doesn't this tower sway in the wind?",
                ),
                reply: LocalizedText::new(
                    "Dębowe słupy wkopane głęboko w wzgórze trzymają jak korzenie starego dębu — choć na pierwszym dyżurze i tak trzymałem się poręczy obiema rękami!",
                    "Oak posts driven deep into the hill hold like old oak roots — though on my very first watch I still gripped the rail with both hands!",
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
            "Objazd zewnętrzny to najlepsza służba: zero kłótni na targu, świeże powietrze z puszczy i nikt nie każe nosić worków ze zbożem. Tylko koń zawsze chce skręcić w owies!",
            "Outer cavalry patrol is the finest duty in Szurpiły: no market haggling, fresh pine air, and nobody asks you to haul grain sacks. If only my horse didn't keep steering into the oat fields!",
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
                    "Wiązkę lekkich oszczepów, włócznię i tarczę. Liczy się szybkość — uderzyć i zniknąć w lesie zanim ciężki przeciwnik zawróci.",
                    "A bundle of light javelins, spear, and round shield. Speed wins — strike fast and melt into the woods before heavy foes can wheel around.",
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
                    "Jak pleść kosze, pilnować gęsi, rozpoznawać grzyby w puszczy i strugać drewniane łódki. A starsi chłopcy ćwiczą już rzuty patykiem jak oszczepem!",
                    "How to weave baskets, mind the geese, spot forest mushrooms, and whittle toy boats. The older kids already practice throwing sticks like javelins!",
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
            "Karmię kury i noszę glinę garncarzowi, a potem lecimy patrzeć, jak rybacy ciągną sieci. Dorosłym ciągle się spieszy!",
            "Feeding chickens and fetching clay for the potter now, then we're running down to watch the fishermen haul nets. Grown-ups always look so serious!",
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
                    "Widziałeś kiedyś samego kunigasa Šjurpę?",
                    "Have you ever seen Chief Šjurpa up close?",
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
        "Sieci mokre, dłubanka kołysze, a wędzarnia już pachnie okoniem! Nasze cztery jeziora wyżywią całą osadę, choćby zima trzymała do kwietnia.",
        "Nets dripping, dugout rocking, and the smokehouse already smells of perch! Our four lakes keep the whole settlement fed even if winter clings into April.",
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
                    "Sosnowe bale na zrąb uszczelnione mchem i gliną, na niskiej kamiennej podwalinie, a dach ze strzechy przyciskany skrzyżowanymi koźlinami przed wiatrem.",
                    "Notched pine logs chinked with moss and clay on a low fieldstone sill, topped with thick reed thatch pinned down by crossed wind-poles.",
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
                    "Wykarczowaliśmy słoneczne zbocza wokół obu osad. Ziemia polodowcowa ma sporo kamieni, ale z tych kamieni stawiamy potem podwaliny i wały!",
                    "We cleared the sunny slopes around both settlements. Glacial soil is full of stones, sure — so we just stack those stones into house sills and ramparts!",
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
