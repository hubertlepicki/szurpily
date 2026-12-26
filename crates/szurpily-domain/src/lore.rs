use crate::i18n::{Language, ZoneId};

/// Archaeologically grounded historical summary and primary-source citation for a 1270 AD zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneLore {
    pub zone: ZoneId,
    pub summary_pl: &'static str,
    pub summary_en: &'static str,
    pub source_pl: &'static str,
    pub source_en: &'static str,
}

impl ZoneLore {
    pub const fn summary(self, lang: Language) -> &'static str {
        match lang {
            Language::Pl => self.summary_pl,
            Language::En => self.summary_en,
        }
    }

    pub const fn source(self, lang: Language) -> &'static str {
        match lang {
            Language::Pl => self.source_pl,
            Language::En => self.source_en,
        }
    }
}

pub const fn zone_lore(zone: ZoneId) -> ZoneLore {
    match zone {
        ZoneId::UpperCitadel => ZoneLore {
            zone,
            summary_pl: "Owalny majdan o obwodzie ok. 200 m na szczycie Góry Zamkowej (230,9 m n.p.m.), zwieńczony wałem drewniano-ziemnym konstrukcji skrzyniowej i asymetryczną bramą północno-wschodnią z wyższą wieżą. Ok. 1270 r. stanowił cytadelę jaćwieskiej włości z dworem drużyny, halą biesiadną i wieżą strażniczą.",
            summary_en: "An oval upper summit (~200 m perimeter, 230.9 m a.s.l.) crowned by box-timber earthen ramparts and an asymmetric northeast bastion gate with a taller northern tower. Around 1270 AD it served as the fortified citadel of the Yotvingian district, housing retinue halls and a central watchtower.",
            source_pl: "Źródła: M. Engel, Jaćwieskie ośrodki grodowe (2020), ryc. s. 171; LiDAR GUGiK.",
            source_en: "Sources: M. Engel, Jaćwieskie ośrodki grodowe (2020), pl. p. 171; GUGiK 1m LiDAR.",
        },
        ZoneId::LowerBailey => ZoneLore {
            zone,
            summary_pl: "Dolny pierścień obronny otaczający zbocze Góry Zamkowej wałem skrzyniowo-kamiennym z krytą galerią bojową i brukowaną kamieniami drogą obrońców (szer. ok. 3,5 m). Dostępu broniły potężne wieże bramne: południowa od strony przekopu i południowo-wschodnia ku osadzie na stan. 3b.",
            summary_en: "A mid-slope ring of timber-crib and fieldstone ramparts topped by a covered fighting gallery, backed by a 3.5 m stone-paved defender's road. Monumental timber gatehouses guarded the southern canal bridge approach and the southeastern road to the Site 3b settlement.",
            source_pl: "Źródła: M. Engel (2020), ryc. s. 170–171; rekonstrukcja T. Żebrowskiego i C. Sobczaka.",
            source_en: "Sources: M. Engel (2020), pl. pp. 170–171; T. Żebrowski & C. Sobczak reconstruction.",
        },
        ZoneId::DefensiveCanalBridge => ZoneLore {
            zone,
            summary_pl: "Sztucznie przekopany rów łączący wody jezior Kluczysko i Szurpiły, który w XIII wieku odciął Górę Zamkową od lądu i zamienił ją w warowną wyspę. Jedyny wjazd od południa prowadził ok. 38-metrowym dębowym mostem na palach wprost pod ostrzał obrońców bramy dolnej.",
            summary_en: "An artificially dug water-filled trench linking Lakes Kluczysko and Szurpiły, cutting Castle Hill off from the southern mainland as a fortified island. The sole southern approach crossed a 38 m oak trestle bridge directly beneath the Lower South Gatehouse.",
            source_pl: "Źródła: M. Engel (2020), ryc. s. 162 i 173; model NMT 1 m GUGiK.",
            source_en: "Sources: M. Engel (2020), pl. pp. 162, 173; GUGiK 1m LiDAR DTM.",
        },
        ZoneId::MarketCraftQuarter => ZoneLore {
            zone,
            summary_pl: "Plac handlowy i zaplecze rzemieślnicze (stan. 4) przy wjeździe na most grodowy, osłonięte od jeziora ziemno-drewnianą palisadą. Działały tu kuźnie kujące groty włóczni i oporządzenie końskie, piece garncarskie oraz kramy, gdzie za ważone srebro siekane wymieniano futra, wosk pszczeli, bursztyn i sól.",
            summary_en: "The bustling trade square and artisan quarter (Site 4) before the hillfort bridge, shielded on the lakeside by an earth-bank palisade. Smiths forged spearheads and horse tack alongside pottery kilns and stalls bartering furs, beeswax, Baltic amber, salt, and weighed hack-silver.",
            source_pl: "Źródła: M. Engel (2020), stan. 4; Kronika halicko-wołyńska; Piotr z Dusburga.",
            source_en: "Sources: M. Engel (2020), Site 4; Galician-Volhynian Chronicle; Peter of Dusburg.",
        },
        ZoneId::NobleEstate => ZoneLore {
            zone,
            summary_pl: "Rozległa, ogrodzona częstokołem zagroda jaćwieskiego możnego (starszego włości) na zachód od targowiska. Obejmowała większy dom halowy, spichlerz na zboże, stajnie dla wierzchowców oraz dziedziniec gospodarczy, gdzie odbywały się narady przed wyprawami.",
            summary_en: "A larger palisade-fenced compound of a Yotvingian noble elder west of the market square. It housed a grander timber hall, grain granary, horse stables, and a spacious yard serving as a focal point for district stores and pre-raid assemblies.",
            source_pl: "Źródła: M. Engel (2020); wizualizacja T. Żebrowskiego i C. Sobczaka.",
            source_en: "Sources: M. Engel (2020); T. Żebrowski & C. Sobczak visualization.",
        },
        ZoneId::LowerSettlement => ZoneLore {
            zone,
            summary_pl: "Rozległe podgrodzie (stan. 4) z rzędami zrębowych chat o wymiarach ok. 7 × 6 m na kamiennych podwalinach, krytych stromą strzechą z koźlinami. Zagrody z budynkami gospodarczymi i bydłem łączyły drewniane pomosty moszczone dranicami, prowadzące ku targowisku i mostowi.",
            summary_en: "An extensive southern settlement (Site 4) of ~7 × 6 m notched-log dwellings on fieldstone plinths with steep thatched roofs secured by crossed ridge poles. Plank boardwalks linked fenced livestock yards, barns, and grain stores toward the market and hillfort bridge.",
            source_pl: "Źródła: M. Engel (2020), stan. 4; T. Żebrowski i C. Sobczak (rekonstrukcja podgrodzia).",
            source_en: "Sources: M. Engel (2020), Site 4; T. Żebrowski & C. Sobczak (lower settlement plate).",
        },
        ZoneId::EasternPondSettlement => ZoneLore {
            zone,
            summary_pl: "Wielozagrodowa osada wschodnia (stan. 3b) skupiona wokół naturalnego oczka polodowcowego pełniącego funkcję zbiornika wodnego dla ludzi i bydła. Bezpośrednia droga łączyła ją z południowo-wschodnią bramą grodu oraz polami uprawnymi za wałem wschodnim.",
            summary_en: "A multi-homestead eastern settlement (Site 3b) clustered around a natural glacial kettle pond supplying fresh water for households and livestock. A direct track connected its homesteads to the hillfort's southeastern gate and outer barley and rye fields.",
            source_pl: "Źródła: M. Engel (2020), stan. 3b; NMT LiDAR GUGiK.",
            source_en: "Sources: M. Engel (2020), Site 3b; GUGiK 1m LiDAR DTM.",
        },
        ZoneId::EasternFrontierRampart => ZoneLore {
            zone,
            summary_pl: "Liniowy wał kamienno-ziemny z bramą na przesmyku Czajewszczyzna (stan. 12), spinający brzegi jezior Szurpiły i Jegłówek. Zamykał naturalny korytarz lądowy od wschodu, tworząc zewnętrzną rubież obronną całego zespołu osadniczego Szurpił.",
            summary_en: "A linear stone-and-earth barrier with a fortified gate (Czajewszczyzna, Site 12) sealing the narrow land isthmus between Lakes Szurpiły and Jegłówek. It blocked eastern approaches as the outer defensive line of the entire Szurpiły settlement complex.",
            source_pl: "Źródła: M. Engel (2020), stan. 12; NMT LiDAR GUGiK.",
            source_en: "Sources: M. Engel (2020), Site 12; GUGiK 1m LiDAR DTM.",
        },
        ZoneId::MosiezyskoCremationGround => ZoneLore {
            zone,
            summary_pl: "Przedchrześcijańskie cmentarzysko ciałopalne na stan. 8a (Mosiężysko), zwane «cmentarzyskiem bez grobów». Jaćwingowie rozsypywali tu spalone szczątki wraz z celowo pogiętymi lub połamanymi ozdobami z brązu i żelaznym uzbrojeniem wśród kamiennych bruków.",
            summary_en: "A pre-Christian Yotvingian cremation ground at Site 8a (Mosiężysko), known archaeologically as a 'cemetery without graves'. Cremated remains and intentionally bent or cut bronze ornaments and iron weapons were scattered across stone settings.",
            source_pl: "Źródła: M. Engel (stan. 8a); badania archeologiczne Mosiężyska (2026).",
            source_en: "Sources: M. Engel (Site 8a); Mosiężysko archaeological excavations (2026).",
        },
        ZoneId::PustelniaPeninsula => ZoneLore {
            zone,
            summary_pl: "Zalesiony półwysep wcinający się w wody jeziora Szurpiły, połączony z lądem drewnianą groblą na palach. W krajobrazie średniowiecznej włości wiązany jest z miejscem schronienia, obserwacji szlaku wodnego oraz tradycyjnymi jaćwieskimi gajami nadwodnymi.",
            summary_en: "A wooded peninsula projecting into Lake Szurpiły and linked to the mainland by a timber-piling causeway. Within the medieval landscape it served both as a sheltered lakeside vantage point and a secluded grove tied to Yotvingian nature veneration.",
            source_pl: "Źródła: M. Engel (2020); Piotr z Dusburga, Chronicon terrae Prussiae (1326).",
            source_en: "Sources: M. Engel (2020); Peter of Dusburg, Chronicon terrae Prussiae (1326).",
        },
        ZoneId::LakeSzurpily => ZoneLore {
            zone,
            summary_pl: "Rozległe polodowcowe jezioro rynnowe (lustro wody 183,34 m n.p.m.), stanowiące południowo-wschodnią barierę obronną grodu i główne łowisko mieszkańców. Z drewnianych pomostów i łodzi dłubanek poławiano ryby, a zimą zamarzniętą taflę zabezpieczano ostrokołami.",
            summary_en: "A broad glacial ribbon lake (183.34 m a.s.l.) forming the main southeastern natural barrier and rich fishery of the complex. Fishermen worked wooden piers and oak dugout canoes along its shores, while winter ice approaches were staked against raids.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020); Kronika halicko-wołyńska.",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020); Galician-Volhynian Chronicle.",
        },
        ZoneId::LakeJeglowek => ZoneLore {
            zone,
            summary_pl: "Północne jezioro rynnowe (185,28 m n.p.m.) domykające system wodny wokół Góry Zamkowej. Położona na nim niewielka wyspa z drewnianą strażnicą pozwalała kontrolować północne przedpole oraz przesmyk przy wale na stanowisku 12.",
            summary_en: "The northern glacial lake (185.28 m a.s.l.) completing the defensive water ring around Castle Hill. A small island watchtower enabled lookouts to monitor northern approaches and the fortified isthmus of Site 12.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020).",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020).",
        },
        ZoneId::LakeKluczysko => ZoneLore {
            zone,
            summary_pl: "Głębokie, ciemne jezioro wytopiskowe (186,65 m n.p.m.) po zachodniej stronie targowiska, połączone w XIII w. przekopem z jeziorem Szurpiły. Przy jego wschodnim brzegu działała przystań łodzi dłubanek i suszarnie sieci obsługujące podgrodzie.",
            summary_en: "A deep, dark glacial kettle lake (186.65 m a.s.l.) west of the market square, joined in the 13th century to Lake Szurpiły via the defensive canal. Its eastern bank hosted a dugout-canoe jetty and fishing-net racks serving the lower settlement.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020), ryc. s. 162.",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020), pl. p. 162.",
        },
        ZoneId::LakeTchliczysko => ZoneLore {
            zone,
            summary_pl: "Niewielkie śródleśne jezioro polodowcowe (186,70 m n.p.m.) na północnym zachodzie zespołu osadniczego. Otoczone podmokłymi brzegami i lasem mieszanym utrudniało obejście kompleksu szurpilskiego od strony zachodniej.",
            summary_en: "A small woodland glacial lake (186.70 m a.s.l.) on the northwestern edge of the Szurpiły complex. Its boggy margins and dense mixed forest hampered any flanking movement around the hillfort from the west.",
            source_pl: "Źródła: NMT LiDAR GUGiK; M. Engel (2020).",
            source_en: "Sources: GUGiK 1m LiDAR; M. Engel (2020).",
        },
        ZoneId::WoodlandFarmland => ZoneLore {
            zone,
            summary_pl: "Mozaika polodowcowych wzgórz Suwalszczyzny: wykarczowane poletka jęczmienia, żyta, pszenicy i owsa przeplatają się z puszczą sosnowo-świerkowo-dębową. Las dostarczał budulca na wały i chaty, barci z miodem i woskiem oraz skór bobrów i kun.",
            summary_en: "A glacial moraine landscape where cleared plots of barley, rye, wheat, and oats border primeval pine, spruce, and oak woodland. The forest yielded building timber, honey and beeswax from woodland hives, and prized beaver and marten pelts.",
            source_pl: "Źródła: M. Engel (2020); Kronika halicko-wołyńska; NMT LiDAR GUGiK.",
            source_en: "Sources: M. Engel (2020); Galician-Volhynian Chronicle; GUGiK 1m LiDAR.",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zone_has_source_cited_bilingual_historical_description() {
        let valid_citations = [
            "Engel",
            "LiDAR",
            "GUGiK",
            "Żebrowski",
            "Sobczak",
            "Dusburg",
            "Kronika",
            "Chronicle",
            "Mosiężysk",
        ];
        for &zone in ZoneId::ALL {
            let lore = zone_lore(zone);
            assert_eq!(lore.zone, zone);
            let pl = lore.summary(Language::Pl);
            let en = lore.summary(Language::En);
            let src_pl = lore.source(Language::Pl);
            let src_en = lore.source(Language::En);

            assert!(
                pl.len() >= 80,
                "PL historical summary for {zone:?} too short ({} bytes)",
                pl.len()
            );
            assert!(
                en.len() >= 80,
                "EN historical summary for {zone:?} too short ({} bytes)",
                en.len()
            );
            assert!(
                valid_citations.iter().any(|c| src_pl.contains(c)),
                "PL source for {zone:?} must cite an authoritative archaeological/historical source: '{src_pl}'"
            );
            assert!(
                valid_citations.iter().any(|c| src_en.contains(c)),
                "EN source for {zone:?} must cite an authoritative archaeological/historical source: '{src_en}'"
            );
            for hybrid in ["Targowisko", "Góra Zamkowa", "Majdan", "Zagroda", "Przekop", "Podgrodzie"] {
                assert!(
                    !en.contains(hybrid),
                    "EN summary for {zone:?} should use natural English instead of '{hybrid}'"
                );
            }
        }
    }
}
