use crate::master::Table;
use crate::stream::Lang;

pub const DAY_FOUR: [&str; 2] = ["Ending_KowaiInternet_Day4_Poem1", "Ending_KowaiInternet_Day4_Poem2"];

pub const FADE_IN: f32 = 0.4;

pub const CHAR_SECS: f32 = 0.12;

pub const NOISE_RAMP: f32 = 0.2;

pub const HOLD: f32 = 1.8;

pub const CLEAN_NOISE: f32 = 0.2;
pub const CLEAN_FADE: f32 = 1.4;

pub const NOISE_START: f32 = 0.2;

pub const COVER_COLOR: [f32; 4] = [0.14498971, 0.13697045, 0.16981131, 1.0];
pub const TEXT_MARGIN: f32 = 150.0;
pub const TEXT_SIZE: f32 = 64.0;

pub fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

pub fn reveal(s: &str, n: usize) -> String {
    let mut out = String::with_capacity(s.len());
    let mut used = 0;
    for c in s.chars() {
        let l = c.len_utf16();
        if used + l > n {
            break;
        }
        out.push(c);
        used += l;
    }
    out
}

pub fn last_char(s: &str, n: usize) -> Option<char> {
    let mut used = 0;
    let mut last = None;
    for c in s.chars() {
        let l = c.len_utf16();
        if used + l > n {
            break;
        }
        used += l;
        last = Some(c);
    }
    last
}

pub fn typing_sound(s: &str, n: usize) -> bool {
    last_char(s, n).is_some_and(|c| !matches!(c, ' ' | '\u{3000}' | '\n'))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub canvas: f32,

    pub chars: usize,
    pub visible_chars: usize,

    pub noise: f32,

    pub typing: bool,

    pub done: bool,
}

pub fn duration(poem: &str) -> f32 {
    FADE_IN + units(poem) as f32 * CHAR_SECS + NOISE_RAMP + HOLD
}

fn in_sine(x: f32) -> f32 {
    1.0 - (x.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).cos()
}

fn in_expo(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.0 {
        0.0
    } else {
        2f32.powf(10.0 * (x - 1.0))
    }
}

fn out_expo(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x >= 1.0 {
        1.0
    } else {
        1.0 - 2f32.powf(-10.0 * x)
    }
}

