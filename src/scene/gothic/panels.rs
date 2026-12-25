use super::{layout, HashMap, Node, OnceLock};
use crate::anim::Clip;
use crate::scene::{self, Rect};

type Key = (f32, f32, Option<f32>, Option<f32>);

#[derive(serde::Deserialize)]
struct State {
    #[serde(flatten)]
    clip: Clip,
    curves: Vec<(String, String, Vec<Key>)>,
}

#[derive(serde::Deserialize)]
struct Panel {
    states: HashMap<String, State>,
    idle_start: f32,
    blend: f32,
}

fn sample(keys: &[Key], time: f32) -> f32 {
    let i = keys.partition_point(|k| k.0 <= time);
    if i == 0 {
        return keys[0].1;
    }
    let (t, a, _, out) = keys[i - 1];
    let Some(&(end, b, Some(incoming), _)) = keys.get(i) else {
        return a;
    };
    let Some(outgoing) = out else { return a };
    let dt = end - t;
    let u = (time - t) / dt;
    super::hermite(a, b, u, dt * outgoing, dt * incoming)
}

#[derive(Debug)]
pub struct PanelVolume {
    pub path: &'static str,
    pub profile: Option<&'static str>,
    pub active: bool,
    pub weight: f32,
}

#[derive(Debug, Default)]
pub struct PanelEffects {
    pub volumes: Vec<PanelVolume>,
    pub tint_all_sprites: Option<(&'static str, bool)>,
}

fn profile(id: &str, path: &str) -> Option<&'static str> {
    match (id, path) {
        ("Angel", "PostEffect") => Some("AngelHaisin"),
        ("Angel", "PostEffectwin") => Some("AngelHaisin_win"),
        ("Yachin", "HaishinPostEffect") => Some("grandend"),
        ("Yachin", "HaishinPostEffectlv2") => Some("grandendlv2"),
        ("Vaporwave", "HaishinPostEffect") => Some("grandendlv4"),
        ("Vaporwave", "HaishinPostEffectlv2") => Some("grandendlv5"),
        _ => None,
    }
}

pub fn apply_panel(roots: &mut [Node], id: &str, phase: &str, elapsed: f32) -> bool {
    apply_panel_with_effects(roots, id, phase, elapsed).is_some()
}

