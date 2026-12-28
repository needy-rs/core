use super::get_time;
use super::viewport::{camera_for_rt, reset_scissor, Viewport};
use macroquad::prelude::*;
use std::collections::HashMap;

use needy::postfx::{FX_VERT, PANEL_PROFILES};
use needy::scene::gothic::PanelEffects;

pub(super) const RT_PLAIN_FLIP: bool = false;

#[derive(Default)]
pub(super) struct HorrorPanel {
    start: Option<u64>,
    waits: &'static [(bool, u64)],
    clear_noise: bool,
}

impl HorrorPanel {
    pub(super) fn after_line(
        &mut self,
        line: &str,
        active: &mut Vec<&'static str>,
        weight: &mut f32,
        tween: &mut Option<needy::postfx::Tween>,
        now: f64,
    ) -> bool {
        self.cue(line);
        match line.strip_prefix("Ending_KowaiInternet_Day5_LINE") {
            Some("003" | "008" | "012" | "021") => *weight = 0.0,
            Some("005" | "006_pi") => *weight = 0.05,
            Some("011" | "020") => *weight = 0.02,
            Some("026") => {
                *weight = 0.02;
                needy::postfx::switch_enable(active, "Yugami");
                *tween = Some(needy::postfx::Tween::new(
                    0.0,
                    1.0,
                    2.2,
                    needy::postfx::Ease::OutExpo,
                    now,
                ));
                return true;
            }
            _ => {}
        }
        false
    }

    pub(super) fn cue(&mut self, line: &str) {
        const FAST: u64 = needy::live::FAST as u64;
        const MIDDLE: u64 = needy::live::MIDDLE as u64;
        let id = line.strip_prefix("Ending_KowaiInternet_Day5_LINE");
        self.waits = match id {
            Some("002") => &[(true, 50)],
            Some("006" | "008") => &[(true, 10)],
            Some("006_pi" | "009_pi") => &[(false, FAST)],
            Some("014_pi") => &[(true, 100), (false, 100), (true, 100), (false, MIDDLE), (false, FAST)],
            Some("018" | "024") => &[(false, MIDDLE), (false, FAST)],
            _ => &[],
        };
        self.clear_noise = id == Some("006");
        self.start = None;
    }

    pub(super) fn flipped(&mut self, now: u64) -> bool {
        if let Some(&(_, duration)) = self.waits.first() {
            if now.saturating_sub(*self.start.get_or_insert(now)) >= duration {
                self.waits = &self.waits[1..];
                self.start = Some(now);
            }
        }
        self.waits.first().is_some_and(|w| w.0)
    }

    pub(super) fn waiting(&mut self, skip: bool, weight: &mut f32) -> bool {
        let waiting = !self.waits.is_empty();
        if waiting && skip {
            self.waits = &self.waits[1..];
            self.start = None;
        }
        if !waiting && std::mem::take(&mut self.clear_noise) {
            *weight = 0.0;
        }
        waiting
    }
}

#[test]
fn horror_day29_noise_changes_at_line_boundaries_before_yugami() {
    let mut panel = HorrorPanel::default();
    let mut active = vec!["SatujinNoise"];
    let mut weight = 0.02;
    let mut tween = None;
    for (suffix, expected) in [
        ("003", 0.0),
        ("005", 0.05),
        ("006", 0.05),
        ("006_pi", 0.05),
        ("008", 0.0),
        ("011", 0.02),
        ("012", 0.0),
        ("020", 0.02),
        ("021", 0.0),
        ("026", 0.02),
    ] {
        let id = format!("Ending_KowaiInternet_Day5_LINE{suffix}");
        assert_eq!(
            panel.after_line(&id, &mut active, &mut weight, &mut tween, 10.0),
            suffix == "026"
        );
        assert_eq!(weight, expected);
        if suffix == "006" {
            assert!(panel.flipped(100) && panel.waiting(true, &mut weight));
            assert_eq!(weight, 0.05);
            assert!(!panel.flipped(101) && !panel.waiting(false, &mut weight));
            assert_eq!(weight, 0.0);
        }
    }
    assert_eq!(active, ["Yugami"]);
    let tween = tween.unwrap();
    assert_eq!(tween.sample(10.0), (0.0, false));
    assert_eq!(tween.sample(11.1), (0.96875, false));
    assert_eq!(tween.sample(12.2), (1.0, true));
}

