use macroquad::prelude::*;
use super::get_time;
use needy::{daypass, game::Game, scene::{self, CANVAS_W}, status::StatusType, stream::Lang};
use super::{fonts::FONT, textures::TexCache};
#[cfg(not(target_os = "android"))]
use super::fonts::{measure_advance, text};
#[cfg(target_os = "android")]
use super::fonts::{calendar_text as text, calendar_width as measure_advance};
#[cfg(target_os = "android")]
use super::data_dir;


fn notify_once(t: f32, notified: &mut bool, sounds: &mut Vec<String>) {
    if !*notified && t >= daypass::NOTIFY_AT {
        *notified = true;
        sounds.push(daypass::SE_NOTIFICATION.into());
    }
}

fn date_positions(scroll: f32, day: i32) -> (f32, f32) {
    let center = daypass::heart_x(scroll) + 188.0 * day as f32;
    let half_width = if day <= 2 { 64.0 } else { 65.0 };
    (center, center - half_width + 60.0)
}

fn heading_metrics(lang: Lang) -> (f32, f32) {
    match lang {
        Lang::Ru => (60.0, -178.0 + 18.0),
        _ => (70.0, -178.0 + 35.0),
    }
}

fn arrow_metrics(arrow_dy: f32, alpha: f32) -> (f32, Color) {
    let y = daypass::ARROW_Y.round_ties_even() + arrow_dy;
    (64.0 - 25.0 - y, Color::new(1.0, 1.0, 1.0, alpha))
}

fn draw_heading_and_arrow(label: &str, arrow_dy: f32, alpha: f32, k: f32) {
    let sc = daypass::COVER_SCALE * k;
    let (size, baseline) = heading_metrics(needy::settings::current_lang());
    let width = FONT.with(|ft| measure_advance(label, ft.borrow().as_ref(), size * sc));
    let (arrow_baseline, color) = arrow_metrics(arrow_dy, alpha);
    text(label, (CANVAS_W * k - width) / 2.0, 540.0 * k + baseline * sc, size * sc, color);
    let asz = 64.0 * sc;
    let aw = FONT.with(|ft| measure_advance("▲", ft.borrow().as_ref(), asz));
    text("▲", (CANVAS_W * k - aw) / 2.0, 540.0 * k + arrow_baseline * sc, asz, color);
}

fn draw_cover(alpha: f32) {
    let color = Color::new(37.0 / 255.0, 35.0 / 255.0, 43.0 / 255.0, alpha);
    draw_rectangle(super::cover_left(), 0.0, screen_width(), screen_height(), color);
}

