//! Экран стихотворения (`decomp/ngov3/Poem.cs`): полноэкранный тёмный `PoemCover` с печатью
//! текста по символам, нарастающим весом Volume `YamiNoise` и `CleanPoem`.
//!
//! Вызывается из `Ending_Megaten` (`Ending_Megaten_System001`) и
//! `Scenario_horror_day4_Afterhaisin` (`Ending_KowaiInternet_Day4_Poem1/2`).
//! Префаб в выгрузке отсутствует: компонент висит на объекте сцены `Window2DTestScene`
//! (`PoemCover`), откуда и взяты геометрия/цвет/кегль (см. `POEM_*`).
use crate::master::Table;
use crate::stream::Lang;

/// `PoemCanvas.DOFade(1f, 0.4f).SetEase(InSine)`.
pub const FADE_IN: f32 = 0.4;
/// `PoemText.DOText(poem, (float)poem.Length * 0.12f).SetEase(Linear)` — 0.12 с на символ (UTF-16).
pub const CHAR_SECS: f32 = 0.12;
/// `DOTween.To(YamiNoise.weight 0.2 → 1, 0.2f).SetEase(InExpo)`.
pub const NOISE_RAMP: f32 = 0.2;
/// Пауза после набора (`AppendInterval(1.8f)`).
pub const HOLD: f32 = 1.8;
/// `CleanPoem`: `YamiNoise.weight → 0` за 0.2 с (`OutExpo`), `PoemCanvas.DOFade(0f, 1.4f)` (`InSine`).
pub const CLEAN_NOISE: f32 = 0.2;
pub const CLEAN_FADE: f32 = 1.4;
/// Стартовый вес шума (`OnStart`: `YamiNoise.weight = 0.2f`).
pub const NOISE_START: f32 = 0.2;

/// Геометрия `PoemCover` (сцена `Window2DTestScene.unity`, объект с компонентом `Poem`):
/// корень с `Canvas` (sortingOrder 220) и `Image` цвета `(0.145, 0.137, 0.170)` на весь экран,
/// TMP `houbun` на весь родитель с полями `m_margin = 150` и кеглем 64.
pub const COVER_COLOR: [f32; 4] = [0.14498971, 0.13697045, 0.16981131, 1.0];
pub const TEXT_MARGIN: f32 = 150.0;
pub const TEXT_SIZE: f32 = 64.0;

/// `Poem.INVALID_CHARS`: на этих символах `SE_per` не играет.
const INVALID_CHARS: [char; 16] = [' ', '\u{3000}', '\n', '!', '?', '！', '？', '"', '\'', '\\', '.', ',', '、', '。', '…', '・'];

/// Длина в UTF-16 code units — как `string.Length` в `DOText(poem, poem.Length * 0.12f)`.
pub fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `DOText`: первые `n` UTF-16 единиц строки (не разрывая суррогатную пару).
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

/// Последний проявленный символ (для `SE_per` в `OnUpdate`).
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

/// `OnUpdate`: текст изменился и новый последний символ — не пробел/пунктуация.
pub fn typing_sound(s: &str, n: usize) -> bool {
    last_char(s, n).is_some_and(|c| !INVALID_CHARS.contains(&c))
}

/// Кадр анимации стихотворения.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// `PoemCanvas.alpha`.
    pub canvas: f32,
    /// Сколько UTF-16 единиц текста уже напечатано (`PoemText.text`).
    pub chars: usize,
    /// Вес Volume `YamiNoise`.
    pub noise: f32,
    /// Текст ещё печатается.
    pub typing: bool,
    /// `OnComplete` → `endAnimation` (поэма отыграла; `CleanPoem` вызывает вызывающий код).
    pub done: bool,
}

/// Сколько секунд длится `StartPoem` для этого текста (0.4 + набор + 0.2 + 1.8).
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

