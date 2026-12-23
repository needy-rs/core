use needy::{game::Game, scene::Rect as SRect};

fn node_at<'a>(nodes: &'a mut [needy::scene::Node], path: &str) -> Option<&'a mut needy::scene::Node> {
    let (name, rest) = path.split_once('/').unwrap_or((path, ""));
    let node = nodes.iter_mut().find(|node| node.name == name)?;
    if rest.is_empty() { Some(node) } else { node_at(&mut node.children, rest) }
}

pub(super) fn prepare_login(
    roots: &mut [needy::scene::Node],
    info: &needy::boot::StartInfo,
    menu: Option<&needy::boot::DayMenu>,
    accepted: bool,
) {
    let Some(login) = node_at(roots, "nakamiCamera/Canvas/Panel/Login") else { return };
    let nodes = &mut login.children;
    needy::scene::set_active(nodes, "data0", info.data0_visible);
    if let Some(slot) = node_at(nodes, "ChooseUser/data0") {
        slot.shortcut = None;
    }
    needy::scene::set_active(nodes, "hint", info.hint);
    needy::scene::set_active(nodes, "tensei", menu.is_some_and(|m| m.new_account_button));
    if accepted {
        if let Some(button) = node_at(nodes, "button_setting") {
            button.xf.pos = Some([50.0, -60.0]);
        }
    }
    if let Some(menu) = menu {
        if let Some(label) = node_at(nodes, "ChooseDay/Dropdown/Label").and_then(|n| n.tmp.as_mut()) {
            label.text = needy::scene::day_text(menu.chosen as i32, false);
        }
    }
}

const FLIP_MS: u64 = 200;

pub(super) fn welcome_duration(new_game: bool) -> u64 {
    1100 + if new_game { 2 * FLIP_MS } else { 0 }
}

pub(super) fn prepare_welcome(roots: &mut [needy::scene::Node], elapsed: u64, new_game: bool) {
    let Some(welcome) = node_at(roots, "nakamiCamera/Canvas/Panel/Login/Welcome") else { return };
    let nodes = &mut welcome.children;
    if let Some(label) = node_at(nodes, "Text (TMP)") {
        label.sys = Some("Window_Welcome".into());
    }
    if let Some(line) = node_at(nodes, "Image").and_then(|n| n.image.as_mut()) {
        line.sprite = Some(needy::scene::SpriteRef {
            png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0,
        });
    }
    let Some(icon) = node_at(nodes, "data/Image") else { return };
    if !new_game { return; }
    let first = elapsed < FLIP_MS;
    let phase = if first { elapsed } else { elapsed - FLIP_MS };
    let t = needy::postfx::Ease::OutQuad.eval(phase.min(FLIP_MS) as f32 / FLIP_MS as f32);
    icon.xf.scale = Some([2.0 * if first { 1.0 - t } else { t }, 2.0]);
    if first {
        if let Some(sprite) = icon.image.as_mut().and_then(|i| i.sprite.as_mut()) {
            sprite.png = "icon_ame.png".into();
        }
    }
}

pub(super) const DD_ROW_H: f32 = 48.0;

pub(super) fn dd_scroll(scroll: f32, delta: f32, wheel: f32, n: usize) -> f32 {
    (scroll - delta - wheel * DD_ROW_H * 2.0).clamp(0.0, dd_max_scroll(n))
}

pub(super) fn dd_take_click(open: bool, click: &mut Option<(f32, f32)>) -> Option<(f32, f32)> {
    if open { click.take() } else { None }
}

#[cfg(test)]
mod dropdown_tests {
    use super::*;

    #[test]
    fn dropdown_consumes_outside_tap_until_closed() {
        let mut tap = Some((10.0, 20.0));
        assert_eq!(dd_take_click(true, &mut tap), Some((10.0, 20.0)));
        assert_eq!(tap, None);
        tap = Some((10.0, 20.0));
        assert_eq!(dd_take_click(false, &mut tap), None);
        assert_eq!(tap, Some((10.0, 20.0)));
    }

