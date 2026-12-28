use macroquad::prelude::*;
use needy::{
    cursor,
    scene::{Rect as SRect, CANVAS_H, CANVAS_W},
};
use std::collections::HashMap;

pub(super) const ADAPTIVE: bool = cfg!(target_os = "android");
const PHONE_BORDER: f32 = 96.0;

pub(super) fn sidebar_bounds(view: Viewport, extra: f32) -> (f32, f32) {
    let margin = view.ox.max(0.0) / view.k;
    (margin, needy::scene::SIDE_BAR_W - extra + margin)
}

pub(super) fn fit_effect_panels(items: &mut [needy::scene::Item], margin: f32, width: f32) {
    for (group, target, fallback) in [
        ("LeftGroup", -margin, 0.0),
        ("RightGroup", CANVAS_W + margin - width, CANVAS_W - 240.0),
    ] {
        let (origin, span) = items
            .iter()
            .find(|i| i.path.ends_with(group) && i.rect.w.abs() > 0.0)
            .map(|i| (i.rect.x.min(i.rect.x + i.rect.w), i.rect.w.abs()))
            .unwrap_or((fallback, 240.0));
        let scale = width / span;
        for item in items.iter_mut().filter(|i| i.path.split('/').any(|s| s == group)) {
            item.rect.x = target + (item.rect.x - origin) * scale;
            item.rect.w *= scale;
        }
    }
}

pub(super) fn desktop_extension(view: Viewport) -> f32 {
    (needy::scene::SIDE_BAR_W - PHONE_BORDER).max(view.ox / view.k)
}

pub(super) fn adapt_shell(nodes: &mut [needy::scene::Node], extra: f32) {
    for n in nodes {
        match n.name.as_str() {
            "MainPanel" => n.xf.size.as_mut().unwrap()[0] = CANVAS_W + extra * 2.0,
            "ShortCutParent" | "HakkyoShortCutParent" | "StartMenuParent" => {
                n.xf.pos.as_mut().unwrap()[0] = -718.0 - extra;
            }
            "TaskBarParent" => {
                n.xf.size.as_mut().unwrap()[0] = 1009.92 + extra * 2.0 - 68.0;
                n.xf.pos.as_mut().unwrap()[0] = 96.2;
            }
            "AmechanShortcut" | "PoketterShortcut" | "JineShortcut" | "TaskManagerShortcut" => {
                n.xf.size = Some([42.0, 42.0]);
                n.xf.pos.as_mut().unwrap()[0] = match n.name.as_str() {
                    "JineShortcut" => 240.0,
                    "TaskManagerShortcut" => 298.0,
                    _ => 182.0,
                };
            }
            _ => {}
        }
        adapt_shell(&mut n.children, extra);
    }
}

pub(super) fn cover_left() -> f32 {
    viewport().cover_origin()
}

#[test]
fn calendar_cover_reaches_both_desktop_edges() {
    for (w, h) in [(1960., 1080.), (3440., 1440.), (1920., 1080.)] {
        let view = viewport_for(w, h);
        let left = view.cover_origin();
        assert_eq!(left + view.ox, 0.);
        assert_eq!(left + w + view.ox, w);
    }
}

pub(super) fn screen_rect(view: Viewport) -> SRect {
    screen_rect_for(view, screen_width(), screen_height())
}

