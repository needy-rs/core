use crate::windows::Edge;

pub const DIR: &str = "assets/cursor";

pub const SIZE: f32 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Default,

    Hand,

    Horizontal,

    Vertical,

    Diagonal1,

    Diagonal2,

    Hourglass,

    Prohibition,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Default,
        Kind::Hand,
        Kind::Horizontal,
        Kind::Vertical,
        Kind::Diagonal1,
        Kind::Diagonal2,
        Kind::Hourglass,
        Kind::Prohibition,
    ];

    pub fn png(self) -> &'static str {
        match self {
            Kind::Default => "cursor.png",
            Kind::Hand => "cursor_hand.png",
            Kind::Horizontal => "cursor_horizontal.png",
            Kind::Vertical => "cursor_vertical.png",
            Kind::Diagonal1 => "cursor_diagonal1.png",
            Kind::Diagonal2 => "cursor_diagonal2.png",
            Kind::Hourglass => "cursor_hourglass.png",
            Kind::Prohibition => "cursor_prohibition.png",
        }
    }

    pub fn path(self) -> String {
        format!("{DIR}/{}", self.png())
    }

    pub fn hotspot(self) -> (f32, f32) {
        match self {
            Kind::Default => (7.0, 0.0),
            _ => (0.0, 0.0),
        }
    }

    pub fn from_edge(edge: Edge) -> Kind {
        match edge.cursor_kind() {
            0 => Kind::Horizontal,
            1 => Kind::Vertical,
            2 => Kind::Diagonal2,
            _ => Kind::Diagonal1,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hover {
    pub over_clickable: bool,

    pub edge: Option<Edge>,

    pub waiting: bool,

    pub denied: bool,
}

pub fn pick(hover: Hover) -> Kind {
    if hover.denied {
        return Kind::Prohibition;
    }
    if hover.waiting {
        return Kind::Hourglass;
    }
    if hover.over_clickable {
        return Kind::Hand;
    }
    if let Some(e) = hover.edge {
        return Kind::from_edge(e);
    }
    Kind::Default
}

pub fn top_left(mouse: (f32, f32), hotspot: (f32, f32), scale: f32) -> (f32, f32) {
    (mouse.0 - hotspot.0 * scale, mouse.1 - hotspot.1 * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(left: bool, right: bool, top: bool, bottom: bool) -> Edge {
        Edge {
            left,
            right,
            top,
            bottom,
        }
    }

    #[test]
    fn edge_kinds_match_prefabs() {
        assert_eq!(
            Kind::from_edge(edge(true, false, false, false)),
            Kind::Horizontal,
            "LeftEdge"
        );
        assert_eq!(
            Kind::from_edge(edge(false, true, false, false)),
            Kind::Horizontal,
            "RighttEdge"
        );
        assert_eq!(
            Kind::from_edge(edge(false, false, true, false)),
            Kind::Vertical,
            "TopEdge"
        );
        assert_eq!(
            Kind::from_edge(edge(false, false, false, true)),
            Kind::Vertical,
            "BottomEdge"
        );
        assert_eq!(
            Kind::from_edge(edge(false, true, false, true)),
            Kind::Diagonal1,
            "RightBotttonPoint"
        );
        assert_eq!(
            Kind::from_edge(edge(true, false, true, false)),
            Kind::Diagonal1,
            "LeftTopPoint"
        );
        assert_eq!(
            Kind::from_edge(edge(true, false, false, true)),
            Kind::Diagonal2,
            "LeftbottomPoint"
        );
        assert_eq!(
            Kind::from_edge(edge(false, true, true, false)),
            Kind::Diagonal2,
            "RightTopPoint"
        );
    }

    #[test]
    fn pick_follows_call_order() {
        let e = edge(false, true, false, true);
        assert_eq!(pick(Hover::default()), Kind::Default);
        assert_eq!(
            pick(Hover {
                edge: Some(e),
                ..Default::default()
            }),
            Kind::Diagonal1
        );
        assert_eq!(
            pick(Hover {
                edge: Some(e),
                over_clickable: true,
                ..Default::default()
            }),
            Kind::Hand
        );
        assert_eq!(
            pick(Hover {
                waiting: true,
                over_clickable: true,
                edge: Some(e),
                ..Default::default()
            }),
            Kind::Hourglass
        );
        assert_eq!(
            pick(Hover {
                waiting: true,
                denied: true,
                ..Default::default()
            }),
            Kind::Prohibition
        );

        assert_eq!(
            pick(Hover {
                edge: None,
                ..Default::default()
            }),
            Kind::Default
        );
    }

    #[test]
    fn only_default_arrow_uses_project_hotspot() {
        let mouse = (100.0, 50.0);
        let idle = pick(Hover::default());
        assert_eq!(idle.hotspot(), (7.0, 0.0));
        assert_eq!(top_left(mouse, idle.hotspot(), 1.0), (93.0, 50.0));
        assert_eq!(top_left(mouse, idle.hotspot(), 2.0), (86.0, 50.0));
        for k in Kind::ALL.into_iter().filter(|k| *k != Kind::Default) {
            assert_eq!(top_left(mouse, k.hotspot(), 2.0), mouse, "{k:?}");
        }
    }

    #[test]
    fn hotspot_offset() {
        assert_eq!(top_left((100.0, 50.0), (7.0, 3.0), 2.0), (86.0, 44.0));
        assert_eq!(top_left((100.0, 50.0), (7.0, 3.0), 1.0), (93.0, 47.0));
    }

    #[test]
    fn kind_from_position() {
        let (w, h) = (200.0, 100.0);
        let at = |x: f32, y: f32| Edge::hit(false, w, h, x, y).map(Kind::from_edge);
        assert_eq!(at(w + 1.0, 50.0), Some(Kind::Horizontal), "правый край");
        assert_eq!(at(-1.0, 50.0), Some(Kind::Horizontal), "левый край");
        assert_eq!(at(100.0, h + 1.0), Some(Kind::Vertical), "верх");
        assert_eq!(at(100.0, -1.0), Some(Kind::Vertical), "низ");
        assert_eq!(at(-1.0, -1.0), Some(Kind::Diagonal2), "LeftbottomPoint");
        assert_eq!(at(w + 1.0, -1.0), Some(Kind::Diagonal1), "RightBotttonPoint");
        assert_eq!(at(-1.0, h + 1.0), Some(Kind::Diagonal1), "LeftTopPoint");
        assert_eq!(at(w + 1.0, h + 1.0), Some(Kind::Diagonal2), "RightTopPoint");
        assert_eq!(at(100.0, 50.0), None, "тело окна — не зона ресайза");

        let edge = Edge::hit(false, w, h, w + 1.0, h + 1.0);
        assert_eq!(
            pick(Hover {
                over_clickable: true,
                edge,
                ..Default::default()
            }),
            Kind::Hand
        );
        assert_eq!(
            pick(Hover {
                over_clickable: false,
                edge,
                ..Default::default()
            }),
            Kind::Diagonal2
        );
    }

    #[test]
    fn sprite_paths_exist() {
        for k in Kind::ALL {
            assert_eq!(k.path(), format!("{DIR}/{}", k.png()));
            let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(k.path());
            assert!(p.exists(), "нет файла {}", p.display());
        }

        assert_eq!(Kind::Default.png(), "cursor.png");
        assert_eq!(Kind::Hand.png(), "cursor_hand.png");
        assert_eq!(Kind::Hourglass.png(), "cursor_hourglass.png");
        assert_eq!(Kind::Prohibition.png(), "cursor_prohibition.png");
    }
}
