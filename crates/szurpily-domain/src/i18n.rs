/// Active interface language for Szurpiły 1270 AD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    Pl,
    En,
}

impl Language {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Pl => Self::En,
            Self::En => Self::Pl,
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::Pl => "PL",
            Self::En => "EN",
        }
    }

    pub const fn html_lang(self) -> &'static str {
        match self {
            Self::Pl => "pl",
            Self::En => "en",
        }
    }

    pub fn parse_code(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "pl" | "polish" | "polski" => Some(Self::Pl),
            "en" | "english" | "angielski" => Some(Self::En),
            _ => None,
        }
    }

    /// Maps a BCP-47 browser locale tag (e.g. `pl`, `pl-PL`, `en-US`, `de-DE`) to `Pl` if its
    /// primary language subtag is Polish (`pl`), or `En` for all other locales.
    pub fn from_browser_locale(locale: &str) -> Self {
        let primary = locale
            .trim()
            .split(['-', '_'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if primary == "pl" {
            Self::Pl
        } else {
            Self::En
        }
    }

    /// Parses an optional `?lang=pl` / `?lang=en` URL query parameter override (matching JS `URLSearchParams.get("lang")`).
    pub fn from_query_string(query: &str) -> Option<Self> {
        let trimmed = query.trim().trim_start_matches('?');
        for pair in trimmed.split('&') {
            let Some((key, val)) = pair.split_once('=') else {
                continue;
            };
            if key == "lang" {
                let primary = val.trim().split(['-', '_']).next().unwrap_or("");
                return match primary.to_ascii_lowercase().as_str() {
                    "pl" => Some(Self::Pl),
                    "en" => Some(Self::En),
                    _ => None,
                };
            }
        }
        None
    }

    /// Resolves initial web language: explicit `?lang=` query parameter takes precedence over
    /// primary `navigator.language`, defaulting to English when unknown or absent.
    pub fn resolve_web(query: &str, primary_locale: Option<&str>) -> Self {
        Self::from_query_string(query)
            .unwrap_or_else(|| primary_locale.map(Self::from_browser_locale).unwrap_or(Self::En))
    }
}

/// Canonical historical zones and glacial lakes across the 1270 AD Szurpiły complex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZoneId {
    UpperCitadel,
    LowerBailey,
    DefensiveCanalBridge,
    MarketCraftQuarter,
    NobleEstate,
    LowerSettlement,
    EasternPondSettlement,
    EasternFrontierRampart,
    MosiezyskoCremationGround,
    PustelniaPeninsula,
    LakeSzurpily,
    LakeJeglowek,
    LakeKluczysko,
    LakeTchliczysko,
    WoodlandFarmland,
}

