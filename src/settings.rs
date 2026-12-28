use crate::stream::Lang;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum VibrationType {
    #[default]
    On,
    Off,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settings {
    #[serde(default = "saved_language_default")]
    pub language: String,
    #[serde(default)]
    pub mita_end: Vec<String>,
    #[serde(default)]
    pub adieu: bool,
    #[serde(default)]
    pub megaten_achieved: bool,
    #[serde(default)]
    pub command_achievements: std::collections::BTreeSet<String>,

    #[serde(default = "bgm_default")]
    pub bgm_volume: i32,
    #[serde(default = "se_default")]
    pub se_volume: i32,

    #[serde(default)]
    pub image_history: Vec<String>,

    #[serde(default)]
    pub unlocked_zip: Vec<i32>,

    #[serde(default)]
    pub haishin_speed: i32,
    #[serde(default)]
    pub manual_animation_history: Vec<String>,

    #[serde(default = "res_default")]
    pub resolution: String,
    #[serde(default)]
    pub vibration_type: VibrationType,
}

fn saved_language_default() -> String {
    lang_name(Lang::En).into()
}

fn res_default() -> String {
    "Toubai".into()
}

fn bgm_default() -> i32 {
    crate::audio::BGM_VOLUME_DEFAULT
}

fn se_default() -> i32 {
    crate::audio::SE_VOLUME_DEFAULT
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: lang_name(language_from_locale(&system_locale())).into(),
            mita_end: vec![],
            adieu: false,
            megaten_achieved: false,
            command_achievements: Default::default(),
            bgm_volume: bgm_default(),
            se_volume: se_default(),
            image_history: vec![],
            unlocked_zip: vec![],
            haishin_speed: 0,
            manual_animation_history: vec![],
            resolution: res_default(),
            vibration_type: VibrationType::default(),
        }
    }
}

const LANGS: [Lang; 11] = [
    Lang::Jp,
    Lang::En,
    Lang::Cn,
    Lang::Ko,
    Lang::Tw,
    Lang::Vn,
    Lang::Fr,
    Lang::It,
    Lang::Ge,
    Lang::Sp,
    Lang::Ru,
];
#[cfg(not(test))]
static SELECTED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(255);

#[cfg(test)]
thread_local! {
    static SELECTED: std::cell::Cell<u8> = const { std::cell::Cell::new(255) };
}

pub fn selected_lang() -> Option<Lang> {
    #[cfg(not(test))]
    let index = SELECTED.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    let index = SELECTED.get();
    LANGS.get(index as usize).copied()
}

impl Settings {
    pub fn has_image(&self, id: &str) -> bool {
        self.image_history.iter().any(|i| i == id)
    }

    pub fn add_image(&mut self, id: &str) {
        if !self.image_history.iter().any(|i| i == id) {
            self.image_history.push(id.to_string());
        }
    }
}

pub fn select_lang(l: Lang) {
    let i = LANGS.iter().position(|x| *x == l).unwrap_or(1) as u8;
    #[cfg(not(test))]
    SELECTED.store(i, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    SELECTED.set(i);
}

pub fn current_lang() -> Lang {
    selected_lang().unwrap_or(Lang::Jp)
}

pub fn system_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default()
}

pub fn language_from_locale(locale: &str) -> Lang {
    let locale = locale.trim().to_ascii_lowercase();
    let mut parts = locale.split(['-', '_', '.', '@']);
    match parts.next().unwrap_or_default() {
        "ja" | "jpn" => Lang::Jp,
        "ko" | "kor" => Lang::Ko,
        "zh" | "zho" | "chi" => match parts.next() {
            Some("tw" | "hant" | "hk" | "mo") => Lang::Tw,
            _ => Lang::Cn,
        },
        "vi" | "vie" => Lang::Vn,
        "fr" | "fra" | "fre" => Lang::Fr,
        "it" | "ita" => Lang::It,
        "de" | "deu" | "ger" => Lang::Ge,
        "es" | "spa" => Lang::Sp,
        "ru" | "rus" => Lang::Ru,
        _ => Lang::En,
    }
}

