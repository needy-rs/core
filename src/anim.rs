use serde::Deserialize;
use std::collections::HashMap;

const ANIMS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/anims.json"));

#[derive(Debug, Clone, Deserialize)]
pub struct Clip {
    pub stop: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Track {
    pub path: String,
    pub frames: Vec<(f32, String)>,
}

impl Track {
    fn frame_at(&self, t: f32) -> &str {
        let mut cur = &self.frames[0].1;
        for (kt, f) in &self.frames {
            if *kt <= t {
                cur = f;
            } else {
                break;
            }
        }
        cur
    }
}

impl Clip {
    fn wrap(&self, t: f32) -> f32 {
        if !self.looped || self.stop <= 0.0 {
            return t.max(0.0);
        }
        let period = (self.stop * 60.0).round();
        if period > 0.0 && period / 60.0 == self.stop {
            let ticks = f64::from(t) * 60.0;
            let nearest = ticks.round();
            let sample = if (nearest / 60.0) as f32 == t { nearest } else { ticks };
            return (sample.rem_euclid(f64::from(period)) / 60.0) as f32;
        }
        t.rem_euclid(self.stop)
    }

    pub fn frame_at(&self, t: f32) -> &str {
        self.tracks[0].frame_at(self.wrap(t))
    }

    pub fn frames_at(&self, t: f32) -> Vec<(&str, &str)> {
        let t = self.wrap(t);
        self.tracks
            .iter()
            .map(|tr| (tr.path.as_str(), tr.frame_at(t)))
            .collect()
    }
}

pub fn load() -> HashMap<String, Clip> {
    let mut clips: HashMap<String, Clip> = serde_json::from_str(ANIMS_JSON).expect("data/anims.json invalid");
    for clip in clips.values_mut() {
        let stop = (clip.stop * 60.0).round() / 60.0;
        if (clip.stop - stop).abs() <= f32::EPSILON * clip.stop {
            clip.stop = stop;
        }
        for track in &mut clip.tracks {
            for (time, _) in &mut track.frames {
                let sample = (*time * 60.0).round() / 60.0;
                if (*time - sample).abs() <= 0.00005 {
                    *time = sample;
                }
            }
        }
    }
    clips
}

pub fn tex_path(file: &str) -> String {
    format!("assets/tex/{file}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shots_end_one_sample_after_the_final_key_and_hold_the_sprite() {
        let clips = load();
        for (name, end) in [("BankAnimation", 921), ("stream_cho_game_twilight8", 242)] {
            let clip = &clips[name];
            assert!(!clip.looped);
            let (last, sprite) = clip.tracks[0].frames.last().unwrap();
            assert_eq!(*last, (end - 1) as f32 / 60.0, "{name}");
            assert_eq!(clip.stop, end as f32 / 60.0, "{name}");
            assert_eq!(clip.frame_at(*last), sprite);
            assert_eq!(clip.frame_at(clip.stop), sprite);
            assert_eq!(clip.frame_at(clip.stop * 2.0), sprite);
        }
    }

    #[test]
    fn fanservice_holds_each_sprite_for_one_12_hz_sample_across_loops() {
        let clips = load();
        let clip = &clips["stream_cho_fanservice"];
        assert!(clip.looped);
        assert_eq!(clip.stop, 7.0 / 12.0);
        for sample in 1..=21 {
            let boundary = sample as f32 / 12.0;
            let before = f32::from_bits(boundary.to_bits() - 1);
            let sprite = |index: i32| format!("stream_cho_smile_{:03}.png", index % 7 + 1);
            assert_eq!(clip.frame_at(before), sprite(sample - 1));
            assert_eq!(clip.frame_at(boundary), sprite(sample));
        }
    }

    #[test]
    fn night_train_switches_on_exported_sample_70() {
        let clips = load();
        let clip = &clips["OdekakeAnimation_night"];
        assert_eq!(clip.frame_at(1.16665), "odekake_train_001_0.png");
        assert_eq!(clip.frame_at(70.0 / 60.0), "odekake_train_000_1.png");
    }

    #[test]
    fn happy_idle_holds_last_sprite_until_third_loop_boundary() {
        let clips = load();
        let clip = &clips["stream_ame_idle_happy_f"];
        let boundary = 1512.0_f32 / 60.0;
        let before = f32::from_bits(boundary.to_bits() - 1);
        assert_eq!(clip.frame_at(before), "stream_ame_idle_happy_006_5.png");
        assert_eq!(clip.frame_at(boundary), clip.frame_at(0.0));
    }

    #[test]
    fn spinner_repeats_on_the_sample_grid() {
        let clips = load();
        let clip = &clips["stream_ame_handspinner2"];
        for cycle in [1, 2, 10] {
            let start = cycle * 351;
            for sample in [0, 4, 5, 10, 350] {
                assert_eq!(
                    clip.frames_at((start + sample) as f32 / 60.0),
                    clip.frames_at(sample as f32 / 60.0),
                    "cycle {cycle}, sample {sample}"
                );
            }
        }
    }

    #[test]
    fn spinner_keys_switch_on_exported_samples() {
        let clips = load();
        let clip = &clips["stream_ame_handspinner2"];
        assert_eq!(clip.frame_at(0.08332), clip.frame_at(0.0));
        assert_eq!(clip.frame_at(5.0 / 60.0), "stream_ame_handspinner_010.png");
        assert_eq!(clip.frame_at(10.0 / 60.0), "stream_ame_handspinner_011.png");
    }

    #[test]
    fn loads_exported_clips() {
        let c = load();
        assert_eq!(c.len(), 400);
        assert!(c.contains_key("stream_ame_idle_normal_g"));
    }

    #[test]
    fn duplicate_panel_states_keep_their_controller_tracks() {
        let clips = load();
        for state in ["default", "idle", "out", "win"] {
            let chainsaw = &clips[&format!("ChanceEffect_Chainsaw/{state}")];
            let porori = &clips[&format!("ChanceEffect_Porori/{state}")];
            assert_eq!(chainsaw.tracks.len(), 2);
            assert!(chainsaw.tracks.iter().all(|t| t.path.ends_with("/Chainsaw")));
            assert_eq!(porori.tracks.len(), 24);
            assert!(porori.tracks.iter().any(|t| t.path == "RightGroup/Heart5/Line5"));
        }
        let body = &clips["ChanceEffect_Body/win"];
        assert_eq!(body.tracks.len(), 6);
        assert!(body.tracks.iter().all(|t| t.path.contains("/LightGroup/")));
    }

    #[test]
    fn poketter_spinner_uses_prefab_motion_and_keeps_scene_variant() {
        let clips = load();
        let prefab = &clips["icon_ loading_poketter2D"];
        let scene = &clips["Scene/icon_ loading_poketter2D"];
        for i in 0..8 {
            let t = i as f32 / 12.0;
            assert_eq!(prefab.frame_at(t), format!("icon_loading_poketter_{i:03}_0.png"));
            assert_eq!(scene.frame_at(t), format!("icon_loading_poketter_{i:03}.png"));
        }
    }

    #[test]
    fn frame_selection_holds_and_loops() {
        let c = load();
        let clip = &c["stream_ame_idle_normal_g"];
        assert_eq!(clip.frame_at(0.0), "stream_ame_idle_normal_000_9.png");
        assert_eq!(clip.frame_at(0.5), "stream_ame_idle_normal_000_9.png");
        assert_eq!(clip.frame_at(0.7), "stream_ame_idle_normal_005_3.png");
        assert!(clip.looped);

        assert_eq!(clip.frame_at(clip.stop + 0.1), clip.frame_at(0.1));
    }

    #[test]
    fn all_frames_exist_on_disk_and_times_sorted() {
        let root = env!("CARGO_MANIFEST_DIR");
        for (name, clip) in load() {
            assert!(!clip.tracks.is_empty(), "{name}");
            for tr in &clip.tracks {
                assert!(!tr.frames.is_empty(), "{name}");
                assert!(
                    tr.frames.windows(2).all(|w| w[0].0 <= w[1].0),
                    "{name}: время не по возрастанию"
                );
                for (_, f) in &tr.frames {
                    assert!(
                        std::path::Path::new(&format!("{root}/{}", tex_path(f))).exists(),
                        "{name}: {f}"
                    );
                }
            }
        }
    }
}