impl ZoneId {
    pub const ALL: &'static [Self] = &[
        Self::UpperCitadel,
        Self::LowerBailey,
        Self::DefensiveCanalBridge,
        Self::MarketCraftQuarter,
        Self::NobleEstate,
        Self::LowerSettlement,
        Self::EasternPondSettlement,
        Self::EasternFrontierRampart,
        Self::MosiezyskoCremationGround,
        Self::PustelniaPeninsula,
        Self::LakeSzurpily,
        Self::LakeJeglowek,
        Self::LakeKluczysko,
        Self::LakeTchliczysko,
        Self::WoodlandFarmland,
    ];

    /// Localized title using authentic Polish toponyms in PL and natural English translations in EN.
    pub const fn title(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::UpperCitadel, Language::Pl) => "Góra Zamkowa — Majdan (gród górny)",
            (Self::UpperCitadel, Language::En) => "Castle Hill — Upper Citadel",

            (Self::LowerBailey, Language::Pl) => "Góra Zamkowa — Podzamcze i wały dolne",
            (Self::LowerBailey, Language::En) => "Castle Hill — Lower Bailey & Ramparts",

            (Self::DefensiveCanalBridge, Language::Pl) => "Przekop i most dębowy",
            (Self::DefensiveCanalBridge, Language::En) => "Defensive Canal & Oak Trestle Bridge",

            (Self::MarketCraftQuarter, Language::Pl) => "Targowisko i dzielnica rzemieślnicza",
            (Self::MarketCraftQuarter, Language::En) => "Market Square & Craft Quarter",

            (Self::NobleEstate, Language::Pl) => "Zagroda możnego",
            (Self::NobleEstate, Language::En) => "Nobleman's Estate",

            (Self::LowerSettlement, Language::Pl) => "Podgrodzie",
            (Self::LowerSettlement, Language::En) => "Lower Settlement",

            (Self::EasternPondSettlement, Language::Pl) => "Osada wschodnia (stan. 3b)",
            (Self::EasternPondSettlement, Language::En) => "Eastern Pond Settlement (Site 3b)",

            (Self::EasternFrontierRampart, Language::Pl) => "Wał wschodni — Czajewszczyzna (stan. 12)",
            (Self::EasternFrontierRampart, Language::En) => "Eastern Frontier Rampart (Site 12)",

            (Self::MosiezyskoCremationGround, Language::Pl) => "Cmentarzysko ciałopalne Mosiężysko (stan. 8a)",
            (Self::MosiezyskoCremationGround, Language::En) => "Mosiężysko Cremation Ground (Site 8a)",

            (Self::PustelniaPeninsula, Language::Pl) => "Półwysep Pustelnia",
            (Self::PustelniaPeninsula, Language::En) => "Pustelnia Peninsula",

            (Self::LakeSzurpily, Language::Pl) => "Jezioro Szurpiły",
            (Self::LakeSzurpily, Language::En) => "Lake Szurpiły",

            (Self::LakeJeglowek, Language::Pl) => "Jezioro Jegłówek",
            (Self::LakeJeglowek, Language::En) => "Lake Jegłówek",

            (Self::LakeKluczysko, Language::Pl) => "Jezioro Kluczysko",
            (Self::LakeKluczysko, Language::En) => "Lake Kluczysko",

            (Self::LakeTchliczysko, Language::Pl) => "Jezioro Tchliczysko",
            (Self::LakeTchliczysko, Language::En) => "Lake Tchliczysko",

            (Self::WoodlandFarmland, Language::Pl) => "Puszcza jaćwieska i pola uprawne",
            (Self::WoodlandFarmland, Language::En) => "Yotvingian Woodland & Farmland",
        }
    }

    /// Short compact label suited for minimap POI pins.
    pub const fn short_label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::UpperCitadel, Language::Pl) => "Gród",
            (Self::UpperCitadel, Language::En) => "Citadel",
            (Self::LowerBailey, Language::Pl) => "Wały",
            (Self::LowerBailey, Language::En) => "Bailey",
            (Self::DefensiveCanalBridge, Language::Pl) => "Most",
            (Self::DefensiveCanalBridge, Language::En) => "Bridge",
            (Self::MarketCraftQuarter, Language::Pl) => "Targ",
            (Self::MarketCraftQuarter, Language::En) => "Market",
            (Self::NobleEstate, Language::Pl) => "Zagroda",
            (Self::NobleEstate, Language::En) => "Estate",
            (Self::LowerSettlement, Language::Pl) => "Podgrodzie",
            (Self::LowerSettlement, Language::En) => "Village",
            (Self::EasternPondSettlement, Language::Pl) => "Stan. 3b",
            (Self::EasternPondSettlement, Language::En) => "Site 3b",
            (Self::EasternFrontierRampart, Language::Pl) => "Wał 12",
            (Self::EasternFrontierRampart, Language::En) => "Site 12",
            (Self::MosiezyskoCremationGround, Language::Pl) => "Mosiężysko",
            (Self::MosiezyskoCremationGround, Language::En) => "Site 8a",
            (Self::PustelniaPeninsula, Language::Pl) => "Pustelnia",
            (Self::PustelniaPeninsula, Language::En) => "Pustelnia",
            (Self::LakeSzurpily, Language::Pl) => "J. Szurpiły",
            (Self::LakeSzurpily, Language::En) => "L. Szurpiły",
            (Self::LakeJeglowek, Language::Pl) => "J. Jegłówek",
            (Self::LakeJeglowek, Language::En) => "L. Jegłówek",
            (Self::LakeKluczysko, Language::Pl) => "J. Kluczysko",
            (Self::LakeKluczysko, Language::En) => "L. Kluczysko",
            (Self::LakeTchliczysko, Language::Pl) => "J. Tchliczysko",
            (Self::LakeTchliczysko, Language::En) => "L. Tchliczysko",
            (Self::WoodlandFarmland, Language::Pl) => "Puszcza",
            (Self::WoodlandFarmland, Language::En) => "Woodland",
        }
    }
}

