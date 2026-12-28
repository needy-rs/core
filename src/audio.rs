use serde::Deserialize;

const SOUNDS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/sounds.json"));

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Sound {
    pub id: String,
    pub file: String,
    pub category: String,
}

impl Sound {
    pub fn is_bgm(&self) -> bool {
        stop_target(&self.category) == StopTarget::Bgm
    }

    pub fn volume(&self) -> f32 {
        mixer_gain(&self.category)
    }

    pub fn playback_gain(&self, bgm: f32, se: f32) -> f32 {
        self.playback_gain_with_master(MASTER_GAIN, bgm, se)
    }

    pub fn playback_gain_with_master(&self, master: f32, bgm: f32, se: f32) -> f32 {
        let master = slider_gain(master);
        let group = master * group_gain(&self.category);
        match self.category.as_str() {
            "BANK" => master * slider_gain(bgm),
            "CLICK" => group,
            _ if self.is_bgm() => group * slider_gain(bgm),
            _ => group * slider_gain(se),
        }
    }
}

fn slider_gain(value: f32) -> f32 {
    if value == 0.0 {
        db_to_gain(-96.0)
    } else {
        value
    }
}

pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

pub const MASTER_GAIN: f32 = 0.381_838_56;

pub fn mixer_gain(category: &str) -> f32 {
    MASTER_GAIN * group_gain(category)
}

fn group_gain(category: &str) -> f32 {
    let db = match category {
        "BGM_LOUD" => -10.867_776,
        "BGM_SMALL" => 8.614_072,
        "BGM_REGULAR" | "BGM" => 0.0,
        "SE_LOUD" => -10.345_207,
        "SE_REGULAR" | "SE" | "CLICK" => 0.0,
        "BANK" => -9.833_286,
        _ => 0.0,
    };
    db_to_gain(db)
}

pub fn catalog() -> Vec<Sound> {
    serde_json::from_str(SOUNDS_JSON).expect("data/sounds.json invalid")
}

pub fn find<'a>(all: &'a [Sound], id: &str) -> Option<&'a Sound> {
    all.iter().find(|s| s.id == id)
}