pub fn lang_name(l: Lang) -> &'static str {
    match l {
        Lang::Jp => "Jp",
        Lang::En => "En",
        Lang::Cn => "Cn",
        Lang::Ko => "Ko",
        Lang::Tw => "Tw",
        Lang::Vn => "Vn",
        Lang::Fr => "Fr",
        Lang::It => "It",
        Lang::Ge => "Ge",
        Lang::Sp => "Sp",
        Lang::Ru => "Ru",
    }
}

impl Settings {
    pub fn lang(&self) -> Lang {
        [
            Lang::Jp,
            Lang::En,
            Lang::Cn,
            Lang::Ko,
            Lang::Tw,
            Lang::Vn,
            Lang::Fr,
            Lang::It,
            Lang::Ge,
            Lang::Sp,
            Lang::Ru,
        ]
        .into_iter()
        .find(|l| lang_name(*l) == self.language)
        .unwrap_or(Lang::En)
    }

    pub fn set_lang(&mut self, l: Lang) {
        self.language = lang_name(l).into();
    }

    pub fn add_mita_end(&mut self, id: &str) {
        self.mita_end.push(id.to_string());
    }

    pub fn has_seen(&self, id: &str) -> bool {
        self.mita_end.iter().any(|e| e == id)
    }

    pub fn distinct_seen(&self) -> usize {
        crate::boot::ENDING_TYPES.iter().filter(|id| self.has_seen(id)).count()
    }

    pub fn distinct_seen_without_netshut(&self) -> usize {
        self.distinct_seen() - usize::from(self.has_seen("Ending_NetShut"))
    }

    pub fn all_endings_seen(&self) -> bool {
        self.distinct_seen_without_netshut() >= 24
    }

    pub fn record_commands(&mut self, earned: &std::collections::BTreeSet<String>) -> bool {
        if earned.is_subset(&self.command_achievements) {
            return false;
        }
        self.command_achievements.extend(earned.iter().cloned());
        true
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self).map_err(std::io::Error::other)?)
    }

    pub fn load(path: &Path) -> Option<Self> {
        serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
    }
}

#[cfg(test)]
mod lang_tests {
    use super::*;

    #[test]
    fn default_language_follows_system_locale() {
        assert_eq!(language_from_locale("ru_RU.UTF-8"), Lang::Ru);
        assert_eq!(language_from_locale("ja_JP.UTF-8"), Lang::Jp);
        assert_eq!(language_from_locale("zh_TW.UTF-8"), Lang::Tw);
        assert_eq!(language_from_locale("zh_CN.UTF-8"), Lang::Cn);
        assert_eq!(language_from_locale("pt_BR.UTF-8"), Lang::En);
    }

