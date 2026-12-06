use crate::stream::Lang;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Постоянные настройки (`Settings` + `SaveRelayer.settings`): язык, просмотренные концовки, финальный флаг.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settings {
    pub language: String,
    /// `Settings.mitaEnd` — id `Ending_*`; `Add` в `EndingManager` допускает повторы, учёт идёт по `Distinct`.
    pub mita_end: Vec<String>,
    /// `Settings.adieu` — после «последней» концовки игра сразу грузит `Data0_Day30`.
    pub adieu: bool,
    /// Громкость музыки и звуков 0..=100 (`Settings.BgmVolume` и `SeVolume`).
    #[serde(default = "bgm_default")]
    pub bgm_volume: i32,
    #[serde(default = "se_default")]
    pub se_volume: i32,
    /// `Settings.imageHistory`: id картинок, которые игрок уже видел (открывают ячейки в «マイピクチャ»).
    #[serde(default)]
    pub image_history: Vec<String>,
    /// `Settings.unLockedZip`: открытые папки фан-артов (1..=30).
    #[serde(default)]
    pub unlocked_zip: Vec<i32>,
    /// `Settings.haishinSpeed` (`SaveRelayer`: `HAISHINSPEED`, по умолчанию 0) — скорость стрима 0..=2.
    #[serde(default)]
    pub haishin_speed: i32,
    /// `Settings.Resolution`: `FullScreen` / `Toubai` / `Window` (по умолчанию `Toubai`, как в `Settings.cs`).
    #[serde(default = "res_default")]
    pub resolution: String,
}

fn res_default() -> String { "Toubai".into() }

fn bgm_default() -> i32 {
    crate::audio::BGM_VOLUME_DEFAULT
}

fn se_default() -> i32 {
    crate::audio::SE_VOLUME_DEFAULT
}

impl Default for Settings {
    fn default() -> Self {
        Self { language: lang_name(language_from_locale(&system_locale())).into(), mita_end: vec![], adieu: false, bgm_volume: bgm_default(), se_volume: se_default(), image_history: vec![], unlocked_zip: vec![], haishin_speed: 0, resolution: res_default() }
    }
}

const LANGS: [Lang; 11] = [Lang::Jp, Lang::En, Lang::Cn, Lang::Ko, Lang::Tw, Lang::Vn, Lang::Fr, Lang::It, Lang::Ge, Lang::Sp, Lang::Ru];
static SELECTED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(255);

/// Язык, выбранный игроком (`Settings.CurrentLanguage`). Пока не выбран (тесты, `cli`), `None`.
pub fn selected_lang() -> Option<Lang> {
    LANGS.get(SELECTED.load(std::sync::atomic::Ordering::Relaxed) as usize).copied()
}

impl Settings {
    pub fn has_image(&self, id: &str) -> bool {
        self.image_history.iter().any(|i| i == id)
    }

    /// `Settings.addImage`: запомнить увиденную картинку (без повторов).
    pub fn add_image(&mut self, id: &str) {
        if !self.image_history.iter().any(|i| i == id) {
            self.image_history.push(id.to_string());
        }
    }
}

pub fn select_lang(l: Lang) {
    let i = LANGS.iter().position(|x| *x == l).unwrap_or(1) as u8;
    SELECTED.store(i, std::sync::atomic::Ordering::Relaxed);
}

/// Выбранный язык или японский по умолчанию.
pub fn current_lang() -> Lang {
    selected_lang().unwrap_or(Lang::Jp)
}

/// Локаль системы (`LANG`/`LC_ALL`/`LC_MESSAGES`), как `Application.systemLanguage` в `Boot.Start`.
pub fn system_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default()
}

