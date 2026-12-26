use needy::scene::{gothic::apply_panel, main_scene, Node};

fn find<'a>(nodes: &'a [Node], name: &str) -> Option<&'a Node> {
    nodes.iter().find_map(|node| {
        if node.name == name {
            Some(node)
        } else {
            find(&node.children, name)
        }
    })
}

fn check_both(roots: &[Node], name: &str, check: impl Fn(&Node)) {
    let panel = find(roots, "ChanceEffect_BodyLayout").unwrap();
    for side in ["LeftGroup", "RightGroup"] {
        let group = find(&panel.children, side).unwrap();
        check(find(&group.children, name).unwrap());
    }
}

#[test]
fn body_entry_uses_cho_tangents_and_settles_at_idle() {
    let mut roots = main_scene();
    for (time, y) in [
        (10.0 / 60.0, -186.2),
        (17.5 / 60.0, -118.1 - 38.294132 / 32.0),
        (25.0 / 60.0, -50.0),
        (1.0, -42.022),
    ] {
        assert!(apply_panel(&mut roots, "Body", "in", time));
        check_both(&roots, "Cho1", |node| {
            assert!((node.xf.pos.unwrap()[1] - y).abs() < 0.001);
        });
    }
}

#[test]
fn kenjo_exit_shrinks_both_sides_without_losing_the_mirror() {
    let mut roots = main_scene();
    for (time, width) in [(0.1, 0.84375), (0.2, 0.5), (0.3, 0.15625)] {
        assert!(apply_panel(&mut roots, "Kenjo", "out", time));
        let panel = find(&roots, "ChanceEffect_KenjoLayout").unwrap();
        for (side, sign) in [("LeftGroup", 1.0), ("RightGroup", -1.0)] {
            let [x, y] = find(&panel.children, side).unwrap().xf.scale.unwrap();
            assert!((x - sign * width).abs() < 0.00001);
            assert_eq!(y, 1.0);
        }
    }
}

#[test]
fn body_win_lights_interpolate_across_the_flip_on_each_loop() {
    let mut roots = main_scene();
    for start in [0, 116] {
        for (frame, x) in [(65, 1.0), (67, 0.296), (68, -0.296), (70, -1.0)] {
            let time = (start + frame) as f32 / 60.0;
            assert!(apply_panel(&mut roots, "Body", "win", time));
            check_both(&roots, "LightGroup", |node| {
                let [actual, y] = node.xf.scale.unwrap();
                assert!((actual - x).abs() < 0.001, "frame {frame}: {actual} vs {x}");
                assert_eq!(y, 1.0);
            });
        }
    }
}