#[test]
fn horror_day29_clicks_consume_one_flip_or_delay_and_keep_noise_through_line_six() {
    let mut p = HorrorPanel::default();
    let mut w = 0.05;
    p.cue("Ending_KowaiInternet_Day5_LINE006");
    assert!(p.flipped(100) && p.waiting(false, &mut w));
    assert_eq!(w, 0.05);
    assert!(!p.flipped(110) && !p.waiting(false, &mut w));
    assert_eq!(w, 0.0);
    for (line, flips) in [
        ("014_pi", &[true, false, true, false, false][..]),
        ("018", &[false, false]),
        ("024", &[false, false]),
        ("006_pi", &[false]),
        ("009_pi", &[false]),
    ] {
        p.cue(&format!("Ending_KowaiInternet_Day5_LINE{line}"));
        for (i, &flip) in flips.iter().enumerate() {
            assert_eq!(p.flipped(i as u64), flip);
            assert!(p.waiting(true, &mut w));
        }
        assert!(!p.waiting(true, &mut w));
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
    assert_eq!(
        [0, 99, 100, 199, 200, 299, 300].map(|t| panel.flipped(t)),
        [true, true, false, false, true, true, false]
    );
}

pub(super) struct PostFx {
    mat: Material,
    panel: bool,
}

impl PostFx {
    pub(super) fn new(effect: &str) -> Option<Self> {
        let frag = needy::postfx::fragment_source(effect)?;
        let panel = PANEL_PROFILES.contains(&effect);
        let mut uniforms = vec![
            UniformDesc::new("weight", UniformType::Float1),
            UniformDesc::new("time", UniformType::Float1),
        ];
        if panel {
            uniforms.push(UniformDesc::new("panelScale", UniformType::Float1));
            uniforms.push(UniformDesc::new("panelExtra", UniformType::Float1));
        }
        let mat = load_material(
            ShaderSource::Glsl {
                vertex: FX_VERT,
                fragment: &frag,
            },
            MaterialParams {
                uniforms,
                ..Default::default()
            },
        )
        .map_err(|error| eprintln!("PostFX {effect}: {error:?}"))
        .ok()?;
        Some(Self { mat, panel })
    }

    fn apply_to(&self, src: &Texture2D, weight: f32, tilt: f32) {
        self.bind(weight);
        draw_texture_ex(
            src,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                rotation: -tilt,
                flip_y: false,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    pub(super) fn bind(&self, weight: f32) {
        self.mat.set_uniform("weight", weight);
        self.mat.set_uniform("time", get_time() as f32);
        if self.panel {
            use super::viewport::{desktop_extension, viewport, ADAPTIVE};
            let view = viewport();
            let extra = if ADAPTIVE { desktop_extension(view) } else { 0.0 };
            self.mat.set_uniform("panelScale", view.k / screen_width().max(1.0));
            self.mat.set_uniform("panelExtra", view.ox.max(0.0) / view.k - extra);
        }
        gl_use_material(&self.mat);
    }
}

#[derive(Default)]
pub(super) struct PanelFades {
    pub(super) effects: Option<PanelEffects>,
    otona: Option<needy::postfx::Tween>,
    noisy: Option<needy::postfx::Tween>,
}

impl PanelFades {
    pub(super) fn sync_materials(&self, materials: &mut HashMap<&'static str, PostFx>) {
        let Some(effects) = &self.effects else { return };
        let profiles = || effects.volumes.iter().filter_map(|v| v.profile);
        if profiles().all(|name| materials.contains_key(name)) {
            return;
        }
        materials.retain(|name, _| !PANEL_PROFILES.contains(name) || profiles().any(|p| p == *name));
        for name in profiles() {
            if !materials.contains_key(name) {
                if let Some(fx) = PostFx::new(name) {
                    materials.insert(name, fx);
                }
            }
        }
    }

    fn passes(&self) -> impl Iterator<Item = (&'static str, f32)> + '_ {
        self.effects
            .iter()
            .flat_map(|effects| &effects.volumes)
            .filter(|v| v.active && v.weight > 0.0)
            .filter_map(|v| Some((v.profile?, v.weight.min(1.0))))
    }

    pub(super) fn start(&mut self, kind: &str, now: f64) -> bool {
        use needy::postfx::{Ease, Tween};
        match kind {
            "Otona" => self.otona = Some(Tween::new(0.0, 1.0, 1.0, Ease::OutQuad, now)),
            "Noisy" => {
                self.otona = Some(Tween::new(0.0, 0.0, 1.0, Ease::Linear, now));
                let from = self.weight("Noisy", needy::postfx::default_weight("Noisy"), now);
                self.noisy = Some(Tween::new(from, 1.0, 1.0, Ease::InExpo, now));
            }
            _ => return false,
        }
        true
    }

    pub(super) fn retain(&mut self, active: &[&str]) {
        if !active.contains(&"Otona") {
            self.otona = None;
        }
        if !active.contains(&"Noisy") {
            self.noisy = None;
        }
    }

    fn weight(&self, name: &str, shared: f32, now: f64) -> f32 {
        match name {
            "Otona" => self.otona,
            "Noisy" => self.noisy,
            _ => None,
        }
        .map_or(shared, |t| t.sample(now).0)
    }
}

#[test]
fn noisy_reselection_preserves_its_current_weight_and_resets_otona() {
    let mut fades = PanelFades::default();
    fades.start("Noisy", 0.0);
    fades.start("Otona", 0.25);
    assert_eq!(fades.weight("Otona", 0.0, 0.5), 0.4375);
    fades.start("Noisy", 0.5);
    assert_eq!(fades.weight("Otona", 0.0, 0.5), 0.0);
    assert_eq!(fades.weight("Noisy", 0.0, 0.5), 0.03125);
    assert_eq!(fades.weight("Noisy", 0.0, 1.0), 0.0615234375);
    fades.start("Noisy", 1.5);
    assert_eq!(fades.weight("Noisy", 0.0, 1.5), 1.0);
}

#[test]
fn otona_and_noisy_fade_without_changing_background_weight() {
    let mut fades = PanelFades::default();
    assert!(fades.start("Otona", 0.0));
    assert_eq!(fades.weight("Otona", 0.17, 0.5), 0.75);
    assert_eq!(fades.weight("Otona", 0.17, 1.0), 1.0);
    assert!(fades.start("Noisy", 1.0));
    assert_eq!(fades.weight("Otona", 0.17, 1.5), 0.0);
    assert_eq!(fades.weight("BloomLight", 0.17, 1.5), 0.17);
    assert_eq!(fades.weight("Noisy", 0.17, 1.5), 0.03125);
    assert_eq!(fades.weight("Noisy", 0.17, 2.0), 1.0);
    fades.retain(&[]);
    assert_eq!(fades.weight("Noisy", 0.17, 2.0), 0.17);
}

#[derive(Default)]
pub(super) struct Anmaku {
    tween: Option<needy::postfx::Tween>,
}

impl Anmaku {
    pub(super) fn start(&mut self, active: &mut Vec<&'static str>, target: f32, now: f64) {
        needy::postfx::switch_enable(active, "Anmaku");
        self.tween = Some(needy::postfx::Tween::new(
            0.0,
            target,
            0.8,
            needy::postfx::Ease::OutQuad,
            now,
        ));
    }

    pub(super) fn reset(&mut self) {
        self.tween = None;
    }

    pub(super) fn sample(&mut self, active: &[&str], now: f64) -> Option<f32> {
        if !active.contains(&"Anmaku") {
            self.reset();
        }
        self.tween.map(|t| t.sample(now).0)
    }
}

fn pass_weight(name: &str, shared: f32, anmaku: Option<f32>) -> f32 {
    match name {
        "Anmaku" => anmaku.unwrap_or(shared),
        "Powapowa" => 1.0,
        _ => shared,
    }
}

#[test]
fn yugami_tracks_shared_weight_while_powapowa_keeps_scene_weight() {
    let scene_weight = needy::postfx::default_weight("Powapowa");
    assert_eq!(scene_weight, 1.0);
    for shared in [0.0, 0.001, 0.5, 1.0] {
        assert_eq!(pass_weight("Yugami", shared, Some(0.2)), shared);
        assert_eq!(pass_weight("Powapowa", shared, Some(0.2)), scene_weight);
    }
}

#[test]
fn anmaku_restarts_without_dimming_other_passes() {
    let mut active = vec!["BloomLight"];
    let mut fade = Anmaku::default();
    for (i, target) in [0.2, 0.3, 0.4, 0.0, 1.0].into_iter().enumerate() {
        let start = i as f64;
        fade.start(&mut active, target, start);
        assert_eq!(active, ["BloomLight", "Anmaku"]);
        for (elapsed, factor) in [(0.0, 0.0), (0.4, 0.75), (0.8, 1.0), (0.95, 1.0)] {
            let w = fade.sample(&active, start + elapsed);
            assert_eq!(pass_weight("BloomLight", 0.17, w), 0.17);
            assert!((pass_weight("Anmaku", 0.17, w) - target * factor).abs() < 0.00001);
        }
    }
    assert_eq!(fade.sample(&[], 6.0), None);
    assert_eq!(pass_weight("Anmaku", 0.5, fade.sample(&active, 7.0)), 0.5);
}

fn noise_passes(day: f32, poem: f32) -> impl Iterator<Item = (&'static str, f32)> {
    [("DayPassingNoise", day), ("PoemNoise", poem)]
        .into_iter()
        .filter(|&(_, weight)| weight > 0.0)
}

#[test]
fn noise_passes_keep_the_last_twenty_ms_of_out_expo() {
    use needy::{daypass, poem};
    let poem_tail = poem::clean_frame(0.18).noise;
    for day_tail in [
        daypass::frame(4, 5, 0, daypass::RELEASE_AT + 0.18).noise,
        daypass::years_frame(daypass::YEARS_CALLBACK + 0.18).noise,
    ] {
        assert!((day_tail - 1.0 / 512.0).abs() < 0.000001);
        assert!((poem_tail - 1.0 / 512.0).abs() < 0.000001);
        assert!(noise_passes(day_tail, poem_tail).eq([("DayPassingNoise", day_tail), ("PoemNoise", poem_tail),]));
    }
    let poem_end = poem::clean_frame(poem::CLEAN_NOISE).noise;
    for day_end in [
        daypass::frame(4, 5, 0, daypass::TOTAL).noise,
        daypass::years_frame(daypass::YEARS_TOTAL).noise,
    ] {
        assert!(noise_passes(day_end, poem_end).next().is_none());
        assert!(noise_passes(day_end, poem_tail).eq([("PoemNoise", poem_tail)]));
    }
}

pub(super) fn post_target(sw: f32, sh: f32) -> RenderTarget {
    let target = render_target(sw.max(1.0) as u32, sh.max(1.0) as u32);
    target.texture.set_filter(FilterMode::Nearest);
    target
}

pub(super) fn composite(
    post_fx: &HashMap<&str, PostFx>,
    main: &RenderTarget,
    scratch: &mut Option<(RenderTarget, f64)>,
    (sw, sh): (f32, f32),
    shader_active: &[&str],
    shader_w: f32,
    anmaku: Option<f32>,
    fades: &PanelFades,
    daypass_noise: f32,
    poem_noise: f32,
    tilt: f32,
) {
    set_default_camera();
    reset_scissor();
    let mut fx_list: Vec<(&PostFx, f32)> = Vec::new();
    let now = get_time();
    for k in shader_active {
        let weight = fades.weight(k, pass_weight(k, shader_w, anmaku), now);
        if weight > 0.0 {
            if let Some(fx) = post_fx.get(*k) {
                fx_list.push((fx, weight));
            }
        }
    }
    for (name, weight) in fades.passes() {
        if let Some(fx) = post_fx.get(name) {
            fx_list.push((fx, weight));
        }
    }
    for (name, weight) in noise_passes(daypass_noise, poem_noise) {
        if let Some(fx) = post_fx.get(name) {
            fx_list.push((fx, weight));
        }
    }
    if fx_list.len() < 2 && scratch.as_ref().is_some_and(|(_, last)| now - last > 10.) {
        *scratch = None;
    }
    if fx_list.len() == 1 {
        let (fx, w) = fx_list[0];
        fx.apply_to(&main.texture, w, tilt);
    } else if fx_list.is_empty() {
        if let Some(copy) = post_fx.get("OpaqueCopy") {
            copy.apply_to(&main.texture, 1.0, tilt);
            return;
        }
        draw_texture_ex(
            &main.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(sw, sh)),
                rotation: -tilt,
                flip_y: RT_PLAIN_FLIP,
                ..Default::default()
            },
        );
    } else {
        let (second, last) = scratch.get_or_insert_with(|| (post_target(sw, sh), now));
        *last = now;
        let targets = [main, &*second];
        let mut src = main.texture.clone();
        let mut dst_first = true;
        for (fx, w) in fx_list {
            let dst = targets[usize::from(dst_first)].clone();
            set_camera(&camera_for_rt(
                sw,
                sh,
                Viewport {
                    k: 1.0,
                    ox: 0.0,
                    oy: 0.0,
                },
                dst.clone(),
            ));
            clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
            fx.apply_to(&src, w, 0.0);
            set_default_camera();
            src = dst.texture.clone();
            dst_first = !dst_first;
        }
        draw_texture_ex(
            &src,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(sw, sh)),
                rotation: -tilt,
                flip_y: false,
                ..Default::default()
            },
        );
    }
}

#[test]
fn panel_passes_follow_sampled_volumes_without_shared_fades() {
    use needy::scene::{gothic::apply_panel_with_effects, main_scene};
    let mut roots = main_scene();
    let mut fades = PanelFades::default();
    fades.start("Noisy", 0.0);
    let mut sample = |id, phase, time| {
        fades.effects = apply_panel_with_effects(&mut roots, id, phase, time);
        fades.passes().collect::<Vec<_>>()
    };
    assert!(sample("Kenjo", "win", 0.3).is_empty());
    assert_eq!(sample("Yachin", "in", 0.0), [("grandendlv2", 1.0)]);
    assert_eq!(sample("Yachin", "win", 0.3), [("grandendlv2", 1.0)]);
    let passes = sample("Yachin", "win_stop", 10.0 / 60.0);
    assert_eq!(
        passes.iter().map(|p| p.0).collect::<Vec<_>>(),
        ["grandend", "grandendlv2"]
    );
    assert!(passes.iter().all(|p| (p.1 - 0.5).abs() < 0.00001));
    assert!(sample("Yachin", "out", 1.0).is_empty());
    assert_eq!(sample("Yachin", "idle", 0.0), [("grandend", 1.0), ("grandendlv2", 1.0)]);
}
