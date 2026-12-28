use needy::{
    scene::{self, Kind, Rect as SRect},
    windows::{State, Windows},
};
use std::collections::HashMap;

pub(super) fn hovered_comment(windows: &[(SRect, Vec<scene::ActionHit>)], point: (f32, f32)) -> Option<u32> {
    let (_, hits) = windows.iter().rev().find(|(rect, _)| rect.contains(point))?;
    hits.iter()
        .filter(|hit| hit.rect.contains(point))
        .find_map(|hit| hit.action.strip_prefix("comment:")?.parse().ok())
}

#[test]
fn covered_stream_comment_cannot_pause_the_broadcast() {
    let rect = SRect {
        x: 0.0,
        y: 0.0,
        w: 200.0,
        h: 60.0,
    };
    let mut windows = vec![(
        rect,
        vec![scene::ActionHit {
            action: "comment:42".into(),
            rect,
        }],
    )];
    assert_eq!(hovered_comment(&windows, (50.0, 20.0)), Some(42));
    windows.push((SRect { w: 100.0, ..rect }, vec![]));
    assert_eq!(hovered_comment(&windows, (50.0, 20.0)), None);
    assert_eq!(hovered_comment(&windows, (150.0, 20.0)), Some(42));
    assert_eq!(hovered_comment(&[], (50.0, 20.0)), None);
}

pub(super) fn adapt_taskbar_hits(bar: SRect, shortcuts: &mut [scene::Hit], buttons: &mut [(u64, SRect)]) {
    let bottom = bar.y.max(0.0);
    let height = bar.y + bar.h - bottom;
    if height <= 0.0 {
        return;
    }
    for hit in shortcuts.iter_mut().filter(|h| h.on_taskbar) {
        let r = &mut hit.rect;
        if matches!(
            hit.name.as_str(),
            "AmechanShortcut" | "PoketterShortcut" | "JineShortcut" | "TaskManagerShortcut"
        ) {
            let pad = (54.0 - r.w).max(0.0) / 2.0;
            r.x -= pad;
            r.w += pad * 2.0;
        } else if !matches!(hit.name.as_str(), "StartButton" | "DayButton") {
            continue;
        }
        r.y = bottom;
        r.h = height;
    }
    for (_, r) in buttons {
        r.y = bottom;
        r.h = height;
    }
}

pub(super) fn apply_crash_wallpaper(items: &mut [scene::Item]) {
    if let Some(panel) = items.iter_mut().find(|it| it.path.ends_with("/MainPanel")) {
        if let Kind::Image {
            sprite: Some(sprite), ..
        } = &mut panel.kind
        {
            sprite.png = "boot_logo_0.png".into();
            sprite.rect = Some([0.0, 0.0, 1024.0, 576.0]);
        }
    }
}

#[test]
fn crash_wallpaper_uses_burakura_sprite_without_changing_shell_geometry() {
    let roots = scene::main_scene();
    let mut list = scene::draw_list_ex(&roots, Some("MainPanel"), false);
    let before: Vec<_> = list.iter().map(|item| item.rect).collect();
    apply_crash_wallpaper(&mut list);
    let panel = list.iter().find(|it| it.path.ends_with("/MainPanel")).unwrap();
    let sprite = panel.sprite().unwrap();
    assert_eq!(sprite.png, "boot_logo_0.png");
    assert_eq!(sprite.rect, Some([0.0, 0.0, 1024.0, 576.0]));
    assert!(std::path::Path::new("assets/scene").join(&sprite.png).is_file());
    assert_eq!(before, list.iter().map(|item| item.rect).collect::<Vec<_>>());
}

pub(super) fn focus_actions(hits: &mut Vec<scene::ActionHit>, active: bool) {
    if !active {
        hits.retain(|h| h.action.contains(':') || needy::master::act_cached().find(&h.action).is_none());
    }
}

#[test]
fn background_game_click_only_raises_asobu_before_the_command() {
    let mut windows = Windows::new();
    windows.new_window("Asobu", false).unwrap();
    windows.new_window("Webcam", false).unwrap();
    let rect = SRect {
        x: 560.0,
        y: 346.0,
        w: 578.0,
        h: 321.0,
    };
    let rects = [("Asobu".into(), rect, needy::windows::WinKind::Normal)];
    for expected in [false, true] {
        let mut hits = ["EntameGame", "win:close:Asobu"]
            .map(|action| scene::ActionHit {
                action: action.into(),
                rect,
            })
            .to_vec();
        focus_actions(&mut hits, windows.is_app_active("Asobu"));
        raise_clicked_window(&mut windows, Some((720.0, 482.0)), &rects);
        assert!(windows.is_app_active("Asobu"));
        assert_eq!(hits.iter().any(|h| h.action == "EntameGame"), expected);
        assert!(hits.iter().any(|h| h.action == "win:close:Asobu"));
    }
}

