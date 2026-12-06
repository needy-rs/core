//! Заставка смены дня (`DayPassing2D.dayPass`) и «годы» (`DayPassing2D.yearsPass`):
//! тёмное покрытие, «DAY N», календарь с прокруткой, стрелка и сердечко, шум (Volume `Noise`).

/// Длительность заставки смены дня. После затухания (2.1–2.5 с) DOTween ещё 0.2 с гасит
/// вес шума (`Noise.weight` 1→0), поэтому конец — 2.7 с, а не 2.5.
pub const TOTAL: f32 = 2.7;

/// Длительность `yearsPass`: 0.01 (фейд 0.5→1) + 4 с `DOText("????")` + 0.4 с затухания,
/// затем ещё 0.2 с гасится `Noise` (последний `Join` идёт уже после `AppendCallback`).
pub const YEARS_TOTAL: f32 = 4.61;
/// Момент `AppendCallback` в `yearsPass`: конец затухания и `UpdateStatusToNumber(DayIndex, 100)`.
pub const YEARS_CALLBACK: f32 = 4.41;

/// Эффективный масштаб содержимого `DayPassingCover` на холсте: корень `DayPassing2D` имеет
/// `scale 0.009259259` (как 2D-окна: `×100 = 0.926`), а сам `DayPassingCover` — ещё `1.096045`,
/// чтобы перекрыть кадр камеры (`orthographic size 5.4`, высота 10.8 при корне 10).
pub const COVER_SCALE: f32 = 0.926 * 1.096045;
/// Высота сердечка и номеров от центра холста: `Calender` стоит на `y=-158`, а `icon_pinkheart`
/// и номера `Day` привязаны к верху ленты (`anchor 0,1`), поэтому их центр — та же `y=-158`.
pub const HEART_Y: f32 = 158.0;
/// Размер сердечка в единицах холста: спрайт `icon_pinkheart` 14×14 при `localScale 5` = 70.
/// (`RectTransform` 64×64 у `SpriteRenderer` в режиме `Simple` не используется.)
pub const HEART_SIZE: f32 = 70.0;

/// `AudioManager.PlaySeByType(SoundType.SE_piyo)` в `OnStart` смены дня.
pub const SE_START: &str = "SE_piyo";
/// `SE_Notification` — после прокрутки календаря, когда подпись дня уже новая.
pub const SE_NOTIFICATION: &str = "SE_Notification";
/// Момент `SE_Notification` (конец прокрутки 0.4 + 0.4 с).
pub const NOTIFY_AT: f32 = 0.8;
/// `SE_renewal` в начале `yearsPass`.
pub const SE_YEARS: &str = "SE_renewal";

/// Параметры одного кадра заставки.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Прозрачность покрытия, текстов и сердечка (`_spriteFader`/`_tmpFader`).
    pub alpha: f32,
    /// Локальный сдвиг `Calender` по X (`CalendarScroll`).
    pub scroll: f32,
    /// Сдвиг стрелки по Y относительно исходного положения.
    pub arrow_dy: f32,
    /// Номер дня в крупной подписи.
    pub label_day: i32,
    /// Вес Volume `Noise` (`DayPassing2D.Noise.weight`).
    pub noise: f32,
    /// Конец заставки.
    pub done: bool,
}

/// Сдвиг календаря для дня и части дня (`-188·день - 48·часть - 75.2`).
pub fn scroll_for(day: i32, part: i32) -> f32 {
    -188.0 * day as f32 - 48.0 * part as f32 - 75.2
}

/// Центр сердечка по X относительно центра холста. `CalendarScroll` двигает `Calender` в
/// абсолютную позицию `scroll`, а `icon_pinkheart` — его ребёнок с `localPosition.x = 64`.
pub fn heart_x(scroll: f32) -> f32 {
    scroll + 64.0
}

fn in_sine(x: f32) -> f32 {
    1.0 - (x.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).cos()
}

