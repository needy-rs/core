use super::fonts::{label_font_key, measure_advance, override_font, text, wrap_measured, FONT};
use super::textures::USED_TEX;
use super::viewport::{reset_scissor, viewport, Viewport};
use macroquad::prelude::*;
use needy::scene::{self, Kind, CANVAS_H};
use std::collections::HashMap;

#[path = "render/title.rs"]
mod title;

#[path = "render/window.rs"]
mod window;

pub(super) fn draw_items(list: &[scene::Item], tex: &HashMap<String, Option<Texture2D>>, k: f32) {
    draw_items_clipped(list, tex, k, |rect, view| {
        scene::clip_px_at(rect, k, screen_dpi_scale(), view.ox, view.oy)
    });
}

pub(super) fn draw_items_in_target(list: &[scene::Item], tex: &HashMap<String, Option<Texture2D>>, k: f32) {
    let height = screen_height().max(1.0) as i32;
    draw_items_clipped(list, tex, k, |rect, view| target_clip(rect, view, height));
}

fn target_clip(rect: scene::Rect, view: Viewport, height: i32) -> (i32, i32, i32, i32) {
    let (x, y, w, h) = scene::clip_px_at(rect, view.k, 1.0, view.ox, view.oy);
    (x, height - y - h, w, h)
}

#[cfg(test)]
#[test]
fn target_clip_tracks_an_off_center_window_with_letterboxing() {
    let view = super::viewport::viewport_for(960.0, 600.0);
    let rect = scene::Rect {
        x: 120.0,
        y: 680.0,
        w: 400.0,
        h: 220.0,
    };
    assert_eq!(target_clip(rect, view, 600), (60, 370, 200, 110));
}

fn uses_press_start(path: &str) -> bool {
    matches!(path, "poke/rt" | "poke/fav") || path.ends_with("/Bios/booting")
}

#[test]
fn bios_booting_uses_press_start_at_twelve_pixels_on_half_scale() {
    let items = scene::draw_list(&scene::bios_scene(), Some("Bios"));
    let label = items.iter().find(|it| it.path.ends_with("/booting")).unwrap();
    assert!(uses_press_start(&label.path), "{}", label.path);
    let Kind::Text { size, .. } = &label.kind else { panic!() };
    assert_eq!((*size * 0.5).round(), 12.0);
    assert_eq!((label.rect.x * 0.5).round(), 137.0);
    assert_eq!(((CANVAS_H - label.rect.y - label.rect.h) * 0.5).round(), 515.0);
    assert!(!items
        .iter()
        .any(|it| it.path.ends_with("/version") && uses_press_start(&it.path)));
}

