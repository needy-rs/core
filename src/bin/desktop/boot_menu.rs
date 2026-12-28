use macroquad::prelude::*;
use needy::{game::Game, scene::Rect as SRect};

fn login_label(value: &str, center: f32, baseline: f32, size: f32, color: Color) -> bool {
    let Some(font) = super::fonts::FONTS.with(|m| m.borrow().get("caution9").cloned()) else {
        return false;
    };
    let scale = size / 10.0;
    let width = super::fonts::label_width("caution9", value, &font, 10, scale);
    super::fonts::draw_label(
        "caution9",
        value,
        center - width / 2.0,
        baseline,
        TextParams {
            font: Some(&font),
            font_size: 10,
            font_scale: scale,
            color,
            ..Default::default()
        },
    );
    true
}

pub(super) fn draw_login_item(item: &needy::scene::Item, r: Rect, k: f32, texture: Option<&Texture2D>) -> bool {
    use needy::scene::Kind;
    let path = &item.path;
    let x = r.x + r.w * 0.5;
    let y = r.y + r.h * 0.5;
    if matches!(item.kind, Kind::Image { .. }) {
        if path.ends_with("/ChooseDay/Dropdown") {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.96, 0.96, 0.96, item.alpha));
            return true;
        }
        if path.ends_with("/Image") && (path.contains("/ChooseUser/data") || path.ends_with("/datachosen/Image")) {
            let Some(tex) = texture else { return false };
            let d = 4.0 * k;
            let left = if path.ends_with("/data1/Image") {
                x - 52.0 * k
            } else {
                x - 50.0 * k
            };
            let size = vec2(100.0 * k, 100.0 * k);
            for (dx, dy) in [(-d, -d), (-d, d), (d, -d), (d, d), (0.0, 0.0)] {
                let tint = if dx == 0.0 {
                    Color::new(1.0, 1.0, 1.0, item.alpha)
                } else {
                    Color::new(0.918, 0.627, 0.91, item.alpha)
                };
                draw_texture_ex(
                    tex,
                    left + dx,
                    r.y + dy,
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(0.0, 0.0, 50.0, 50.0)),
                        dest_size: Some(size),
                        ..Default::default()
                    },
                );
            }
            return true;
        }
        return false;
    }
    let Kind::Text { text, color, .. } = &item.kind else {
        return false;
    };
    let ink = Color::new(color[0], color[1], color[2], color[3] * item.alpha);
    if path.ends_with("/ChooseDay/Back") && text == "◀" {
        for (row, width) in [4.0, 12.0, 20.0, 24.0, 28.0, 24.0, 20.0, 12.0, 4.0]
            .into_iter()
            .enumerate()
        {
            draw_rectangle(
                r.x + (32.0 - width) * k,
                y + (row as f32 * 4.0 - 24.0) * k,
                width * k,
                4.0 * k,
                ink,
            );
        }
        return true;
    }
    if path.ends_with("/Dropdown/Arrow") {
        for (row, half) in [18.0, 14.0, 14.0, 10.0, 10.0, 6.0, 6.0, 2.0].into_iter().enumerate() {
            draw_rectangle(
                x - (half + 2.0) * k,
                y + (row as f32 * 4.0 - 20.0) * k,
                2.0 * half * k,
                4.0 * k,
                ink,
            );
        }
        return true;
    }
    if needy::settings::current_lang() != needy::stream::Lang::Ru {
        return false;
    }
    if path.ends_with("/Text (TMP)") && (path.contains("/ChooseUser/data") || path.contains("/datachosen/")) {
        login_label(text, x + k, r.y + 16.0 * k, 20.0 * k, ink)
    } else if path.ends_with("/Dropdown/Label") {
        login_label(text, x, y + 9.0 * k, 30.0 * k, ink)
    } else if path.ends_with("/kettei/ButtonText") || path.ends_with("/tensei") {
        let drawn = login_label(
            text,
            if path.ends_with("/tensei") { x - k } else { x },
            y + 6.0 * k,
            20.0 * k,
            ink,
        );
        if drawn && path.ends_with("/tensei") {
            draw_rectangle(r.x, y + 12.0 * k, r.w - 4.0 * k, 2.0 * k, ink);
        }
        drawn
    } else {
        false
    }
}