pub fn path(s: &Sound) -> String {
    format!("assets/audio/{}", s.file)
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BgmUpdate {
    Unchanged,
    Switched { previous: Option<String> },
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Channels {
    pub bgm: Option<String>,
    stopped_bgm: Option<String>,
    pub se: Vec<String>,
}

impl Channels {
    pub fn switch_bgm(&mut self, id: &str) -> BgmUpdate {
        if self.bgm.as_deref() == Some(id) || self.stopped_bgm.as_deref() == Some(id) {
            return BgmUpdate::Unchanged;
        }
        self.stopped_bgm = None;
        BgmUpdate::Switched {
            previous: self.bgm.replace(id.to_string()),
        }
    }

    pub fn stop_bgm(&mut self) -> Option<String> {
        self.stopped_bgm = None;
        self.bgm.take()
    }

    fn silence_bgm(&mut self) -> Option<String> {
        let id = self.bgm.take()?;
        self.stopped_bgm = Some(id.clone());
        Some(id)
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

    pub fn stop_by_type(&mut self, id: &str, catalog: &[Sound]) -> Vec<String> {
        let target = find(catalog, id);
        let same_source = |playing: &str| {
            playing == id
                || target
                    .is_some_and(|sound| find(catalog, playing).is_some_and(|other| other.category == sound.category))
        };
        let mut stopped = Vec::new();
        if self.bgm.as_deref().is_some_and(same_source) {
            stopped.extend(self.silence_bgm());
        }
        self.se.retain(|playing| {
            if same_source(playing) {
                stopped.push(playing.clone());
                false
            } else {
                true
            }
        });
        stopped
    }

    pub fn stop_all(&mut self) {
        self.silence_bgm();
        self.se.clear();
    }
}

pub const BGM_VOLUME_DEFAULT: i32 = 60;

pub const SE_VOLUME_DEFAULT: i32 = 80;

pub fn channel_gain(percent: i32) -> f32 {
    if percent <= 0 {
        db_to_gain(-96.0)
    } else {
        percent.min(100) as f32 / 100.0
    }
}

pub const SE_BLUESCREEN: &str = "SE_bluescreen";

pub fn ending_screen_audio() -> (bool, &'static str) {
    (true, SE_BLUESCREEN)
}

pub const BOOT_SE_PIKO: &str = "SE_BIOS_piko";
pub const BOOT_SE_HDD: &str = "SE_BIOS_HDD";
pub const BOOT_SE_BOOT: &str = "SE_Boot";
pub const BOOT_SE_CAUTION: &str = "SE_Boot_Caution";
pub const BOOT_BGM_PV: &str = "BGM_OP_PV";

pub const BOOT_HDD_DELAY_MS: u32 = 1400;

pub const MV_BGM_DELAY_MS: u32 = 2000;
pub const MV_DURATION_MS: u32 = 224_000;

pub type BgmOp = (u32, Option<&'static str>);

pub fn mv_bgm_ops() -> [BgmOp; 3] {
    [
        (0, None),
        (MV_BGM_DELAY_MS, Some("BGM_InternetOverdose")),
        (MV_DURATION_MS, Some("BGM_InternetOverdose8bit")),
    ]
}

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

pub const SHADER_AUDIO_EFFECTS: [&str; 8] = ["Weed", "Psyche", "OD", "OD2", "OD3", "WristCut", "GoCrazy", "Kyouizon"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioFx {
    pub pitch: f32,
    pub pitch_shift: f32,
    pub lowpass_cutoff: f32,
    pub lowpass_q: f32,
    pub echo_wet: f32,
    pub echo_delay_ms: f32,
    pub echo_decay: f32,
    pub highpass_cutoff: f32,
    pub flange_dry: f32,
    pub flange_wet: f32,
    pub flange_depth: f32,
    pub flange_rate: f32,
    pub distortion: f32,
}

impl Default for AudioFx {
    fn default() -> Self {
        Self {
            pitch: 1.0,
            pitch_shift: 1.0,
            lowpass_cutoff: 22_000.0,
            lowpass_q: 1.0,
            echo_wet: 0.0,
            echo_delay_ms: 500.0,
            echo_decay: 0.0,
            highpass_cutoff: 10.0,
            flange_dry: 1.0,
            flange_wet: 0.0,
            flange_depth: 1.0,
            flange_rate: 0.1,
            distortion: 0.0,
        }
    }
}

pub fn comment_hover_fx() -> AudioFx {
    AudioFx {
        pitch_shift: 0.8,
        lowpass_cutoff: 1200.0,
        ..Default::default()
    }
}

pub fn shader_fx(effect: Option<&str>, weight: f32) -> AudioFx {
    let w = weight.clamp(0.0, 1.0);
    let mut fx = AudioFx::default();

    match effect.unwrap_or("") {
        "OD" | "OD2" | "OD3" => {
            fx.pitch = 1.0 + w * 2.0;
            fx.lowpass_cutoff = 22_000.0 - w * 15_000.0;
            fx.lowpass_q = 1.0 + w * 10.0;
            fx.echo_wet = w;
            fx.echo_delay_ms = 800.0 + w * 100.0;
            fx.echo_decay = 0.7 - w / 3.0;
        }
        "Psyche" => {
            fx.flange_dry = 1.0 - w;
            fx.flange_wet = w;
            fx.flange_depth = 0.7 + w / 4.0;
            fx.flange_rate = 0.2;
            fx.pitch = 1.0 + w;
            fx.pitch_shift = 1.0 + w * 2.0;
            fx.lowpass_cutoff = 2_000.0;
            fx.lowpass_q = 5.0 + w * 2.0;
            fx.highpass_cutoff = 1_000.0;
        }
        "Weed" => {
            fx.flange_dry = 1.0 - w;
            fx.flange_wet = w;
            fx.flange_depth = 1.0 - w;
            fx.flange_rate = 0.1 + w * 8.0;
            fx.pitch = 1.0 - w / 1.5;
            fx.lowpass_cutoff = 22_000.0;
        }
        "WristCut" => {
            fx.distortion = w / 2.0;
            fx.pitch = 1.0 - w * 0.9;
            fx.pitch_shift = 1.0 + w;
            fx.highpass_cutoff = 10.0 + w * 3_000.0;
            fx.echo_wet = w;
            fx.echo_delay_ms = 150.0 - w * 10.0;
            fx.echo_decay = 0.6;
        }
        "GoCrazy" | "Kyouizon" => {
            fx.distortion = w / 4.0;
            fx.pitch = 1.0 + w / 10.0;
            fx.pitch_shift = 1.0 + w * 2.0;
            fx.highpass_cutoff = 10.0 + w * 5_000.0;
            fx.echo_wet = w;
            fx.echo_delay_ms = 150.0 - w * 10.0;
            fx.echo_decay = 0.6;
        }
        _ => {}
    }

    fx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_sound_master() {
        let c = catalog();
        assert_eq!(c.len(), 140);
        assert_eq!(c.iter().filter(|s| s.is_bgm()).count(), 35);
        assert!(find(&c, "BANK_bank").unwrap().is_bgm());
        let r = find(&c, "SE_Boot").unwrap();
        assert_eq!(r.file, "Boot.wav");
        assert_eq!(path(r), "assets/audio/Boot.wav");
        assert!(find(&c, "BGM_InternetOverdose").unwrap().is_bgm());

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

    #[test]
    fn flange_follows_shader_weight_and_resets() {
        for (effect, weight, depth, rate) in [
            ("Weed", 0.0, 1.0, 0.1),
            ("Weed", 0.5, 0.5, 4.1),
            ("Weed", 1.0, 0.0, 8.1),
            ("Psyche", 0.0, 0.7, 0.2),
            ("Psyche", 0.5, 0.825, 0.2),
            ("Psyche", 1.0, 0.95, 0.2),
        ] {
            let fx = shader_fx(Some(effect), weight);
            approx(fx.flange_dry, 1.0 - weight);
            approx(fx.flange_wet, weight);
            approx(fx.flange_depth, depth);
            approx(fx.flange_rate, rate);
        }
        let reset = shader_fx(None, 1.0);
        assert_eq!(
            (
                reset.flange_dry,
                reset.flange_wet,
                reset.flange_depth,
                reset.flange_rate
            ),
            (1.0, 0.0, 1.0, 0.1)
        );
    }

    #[test]
    fn shader_distortion_follows_audio_fader_and_resets() {
        for effect in SHADER_AUDIO_EFFECTS {
            let expected = match effect {
                "WristCut" => 0.25,
                "GoCrazy" | "Kyouizon" => 0.125,
                _ => 0.0,
            };
            assert_eq!(shader_fx(Some(effect), 0.5).distortion, expected);
        }
        assert_eq!(shader_fx(None, 1.0).distortion, 0.0);
    }

    #[test]
    fn master_replaces_snapshot_for_all_routes_and_restores_without_compounding() {
        let sounds = catalog();
        let gain = |id, master| find(&sounds, id).unwrap().playback_gain_with_master(master, 0.6, 0.2);
        assert_eq!(gain("CLICK_Click", 0.5), 0.5);
        assert_eq!(gain("BANK_bank", 0.5), 0.3);
        for sound in &sounds {
            let full = gain(&sound.id, 1.0);
            assert!((gain(&sound.id, 0.0) / full - 0.000_015_848_932).abs() < 1e-10);
            assert_eq!(gain(&sound.id, MASTER_GAIN), sound.playback_gain(0.6, 0.2));
        }
    }

    #[test]
    fn zero_sliders_use_minus_96_db_except_for_clicks() {
        for sound in catalog() {
            let full = sound.playback_gain(1.0, 1.0);
            let ratio = sound.playback_gain(0.0, 0.0) / full;
            let expected = if sound.category == "CLICK" {
                1.0
            } else {
                0.000_015_848_932
            };
            assert!((ratio - expected).abs() < 1e-10, "{}", sound.id);
        }
    }

    #[test]
    fn slider_gain_replaces_bank_snapshot_and_leaves_click_on_master() {
        let sounds = catalog();
        let gain = |id| find(&sounds, id).unwrap().playback_gain(0.6, 0.2);
        assert_eq!(gain("BANK_bank"), MASTER_GAIN * 0.6);
        assert_eq!(gain("CLICK_Click"), MASTER_GAIN);
        assert_eq!(gain("BGM_mainloop_kenjo"), mixer_gain("BGM_LOUD") * 0.6);
        assert_eq!(gain("SE_Boot"), find(&sounds, "SE_Boot").unwrap().volume() * 0.2);
        assert!((channel_gain(0) - 0.000015849).abs() < 1e-9);
    }

    #[test]
    fn playback_preserves_master_db_across_slider_changes() {
        let sounds = catalog();
        for (bgm, se) in [(0.6, 0.8), (0.0, 0.0), (1.0, 1.0)] {
            let db = |value: f32| if value == 0.0 { -96.0 } else { 20.0 * value.log10() };
            for (id, offset) in [
                ("CLICK_Click", 0.0),
                ("BANK_bank", db(bgm)),
                ("BGM_event_emo", db(bgm)),
                ("SE_Boot", db(se) - 10.345207),
            ] {
                let gain = find(&sounds, id).unwrap().playback_gain(bgm, se);
                assert!((20.0 * gain.log10() - offset + 8.362404).abs() < 0.00002, "{id}");
            }
        }
    }

    #[test]
    fn mixer_gains_match_sound_mixer_asset() {
        let approx = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(approx(MASTER_GAIN, db_to_gain(-8.362404)));
        assert!(approx(mixer_gain("BGM_LOUD"), db_to_gain(-8.362404 - 10.867776)));
        assert!(approx(mixer_gain("BGM_REGULAR"), db_to_gain(-8.362404)));
        assert!(approx(mixer_gain("BGM_SMALL"), db_to_gain(-8.362404 + 8.614072)));
        assert!(approx(mixer_gain("SE_LOUD"), db_to_gain(-8.362404 - 10.345207)));
        assert!(approx(mixer_gain("SE_REGULAR"), db_to_gain(-8.362404)));
        assert!(approx(mixer_gain("BANK"), db_to_gain(-8.362404 - 9.833286)));
        assert!(mixer_gain("SE_LOUD") < mixer_gain("SE_REGULAR"), "SE_LOUD тише");
        assert!(mixer_gain("BGM_LOUD") < mixer_gain("BGM_REGULAR"), "BGM_LOUD тише");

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
        assert_eq!(start_cast_bgm(1, 1), "BGM_mainloop_kenjo");
        assert_eq!(start_cast_bgm(1, 5000), "BGM_mainloop_normal");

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
            assert!(
                std::path::Path::new(&format!("{root}/{}", path(&s))).exists(),
                "нет файла {}",
                s.file
            );
        }
    }

    #[test]
    fn ending_screen_plays_bluescreen_after_stop_all() {
        let (stop_all, se) = ending_screen_audio();
        assert!(stop_all);
        assert_eq!(se, SE_BLUESCREEN);
        let c = catalog();
        assert_eq!(find(&c, se).unwrap().file, "bluescreen.ogg");

        let mut ch = Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        ch.play_se("SE_shop");
        if stop_all {
            ch.stop_all();
        }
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
        assert_eq!(
            ch.switch_bgm("BGM_mainloop_kenjo"),
            BgmUpdate::Switched {
                previous: Some("BGM_OP_PV".into())
            }
        );

        assert_eq!(ch.stop_bgm().as_deref(), Some("BGM_mainloop_kenjo"));
        assert_eq!(ch.bgm, None);
        assert_eq!(
            ch.switch_bgm("BGM_mainloop_kenjo"),
            BgmUpdate::Switched { previous: None }
        );
    }

    #[test]
    fn stop_by_type_uses_the_exact_mixer_group_even_when_the_named_clip_is_idle() {
        let c = catalog();
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_Train");
        ch.play_se("SE_gamePlay");
        ch.play_se("SE_pill_guiiin");
        ch.play_se("SE_Boot");
        assert!(ch.stop_by_type("BGM_mainloop_kenjo", &c).is_empty());
        assert_eq!(ch.stop_by_type("BGM_chime", &c), ["BGM_Train"]);
        assert_eq!(ch.bgm, None);
        assert!(ch.stop_by_type("BGM_Train", &c).is_empty());
        assert_eq!(ch.switch_bgm("BGM_Train"), BgmUpdate::Unchanged);
        assert_eq!(
            ch.switch_bgm("BGM_mainloop_kenjo"),
            BgmUpdate::Switched { previous: None }
        );
        assert!(ch.stop_by_type("BANK_bank", &c).is_empty());
        assert_eq!(ch.bgm.as_deref(), Some("BGM_mainloop_kenjo"));
        assert_eq!(ch.stop_by_type("SE_gamePlay", &c), ["SE_gamePlay", "SE_pill_guiiin"]);
        assert!(ch.stop_by_type("SE_gamePlay", &c).is_empty());
        assert_eq!(ch.se, ["SE_Boot"]);
    }

    #[test]
    fn stop_bgm_clears_registration_after_stop_by_type() {
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_Train");
        ch.stop_by_type("BGM_Train", &catalog());
        assert_eq!(ch.switch_bgm("BGM_Train"), BgmUpdate::Unchanged);
        assert_eq!(ch.stop_bgm(), None);
        assert_eq!(ch.switch_bgm("BGM_Train"), BgmUpdate::Switched { previous: None });
    }

    #[test]
    fn stop_all_silences_both_channels_but_keeps_bgm_registration() {
        let mut ch = Channels::default();
        ch.switch_bgm("BGM_OP_PV");
        ch.play_se("SE_Boot");
        ch.play_se("SE_Boot_Caution");
        ch.stop_all();
        assert_eq!(ch.bgm, None);
        assert!(ch.se.is_empty());
        assert_eq!(ch.switch_bgm("BGM_OP_PV"), BgmUpdate::Unchanged);
        ch.stop_all();
        assert_eq!(ch.switch_bgm("BGM_OP_PV"), BgmUpdate::Unchanged);
        ch.stop_bgm();
        assert_eq!(ch.switch_bgm("BGM_OP_PV"), BgmUpdate::Switched { previous: None });
    }

    #[test]
    fn boot_sequence_stops_boot_se_but_keeps_pv_music() {
        let c = catalog();
        let mut ch = Channels::default();
        ch.stop_all();
        ch.play_se(BOOT_SE_PIKO);
        ch.play_se(BOOT_SE_HDD);
        ch.play_se(BOOT_SE_BOOT);
        assert_eq!(ch.stop_by_type(BOOT_SE_BOOT, &c), [BOOT_SE_BOOT]);
        assert_eq!(ch.se, [BOOT_SE_PIKO, BOOT_SE_HDD]);
        ch.play_se(BOOT_SE_CAUTION);
        ch.switch_bgm(BOOT_BGM_PV);
        assert_eq!(
            ch.stop_by_type(BOOT_SE_HDD, &c),
            [BOOT_SE_PIKO, BOOT_SE_HDD, BOOT_SE_CAUTION]
        );
        ch.play_se("SE_piporo");
        assert_eq!(ch.bgm.as_deref(), Some(BOOT_BGM_PV), "BGM_OP_PV не остановлен");
        assert_eq!(ch.se, ["SE_piporo"]);
    }

    fn approx(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn shader_fx_od_matches_fader_curve() {
        for effect in ["OD", "OD2", "OD3"] {
            let fx = shader_fx(Some(effect), 0.0);
            approx(fx.pitch, 1.0);
            approx(fx.lowpass_cutoff, 22_000.0);
            approx(fx.echo_wet, 0.0);
            approx(fx.echo_delay_ms, 800.0);
            approx(fx.echo_decay, 0.7);
            approx(fx.lowpass_q, 1.0);
            approx(fx.highpass_cutoff, 10.0);

            let half = shader_fx(Some(effect), 0.5);
            approx(half.pitch, 2.0);
            approx(half.lowpass_cutoff, 14_500.0);
            approx(half.lowpass_q, 6.0);
            approx(half.echo_wet, 0.5);
            approx(half.echo_delay_ms, 850.0);
            approx(half.echo_decay, 0.7 - 0.5 / 3.0);
            approx(half.highpass_cutoff, 10.0);

            let full = shader_fx(Some(effect), 1.0);
            approx(full.pitch, 3.0);
            approx(full.lowpass_cutoff, 7_000.0);
            approx(full.lowpass_q, 11.0);
            approx(full.echo_wet, 1.0);
            approx(full.echo_delay_ms, 900.0);
            approx(full.echo_decay, 0.7 - 1.0 / 3.0);
        }
    }

    #[test]
    fn shader_fx_psyche_is_resonant_bandpass() {
        let fx = shader_fx(Some("Psyche"), 0.0);
        approx(fx.pitch, 1.0);
        approx(fx.lowpass_cutoff, 2_000.0);
        approx(fx.lowpass_q, 5.0);
        approx(fx.highpass_cutoff, 1_000.0);
        approx(fx.echo_wet, 0.0);

        let full = shader_fx(Some("Psyche"), 1.0);
        approx(full.pitch, 2.0);
        approx(full.lowpass_q, 7.0);
        approx(full.lowpass_cutoff, 2_000.0);
        approx(full.highpass_cutoff, 1_000.0);
    }

    #[test]
    fn shader_fx_weed_slows_pitch_only() {
        let fx = shader_fx(Some("Weed"), 1.0);
        approx(fx.pitch, 1.0 - 1.0 / 1.5);
        approx(fx.lowpass_cutoff, 22_000.0);
        approx(fx.echo_wet, 0.0);
        approx(fx.highpass_cutoff, 10.0);
    }

    #[test]
    fn shader_fx_wristcut_and_gocrazy() {
        let wrist = shader_fx(Some("WristCut"), 1.0);
        approx(wrist.pitch, 0.1);
        approx(wrist.highpass_cutoff, 3_010.0);
        approx(wrist.echo_wet, 1.0);
        approx(wrist.echo_delay_ms, 140.0);
        approx(wrist.echo_decay, 0.6);

        for effect in ["GoCrazy", "Kyouizon"] {
            let fx = shader_fx(Some(effect), 1.0);
            approx(fx.pitch, 1.1);
            approx(fx.highpass_cutoff, 5_010.0);
            approx(fx.echo_wet, 1.0);
            approx(fx.echo_decay, 0.6);
        }
    }

    #[test]
    fn shader_fx_default_and_reset_are_neutral() {
        let neutral = AudioFx::default();
        for effect in [None, Some("Kenjo"), Some("NetShut"), Some("Anmaku")] {
            assert_eq!(shader_fx(effect, 1.0), neutral, "{effect:?}");
        }
        assert_eq!(shader_fx(Some("OD"), 0.0).pitch, 1.0);

        for effect in SHADER_AUDIO_EFFECTS {
            let fx = shader_fx(Some(effect), 0.0);
            approx(fx.pitch, 1.0);
            approx(fx.echo_wet, 0.0);
            if effect != "Psyche" {
                approx(fx.lowpass_cutoff, 22_000.0);
            }
            match effect {
                "Psyche" => approx(fx.highpass_cutoff, 1_000.0),
                _ => approx(fx.highpass_cutoff, 10.0),
            }
        }
    }

    #[test]
    fn shader_fx_clamps_weight() {
        assert_eq!(shader_fx(Some("OD"), 2.0), shader_fx(Some("OD"), 1.0));
        assert_eq!(shader_fx(Some("OD"), -1.0), shader_fx(Some("OD"), 0.0));
    }

    #[test]
    fn mv_bgm_sequence_is_stop_then_full_then_8bit() {
        let ops = mv_bgm_ops();
        assert_eq!(ops[0], (0, None), "PlayMV: StopBgm перед роликом");
        assert_eq!(ops[1], (2000, Some("BGM_InternetOverdose")));
        assert_eq!(ops[2], (224_000, Some("BGM_InternetOverdose8bit")));

        let mut ch = Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        for (_, op) in ops {
            match op {
                None => {
                    ch.stop_bgm();
                }
                Some(id) => {
                    ch.switch_bgm(id);
                }
            }
        }
        assert_eq!(ch.bgm.as_deref(), Some("BGM_InternetOverdose8bit"));
        let c = catalog();
        for id in mv_bgm_ops().into_iter().filter_map(|(_, id)| id) {
            assert!(find(&c, id).is_some(), "{id} нет в SoundMaster");
        }
    }
}
