use super::{apply, apply_panel, apply_panel_with_effects, channels, layout};
use crate::scene;

#[test]
fn gothic_float_segments_follow_exported_tangents_and_steps() {
    let motions: super::HashMap<String, super::Motion> =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/gothic.json"))).unwrap();
    for phase in ["in", "win", "out", "win_stop"] {
        let export = std::fs::read_to_string(format!(
            "assets_export/ExportedProject/Assets/AnimationClip/{phase}_2.anim",
        ))
        .unwrap();
        let motion = &motions[phase];
        assert!(export.contains("m_SampleRate: 60"));
        assert_eq!(export.contains("m_LoopTime: 1"), phase == "win");
        let curves = export
            .split_once("m_FloatCurves:")
            .unwrap()
            .1
            .split_once("m_PPtrCurves:")
            .unwrap()
            .0;
        let mut count = 0;
        for curve in curves.split("\n  - serializedVersion: 2").skip(1) {
            let field = |key| curve.lines().find_map(|line| line.trim().strip_prefix(key)).unwrap();
            let path = field("path: ");
            let attr = field("attribute: ");
            let (_, _, keys) = motion.tracks.iter().find(|(p, a, _)| p == path && a == attr).unwrap();
            let numbers = |key| {
                curve
                    .lines()
                    .filter_map(|line| line.trim().strip_prefix(key))
                    .map(|s| s.parse::<f32>().unwrap())
                    .collect::<Vec<_>>()
            };
            let incoming = numbers("inSlope: ");
            let outgoing = numbers("outSlope: ");
            assert_eq!(keys.len(), incoming.len());
            for (i, pair) in keys.windows(2).enumerate() {
                let [(start, a), (end, b)] = [pair[0], pair[1]];
                for fraction in [0.25, 0.5, 0.75] {
                    let dt = end - start;
                    let time = start + fraction * dt;
                    let expected = if outgoing[i].is_finite() {
                        super::hermite(a, b, (time - start) / dt, dt * outgoing[i], dt * incoming[i + 1])
                    } else {
                        a
                    };
                    let actual = super::sample(keys, path, attr, time);
                    assert!(
                        (actual - expected).abs() < 0.01,
                        "{phase} {path} {attr} {time}: {actual} vs {expected}"
                    );
                }
            }
            count += 1;
        }
        assert_eq!(
            count,
            motion.tracks.iter().filter(|(_, a, _)| a.starts_with("m_")).count()
        );
    }
}

#[test]
fn gothic_flowers_move_restart_and_restore_scene_defaults_on_win_stop() {
    let mut roots = scene::main_scene();
    for (phase, time, y, copy_y) in [
        ("win", 10.0, 190.0, -862.5),
        ("win", 1201.0 / 60.0, 0.0, -1080.0),
        ("win_stop", 0.5, 0.0, -1079.5),
    ] {
        assert!(apply(&mut roots, phase, time));
        let root = layout(&mut roots, "ChanceEffect_GothicLayout").unwrap();
        for side in ["LeftGroup", "RightGroup"] {
            let group = layout(&mut root.children, side).unwrap();
            for (name, expected) in [("Flower1", y), ("Flower1 (1)", copy_y)] {
                let flower = layout(&mut group.children, name).unwrap();
                assert_eq!(flower.active, phase == "win");
                assert_eq!(flower.xf.pos.unwrap()[1], expected);
            }
            assert!(layout(&mut group.children, "BarGroup").unwrap().active);
        }
    }
}

#[test]
fn warning_alpha_switches_on_the_same_sample_after_looping() {
    let mut roots = scene::main_scene();
    for cycle in [1, 2, 10] {
        let boundary = (cycle * 40 + 5) as f32 / 60.0;
        for (time, expected) in [(f32::from_bits(boundary.to_bits() - 1), 0.0), (boundary, 0.15624999)] {
            assert!(apply_panel(&mut roots, "Danger", "idle", time));
            let root = layout(&mut roots, "ChanceEffect_DangerLayout").unwrap();
            let group = layout(&mut root.children, "LeftGroup").unwrap();
            assert_eq!(group.canvas_group.as_ref().unwrap().alpha, expected);
        }
    }
}

