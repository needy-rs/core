use serde::Deserialize;
use std::collections::HashMap;

const ANIMS_JSON: &str = include_str!("../data/anims.json");

/// Спрайтовый `AnimationClip` оригинала: ключевые кадры `(время, файл)` в `assets/tex/`.
#[derive(Debug, Clone, Deserialize)]
pub struct Clip {
    pub stop: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    pub tracks: Vec<Track>,
}

/// Дорожка клипа: свой объект (`path` в иерархии) и его кадры.
#[derive(Debug, Clone, Deserialize)]
pub struct Track {
    pub path: String,
    pub frames: Vec<(f32, String)>,
}

impl Track {
    /// Unity держит значение ключа до следующего.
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
        if self.looped && self.stop > 0.0 { t.rem_euclid(self.stop) } else { t.max(0.0) }
    }

    /// Кадр основной (первой) дорожки в момент `t`; цикл — по модулю `stop`.
    pub fn frame_at(&self, t: f32) -> &str {
        self.tracks[0].frame_at(self.wrap(t))
    }

    /// Кадры всех дорожек (путь объекта, файл) в момент `t`.
    pub fn frames_at(&self, t: f32) -> Vec<(&str, &str)> {
        let t = self.wrap(t);
        self.tracks.iter().map(|tr| (tr.path.as_str(), tr.frame_at(t))).collect()
    }
}

pub fn load() -> HashMap<String, Clip> {
    serde_json::from_str(ANIMS_JSON).expect("data/anims.json invalid")
}

pub fn tex_path(file: &str) -> String {
    format!("assets/tex/{file}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_exported_clips() {
        let c = load();
        assert_eq!(c.len(), 394);
        assert!(c["idle"].tracks.len() > 1, "клипы с несколькими дорожками разделены");
        assert!(c.contains_key("stream_ame_idle_normal_g"));
    }

    #[test]
    fn frame_selection_holds_and_loops() {
        let c = load();
        let clip = &c["stream_ame_idle_normal_g"];
        assert_eq!(clip.frame_at(0.0), "stream_ame_idle_normal_000_9.png");
        assert_eq!(clip.frame_at(0.5), "stream_ame_idle_normal_000_9.png"); // удержание до 0.6833
        assert_eq!(clip.frame_at(0.7), "stream_ame_idle_normal_005_3.png");
        assert!(clip.looped);
        // цикл: через длину клипа возвращаемся к началу
        assert_eq!(clip.frame_at(clip.stop + 0.1), clip.frame_at(0.1));
    }

    #[test]
    fn all_frames_exist_on_disk_and_times_sorted() {
        let root = env!("CARGO_MANIFEST_DIR");
        for (name, clip) in load() {
            assert!(!clip.tracks.is_empty(), "{name}");
            for tr in &clip.tracks {
                assert!(!tr.frames.is_empty(), "{name}");
                assert!(tr.frames.windows(2).all(|w| w[0].0 <= w[1].0), "{name}: время не по возрастанию");
                for (_, f) in &tr.frames {
                    assert!(std::path::Path::new(&format!("{root}/{}", tex_path(f))).exists(), "{name}: {f}");
                }
            }
        }
    }
}