pub fn apply_panel_with_effects(
    roots: &mut [Node],
    id: &str,
    phase: &str,
    elapsed: f32,
) -> Option<PanelEffects> {
    static PANELS: OnceLock<HashMap<String, Panel>> = OnceLock::new();
    let panels = PANELS.get_or_init(|| {
        let mut panels: HashMap<String, Panel> = serde_json::from_str(
            include_str!(concat!(env!("OUT_DIR"), "/data/chance_panels.json")),
        ).unwrap();
        for panel in panels.values_mut() {
            for state in panel.states.values_mut() {
                let clip = &mut state.clip;
                if clip.looped {
                    let stop = (clip.stop * 60.0).round() / 60.0;
                    if (clip.stop - stop).abs() <= f32::EPSILON * clip.stop {
                        clip.stop = stop;
                    }
                }
                for track in &mut clip.tracks {
                    for (time, _) in &mut track.frames {
                        let sample = (*time * 60.0).round() / 60.0;
                        if (*time - sample).abs() <= 0.00005 {
                            *time = sample;
                        }
                    }
                }
            }
        }
        panels
    });
    let panel = panels.get(id)?;
    let transition = phase == "in" && elapsed >= panel.idle_start;
    let idle_time = elapsed - panel.idle_start;
    let (phase, time) = if transition && idle_time >= panel.blend {
        ("idle", elapsed - panel.idle_start)
    } else {
        (phase, elapsed)
    };
    let state = panel.states.get(phase)?;
    let clip = &state.clip;
    if phase == "out" && time >= clip.stop {
        return None;
    }
    let blend = if transition && phase == "in" {
        idle_time / panel.blend
    } else {
        0.0
    };
    let idle = &panel.states["idle"];
    let frames = if blend >= 0.5 {
        (&idle.clip, idle_time)
    } else {
        (clip, time)
    };
    if !scene::chance_effect(roots, id, Some(frames)) {
        return None;
    }
    let time = if clip.looped && clip.stop > 0.0 {
        super::loop_time(time, clip.stop)
    } else {
        time
    };
    let root = layout(roots, &format!("ChanceEffect_{id}Layout"))?;
    let defaults = super::channels::defaults(&format!("ChanceEffect_{id}Layout"));
    for track in &panel.states["win"].clip.tracks {
        if frames.0.tracks.iter().any(|t| t.path == track.path) {
            continue;
        }
        let Some((node, original)) = super::channels::binding(root, defaults, &track.path) else {
            continue;
        };
        if let (Some(image), Some(base)) = (&mut node.image, &original.image) {
            image.sprite.clone_from(&base.sprite);
        }
    }
    let bindings: std::collections::BTreeSet<_> = panel.states.values()
        .flat_map(|state| state.curves.iter().map(|(path, attr, _)| (path, attr)))
        .collect();
    let value = |state: &State, path: &str, attr: &str, time: f32| {
        state.curves.iter().find(|(p, a, _)| p == path && a == attr)
            .map(|(_, _, keys)| sample(keys, time))
    };
    let mut effects = PanelEffects::default();
    for (path, attr) in bindings {
        let source = value(state, path, attr, time);
        let target = value(idle, path, attr, idle_time);
        let blended = |base| {
            let start = source.unwrap_or(base);
            start + blend * (target.unwrap_or(base) - start)
        };
        match attr.as_str() {
            "weight" => effects.volumes.push(PanelVolume {
                path,
                profile: profile(id, path),
                active: false,
                weight: blended(1.0),
            }),
            "m_tintAllSprites" => {
                effects.tint_all_sprites = Some((path, blended(0.0) >= 0.5));
            }
            _ => super::channels::apply(root, defaults, path, attr, source, target, blend),
        }
    }
    for volume in &mut effects.volumes {
        volume.active = root.children.iter().any(|n| n.name == volume.path && n.active);
    }
    if matches!(id, "Trouble" | "Danger") {
        for group in &mut root.children {
            masked_tiles(group);
        }
    } else if id == "Chainsaw" {
        for group in &mut root.children {
            if group.name == "LeftGroup" {
                for child in &mut group.children {
                    let scale = child.xf.scale.get_or_insert([1.0; 2]);
                    scale[0] = -scale[0].abs();
                    if matches!(child.name.as_str(), "Chainsaw" | "Shutter") {
                        let pos = child.xf.pos.get_or_insert([0.0; 2]);
                        pos[0] = -pos[0].abs();
                    }
                }
            }
            if let Some(mask) = layout(&mut group.children, "ShutterColorMask") {
                shutter_strip(mask);
            }
        }
    }
    Some(effects)
}

fn shutter_strip(mask: &mut Node) {
    if !mask.active {
        return;
    }
    let Some(child) = mask.children.first_mut() else {
        return;
    };
    let Some(sprite) = child.image.as_mut().and_then(|i| i.sprite.as_mut()) else {
        return;
    };
    let Some([w, h]) = child.xf.size else { return };
    let Some([_, mh]) = mask.xf.size else { return };
    let y = child.xf.pos.unwrap_or_default()[1];
    let lo = (y - h / 2.0).max(-mh / 2.0);
    let hi = (y + h / 2.0).min(mh / 2.0);
    child.active = hi > lo;
    child.xf.scale = Some([mask.xf.scale.unwrap_or([1.0; 2])[0], (hi - lo).max(0.0) / h]);
    child.xf.pos = Some([0.0, (lo + hi) / 2.0]);
    sprite.rect = Some([
        0.0,
        (lo - y + h / 2.0) / 2.0,
        w / 2.0,
        (hi - lo).max(0.0) / 2.0,
    ]);
}