pub(super) fn screen_rect_for(view: Viewport, sw: f32, sh: f32) -> SRect {
    let k = view.k.max(1e-4);
    SRect {
        x: -view.ox / k,
        y: -view.oy / k,
        w: sw / k,
        h: sh / k,
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Viewport {
    pub(super) k: f32,
    pub(super) ox: f32,
    pub(super) oy: f32,
}

pub(super) fn viewport_for(sw: f32, sh: f32) -> Viewport {
    if sw < 1.0 || sh < 1.0 {
        return Viewport {
            k: 1.0,
            ox: 0.0,
            oy: 0.0,
        };
    }
    let (kx, ky) = (sw / CANVAS_W, sh / CANVAS_H);
    let k = kx.min(ky);
    let ox = if kx > ky { (sw - CANVAS_W * k) * 0.5 } else { 0.0 };
    let oy = if ky > kx { (sh - CANVAS_H * k) * 0.5 } else { 0.0 };
    Viewport { k, ox, oy }
}

pub(super) fn viewport() -> Viewport {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| macroquad::window::gl_set_drawcall_buffer_capacity(1024, 1536));
    viewport_for(screen_width(), screen_height())
}

#[test]
fn landscape_fit_keeps_flush_edges_touchable() {
    for (sw, sh) in [(2000., 1500.), (1920., 1080.), (1920., 896.), (3200., 1400.)] {
        let view = viewport_for(sw, sh);
        assert_eq!(view.ox.min(view.oy), 0.0, "{sw}x{sh}: {view:?}");
        let bounds = view.playable_bounds(true);
        assert!(bounds.contains(view.to_canvas(0.0, sh * 0.5)), "{sw}x{sh}");
        assert!(bounds.contains(view.to_canvas(sw - 1.0, sh * 0.5)));
        if view.oy > 0.0 {
            assert!(view.playable_bounds(false).contains(view.to_canvas(0.0, sh * 0.5)));
            assert!(!bounds.contains(view.to_canvas(sw * 0.5, view.oy - 1.0)));
        }
    }
}

#[test]
fn landscape_camera_matches_touches_on_both_sides_after_resize() {
    for (sw, sh, left, top) in [
        (2400., 1080., -240., 0.),
        (1440., 1080., 0., 135.),
        (1920., 1080., 0., 0.),
        (3440., 1440., -330., 0.),
        (2400., 1080., -240., 0.),
    ] {
        let view = viewport_for(sw, sh);
        let cam = camera_for(sw, sh, view);
        let scale = (sh - 2.0 * top) / CANVAS_H;
        for (sx, sy, x, y) in [
            (32.0 * scale, top + 64.0 * scale, left + 32.0, CANVAS_H - 64.0),
            (sw - 32.0 * scale, sh - top - 64.0 * scale, CANVAS_W - left - 32.0, 64.0),
        ] {
            let touch = view.to_canvas(sx, sy);
            assert!(
                (touch.0 - x).abs() < 0.001 && (touch.1 - y).abs() < 0.001,
                "{sw}x{sh}: {touch:?}"
            );
            assert!(view.playable_bounds(true).contains(touch));
            assert_eq!(view.playable_bounds(false).contains(touch), left == 0.0);
            let px = (1.0 + (x * view.k - cam.target.x) * cam.zoom.x) * sw * 0.5;
            let py = (1.0 + ((CANVAS_H - y) * view.k - cam.target.y) * cam.zoom.y) * sh * 0.5;
            assert!(
                (px - sx).abs() < 0.001 && (py - sy).abs() < 0.001,
                "{sw}x{sh}: {px},{py}"
            );
        }
    }
}

pub(super) fn camera_for(sw: f32, sh: f32, v: Viewport) -> Camera2D {
    if sw < 1.0 || sh < 1.0 {
        return Camera2D::default();
    }
    Camera2D {
        target: vec2(sw * 0.5 - v.ox, sh * 0.5 - v.oy),
        zoom: vec2(2.0 / sw, 2.0 / sh),
        ..Default::default()
    }
}

pub(super) fn camera_for_rt(sw: f32, sh: f32, v: Viewport, rt: RenderTarget) -> Camera2D {
    let mut c = camera_for(sw, sh, v);
    c.render_target = Some(rt);
    c
}

impl Viewport {
    fn cover_origin(self) -> f32 {
        -self.ox
    }

    pub(super) fn playable_bounds(self, adaptive: bool) -> SRect {
        let extra = if adaptive { self.ox.max(0.0) / self.k } else { 0.0 };
        SRect {
            x: -extra,
            y: 0.0,
            w: CANVAS_W + 2.0 * extra,
            h: CANVAS_H,
        }
    }

    pub(super) fn to_canvas(self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.ox) / self.k, CANVAS_H - (y - self.oy) / self.k)
    }

    pub(super) fn to_screen(self, x: f32, y: f32) -> (f32, f32) {
        (x * self.k + self.ox, (CANVAS_H - y) * self.k + self.oy)
    }
}

pub(super) fn draw_letterbox(v: Viewport) {
    let (sw, sh) = (screen_width(), screen_height());
    let black = Color::new(0.0, 0.0, 0.0, 1.0);
    if v.ox > 0.0 {
        draw_rectangle(0.0, 0.0, v.ox, sh, black);
        draw_rectangle(sw - v.ox, 0.0, v.ox, sh, black);
    }
    if v.oy > 0.0 {
        draw_rectangle(0.0, 0.0, sw, v.oy, black);
        draw_rectangle(0.0, sh - v.oy, sw, v.oy, black);
    }
}

pub(super) fn reset_scissor() {
    unsafe {
        get_internal_gl().quad_gl.scissor(None);
    }
}

pub(super) fn mouse_in_canvas_rect(r: SRect) -> bool {
    let (mx, my) = mouse_position();
    let (cx, cy) = viewport().to_canvas(mx, my);
    cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h
}

pub(super) fn draw_cursor(tex: &HashMap<cursor::Kind, Texture2D>, kind: cursor::Kind, at: (f32, f32)) {
    if cfg!(target_os = "android") {
        return;
    }
    if let Some(t) = tex.get(&kind) {
        let (x, y) = cursor::top_left(at, kind.hotspot(), 1.0);
        draw_texture_ex(
            t,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(cursor::SIZE, cursor::SIZE)),
                ..Default::default()
            },
        );
    }
}