#[test]
fn panel_volume_defaults_and_profiles_match_exported_components() {
    let assets = std::path::Path::new("assets_export/ExportedProject/Assets");
    let scene = std::fs::read_to_string(assets.join("Scenes/WindowUITestScene.unity")).unwrap();
    let component = |node: &scene::Node, field: &str| {
        let owner = format!("\n  m_GameObject: {{fileID: {}}}\n", node.id);
        scene
            .split("\n--- ")
            .find(|block| block.contains(&owner) && block.contains(field))
            .unwrap()
    };
    let mut roots = scene::main_scene();
    for id in ["Angel", "Yachin", "Vaporwave", "Kenjo"] {
        let controller =
            std::fs::read_to_string(assets.join(format!("AnimatorController/ChanceEffect_{id}.controller"))).unwrap();
        assert_eq!(controller.matches("m_WriteDefaultValues: 1").count(), 6);
        let effects = apply_panel_with_effects(&mut roots, id, "win", 0.3).unwrap();
        let root = layout(&mut roots, &format!("ChanceEffect_{id}Layout")).unwrap();
        assert_eq!(effects.volumes.len(), if id == "Kenjo" { 1 } else { 2 });
        for volume in effects.volumes {
            let node = layout(&mut root.children, volume.path).unwrap();
            let block = component(node, "  sharedProfile:");
            assert!(block.contains("\n  weight: 1\n"));
            assert_eq!(volume.weight, 1.0);
            if let Some(profile) = volume.profile {
                let meta = std::fs::read_to_string(assets.join(format!("MonoBehaviour/{profile}.asset.meta"))).unwrap();
                let guid = meta.lines().find(|line| line.starts_with("guid: ")).unwrap();
                assert!(block.contains(&format!("sharedProfile: {{fileID: 11400000, {guid},")));
            } else {
                assert_eq!(id, "Kenjo");
                assert!(block.contains("sharedProfile: {fileID: 0}"));
            }
        }
        if id == "Kenjo" {
            let (path, tint) = effects.tint_all_sprites.unwrap();
            assert_eq!(path, "LeftGroup/Image/Text (TMP)");
            let mut node = root;
            for name in path.split('/') {
                node = node.children.iter_mut().find(|child| child.name == name).unwrap();
            }
            assert!(!node.tmp.as_ref().unwrap().text.contains("<sprite"));
            assert!(component(node, "m_tintAllSprites:").contains("m_tintAllSprites: 0"));
            assert!(!tint);
        } else {
            assert!(effects.tint_all_sprites.is_none());
        }
    }
}