fn masked_tiles(group: &mut Node) {
    let Some([width, height]) = group.xf.size else {
        return;
    };
    let mirrored = group.xf.scale.is_some_and(|s| s[0] < 0.0);
    if let Some(mask) = &mut group.image {
        mask.color[3] = 0.0;
    }
    let bounds = Rect {
        x: 0.0,
        y: 0.0,
        w: width,
        h: height,
    };
    for layer in &mut group.children {
        let Some(image) = &mut layer.image else {
            continue;
        };
        if layer.name == "Bg" {
            image.sprite = Some(scene::solid_sprite());
            layer.xf.pos = Some([0.0; 2]);
            layer.xf.size = Some([width, height]);
            layer.xf.scale = Some([1.0; 2]);
            continue;
        }
        if image.kind != 2 {
            continue;
        }
        let Some([sx, sy, sw, sh]) = image.sprite.as_ref().and_then(|s| s.rect) else {
            continue;
        };
        let r = scene::layout(&layer.xf, bounds);
        let [dx, dy] = layer.xf.scale.unwrap_or([1.0; 2]);
        let x = if mirrored { width - r.x } else { r.x };
        let tw = sw * dx.abs();
        let th = sh * dy;
        layer.children.clear();
        image.enabled = false;
        let mut tile = layer.clone();
        let img = tile.image.as_mut().unwrap();
        img.enabled = true;
        img.kind = 0;
        tile.xf.amin = Some([0.0; 2]);
        tile.xf.amax = Some([0.0; 2]);
        tile.xf.pivot = Some([0.0; 2]);
        tile.xf.scale = Some([1.0; 2]);
        for row in 0..(r.h / th).ceil() as usize {
            let bottom = r.y + row as f32 * th;
            let y0 = bottom.max(0.0);
            let y1 = (bottom + th).min(r.y + r.h).min(height);
            if y1 <= y0 {
                continue;
            }
            for col in 0..(r.w.abs() / tw).ceil() as usize {
                let left = x + col as f32 * tw;
                let x0 = left.max(0.0);
                let x1 = (left + tw).min(x + r.w.abs()).min(width);
                if x1 <= x0 {
                    continue;
                }
                let mut part = tile.clone();
                part.xf.pos = Some([x0 - r.x, y0 - r.y]);
                part.xf.size = Some([x1 - x0, y1 - y0]);
                part.image.as_mut().unwrap().sprite.as_mut().unwrap().rect = Some([
                    sx + (x0 - left) / dx.abs(),
                    sy + (y0 - bottom) / dy,
                    (x1 - x0) / dx.abs(),
                    (y1 - y0) / dy,
                ]);
                layer.children.push(part);
            }
        }
    }
}

#[test]
fn warning_tiles_stay_inside_both_masks_and_pulse_in_idle() {
    let mut roots = scene::main_scene();
    for id in ["Danger", "Trouble"] {
        let name = format!("ChanceEffect_{id}Layout");
        for (phase, time, alpha) in [
            ("idle", 0.05, 0.0),
            ("idle", 0.36, 1.0),
            ("in", 0.72, 0.0),
            ("win_stop", 0.0, 1.0),
            ("win", 0.55, 1.0),
        ] {
            assert!(apply_panel(&mut roots, id, phase, time));
            let items = scene::draw_list(&roots, Some(&name));
            for side in ["LeftGroup", "RightGroup"] {
                let mask = items.iter().find(|i| i.path.ends_with(side)).unwrap();
                let left = mask.rect.x.min(mask.rect.x + mask.rect.w);
                let right = left + mask.rect.w.abs();
                let mut count = 0;
                for item in items.iter().filter(|i| i.path.contains(side)) {
                    assert!(
                        (item.alpha - alpha).abs() < 0.001,
                        "{id} {phase} {}",
                        item.alpha
                    );
                    if let scene::Kind::Image {
                        sprite: Some(sp),
                        color,
                        ..
                    } = &item.kind
                    {
                        if color[3] == 0.0 {
                            continue;
                        }
                        assert!(
                            item.rect.x >= left - 0.001
                                && item.rect.x + item.rect.w <= right + 0.001,
                            "{} {:?} {left} {right}",
                            item.path,
                            item.rect
                        );
                        if sp.png == "danger_stripe_tile.png" {
                            count += 1;
                        }
                    }
                }
                assert!(count >= 16, "{id} {side} {count}");
            }
        }
    }
}

