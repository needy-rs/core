use super::Node;
use std::collections::HashMap;
use std::sync::OnceLock;

mod panels;
pub use panels::apply_panel;

#[derive(serde::Deserialize)]
struct Motion {
    stop: f32,
    tracks: Vec<(String, String, Vec<(f32, f32)>)>,
}

fn layout<'a>(nodes: &'a mut [Node], name: &str) -> Option<&'a mut Node> {
    for node in nodes {
        if node.name == name { return Some(node); }
        if let Some(found) = layout(&mut node.children, name) { return Some(found); }
    }
    None
}

pub fn apply(roots: &mut [Node], phase: &str, elapsed: f32) -> bool {
    static MOTIONS: OnceLock<HashMap<String, Motion>> = OnceLock::new();
    let motions = MOTIONS.get_or_init(|| serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/gothic.json"))).unwrap());
    let phase = match phase {
        "in" if elapsed >= motions["in"].stop => "idle",
        "win_stop" => "idle",
        "out" if elapsed >= motions["out"].stop => return false,
        other => other,
    };
    let Some(motion) = motions.get(phase) else { return false };
    let Some(root) = layout(roots, "ChanceEffect_GothicLayout") else { return false };
    root.active = true;
    let time = if phase == "win" { elapsed % motion.stop } else { elapsed };
    for (path, attr, keys) in &motion.tracks {
        let Some(node) = path.split('/').try_fold(&mut *root, |parent, name| {
            parent.children.iter_mut().find(|child| child.name == name)
        }) else { continue };
        let index = keys.partition_point(|(at, _)| *at <= time).saturating_sub(1);
        let value = keys[index].1;
        match attr.as_str() {
            "m_IsActive" => node.active = value != 0.0,
            "m_AnchoredPosition.y" => node.xf.pos.get_or_insert([0.0; 2])[1] = value,
            "m_SizeDelta.y" => node.xf.size.get_or_insert([0.0; 2])[1] = value,
            "x" | "y" => node.xf.scale.get_or_insert([1.0; 2])[usize::from(attr == "y")] = value,
            _ => if let Some(image) = node.image.as_mut() {
                if let Some(channel) = attr.strip_prefix("m_Color.").and_then(|c| "rgba".find(c)) {
                    image.color[channel] = value;
                }
            },
        }
    }
    true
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