pub fn frame(poem: &str, t: f32) -> Frame {
    let total = units(poem);
    let typing_s = total as f32 * CHAR_SECS;
    let mut f = Frame {
        canvas: 0.0,
        chars: 0,
        visible_chars: 0,
        noise: NOISE_START,
        typing: false,
        done: false,
    };
    if t < 0.0 {
        return f;
    }
    if t < FADE_IN {
        f.canvas = in_sine(t / FADE_IN);
        return f;
    }
    f.canvas = 1.0;
    let typing_end = FADE_IN + typing_s;
    if t < typing_end {
        f.typing = true;
        let progress = (t - FADE_IN) / typing_s;
        f.visible_chars = (total as f32 * progress).round_ties_even() as usize;
        let nearest = ((t - FADE_IN) / CHAR_SECS).round() as usize;
        f.chars = if t < FADE_IN + nearest as f32 * CHAR_SECS {
            nearest.saturating_sub(1)
        } else {
            nearest
        };
        return f;
    }
    f.chars = total;
    f.visible_chars = total;
    let nt = t - typing_end;
    if nt < NOISE_RAMP {
        f.noise = NOISE_START + (1.0 - NOISE_START) * in_expo(nt / NOISE_RAMP);
    } else {
        f.noise = 1.0;
    }
    f.done = t >= duration(poem);
    f
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CleanFrame {
    pub canvas: f32,
    pub noise: f32,
    pub done: bool,
}

pub fn clean_frame(t: f32) -> CleanFrame {
    if t < 0.0 {
        return CleanFrame {
            canvas: 1.0,
            noise: 1.0,
            done: false,
        };
    }
    let noise = if t >= CLEAN_NOISE {
        0.0
    } else {
        1.0 - out_expo(t / CLEAN_NOISE)
    };
    let canvas = if t >= CLEAN_FADE {
        0.0
    } else {
        1.0 - in_sine(t / CLEAN_FADE)
    };
    CleanFrame {
        canvas,
        noise,
        done: t >= CLEAN_FADE,
    }
}

pub fn text(t: &Table, id: &str, lang: Lang) -> String {
    crate::stream::talk(t, id, lang).unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn poem_texts_come_from_tables() {
        let t = master::system_text();
        let megaten = text(&t, "Ending_Megaten_System001", Lang::Ru);
        assert!(megaten.starts_with("УДАЛИ"), "{megaten:?}");
        let p1 = text(&t, "Ending_KowaiInternet_Day4_Poem1", Lang::Ru);
        assert!(p1.contains("слез"), "{p1:?}");
        assert!(p1.contains('\n'));
        let p2 = text(&t, "Ending_KowaiInternet_Day4_Poem2", Lang::Ru);
        assert_eq!(p2, "ПОМОГИТЕ");
    }

    #[test]
    fn localized_body_keeps_placeholders_and_empty_values() {
        let mut table = master::system_text();
        let id = "Ending_Megaten_System001";
        let row = table.0.iter_mut().find(|r| r.id() == id).unwrap();
        row.0.insert("BodyRu".into(), "N/A".into());
        row.0.insert("BodyFr".into(), "".into());
        assert_eq!(text(&table, id, Lang::Ru), "N/A");
        assert_eq!(text(&table, id, Lang::Fr), "");
        assert!(!text(&table, id, Lang::En).is_empty());
    }

    #[test]
    fn visible_text_rounds_linear_progress_across_blank_lines() {
        let poem = "a\n\nb";
        for n in 0..units(poem) {
            let midpoint = FADE_IN + (n as f32 + 0.5) * CHAR_SECS;
            assert_eq!(frame(poem, midpoint - 0.0001).visible_chars, n);
            let f = frame(poem, midpoint + 0.0001);
            assert_eq!(f.visible_chars, n + 1);
            assert_eq!(typing_sound(poem, f.visible_chars), n == 0 || n == 3);
            assert!(f.typing);
        }
        assert_eq!(frame(poem, 0.5).visible_chars, 1);
        assert_eq!(frame("", FADE_IN).visible_chars, 0);
    }

    #[test]
    fn reveal_counts_utf16_units() {
        assert_eq!(units("abc"), 3);
        assert_eq!(units("ё"), 1);
        assert_eq!(units("💙"), 2, "суррогатная пара — две единицы, как string.Length");
        assert_eq!(reveal("abc", 2), "ab");
        assert_eq!(reveal("💙a", 2), "💙", "пара не рвётся");
        assert_eq!(reveal("💙a", 3), "💙a");
        assert_eq!(reveal("abc", 10), "abc");
    }

    #[test]
    fn typing_sound_skips_only_spaces_and_line_feeds() {
        assert!(typing_sound("abc", 3));
        assert!(!typing_sound("ab ", 3));
        assert!(typing_sound("ab.", 3));
        assert!(typing_sound("ab…", 3));
        assert!(!typing_sound("ab\n", 3));
        assert!(!typing_sound("ab\u{3000}", 3));
        assert!(!typing_sound("abc", 0));
    }

    #[test]
    fn reveal_advances_at_each_scheduled_boundary() {
        let poem = "а.бвгд";
        for n in 1..=units(poem) {
            let t = FADE_IN + n as f32 * CHAR_SECS;
            assert_eq!(frame(poem, t - 0.0001).chars, n - 1);
            assert_eq!(frame(poem, t).chars, n);
        }
    }

    #[test]
    fn start_poem_timeline_matches_source() {
        let poem = "аб\nв";
        let d = duration(poem);
        assert!((d - (0.4 + 0.48 + 0.2 + 1.8)).abs() < 1e-5, "{d}");

        let a = frame(poem, 0.0);
        assert_eq!((a.canvas, a.chars, a.noise), (0.0, 0, 0.2));

        let mid = frame(poem, 0.2).canvas;
        assert!((mid - 0.292_893).abs() < 1e-4, "{mid}");
        assert_eq!(frame(poem, 0.4).canvas, 1.0);

        assert_eq!(frame(poem, 0.53).chars, 1);
        assert_eq!(frame(poem, 0.65).chars, 2);
        assert!(frame(poem, 0.5).typing);
        assert_eq!(frame(poem, 0.4 + 0.48).chars, 4);

        assert!(frame(poem, 0.9).noise < 0.25);
        assert!((frame(poem, 0.4 + 0.48 + 0.2).noise - 1.0).abs() < 1e-5);
        assert_eq!(frame(poem, d - 0.01).noise, 1.0);
        assert!(!frame(poem, d - 0.01).done);
        assert!(frame(poem, d).done);
        assert_eq!(frame(poem, d).chars, 4, "после конца текст полный");
    }

    #[test]
    fn clean_poem_fades_noise_then_canvas() {
        let a = clean_frame(0.0);
        assert_eq!((a.canvas, a.noise), (1.0, 1.0));
        assert!(clean_frame(0.1).noise < 0.06, "OutExpo быстро гасит шум");
        assert_eq!(clean_frame(CLEAN_NOISE).noise, 0.0);
        assert!(
            clean_frame(0.7).canvas > 0.6 && clean_frame(0.7).canvas < 1.0,
            "{}",
            clean_frame(0.7).canvas
        );
        assert_eq!(clean_frame(CLEAN_FADE).canvas, 0.0);
        assert!(clean_frame(CLEAN_FADE).done && !clean_frame(1.39).done);
    }

    #[test]
    fn long_poem_does_not_stall() {
        let poem = "а".repeat(600);
        let d = duration(&poem);
        assert!((d - (0.4 + 600.0 * 0.12 + 2.0)).abs() < 1e-4, "{d}");
        assert!(!frame(&poem, d * 0.5).done);
        assert!(frame(&poem, d).done);
        assert_eq!(frame(&poem, d).chars, 600);
    }
}