#[test]
fn chainsaw_mirrors_the_left_saw_and_masks_the_color_sweep() {
    let mut roots = scene::main_scene();
    for (phase, time) in [("idle", 0.3), ("win", 0.24)] {
        assert!(apply_panel(&mut roots, "Chainsaw", phase, time));
        let items = scene::draw_list(&roots, Some("ChanceEffect_ChainsawLayout"));
        let saw = items
            .iter()
            .find(|i| i.path.ends_with("LeftGroup/Chainsaw"))
            .unwrap();
        assert_eq!(saw.rect.w, -600.0);
        assert!((saw.rect.x + saw.rect.w * 0.5 - 66.0).abs() < 0.01);
        let strips: Vec<_> = items
            .iter()
            .filter(|i| i.path.ends_with("/ShutterColor"))
            .collect();
        assert_eq!(strips.len(), if phase == "win" { 2 } else { 0 });
        for strip in strips {
            assert!((strip.rect.h - 172.0).abs() < 0.01);
        }
    }
}

#[test]
fn chainsaw_shutter_blends_into_idle_during_entry() {
    let mut roots = scene::main_scene();
    assert!(apply_panel(&mut roots, "Chainsaw", "in", 0.05));
    let root = layout(&mut roots, "ChanceEffect_ChainsawLayout").unwrap();
    for group in &mut root.children {
        let shutter = layout(&mut group.children, "Shutter").unwrap();
        assert!((shutter.xf.pos.unwrap()[1] - 80.0).abs() < 0.001);
    }
}

#[test]
fn win_sprites_follow_their_own_controller_and_loop() {
    let mut roots = crate::scene::main_scene();
    for (id, time, file) in [
        ("Chainsaw", 0.1, "chainsaw_win_001.png"),
        ("Body", 0.1, "body_light_005.png"),
        ("Chainsaw", 1.12, "chainsaw_win_001.png"),
    ] {
        assert!(apply_panel(&mut roots, id, "win", time));
        let items = crate::scene::draw_list(&roots, Some(&format!("ChanceEffect_{id}Layout")));
        assert!(
            items.iter().any(|item| matches!(&item.kind,
            crate::scene::Kind::Image { sprite: Some(sp), .. } if sp.png.ends_with(file))),
            "{id}"
        );
    }
}

#[test]
fn controller_specific_out_durations() {
    let mut roots = crate::scene::main_scene();
    for (id, stop) in [
        ("Trouble", 0.08333),
        ("Danger", 0.08333),
        ("Angel", 0.1),
        ("Chainsaw", 0.15),
        ("Body", 0.26667),
        ("Porori", 0.5),
        ("Kenjo", 0.4),
        ("Yachin", 0.13333),
        ("Vaporwave", 0.45),
    ] {
        assert!(apply_panel(&mut roots, id, "out", stop - 0.001), "{id}");
        assert!(!apply_panel(&mut roots, id, "out", stop + 0.001), "{id}");
    }
}

#[test]
fn non_gothic_entry_timing_matches_each_original_controller() {
    let panels: HashMap<String, Panel> = serde_json::from_str(
        include_str!(concat!(env!("OUT_DIR"), "/data/chance_panels.json")),
    ).unwrap();
    assert_eq!(panels.len(), 9);
    for (id, panel) in panels {
        for track in panel.states.values().flat_map(|state| &state.clip.tracks) {
            assert!(panel.states["win"].clip.tracks.iter().any(|t| t.path == track.path), "{id}");
        }
        let controller_id = if id == "Trouble" { "Danger" } else { &id };
        let controller = std::fs::read_to_string(format!(
            "assets_export/ExportedProject/Assets/AnimatorController/ChanceEffect_{controller_id}.controller",
        )).unwrap();
        assert_eq!(controller.matches("AnimatorStateTransition:").count(), 1, "{id}");
        let field = |name| -> f32 {
            controller.lines().find_map(|line| line.trim().strip_prefix(name))
                .unwrap().parse().unwrap()
        };
        assert_eq!(field("m_HasExitTime: "), 1.0, "{id}");
        assert_eq!(field("m_HasFixedDuration: "), 1.0, "{id}");
        assert_eq!(field("m_TransitionOffset: "), 0.0, "{id}");
        assert_eq!(panel.blend, field("m_TransitionDuration: "), "{id}");
        let expected = panel.states["in"].clip.stop * field("m_ExitTime: ");
        assert!((panel.idle_start - expected).abs() <= f32::EPSILON, "{id}");
    }
}
