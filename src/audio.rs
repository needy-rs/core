use serde::Deserialize;

const SOUNDS_JSON: &str = include_str!("../data/sounds.json");

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Sound {
    pub id: String,
    pub file: String,
    pub category: String,
}

impl Sound {
    pub fn is_bgm(&self) -> bool {
        self.category.starts_with("BGM")
    }

    /// Громкость группы микшера оригинала (`Assets/AudioMixerController/Sound.mixer`,
    /// `AudioMixerSnapshotController` snapshot `Snapshot` → `m_FloatValues`, dB):
    /// `Master` -8.362404, `BGM_LOUD` -10.867776, `BGM_REGULAR` 0, `BGM_SMALL` +8.614072,
    /// `SE_LOUD` -10.345207, `SE_REGULAR` 0, `CLICK` 0, `BANK` -9.833286.
    /// `AudioManager.Start`/`ControllPanelView` дополнительно передают `BgmVolume` для `BGM`/`BANK`
    /// и `SeVolume` для `SE`/`CLICK` (`ChangeVolume(20*log10(value))`).
    pub fn volume(&self) -> f32 {
        mixer_gain(&self.category)
    }
}

/// `10^(dB/20)` — Unity `AudioMixer` хранит громкость группы в децибелах.
pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// `Master` микшера: -8.362404 dB.
pub const MASTER_GAIN: f32 = 0.381_872_8;

/// Громкость группы микшера с учётом `Master` (без `BgmVolume`/`SeVolume` настроек).
/// Значения dB — из `Sound.mixer` (см. [`Sound::volume`]); `SE_LOUD` в оригинале заметно тише
/// `SE_REGULAR`, а `BGM_LOUD` тише `BGM_REGULAR` — это и есть «тот звук».
pub fn mixer_gain(category: &str) -> f32 {
    let db = match category {
        "BGM_LOUD" => -10.867_776,
        "BGM_SMALL" => 8.614_072,
        "BGM_REGULAR" | "BGM" => 0.0,
        "SE_LOUD" => -10.345_207,
        "SE_REGULAR" | "SE" | "CLICK" => 0.0,
        "BANK" => -9.833_286,
        _ => 0.0,
    };
    MASTER_GAIN * db_to_gain(db)
}

/// Каталог `SoundMaster.asset`: `Id` → файл в `assets/audio/`.
pub fn catalog() -> Vec<Sound> {
    serde_json::from_str(SOUNDS_JSON).expect("data/sounds.json invalid")
}

pub fn find<'a>(all: &'a [Sound], id: &str) -> Option<&'a Sound> {
    all.iter().find(|s| s.id == id)
}

pub fn path(s: &Sound) -> String {
    format!("assets/audio/{}", s.file)
}

/// К какому каналу `AudioManager` относится категория `SoundMaster` (`FetchCategory`):
/// `BGM_*` и `BANK` — фоновая дорожка, остальное (`SE_*`, `CLICK_*`) — эффекты.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopTarget {
    Bgm,
    Se,
}

pub fn stop_target(category: &str) -> StopTarget {
    if category.contains("BGM") || category.contains("BANK") {
        StopTarget::Bgm
    } else {
        StopTarget::Se
    }
}

/// Результат `PlayBgm*`: та же дорожка не перезапускается (`AudioManager.RegisterTargetAudio`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BgmUpdate {
    Unchanged,
    Switched { previous: Option<String> },
}

/// Модель каналов `AudioManager` без звукового API: одна фоновая дорожка (`_playingBgm`)
/// и набор играющих эффектов (`_playingSeList`). По ней проверяются остановки
/// (`StopBgm`, `StopByType`, `StopAll`) до вызова macroquad.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Channels {
    pub bgm: Option<String>,
    pub se: Vec<String>,
}

