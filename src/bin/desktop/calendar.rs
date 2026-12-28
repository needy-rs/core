#[cfg(target_os = "android")]
use super::data_dir;
#[cfg(target_os = "android")]
use super::fonts::{calendar_text as text, calendar_width as measure_advance};
#[cfg(not(target_os = "android"))]
use super::fonts::{measure_advance, text};
use super::get_time;
use super::{fonts::FONT, textures::TexCache};
use macroquad::prelude::*;
use needy::{
    daypass,
    game::Game,
    scene::{self, CANVAS_W},
    status::StatusType,
    stream::Lang,
};

#[derive(serde::Deserialize)]
struct BitmapFont {
    atlas: String,
    point: f32,
    glyphs: std::collections::HashMap<char, [f32; 7]>,
    #[serde(skip)]
    texture: Option<Texture2D>,
}

impl BitmapFont {
    fn load_texture(&mut self) {
        let Ok(bytes) = super::read_asset(&format!("assets/scene/{}", self.atlas)) else {
            return;
        };
        let Ok(image) = image::load_from_memory(&bytes) else {
            return;
        };
        let rgba = image.to_rgba8();
        let pixels: Vec<_> = rgba
            .as_raw()
            .chunks_exact(4)
            .flat_map(|p| [255, 255, 255, p[3]])
            .collect();
        let texture = Texture2D::from_rgba8(rgba.width() as u16, rgba.height() as u16, &pixels);
        texture.set_filter(FilterMode::Nearest);
        self.texture = Some(texture);
    }

    fn width(&self, label: &str, size: f32) -> Option<f32> {
        label
            .chars()
            .try_fold(0.0, |w, c| Some(w + self.glyphs.get(&c)?[6] * size / self.point))
    }

    fn draw(&self, label: &str, center: f32, baseline: f32, size: f32, color: Color) {
        let (Some(tex), Some(width)) = (&self.texture, self.width(label, size)) else {
            let width = FONT.with(|ft| measure_advance(label, ft.borrow().as_ref(), size));
            text(label, center - width / 2.0, baseline, size, color);
            return;
        };
        let mut x = center - width / 2.0;
        let scale = size / self.point;
        for ch in label.chars() {
            let [u, v, w, h, bx, by, advance] = self.glyphs[&ch];
            if w > 0.0 && h > 0.0 {
                draw_texture_ex(
                    tex,
                    x + bx * scale,
                    baseline - by * scale,
                    color,
                    DrawTextureParams {
                        source: Some(Rect::new(u, v, w, h)),
                        dest_size: Some(vec2(w * scale, h * scale)),
                        ..Default::default()
                    },
                );
            }
            x += advance * scale;
        }
    }
}

thread_local! {
    static DIGITS: std::cell::OnceCell<std::rc::Rc<BitmapFont>> = const { std::cell::OnceCell::new() };
}

pub(super) fn draw_digits(label: &str, center: f32, baseline: f32, size: f32, color: Color) -> bool {
    DIGITS.with(|slot| {
        let Some(font) = slot.get() else { return false };
        if font.texture.is_none() || font.width(label, size).is_none() {
            return false;
        }
        font.draw(label, center, baseline, size, color);
        true
    })
}

pub(super) struct CalendarFonts {
    dates: std::rc::Rc<BitmapFont>,
    russian: BitmapFont,
}

impl CalendarFonts {
    fn metrics() -> Self {
        let [dates, russian]: [BitmapFont; 2] =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/calendar_fonts.json")))
                .expect("calendar font metrics");
        Self {
            dates: std::rc::Rc::new(dates),
            russian,
        }
    }

    pub(super) fn load() -> Self {
        let mut fonts = Self::metrics();
        std::rc::Rc::get_mut(&mut fonts.dates).unwrap().load_texture();
        DIGITS.with(|slot| {
            let _ = slot.set(fonts.dates.clone());
        });
        fonts.russian.load_texture();
        fonts
    }
}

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