#[test]
fn panel_volume_weights_follow_entry_fever_exit_and_reentry() {
    let mut roots = scene::main_scene();
    for (id, entry, fever, exit, first) in [
        ("Angel", 10.0, 61.0, 6.0, 1.0),
        ("Yachin", 8.0, 20.0, 8.0, 0.5),
        ("Vaporwave", 9.0, 26.0, 27.0, 1.0),
    ] {
        let entry_time = entry / 60.0;
        let entry_sample = 0.9 * 0.9 * (3.0 - 2.0 * 0.9);
        let blend = (0.9 - 0.75) * entry_time / 0.25;
        let blended = entry_sample + (1.0 - entry_sample) * blend;
        for (phase, time, expected) in [
            ("in", entry / 120.0, [0.5, 1.0]),
            ("in", entry_time * 0.9, [blended, 1.0]),
            ("in", 0.5, [1.0, 1.0]),
            ("win_stop", fever / 120.0, [first, 0.5]),
            ("win", 0.1, [1.0, 1.0]),
            ("out", exit / 120.0, [0.5, if id == "Angel" { 1.0 } else { 0.5 }]),
            ("in", 0.0, [0.0, 1.0]),
        ] {
            let effects = apply_panel_with_effects(&mut roots, id, phase, time).unwrap();
            assert_eq!(effects.volumes.len(), 2);
            for (volume, weight) in effects.volumes.iter().zip(expected) {
                assert!((volume.weight - weight).abs() < 0.00001, "{id} {phase} {volume:?}");
            }
            assert_eq!(effects.volumes[0].active, !(id == "Yachin" && phase == "win"));
        }
        assert!(apply_panel_with_effects(&mut roots, id, "out", exit / 60.0).is_none());
    }
    let late = apply_panel_with_effects(&mut roots, "Vaporwave", "win_stop", 25.5 / 60.0).unwrap();
    assert!((late.volumes[0].weight - 0.5).abs() < 0.00001);
    for (phase, time, weight, active) in [
        ("win_stop", 0.0, 0.0, true),
        ("win_stop", 19.0 / 60.0, 0.7407407, true),
        ("win_stop", 1.75, 1.0, true),
        ("idle", 0.0, 1.0, false),
    ] {
        let effects = apply_panel_with_effects(&mut roots, "Kenjo", phase, time).unwrap();
        let volume = &effects.volumes[0];
        assert_eq!((volume.weight, volume.active), (weight, active));
        assert_eq!(effects.tint_all_sprites, Some(("LeftGroup/Image/Text (TMP)", false)));
    }
}

#[test]
fn unkeyed_panel_states_restore_the_original_sprite_and_crop() {
    let mut roots = scene::main_scene();
    for (id, path, phase) in [
        ("Body", "LeftGroup/LightGroup/Light1", "idle"),
        ("Chainsaw", "RightGroup/Chainsaw", "in"),
    ] {
        let name = format!("ChanceEffect_{id}Layout");
        assert!(apply_panel(&mut roots, id, "win", 0.1));
        assert!(apply_panel(&mut roots, id, phase, 0.0));
        let root = layout(&mut roots, &name).unwrap();
        let (node, base) = channels::binding(root, channels::defaults(&name), path).unwrap();
        let sprite = node.image.as_ref().unwrap().sprite.as_ref().unwrap();
        let expected = base.image.as_ref().unwrap().sprite.as_ref().unwrap();
        assert_eq!(sprite.png, expected.png);
        assert_eq!(sprite.rect, expected.rect);
    }
}

#[test]
fn panel_sprites_switch_on_the_original_samples_across_loops() {
    for (id, phase, path, period, sample, previous, next) in [
        (
            "Chainsaw",
            "win",
            "LeftGroup/Chainsaw",
            61,
            5,
            "chainsaw_win_000.png",
            "chainsaw_win_001.png",
        ),
        (
            "Chainsaw",
            "win",
            "LeftGroup/Chainsaw",
            61,
            61,
            "chainsaw_win_011.png",
            "chainsaw_win_000.png",
        ),
        (
            "Chainsaw",
            "idle",
            "LeftGroup/Chainsaw",
            62,
            10,
            "chainsaw_idle_000.png",
            "chainsaw_idle_001.png",
        ),
        (
            "Body",
            "win",
            "LeftGroup/LightGroup/Light1",
            116,
            20,
            "body_light_000.png",
            "body_light_004.png",
        ),
        (
            "Porori",
            "win",
            "LeftGroup/Heart1",
            292,
            241,
            "firework_heart_004.png",
            "firework_heart_005.png",
        ),
    ] {
        let mut roots = scene::main_scene();
        for cycle in [0, 1, 2, 10] {
            let boundary = (cycle * period + sample) as f32 / 60.0;
            let before = f32::from_bits(boundary.to_bits() - 1);
            for (time, expected) in [(before, previous), (boundary, next)] {
                assert!(apply_panel(&mut roots, id, phase, time));
                let mut node = layout(&mut roots, &format!("ChanceEffect_{id}Layout")).unwrap();
                for part in path.split('/') {
                    node = node.children.iter_mut().find(|child| child.name == part).unwrap();
                }
                let file = &node.image.as_ref().unwrap().sprite.as_ref().unwrap().png;
                assert!(
                    file.ends_with(expected),
                    "{id} {phase} cycle {cycle} at {time}: {file}, expected {expected}"
                );
            }
        }
    }
}