pub(super) fn focus_frame(items: &mut [scene::Item], active: bool) {
    if !active {
        return;
    }
    let Some(frame) = items.first_mut() else { return };
    if let Kind::Image {
        sprite: Some(sprite), ..
    } = &mut frame.kind
    {
        if sprite.png == "windowbase_inactive.png" {
            sprite.png = "windowbase_active.png".into();
            sprite.rect = Some([0.0, 0.0, 298.0, 200.0]);
            sprite.border = [69.0, 22.0, 12.0, 42.0];
        }
    }
}

#[test]
fn focus_follows_window_order_without_changing_title_geometry() {
    let prefabs = scene::prefabs();
    let mut windows = Windows::new();
    windows.new_window("Webcam", false);
    windows.new_window("Jine", false);
    for front in ["Jine", "Webcam", "Jine"] {
        windows.touched(front);
        for w in windows.list() {
            let rect = SRect {
                x: 400.0,
                y: 300.0,
                w: w.w,
                h: w.h,
            };
            let mut items = scene::window_draw_list(&prefabs, &w.app, &w.app, rect);
            let title =
                |items: &[scene::Item]| items.iter().find(|it| it.path.ends_with("/Header/Title")).unwrap().rect;
            let before = title(&items);
            focus_frame(&mut items, w.active);
            assert_eq!(title(&items), before);
            let frame = items[0].sprite().unwrap();
            if w.app == front {
                assert_eq!(frame.png, "windowbase_active.png");
                assert_eq!(frame.border, [69.0, 22.0, 12.0, 42.0]);
            } else {
                assert_eq!(frame.png, "windowbase_inactive.png");
                assert_eq!(frame.border, [70.0, 22.0, 14.0, 42.0]);
            }
        }
    }
}

pub(super) fn header_hits(closeable: bool, hits: &mut Vec<scene::ActionHit>) {
    if !closeable {
        hits.retain(|hit| !matches!(hit.action.as_str(), "win:close" | "win:min" | "win:max"));
    }
}

#[test]
fn locked_header_disables_all_three_buttons_without_blocking_dialog_input() {
    let mut windows = Windows::new();
    let prefabs = scene::prefabs();
    for app in ["Die", "Broadcast", "ImageViewer"] {
        let key = windows.new_window(app, false).unwrap().input_key();
        let rect = SRect {
            x: 200.0,
            y: 200.0,
            w: 812.0,
            h: 325.0,
        };
        let (_, hits) = scene::window_layout(&prefabs, app, app, rect, &|_| None);
        for enabled in [true, false, true] {
            if enabled {
                windows.closeable(&key);
            } else {
                windows.uncloseable(&key);
            }
            let mut targets = hits.clone();
            header_hits(windows.get(&key).unwrap().closeable, &mut targets);
            for button in ["win:min", "win:max", "win:close"] {
                assert_eq!(targets.iter().any(|h| h.action == button), enabled, "{app}: {button}");
            }
            if app == "Die" {
                assert_eq!(targets.iter().filter(|h| h.action == "die:submit").count(), 2);
            }
        }
    }
}