/// Static HUD UI copy for the selected [`Language`].
#[derive(Debug, Clone, Copy)]
pub struct UiStrings {
    pub window_title: &'static str,
    pub page_title: &'static str,
    pub app_title: &'static str,
    pub mode_label: &'static str,
    pub mode_walk: &'static str,
    pub mode_water: &'static str,
    pub mode_fly: &'static str,
    pub controls_legend: &'static str,
    pub btn_jump: &'static str,
    pub btn_ascend: &'static str,
    pub btn_descend: &'static str,
    pub btn_fly: &'static str,
    pub btn_walk: &'static str,
    pub lang_badge: &'static str,
    pub north_letter: &'static str,
    pub info_toggle_hide: &'static str,
    pub info_toggle_show: &'static str,
    pub map_title: &'static str,
    pub map_toggle_hide: &'static str,
    pub map_toggle_show: &'static str,
    pub talk_prompt_prefix: &'static str,
    pub pickup_prompt_prefix: &'static str,
    pub btn_talk: &'static str,
    pub btn_pickup: &'static str,
    pub dialogue_close: &'static str,
    pub chief_badge: &'static str,
    pub quest_title: &'static str,
    pub quest_toggle_hide: &'static str,
    pub quest_toggle_show: &'static str,
    pub companion_badge: &'static str,
}