/// Язык по системной локали при первом запуске (`Application.systemLanguage` в `Boot.Start`).
pub fn language_from_locale(locale: &str) -> Lang {
    let l = locale.to_lowercase().replace('_', "-");
    if l.starts_with("ja") {
        Lang::Jp
    } else if l.starts_with("ko") {
        Lang::Ko
    } else if l.starts_with("zh-tw") || l.starts_with("zh-hant") || l.starts_with("zh-hk") {
        Lang::Tw
    } else if l.starts_with("vi") {
        Lang::Vn
    } else if l.starts_with("zh") {
        Lang::Cn
    } else if l.starts_with("fr") {
        Lang::Fr
    } else if l.starts_with("it") {
        Lang::It
    } else if l.starts_with("de") {
        Lang::Ge
    } else if l.starts_with("es") {
        Lang::Sp
    } else if l.starts_with("ru") {
        Lang::Ru
    } else {
        Lang::En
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
        [Lang::Jp, Lang::En, Lang::Cn, Lang::Ko, Lang::Tw, Lang::Vn, Lang::Fr, Lang::It, Lang::Ge, Lang::Sp, Lang::Ru]
            .into_iter()
            .find(|l| lang_name(*l) == self.language)
            .unwrap_or(Lang::En)
    }

    pub fn set_lang(&mut self, l: Lang) {
        self.language = lang_name(l).into();
    }

    /// `EndingManager.Awake`: запоминаем просмотренную концовку.
    pub fn add_mita_end(&mut self, id: &str) {
        self.mita_end.push(id.to_string());
    }

    pub fn has_seen(&self, id: &str) -> bool {
        self.mita_end.iter().any(|e| e == id)
    }

    /// Число разных просмотренных концовок (без `Ending_NetShut`, как в `Boot.Start`).
    pub fn distinct_seen_without_netshut(&self) -> usize {
        let mut v: Vec<&String> = self.mita_end.iter().filter(|e| *e != "Ending_NetShut").collect();
        v.sort();
        v.dedup();
        v.len()
    }

    /// Открыты ли все 24 концовки (`Boot.Start`: `mitaEnd.Distinct()` без `Ending_NetShut` ≥ 24) — тогда виден `Data0`,
    /// а слот `Data0` запускает режим `Ending_Completed`, где открывается «ひみつのこと.txt».
    pub fn all_endings_seen(&self) -> bool {
        self.distinct_seen_without_netshut() >= 24
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self).map_err(std::io::Error::other)?)
    }

    /// `IsSettingDataExists` + `Load`; `None`, если файла нет (первый запуск).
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
    fn selected_language_is_global_and_defaults_to_none() {
        assert_eq!(current_lang(), selected_lang().unwrap_or(Lang::Jp));
        select_lang(Lang::Ru);
        assert_eq!(selected_lang(), Some(Lang::Ru));
        select_lang(Lang::En);
        assert_eq!(current_lang(), Lang::En);
        SELECTED.store(255, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(selected_lang(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haishin_speed_defaults_to_zero_and_roundtrips() {
        // `SaveRelayer`: `ES3.Load("HAISHINSPEED", ..., 0)`; в старых файлах поля нет
        let s: Settings = serde_json::from_str(r#"{"language":"Ru","mita_end":[],"adieu":false}"#).unwrap();
        assert_eq!(s.haishin_speed, 0);
        let mut s = s;
        s.haishin_speed = 2;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.haishin_speed, 2);
    }

    #[test]
    fn volume_defaults_match_settings_cs() {
        // `Settings.cs`: `public float BgmVolume = 0.6f; public float SeVolume = 0.8f;`
        // (`SettingData` — те же 0.6/0.8). Громкость канала не масштабируется ещё раз.
        let s = Settings::default();
        assert_eq!(s.bgm_volume, 60);
        assert_eq!(s.se_volume, 80);
        // старый файл без полей получает те же значения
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
    fn seen_endings_roundtrip_and_distinct_count() {
        let mut s = Settings::default();
        s.add_mita_end("Ending_Bad");
        s.add_mita_end("Ending_Bad");
        s.add_mita_end("Ending_NetShut");
        s.add_mita_end("Ending_Happy");
        assert_eq!(s.distinct_seen_without_netshut(), 2);
        assert!(!s.all_endings_seen());
        for e in crate::boot::ENDING_TYPES.iter().filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut") {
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