pub(super) fn draw_calendar(
    daypass: &mut Option<(i32, i32, i32, f32, bool)>,
    yearspass: &mut Option<(i32, f32, bool)>,
    horror_bakes: &mut Option<Vec<String>>,
    g: &mut Game,
    tex: &TexCache,
    want_se: &mut Vec<String>,
    frame: u64,
    k: f32,
) -> f32 {
    let mut daypass_noise = 0.0_f32;
    if let Ok(d) = std::env::var("NEEDY_DAYPASS_DEMO") {
        if frame == 10 && daypass.is_none() {
            if let Ok(d) = d.parse::<i32>() {
                *daypass = Some((d - 1, d, 0, get_time() as f32, false));
                want_se.push(daypass::SE_START.into());
            }
        }
    }
    #[cfg(target_os = "android")]
    if frame == 30 && daypass.is_none() && data_dir().join("daypass_demo").exists() {
        *daypass = Some((4, 5, 0, get_time() as f32, false));
        want_se.push(daypass::SE_START.into());
    }

    if let Some((prev, day, part, t0, mut notified)) = *daypass {
        let t = get_time() as f32 - t0;
        let f = needy::daypass::frame(prev, day, part, t);
        notify_once(t, &mut notified, want_se);
        *daypass = if f.done { None } else { Some((prev, day, part, t0, notified)) };
        let a = f.alpha;
        let left = super::cover_left();
        draw_cover(a);
        let sc = needy::daypass::COVER_SCALE * k;
        let label = scene::day_text(f.label_day, false);

        if g.flags.is_horror && horror_bakes.is_none() {
            *horror_bakes = Some(needy::daypass::horror_calendar(g.status.get(StatusType::DayIndex) as u32));
        }
        for i in 1..=30 {
            let (center, markers) = date_positions(f.scroll, i);
            let cx = 960.0 * k + center * sc;
            let screen_x = cx - left;
            if screen_x < -200.0 * k || screen_x > screen_width() + 200.0 * k { continue; }
            let n = if g.flags.is_horror {
                horror_bakes.as_ref().and_then(|b| b.get((i - 1) as usize)).cloned().unwrap_or_else(|| i.to_string())
            } else {
                i.to_string()
            };
            let nsz = 64.0 * sc;
            let nw = FONT.with(|ft| measure_advance(&n, ft.borrow().as_ref(), nsz));
            let row_y = 540.0 * k + daypass::HEART_Y * sc;
            text(&n, cx - nw / 2.0, row_y + 32.0 * sc, nsz, Color::new(1.0, 1.0, 1.0, a));
            let gray = 142.0 / 255.0;
            for j in 0..3 {
                let x = 960.0 * k + (markers + j as f32 * 2.0 * 24.0 * 1.012) * sc;
                text("▶", x, row_y + 80.0 * sc, 24.0 * sc, Color::new(gray, gray, gray, a));
            }
        }

        if let Some(Some(t)) = tex.get("icon_pinkheart.png") {
            let hs = needy::daypass::HEART_SIZE * sc;
            let hx = (960.0 + needy::daypass::heart_x(f.scroll) * needy::daypass::COVER_SCALE) * k;
            let hy = (540.0 + needy::daypass::HEART_Y * needy::daypass::COVER_SCALE) * k;
            draw_texture_ex(t, hx - hs / 2.0, hy - hs / 2.0, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(hs, hs)), ..Default::default() });
        }
        draw_heading_and_arrow(&label, f.arrow_dy, a, k);

        daypass_noise = daypass_noise.max(f.noise);
    }

    if let Some((prev, t0, back)) = *yearspass {
        let t = get_time() as f32 - t0;
        let y = needy::daypass::years_frame(t);


        if t >= needy::daypass::YEARS_CALLBACK && g.status.get(StatusType::DayIndex) != 100 {
            g.status.set(StatusType::DayIndex, 100);
        }
        if y.done { *yearspass = None; } else { *yearspass = Some((prev, t0, back)); }
        let label = needy::daypass::years_label(&scene::day_text(prev, false), y.text, frame);
        draw_cover(y.alpha);
        draw_heading_and_arrow(&label, 0.0, y.alpha, k);
        daypass_noise = daypass_noise.max(y.noise);
    }
    daypass_noise
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_years_arrow_stays_at_rest_and_fades_with_heading() {
        for (t, alpha) in [(0.0, 0.5), (2.0, 1.0), (4.21, 0.707107), (daypass::YEARS_TOTAL + 1.0, 0.0)] {
            let (baseline, color) = arrow_metrics(0.0, daypass::years_frame(t).alpha);
            assert_eq!(baseline, 325.0);
            assert_eq!((color.r, color.g, color.b), (1.0, 1.0, 1.0));
            assert!((color.a - alpha).abs() < 1e-5);
        }
        let moving = daypass::frame(4, 5, 0, daypass::NOTIFY_AT);
        assert_eq!(arrow_metrics(moving.arrow_dy, moving.alpha).0, 353.0);
    }

    #[test]
    fn calendar_dates_and_markers_follow_scene_anchors() {
        assert_eq!(date_positions(0.0, 1), (252.0, 248.0));
        assert_eq!(date_positions(0.0, 2), (440.0, 436.0));
        assert_eq!(date_positions(0.0, 3), (628.0, 623.0));
        assert_eq!(date_positions(0.0, 30), (5704.0, 5699.0));
        for day in [25, 26] {
            let f = daypass::frame(day - 1, day, 0, daypass::NOTIFY_AT);
            assert_eq!(date_positions(f.scroll, day), (-11.0, -16.0));
        }
        assert_eq!(heading_metrics(Lang::En), (70.0, -143.0));
        assert_eq!(heading_metrics(Lang::Ru), (60.0, -160.0));
    }

    #[test]
    fn calendar_notification_fires_once_even_after_a_stall() {
        let mut sounds = Vec::new();
        for first in [daypass::NOTIFY_AT, daypass::TOTAL + 1.0] {
            let mut notified = false;
            notify_once(0.8, &mut notified, &mut sounds);
            assert!(!notified);
            notify_once(first, &mut notified, &mut sounds);
            assert!(notified);
            notify_once(first + 0.1, &mut notified, &mut sounds);
        }
        assert_eq!(sounds, ["SE_Notification", "SE_Notification"]);
    }
}
