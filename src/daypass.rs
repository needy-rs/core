const SETUP: f32 = 0.0001;
const SCROLL_AT: f32 = SETUP + 0.4;
pub const NOTIFY_AT: f32 = SCROLL_AT + 0.4;
const RETURN_AT: f32 = NOTIFY_AT + 0.9;
const FADE_AT: f32 = RETURN_AT + 0.4;
pub const RELEASE_AT: f32 = FADE_AT + 0.4;
pub const TOTAL: f32 = RELEASE_AT + 0.2;

pub fn blocks_input(now: f32, day_start: Option<f32>, years_start: Option<f32>) -> bool {
    day_start.is_some_and(|start| now < start + RELEASE_AT)
        || years_start.is_some_and(|start| now < start + YEARS_CALLBACK)
}

pub const YEARS_TOTAL: f32 = 4.61;

pub const YEARS_CALLBACK: f32 = 4.41;

pub const COVER_SCALE: f32 = 1.096045;

pub const HEART_Y: f32 = 158.0;
pub const ARROW_Y: f32 = -286.2;

pub const HEART_SIZE: f32 = 70.0;

pub const SE_START: &str = "SE_piyo";

pub const SE_NOTIFICATION: &str = "SE_Notification";

pub const SE_YEARS: &str = "SE_renewal";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub alpha: f32,

    pub scroll: f32,

    pub arrow_dy: f32,

    pub label_day: i32,

    pub noise: f32,

    pub done: bool,
}

pub fn scroll_for(day: i32, part: i32) -> f32 {
    -188.0 * day as f32 - 48.0 * part as f32 - 75.200005
}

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

