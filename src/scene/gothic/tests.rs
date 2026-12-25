use super::{apply, apply_panel, channels, layout};
use crate::scene;

#[test]
fn panel_sprites_switch_on_the_original_samples_across_loops() {
    for (id, phase, path, period, sample, previous, next) in [
        ("Chainsaw", "win", "LeftGroup/Chainsaw", 61, 5, "chainsaw_win_000.png", "chainsaw_win_001.png"),
        ("Chainsaw", "win", "LeftGroup/Chainsaw", 61, 61, "chainsaw_win_011.png", "chainsaw_win_000.png"),
        ("Chainsaw", "idle", "LeftGroup/Chainsaw", 62, 10, "chainsaw_idle_000.png", "chainsaw_idle_001.png"),
        ("Body", "win", "LeftGroup/LightGroup/Light1", 116, 20, "body_light_000.png", "body_light_004.png"),
        ("Porori", "win", "LeftGroup/Heart1", 292, 241, "firework_heart_004.png", "firework_heart_005.png"),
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
                assert!(file.ends_with(expected), "{id} {phase} cycle {cycle} at {time}: {file}, expected {expected}");
            }
        }
    }
}

#[test]
fn kenjo_win_restores_image_alpha_missing_from_the_clip() {
    let controller = std::fs::read_to_string(
        "assets_export/ExportedProject/Assets/AnimatorController/ChanceEffect_Kenjo.controller",
    ).unwrap();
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
        let alpha = layout(&mut image.children, "Image").unwrap().image.as_ref().unwrap().color[3];
        let expected = if source.is_some() { 0.25 } else { 0.75 };
        assert_eq!(alpha, expected);
    }
}

#[test]
fn gothic_entry_restores_idle_only_color_channels_before_the_blend() {
    let controller = std::fs::read_to_string(
        "assets_export/ExportedProject/Assets/AnimatorController/ChanceEffect_Gothic.controller",
    ).unwrap();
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