fn draw_items_clipped(
    list: &[scene::Item],
    tex: &HashMap<String, Option<Texture2D>>,
    k: f32,
    clip: impl Fn(scene::Rect, Viewport) -> (i32, i32, i32, i32),
) {
    USED_TEX.with(|u| {
        let mut u = u.borrow_mut();
        for it in list {
            if let Some(sp) = it.sprite() {
                u.insert(sp.png.clone());
            }
        }
    });

    let masks = scene::clip_views(list);
    let view = viewport();
    let mut scissor = None;
    let mut inactive = false;
    for it in list {
        let next = scene::clip_for(&masks, &it.path).map(|rect| clip(rect, view));
        if next != scissor {
            unsafe {
                get_internal_gl().quad_gl.scissor(next);
            }
            scissor = next;
        }
        let r = it.rect;
        let (x, y, w, h) = (r.x * k, (CANVAS_H - (r.y + r.h)) * k, r.w * k, r.h * k);
        if it.path.contains("/Login/Choose") {
            let texture = it.sprite().and_then(|s| tex.get(&s.png)).and_then(Option::as_ref);
            if super::boot_menu::draw_login_item(it, Rect::new(x, y, w, h), k, texture) {
                continue;
            }
        }

        match &it.kind {
            Kind::Image { sprite, color, sliced } => {
                let mut c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                let frame = sprite
                    .as_ref()
                    .is_some_and(|s| matches!(s.png.as_str(), "windowbase_active.png" | "windowbase_inactive.png"));
                if frame {
                    inactive = sprite.as_ref().is_some_and(|s| s.png == "windowbase_inactive.png");
                }
                let button = it.path.starts_with("/WindowBase/Contents/Header/Button_");
                if button && inactive {
                    c.a *= 0.18;
                }
                let (x, y, w, h) = if frame || button || it.path == "/WindowBase/Contents/Header/Icon" {
                    (
                        x.round(),
                        if button { y.floor() } else { y.round() },
                        w.round(),
                        h.round_ties_even(),
                    )
                } else {
                    (x, y, w, h)
                };
                if sprite.as_ref().is_some_and(|s| s.png == "__solid")
                    || sprite.is_none() && it.path.ends_with("/Caution/WindowBase/Header/Icon")
                {
                    draw_rectangle(x, y, w, h, c);
                } else if let Some(s) = sprite {
                    if let Some(Some(t)) = tex.get(&s.png) {
                        let (sx, sy, sw, sh) = match s.rect {
                            Some(r) => (r[0], t.height() - (r[1] + r[3]), r[2], r[3]),
                            None => (0.0, 0.0, t.width(), t.height()),
                        };
                        let b = s.border;
                        if super::ADAPTIVE && it.path.ends_with("/MainPanel") {
                            let inset = sw * scene::SIDE_BAR_W / scene::CANVAS_W;
                            let width = sw - 2.0 * inset;
                            let scale = (screen_width() / width).max(screen_height() / sh);
                            let dest = vec2(width * scale, sh * scale);
                            draw_texture_ex(
                                t,
                                (scene::CANVAS_W * k - dest.x) / 2.0,
                                (CANVAS_H * k - dest.y) / 2.0,
                                c,
                                DrawTextureParams {
                                    dest_size: Some(dest),
                                    source: Some(Rect::new(sx + inset, sy, width, sh)),
                                    ..Default::default()
                                },
                            );
                        } else if *sliced && (b[0] + b[2] > 0.0 || b[1] + b[3] > 0.0) {
                            let (l, bt, r, tp) = (b[0] * k, b[1] * k, b[2] * k, b[3] * k);
                            let xs = [
                                (sx, b[0], x, l),
                                (sx + b[0], sw - b[0] - b[2], x + l, (w - l - r).max(0.0)),
                                (sx + sw - b[2], b[2], x + w - r, r),
                            ];
                            let ys = [
                                (sy, b[3], y, tp),
                                (sy + b[3], sh - b[3] - b[1], y + tp, (h - tp - bt).max(0.0)),
                                (sy + sh - b[1], b[1], y + h - bt, bt),
                            ];
                            for (sy0, sh0, dy, dh) in ys {
                                for (sx0, sw0, dx, dw) in xs {
                                    if sw0 > 0.0 && sh0 > 0.0 && dw > 0.0 && dh > 0.0 {
                                        draw_texture_ex(
                                            t,
                                            dx,
                                            dy,
                                            c,
                                            DrawTextureParams {
                                                dest_size: Some(vec2(dw, dh)),
                                                source: Some(Rect::new(sx0, sy0, sw0, sh0)),
                                                ..Default::default()
                                            },
                                        );
                                    }
                                }
                            }
                        } else {
                            draw_texture_ex(
                                t,
                                x,
                                y,
                                c,
                                DrawTextureParams {
                                    dest_size: Some(vec2(w, h)),
                                    source: Some(Rect::new(sx, sy, sw, sh)),
                                    ..Default::default()
                                },
                            );
                        }
                    }
                }
            }
            Kind::ImageFit { sprite, color } => {
                let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                if let Some(s) = sprite {
                    if let Some(Some(t)) = tex.get(&s.png) {
                        let (sx, sy, sw, sh) = match s.rect {
                            Some(r) => (r[0], t.height() - (r[1] + r[3]), r[2], r[3]),
                            None => (0.0, 0.0, t.width(), t.height()),
                        };
                        if sw > 0.0 && sh > 0.0 {
                            let sc = (w / sw).min(h / sh);
                            let (dw, dh) = (sw * sc, sh * sc);
                            draw_texture_ex(
                                t,
                                x + (w - dw) / 2.0,
                                y + (h - dh) / 2.0,
                                c,
                                DrawTextureParams {
                                    dest_size: Some(vec2(dw, dh)),
                                    source: Some(Rect::new(sx, sy, sw, sh)),
                                    ..Default::default()
                                },
                            );
                        }
                    }
                }
            }
            Kind::Text {
                text: t,
                size,
                color,
                align,
            } => {
                if it.path.starts_with("/Tooltip2D/")
                    && super::tips::tip_text(t, Rect::new(x, y, w, h), k, it.alpha * color[3])
                {
                    continue;
                }
                if matches!(it.path.as_str(), "jine/text" | "jine/opttext" | "jine/kidoku")
                    && needy::settings::current_lang() == needy::stream::Lang::Ru
                {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    if window::label(t, x, y + *size * k * 0.8, *size * k, false, c) {
                        continue;
                    }
                }
                if it.path.ends_with("/App_Poketter_2D/Title")
                    && needy::settings::current_lang() == needy::stream::Lang::Ru
                {
                    let c = Color::new(0.95, 0.95, 0.94, it.alpha);
                    if window::label(t, x + 2.0 * k, y + h * 0.65, *size * k * 1.25, false, c) {
                        continue;
                    }
                }
                if it.path == "poke/date" {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    if window::label(t, x, y + h * 0.5 - 2.0 * k, *size * k, false, c) {
                        continue;
                    }
                }
                if uses_press_start(&it.path) {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    let px = *size * k;
                    if super::calendar::draw_digits(t, x + px * t.chars().count() as f32 * 0.5, y + px, px, c) {
                        continue;
                    }
                }
                if it.path.contains("/ControllPanel/") || it.path.ends_with("/Header/Title") {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    if super::fonts::panel_text(&it.path, t, Rect::new(x, y, w, h), k, c) {
                        continue;
                    }
                }
                if it.path.contains("/App_TaskManager/BG/SliderParent/") {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    if window::status(&it.path, t, Rect::new(x, y, w, h), *size * k, c) {
                        continue;
                    }
                }
                if it.path.contains("/Taskbar/") || it.path.contains("/ShortCutParent/") {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    if super::fonts::shell_text(&it.path, t, Rect::new(x, y, w, h), k, c) {
                        continue;
                    }
                }
                if it.path.contains("/Caution/WindowBase/")
                    && needy::settings::current_lang() == needy::stream::Lang::Ru
                {
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    if super::fonts::caution_text(&it.path, t, Rect::new(x, y, w, h), k, c) {
                        continue;
                    }
                }
                if let Some(frame) = title::Frame::from_path(&it.path) {
                    let sz = (*size * k).max(6.0);
                    let base = y + (h + sz * 0.7) / 2.0;
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    frame.draw(t, x, base, w, sz, c);
                    continue;
                }

                let label_key = super::fonts::text_font_key(label_font_key(&it.path), t);
                let _font = label_key.and_then(override_font);

                if it.path.contains("/App_Live_gen/") && it.path.ends_with("/Text (TMP)") && !it.path.contains("/Body/")
                {
                    let size = (*size * k).max(6.0);
                    let measure = |s: &str| FONT.with(|f| measure_advance(s, f.borrow().as_ref(), size));
                    let lines = wrap_measured(t, w, &measure);
                    let step = size * 1.05;
                    let base = y + h * 0.5 + size * 0.35 - lines.len().saturating_sub(1) as f32 * step * 0.5;
                    let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                    for (i, line) in lines.iter().enumerate() {
                        text(
                            line,
                            (x + (w - measure(line)) * 0.5).round(),
                            (base + i as f32 * step).round(),
                            size,
                            c,
                        );
                    }
                    continue;
                }

                let jimaku = it.path.contains("/jimaku/");
                let wrap = align & 16 != 0 && matches!(label_key, None | Some(super::fonts::NICO_FONT)) && !jimaku;
                let (row, col) = ((align & 15) / 3, (align & 15) % 3);
                let mut sz = (*size * k).max(6.0);
                let measure = |t: &str, sz: f32| FONT.with(|f| measure_advance(t, f.borrow().as_ref(), sz));
                let t = t.replace("\\n", "\n");
                let make = |sz: f32| -> Vec<String> {
                    if wrap && w > 1.0 {
                        wrap_measured(&t, w, &|s| measure(s, sz))
                    } else {
                        t.lines().map(str::to_string).collect()
                    }
                };
                let mut lines = make(sz);

                if align & scene::TEXT_OVERFLOW == 0 && align & scene::TEXT_NO_SHRINK == 0 && !jimaku {
                    loop {
                        let widest = lines.iter().map(|l| measure(l, sz)).fold(0.0, f32::max);
                        let tall = lines.len() as f32 * sz * 1.25;
                        let too_wide = !wrap && w > 1.0 && widest > w;
                        let too_tall = h > 1.0 && tall > h * 1.05;
                        if sz <= 6.0 || !(too_wide || too_tall) {
                            break;
                        }
                        sz -= 1.0;
                        lines = make(sz);
                    }
                }
                if lines.is_empty() {
                    lines.push(String::new());
                }
                #[cfg(not(target_os = "android"))]
                if lines.len() > 1
                    && it
                        .path
                        .ends_with("/App_Keijiban/ButtonRoot/InputField/Text Area/InputText")
                {
                    super::fonts::prepare_forum_input(&lines, sz as u16);
                }

                let lh = sz * if align & scene::TEXT_OVERFLOW != 0 { 1.0 } else { 1.25 };
                let top = needy::ui::text_block_top(y, h, lh, lines.len(), row);
                let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                for (i, l) in lines.iter().enumerate() {
                    let lw = measure(l, sz);
                    let lx = if w <= 1.0 {
                        x
                    } else {
                        match col {
                            0 => x,
                            1 => x + (w - lw) / 2.0,
                            _ => x + w - lw,
                        }
                    };

                    let base = if it.path.ends_with("/Title") {
                        y + (h + sz * 0.7) / 2.0
                    } else {
                        top + sz + i as f32 * lh - sz * 0.2
                    };
                    let baseline = if label_key.is_some() && it.path.contains("/langRoot/") {
                        let dpi = screen_dpi_scale();
                        (base * dpi).round() / dpi
                    } else {
                        base
                    };
                    if jimaku && it.path.contains("/App_Live_gen/") {
                        text(l, lx.round(), (baseline + 2.5 * k).round(), sz, c);
                    } else {
                        text(l, lx, baseline, sz, c);
                    }
                }
            }
        }
    }
    if scissor.is_some() {
        reset_scissor();
    }
}