pub(super) fn adapt_header(window: SRect, items: &mut [scene::Item], hits: &mut [scene::ActionHit]) {
    let pitch = (window.w / 5.0).min(54.0);
    if pitch < 32.0 {
        return;
    }
    let top = window.y + window.h;
    let cy = top - 21.0;
    let mut left = window.x + window.w - 4.0;
    let mut right = window.x + window.w;
    for (action, name) in [
        ("win:close", "Button_Close"),
        ("win:max", "Button_Maximize"),
        ("win:min", "Button_Minimize"),
    ] {
        let Some(hit) = hits.iter_mut().find(|h| h.action == action) else {
            continue;
        };
        let Some(icon) = items
            .iter_mut()
            .find(|i| i.path.split('/').any(|part| part == name) && i.sprite().is_some())
        else {
            continue;
        };
        left -= pitch;
        let cx = left + pitch / 2.0;
        icon.rect = SRect {
            x: cx - 11.0,
            y: cy - 11.0,
            w: 22.0,
            h: 22.0,
        };
        let x = left + 1.5;
        let height = window.h.min(48.0);
        hit.rect = SRect {
            x,
            y: top - height,
            w: right - x,
            h: height,
        };
        right = left - 1.5;
    }
    if right == window.x + window.w {
        return;
    }
    for h in hits
        .iter_mut()
        .filter(|h| h.action == "win:grab" && h.rect.y + h.rect.h >= top - 48.0)
    {
        h.rect.w = h.rect.w.min((left - h.rect.x).max(0.0));
    }
    for item in items.iter_mut().filter(|i| i.path.ends_with("/Header/Title")) {
        item.rect.w = item.rect.w.min((left - item.rect.x).max(0.0));
    }
}

pub(super) fn wrist_bar_offset(phase: f32) -> f32 {
    let p = phase.rem_euclid(6.0);
    if p <= 3.0 {
        p / 3.0 * 200.0
    } else {
        (6.0 - p) / 3.0 * 200.0
    }
}

pub(super) fn pill_tekiryou(app: &str) -> Option<i32> {
    match app {
        "PillPuron" => Some(1),
        "PillDypass" => Some(2),
        "PillHipron" => Some(3),
        _ => None,
    }
}

pub(super) const DRAG_START: &str = "SE_pill_guiiin";
pub(super) const DRAG_RELEASE: &str = "SE_poko";

pub(super) fn pill_shake_offset(t: f32) -> f32 {
    if !(0.0..0.3).contains(&t) {
        return 0.0;
    }
    let step = (t % 0.15) / 0.05;
    if step < 1.0 {
        (-10.0 * step).round()
    } else if step < 2.0 {
        (-10.0 + 20.0 * (step - 1.0)).round()
    } else {
        (10.0 - 10.0 * (step - 2.0)).round()
    }
}

pub(super) fn localize_dialog(app: &str, items: &mut [scene::Item]) {
    let body = match app {
        "RebootDialog" => Some(scene::sys_text("System_Reboot")),
        "ShutDownDialog" => Some(scene::sys_text("Start_Alert_ShutDown")),
        "LastEnd" => Some(scene::sys_text("adieuDialog")),
        "sayonalastDialog" => Some(Some("あと戻りできません".to_string())),
        _ => None,
    };
    let Some(body) = body else { return };
    let ok = scene::sys_text("Dialog_OK");
    let cancel = scene::sys_text("Dialog_Cancell");
    for it in items.iter_mut() {
        let p = it.path.as_str();
        if let Kind::Text { text, .. } = &mut it.kind {
            if p.ends_with("/Title") {
                continue;
            }
            if p.contains("/ConfirmButton") {
                if let Some(o) = &ok {
                    *text = o.clone();
                }
            } else if p.contains("/CloseButton") {
                if let Some(c) = &cancel {
                    *text = c.clone();
                }
            } else if let Some(b) = &body {
                *text = b.clone();
            }
        }
    }
}

pub(super) fn lastend_buttons(app: &str, items: &mut Vec<scene::Item>, hits: &mut Vec<scene::ActionHit>) {
    if app != "LastEnd" && app != "sayonalastDialog" {
        return;
    }
    let Some(ok_rect) = items
        .iter()
        .find(|i| i.path.ends_with("/ConfirmButton"))
        .map(|i| i.rect)
    else {
        return;
    };
    hits.push(scene::ActionHit {
        action: "lastend:ok".into(),
        rect: ok_rect,
    });
    if let Some(cr) = items.iter().find(|i| i.path.ends_with("/CloseButton")).map(|i| i.rect) {
        hits.push(scene::ActionHit {
            action: "lastend:cancel".into(),
            rect: cr,
        });
    } else {
        let cancel = SRect {
            x: ok_rect.x - 230.0,
            y: ok_rect.y,
            w: 200.0,
            h: 40.0,
        };
        items.push(scene::Item {
            path: "lastend/cancel".into(),
            rect: cancel,
            alpha: 1.0,
            kind: Kind::Image {
                sprite: Some(scene::SpriteRef {
                    png: "BaseButton.png".into(),
                    rect: None,
                    border: [0.0; 4],
                    pivot: [0.5, 0.5],
                    ppu: 100.0,
                }),
                color: [1.0; 4],
                sliced: false,
            },
        });
        let label = scene::sys_text("Dialog_Cancell").unwrap_or_default();
        items.push(scene::Item {
            path: "lastend/cancel/text".into(),
            rect: cancel,
            alpha: 1.0,
            kind: Kind::Text {
                text: label,
                size: 20.0,
                color: [0.3019608, 0.13725491, 0.8117647, 1.0],
                align: 0,
            },
        });
        hits.push(scene::ActionHit {
            action: "lastend:cancel".into(),
            rect: cancel,
        });
    }
}