impl Channels {
    pub fn switch_bgm(&mut self, id: &str) -> BgmUpdate {
        if self.bgm.as_deref() == Some(id) {
            return BgmUpdate::Unchanged;
        }
        BgmUpdate::Switched { previous: self.bgm.replace(id.to_string()) }
    }

    pub fn stop_bgm(&mut self) -> Option<String> {
        self.bgm.take()
    }

    pub fn play_se(&mut self, id: &str) {
        if !self.se.iter().any(|s| s == id) {
            self.se.push(id.to_string());
        }
    }

    pub fn stop_se(&mut self, id: &str) -> bool {
        self.se.iter().position(|s| s == id).is_some_and(|i| {
            self.se.remove(i);
            true
        })
    }

    /// `AudioManager.StopByType`: останавливает дорожку/эффект по категории звука.
    pub fn stop_by_type(&mut self, id: &str, category: &str) -> bool {
        match stop_target(category) {
            StopTarget::Bgm => {
                if self.bgm.as_deref() == Some(id) {
                    self.stop_bgm();
                    true
                } else {
                    false
                }
            }
            StopTarget::Se => self.stop_se(id),
        }
    }

    pub fn stop_all(&mut self) {
        self.bgm = None;
        self.se.clear();
    }
}

/// Громкость фонового канала по умолчанию (`Settings.BgmVolume = 0.6f`,
/// `SettingData.bgmVolume = 0.6f`): в оригинале `AudioManager.Start` передаёт её
/// в `ChangeVolume(SoundCategory.BGM/BANK, value)` — группу `BGM`/`BANK` микшера.
pub const BGM_VOLUME_DEFAULT: i32 = 60;

/// Громкость эффектов по умолчанию (`Settings.SeVolume = 0.8f`).
pub const SE_VOLUME_DEFAULT: i32 = 80;

/// Громкость канала из процента настроек (`ControllPanelView`: `slider.value * 0.01`).
/// `ChangeVolume`/`ChangeSeVolume` пишут `20*log10(value)` в группу `BGM`/`BANK`/`SE` микшера,
/// поэтому итог — `channel_gain × группа категории × Master` (см. [`mixer_gain`]).
pub fn channel_gain(percent: i32) -> f32 {
    (percent.clamp(0, 100) as f32 / 100.0).clamp(0.0, 1.0)
}

/// `EndingManager.Awake`: `AudioManager.Instance.StopAll(); AudioManager.Instance.PlaySeByType(SoundType.SE_bluescreen);`
/// — именно в этом порядке: `StopAll` глушит всё, затем синий экран запускает свой звук.
/// В порте звук эффекта нельзя ставить в очередь `want_se` до общего `stop_all` кадра — он будет оборван.
pub const SE_BLUESCREEN: &str = "SE_bluescreen";

/// Порядок звука экрана концовки: сначала `StopAll`, затем `SE_bluescreen`.
/// Возвращает `(stop_all, se_id)`; используется `desktop::Audio::enter_ending_screen`.
pub fn ending_screen_audio() -> (bool, &'static str) {
    (true, SE_BLUESCREEN)
}

// Звуки загрузки (`Boot.BootOS`, `Boot.waitAccept`).
pub const BOOT_SE_PIKO: &str = "SE_BIOS_piko";
pub const BOOT_SE_HDD: &str = "SE_BIOS_HDD";
pub const BOOT_SE_BOOT: &str = "SE_Boot";
pub const BOOT_SE_CAUTION: &str = "SE_Boot_Caution";
pub const BOOT_BGM_PV: &str = "BGM_OP_PV";

/// `Boot`: задержка `SE_BIOS_HDD` после писка в `biosSequence.AppendInterval(1.4f)`.
pub const BOOT_HDD_DELAY_MS: u32 = 1400;

/// `PoketterCell.PlayMV`: `DelaySkippable(2000)` до `BGM_InternetOverdose`
/// и `DelaySkippable(224000)` до `BGM_InternetOverdose8bit`.
pub const MV_BGM_DELAY_MS: u32 = 2000;
pub const MV_DURATION_MS: u32 = 224_000;