fn draw_heading_and_arrow(fonts: &CalendarFonts, label: &str, arrow_dy: f32, alpha: f32, k: f32) {
    let sc = daypass::COVER_SCALE * k;
    let lang = needy::settings::current_lang();
    let (size, baseline) = heading_metrics(lang);
    let font = if lang == Lang::Ru { &fonts.russian } else { &fonts.dates };
    let (arrow_baseline, color) = arrow_metrics(arrow_dy, alpha);
    let x = CANVAS_W * k / 2.0;
    font.draw(label, x, 540.0 * k + baseline * sc, size * sc, color);
    let y = 540.0 * k + (arrow_baseline + 8.05) * sc;
    let half = 29.3 * sc;
    draw_triangle(vec2(x, y - 49.6 * sc), vec2(x - half, y), vec2(x + half, y), color);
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
    fonts: &CalendarFonts,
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
        *daypass = if f.done {
            None
        } else {
            Some((prev, day, part, t0, notified))
        };
        let a = f.alpha;
        let left = super::cover_left();
        draw_cover(a);
        let sc = needy::daypass::COVER_SCALE * k;
        let label = scene::day_text(f.label_day, false);

        if g.flags.is_horror && horror_bakes.is_none() {
            *horror_bakes = Some(needy::daypass::horror_calendar(
                g.status.get(StatusType::DayIndex) as u32
            ));
        }
        for i in 1..=30 {
            let (center, markers) = date_positions(f.scroll, i);
            let cx = 960.0 * k + center * sc;
            let screen_x = cx - left;
            if screen_x < -200.0 * k || screen_x > screen_width() + 200.0 * k {
                continue;
            }
            let n = if g.flags.is_horror {
                horror_bakes
                    .as_ref()
                    .and_then(|b| b.get((i - 1) as usize))
                    .cloned()
                    .unwrap_or_else(|| i.to_string())
            } else {
                i.to_string()
            };
            let nsz = 64.0 * sc;
            let row_y = 540.0 * k + daypass::HEART_Y * sc;
            fonts
                .dates
                .draw(&n, cx, row_y + 32.0 * sc, nsz, Color::new(1.0, 1.0, 1.0, a));
            let gray = 142.0 / 255.0;
            for j in 0..3 {
                let x = 960.0 * k + (markers + j as f32 * 2.0 * 24.0 * 1.012) * sc;
                fonts.dates.draw(
                    "▶",
                    x + 12.0 * sc,
                    row_y + 80.0 * sc,
                    24.0 * sc,
                    Color::new(gray, gray, gray, a),
                );
            }
        }

        if let Some(Some(t)) = tex.get("icon_pinkheart.png") {
            let hs = needy::daypass::HEART_SIZE * sc;
            let hx = (960.0 + needy::daypass::heart_x(f.scroll) * needy::daypass::COVER_SCALE) * k;
            let hy = (540.0 + needy::daypass::HEART_Y * needy::daypass::COVER_SCALE) * k;
            draw_texture_ex(
                t,
                hx - hs / 2.0,
                hy - hs / 2.0,
                Color::new(1.0, 1.0, 1.0, a),
                DrawTextureParams {
                    dest_size: Some(vec2(hs, hs)),
                    ..Default::default()
                },
            );
        }
        draw_heading_and_arrow(fonts, &label, f.arrow_dy, a, k);

        daypass_noise = daypass_noise.max(f.noise);
    }

    if let Some((prev, t0, back)) = *yearspass {
        let t = get_time() as f32 - t0;
        let y = needy::daypass::years_frame(t);

        if t >= needy::daypass::YEARS_CALLBACK && g.status.get(StatusType::DayIndex) != 100 {
            g.status.set(StatusType::DayIndex, 100);
        }
        if y.done {
            *yearspass = None;
        } else {
            *yearspass = Some((prev, t0, back));
        }
        let label = needy::daypass::years_label(&scene::day_text(prev, false), y.text, frame);
        draw_cover(y.alpha);
        draw_heading_and_arrow(fonts, &label, 0.0, y.alpha, k);
        daypass_noise = daypass_noise.max(y.noise);
    }
    daypass_noise
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_bitmap_metrics_match_unity_day_one_and_ten() {
        let fonts = CalendarFonts::metrics();
        let scale = daypass::COVER_SCALE * 0.5;
        for font in [fonts.dates.as_ref(), &fonts.russian] {
            let bytes = std::fs::read(format!("assets/scene/{}", font.atlas)).unwrap();
            let atlas = image::load_from_memory(&bytes).unwrap().to_rgba8();
            for &[x, y, w, h, ..] in font.glyphs.values() {
                assert!(x >= 0.0 && x + w <= atlas.width() as f32);
                assert!(y >= 0.0 && y + h <= atlas.height() as f32);
            }
        }
        assert_eq!(fonts.russian.width("ДЕНЬ 1", 60.0), Some(300.0));
        assert_eq!(fonts.dates.width("DAY 10", 70.0), Some(420.0));
        assert_eq!(fonts.dates.width("▶ ▶ ▶", 24.0), Some(120.0));
        for (day, first_x, marker_x) in [(1, 461.0, 472.0), (10, 443.0, 471.0)] {
            let f = daypass::frame(day - 1, day, 0, 1.2);
            let (cx, marker) = date_positions(f.scroll, day);
            let width = fonts.dates.width(&day.to_string(), 64.0).unwrap();
            let bearing = fonts.dates.glyphs[&'1'][4] * 64.0 / fonts.dates.point;
            assert_eq!((480.0 + (cx - width / 2.0 + bearing) * scale).round(), first_x);
            assert_eq!((480.0 + marker * scale).round(), marker_x);
        }
    }

    #[test]
    fn calendar_years_arrow_stays_at_rest_and_fades_with_heading() {
        for (t, alpha) in [
            (0.0, 0.5),
            (2.0, 1.0),
            (4.21, 0.707107),
            (daypass::YEARS_TOTAL + 1.0, 0.0),
        ] {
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