pub fn frame(_last_day: i32, day: i32, part: i32, t: f32) -> Frame {
    let prev_day = if part == 0 { day - 1 } else { day };
    let from = scroll_for(prev_day, 0).round_ties_even();
    let to = scroll_for(day, part);
    let mut f = Frame {
        alpha: 1.0,
        scroll: from,
        arrow_dy: 0.0,
        label_day: prev_day,
        noise: 0.02,
        done: false,
    };
    if t < SCROLL_AT {
        f.arrow_dy = -28.0 * out_quad((t - SETUP) / 0.4);
    } else if t < NOTIFY_AT {
        f.arrow_dy = -28.0;
        f.scroll = from + (to - from) * in_out_sine((t - SCROLL_AT) / 0.4);
    } else {
        f.arrow_dy = -28.0;
        f.scroll = to;
        f.label_day = day;
        if t >= RETURN_AT {
            f.arrow_dy = -28.0 + 28.0 * in_out_cubic((t - RETURN_AT) / 0.4);
        }
        if t >= RETURN_AT && t < RETURN_AT + 0.2 {
            f.noise = noise_to_one((t - RETURN_AT) / 0.2);
        } else if t >= RETURN_AT + 0.2 {
            f.noise = 1.0;
        }
        if t >= RELEASE_AT {
            f.alpha = 0.0;
            f.noise = 1.0 - out_expo((t - RELEASE_AT) / 0.2);
        } else if t >= FADE_AT {
            f.alpha = 1.0 - in_sine((t - FADE_AT) / 0.4);
        }
    }
    f.scroll = f.scroll.round_ties_even();
    let origin = if t < SCROLL_AT {
        ARROW_Y
    } else {
        ARROW_Y.round_ties_even()
    };
    f.arrow_dy = (origin + f.arrow_dy).round_ties_even() - ARROW_Y.round_ties_even();
    f.done = t >= TOTAL;
    if f.done {
        f.alpha = 0.0;
        f.noise = 0.0;
    }
    f
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearsFrame {
    pub alpha: f32,

    pub noise: f32,

    pub text: f32,

    pub done: bool,
}

pub fn years_frame(t: f32) -> YearsFrame {
    let mut y = YearsFrame {
        alpha: 1.0,
        noise: 0.02,
        text: 0.0,
        done: false,
    };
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
        y.text = 1.0;
        y.alpha = 1.0 - in_sine((t - 4.01) / 0.4);

        y.noise = 1.0;
    } else if t < YEARS_TOTAL {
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

pub fn years_label(base: &str, progress: f32, tick: u64) -> String {
    if progress <= 0.0 {
        return base.to_string();
    }
    let reveal = (out_quad(progress) * 4.0).round_ties_even() as usize;
    let mut out = String::with_capacity(4);
    for i in 0..4 {
        if i < reveal {
            out.push('?');
        } else {
            let h = tick
                .wrapping_mul(2_654_435_761)
                .wrapping_add((i as u64 + 1).wrapping_mul(97));
            out.push((b'0' + (h / 2 % 10) as u8) as char);
        }
    }
    out
}

pub const BAKES: [&str; 22] = [
    "荳?",
    "縺",
    "､莠",
    "後",
    "ｉ荳",
    "峨＞",
    "蝗",
    "帙",
    "ｈ",
    "莠",
    "斐",
    "←蜈",
    "ｭ縺?",
    "ｸ?",
    "＠蜈ｫ",
    "縺ｦ",
    "荵",
    "昴≠",
    "縲?",
    "≠蜉ｩ",
    "縺",
    "代※",
];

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
    fn horror_overnights_change_dates_before_releasing_input() {
        for (day, from, to) in [(26, -4775.0, -4963.0), (27, -4963.0, -5151.0)] {
            let sample = |t| frame(day - 1, day, 0, t);
            assert_eq!(sample(SCROLL_AT).scroll, from);
            assert_eq!(sample(0.8).label_day, day - 1);
            let notified = sample(NOTIFY_AT);
            assert_eq!((notified.label_day, notified.scroll), (day, to));
            assert!(blocks_input(2.5, Some(0.0), None));
            assert!(!blocks_input(RELEASE_AT, Some(0.0), None));
            let released = sample(RELEASE_AT);
            assert_eq!((released.label_day, released.alpha, released.noise), (day, 0.0, 1.0));
            assert!(sample(TOTAL).done);
        }
    }

    #[test]
    fn calendar_releases_input_while_noise_fades() {
        assert!(blocks_input(2.499, Some(0.0), None));
        assert!(blocks_input(2.5, Some(0.0), None));
        assert!(!blocks_input(RELEASE_AT, Some(0.0), None));
        assert!((RELEASE_AT - 2.5001).abs() < 1e-6);
        assert!(!frame(4, 5, 0, 2.7).done);
        assert!((TOTAL - 2.7001).abs() < 1e-6);
        assert!(frame(4, 5, 0, 2.6).noise > 0.0);
        assert!(blocks_input(4.409, None, Some(0.0)));
        assert!(!blocks_input(4.41, None, Some(0.0)));
        assert!(years_frame(4.51).noise > 0.0);
        assert!(blocks_input(5.0, Some(4.0), Some(0.0)));
    }

    #[test]
    fn elapsed_timeline_is_independent_of_sample_rate() {
        for steps in [&[1.0 / 60.0][..], &[0.5][..], &[0.017, 0.8, 0.031, 1.2][..]] {
            let mut elapsed = 0.0;
            let mut index = 0;
            while elapsed < 2.3 {
                assert!(!frame(4, 5, 0, elapsed).done);
                assert!(!years_frame(elapsed).done);
                elapsed = (elapsed + steps[index % steps.len()]).min(2.3);
                index += 1;
            }
            assert_eq!(frame(4, 5, 0, elapsed), frame(4, 5, 0, 2.3));
            assert_eq!(years_frame(elapsed), years_frame(2.3));
            while elapsed < YEARS_TOTAL + 0.5 {
                let day = frame(4, 5, 0, elapsed);
                let years = years_frame(elapsed);
                assert_eq!(day.done, elapsed >= TOTAL);
                assert_eq!(years.done, elapsed >= YEARS_TOTAL);
                if day.done {
                    assert_eq!((day.alpha, day.noise, day.label_day), (0.0, 0.0, 5));
                }
                if years.done {
                    assert_eq!((years.alpha, years.noise, years.text), (0.0, 0.0, 1.0));
                }
                elapsed += steps[index % steps.len()];
                index += 1;
            }
            assert!(frame(4, 5, 0, elapsed).done);
            assert!(years_frame(elapsed).done);
        }
    }

    #[test]
    fn skipped_notification_milestone_still_updates_calendar() {
        for elapsed in [NOTIFY_AT, 0.95, 1.6, TOTAL + 1.0] {
            let before = frame(4, 5, 0, NOTIFY_AT - 0.01);
            assert_eq!(before.label_day, 4);
            let after = frame(4, 5, 0, elapsed);
            assert_eq!(after.label_day, 5);
            assert_eq!(after.scroll, -1015.0);
        }
    }

    #[test]
    fn calendar_origin_depends_on_target_and_part() {
        for last in [1, 8, 24] {
            let overnight = frame(last, 10, 0, 0.0);
            assert_eq!((overnight.label_day, overnight.scroll), (9, -1767.0));
            let evening = frame(last, 10, 2, 0.0);
            assert_eq!((evening.label_day, evening.scroll), (10, -1955.0));
            assert_eq!(frame(last, 10, 2, NOTIFY_AT).scroll, -2051.0);
        }
    }

    #[test]
    fn calendar_snaps_local_motion_before_scaling() {
        assert_eq!(frame(4, 5, 0, 0.1).arrow_dy, -12.0);
        assert_eq!(frame(4, 5, 0, 0.05).arrow_dy, -7.0);
        assert_eq!(frame(4, 5, 0, 0.5).scroll, -855.0);
        assert_eq!(frame(4, 5, 0, 1.8).arrow_dy, -26.0);
        let released = frame(4, 5, 0, RELEASE_AT);
        assert_eq!((released.alpha, released.noise, released.done), (0.0, 1.0, false));
    }

    #[test]
    fn years_callback_precedes_completion_even_when_frames_skip() {
        let before = years_frame(YEARS_CALLBACK - 0.01);
        assert!(before.alpha > 0.0);
        assert!(!before.done);
        for elapsed in [YEARS_CALLBACK, YEARS_CALLBACK + 0.1] {
            let callback = years_frame(elapsed);
            assert_eq!((callback.alpha, callback.text), (0.0, 1.0));
            assert!(callback.noise > 0.0);
            assert!(!callback.done);
        }
        let stalled = years_frame(YEARS_TOTAL + 3.0);
        assert_eq!(
            (stalled.alpha, stalled.noise, stalled.text, stalled.done),
            (0.0, 0.0, 1.0, true)
        );
    }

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
        assert_eq!(SE_START, "SE_piyo");
        assert_eq!(SE_NOTIFICATION, "SE_Notification");
        assert!((NOTIFY_AT - 0.8001).abs() < 1e-6);
        assert_eq!(frame(24, 25, 0, 0.8).label_day, 24);
        assert_eq!(frame(24, 25, 0, NOTIFY_AT).label_day, 25);

        assert_eq!(SE_YEARS, "SE_renewal");
    }

    #[test]
    fn timeline_matches_original_sequence() {
        let a = frame(4, 5, 0, 0.0);
        assert_eq!((a.alpha, a.label_day, a.scroll, a.noise), (1.0, 4, -827.0, 0.02));
        let mid = frame(4, 5, 0, 0.6);
        assert!(
            mid.scroll < scroll_for(4, 0) && mid.scroll > scroll_for(5, 0),
            "календарь в пути: {}",
            mid.scroll
        );
        assert_eq!(mid.label_day, 4, "подпись меняется только после прокрутки");
        let b = frame(4, 5, 0, 1.0);
        assert_eq!((b.label_day, b.scroll), (5, -1015.0));
        let fade = frame(4, 5, 0, 2.3);
        assert!(fade.alpha < 1.0 && fade.alpha > 0.0);
        assert!(frame(4, 5, 0, TOTAL).done && !frame(4, 5, 0, 2.69).done);

        assert!(frame(4, 5, 0, 2.6).noise > 0.0 && !frame(4, 5, 0, 2.6).done);
        assert_eq!(frame(4, 5, 0, TOTAL).alpha, 0.0);
        assert_eq!(frame(4, 5, 0, TOTAL).noise, 0.0);
        assert_eq!(scroll_for(10, 2), -188.0 * 10.0 - 96.0 - 75.2);
    }

    #[test]
    fn arrow_uses_dotween_easings() {
        let d = frame(4, 5, 0, 0.2);
        assert!((d.arrow_dy + 21.0).abs() < 1e-4, "{}", d.arrow_dy);
        assert_eq!(frame(4, 5, 0, 0.4).arrow_dy, -28.0);

        let u = frame(4, 5, 0, 1.9);
        assert!((u.arrow_dy + 14.0).abs() < 1e-4, "{}", u.arrow_dy);
        assert_eq!(frame(4, 5, 0, 2.1).arrow_dy, 0.0);

        assert!((frame(4, 5, 0, 2.3001).alpha - 0.707_107).abs() < 1e-4);
    }

    #[test]
    fn noise_ramps_like_in_and_out_expo() {
        assert!((frame(4, 5, 0, 1.7).noise - 0.02).abs() < 1e-6);
        assert!(frame(4, 5, 0, 1.75).noise < 0.03, "InExpo медленно стартует");
        assert!(frame(4, 5, 0, 1.9).noise < 1.0);
        assert_eq!(frame(4, 5, 0, RETURN_AT + 0.2).noise, 1.0);
        assert_eq!(frame(4, 5, 0, 2.3).noise, 1.0);
        assert!(frame(4, 5, 0, 2.6).noise < 0.06, "OutExpo быстро гаснет");
    }

    #[test]
    fn heart_scrolls_with_calendar() {
        assert_eq!(heart_x(scroll_for(4, 0)), scroll_for(4, 0) + 64.0);

        let step = 188.0 * COVER_SCALE;
        assert!((step - 206.05646).abs() < 0.01, "{step}");

        let x4 = 960.0 + heart_x(scroll_for(4, 0)) * COVER_SCALE;
        let x5 = 960.0 + heart_x(scroll_for(5, 0)) * COVER_SCALE;
        assert!((x4 - 123.5).abs() < 0.1, "{x4}");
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

        assert_eq!(years_frame(4.2).noise, 1.0);
        assert_eq!(years_frame(YEARS_CALLBACK).alpha, 0.0);
        assert_eq!(years_frame(YEARS_CALLBACK).noise, 1.0);
        assert!(
            years_frame(4.51).noise > 0.0 && years_frame(4.51).noise < 0.06,
            "OutExpo"
        );
        assert!(!years_frame(4.6).done && years_frame(YEARS_TOTAL).done);
        assert_eq!(years_frame(YEARS_TOTAL).alpha, 0.0);
        assert_eq!(years_frame(YEARS_TOTAL).noise, 0.0);
    }

    #[test]
    fn daypass_frames_are_pure_and_reset_between_days() {
        for day in 2..=30 {
            let prev = day - 1;
            for k in 0..=30 {
                let t = k as f32 * 0.09;
                let a = frame(prev, day, 0, t);
                let b = frame(prev, day, 0, t);
                assert_eq!(a, b, "дрейф кадра day {day} t {t}");
            }

            let done = frame(prev, day, 0, TOTAL);
            assert_eq!((done.alpha, done.noise, done.done), (0.0, 0.0, true));
            assert_eq!(frame(prev, day, 0, 0.0), frame(prev, day, 0, 0.0));
        }

        let mut prev = scroll_for(1, 0);
        for day in 2..=30 {
            let cur = scroll_for(day, 0);
            assert!((prev - cur - 188.0).abs() < 1e-3, "day {day}: {prev} -> {cur}");
            prev = cur;
        }
    }

    #[test]
    fn years_label_scrambles_numerals() {
        assert_eq!(years_label("DAY 29", 0.0, 7), "DAY 29");
        assert_eq!(years_label("DAY 29", 1.0, 7), "????");
        let half = years_label("DAY 29", 0.5, 7);
        assert_eq!(half.len(), 4);
        assert!(half.starts_with("???"), "{half}");
        assert!(half[3..].chars().all(|c| c.is_ascii_digit()), "{half}");
        assert_eq!(years_label("DAY 29", 0.65, 7), "????");

        assert_ne!(years_label("DAY 29", 0.1, 1), years_label("DAY 29", 0.1, 2));
    }
}
