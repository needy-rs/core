use super::{HashMap, Node, OnceLock};

pub(super) fn defaults(name: &str) -> &'static Node {
    static ROOTS: OnceLock<HashMap<String, Node>> = OnceLock::new();
    fn collect(nodes: Vec<Node>, roots: &mut HashMap<String, Node>) {
        for node in nodes {
            if node.name.starts_with("ChanceEffect_") && node.name.ends_with("Layout") {
                roots.insert(node.name.clone(), node);
            } else {
                collect(node.children, roots);
            }
        }
    }
    &ROOTS.get_or_init(|| {
        let mut roots = HashMap::new();
        collect(super::super::main_scene(), &mut roots);
        roots
    })[name]
}

fn value(node: &Node, attr: &str) -> Option<f32> {
    match attr {
        "m_IsActive" => Some(u8::from(node.active) as f32),
        "m_Alpha" => node.canvas_group.as_ref().map(|group| group.alpha),
        "m_AnchoredPosition.x" | "m_AnchoredPosition.y" => {
            Some(node.xf.pos.unwrap_or([0.0; 2])[usize::from(attr.ends_with('y'))])
        }
        "m_SizeDelta.y" => Some(node.xf.size.unwrap_or([0.0; 2])[1]),
        "x" | "y" => Some(node.xf.scale.unwrap_or([1.0; 2])[usize::from(attr == "y")]),
        _ => attr
            .strip_prefix("m_Color.")
            .and_then(|c| "rgba".find(c))
            .and_then(|channel| node.image.as_ref().map(|image| image.color[channel])),
    }
}

pub(super) fn binding<'a, 'b>(
    mut node: &'a mut Node,
    mut default: &'b Node,
    path: &str,
) -> Option<(&'a mut Node, &'b Node)> {
    for name in path.split('/').filter(|name| !name.is_empty()) {
        node = node.children.iter_mut().find(|child| child.name == name)?;
        default = default.children.iter().find(|child| child.name == name)?;
    }
    Some((node, default))
}

pub(super) fn apply(
    root: &mut Node,
    defaults: &Node,
    path: &str,
    attr: &str,
    source: Option<f32>,
    target: Option<f32>,
    weight: f32,
) {
    let Some((node, default)) = binding(root, defaults, path) else {
        return;
    };
    let Some(base) = value(default, attr) else { return };
    let source = source.unwrap_or(base);
    let target = target.unwrap_or(base);
    let value = source + weight * (target - source);
    match attr {
        "m_IsActive" => node.active = value >= 0.5,
        "m_Alpha" => {
            if let Some(group) = &mut node.canvas_group {
                group.alpha = value;
            }
        }
        "m_AnchoredPosition.x" | "m_AnchoredPosition.y" => {
            node.xf.pos.get_or_insert([0.0; 2])[usize::from(attr.ends_with('y'))] = value;
        }
        "m_SizeDelta.y" => node.xf.size.get_or_insert([0.0; 2])[1] = value,
        "x" | "y" => node.xf.scale.get_or_insert([1.0; 2])[usize::from(attr == "y")] = value,
        _ => {
            if let Some(channel) = attr.strip_prefix("m_Color.").and_then(|c| "rgba".find(c)) {
                if let Some(image) = &mut node.image {
                    image.color[channel] = value;
                }
            }
        }
    }
}