/// Кадр `StartPoem(poem)` в момент `t` секунд от старта.
pub fn frame(poem: &str, t: f32) -> Frame {
    let total = units(poem);
    let typing_s = total as f32 * CHAR_SECS;
    let mut f = Frame { canvas: 0.0, chars: 0, noise: NOISE_START, typing: false, done: false };
    if t < 0.0 {
        return f;
    }
    if t < FADE_IN {
        f.canvas = in_sine(t / FADE_IN);
        return f;
    }
    f.canvas = 1.0;
    let tt = t - FADE_IN;
    if tt < typing_s {
        f.typing = true;
        f.chars = ((tt / CHAR_SECS).floor() as usize).min(total);
        return f;
    }
    f.chars = total;
    let nt = tt - typing_s;
    if nt < NOISE_RAMP {
        f.noise = NOISE_START + (1.0 - NOISE_START) * in_expo(nt / NOISE_RAMP);
    } else {
        f.noise = 1.0;
    }
    f.done = t >= duration(poem);
    f
}

/// Кадр `CleanPoem()` через `t` секунд: шум гаснет за 0.2 с (`OutExpo`), покрытие за 1.4 с (`InSine`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CleanFrame {
    pub canvas: f32,
    pub noise: f32,
    pub done: bool,
}

pub fn clean_frame(t: f32) -> CleanFrame {
    if t < 0.0 {
        return CleanFrame { canvas: 1.0, noise: 1.0, done: false };
    }
    let noise = if t >= CLEAN_NOISE { 0.0 } else { 1.0 - out_expo(t / CLEAN_NOISE) };
    let canvas = if t >= CLEAN_FADE { 0.0 } else { 1.0 - in_sine(t / CLEAN_FADE) };
    CleanFrame { canvas, noise, done: t >= CLEAN_FADE }
}

/// Строка таблицы на языке игрока с запасными языками (в выгрузке `EventText`-ассета нет).
pub fn text(t: &Table, id: &str, lang: Lang) -> String {
    let Some(r) = t.find(id) else { return String::new() };
    for l in [lang, Lang::En, Lang::Jp] {
        let s = crate::stream::body(r, l);
        if !s.is_empty() && s != "N/A" {
            return s.to_string();
        }
    }
    String::new()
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
    fn typing_sound_skips_spaces_and_punctuation() {
        assert!(typing_sound("abc", 3));
        assert!(!typing_sound("ab ", 3));
        assert!(!typing_sound("ab.", 3));
        assert!(!typing_sound("ab\n", 3));
        assert!(!typing_sound("ab\u{3000}", 3));
        assert!(!typing_sound("abc", 0));
    }

    #[test]
    fn start_poem_timeline_matches_source() {
        let poem = "аб\nв"; // 4 единицы → набор 0.48 с
        let d = duration(poem);
        assert!((d - (0.4 + 0.48 + 0.2 + 1.8)).abs() < 1e-5, "{d}");
        // `OnStart`: CanvasGroup alpha = 0, шум 0.2, текст пуст
        let a = frame(poem, 0.0);
        assert_eq!((a.canvas, a.chars, a.noise), (0.0, 0, 0.2));
        // fade 0.4 с InSine (медленный старт): на середине 1 − cos(π/4) ≈ 0.2929
        let mid = frame(poem, 0.2).canvas;
        assert!((mid - 0.292_893).abs() < 1e-4, "{mid}");
        assert_eq!(frame(poem, 0.4).canvas, 1.0);
        // печать линейна: 0.12 с на символ
        assert_eq!(frame(poem, 0.53).chars, 1);
        assert_eq!(frame(poem, 0.65).chars, 2);
        assert!(frame(poem, 0.5).typing);
        assert_eq!(frame(poem, 0.4 + 0.48).chars, 4);
        // шум 0.2→1 InExpo, затем держится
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
        assert!(clean_frame(0.7).canvas > 0.6 && clean_frame(0.7).canvas < 1.0, "{}", clean_frame(0.7).canvas);
        assert_eq!(clean_frame(CLEAN_FADE).canvas, 0.0);
        assert!(clean_frame(CLEAN_FADE).done && !clean_frame(1.39).done);
    }

    #[test]
    fn long_poem_does_not_stall() {
        // 30 копий «ааа…» из `Ending_Megaten`: набор заканчивается, кадр завершается
        let poem = "а".repeat(600);
        let d = duration(&poem);
        assert!((d - (0.4 + 600.0 * 0.12 + 2.0)).abs() < 1e-4, "{d}");
        assert!(!frame(&poem, d * 0.5).done);
        assert!(frame(&poem, d).done);
        assert_eq!(frame(&poem, d).chars, 600);
    }
}
