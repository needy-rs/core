use macroquad::prelude::*;
use super::get_time;
use std::collections::HashMap;
use super::viewport::{camera_for_rt, reset_scissor, Viewport};

pub(super) const FX_VERT: &str = "#version 100\nattribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying lowp vec2 uv; uniform mat4 Model; uniform mat4 Projection; void main() { gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; }";

pub(super) const RT_PLAIN_FLIP: bool = false;

#[derive(Default)]
pub(super) struct HorrorPanel {
    start: Option<u64>,
    duration: u64,
}

impl HorrorPanel {
    pub(super) fn cue(&mut self, line: &str) -> u64 {
        let duration = match line.strip_prefix("Ending_KowaiInternet_Day5_LINE") {
            Some("002") => 50,
            Some("006" | "008") => 10,
            Some("014_pi") => 300,
            _ => return 0,
        };
        self.start = None;
        self.duration = duration;
        duration
    }

    pub(super) fn flipped(&mut self, now: u64) -> bool {
        if self.duration == 0 { return false; }
        let elapsed = now.saturating_sub(*self.start.get_or_insert(now));
        if elapsed >= self.duration { self.duration = 0; return false; }
        !(100..200).contains(&elapsed)
    }
}

#[test]
fn horror_panel_pulses_start_on_render() {
    let mut panel = HorrorPanel::default();
    assert!(!panel.flipped(0));
    for (line, duration) in [("002", 50), ("006", 10), ("008", 10)] {
        panel.cue(&format!("Ending_KowaiInternet_Day5_LINE{line}"));
        assert!(panel.flipped(500));
        assert!(panel.flipped(499 + duration));
        assert!(!panel.flipped(500 + duration));
    }
    panel.cue("Ending_KowaiInternet_Day5_LINE014_pi");
    assert_eq!([0, 99, 100, 199, 200, 299, 300].map(|t| panel.flipped(t)), [true, true, false, false, true, true, false]);
}


pub(super) struct PostFx { mat: Material }

impl PostFx {

    pub(super) fn new(effect: &str) -> Option<Self> {
        let frag = needy::postfx::fragment_source(effect)?;
        let mat = load_material(ShaderSource::Glsl { vertex: FX_VERT, fragment: &frag }, MaterialParams {
            uniforms: vec![UniformDesc::new("weight", UniformType::Float1), UniformDesc::new("time", UniformType::Float1)],
            ..Default::default()
        }).ok()?;
        Some(Self { mat })
    }

    pub(super) fn apply_to(&self, src: &Texture2D, weight: f32, flip: bool) {
        self.mat.set_uniform("weight", weight);
        self.mat.set_uniform("time", get_time() as f32);
        gl_use_material(&self.mat);
        draw_texture_ex(src, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), flip_y: flip, ..Default::default() });
        gl_use_default_material();
    }
}

pub(super) fn composite(
    post_fx: &HashMap<&str, PostFx>,
    targets: [&RenderTarget; 2],
    (sw, sh): (f32, f32),
    shader_active: &[&str],
    shader_w: f32,
    daypass_noise: f32,
    poem_noise: f32,
) {
    set_default_camera();
    reset_scissor();
    let mut fx_list: Vec<(&PostFx, f32)> = Vec::new();
    if shader_w > 0.003 {
        for k in shader_active {
            if let Some(fx) = post_fx.get(*k) { fx_list.push((fx, shader_w)); }
        }
    }
    if daypass_noise > 0.003 {
        if let Some(fx) = post_fx.get("DayPassingNoise") { fx_list.push((fx, daypass_noise)); }
    }
    if poem_noise > 0.003 {
        if let Some(fx) = post_fx.get("PoemNoise") { fx_list.push((fx, poem_noise)); }
    }
    if fx_list.len() == 1 {
        let (fx, w) = fx_list[0];
        fx.apply_to(&targets[0].texture, w, false);
    } else if fx_list.is_empty() {
        draw_texture_ex(&targets[0].texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: RT_PLAIN_FLIP, ..Default::default() });
    } else {
        let mut src = targets[0].texture.clone();
        let mut dst_first = true;
        for (fx, w) in fx_list {
            let dst = targets[usize::from(dst_first)].clone();
            set_camera(&camera_for_rt(sw, sh, Viewport { k: 1.0, ox: 0.0, oy: 0.0 }, dst.clone()));
            clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
            fx.apply_to(&src, w, false);
            set_default_camera();
            src = dst.texture.clone();
            dst_first = !dst_first;
        }
        draw_texture_ex(&src, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: false, ..Default::default() });
    }
}