#[test]
fn kenjo_win_restores_image_alpha_missing_from_the_clip() {
    let controller = std::fs::read_to_string(
        "assets_export/ExportedProject/Assets/AnimatorController/ChanceEffect_Kenjo.controller",
    )
    .unwrap();
    assert_eq!(controller.matches("m_WriteDefaultValues: 1").count(), 6);
    assert!(controller.contains("m_TransitionDuration: 0.25"));
    assert!(controller.contains("m_ExitTime: 0.75"));
    let mut roots = scene::main_scene();
    for (phase, alpha) in [("in", 0.0), ("win", 1.0)] {
        assert!(apply_panel(&mut roots, "Kenjo", phase, 0.0));
        let root = layout(&mut roots, "ChanceEffect_KenjoLayout").unwrap();
        for side in ["LeftGroup", "RightGroup"] {
            let group = layout(&mut root.children, side).unwrap();
            let image = layout(&mut group.children, "Image").unwrap().image.as_ref().unwrap();
            assert_eq!(image.color[3], alpha, "{phase} {side}");
        }
    }
}

#[test]
fn kenjo_idle_resets_win_only_global_volume_activation() {
    let mut roots = scene::main_scene();
    assert!(apply_panel(&mut roots, "Kenjo", "win", 0.3));
    let root = layout(&mut roots, "ChanceEffect_KenjoLayout").unwrap();
    assert!(layout(&mut root.children, "Global Volume").unwrap().active);
    assert!(apply_panel(&mut roots, "Kenjo", "idle", 0.0));
    let root = layout(&mut roots, "ChanceEffect_KenjoLayout").unwrap();
    assert!(!layout(&mut root.children, "Global Volume").unwrap().active);
}

#[test]
fn missing_transition_channels_blend_against_scene_defaults_in_both_directions() {
    let mut roots = scene::main_scene();
    let root = layout(&mut roots, "ChanceEffect_KenjoLayout").unwrap();
    let defaults = channels::defaults("ChanceEffect_KenjoLayout");
    for (source, target) in [(Some(0.0), None), (None, Some(0.0))] {
        channels::apply(root, defaults, "LeftGroup/Image", "m_Color.a", source, target, 0.25);
        let image = layout(&mut root.children, "LeftGroup").unwrap();
        let alpha = layout(&mut image.children, "Image")
            .unwrap()
            .image
            .as_ref()
            .unwrap()
            .color[3];
        let expected = if source.is_some() { 0.25 } else { 0.75 };
        assert_eq!(alpha, expected);
    }
}

#[test]
fn gothic_entry_restores_idle_only_color_channels_before_the_blend() {
    let controller = std::fs::read_to_string(
        "assets_export/ExportedProject/Assets/AnimatorController/ChanceEffect_Gothic.controller",
    )
    .unwrap();
    assert_eq!(controller.matches("m_WriteDefaultValues: 1").count(), 6);
    for time in [0.0, 0.35, 0.8] {
        let mut roots = scene::main_scene();
        let root = layout(&mut roots, "ChanceEffect_GothicLayout").unwrap();
        let left = layout(&mut root.children, "LeftGroup").unwrap();
        layout(&mut left.children, "Bg2").unwrap().image.as_mut().unwrap().color = [0.0; 4];
        assert!(apply(&mut roots, "in", time));
        let root = layout(&mut roots, "ChanceEffect_GothicLayout").unwrap();
        let left = layout(&mut root.children, "LeftGroup").unwrap();
        let color = layout(&mut left.children, "Bg2").unwrap().image.as_ref().unwrap().color;
        assert_eq!(&color[..3], &[1.0; 3], "{time}");
    }
}