pub(super) fn draw_day_list(r: SRect, menu: &needy::boot::DayMenu, scroll: f32, k: f32) {
    let rows = dd_visible_rows(menu.days.len());
    let start = dd_start(scroll, menu.days.len());
    let bounds = dd_list_rect(r, menu.days.len());
    let x = r.x * k;
    let width = r.w * k;
    let view = super::viewport();
    let (cx, cy, cw, _) = needy::scene::clip_px_at(bounds, k, screen_dpi_scale(), view.ox, view.oy);
    let clip = (cx, cy, cw, (bounds.h * k * screen_dpi_scale()).round() as i32);
    unsafe {
        get_internal_gl().quad_gl.scissor(Some(clip));
    }
    for (row, &day) in menu.days.iter().skip(start).take(rows).enumerate() {
        let rect = dd_row_rect(r, row);
        let y = (needy::scene::CANVAS_H - rect.y - rect.h) * k;
        let bg = if day == menu.chosen { 0.922 } else { 0.96 };
        draw_rectangle(x, y, width, DD_ROW_H * k, Color::new(bg, bg, bg, 1.0));
        let label = needy::scene::day_text(day as i32, false);
        let ink = Color::from_rgba(226, 73, 193, 255);
        let base = y + 38.0 * k;
        if needy::settings::current_lang() != needy::stream::Lang::Ru
            || !login_label(&label, x + width * 0.5 + 4.0 * k, base, 40.0 * k, ink)
        {
            let w = super::fonts::measure_scene_text(&label, 40.0) * k;
            super::fonts::text(&label, x + (width - w) * 0.5, base, 40.0 * k, ink);
        }
    }
    super::reset_scissor();
}

fn node_at<'a>(nodes: &'a mut [needy::scene::Node], path: &str) -> Option<&'a mut needy::scene::Node> {
    let (name, rest) = path.split_once('/').unwrap_or((path, ""));
    let node = nodes.iter_mut().find(|node| node.name == name)?;
    if rest.is_empty() {
        Some(node)
    } else {
        node_at(&mut node.children, rest)
    }
}