    #[test]
    fn dropdown_swipe_then_tap_selects_visible_day_only() {
        let r = SRect { x: 100.0, y: 500.0, w: 300.0, h: 60.0 };
        let days: Vec<_> = (1..=30).rev().collect();
        let scroll = dd_scroll(0.0, -96.0, 0.0, days.len());
        assert_eq!(dd_scroll(scroll, 120.0, 0.0, days.len()), 0.0);
        let mut tap = None;
        assert_eq!(dd_take_click(true, &mut tap), None);
        tap = Some((150.0, 476.0));
        let pt = dd_take_click(true, &mut tap).unwrap();
        assert_eq!(dd_day_at(&days, scroll, r, pt), Some(28));
        assert_eq!(tap, None);
    }
}



pub(super) fn dd_visible_rows(n: usize) -> usize {
    n.min(8)
}


pub(super) fn dd_max_scroll(n: usize) -> f32 {
    n.saturating_sub(dd_visible_rows(n)) as f32 * DD_ROW_H
}



pub(super) fn dd_start(scroll: f32, n: usize) -> usize {
    ((scroll.max(0.0) / DD_ROW_H).round() as usize).min(n.saturating_sub(dd_visible_rows(n)))
}


pub(super) fn dd_row_rect(r: SRect, row: usize) -> SRect {
    SRect { x: r.x, y: r.y - (row as f32 + 1.0) * DD_ROW_H, w: r.w, h: DD_ROW_H }
}


pub(super) fn dd_list_rect(r: SRect, n: usize) -> SRect {
    let rows = dd_visible_rows(n) as f32;
    SRect { x: r.x, y: r.y - rows * DD_ROW_H, w: r.w, h: rows * DD_ROW_H }
}


pub(super) fn dd_day_at(days: &[u32], scroll: f32, r: SRect, (cx, cy): (f32, f32)) -> Option<u32> {
    let start = dd_start(scroll, days.len());
    let rows = dd_visible_rows(days.len());
    days.iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .find(|(i, _)| {
            let it = dd_row_rect(r, i - start);
            cx >= it.x && cx <= it.x + it.w && cy >= it.y && cy <= it.y + it.h
        })
        .map(|(_, d)| *d)
}


pub(super) fn dd_scroll_to_show(idx: usize, n: usize) -> f32 {
    let rows = dd_visible_rows(n);
    let s = (idx + 1).saturating_sub(rows) as f32 * DD_ROW_H;
    s.clamp(0.0, dd_max_scroll(n))
}




pub(super) fn desktop_autosave(stage: u8, day: i32, saved: i32) -> bool {
    stage == 3 && autosave_needed(day, saved)
}

#[test]
fn bios_return_does_not_overwrite_the_first_day() {
    for stage in 0..3 {
        assert!(!desktop_autosave(stage, 1, -1));
    }
    assert!(desktop_autosave(3, 1, -1));
}

pub(super) fn autosave_needed(day_now: i32, last_saved_day: i32) -> bool {
    day_now != last_saved_day && day_now < 31
}




pub(super) fn restore_scene_windows(g: &mut Game) {
    if g.flags.now_ending_name.as_deref() == Some("Jine") && g.windows.is_app_open("EndingDialog") {
        return;
    }
    g.windows.clean_on_load(g.flags.is_horror);
}

#[test]
fn desktop_load_preserves_restored_jine_prompt_and_webcam_visibility() {
    for webcam in [true, false] {
        let mut g = Game::new();
        g.flags.now_ending_name = Some("Jine".into());
        assert!(g.finish_jine_ending());
        if !webcam { g.windows.close_app("Webcam"); }
        let mut loaded = needy::save::SaveData::capture(&g).restore().unwrap();
        load_scene_windows(&mut loaded, &mut |_| 0);
        assert!(!loaded.windows.get("EndingDialog").unwrap().closeable);
        assert_eq!(loaded.windows.is_app_open("Webcam"), webcam);
        assert!(loaded.windows.take_sounds().is_empty());
    }
}

pub(super) fn load_scene_windows(g: &mut Game, roll: &mut dyn FnMut(u32) -> u32) -> String {
    restore_scene_windows(g);
    needy::webcam::randomize(&g.status, g.flags.is_horror, roll)
}