/// Действие с фоновой дорожкой: `None` — `StopBgm`, `Some(id)` — `PlayBgmByType`.
pub type BgmOp = (u32, Option<&'static str>);

/// Последовательность BGM ролика Poketter (`PlayMV`): старт с обрыва текущей музыки,
/// затем полный трек, затем 8-bit после ролика. Используется и в тестах, и в desktop.
pub fn mv_bgm_ops() -> [BgmOp; 3] {
    [
        (0, None),
        (MV_BGM_DELAY_MS, Some("BGM_InternetOverdose")),
        (MV_DURATION_MS, Some("BGM_InternetOverdose8bit")),
    ]
}

/// `Action_HaishinStart.startCast`: дорожка стрима. В отличие от [`mainloop_bgm`] (`Event_CheckBGM`)
/// здесь нет проверок дня 1/хоррора — стрим всегда включает основной трек (в туториале `Haishin_Day0`
/// это `BGM_mainloop_kenjo`).
pub fn start_cast_bgm(day: i32, followers: i32) -> &'static str {
    let mut id = "BGM_mainloop_kenjo";
    if followers >= 5000 {
        id = "BGM_mainloop_normal";
    }
    if followers >= 10_000 {
        id = "BGM_mainloop_yami";
    }
    if day >= 11 {
        id = "BGM_mainloop_middle";
    }
    if day >= 20 {
        id = "BGM_mainloop_shuban";
    }
    id
}

/// Порт `Event_CheckBGM`: какой основной трек играет. `None` — музыку не менять.
pub fn mainloop_bgm(day: i32, followers: i32, horror: bool) -> Option<&'static str> {
    if day == 1 || (horror && day > 27) {
        return None;
    }
    let mut id = "BGM_mainloop_kenjo";
    if followers >= 5000 {
        id = "BGM_mainloop_normal";
    }
    if followers >= 10_000 {
        id = "BGM_mainloop_yami";
    }
    if day >= 11 {
        id = "BGM_mainloop_middle";
    }
    if day >= 20 {
        id = "BGM_mainloop_shuban";
    }
    Some(id)
}

/// `ShaderAudioFader` в оригинале крутит параметры `AudioMixer`: `Master_Pitch`, `PS_Pitch`,
/// `Lowpass_Cutoff`, `Echo_*`, `Flange_*`, `Dist_Level`. macroquad умеет только громкость канала,
/// без питча/фильтров/эха; чтобы не ломать оригинальный микс, громкость не трогаем.
/// Функция оставлена точкой соответствия: `gain` всегда 1.0 (вес шейдера не влияет на звук).
pub fn shader_audio_gain(_effect: &str, _weight: f32) -> f32 {
    1.0
}

