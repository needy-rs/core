use super::{measure_advance, text, Color, FONT};
use needy::emoji::{map, segments, Segment};
use needy::stream::Lang;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Frame {
    Normal,
    TwoD,
    Compact,
    NoInteractive,
    Notification,
}

impl Frame {
    pub(super) fn from_path(path: &str) -> Option<Self> {
        if path == "notif/text" {
            return Some(Self::Notification);
        }
        let root = path.strip_suffix("/Header/Title")?;
        match root.strip_suffix("/Contents").unwrap_or(root) {
            "/WindowBase" => Some(Self::Normal),
            "/WindowBase2D" => Some(Self::TwoD),
            "/WindowBase_Compact" => Some(Self::Compact),
            "/WindowBase_NoInteractive" => Some(Self::NoInteractive),
            _ => None,
        }
    }

    fn spacing(self, lang: Lang, size: f32) -> f32 {
        match (self, lang) {
            (Self::Notification, _) => 0.0,
            (Self::NoInteractive, _) => size * 0.06,
            (_, Lang::En | Lang::Cn | Lang::Tw | Lang::Ko) => 0.0,
            (Self::Normal | Self::Compact, Lang::Ru) => 0.0,
            _ => size * 0.06,
        }
    }

    pub(super) fn draw(self, title: &str, x: f32, base: f32, width: f32, size: f32, color: Color) {
        if self == Self::Normal && super::window::label(title, x.floor(), base, size, false, color) {
            return;
        }
        let gap = self.spacing(needy::settings::current_lang(), size);
        let limit = if self == Self::Normal { f32::INFINITY } else { width };
        let line = title.split(['\r', '\n']).next().unwrap_or_default();
        let preview = (self == Self::Notification && line.len() < title.trim_end_matches(['\r', '\n']).len())
            .then(|| format!("{}…", line.trim_end()));
        let glyphs = layout(preview.as_deref().unwrap_or(line), limit, gap, |s| {
            FONT.with(|f| measure_advance(s, f.borrow().as_ref(), size))
        });
        for (glyph, offset) in glyphs {
            text(glyph, x + offset, base, size, color);
        }
    }
}

fn layout(line: &str, width: f32, gap: f32, measure: impl Fn(&str) -> f32) -> Vec<(&str, f32)> {
    let mut glyphs = Vec::new();
    let mut x = 0.0;
    let mut push = |glyph| {
        let end = x + measure(glyph);
        if end > width {
            let ellipsis = measure("…");
            while x + ellipsis > width {
                let Some((_, start)) = glyphs.pop() else {
                    return false;
                };
                x = start;
            }
            glyphs.push(("…", x));
            return false;
        }
        glyphs.push((glyph, x));
        x = end + gap;
        true
    };
    for segment in segments(line, map()) {
        let fits = match segment {
            Segment::Emoji { text, .. } => push(text),
            Segment::Text(s) => s.char_indices().all(|(i, ch)| push(&s[i..i + ch.len_utf8()])),
        };
        if !fits {
            break;
        }
    }
    glyphs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_preserves_size_and_reserves_ellipsis_width() {
        let frame = Frame::from_path("notif/text").unwrap();
        for lang in [Lang::Ru, Lang::Jp, Lang::Ko] {
            assert_eq!(frame.spacing(lang, 24.0), 0.0);
        }
        let glyphs = layout("я тут подумала сменить прическу", 268.0, 0.0, |_| 12.0);
        assert_eq!(glyphs.last(), Some(&("…", 252.0)));
        assert_eq!(layout("はい", 268.0, 0.0, |_| 24.0).len(), 2);
    }

    #[test]
    fn frame_language_overrides() {
        for (root, ru_gap) in [
            ("WindowBase", 0.0),
            ("WindowBase2D", 0.96),
            ("WindowBase_Compact", 0.0),
            ("WindowBase_NoInteractive", 0.96),
        ] {
            let frame = Frame::from_path(&format!("/{root}/Header/Title")).unwrap();
            assert_eq!(frame.spacing(Lang::Jp, 16.0), 0.96);
            assert_eq!(frame.spacing(Lang::Ru, 16.0), ru_gap);
        }
        assert!(Frame::from_path("/WindowBase/Nakami/content/Header/Title").is_none());
        let prefabs = needy::scene::prefabs();
        for (app, kind, expected) in [
            ("TaskManager", needy::windows::WinKind::Normal, Frame::Normal),
            ("YachinMail", needy::windows::WinKind::Normal, Frame::TwoD),
            ("CrashNakami", needy::windows::WinKind::Compact, Frame::Compact),
            ("Asobu", needy::windows::WinKind::NoInteractive, Frame::NoInteractive),
        ] {
            let rect = needy::scene::Rect {
                x: 0.0,
                y: 0.0,
                w: 300.0,
                h: 400.0,
            };
            let view = needy::scene::Dyn {
                win_kind: Some(kind),
                ..Default::default()
            };
            let (items, _) = needy::scene::window_layout_dyn(&prefabs, app, app, rect, &|_| None, &view);
            let title = items.iter().find(|it| it.path.ends_with("/Header/Title")).unwrap();
            assert!(Frame::from_path(&title.path) == Some(expected), "{}", title.path);
        }
    }

    #[test]
    fn measured_ellipsis_reserves_its_own_width_and_only_internal_gaps() {
        let measure = |s: &str| match s {
            "Ж" => 9.0,
            "…" => 12.0,
            _ => 5.0,
        };
        assert_eq!(layout("Ж日", 15.0, 1.0, measure), [("Ж", 0.0), ("日", 10.0)]);
        assert_eq!(layout("Ж日本語", 22.0, 1.0, measure), [("Ж", 0.0), ("…", 10.0)]);
        assert_eq!(layout("Ж日本語", 21.0, 1.0, measure), [("…", 0.0)]);
        assert!(layout("Ж日", 11.0, 1.0, measure).is_empty());
    }
}