pub(super) fn prepare_login(
    roots: &mut [needy::scene::Node],
    info: &needy::boot::StartInfo,
    menu: Option<&needy::boot::DayMenu>,
    accepted: bool,
) {
    let Some(login) = node_at(roots, "nakamiCamera/Canvas/Panel/Login") else {
        return;
    };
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
    let Some(welcome) = node_at(roots, "nakamiCamera/Canvas/Panel/Login/Welcome") else {
        return;
    };
    let nodes = &mut welcome.children;
    if let Some(label) = node_at(nodes, "Text (TMP)") {
        label.sys = Some("Window_Welcome".into());
    }
    if let Some(line) = node_at(nodes, "Image").and_then(|n| n.image.as_mut()) {
        line.sprite = Some(needy::scene::SpriteRef {
            png: "__solid".into(),
            rect: None,
            border: [0.0; 4],
            pivot: [0.5, 0.5],
            ppu: 100.0,
        });
    }
    let Some(icon) = node_at(nodes, "data/Image") else {
        return;
    };
    if !new_game {
        return;
    }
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
    if open {
        click.take()
    } else {
        None
    }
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
    fn dropdown_clips_first_and_last_rows_to_unity_content() {
        let r = SRect {
            x: 810.0,
            y: 453.4,
            w: 300.0,
            h: 60.0,
        };
        let list = dd_list_rect(r, 2);
        assert_eq!(list.h, 76.0);
        assert_eq!(list.y + list.h, r.y + 2.0);
        for (y, expected) in [
            (311.0, None),
            (312.5, Some(10)),
            (330.5, Some(10)),
            (331.5, Some(1)),
            (349.5, Some(1)),
            (350.5, None),
        ] {
            assert_eq!(dd_day_at(&[10, 1], 0.0, r, (960.0, 1080.0 - y * 2.0)), expected);
        }
    }

    #[test]
    fn dropdown_swipe_then_tap_selects_visible_day_only() {
        let r = SRect {
            x: 100.0,
            y: 500.0,
            w: 300.0,
            h: 60.0,
        };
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
    SRect {
        x: r.x,
        y: r.y + 12.0 - (row as f32 + 1.0) * DD_ROW_H,
        w: r.w,
        h: DD_ROW_H,
    }
}

pub(super) fn dd_list_rect(r: SRect, n: usize) -> SRect {
    let h = (dd_visible_rows(n) as f32 * DD_ROW_H - 20.0).max(0.0);
    SRect {
        x: r.x,
        y: r.y + 2.0 - h,
        w: r.w,
        h,
    }
}

pub(super) fn dd_day_at(days: &[u32], scroll: f32, r: SRect, (cx, cy): (f32, f32)) -> Option<u32> {
    if !dd_list_rect(r, days.len()).contains((cx, cy)) {
        return None;
    }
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

pub(super) fn quicksave_dispatch_pending(game: &Game, last_day: i32, last_part: i32) -> bool {
    use needy::status::StatusType::{DayIndex, DayPart};
    let day = game.status.get(DayIndex);
    (2..=30).contains(&day) && (last_day != day || last_part != game.status.get(DayPart))
}

pub(super) fn resume_quick_turn(game: &Game, source: Option<u32>) -> bool {
    let day = game.status.get(needy::status::StatusType::DayIndex);
    game.awaiting_notification() || game.pending_day_notifier || source.is_some() && (2..=30).contains(&day)
}

#[test]
fn quick_turn_requires_both_dispatches_and_preserves_legacy_entry() {
    use needy::status::StatusType::{DayIndex, DayPart};
    let mut game = Game::new();
    for day in [2, 29, 30] {
        game.status.set(DayIndex, day);
        for part in 0..=2 {
            game.status.set(DayPart, part);
            assert!(quicksave_dispatch_pending(&game, day - 1, part));
            assert!(quicksave_dispatch_pending(&game, day, part - 1));
            assert!(!quicksave_dispatch_pending(&game, day, part));
            assert!(resume_quick_turn(&game, Some(1)));
            assert!(!resume_quick_turn(&game, None));
        }
    }
    game.status.set(DayIndex, 1);
    assert!(!resume_quick_turn(&game, Some(1)));
    game.pending_day_notifier = true;
    assert!(resume_quick_turn(&game, None));
    assert!(resume_quick_turn(&game, Some(1)));
}

pub(super) fn save_before_intro(slots: &needy::boot::Slots, game: &Game, slot: u32, saved: &mut i32) {
    if *saved == 1 || slot == 0 {
        return;
    }
    match slots.save_day(game, slot, 1) {
        Ok(()) => *saved = 1,
        Err(e) => eprintln!("Day 1 autosave: {e}"),
    }
}

#[test]
fn login_scenario_provides_all_initial_window_and_audio_cues_once() {
    use needy::actionfx::{event_effects, Fx};
    let game = Game::new();
    let cues = event_effects("Scenario_loop1_day0_night_AfterLogin", &game.status, false);
    assert_eq!(
        cues,
        [
            (0, Fx::Window("Webcam".into())),
            (0, Fx::AnimBase("stream_ame_idle".into())),
            (0, Fx::Window("TaskManager".into())),
            (0, Fx::Close("Login".into())),
            (0, Fx::Bgm("BGM_mainloop_normal".into())),
        ]
    );
}

pub(super) fn taskbar_intro(action: &[&str]) -> Option<(u32, i32)> {
    let (slot, saved) = match action {
        ["load", slot, "1"] => (slot, 1),
        ["new", slot] => (slot, -1),
        _ => return None,
    };
    let slot = slot.parse().ok()?;
    (1..=3).contains(&slot).then_some((slot, saved))
}

#[test]
fn day_one_restart_keeps_future_days_and_focuses_jine_after_notification() {
    let dir = std::env::temp_dir().join(format!("needy-intro-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let slots = needy::boot::Slots::new(&dir);
    let mut saved = -1;
    let mut game = Game::new();
    save_before_intro(&slots, &game, 1, &mut saved);
    assert_eq!(saved, 1);
    game.status.set(needy::status::StatusType::DayIndex, 2);
    slots.save_day(&game, 1, 2).unwrap();
    for slot in ["1", "2", "3"] {
        let n = slot.parse::<u32>().unwrap();
        assert_eq!(taskbar_intro(&["new", slot]), Some((n, -1)));
        assert_eq!(taskbar_intro(&["load", slot, "1"]), Some((n, 1)));
        assert_eq!(taskbar_intro(&["load", slot, "2"]), None);
    }
    let (slot, mut saved) = taskbar_intro(&["load", "1", "1"]).unwrap();
    let mut resumed = Game::new();
    assert!(resumed.events_history.is_empty() && resumed.desktop_history.jine.is_empty());
    assert!(resumed.windows.list().is_empty());
    let mut notes = std::mem::take(&mut resumed.notifications);
    notes.on_jine_message(&mut resumed, false, "intro");
    let id = notes.list()[0].id;
    notes.click(id, &mut resumed).unwrap();
    notes.on_jine_message(&mut resumed, false, "password");
    assert!(resumed.windows.is_app_active("Jine") && notes.is_empty());
    save_before_intro(&slots, &resumed, slot, &mut saved);
    assert!(slots.exists(1, 2));
    std::fs::remove_dir_all(dir).unwrap();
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
        if !webcam {
            g.windows.close_app("Webcam");
        }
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
