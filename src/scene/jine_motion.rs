use super::*;

fn tint(start: [f32; 3], age: f64) -> [f32; 4] {
    let phase = (age.max(0.0) / 1.2) % 2.0;
    let t = (1.0 - (phase - 1.0).powi(2)) as f32;
    let channel = |a: f32, b: f32| a * (1.0 - t) + b * t;
    [
        channel(start[0], 0.8),
        channel(start[1], 1.0),
        channel(start[2], 0.0),
        1.0,
    ]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct JineReactionFade {
    visible: Option<bool>,
    since: f64,
    from: f32,
}

impl JineReactionFade {
    fn opacity(&self, now: f64) -> f32 {
        let Some(visible) = self.visible else { return 1.0 };
        let target = if visible { 0.5 } else { 0.0 };
        let t = ((now - self.since) / 0.4).clamp(0.0, 1.0);
        let arc = (1.0 - (2.0 * t.min(1.0 - t)).powi(2)).sqrt() as f32;
        let progress = 0.5 * if t < 0.5 { 1.0 - arc } else { 1.0 + arc };
        self.from + (target - self.from) * progress
    }

    pub fn apply(&mut self, view: &JineView, items: &mut [Item]) {
        let visible = view.input.is_some() || !view.options.is_empty() || !view.stamps_hidden;
        let alpha = self.opacity(view.now);
        if self.visible != Some(visible) {
            self.from = alpha;
            self.since = view.now;
            self.visible = Some(visible);
        }
        background(items, alpha);
    }
}

fn background(items: &mut [Item], alpha: f32) {
    if let Some(item) = items.iter_mut().rev().find(|i| i.path.ends_with("/Pihenji_2D")) {
        if let Kind::Image { color, .. } = &mut item.kind {
            color[3] = alpha;
        }
    }
}

pub(super) fn options(panel: Rect, labels: &[String], age: f64, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let fade = JineReactionFade {
        visible: Some(true),
        since: 0.0,
        from: 0.0,
    };
    background(out, fade.opacity(age));
    let first = out.len();
    options_panel_items(panel, labels, out, hits);
    let alpha = jine_msg_fade(false, age);
    for i in first..out.len() {
        let item = &mut out[i];
        item.alpha = alpha;
        if let Kind::Image { color, .. } = &mut item.kind {
            *color = tint([0.000700875, 0.806064, 0.001189125], age);
            let r = item.rect;
            let sprite = SpriteRef {
                png: "tail.png".into(),
                rect: None,
                border: [0.0; 4],
                pivot: [0.5, 0.5],
                ppu: 100.0,
            };
            out.push(Item {
                path: "jine/opttail".into(),
                rect: Rect {
                    x: r.x + r.w,
                    y: r.y + r.h - 24.0,
                    w: 8.0,
                    h: 24.0,
                },
                alpha,
                kind: Kind::Image {
                    sprite: Some(sprite),
                    color: tint([0.29411766, 0.9372549, 0.32156864], age),
                    sliced: false,
                },
            });
        }
    }
}

#[test]
fn reactions_share_the_background_and_reverse_from_current_opacity() {
    let p = prefabs();
    let mut fade = JineReactionFade::default();
    let mut frame = |now, stamps_hidden, choice, input| {
        let v = JineView {
            now,
            stamps_hidden,
            options: if choice { vec!["A".into()] } else { vec![] },
            input: if input { Some(String::new()) } else { None },
            ..Default::default()
        };
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 574.0,
            h: 630.0,
        };
        let (mut items, _) = window_layout_dyn(
            &p,
            "Jine",
            "J",
            bounds,
            &|_| None,
            &Dyn {
                jine: Some(&v),
                ..Default::default()
            },
        );
        fade.apply(&v, &mut items);
        let bg = items.iter().find(|i| i.path.ends_with("/Pihenji_2D")).unwrap();
        let Kind::Image { color, .. } = &bg.kind else { panic!() };
        color[3]
    };
    assert_eq!(frame(0.0, true, false, false), 1.0);
    assert_eq!(frame(0.4, true, false, false), 0.0);
    assert_eq!(frame(1.0, false, false, false), 0.0);
    assert!((frame(1.2, true, true, false) - 0.25).abs() < 1e-6);
    assert_eq!(frame(1.5, true, false, true), 0.5);
    assert_eq!(frame(2.0, true, false, false), 0.5);
    assert!((frame(2.2, false, false, false) - 0.25).abs() < 1e-6);
    assert!((frame(2.4, false, false, false) - 0.375).abs() < 1e-6);
    assert_eq!(frame(2.7, false, false, false), 0.5);
}

#[test]
fn response_background_fades_once_behind_pulsing_options() {
    let p = prefabs();
    let opacity = |options_age| {
        let v = JineView {
            options: vec!["A".into()],
            options_age,
            ..Default::default()
        };
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 574.0,
            h: 630.0,
        };
        let (items, _) = window_layout_dyn(
            &p,
            "Jine",
            "J",
            bounds,
            &|_| None,
            &Dyn {
                jine: Some(&v),
                ..Default::default()
            },
        );
        let bg = items.iter().position(|i| i.path.ends_with("/Pihenji_2D")).unwrap();
        assert!(bg < items.iter().position(|i| i.path == "jine/opt0").unwrap());
        let Kind::Image { color, .. } = &items[bg].kind else {
            panic!()
        };
        assert_eq!(color[..3], [0.67058825, 0.61960787, 0.84705883]);
        color[3]
    };
    assert_eq!(opacity(0.0), 0.0);
    assert!((opacity(0.1) - 0.03349365).abs() < 1e-6);
    assert_eq!(opacity(0.2), 0.25);
    assert_eq!(opacity(0.4), 0.5);
    assert_eq!(opacity(2.4), 0.5);
}

#[test]
fn option_cells_fade_together_and_reverse_to_distinct_prefab_colors() {
    let frame = |age| {
        let mut items = Vec::new();
        let mut hits = Vec::new();
        options(
            Rect {
                x: 0.0,
                y: 0.0,
                w: 520.0,
                h: 220.0,
            },
            &["A".into(), "B".into()],
            age,
            &mut items,
            &mut hits,
        );
        assert_eq!(hits.len(), 2);
        assert_eq!(items.len(), 6);
        let mut colors = Vec::new();
        for item in items {
            assert_eq!(item.alpha, jine_msg_fade(false, age));
            if let Kind::Image { color, .. } = item.kind {
                colors.push(color);
            }
        }
        colors
    };
    let initial = frame(0.0);
    assert_ne!(initial[0], initial[2]);
    assert!(frame(0.2)[0][0] > initial[0][0]);
    assert_eq!(frame(1.2), vec![[0.8, 1.0, 0.0, 1.0]; 4]);
    assert_eq!(frame(0.6), frame(1.8));
    assert_eq!(frame(2.4), initial);
}