pub const fn ui_strings(lang: Language) -> UiStrings {
    match lang {
        Language::Pl => UiStrings {
            window_title: "Szurpiły · 1270 r.",
            page_title: "Edukacyjna rekonstrukcja osady Jaćwingów w Szurpiłach (ok. 1270 r.)",
            app_title: "SZURPIŁY · 1270 r.",
            mode_label: "Tryb",
            mode_walk: "Chód",
            mode_water: "Pływanie",
            mode_fly: "Swobodny lot",
            controls_legend: "Kliknij widok: mysz · Esc zwalnia · W/S ruch · A/D bokiem · Strzałki obrót · Spacja skok · E rozmowa/podnieś · F lot · M mapa · I opis · J misja · L język · H HUD",
            btn_jump: "Skok",
            btn_ascend: "W górę",
            btn_descend: "W dół",
            btn_fly: "Lot",
            btn_walk: "Chód",
            lang_badge: "PL | EN",
            north_letter: "N",
            info_toggle_hide: "Ukryj [I]",
            info_toggle_show: "Opis [I]",
            map_title: "MAPA · 1270",
            map_toggle_hide: "Ukryj [M]",
            map_toggle_show: "Mapa [M]",
            talk_prompt_prefix: "[E] Porozmawiaj z:",
            pickup_prompt_prefix: "[E] Podnieś:",
            btn_talk: "Rozmawiaj",
            btn_pickup: "Podnieś",
            dialogue_close: "Do zobaczenia [Esc / E]",
            chief_badge: "KUNIGAS · WÓDZ SZURPIŁ",
            quest_title: "MISJA · MIECZ KUNIGASA ŠJURPY",
            quest_toggle_hide: "Ukryj [J]",
            quest_toggle_show: "Misja [J]",
            companion_badge: "ZŁOTA ZAPINKA · DRUŻYNNIK SZURPIŁ (+25% SZYBKOŚCI)",
        },
        Language::En => UiStrings {
            window_title: "Szurpiły · 1270 AD",
            page_title: "Educational Reconstruction of the Yotvingian Settlement in Szurpiły (c. 1270 AD)",
            app_title: "SZURPIŁY · 1270 AD",
            mode_label: "Mode",
            mode_walk: "Ground Walk",
            mode_water: "Floating on Water",
            mode_fly: "Free-Fly",
            controls_legend: "Click view for mouse look · Esc releases · W/S move · A/D strafe · Arrows turn · Space jump · E talk/pick up · F fly · M map · I info · J quest · L lang · H HUD",
            btn_jump: "Jump",
            btn_ascend: "Up",
            btn_descend: "Down",
            btn_fly: "Fly",
            btn_walk: "Walk",
            lang_badge: "EN | PL",
            north_letter: "N",
            info_toggle_hide: "Hide [I]",
            info_toggle_show: "Info [I]",
            map_title: "MAP · 1270",
            map_toggle_hide: "Hide [M]",
            map_toggle_show: "Map [M]",
            talk_prompt_prefix: "[E] Talk to:",
            pickup_prompt_prefix: "[E] Pick up:",
            btn_talk: "Talk",
            btn_pickup: "Pick up",
            dialogue_close: "Farewell [Esc / E]",
            chief_badge: "KUNIGAS · CHIEF OF SZURPIŁY",
            quest_title: "QUEST · THE SWORD OF KUNIGAS ŠJURPA",
            quest_toggle_hide: "Hide [J]",
            quest_toggle_show: "Quest [J]",
            companion_badge: "GOLD BROOCH · SWORN COMPANION OF SZURPIŁY (+25% SPEED)",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zone_has_non_empty_polish_and_natural_english_titles() {
        let forbidden_en_hybrids = [
            "Targowisko",
            "Góra Zamkowa",
            "Majdan",
            "Zagroda",
            "Przekop",
            "Podgrodzie",
        ];

        for &zone in ZoneId::ALL {
            let pl = zone.title(Language::Pl);
            let en = zone.title(Language::En);
            let short_pl = zone.short_label(Language::Pl);
            let short_en = zone.short_label(Language::En);
            assert!(!pl.is_empty(), "missing PL title for {zone:?}");
            assert!(!en.is_empty(), "missing EN title for {zone:?}");
            assert!(!short_pl.is_empty());
            assert!(!short_en.is_empty());

            for hybrid in forbidden_en_hybrids {
                assert!(
                    !en.contains(hybrid),
                    "English title '{en}' for {zone:?} must translate '{hybrid}' into natural English"
                );
                assert!(
                    !short_en.contains(hybrid),
                    "English short label '{short_en}' for {zone:?} must translate '{hybrid}'"
                );
            }
        }
    }

    #[test]
    fn language_toggle_and_parsing_round_trip() {
        assert_eq!(Language::default(), Language::Pl);
        assert_eq!(Language::Pl.code(), "PL");
        assert_eq!(Language::En.code(), "EN");
        assert_eq!(Language::Pl.toggled(), Language::En);
        assert_eq!(Language::En.toggled(), Language::Pl);
        assert_eq!(Language::parse_code("pl"), Some(Language::Pl));
        assert_eq!(Language::parse_code("  polski "), Some(Language::Pl));
        assert_eq!(Language::parse_code("EN"), Some(Language::En));
        assert_eq!(Language::parse_code("english"), Some(Language::En));
        assert_eq!(Language::parse_code(""), None);
        assert_eq!(Language::parse_code("de"), None);

        for lang in [Language::Pl, Language::En] {
            let s = ui_strings(lang);
            assert!(!s.window_title.is_empty());
            assert!(!s.page_title.is_empty());
            assert!(!s.app_title.is_empty());
            assert!(!s.mode_label.is_empty());
            assert!(!s.mode_walk.is_empty());
            assert!(!s.mode_water.is_empty());
            assert!(!s.mode_fly.is_empty());
            assert!(!s.controls_legend.is_empty());
            assert!(!s.btn_jump.is_empty());
            assert!(!s.btn_ascend.is_empty());
            assert!(!s.btn_descend.is_empty());
            assert!(!s.btn_fly.is_empty());
            assert!(!s.btn_walk.is_empty());
            assert!(!s.lang_badge.is_empty());
            assert!(!s.north_letter.is_empty());
            assert!(!s.info_toggle_hide.is_empty());
            assert!(!s.info_toggle_show.is_empty());
            assert!(!s.map_title.is_empty());
            assert!(!s.map_toggle_hide.is_empty());
            assert!(!s.map_toggle_show.is_empty());
        }
        assert!(ui_strings(Language::Pl).controls_legend.contains("Spacja skok"));
        assert!(ui_strings(Language::Pl).controls_legend.contains("A/D bokiem"));
        assert!(ui_strings(Language::En).controls_legend.contains("A/D strafe"));
        assert!(ui_strings(Language::En).controls_legend.contains("Esc releases"));
        assert!(ui_strings(Language::Pl).controls_legend.contains("Esc zwalnia"));
        assert_eq!(ui_strings(Language::Pl).btn_jump, "Skok");
        assert_eq!(ui_strings(Language::En).btn_jump, "Jump");
        assert_eq!(ui_strings(Language::Pl).btn_ascend, "W górę");
        assert_eq!(ui_strings(Language::En).btn_ascend, "Up");
        assert_eq!(ui_strings(Language::Pl).btn_descend, "W dół");
        assert_eq!(ui_strings(Language::En).btn_descend, "Down");
        assert_eq!(ui_strings(Language::Pl).mode_walk, "Chód");
        assert_eq!(ui_strings(Language::En).mode_walk, "Ground Walk");
    }

    #[test]
    fn resolves_browser_locales_and_query_overrides_accurately() {
        // Polish locales -> PL
        assert_eq!(Language::from_browser_locale("pl"), Language::Pl);
        assert_eq!(Language::from_browser_locale("PL"), Language::Pl);
        assert_eq!(Language::from_browser_locale("pl-PL"), Language::Pl);
        assert_eq!(Language::from_browser_locale("pl_PL"), Language::Pl);
        assert_eq!(Language::from_browser_locale("  PL-pl "), Language::Pl);

        // Non-Polish, empty, or lookalike prefixes -> EN
        assert_eq!(Language::from_browser_locale("en"), Language::En);
        assert_eq!(Language::from_browser_locale("en-US"), Language::En);
        assert_eq!(Language::from_browser_locale("de-DE"), Language::En);
        assert_eq!(Language::from_browser_locale("pluto"), Language::En);
        assert_eq!(Language::from_browser_locale(""), Language::En);

        // Query string overrides
        assert_eq!(Language::from_query_string("?lang=pl"), Some(Language::Pl));
        assert_eq!(Language::from_query_string("?foo=1&lang=pl-PL&bar=2"), Some(Language::Pl));
        assert_eq!(Language::from_query_string("?lang=EN"), Some(Language::En));
        assert_eq!(Language::from_query_string("?lang=en-GB"), Some(Language::En));
        assert_eq!(Language::from_query_string("?lang=de"), None);
        assert_eq!(Language::from_query_string("?language=pl"), None);
        assert_eq!(Language::from_query_string(""), None);

        // Combined web resolver: query override wins, else primary browser locale, else EN
        assert_eq!(Language::resolve_web("?lang=en", Some("pl-PL")), Language::En);
        assert_eq!(Language::resolve_web("?lang=pl", Some("en-US")), Language::Pl);
        assert_eq!(Language::resolve_web("", Some("pl-PL")), Language::Pl);
        assert_eq!(Language::resolve_web("", Some("en-US")), Language::En);
        assert_eq!(Language::resolve_web("", None), Language::En);
    }
}