pub(super) fn cursor_waiting(executing_action: bool, busy: bool) -> bool {
    executing_action && busy
}

pub(super) fn taskbar_hit_at(hits: &[scene::Hit], pt: (f32, f32)) -> bool {
    hits.iter().any(|h| {
        h.on_taskbar
            && pt.0 >= h.rect.x
            && pt.0 <= h.rect.x + h.rect.w
            && pt.1 >= h.rect.y
            && pt.1 <= h.rect.y + h.rect.h
    })
}

pub(super) fn taskbar_clock(part: i32) -> &'static str {
    match part {
        0 => "icon_watch_noon.png",
        1 => "icon_watch_evening.png",
        _ => "icon_watch_night.png",
    }
}

fn task_title_size(lang: needy::stream::Lang) -> f32 {
    use needy::stream::Lang::*;
    match lang {
        Ko => 17.0,
        En | Cn | Tw | Ru | It | Ge => 20.0,
        _ => 16.0,
    }
}

pub(super) fn taskbar_buttons(
    roots: &[scene::Node],
    list: &[scene::Item],
    windows: &Windows,
    enabled: bool,
) -> (Vec<scene::Item>, Vec<(u64, SRect)>) {
    let Some(bar) = list.iter().find(|it| it.path.ends_with("/MainPanel/Taskbar")) else {
        return (vec![], vec![]);
    };
    let Some(parent) = scene::find(roots, "TaskBarParent").filter(|n| n.active) else {
        return (vec![], vec![]);
    };
    let mut area = scene::layout(&parent.xf, bar.rect);
    let pad = parent
        .layout
        .as_ref()
        .map(|layout| layout.pad)
        .filter(|pad| *pad != [0.0; 4])
        .unwrap_or([4.0, 4.0, 0.0, 0.0]);
    area.x += pad[0];
    area.w = (area.w - pad[0] - pad[1]).max(0.0);
    let mut windows: Vec<_> = windows
        .list()
        .iter()
        .filter(|w| w.task_button && w.state != State::Closed)
        .collect();
    windows.sort_unstable_by_key(|w| w.task_order);
    let spacing = parent.layout.as_ref().map_or(0.0, |layout| layout.spacing);
    let count = windows.len().max(1) as f32;
    let gap = spacing.min(area.w / count / 4.0);
    let width = ((area.w - gap * (count - 1.0)) / count).min(200.0);
    let mut items = Vec::with_capacity(windows.len() * 3);
    let size = task_title_size(needy::settings::current_lang());
    let ink = [0.3019608, 0.13725491, 0.8117647, 1.0];
    let mut hits = Vec::with_capacity(windows.len());
    for (i, window) in windows.into_iter().enumerate() {
        let rect = SRect {
            x: area.x + i as f32 * (width + gap),
            y: area.y + (area.h - 30.0) / 2.0,
            w: width,
            h: 30.0,
        };
        let png = if window.state == State::Minimized {
            "BaseButton.png"
        } else {
            "BaseButtonPressed.png"
        };
        let path = format!("{}/TaskBarParent/{}", bar.path, window.id);
        items.push(scene::Item {
            path: path.clone(),
            rect,
            alpha: bar.alpha,
            kind: Kind::Image {
                sprite: Some(scene::SpriteRef {
                    png: png.into(),
                    rect: None,
                    border: [2.0; 4],
                    pivot: [0.5; 2],
                    ppu: 1.0,
                }),
                color: if enabled {
                    [1.0; 4]
                } else {
                    [0.78431374, 0.78431374, 0.78431374, 0.5019608]
                },
                sliced: false,
            },
        });
        if width >= 32.0 {
            items.push(scene::Item {
                path: format!("{path}/Image"),
                rect: SRect {
                    x: rect.x + 12.0,
                    y: rect.y + 7.0,
                    w: 16.0,
                    h: 16.0,
                },
                alpha: bar.alpha,
                kind: Kind::Image {
                    sprite: Some(scene::SpriteRef {
                        png: "__solid".into(),
                        rect: None,
                        border: [0.0; 4],
                        pivot: [0.5; 2],
                        ppu: 1.0,
                    }),
                    color: ink,
                    sliced: false,
                },
            });
        }
        if width >= 44.0 {
            items.push(scene::Item {
                path: format!("{path}/Title"),
                rect: SRect {
                    x: rect.x + 34.0,
                    w: (rect.w - 34.0).max(0.0),
                    ..rect
                },
                alpha: bar.alpha,
                kind: Kind::Text {
                    text: scene::app_title(&window.app).unwrap_or_else(|| window.app.clone()),
                    size,
                    color: ink,
                    align: 3,
                },
            });
        }
        hits.push((window.id, rect));
    }
    (items, hits)
}

