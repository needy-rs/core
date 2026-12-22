use macroquad::prelude::*;
use super::get_time;
use needy::{game::Game, scene::{self, CANVAS_W}, status::StatusType};
use super::{fonts::FONT, textures::TexCache};
#[cfg(not(target_os = "android"))]
use super::fonts::{measure_advance, text};
#[cfg(target_os = "android")]
use super::fonts::{calendar_text as text, calendar_width as measure_advance};
#[cfg(target_os = "android")]
use super::data_dir;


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
            if let Ok(d) = d.parse::<i32>() { *daypass = Some((d - 1, d, 0, get_time() as f32, false)); }
        }
    }
    #[cfg(target_os = "android")]
    if frame == 30 && daypass.is_none() && data_dir().join("daypass_demo").exists() {
        *daypass = Some((4, 5, 0, get_time() as f32, false));
    }

    if let Some((prev, day, part, t0, mut notified)) = *daypass {
        let t = get_time() as f32 - t0;
        let f = needy::daypass::frame(prev, day, part, t);
        if t >= needy::daypass::NOTIFY_AT && !notified { notified = true; want_se.push(needy::daypass::SE_NOTIFICATION.into()); }
        *daypass = if f.done { None } else { Some((prev, day, part, t0, notified)) };
        let a = f.alpha;
        let left = super::cover_left();
        draw_rectangle(left, 0.0, screen_width(), screen_height(), Color::new(0.145, 0.137, 0.169, a));
        let sc = needy::daypass::COVER_SCALE * k;
        let label = scene::day_text(f.label_day, false);
        let size = 170.0 * k;
        let w = FONT.with(|ft| measure_advance(&label, ft.borrow().as_ref(), size));
        text(&label, (CANVAS_W * k - w) / 2.0, (540.0 - 178.0 * needy::daypass::COVER_SCALE) * k + size * 0.35, size, Color::new(1.0, 1.0, 1.0, a));



        if g.flags.is_horror && horror_bakes.is_none() {
            *horror_bakes = Some(needy::daypass::horror_calendar(g.status.get(StatusType::DayIndex) as u32));
        }
        for i in 1..=30 {
            let cx = (960.0 + (f.scroll + 252.0 + 188.0 * (i as f32 - 1.0)) * needy::daypass::COVER_SCALE) * k;
            let screen_x = cx - left;
            if screen_x < -200.0 * k || screen_x > screen_width() + 200.0 * k { continue; }
            let n = if g.flags.is_horror {
                horror_bakes.as_ref().and_then(|b| b.get((i - 1) as usize)).cloned().unwrap_or_else(|| i.to_string())
            } else {
                i.to_string()
            };
            let nsz = 90.0 * k;
            let nw = FONT.with(|ft| measure_advance(&n, ft.borrow().as_ref(), nsz));
            let cur = i == f.label_day;
            let number_y = (540.0 + needy::daypass::HEART_Y * needy::daypass::COVER_SCALE) * k + nsz * 0.35;
            text(&n, cx - nw / 2.0, number_y, nsz, Color::new(1.0, 1.0, 1.0, a * if cur { 1.0 } else { 0.45 }));
            let arrow = "▶ ▶ ▶";
            let asz = 28.0 * k;
            let aw = FONT.with(|ft| measure_advance(arrow, ft.borrow().as_ref(), asz));
            let arrow_a = a * if cur { 1.0 } else { 0.55 };
            text(arrow, cx - aw / 2.0, number_y + 30.0 * k, asz, Color::new(0.60, 0.60, 0.60, arrow_a));
        }

        if let Some(Some(t)) = tex.get("icon_pinkheart.png") {
            let hs = needy::daypass::HEART_SIZE * sc;
            let hx = (960.0 + needy::daypass::heart_x(f.scroll) * needy::daypass::COVER_SCALE) * k;
            let hy = (540.0 + needy::daypass::HEART_Y * needy::daypass::COVER_SCALE) * k;
            draw_texture_ex(t, hx - hs / 2.0, hy - hs / 2.0, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(hs, hs)), ..Default::default() });
        }
        let asz = 60.0 * k;
        let aw = FONT.with(|ft| measure_advance("▲", ft.borrow().as_ref(), asz));
        let arrow_y = needy::daypass::ARROW_Y.round_ties_even() + f.arrow_dy;
        text("▲", (CANVAS_W * k - aw) / 2.0, (540.0 - arrow_y * needy::daypass::COVER_SCALE) * k, asz, Color::new(1.0, 1.0, 1.0, a));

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
        draw_rectangle(super::cover_left(), 0.0, screen_width(), screen_height(), Color::new(0.145, 0.137, 0.169, y.alpha));
        let size = 170.0 * k;
        let w = FONT.with(|ft| measure_advance(&label, ft.borrow().as_ref(), size));
        text(&label, (CANVAS_W * k - w) / 2.0, (540.0 - 178.0 * needy::daypass::COVER_SCALE) * k + size * 0.35, size, Color::new(1.0, 1.0, 1.0, y.alpha));
        daypass_noise = daypass_noise.max(y.noise);
    }
    daypass_noise
}