/// Эффекты, для которых `ShaderAudioFader.UpdateAudioEffect` меняет миксер (для проверки покрытия).
pub const SHADER_AUDIO_EFFECTS: [&str; 8] = ["Weed", "Psyche", "OD", "OD2", "OD3", "WristCut", "GoCrazy", "Kyouizon"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_sound_master() {
        let c = catalog();
        assert_eq!(c.len(), 140);
        assert_eq!(c.iter().filter(|s| s.is_bgm()).count(), 34);
        let r = find(&c, "SE_Boot").unwrap();
        assert_eq!(r.file, "Boot.wav");
        assert_eq!(path(r), "assets/audio/Boot.wav");
        assert!(find(&c, "BGM_InternetOverdose").unwrap().is_bgm());
        // `BGM_endng_normal` — `BGM_LOUD` (-10.87 dB в микшере), `BGM_event_emo` — `BGM_REGULAR` (0 dB):
        // ровно тот перепад, который слышен при смене `BGM_mainloop_*` → музыка сценария стрима
        let loud = find(&c, "BGM_endng_normal").unwrap();
        assert_eq!(loud.category, "BGM_LOUD");
        assert!((loud.volume() - 0.1093).abs() < 0.001, "{}", loud.volume());
        let emo = find(&c, "BGM_event_emo").unwrap();
        assert_eq!(emo.category, "BGM_REGULAR");
        assert_eq!(emo.file, "event_emo.ogg");
        assert!((emo.volume() - MASTER_GAIN).abs() < 1e-6);
        assert_eq!(channel_gain(BGM_VOLUME_DEFAULT), 0.6);
        assert_eq!(channel_gain(100), 1.0);
        assert_eq!(channel_gain(57), 0.57);
    }

    /// Группы микшера из `Sound.mixer` (snapshot `Snapshot`, `m_FloatValues`, dB) + `Master`.
    /// `SE_LOUD` в источнике тише `SE_REGULAR` — порт раньше делал наоборот (1.0 против 0.7).
    #[test]
    fn mixer_gains_match_sound_mixer_asset() {
        let approx = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(approx(MASTER_GAIN, db_to_gain(-8.362404)));
        assert!(approx(mixer_gain("BGM_LOUD"), db_to_gain(-8.362404 - 10.867776)));
        assert!(approx(mixer_gain("BGM_REGULAR"), db_to_gain(-8.362404)));
        assert!(approx(mixer_gain("BGM_SMALL"), db_to_gain(-8.362404 + 8.614072)));
        assert!(approx(mixer_gain("SE_LOUD"), db_to_gain(-8.362404 - 10.345207)));
        assert!(approx(mixer_gain("SE_REGULAR"), db_to_gain(-8.362404)));
        assert!(approx(mixer_gain("BANK"), db_to_gain(-8.362404 - 9.833286)));
        assert!(mixer_gain("SE_LOUD") < mixer_gain("SE_REGULAR"), "SE_LOUD тише");
        assert!(mixer_gain("BGM_LOUD") < mixer_gain("BGM_REGULAR"), "BGM_LOUD тише");
        // `PlayBgmByType` на holiday-стриме: mainloop (`BGM_LOUD`) → `BGM_event_emo` (`BGM_REGULAR`)
        let c = catalog();
        let mainloop = find(&c, "BGM_mainloop_kenjo").unwrap();
        assert_eq!(mainloop.category, "BGM_LOUD");
        assert!((mainloop.volume() * 3.5 - find(&c, "BGM_event_emo").unwrap().volume()).abs() < 0.01);
    }

    #[test]
    fn mainloop_bgm_follows_check_bgm() {
        assert_eq!(mainloop_bgm(1, 1, false), None);
        assert_eq!(mainloop_bgm(28, 1, true), None);
        assert_eq!(mainloop_bgm(28, 1, false), Some("BGM_mainloop_shuban"));
        assert_eq!(mainloop_bgm(2, 100, false), Some("BGM_mainloop_kenjo"));
        assert_eq!(mainloop_bgm(2, 5000, false), Some("BGM_mainloop_normal"));
        assert_eq!(mainloop_bgm(2, 10_000, false), Some("BGM_mainloop_yami"));
        assert_eq!(mainloop_bgm(11, 10_000, false), Some("BGM_mainloop_middle"));
        assert_eq!(mainloop_bgm(20, 1, false), Some("BGM_mainloop_shuban"));
        let c = catalog();
        for d in [2, 11, 20] {
            for f in [1, 5000, 10_000] {
                assert!(find(&c, mainloop_bgm(d, f, false).unwrap()).is_some());
            }
        }
    }

    #[test]
    fn start_cast_bgm_has_no_day_one_silence() {
        // `Action_HaishinStart.startCast`: на дне 1 всё равно играет `BGM_mainloop_kenjo`
        assert_eq!(start_cast_bgm(1, 1), "BGM_mainloop_kenjo");
        assert_eq!(start_cast_bgm(1, 5000), "BGM_mainloop_normal");
        // порядок как в источнике: день 11/20 перекрывает выбор по подписчикам
        assert_eq!(start_cast_bgm(2, 10_000), "BGM_mainloop_yami");
        assert_eq!(start_cast_bgm(11, 10_000), "BGM_mainloop_middle");
        assert_eq!(start_cast_bgm(20, 1), "BGM_mainloop_shuban");
        let c = catalog();
        for d in [1, 2, 11, 20] {
            for f in [1, 5000, 10_000] {
                assert!(find(&c, start_cast_bgm(d, f)).is_some(), "{d}/{f}");
            }
        }
    }

    #[test]
    fn every_catalog_file_exists_on_disk() {
        let root = env!("CARGO_MANIFEST_DIR");
        for s in catalog() {
            assert!(std::path::Path::new(&format!("{root}/{}", path(&s))).exists(), "нет файла {}", s.file);
        }
    }

    #[test]
    fn ending_screen_plays_bluescreen_after_stop_all() {
        // `EndingManager.Awake`: `StopAll()` → `PlaySeByType(SE_bluescreen)`.
        let (stop_all, se) = ending_screen_audio();
        assert!(stop_all);
        assert_eq!(se, SE_BLUESCREEN);
        let c = catalog();
        assert_eq!(find(&c, se).unwrap().file, "bluescreen.ogg");
        // модель каналов: после StopAll звук экрана действительно остаётся в списке SE
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        ch.play_se("SE_shop");
        if stop_all { ch.stop_all(); }
        ch.play_se(se);
        assert_eq!(ch.bgm, None);
        assert_eq!(ch.se, vec![SE_BLUESCREEN.to_string()]);
    }

    #[test]
    fn stop_target_splits_bgm_and_se_categories() {
        assert_eq!(stop_target("BGM_LOUD"), StopTarget::Bgm);
        assert_eq!(stop_target("BGM_SMALL"), StopTarget::Bgm);
        assert_eq!(stop_target("BANK"), StopTarget::Bgm);
        assert_eq!(stop_target("SE_LOUD"), StopTarget::Se);
        assert_eq!(stop_target("SE_REGULAR"), StopTarget::Se);
        assert_eq!(stop_target("CLICK"), StopTarget::Se);
    }

    #[test]
    fn same_bgm_is_not_restarted_but_stop_allows_replay() {
        let mut ch = Channels::default();
        assert_eq!(ch.switch_bgm("BGM_OP_PV"), BgmUpdate::Switched { previous: None });
        assert_eq!(ch.switch_bgm("BGM_OP_PV"), BgmUpdate::Unchanged);
        assert_eq!(ch.switch_bgm("BGM_mainloop_kenjo"), BgmUpdate::Switched { previous: Some("BGM_OP_PV".into()) });
        // StopBgm очищает канал, поэтому тот же трек можно запустить заново (`PlayBgmByType`)
        assert_eq!(ch.stop_bgm().as_deref(), Some("BGM_mainloop_kenjo"));
        assert_eq!(ch.bgm, None);
        assert_eq!(ch.switch_bgm("BGM_mainloop_kenjo"), BgmUpdate::Switched { previous: None });
    }

    #[test]
    fn stop_by_type_stops_se_and_current_bgm_only() {
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_Train");
        ch.play_se("SE_gamePlay");
        ch.play_se("SE_pill_guiiin");
        // BGM_Train: StopByType(BGM_Train) в `NgoEvent` гасит дорожку
        assert!(ch.stop_by_type("BGM_Train", "BGM_REGULAR"));
        assert_eq!(ch.bgm, None);
        assert!(!ch.stop_by_type("BGM_Train", "BGM_REGULAR"), "повторный стоп — no-op");
        // чужой BGM не трогаем: `StopByType(BANK_bank)` не должен гасить mainloop
        ch.switch_bgm("BGM_mainloop_kenjo");
        assert!(!ch.stop_by_type("BANK_bank", "BANK"));
        assert_eq!(ch.bgm.as_deref(), Some("BGM_mainloop_kenjo"));
        // SE гасятся по id, повторный вызов — false
        assert!(ch.stop_by_type("SE_gamePlay", "SE_LOUD"));
        assert!(!ch.stop_by_type("SE_gamePlay", "SE_LOUD"));
        assert_eq!(ch.se, vec!["SE_pill_guiiin".to_string()]);
        assert!(ch.stop_by_type("SE_pill_guiiin", "SE_REGULAR"));
        assert!(ch.se.is_empty());
    }

    #[test]
    fn stop_all_clears_both_channels() {
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_OP_PV");
        ch.play_se("SE_Boot");
        ch.play_se("SE_Boot_Caution");
        ch.stop_all();
        assert_eq!(ch, Channels::default());
        // после StopAll канал свободен — новая дорожка не считается «той же»
        assert_eq!(ch.switch_bgm("BGM_OP_PV"), BgmUpdate::Switched { previous: None });
    }

    #[test]
    fn boot_sequence_stops_boot_se_but_keeps_pv_music() {
        // (a) boot: StopAll → piko → HDD → SE_Boot → StopByType(SE_Boot) + caution + BGM_OP_PV;
        // на OK останавливается только HDD, музыка экрана входа продолжает играть.
        let mut ch = Channels::default();
        ch.stop_all();
        ch.play_se(BOOT_SE_PIKO);
        ch.play_se(BOOT_SE_HDD);
        ch.play_se(BOOT_SE_BOOT);
        assert!(ch.stop_by_type(BOOT_SE_BOOT, "SE_LOUD"));
        ch.play_se(BOOT_SE_CAUTION);
        ch.switch_bgm(BOOT_BGM_PV);
        assert!(ch.stop_by_type(BOOT_SE_HDD, "SE_LOUD"));
        assert_eq!(ch.bgm.as_deref(), Some(BOOT_BGM_PV), "BGM_OP_PV не остановлен");
        assert_eq!(ch.se, vec![BOOT_SE_PIKO.to_string(), BOOT_SE_CAUTION.to_string()]);
    }

    #[test]
    fn shader_audio_fader_is_honest_noop_on_macroquad() {
        // macroquad не предоставляет AudioMixer: питч/фильтры/эхо/флендж недоступны.
        // Громкость оставляем исходной (1.0), чтобы приближение не звучало хуже оригинала.
        for effect in SHADER_AUDIO_EFFECTS {
            for w in [0.0, 0.2, 1.0] {
                assert_eq!(shader_audio_gain(effect, w), 1.0, "{effect}/{w}");
            }
        }
        assert_eq!(shader_audio_gain("Kenjo", 1.0), 1.0);
    }

    #[test]
    fn mv_bgm_sequence_is_stop_then_full_then_8bit() {
        let ops = mv_bgm_ops();
        assert_eq!(ops[0], (0, None), "PlayMV: StopBgm перед роликом");
        assert_eq!(ops[1], (2000, Some("BGM_InternetOverdose")));
        assert_eq!(ops[2], (224_000, Some("BGM_InternetOverdose8bit")));
        // порядок: дорожка ролика гасится 8-bit'ом через `switch_bgm`, без наложения
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        for (_, op) in ops {
            match op {
                None => { ch.stop_bgm(); }
                Some(id) => { ch.switch_bgm(id); }
            }
        }
        assert_eq!(ch.bgm.as_deref(), Some("BGM_InternetOverdose8bit"));
        let c = catalog();
        for id in mv_bgm_ops().into_iter().filter_map(|(_, id)| id) {
            assert!(find(&c, id).is_some(), "{id} нет в SoundMaster");
        }
    }
}