    #[test]
    fn test_language_is_isolated_and_defaults_to_none() {
        assert_eq!(current_lang(), selected_lang().unwrap_or(Lang::Jp));
        select_lang(Lang::Ru);
        assert_eq!(std::thread::spawn(selected_lang).join().unwrap(), None);
        assert_eq!(selected_lang(), Some(Lang::Ru));
        select_lang(Lang::En);
        assert_eq!(current_lang(), Lang::En);
        SELECTED.set(255);
        assert_eq!(selected_lang(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_matches_whole_language_and_script_tags() {
        for locale in ["frs_DE", "kok_IN", "deuX", "C.UTF-8", ""] {
            assert_eq!(language_from_locale(locale), Lang::En, "{locale}");
        }
        assert_eq!(language_from_locale("zh_MO.UTF-8"), Lang::Tw);
        assert_eq!(language_from_locale("ZH-hant-CN"), Lang::Tw);
        assert_eq!(language_from_locale("zh-Hans-HK"), Lang::Cn);
        assert_eq!(language_from_locale("kor_KR"), Lang::Ko);
    }

    #[test]
    fn partial_settings_keep_progress_and_default_missing_preferences() {
        let mut saved: Settings = serde_json::from_str(r#"{"mita_end":["Ending_Happy"],"bgm_volume":0}"#).unwrap();
        assert_eq!(saved.lang(), Lang::En);
        assert!(saved.has_seen("Ending_Happy"));
        assert!(!saved.adieu);
        assert_eq!(saved.bgm_volume, 0);
        assert_eq!(saved.resolution, "Toubai");
        assert_eq!(saved.vibration_type, VibrationType::On);
        assert_eq!(Settings::default().vibration_type, VibrationType::On);
        saved.vibration_type = VibrationType::Off;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
        assert_eq!(back, saved);
    }

    #[test]
    fn haishin_speed_defaults_to_zero_and_roundtrips() {
        let s: Settings = serde_json::from_str(r#"{"language":"Ru","mita_end":[],"adieu":false}"#).unwrap();
        assert_eq!(s.haishin_speed, 0);
        let mut s = s;
        s.haishin_speed = 2;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.haishin_speed, 2);
    }

    #[test]
    fn volume_defaults_match_settings_cs() {
        let s = Settings::default();
        assert_eq!(s.bgm_volume, 60);
        assert_eq!(s.se_volume, 80);

        let old: Settings = serde_json::from_str(r#"{"language":"Ru","mita_end":[],"adieu":false}"#).unwrap();
        assert_eq!(old.bgm_volume, 60);
        assert_eq!(old.se_volume, 80);
    }

    #[test]
    fn locale_mapping_matches_boot_start() {
        assert_eq!(language_from_locale("ja_JP.UTF-8"), Lang::Jp);
        assert_eq!(language_from_locale("ko_KR"), Lang::Ko);
        assert_eq!(language_from_locale("zh_TW"), Lang::Tw);
        assert_eq!(language_from_locale("zh-Hant"), Lang::Tw);
        assert_eq!(language_from_locale("zh_CN"), Lang::Cn);
        assert_eq!(language_from_locale("vi_VN"), Lang::Vn);
        assert_eq!(language_from_locale("fr_FR"), Lang::Fr);
        assert_eq!(language_from_locale("de_DE"), Lang::Ge);
        assert_eq!(language_from_locale("es_ES"), Lang::Sp);
        assert_eq!(language_from_locale("ru_RU"), Lang::Ru);
        assert_eq!(language_from_locale("it_IT"), Lang::It);
        assert_eq!(language_from_locale("en_US"), Lang::En);
        assert_eq!(language_from_locale("pt_BR"), Lang::En);
    }

    #[test]
    fn megaten_survives_restart_without_a_gallery_entry() {
        let mut old = serde_json::to_value(Settings::default()).unwrap();
        old.as_object_mut().unwrap().remove("megaten_achieved");
        old.as_object_mut().unwrap().remove("command_achievements");
        let mut s: Settings = serde_json::from_value(old).unwrap();
        assert!(s.command_achievements.is_empty());
        assert!(!s.megaten_achieved);
        s.megaten_achieved = true;
        let path = std::env::temp_dir().join(format!("needy-megaten-{}.json", std::process::id()));
        s.save(&path).unwrap();
        let restored = Settings::load(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(restored.megaten_achieved);
        assert_eq!(restored.distinct_seen(), 0);
    }

    #[test]
    fn seen_endings_roundtrip_and_distinct_count() {
        let mut s = Settings::default();
        s.add_mita_end("Ending_Bad");
        s.add_mita_end("Ending_Bad");
        s.add_mita_end("Ending_NetShut");
        s.add_mita_end("Ending_Happy");
        s.mita_end.push("Ending_Happy_AfterHaishin".into());
        assert_eq!(s.distinct_seen_without_netshut(), 2);
        assert_eq!(s.distinct_seen(), 3);
        assert!(!s.all_endings_seen());
        for e in crate::boot::ENDING_TYPES
            .iter()
            .filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut")
        {
            s.add_mita_end(e);
        }
        assert!(s.all_endings_seen() && s.distinct_seen_without_netshut() == 24);
        s.mita_end.truncate(4);
        assert_eq!(s.distinct_seen_without_netshut(), 2);
        assert!(s.has_seen("Ending_NetShut") && !s.has_seen("Ending_Grand"));
        s.set_lang(Lang::Ru);
        let p = std::env::temp_dir().join("needy_settings_test.json");
        s.save(&p).unwrap();
        let r = Settings::load(&p).unwrap();
        assert_eq!(r, s);
        assert_eq!(r.lang(), Lang::Ru);
        std::fs::remove_file(&p).ok();
        assert!(Settings::load(&p).is_none());
    }
}