pub(super) fn raise_clicked_window(
    windows: &mut needy::windows::Windows,
    click: Option<(f32, f32)>,
    rects: &[(String, SRect, needy::windows::WinKind)],
) {
    let Some((cx, cy)) = click else { return };
    let Some((app, _, _)) = rects
        .iter()
        .rev()
        .find(|(_, r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
    else {
        return;
    };
    if !windows.list().last().is_some_and(|w| w.input_key() == *app) {
        windows.touched(app);
    }
}

pub(super) fn window_scale(app: &str, is2d: bool) -> f32 {
    if is2d && app != "Poketter" {
        0.926
    } else {
        1.0
    }
}

pub(super) fn window_screen_rect(
    titles: &HashMap<String, needy::windows::AppData>,
    app: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> SRect {
    if titles.get(app).is_some_and(|a| a.is2d) {
        if app == "Poketter" {
            let inset = ((needy::windows::PARENT2D.0 - w) * 0.5 + x).clamp(0.0, 5.0);
            return SRect {
                x: 960.0 + x - w / 2.0 - inset,
                y: 558.0 + y - h / 2.0,
                w,
                h,
            };
        }
        let sc = window_scale(app, true);
        SRect {
            x: 960.0 + x * sc - w * sc / 2.0,
            y: 540.0 + y * sc - h * sc / 2.0,
            w: w * sc,
            h: h * sc,
        }
    } else {
        SRect {
            x: 242.0 + x,
            y: y - h,
            w,
            h,
        }
    }
}

pub(super) fn kakusinikuru_snap(
    windows: &mut needy::windows::Windows,
    icon: SRect,
    point: (f32, f32),
    occluded: bool,
) -> bool {
    if occluded || !icon.contains(point) {
        return false;
    }
    if !windows.get("Webcam").is_some_and(|w| w.state != State::Minimized) {
        return false;
    }
    windows.reset_size("Webcam");
    windows.place_window("Webcam", 591.0, 852.0);
    true
}

#[derive(Debug, Clone)]
pub(super) struct WindowDrag {
    pub(super) app: String,
    pub(super) x: f32,
    pub(super) y: f32,

    pub(super) guiiin: bool,
}

impl WindowDrag {
    pub(super) fn update(
        &mut self,
        windows: &mut Windows,
        titles: &HashMap<String, needy::windows::AppData>,
        point: (f32, f32),
    ) -> bool {
        if point == (self.x, self.y) {
            return false;
        }
        let Some(app) = windows.get(&self.app).and_then(|w| titles.get(&w.app)) else {
            return false;
        };
        let scale = window_scale(&app.app, app.is2d);
        let moved = windows.move_window(&self.app, (point.0 - self.x) / scale, (point.1 - self.y) / scale);
        (self.x, self.y) = point;
        if !moved || app.is2d || self.guiiin {
            return false;
        }
        self.guiiin = true;
        true
    }
}

pub(super) fn click_on_window(click: Option<(f32, f32)>, rects: &[(String, SRect, needy::windows::WinKind)]) -> bool {
    click.is_some_and(|(cx, cy)| {
        rects
            .iter()
            .any(|(_, r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
    })
}

#[test]
fn three_overlapping_windows_restore_and_close_in_original_focus_order() {
    let prefabs = scene::prefabs();
    let mut windows = Windows::new();
    let mut motion = super::window_motion::WindowMotion::default();
    for app in ["Webcam", "TaskManager", "Jine"] {
        windows.new_window(app, false).unwrap();
    }
    let chat = windows.get("Jine").unwrap().id;
    let mut check = |windows: &Windows, now, order: &[&str], active: Option<&str>| {
        motion.sync(windows, now);
        let mut targets = vec![];
        for w in windows.list().iter().filter(|w| motion.visible(w.id)) {
            let rect = SRect {
                x: 400.0,
                y: 300.0,
                w: w.w,
                h: w.h,
            };
            let pose = motion.pose(w.id, rect);
            if !pose.interactive {
                continue;
            }
            let mut items = scene::window_draw_list(&prefabs, &w.app, &w.app, rect);
            focus_frame(&mut items, w.active);
            let expected = if active == Some(w.app.as_str()) {
                "windowbase_active.png"
            } else {
                "windowbase_inactive.png"
            };
            assert_eq!(items[0].sprite().unwrap().png, expected, "{} at {now}", w.app);
            if pose.rect.contains((450.0, 350.0)) {
                targets.push((w.app.clone(), pose.rect, w.kind));
            }
        }
        assert_eq!(targets.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), order);
        targets
    };
    check(&windows, 0.0, &["Webcam", "TaskManager", "Jine"], Some("Jine"));
    windows.toggle_task_button(chat);
    check(&windows, 1.0, &["Webcam", "TaskManager"], None);
    let targets = check(&windows, 1.21, &["Webcam", "TaskManager"], None);
    raise_clicked_window(&mut windows, Some((450.0, 350.0)), &targets);
    check(&windows, 1.3, &["Webcam", "TaskManager"], Some("TaskManager"));
    windows.toggle_task_button(chat);
    check(&windows, 2.0, &["Webcam", "TaskManager"], Some("Jine"));
    check(&windows, 2.21, &["Webcam", "TaskManager", "Jine"], Some("Jine"));
    windows.close_button("Jine");
    check(&windows, 2.3, &["Webcam", "TaskManager"], Some("TaskManager"));
}

#[test]
fn taskbar_minimize_keeps_focus_until_background_click_or_restore() {
    let mut windows = Windows::new();
    let id = windows.new_window("Jine", false).unwrap().id;
    windows.toggle_task_button(id);
    assert!(!windows.is_app_active("Jine"));
    windows.cycle_task(false);
    assert!(windows.is_app_active("Jine"));
    let other = windows.new_window("TaskManager", false).unwrap().id;
    windows.toggle_task_button(other);
    assert!(!windows.is_app_active("Jine"));
    let rect = SRect {
        x: 0.0,
        y: 0.0,
        w: 100.0,
        h: 100.0,
    };
    raise_clicked_window(
        &mut windows,
        Some((50.0, 50.0)),
        &[("Jine".into(), rect, needy::windows::WinKind::Normal)],
    );
    assert!(windows.is_app_active("Jine"));
    windows.toggle_task_button(other);
    assert!(windows.is_app_active("TaskManager"));
}

#[test]
fn taskbar_buttons_keep_their_slots_when_a_window_is_restored() {
    let roots = scene::main_scene();
    let list = scene::draw_list_ex(&roots, Some("MainPanel"), false);
    let mut windows = Windows::new();
    let first = windows.new_window("Webcam", false).unwrap().id;
    let second = windows.new_window("TaskManager", false).unwrap().id;
    windows.new_window_compact("Asobu", false, false).unwrap();
    windows.toggle_task_button(first);
    let (items, hits) = taskbar_buttons(&roots, &list, &windows, true);
    assert_eq!(hits.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [first, second]);
    assert_eq!(items[0].sprite().unwrap().png, "BaseButton.png");
    let bar = list.iter().find(|it| it.path.ends_with("/MainPanel/Taskbar")).unwrap();
    let parent = scene::find(&roots, "TaskBarParent").unwrap();
    assert_eq!(hits[0].1.x, scene::layout(&parent.xf, bar.rect).x + 4.0);
    assert_eq!((items[0].rect.w, items[0].rect.h), (200.0, 30.0));
    assert_eq!(items[1].sprite().unwrap().png, "__solid");
    assert_eq!(items[1].rect.x, items[0].rect.x + 12.0);
    assert_eq!(items[2].rect.x, items[0].rect.x + 34.0);
    assert_eq!(task_title_size(needy::stream::Lang::Ru), 20.0);
    assert_eq!(task_title_size(needy::stream::Lang::Jp), 16.0);
    assert_eq!(hits[1].1.x - hits[0].1.x, 204.0);
    assert!(hits[0].1.x + hits[0].1.w < hits[1].1.x);
    windows.toggle_task_button(first);
    let (items, restored_hits) = taskbar_buttons(&roots, &list, &windows, true);
    assert_eq!(items[0].sprite().unwrap().png, "BaseButtonPressed.png");
    for ((id, rect), (restored_id, restored_rect)) in hits.iter().zip(restored_hits) {
        assert_eq!((*id, rect.x, rect.y), (restored_id, restored_rect.x, restored_rect.y));
    }
}

#[test]
fn adaptive_taskbar_targets_fill_visible_height_without_overlapping() {
    let mut windows = Windows::new();
    for app in ["Webcam", "TaskManager", "Jine", "Poketter", "Asobu"] {
        windows.new_window(app, false);
    }
    for (w, h) in [(960., 540.), (1024., 768.), (2400., 1080.), (3200., 1080.)] {
        let view = super::viewport_for(w, h);
        let mut roots = scene::main_scene();
        super::adapt_shell(&mut roots, super::desktop_extension(view));
        let list = scene::draw_list_ex(&roots, Some("MainPanel"), false);
        let bar = list[scene::taskbar_index(&list)].rect;
        let mut shortcuts = scene::shortcuts_ex(&roots, false);
        let (items, mut buttons) = taskbar_buttons(&roots, &list, &windows, true);
        assert!(buttons.len() >= 2);
        let visuals = buttons.clone();
        for _ in 0..2 {
            adapt_taskbar_hits(bar, &mut shortcuts, &mut buttons);
        }
        assert_eq!(items[0].rect.h, 30.0);
        for ((_, original), (_, hit)) in visuals.iter().zip(&buttons) {
            assert_eq!((original.x, original.w), (hit.x, hit.w));
            assert!(hit.y < original.y && hit.y + hit.h > original.y + original.h);
        }
        let mut targets: Vec<_> = shortcuts.iter().filter(|s| s.on_taskbar).map(|s| s.rect).collect();
        assert!(targets.iter().any(|r| r.w == 54.0));
        targets.extend(buttons.iter().map(|b| b.1));
        targets.sort_by(|a, b| a.x.total_cmp(&b.x));
        for pair in targets.windows(2) {
            assert!(pair[0].x + pair[0].w < pair[1].x);
        }
        for r in &targets {
            assert!(r.h > 47.0 && r.y >= 0.0 && r.y + r.h <= bar.y + bar.h);
            for y in [r.y + 0.25, r.y + r.h - 0.25] {
                let (x, y) = view.to_screen(r.x + r.w / 2.0, y);
                assert_eq!(targets.iter().filter(|t| t.contains(view.to_canvas(x, y))).count(), 1);
            }
        }
    }
}

#[test]
fn adaptive_header_targets_leave_drag_and_icons_separate() {
    let p = scene::prefabs();
    for app in ["Webcam", "Jine", "TaskManager"] {
        for w in [160.0, 240.0, 400.0] {
            let window = SRect {
                x: -100.0,
                y: 80.0,
                w,
                h: 500.0,
            };
            let (mut items, mut hits) = scene::window_layout(&p, app, app, window, &|_| None);
            adapt_header(window, &mut items, &mut hits);
            let grab = hits.iter().find(|h| h.action == "win:grab").unwrap();
            assert!(grab.rect.w > 0.0);
            for (action, name) in [
                ("win:close", "Button_Close"),
                ("win:min", "Button_Minimize"),
                ("win:max", "Button_Maximize"),
            ] {
                let r = hits.iter().find(|h| h.action == action).unwrap().rect;
                let icon = items
                    .iter()
                    .find(|it| it.path.split('/').any(|s| s == name) && it.sprite().is_some())
                    .unwrap()
                    .rect;
                assert_eq!((icon.w, icon.h), (22.0, 22.0));
                assert!(r.contains((icon.x + 11.0, icon.y + 11.0)));
                assert_eq!(r.h, 48.0);
                assert!(r.x >= window.x && r.x + r.w <= window.x + w);
                for other in hits.iter().filter(|h| h.action != action) {
                    let b = other.rect;
                    assert!(
                        b.x + b.w < r.x || r.x + r.w < b.x || b.y + b.h < r.y || r.y + r.h < b.y,
                        "{app} {action} overlaps {}",
                        other.action
                    );
                }
            }
        }
    }
}
