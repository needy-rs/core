use super::{layout, HashMap, Node, OnceLock};
use crate::anim::Clip;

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
    a + (b - a) * u * u * (3.0 - 2.0 * u)
        + dt * u * (1.0 - u) * ((1.0 - u) * outgoing - u * incoming)
}

pub fn apply_panel(roots: &mut [Node], id: &str, phase: &str, elapsed: f32) -> bool {
    static PANELS: OnceLock<HashMap<String, Panel>> = OnceLock::new();
    let panels = PANELS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/chance_panels.json")).unwrap()
    });
    let Some(panel) = panels.get(id) else {
        return false;
    };
    let (phase, time) = if phase == "in" && elapsed >= panel.idle_start + panel.blend {
        ("idle", elapsed - panel.idle_start)
    } else {
        (phase, elapsed)
    };
    let Some(state) = panel.states.get(phase) else {
        return false;
    };
    let clip = &state.clip;
    if phase == "out" && time >= clip.stop {
        return false;
    }
    let time = if clip.looped && clip.stop > 0.0 {
        time % clip.stop
    } else {
        time
    };
    if !super::super::chance_effect(roots, id, Some((clip, time))) {
        return false;
    }
    let Some(root) = layout(roots, &format!("ChanceEffect_{id}Layout")) else {
        return false;
    };
    for (path, attr, keys) in &state.curves {
        let Some(node) = path
            .split('/')
            .filter(|s| !s.is_empty())
            .try_fold(&mut *root, |parent, name| {
                parent.children.iter_mut().find(|child| child.name == name)
            })
        else {
            continue;
        };
        let value = sample(keys, time);
        match attr.as_str() {
            "m_IsActive" => node.active = value >= 0.5,
            "m_Alpha" => {
                if let Some(group) = &mut node.canvas_group {
                    group.alpha = value;
                }
            }
            "m_AnchoredPosition.x" | "m_AnchoredPosition.y" => {
                node.xf.pos.get_or_insert([0.0; 2])[usize::from(attr.ends_with('y'))] = value;
            }
            "x" | "y" => node.xf.scale.get_or_insert([1.0; 2])[usize::from(attr == "y")] = value,
            _ => {
                if let Some(channel) = attr.strip_prefix("m_Color.").and_then(|c| "rgba".find(c)) {
                    if let Some(img) = &mut node.image {
                        img.color[channel] = value;
                    }
                }
            }
        }
    }
    true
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
        assert!(items.iter().any(|item| matches!(&item.kind,
            crate::scene::Kind::Image { sprite: Some(sp), .. } if sp.png.ends_with(file))), "{id}");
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
