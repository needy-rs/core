use super::Node;
use std::collections::HashMap;
use std::sync::OnceLock;

mod channels;
mod panels;
#[cfg(test)]
mod tests;
pub use panels::{apply_panel, apply_panel_with_effects, PanelEffects, PanelVolume};

#[derive(serde::Deserialize)]
struct Motion {
    stop: f32,
    tracks: Vec<(String, String, Vec<(f32, f32)>)>,
}

fn loop_time(time: f32, stop: f32) -> f32 {
    let period = (stop * 60.0).round();
    if period <= 0.0 {
        return time;
    }
    let ticks = f64::from(time) * 60.0;
    let nearest = ticks.round();
    let ticks = if (nearest / 60.0) as f32 == time {
        nearest
    } else {
        ticks
    };
    (ticks.rem_euclid(f64::from(period)) / 60.0) as f32
}

fn hermite(a: f32, b: f32, u: f32, outgoing: f32, incoming: f32) -> f32 {
    a + (b - a) * u * u * (3.0 - 2.0 * u) + u * (1.0 - u) * ((1.0 - u) * outgoing - u * incoming)
}

fn sample(keys: &[(f32, f32)], path: &str, attr: &str, time: f32) -> f32 {
    let i = keys.partition_point(|(at, _)| *at <= time);
    if i == 0 {
        return keys[0].1;
    }
    let (start, a) = keys[i - 1];
    let Some(&(end, b)) = keys.get(i) else { return a };
    let dt = end - start;
    let u = (time - start) / dt;
    let name = path.rsplit('/').next().unwrap();
    let (outgoing, incoming) = match (name, attr) {
        ("Flower1" | "Flower2", "m_AnchoredPosition.y") => (b - a, b - a),
        ("Flower1 (1)" | "Flower2 (1)", "m_AnchoredPosition.y") => (0.0, b - a),
        ("Bar1" | "Bar4" | "Bar5" | "Bar6", "m_SizeDelta.y") if (b - a).abs() > 1.0 => (b - a, 0.0),
        ("Chain2", "m_AnchoredPosition.y") if keys.len() == 3 => {
            if i == 1 {
                (0.0, -25.0 * dt)
            } else {
                (-25.0 * dt, 0.0)
            }
        }
        ("Chain1" | "Chain2", "m_AnchoredPosition.y") | ("Frame", "m_Color.r" | "m_Color.g" | "m_Color.b") => {
            (0.0, 0.0)
        }
        _ => return a,
    };
    hermite(a, b, u, outgoing, incoming)
}

fn layout<'a>(nodes: &'a mut [Node], name: &str) -> Option<&'a mut Node> {
    for node in nodes {
        if node.name == name {
            return Some(node);
        }
        if let Some(found) = layout(&mut node.children, name) {
            return Some(found);
        }
    }
    None
}

pub fn apply(roots: &mut [Node], phase: &str, elapsed: f32) -> bool {
    static MOTIONS: OnceLock<HashMap<String, Motion>> = OnceLock::new();
    let motions = MOTIONS
        .get_or_init(|| serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/gothic.json"))).unwrap());
    let idle_start = motions["in"].stop * 0.34782606;
    let blend_duration = 0.25;
    let phase = match phase {
        "in" if elapsed >= idle_start + blend_duration => "idle",
        "out" if elapsed >= motions["out"].stop => return false,
        other => other,
    };
    let Some(motion) = motions.get(phase) else { return false };
    let Some(root) = layout(roots, "ChanceEffect_GothicLayout") else {
        return false;
    };
    root.active = true;
    let time = if phase == "win" {
        loop_time(elapsed, motion.stop)
    } else {
        elapsed
    };
    let defaults = channels::defaults("ChanceEffect_GothicLayout");
    let bindings: std::collections::BTreeSet<_> = motions
        .values()
        .flat_map(|motion| motion.tracks.iter().map(|(path, attr, _)| (path, attr)))
        .collect();
    let weight = if phase == "in" {
        ((elapsed - idle_start) / blend_duration).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let value = |motion: &Motion, path: &str, attr: &str, time: f32| {
        motion
            .tracks
            .iter()
            .find(|(p, a, _)| p == path && a == attr)
            .map(|(_, _, keys)| sample(keys, path, attr, time))
    };
    for (path, attr) in bindings {
        channels::apply(
            root,
            defaults,
            path,
            attr,
            value(motion, path, attr, time),
            value(&motions["idle"], path, attr, elapsed - idle_start),
            weight,
        );
    }
    true
}

#[test]
fn gothic_entry_blends_both_backgrounds_before_clip_end() {
    let mut roots = super::main_scene();
    for (time, expected) in [(0.18333334, -3.8740761), (0.35, -1.51502), (0.5, 0.0)] {
        assert!(apply(&mut roots, "in", time));
        let root = layout(&mut roots, "ChanceEffect_GothicLayout").unwrap();
        for side in ["LeftGroup", "RightGroup"] {
            let group = layout(&mut root.children, side).unwrap();
            let bg = layout(&mut group.children, "Bg2").unwrap();
            let y = bg.xf.pos.unwrap()[1];
            assert!((y - expected).abs() < 0.001, "{side} at {time}: {y}");
        }
    }
}

#[test]
fn gothic_panels_follow_the_stream_phases() {
    let mut roots = super::main_scene();
    assert!(apply(&mut roots, "in", 0.8));
    let items = || super::draw_list(&roots, Some("ChanceEffect_GothicLayout"));
    for side in ["LeftGroup", "RightGroup"] {
        assert!(items().iter().any(|i| i.path.contains(side)));
    }
    assert!(apply(&mut roots, "win", 0.5));
    let win = super::draw_list(&roots, Some("ChanceEffect_GothicLayout"));
    assert!(win.iter().any(|i| i.path.contains("BarGroup/Bar")));
    assert!(apply(&mut roots, "out", 0.05));
    assert!(!apply(&mut roots, "out", 0.12));
}