fn out_quad(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

fn in_out_sine(x: f32) -> f32 {
    -((std::f32::consts::PI * x.clamp(0.0, 1.0)).cos() - 1.0) / 2.0
}

fn in_out_cubic(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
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

fn noise_to_one(p: f32) -> f32 {
    0.02 + (1.0 - 0.02) * in_expo(p)
}

/// Кадр смены дня в момент `t` секунд (`DayPassing2D.dayPass`):
/// стрелка вниз 0.4 с (`OutQuad`), календарь едет к новому дню 0.4 с (`InOutSine`), подпись меняется,
/// пауза 0.9 с, шум 0.02→1 (`InExpo`, 0.2 с) и стрелка вверх 0.4 с (`InOutCubic`),
/// затухание 0.4 с (`InSine`), затем шум 1→0 (0.2 с, `OutExpo`).
pub fn frame(prev_day: i32, day: i32, part: i32, t: f32) -> Frame {
    let from = scroll_for(prev_day, 0);
    let to = scroll_for(day, part);
    let mut f = Frame { alpha: 1.0, scroll: from, arrow_dy: 0.0, label_day: prev_day, noise: 0.02, done: false };
    if t < 0.4 {
        f.arrow_dy = -28.0 * out_quad(t / 0.4);
    } else if t < 0.8 {
        f.arrow_dy = -28.0;
        f.scroll = from + (to - from) * in_out_sine((t - 0.4) / 0.4);
    } else {
        f.arrow_dy = -28.0;
        f.scroll = to;
        f.label_day = day;
        if t >= 1.7 {
            f.arrow_dy = -28.0 + 28.0 * in_out_cubic((t - 1.7) / 0.4);
        }
        if t >= 1.7 && t < 1.9 {
            f.noise = noise_to_one((t - 1.7) / 0.2);
        } else if t >= 1.9 {
            f.noise = 1.0;
        }
        if t >= 2.5 {
            f.alpha = 0.0;
            f.noise = 1.0 - out_expo((t - 2.5) / 0.2);
        } else if t >= 2.1 {
            f.alpha = 1.0 - in_sine((t - 2.1) / 0.4);
        }
    }
    f.done = t >= TOTAL;
    if f.done {
        f.alpha = 0.0;
        f.noise = 0.0;
    }
    f
}

/// Кадр `yearsPass` (заставка «годы»): подпись `DayText(day-1)` превращается в `????`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearsFrame {
    /// Прозрачность покрытия и текста.
    pub alpha: f32,
    /// Вес Volume `Noise`.
    pub noise: f32,
    /// Прогресс `DOText("????", 4f)`: 0 — старый день, 1 — «????».
    pub text: f32,
    /// Конец заставки.
    pub done: bool,
}

/// Кадр «годов» в момент `t` секунд.
pub fn years_frame(t: f32) -> YearsFrame {
    let mut y = YearsFrame { alpha: 1.0, noise: 0.02, text: 0.0, done: false };
    if t < 0.01 {
        y.alpha = 0.5 + 0.5 * in_sine(t / 0.01);
    } else if t < 4.01 {
        y.text = (t - 0.01) / 4.0;
        if t < 0.21 {
            y.noise = noise_to_one((t - 0.01) / 0.2);
        } else {
            y.noise = 1.0;
        }
    } else if t < YEARS_CALLBACK {
        // `Append(DayView.DOText("????", 4f))` закончился, идёт `Append(fade 0, 0.4, InSine)`.
        y.text = 1.0;
        y.alpha = 1.0 - in_sine((t - 4.01) / 0.4);
        // `AppendCallback` ещё не сработал: последний `Join(Noise OutExpo)` стартует только после него.
        y.noise = 1.0;
    } else if t < YEARS_TOTAL {
        // `Join` после `AppendCallback` ставит `Noise` на время callback (4.41), поэтому шум
        // гаснет 4.41→4.61, уже когда покрытие прозрачно.
        y.text = 1.0;
        y.alpha = 0.0;
        y.noise = 1.0 - out_expo((t - YEARS_CALLBACK) / 0.2);
    } else {
        y.alpha = 0.0;
        y.noise = 0.0;
        y.text = 1.0;
    }
    y.done = t >= YEARS_TOTAL;
    y
}

/// Строка `DOText("????", 4f, richTextEnabled: false, ScrambleMode.Numerals)`.
/// `base` — текущая подпись до твина; непроявленные символы — случайные цифры (`tick` — кадр).
pub fn years_label(base: &str, progress: f32, tick: u64) -> String {
    if progress <= 0.0 {
        return base.to_string();
    }
    let reveal = (progress.clamp(0.0, 1.0) * 4.0) as usize;
    let mut out = String::with_capacity(4);
    for i in 0..4 {
        if i < reveal {
            out.push('?');
        } else {
            let h = tick.wrapping_mul(2_654_435_761).wrapping_add((i as u64 + 1).wrapping_mul(97));
            out.push((b'0' + (h / 2 % 10) as u8) as char);
        }
    }
    out
}

/// `DayBaketter.bakes` (decomp/ngov3/DayBaketter.cs): «китайский мусор», которым в хорроре
/// подменяются номера дней календаря заставки.
pub const BAKES: [&str; 22] = [
    "荳?", "縺", "､莠", "後", "ｉ荳", "峨＞", "蝗", "帙", "ｈ", "莠",
    "斐", "←蜈", "ｭ縺?", "ｸ?", "＠蜈ｫ", "縺ｦ", "荵", "昴≠", "縲?", "≠蜉ｩ",
    "縺", "代※",
];

/// Подписи 30 `DayBaketter` (по одной на день календаря). В оригинале `Random.Range` вызывается
/// один раз при включении `isHorror`; порт строит их детерминированно и кэширует у вызывающего,
/// чтобы текст не мигал между кадрами.
pub fn horror_calendar(seed: u32) -> Vec<String> {
    let mut s = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) | 1;
    (0..30)
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            BAKES[((s >> 8) as usize) % BAKES.len()].to_string()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horror_calendar_uses_bakes_and_is_stable() {
        let a = horror_calendar(25);
        let b = horror_calendar(25);
        assert_eq!(a, b, "детерминизм: без мигания между кадрами");
        assert_eq!(a.len(), 30);
        assert!(a.iter().all(|s| BAKES.contains(&s.as_str())), "{a:?}");
        assert_ne!(a, horror_calendar(26), "разные дни дают разные наборы");
    }

    #[test]
    fn sounds_match_day_passing_source() {
        // `dayPass`: SE_piyo в OnStart, SE_Notification после прокрутки календаря
        assert_eq!(SE_START, "SE_piyo");
        assert_eq!(SE_NOTIFICATION, "SE_Notification");
        assert_eq!(NOTIFY_AT, 0.8);
        // `yearsPass`: SE_renewal до запуска последовательности
        assert_eq!(SE_YEARS, "SE_renewal");
    }

    #[test]
    fn timeline_matches_original_sequence() {
        let a = frame(4, 5, 0, 0.0);
        assert_eq!((a.alpha, a.label_day, a.scroll, a.noise), (1.0, 4, scroll_for(4, 0), 0.02));
        let mid = frame(4, 5, 0, 0.6);
        assert!(mid.scroll < scroll_for(4, 0) && mid.scroll > scroll_for(5, 0), "календарь в пути: {}", mid.scroll);
        assert_eq!(mid.label_day, 4, "подпись меняется только после прокрутки");
        let b = frame(4, 5, 0, 1.0);
        assert_eq!((b.label_day, b.scroll), (5, scroll_for(5, 0)));
        let fade = frame(4, 5, 0, 2.3);
        assert!(fade.alpha < 1.0 && fade.alpha > 0.0);
        assert!(frame(4, 5, 0, TOTAL).done && !frame(4, 5, 0, 2.69).done);
        // после затухания вес шума ещё 0.2 с падает до 0 (последний Append в `dayPass`)
        assert!(frame(4, 5, 0, 2.6).noise > 0.0 && !frame(4, 5, 0, 2.6).done);
        assert_eq!(frame(4, 5, 0, TOTAL).alpha, 0.0);
        assert_eq!(frame(4, 5, 0, TOTAL).noise, 0.0);
        assert_eq!(scroll_for(10, 2), -188.0 * 10.0 - 96.0 - 75.2);
    }

    #[test]
    fn arrow_uses_dotween_easings() {
        // вниз: 0.2 с — половина, OutQuad(0.5) = 0.75 → dy = -21
        let d = frame(4, 5, 0, 0.2);
        assert!((d.arrow_dy + 21.0).abs() < 1e-4, "{}", d.arrow_dy);
        assert_eq!(frame(4, 5, 0, 0.4).arrow_dy, -28.0);
        // вверх с 1.7 с, InOutCubic(0.5) = 0.5 → dy = -14
        let u = frame(4, 5, 0, 1.9);
        assert!((u.arrow_dy + 14.0).abs() < 1e-4, "{}", u.arrow_dy);
        assert_eq!(frame(4, 5, 0, 2.1).arrow_dy, 0.0);
        // затухание InSine: на середине 1 - sin(π/4) ≈ 0.2929
        assert!((frame(4, 5, 0, 2.3).alpha - 0.707_107).abs() < 1e-4);
    }

    #[test]
    fn noise_ramps_like_in_and_out_expo() {
        assert!((frame(4, 5, 0, 1.7).noise - 0.02).abs() < 1e-6);
        assert!(frame(4, 5, 0, 1.75).noise < 0.03, "InExpo медленно стартует");
        assert!((frame(4, 5, 0, 1.9).noise - 1.0).abs() < 1e-5);
        assert_eq!(frame(4, 5, 0, 2.3).noise, 1.0);
        assert!(frame(4, 5, 0, 2.6).noise < 0.06, "OutExpo быстро гаснет");
    }

    #[test]
    fn heart_scrolls_with_calendar() {
        // сердце — ребёнок `CalenderScroll` с local x=64: центр = scroll + 64
        assert_eq!(heart_x(scroll_for(4, 0)), scroll_for(4, 0) + 64.0);
        // номер дня — та же лента: шаг 188 локальных единиц, на холсте — с масштабом cover
        let step = 188.0 * COVER_SCALE;
        assert!((step - 190.81).abs() < 0.01, "{step}");
        // на дне 4 сердце ещё видно, на дне 5 уходит за левый край
        let x4 = 960.0 + heart_x(scroll_for(4, 0)) * COVER_SCALE;
        let x5 = 960.0 + heart_x(scroll_for(5, 0)) * COVER_SCALE;
        assert!(x4 > 180.0 && x4 < 190.0, "{x4}");
        assert!(x5 < 0.0, "{x5}");
        assert_eq!(HEART_SIZE, 70.0);
        assert_eq!(HEART_Y, 158.0);
    }

    #[test]
    fn years_pass_timeline() {
        let a = years_frame(0.0);
        assert_eq!((a.alpha, a.text, a.done), (0.5, 0.0, false));
        assert_eq!(years_frame(0.01).alpha, 1.0);
        assert!(years_frame(0.11).noise < 0.06, "шум 0.02→1 InExpo");
        assert!((years_frame(0.21).noise - 1.0).abs() < 1e-5);
        assert!((years_frame(2.0).text - 0.4975).abs() < 1e-4);
        assert_eq!(years_frame(4.01).text, 1.0);
        assert!(years_frame(4.2).alpha < 1.0 && years_frame(4.2).alpha > 0.0);
        // шум держится на 1 всё затухание покрытия: `Join(Noise OutExpo)` стартует после callback
        assert_eq!(years_frame(4.2).noise, 1.0);
        assert_eq!(years_frame(YEARS_CALLBACK).alpha, 0.0);
        assert_eq!(years_frame(YEARS_CALLBACK).noise, 1.0);
        assert!(years_frame(4.51).noise > 0.0 && years_frame(4.51).noise < 0.06, "OutExpo");
        assert!(!years_frame(4.6).done && years_frame(YEARS_TOTAL).done);
        assert_eq!(years_frame(YEARS_TOTAL).alpha, 0.0);
        assert_eq!(years_frame(YEARS_TOTAL).noise, 0.0);
    }

    #[test]
    fn daypass_frames_are_pure_and_reset_between_days() {
        // Заставка не хранит состояния: кадр зависит только от (prev, day, part, t).
        for day in 2..=30 {
            let prev = day - 1;
            for k in 0..=30 {
                let t = k as f32 * 0.09;
                let a = frame(prev, day, 0, t);
                let b = frame(prev, day, 0, t);
                assert_eq!(a, b, "дрейф кадра day {day} t {t}");
            }
            // после конца — прозрачность/шум ровно ноль, следующий день стартует с чистого листа
            let done = frame(prev, day, 0, TOTAL);
            assert_eq!((done.alpha, done.noise, done.done), (0.0, 0.0, true));
            assert_eq!(frame(prev, day, 0, 0.0), frame(prev, day, 0, 0.0));
        }
        // Календарь — линейная лента: шаг дня ровно 188, части — 48 (без накопления ошибки).
        let mut prev = scroll_for(1, 0);
        for day in 2..=30 {
            let cur = scroll_for(day, 0);
            assert!((prev - cur - 188.0).abs() < 1e-3, "day {day}: {prev} -> {cur}");
            prev = cur;
        }
    }

    #[test]
    fn years_label_scrambles_numerals() {        assert_eq!(years_label("DAY 29", 0.0, 7), "DAY 29");
        assert_eq!(years_label("DAY 29", 1.0, 7), "????");
        let half = years_label("DAY 29", 0.5, 7);
        assert_eq!(half.len(), 4);
        assert!(half.starts_with("??"), "{half}");
        assert!(half[2..].chars().all(|c| c.is_ascii_digit()), "{half}");
        // разные кадры — разные цифры (пока символ не проявлен)
        assert_ne!(years_label("DAY 29", 0.1, 1), years_label("DAY 29", 0.1, 2));
    }
}
