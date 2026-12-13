use macroquad::prelude::*;
use needy::{cursor, scene::{Rect as SRect, CANVAS_H, CANVAS_W}};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub(super) struct Viewport {
    pub(super) k: f32,
    pub(super) ox: f32,
    pub(super) oy: f32,
}

pub(super) fn viewport_for(sw: f32, sh: f32) -> Viewport {
    if sw < 1.0 || sh < 1.0 {
        return Viewport { k: 1.0, ox: 0.0, oy: 0.0 };
    }
    let k = (sw / CANVAS_W).min(sh / CANVAS_H).max(1e-4);
    let ox = (sw - CANVAS_W * k) * 0.5;
    let oy = (sh - CANVAS_H * k) * 0.5;
    Viewport { k, ox, oy }
}

pub(super) fn viewport() -> Viewport {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| macroquad::window::gl_set_drawcall_buffer_capacity(1024, 1536));
    viewport_for(screen_width(), screen_height())
}

pub(super) fn camera_for(sw: f32, sh: f32, v: Viewport) -> Camera2D {
    if sw < 1.0 || sh < 1.0 {
        return Camera2D::default();
    }
    Camera2D { target: vec2(sw * 0.5 - v.ox, sh * 0.5 - v.oy), zoom: vec2(2.0 / sw, 2.0 / sh), ..Default::default() }
}

pub(super) fn camera_for_rt(sw: f32, sh: f32, v: Viewport, rt: RenderTarget) -> Camera2D {
    let mut c = camera_for(sw, sh, v);
    c.render_target = Some(rt);
    c
}

impl Viewport {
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
    unsafe { get_internal_gl().quad_gl.scissor(None); }
}

pub(super) fn mouse_in_canvas_rect(r: SRect) -> bool {
    let (mx, my) = mouse_position();
    let (cx, cy) = viewport().to_canvas(mx, my);
    cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h
}

pub(super) fn draw_cursor(tex: &HashMap<cursor::Kind, Texture2D>, kind: cursor::Kind, at: (f32, f32)) {
    if cfg!(target_os = "android") { return; }
    if let Some(t) = tex.get(&kind) {
        let (x, y) = cursor::top_left(at, kind.hotspot(), 1.0);
        draw_texture_ex(t, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(cursor::SIZE, cursor::SIZE)), ..Default::default() });
    }
}
