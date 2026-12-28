use super::*;

#[test]
fn day30_queue_to_gallery() {
    use needy::ending_script::{Cue, Playback};
    use StatusType::*;
    let prefabs = scene::prefabs();
    for (name, followers, love, responses) in [
        ("Bad", 499999, 59, &[][..]),
        ("Work", 499999, 60, &[0, 1, 0, 2]),
        ("Normal", 500000, 80, &[1]),
        ("Normal", 500000, 80, &[0]),
        ("Yarisute", 500000, 79, &[0, 0]),
        ("Grand", 1000000, 80, &[]),
        ("DarkAngel", 1000000, 80, &[]),
        ("Kyouso", 499999, 59, &[]),
        ("Sucide", 499999, 59, &[]),
    ] {
        let mut g = Game::new();
        let mut runner = Runner::new();
        let mut queue = vec![];
        let mut settings = needy::settings::Settings::default();
        for (stat, value) in [(DayIndex, 29), (Follower, followers), (Love, love), (Yami, 59)] {
            g.status.set(stat, value);
        }
        g.trauma = Some(2);
        g.is_gedatsu = name == "Kyouso";
        if name == "Sucide" {
            g.status.set(Yami, 60);
        }
        if matches!(name, "Grand" | "DarkAngel") {
            g.status.set(DayPart, 2);
            g.start_haishin("Angel", if name == "Grand" { 5 } else { 6 }).unwrap();
            g.stream_started();
            g.end_haishin(&needy::master::tweet(), &mut |_| 0).unwrap();
            g.status.set(Yami, 80);
            g.status.set(Love, 80);
            g.status.set(Follower, followers);
        }
        g.day_passing();
        match g.day_event() {
            needy::events::DayEvent::Event(event) => enq(&mut runner, &mut queue, &event),
            needy::events::DayEvent::ChooseEnding => {
                let (ending, before) = g.choose_ending_queue();
                for event in before {
                    enq(&mut runner, &mut queue, &event);
                }
                enq(&mut runner, &mut queue, needy::endings::class_id(ending));
                assert_eq!(runner.start_next(&mut g).unwrap().event, "EndingSeparator");
                for _ in 0..5 {
                    if runner.current.as_ref().unwrap().finished() {
                        break;
                    }
                    runner.advance();
                }
                assert!(runner.current.as_ref().unwrap().finished());
                runner.finish(&mut g);
            }
            other => panic!("{name}: {other:?}"),
        }
        assert!(runner.queued().is_empty());
        let expected = format!("Ending_{name}");
        assert_eq!(queue, [expected.clone()]);
        let mut pb = Playback::start(&queue.remove(0)).unwrap();
        let mut picks = responses.iter();
        let mut elapsed = 0;
        for _ in 0..200 {
            if g.windows.is_app_open("EndingDialog") || pb.finished() {
                break;
            }
            match pb.next(&mut g, &mut |_| 0).expect(name) {
                Cue::Wait(ms) => elapsed += ms,
                Cue::WaitNight => {
                    let mut notes = std::mem::take(&mut g.notifications);
                    let id = notes
                        .list()
                        .iter()
                        .find(|n| n.kind == needy::notifications::Kind::Maturo)
                        .unwrap()
                        .id;
                    notes.click(id, &mut g);
                    g.notifications = notes;
                }
                Cue::Prompt(_) => assert!(pb.choose(&g, *picks.next().unwrap())),
                _ => {}
            }
            for event in pb.take_events() {
                enq(&mut runner, &mut queue, &event);
            }
            if !runner.queued().is_empty() && !pb.finished() {
                assert!(!can_start_event(&g, !pb.finished(), false));
            }
        }
        if name == "Yarisute" {
            assert_eq!(runner.queued(), ["Event_jinsei0"]);
            assert!(!can_start_event(&g, false, false));
        }
        assert!(picks.next().is_none());
        if matches!(name, "Grand" | "DarkAngel" | "Kyouso" | "Sucide") {
            assert!(pb.finished() && can_start_event(&g, false, false));
            run_final_cast(&mut g, &mut runner, &mut settings, name);
        }
        assert!(g.achievements.contains(&expected));
        let id = if ending_is_direct(name) {
            assert!(!g.windows.is_app_open("EndingDialog"));
            let id = ending_full_id(g.flags.now_ending_name.as_deref().unwrap());
            record_ending(&mut g, &mut settings, id)
        } else {
            let dialog = g.windows.get("EndingDialog").expect(name);
            let rect = SRect {
                x: 0.,
                y: 0.,
                w: dialog.w,
                h: dialog.h,
            };
            let (_, hits) = scene::window_layout_dyn(
                &prefabs,
                "EndingDialog",
                "",
                rect,
                &|_| None,
                &scene::Dyn {
                    ending: Some(&expected),
                    ..Default::default()
                },
            );
            assert!(hits
                .iter()
                .any(|h| h.action == "ending:submit" && h.rect.w > 0. && h.rect.h > 0.));
            submit_ending(&mut g, &mut settings).unwrap()
        };
        assert!(!can_start_event(&g, false, true));
        assert_eq!(id, expected);
        assert!(submit_ending(&mut g, &mut settings).is_none());
        assert_eq!(settings.mita_end, [expected]);
        let (items, blocks) = scene::ending_screen_items(&prefabs, &id, &settings.mita_end);
        assert!(blocks.iter().any(|b| b.id == id));
        let title = needy::endings::title(&needy::master::ending(), &id, needy::settings::current_lang()).unwrap();
        assert!(items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &title)));
        println!("{id} {responses:?}: {elapsed} ms scripted waits -> gallery");
    }
}

fn run_final_cast(g: &mut Game, runner: &mut Runner, settings: &mut needy::settings::Settings, name: &str) {
    if name == "Sucide" {
        let mut roots = scene::main_scene();
        scene::set_active(&mut roots, "liveend", true);
        let hits = scene::shortcuts_ex(&roots, false);
        let rect = hits.iter().find(|h| h.name == "liveend").unwrap().rect;
        assert!(start_sucide_cast(
            runner,
            &hits,
            (rect.x + rect.w / 2., rect.y + rect.h / 2.)
        ));
    }
    if name == "Grand" {
        assert!(live::dark_cast_active(g.flags.now_ending_name.as_deref(), &g.windows));
    } else {
        assert!(runner.start_ending_bank(g));
        assert!(g.windows.is_app_open("Bank"));
        g.windows.close_app("Bank");
        open_broadcast(g);
        g.stream_started();
    }
    assert!(runner.queued().is_empty() && runner.current.is_none());
    let all = live::scenarios();
    let ten = needy::master::ten_comment();
    let comments = needy::master::kuso_comment();
    let mobs = needy::master::mob_comment();
    let ctx = live::StreamCtx {
        day: g.status.get(StatusType::DayIndex),
        loop_count: 1,
        now_ending: g.flags.now_ending_name.as_deref(),
        is_gedatsu: g.is_gedatsu,
        is_horror: false,
        alpha: g.flags.alpha.as_deref().unwrap_or_default(),
        level: g.flags.alpha_level,
    };
    let scenario = live::choose_scenario(&ctx, &all).unwrap();
    let mut session =
        live::Session::new_lang(&scenario, &all, &ten, ctx.alpha, ctx.level, needy::stream::Lang::Ru).unwrap();
    live::bind_cast_ending(g, &mut session);
    let mut steps = 0;
    while !session.finished() && steps < 2000 {
        session
            .play_one(g.status.get(StatusType::Follower), &ten, &comments, &mobs, &mut |_| 0)
            .unwrap();
        steps += 1;
    }
    assert!(steps > 0 && session.finished());
    assert!(!g.windows.is_app_open("EndingDialog"));
    if name == "Grand" {
        assert_eq!(scenario, "Ending_Grand_haishin");
        live::finish_dark_cast(g);
    } else {
        match finish_broadcast(g, Some(&scenario)) {
            CastExit::Picture(file) => {
                assert_eq!(cast_tail_ms(&scenario), 4400);
                settings.add_image(file);
                assert!(settings.has_image("kyouso_ending"));
                assert!(kyouso_picture_done(26400, false));
                finish_cast_dialog(g, "Ending_Kyouso");
            }
            CastExit::Finished => assert_eq!(cast_tail_ms(&scenario), 2200),
            CastExit::Continue => panic!("{scenario} returned to gameplay"),
        }
    }
    println!("{scenario}: {steps} steps");
}

#[test]
fn desktop_sidebars_cover_horizontal_margins_without_moving_windows() {
    for (sw, sh) in [(1960., 1080.), (1280., 698.), (3440., 1440.), (1920., 1080.)] {
        let v = viewport_for(sw, sh);
        let (margin, width) = sidebar_bounds(v, 0.0);
        assert!(v.to_screen(-margin, 0.).0.abs() < 0.001);
        assert!((v.to_screen(CANVAS_W + margin, 0.).0 - sw).abs() < 0.001);
        assert!((width - margin - scene::SIDE_BAR_W).abs() < 0.001);
    }
}

#[test]
fn ending_panels_draw_both_sides_on_phone_and_desktop() {
    for (sw, sh) in [(2400., 1080.), (980., 442.), (1920., 1080.)] {
        let view = viewport_for(sw, sh);
        let extra = desktop_extension(view);
        let (margin, width) = sidebar_bounds(view, extra);
        for (id, phase) in [
            ("Body", "in"),
            ("Body", "win"),
            ("Porori", "in"),
            ("Porori", "win"),
            ("Chainsaw", "in"),
            ("Chainsaw", "win"),
        ] {
            let mut roots = scene::main_scene();
            adapt_shell(&mut roots, extra);
            assert!(scene::gothic::apply_panel(&mut roots, id, phase, 1.2));
            let mut items = scene::draw_list(&roots, Some(&format!("ChanceEffect_{id}Layout")));
            fit_effect_panels(&mut items, margin, width);
            for (group, edge) in [("LeftGroup", -margin), ("RightGroup", CANVAS_W + margin - width)] {
                assert!(
                    items.iter().any(|i| {
                        let r = i.rect;
                        i.path.contains(group)
                            && matches!(i.kind, scene::Kind::Image { sprite: Some(_), .. })
                            && r.x.min(r.x + r.w) < edge + width
                            && r.x.max(r.x + r.w) > edge
                            && r.y.min(r.y + r.h) < CANVAS_H
                            && r.y.max(r.y + r.h) > 0.0
                    }),
                    "{sw} {id} {phase} {group}"
                );
            }
        }
    }
}

#[test]
fn gothic_replaces_phone_sidebars_at_both_screen_edges() {
    for (sw, sh) in [(2400., 1080.), (980., 442.), (1920., 1080.), (2160., 1080.)] {
        let view = viewport_for(sw, sh);
        let extra = desktop_extension(view);
        let mut roots = scene::main_scene();
        adapt_shell(&mut roots, extra);
        assert!(scene::gothic::apply(&mut roots, "win", 0.5));
        let mut items = scene::draw_list(&roots, Some("ChanceEffect_GothicLayout"));
        let (margin, width) = sidebar_bounds(view, extra);
        fit_effect_panels(&mut items, margin, width);
        for (group, edge) in [("LeftGroup", 0.), ("RightGroup", sw - width * view.k)] {
            let r = items.iter().find(|i| i.path.ends_with(group)).unwrap().rect;
            let x = r.x.min(r.x + r.w) * view.k + view.ox;
            println!("{sw}x{sh} {group}: {x}..{}", x + r.w.abs() * view.k);
            assert!((x - edge).abs() < 0.1);
            assert!((r.w.abs() - width).abs() < 0.1);
        }
    }
}

#[test]
fn dark_angel_second_cast_does_not_redirect_to_yami() {
    let mut g = Game::new();
    g.status.set(StatusType::DayIndex, 29);
    g.status.set(StatusType::DayPart, 2);
    g.status.set(StatusType::Follower, 1_000_000);
    g.start_haishin("Angel", 6).unwrap();
    g.stream_started();
    g.end_haishin(&needy::master::tweet(), &mut |_| 0).unwrap();
    g.day_passing();
    let needy::events::DayEvent::Event(class) = g.day_event() else {
        panic!()
    };
    assert_eq!(class, "Ending_DarkAngel");
    let mut pb = needy::ending_script::Playback::start(&class).unwrap();
    let mut runner = Runner::new();
    let mut endings = vec![];
    while pb.next(&mut g, &mut |_| 0).is_some() {
        for event in pb.take_events() {
            enq(&mut runner, &mut endings, &event);
        }
    }
    assert!(runner.start_ending_bank(&mut g));
    assert!(runner.current.is_none() && runner.queued().is_empty() && endings.is_empty());
    assert!(g.windows.is_app_open("Bank"));
    g.windows.close_app("Bank");
    open_broadcast(&mut g);
    assert!(live::scenario_tick_ready(g.windows.is_app_open("Broadcast"), false));
    let ctx = live::StreamCtx {
        day: g.status.get(StatusType::DayIndex),
        loop_count: 1,
        now_ending: g.flags.now_ending_name.as_deref(),
        is_gedatsu: false,
        is_horror: false,
        alpha: g.flags.alpha.as_deref().unwrap(),
        level: g.flags.alpha_level,
    };
    assert_eq!(
        live::choose_scenario(&ctx, &live::scenarios()).as_deref(),
        Some("Ending_DarkAngel_haishin")
    );
    assert!(ending_is_direct(ctx.now_ending.unwrap()));
    let mut other = Game::new();
    assert_eq!(other.start_haishin("Yamihaishin", 5).unwrap(), ["Ending_Yami"]);
}

#[test]
fn keyboard_tracks_selected_row_in_screen_pixels() {
    let view = viewport_for(1200.0, 540.0);
    let field = |action: &str, y| scene::ActionHit {
        action: action.into(),
        rect: SRect {
            x: 100.0,
            y,
            w: 200.0,
            h: 36.0,
        },
    };
    let rows = [field("mh:sel:0", 600.0), field("mh:sel:1", 560.0)];
    assert_eq!(input::field_bottom(view, &rows, 1, 1.0), Some(266));
    assert_eq!(input::field_bottom(view, &rows, 1, 2.0), Some(532));
    assert_eq!(input::field_bottom(view, &rows, 2, 1.0), None);
    assert_eq!(
        input::field_bottom(view, &[field("input:focus", 120.0)], 2, 1.0),
        Some(486)
    );
}

#[test]
fn adaptive_fullscreen_panels_cover_letterboxed_screens() {
    for (sw, sh) in [(1200.0, 540.0), (2400.0, 1080.0), (2160.0, 1080.0)] {
        let view = viewport_for(sw, sh);
        let r = screen_rect_for(view, sw, sh);
        let left = r.x * view.k + view.ox;
        let right = (r.x + r.w) * view.k + view.ox;
        let top = (CANVAS_H - r.y - r.h) * view.k + view.oy;
        let bottom = (CANVAS_H - r.y) * view.k + view.oy;
        assert!(left.abs() < 0.01 && right == sw);
        assert!(top.abs() < 0.01 && (bottom - sh).abs() < 0.01);
    }
}

#[test]
fn adaptive_tooltip_and_press_bounds_exclude_letterbox() {
    let tip = scene::tooltip_by_id("System_Clickme").unwrap();
    for (width, height) in [
        (1024., 768.),
        (1280., 800.),
        (1920., 1080.),
        (2520., 1080.),
        (3200., 1080.),
        (3440., 1440.),
    ] {
        let view = viewport_for(width, height);
        let bounds = view.playable_bounds(true);
        assert!(bounds.contains(view.to_canvas(width / 2.0, view.oy + 1.0)));
        for inset in [1.0, 4.0, 6.0] {
            assert!(!bounds.contains(view.to_canvas(width / 2.0, view.oy - inset)));
            assert!(!bounds.contains(view.to_canvas(width / 2.0, height - view.oy + inset)));
        }
        let x = scene::SIDE_BAR_W - desktop_extension(view);
        for cursor in [x, scene::CANVAS_W - x] {
            let items = scene::tooltip_layout(&tip, (cursor, 500.0), bounds, &|s, _| s.chars().count() as f32 * 12.0);
            let r = items[0].rect;
            assert!(r.x >= bounds.x - 12.0 && r.x + r.w <= bounds.x + bounds.w + 12.0);
            assert!(cursor >= r.x && cursor <= r.x + r.w, "{width}: {cursor} {r:?}");
        }
        assert_eq!(view.playable_bounds(false).w, scene::CANVAS_W);
    }
}

#[test]
fn adaptive_notifications_follow_taskbar_and_accept_edge_taps() {
    let mut roots = scene::main_scene();
    for (width, height) in [(3200., 1080.), (1024., 768.), (2400., 1080.), (3440., 1440.)] {
        let view = viewport_for(width, height);
        let extra = desktop_extension(view);
        adapt_shell(&mut roots, extra);
        let list = scene::draw_list_ex(&roots, Some("MainPanel"), false);
        let bar = list[scene::taskbar_index(&list)].rect;
        let slots = needy::notifications::desktop_slots(3, extra);
        for (i, slot) in slots.iter().enumerate() {
            assert!((bar.x + bar.w - slot.x - slot.w - 16.0).abs() < 0.01);
            assert_eq!(slot.y, 180.0 - i as f32 * 60.0);
            let (x, y) = view.to_screen(slot.x + slot.w - 1.0, slot.y + 1.0);
            assert!(slot.contains(view.to_canvas(x, y)));
            assert!(!slot.contains(view.to_canvas(x + 2.0 * view.k, y)));
        }
    }
}

#[test]
fn adaptive_maximized_window_tracks_taskbar_after_rotation() {
    let titles = needy::windows::app_data();
    let mut roots = scene::main_scene();
    let mut windows = needy::windows::Windows::new();
    windows.new_window("Asobu", false);
    for (width, height) in [
        (3200., 1080.),
        (1024., 768.),
        (2520., 1080.),
        (3440., 1440.),
        (1280., 720.),
    ] {
        let extra = desktop_extension(viewport_for(width, height));
        adapt_shell(&mut roots, extra);
        windows.extend_desktop(extra);
        windows.maximize("Asobu");
        let list = scene::draw_list_ex(&roots, Some("MainPanel"), false);
        let bar = list[scene::taskbar_index(&list)].rect;
        let win = windows.get("Asobu").unwrap();
        let rect = window_screen_rect(&titles, "Asobu", win.x, win.y, win.w, win.h);
        assert!((rect.x - bar.x).abs() < 0.01);
        assert!((rect.w - bar.w).abs() < 0.01, "{width}: {rect:?} vs {bar:?}");
        assert!(!rect.contains((bar.x + bar.w + 2.0, 500.0)));
    }
    windows.extend_desktop(0.0);
    assert_eq!(windows.get("Asobu").unwrap().w, 1440.0);
}

#[test]
fn adaptive_desktop_anchors_windows_and_taskbar() {
    let mut roots = scene::main_scene();
    let titles = needy::windows::app_data();
    let mut windows = needy::windows::Windows::new();
    windows.new_window("Jine", false);
    for width in [2400.0, 1920.0, 2160.0, 2400.0] {
        let view = viewport_for(width, 1080.0);
        let extra = desktop_extension(view);
        adapt_shell(&mut roots, extra);
        windows.extend_desktop(extra);
        for app in ["Webcam", "TaskManager", "Jine"] {
            windows.new_window(app, false);
        }
        let rect = |app: &str| {
            let w = windows.get(app).unwrap();
            window_screen_rect(&titles, app, w.x, w.y, w.w, w.h)
        };
        let (cam, chat, stats) = (rect("Webcam"), rect("Jine"), rect("TaskManager"));
        assert!(cam.x + cam.w < chat.x && chat.y + chat.h < stats.y && chat.y > 60.0);
        let list = scene::draw_list_ex(&roots, Some("MainPanel"), true);
        let bar = list[scene::taskbar_index(&list)].rect;
        let border = match width as u32 {
            2400 => 242.0,
            2160 => 216.0,
            _ => 96.0,
        };
        assert_eq!(view.to_screen(bar.x, 0.0).0, border);
        assert_eq!(view.to_screen(bar.x + bar.w, 0.0).0, width - border);
        let hits = scene::shortcuts_ex(&roots, true);
        for name in ["StartButton", "JineShortcut", "PoketterShortcut", "TaskManagerShortcut"] {
            let r = list
                .iter()
                .find(|i| i.path.ends_with(&format!("/Taskbar/{name}")))
                .unwrap()
                .rect;
            let (x, y) = view.to_screen(r.x + r.w / 2.0, r.y + r.h / 2.0);
            assert!(hits
                .iter()
                .any(|h| h.name == name && h.rect.contains(view.to_canvas(x, y))));
        }
    }
}

#[test]
fn adaptive_taskbar_restores_moved_chat() {
    let view = viewport_for(1200.0, 540.0);
    let extra = desktop_extension(view);
    let mut roots = scene::main_scene();
    adapt_shell(&mut roots, extra);
    let list = scene::draw_list_ex(&roots, Some("MainPanel"), false);
    let mut windows = needy::windows::Windows::new();
    windows.extend_desktop(extra);
    windows.new_window("Webcam", false);
    let id = windows.new_window("Jine", false).unwrap().id;
    assert!(windows.move_window("Jine", -120.0, 80.0));
    let chat = windows.get("Jine").unwrap();
    let position = (chat.x, chat.y);
    let (_, buttons) = taskbar_buttons(&roots, &list, &windows, true);
    let r = buttons.iter().find(|b| b.0 == id).unwrap().1;
    let (x, y) = view.to_screen(r.x + r.w / 2.0, r.y + r.h / 2.0);
    for expected in [State::Minimized, State::Opened] {
        let (_, buttons) = taskbar_buttons(&roots, &list, &windows, true);
        let button = buttons.iter().find(|(_, r)| r.contains(view.to_canvas(x, y))).unwrap();
        windows.toggle_task_button(button.0);
        let chat = windows.get("Jine").unwrap();
        assert_eq!(chat.state, expected);
        assert_eq!((chat.x, chat.y), position);
    }
}

#[test]
fn adaptive_header_separates_controls_from_drag() {
    let p = scene::prefabs();
    for app in ["Webcam", "Jine", "TaskManager"] {
        let r = SRect {
            x: -100.0,
            y: 80.0,
            w: 400.0,
            h: 500.0,
        };
        let (mut items, mut hits) = scene::window_layout(&p, app, app, r, &|_| None);
        adapt_header(r, &mut items, &mut hits);
        let pick = |pt| {
            hits.iter()
                .rev()
                .find(|h| h.rect.contains(pt))
                .map(|h| h.action.as_str())
        };
        for (name, action) in [
            ("Button_Close", "win:close"),
            ("Button_Maximize", "win:max"),
            ("Button_Minimize", "win:min"),
        ] {
            let Some(h) = hits.iter().find(|h| h.action == action) else {
                continue;
            };
            let b = items
                .iter()
                .find(|i| i.path.split('/').any(|part| part == name))
                .unwrap()
                .rect;
            let y = b.y + b.h / 2.0;
            assert_eq!(pick((b.x + b.w / 2.0, y)), Some(action));
            assert!(!matches!(
                pick((h.rect.x - 2.0, y)),
                Some("win:close" | "win:min" | "win:max")
            ));
            assert_eq!(pick((r.x + 100.0, y)), Some("win:grab"));
        }
    }
}

#[cfg(test)]
mod manual_tests {
    use super::*;

    fn m() -> Manual {
        Manual::default()
    }

    #[test]
    fn viewport_centers_canvas_and_mouse_mapping_roundtrips() {
        for (sw, sh) in [
            (1920.0, 1080.0),
            (960.0, 540.0),
            (1912.0, 1050.0),
            (2560.0, 1080.0),
            (1920.0, 1200.0),
            (1366.0, 768.0),
        ] {
            let v = viewport_for(sw, sh);
            assert!(v.k > 0.0);
            assert!(
                (CANVAS_W * v.k + 2.0 * v.ox - sw).abs() < 1e-2,
                "{sw}x{sh}: canvas не отцентрован по X, {v:?}"
            );
            assert!(
                (CANVAS_H * v.k + 2.0 * v.oy - sh).abs() < 1e-2,
                "{sw}x{sh}: canvas не отцентрован по Y, {v:?}"
            );
            assert!(v.ox >= -1e-3 && v.oy >= -1e-3, "{sw}x{sh}: отрицательные поля, {v:?}");
            for (x, y) in [(0.0, 0.0), (CANVAS_W, CANVAS_H), (960.0, 540.0), (123.5, 456.7)] {
                let (sx, sy) = v.to_screen(x, y);
                let (rx, ry) = v.to_canvas(sx, sy);
                assert!(
                    (rx - x).abs() < 1e-3 && (ry - y).abs() < 1e-3,
                    "{sw}x{sh}: roundtrip ({x},{y}) -> ({rx},{ry})"
                );
            }
        }
        let v = viewport_for(1912.0, 1050.0);
        assert!(
            (v.k - 1050.0 / 1080.0).abs() < 1e-6,
            "k должен упираться в высоту: {v:?}"
        );
        assert!(
            v.ox > 20.0 && v.oy.abs() < 1e-6,
            "поля должны быть по бокам, а не сверху: {v:?}"
        );
        assert!((v.to_screen(0.0, CANVAS_H).0 - v.ox).abs() < 1e-3);
        assert!((v.to_screen(CANVAS_W, 0.0).0 - (1912.0 - v.ox)).abs() < 1e-3);
        assert!(v.to_screen(CANVAS_W, CANVAS_H).1.abs() < 1e-3);
        assert!((v.to_screen(0.0, 0.0).1 - 1050.0).abs() < 1e-3);
        let tiny = viewport_for(0.0, 0.0);
        assert_eq!(
            (tiny.k, tiny.ox, tiny.oy),
            (1.0, 0.0, 0.0),
            "свёрнутое окно не должно давать NaN/деление на ноль"
        );
    }

    #[test]
    fn skip_triangle_prefers_pixel_font_over_emoji_sprite() {
        assert!(emoji_has_text_fallback("▶", "zh"), "▶ есть в PixelMplus");
        assert!(
            !emoji_has_text_fallback("💙", "zh"),
            "💙 нет ни в zpix, ни в PixelMplus"
        );
        let runs = text_runs("▶пропустить", "zh");
        assert_eq!(runs.first().map(|(k, s)| (*k, *s)), Some(("jp", "▶")));
        assert!(runs.iter().skip(1).all(|(k, _)| *k == "zh"), "{runs:?}");
    }

    #[test]
    fn viewport_camera_is_pixel_perfect_and_offset() {
        let v = viewport_for(1912.0, 1050.0);
        let cam = camera_for(1912.0, 1050.0, v);
        assert!(
            (cam.zoom.x * 1912.0 - 2.0).abs() < 1e-4,
            "камера не 1:1 по X: {:?}",
            cam.zoom
        );
        assert!(
            (cam.zoom.y * 1050.0 - 2.0).abs() < 1e-4,
            "камера не 1:1 по Y: {:?}",
            cam.zoom
        );
        let sx = 1912.0 * 0.5 + (0.0 - cam.target.x) * cam.zoom.x * 1912.0 * 0.5;
        let sy = 1050.0 * 0.5 + (0.0 - cam.target.y) * cam.zoom.y * 1050.0 * 0.5;
        assert!(
            (sx - v.ox).abs() < 1e-2 && (sy - v.oy).abs() < 1e-2,
            "камера не совпала с вьюпортом: ({sx},{sy}) vs {v:?}"
        );
    }

    #[test]
    fn desktop_shortcut_icon_opens_its_window() {
        let hits = scene::shortcuts(&scene::main_scene());
        let h = hits.iter().find(|h| h.name == "asobu").expect("ярлык «あそぶ»");
        assert_eq!(h.app, "Asobu");
        let mut w = needy::windows::Windows::new();
        assert!(w.new_window(&h.app, false).is_some(), "{} не открыл окно", h.name);
        assert!(w.is_app_open("Asobu"));

        for app in ["Poketter", "Jine", "TaskManager"] {
            let h = hits.iter().find(|h| h.app == app).unwrap_or_else(|| panic!("{app}"));
            assert!(w.new_window(&h.app, false).is_some(), "{app} не открыл окно");
        }
    }

    #[test]
    fn clicked_window_is_raised_before_new_dialog() {
        let mut w = needy::windows::Windows::new();
        w.new_window("Sleep", false).unwrap();
        let rects = vec![(
            "Sleep".to_string(),
            SRect {
                x: 590.0,
                y: 376.0,
                w: 578.0,
                h: 321.0,
            },
            needy::windows::WinKind::Normal,
        )];
        raise_clicked_window(&mut w, Some((700.0, 500.0)), &rects);

        w.new_window("TimePassDialog", true).unwrap();
        assert_eq!(w.list().last().map(|x| x.app.as_str()), Some("TimePassDialog"));

        let mut bad = needy::windows::Windows::new();
        bad.new_window("Sleep", false).unwrap();
        bad.new_window("TimePassDialog", true).unwrap();
        bad.touched("Sleep");
        assert_eq!(bad.list().last().map(|x| x.app.as_str()), Some("Sleep"));
    }

    #[test]
    fn only_topmost_window_under_cursor_gets_hover() {
        let titles = needy::windows::app_data();
        let mut w = needy::windows::Windows::new();
        w.new_window("TaskManager", false).unwrap();
        let point = (1400.0, 800.0);
        let rects = |w: &needy::windows::Windows| -> Vec<(f32, f32, f32, f32)> {
            w.list()
                .iter()
                .filter(|x| x.state != State::Minimized)
                .map(|x| {
                    let r = window_screen_rect(&titles, &x.app, x.x, x.y, x.w, x.h);
                    (r.x, r.y, r.w, r.h)
                })
                .collect()
        };
        assert_eq!(
            needy::windows::topmost_containing(&rects(&w), point.0, point.1),
            Some(0),
            "один TaskManager — он и верхний"
        );

        w.new_window("Broadcast", false).unwrap();
        let top = needy::windows::topmost_containing(&rects(&w), point.0, point.1).expect("точка под окнами");
        assert_eq!(
            w.list()[top].app,
            "Broadcast",
            "тултип/стата TaskManager не должны доставаться из-под верхнего окна"
        );
    }

    #[test]
    fn dragged_windows_stay_between_sidebars() {
        let titles = needy::windows::app_data();
        let mut windows = needy::windows::Windows::new();
        for app in titles.keys() {
            windows.new_window(app, false).unwrap();
            for dx in [5000.0, -5000.0] {
                if !windows.move_window(app, dx, 0.0) {
                    continue;
                }
                let w = windows.get(app).unwrap();
                let r = window_screen_rect(&titles, app, w.x, w.y, w.w, w.h);
                assert!(
                    r.x >= scene::SIDE_BAR_W && r.x + r.w <= CANVAS_W - scene::SIDE_BAR_W,
                    "{app}: {r:?}"
                );
            }
        }
    }

    #[test]
    fn kakusinikuru_does_not_snap_webcam_while_it_covers_secret() {
        let icon = scene::shortcuts(&scene::main_scene())
            .into_iter()
            .find(|h| h.name == "himitu")
            .expect("ярлык himitu")
            .rect;
        let point = (icon.x + icon.w / 2.0, icon.y + icon.h / 2.0);
        let titles = needy::windows::app_data();
        let mut w = needy::windows::Windows::new();
        w.new_window("Webcam", false).unwrap();

        w.place_window("Webcam", 600.0, 900.0);
        let covered = {
            let wc = w.get("Webcam").unwrap();
            let r = window_screen_rect(&titles, "Webcam", wc.x, wc.y, wc.w, wc.h);
            assert!(r.contains(point), "сценарий: окно под курсором, {r:?} vs {point:?}");
            needy::windows::topmost_containing(&[(r.x, r.y, r.w, r.h)], point.0, point.1).is_some()
        };
        assert!(
            !kakusinikuru_snap(&mut w, icon, point, covered),
            "под окном ярлык не наведён"
        );
        let wc = w.get("Webcam").unwrap();
        assert_eq!((wc.x, wc.y), (600.0, 900.0), "окно не должно прыгать в (591, 852)");

        w.place_window("Webcam", 173.0, 568.0);
        let exposed = {
            let wc = w.get("Webcam").unwrap();
            let r = window_screen_rect(&titles, "Webcam", wc.x, wc.y, wc.w, wc.h);
            !r.contains(point)
        };
        assert!(exposed, "сценарий: ярлык виден");
        assert!(kakusinikuru_snap(&mut w, icon, point, false));
        let wc = w.get("Webcam").unwrap();
        assert_eq!(
            (wc.x, wc.y),
            (591.0, 852.0),
            "ярлык снова прячет вебку, как в оригинале"
        );
        assert_eq!((wc.w, wc.h), (716.0, 508.0), "ResetSize перед прыжком");
    }

    #[test]
    fn cursor_is_not_waiting_when_poketter_is_idle() {
        let idle = cursor::Hover {
            over_clickable: false,
            edge: None,
            waiting: cursor_waiting(false, true),
            denied: false,
        };
        assert_eq!(
            cursor::pick(idle),
            cursor::Kind::Default,
            "нет команды — обычная стрелка"
        );
        let after_action = cursor::Hover {
            over_clickable: true,
            edge: None,
            waiting: cursor_waiting(true, false),
            denied: false,
        };
        assert_eq!(
            cursor::pick(after_action),
            cursor::Kind::Hand,
            "уведомление висит, но ничего не грузится"
        );
        let loading = cursor::Hover {
            over_clickable: true,
            edge: None,
            waiting: cursor_waiting(true, true),
            denied: false,
        };
        assert_eq!(
            cursor::pick(loading),
            cursor::Kind::Hourglass,
            "реальное ожидание события/эффектов"
        );
    }

    #[test]
    fn tweet_photo_click_opens_viewer_but_mv_does_not() {
        assert_eq!(image_viewer_file("poke:img:yakiniku"), Some("yakiniku"));
        assert_eq!(image_viewer_file("poke:img:shibuya_SDIM1210"), Some("shibuya_SDIM1210"));
        assert_eq!(image_viewer_file("poke:img:"), None);
        assert_eq!(image_viewer_file("poke:img:MV_thumbnail"), None);
        assert_eq!(image_viewer_file("poke:mv"), None);
    }

    #[test]
    fn sidebar_badges_show_only_for_hinted_shortcuts() {
        let hints = vec!["OdekakeHarajuku".to_string(), "InternetPoketter".to_string()];
        let path = |n: &str| format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{n}/Badge");
        assert!(sidebar_badge_visible(&path("Odekake"), &hints, 0));
        assert!(sidebar_badge_visible(&path("internet"), &hints, 0));
        assert!(
            !sidebar_badge_visible(&path("Live"), &hints, 0),
            "Haishin не открывает ネタ"
        );
        assert!(!sidebar_badge_visible(&path("neru"), &hints, 0));
        assert!(
            !sidebar_badge_visible(&path("himitu"), &hints, 0),
            "у «ひみつのこと.txt» значков нет"
        );

        assert!(!sidebar_badge_visible(
            "Main Camera/MainCanvas/MainPanel/LoginShortCut/Badge",
            &hints,
            0
        ));

        assert!(sidebar_badge_visible(
            "WindowParent/Login/WindowBase/Nakami/login/badge",
            &hints,
            0
        ));
        assert!(sidebar_badge_visible(
            "Main Camera/MainCanvas/MainPanel/ShortCutParent/Live/Image",
            &hints,
            0
        ));
    }

    #[test]
    fn sidebar_badges_hidden_when_hints_empty() {
        let path = |n: &str| format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{n}/Badge");
        for name in [
            "Live",
            "asobu",
            "neru",
            "internet",
            "Odekake",
            "okusuri",
            "himitu",
            "nikki1",
            "taikenki1",
        ] {
            assert!(!sidebar_badge_visible(&path(name), &[], 0), "{name}: пустые hints");
            assert!(
                !sidebar_badge_visible(&path(name), &[], 80),
                "{name}: пустые hints при Yami 80"
            );
        }

        let hakkyo = "Main Camera/MainCanvas/MainPanel/HakkyoShortCutParent/internet/Badge";
        assert!(!sidebar_badge_visible(hakkyo, &[], 0));

        assert!(sidebar_badge_visible(
            "Main Camera/MainCanvas/MainPanel/ShortCutParent/internet/Image",
            &[],
            0
        ));
        assert!(sidebar_badge_visible(
            "WindowParent/Poketter/WindowBase/Nakami/badge",
            &[],
            0
        ));
    }

    #[test]
    fn sidebar_badges_follow_each_shortcut_actions() {
        let path = |n: &str| format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{n}/Badge");
        let cases = [
            ("Live", "Haishin", "InternetPoketter"),
            ("asobu", "EntameGame", "SleepToNight"),
            ("neru", "SleepToTwilight", "InternetYoutube"),
            ("internet", "Internet2ch", "OdekakeHarajuku"),
            ("Odekake", "OdekakeGisneyland", "InternetDeai"),
            ("okusuri", "OkusuriDaypassOverdose", "EntameGame"),
        ];
        for (name, own, other) in cases {
            assert!(
                sidebar_badge_visible(&path(name), &[own.to_string()], 0),
                "{name} ← {own}"
            );
            assert!(
                !sidebar_badge_visible(&path(name), &[other.to_string()], 0),
                "{name} ↛ {other}"
            );
        }

        assert!(!sidebar_badge_visible(
            &path("okusuri"),
            &["OkusuriPsyche".to_string()],
            79
        ));
        assert!(sidebar_badge_visible(
            &path("okusuri"),
            &["OkusuriPsyche".to_string()],
            80
        ));

        assert!(!sidebar_badge_visible(
            &path("himitu"),
            &["InternetPoketter".to_string()],
            0
        ));
    }

    #[test]
    fn bank_clip_follows_language_and_dark_angel() {
        use needy::stream::Lang;
        assert_eq!(bank_clip(Lang::Jp, false), "BankAnimation");
        assert_eq!(bank_clip(Lang::Ko, false), "BankAnimation_Kor");
        assert_eq!(bank_clip(Lang::Cn, false), "BankAnimation_Chn");
        assert_eq!(bank_clip(Lang::Tw, false), "BankAnimation_Chn");
        for l in [Lang::En, Lang::Ru, Lang::Fr, Lang::Sp, Lang::Vn, Lang::It, Lang::Ge] {
            assert_eq!(bank_clip(l, false), "BankAnimation_Eng", "{l:?}");
        }

        assert_eq!(bank_clip(Lang::Jp, true), "BankAnimation_B");
        assert_eq!(bank_clip(Lang::Ru, true), "BankAnimation_Eng_B");
    }

    #[test]
    fn wrist_bar_moves_200_up_and_back_in_3s() {
        assert_eq!(wrist_bar_offset(0.0), 0.0);
        assert!((wrist_bar_offset(1.0) - 66.667).abs() < 0.01);
        assert_eq!(wrist_bar_offset(3.0), 200.0);
        assert!((wrist_bar_offset(4.5) - 100.0).abs() < 0.01);
        assert_eq!(wrist_bar_offset(6.0), 0.0);

        assert!((wrist_bar_offset(10.0) - 133.333).abs() < 0.01);
    }

    #[test]
    fn bank_skip_waits_for_the_intro_and_leaves_missingwig_unskippable() {
        assert!(!bank_skip_due(true, false, 0.349));
        assert!(bank_skip_due(true, false, 0.350));
        assert!(bank_skip_due(true, false, 1.0));
        assert!(!bank_skip_due(false, false, 1.0));
        assert!(!bank_skip_due(true, true, 9.0));
    }

    #[test]
    fn bank_ad_lasts_like_action_haishin_start() {
        assert_eq!(bank_ad_duration(false), 15.0);

        assert_eq!(bank_ad_duration(true), 9.0);
    }

    #[test]
    fn closing_bank_stops_bank_bgm_and_restores_desktop_music() {
        assert!(bank_close_stops(Some("BANK_bank")));

        assert!(!bank_close_stops(Some("BGM_mainloop_kenjo")));
        assert!(!bank_close_stops(None));

        assert!(scenario_starts_with_stop_all("Ending_Sucide_haishin"));
        assert!(!scenario_starts_with_stop_all("Haishin_Happyend"));

        let mut ch = needy::audio::Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        ch.play_se("SE_gamePlay");
        ch.stop_all();
        ch.switch_bgm("BGM_wind");
        ch.play_se("SE_heartbeat");
        assert_eq!(ch.bgm.as_deref(), Some("BGM_wind"));
        assert_eq!(ch.se, vec!["SE_heartbeat".to_string()]);
    }

    #[test]
    fn pill_tekiryou_and_shake_match_sheet_view() {
        assert_eq!(pill_tekiryou("PillPuron"), Some(1));
        assert_eq!(pill_tekiryou("PillDypass"), Some(2));
        assert_eq!(pill_tekiryou("PillHipron"), Some(3));
        assert_eq!(pill_tekiryou("PillPuron_Horror"), None, "PronHorror не скрывает кнопки");

        assert_eq!(pill_shake_offset(0.0), 0.0);
        assert_eq!(pill_shake_offset(0.025), -5.0);
        assert_eq!(pill_shake_offset(0.05), -10.0);
        assert_eq!(pill_shake_offset(0.075), 0.0);
        assert_eq!(pill_shake_offset(0.1), 10.0);
        assert_eq!(pill_shake_offset(0.125), 5.0);
        assert_eq!(pill_shake_offset(0.2), -10.0, "второй повтор повторяет сдвиг");
        assert_eq!(pill_shake_offset(0.25), 10.0);
        assert_eq!(pill_shake_offset(0.3), 0.0, "после 300 мс лист на месте");
    }

    #[test]
    fn ordinary_windows_use_movable_object_drag_sfx() {
        let titles = needy::windows::app_data();
        assert_eq!((DRAG_START, DRAG_RELEASE), ("SE_pill_guiiin", "SE_poko"));
        for app in [
            "Asobu",
            "Internet",
            "Webcam",
            "TaskManager",
            "PillDypass",
            "PillPuron",
            "PillHipron",
            "PillHappa",
            "PillPsyche",
            "PillPuron_Horror",
            "Jine",
            "Poketter",
            "EgosaResult",
        ] {
            let mut windows = needy::windows::Windows::new();
            windows.new_window(app, false).unwrap();
            let audible = !matches!(app, "Jine" | "Poketter" | "EgosaResult");
            let mut drag = WindowDrag {
                app: app.into(),
                x: 10.0,
                y: 10.0,
                guiiin: false,
            };
            assert!(!drag.update(&mut windows, &titles, (10.0, 10.0)));
            assert_eq!(drag.update(&mut windows, &titles, (21.0, 15.0)), audible, "{app}");
            assert!(!drag.update(&mut windows, &titles, (31.0, 24.0)));
            assert_eq!(drag.guiiin, audible);
            windows.unmovable(app);
            drag.guiiin = false;
            assert!(!drag.update(&mut windows, &titles, (41.0, 32.0)));
        }
    }

    #[test]
    fn categories_come_from_asset_without_none() {
        let cats: Vec<&str> = manual_anims().categories.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(
            cats,
            ["normal", "sensitive", "emotion", "yami", "special", "action"],
            "как в AnimationCategoryVODataStore"
        );
        let normal: Vec<&str> = manual_anims()
            .keys
            .iter()
            .filter(|k| k.cat == "normal")
            .map(|k| k.id.as_str())
            .collect();
        assert_eq!(normal.len(), 14);
        assert!(normal.contains(&"stream_cho_su"));

        assert!(!normal.contains(&"Base"));
    }

    #[test]
    fn clicking_category_and_key_sets_animation_of_selected_row() {
        let mut m = m();
        m.create_child();
        m.select(0);
        m.text_mut().push_str("first");
        m.act("mh:cat:1", 0);
        assert_eq!(m.selected, 1);
        assert_eq!(m.pane, scene::ManualPane::Categories);
        m.act("mh:catid:0", 0);
        assert_eq!(m.pane, scene::ManualPane::Keys);
        assert_eq!(m.keys.len(), 14);
        let picked = m.keys[0].clone();
        m.act("mh:key:0", 0);
        assert_eq!(m.fields[1].anim, picked);
        assert_eq!(m.pane, scene::ManualPane::Choten);
        assert!(m.keys.is_empty());
        assert_eq!(m.fields[0].anim, "", "ключ ставится только выбранной строке");
    }

    #[test]
    fn history_is_reversed_and_return_clears_key() {
        let mut m = m();
        m.act("mh:catid:0", 0);
        let k0 = m.keys[0].clone();
        let k1 = m.keys[1].clone();
        m.act("mh:key:0", 0);
        m.act("mh:catid:0", 0);
        m.act("mh:key:1", 0);
        assert_eq!(m.history, vec![k0.clone(), k1.clone()]);
        m.act("mh:cat", 0);
        m.act("mh:hist", 0);
        assert_eq!(m.keys, vec![k1.clone(), k0], "история показывается с конца");
        m.act("mh:ret", 0);
        assert_eq!(m.field().anim, "");
        assert_eq!(m.pane, scene::ManualPane::Choten);

        m.act("mh:catid:0", 0);
        m.act("mh:close", 0);
        assert_eq!(m.pane, scene::ManualPane::Choten);
    }

    #[test]
    fn history_distinct_and_cap_follow_settings() {
        let mut m = m();
        for i in 0..20 {
            m.add_history(&format!("k{i}"));
        }
        assert_eq!(m.history.len(), 15, "не больше 15");
        assert_eq!(m.history.first().map(String::as_str), Some("k5"));
        assert_eq!(m.history.last().map(String::as_str), Some("k19"));
        m.add_history("k10");
        assert_eq!(m.history.len(), 15);
        assert_eq!(
            m.history.iter().filter(|k| *k == "k10").count(),
            2,
            "баг оригинала: повторный ключ остаётся в списке"
        );
    }

    #[test]
    fn readline_walks_readable_fields_and_shows_end_card() {
        let mut m = m();
        m.text_mut().push_str("one_two<br>three");
        m.create_child();
        m.create_child();
        m.text_mut().push_str("second");
        assert_eq!(m.readable(), vec![0, 2]);
        m.act("mh:next", 10);
        assert_eq!(m.full, "one\ntwo\nthree");
        assert!(!m.ended);
        m.act("mh:next", 20);
        assert_eq!(m.full, "second");
        m.act("mh:next", 30);
        assert!(m.ended, "кончились строки → ShowEndView");
        m.act("mh:replay", 40);
        assert!(!m.ended && m.now == -1 && m.full.is_empty());
    }

    #[test]
    fn anim_plays_with_line_and_rewind_returns_choten() {
        let mut m = m();
        m.text_mut().push_str("hi");
        m.act("mh:catid:0", 0);
        let key = m.keys[0].clone();
        m.act("mh:key:0", 0);
        m.act("mh:next", 120);
        assert_eq!(m.playing_anim, key);
        assert_eq!(m.anim_t0, 2.0);
        m.act("mh:replay", 300);
        assert_eq!(m.playing_anim, "", "ChotenAnimation(stream_cho_akaruku)");
        assert_eq!(m.anim_t0, 5.0);
    }

    #[test]
    fn input_fields_create_delete_and_are_followed_by_cursor() {
        let mut m = m();
        m.text_mut().push_str("a");
        m.create_child();
        assert_eq!(m.fields.len(), 2);
        assert_eq!(m.selected, 1);
        m.text_mut().push_str("b");
        m.act("mh:enter", 0);
        assert_eq!(m.fields.len(), 3);
        assert_eq!(m.selected, 2);
        m.act("mh:del", 0);
        assert_eq!(m.fields.len(), 2);
        assert_eq!(m.selected, 1);
        m.act("mh:del", 0);
        assert_eq!(m.fields.len(), 2);
        m.act("mh:enter", 0);
        m.text_mut().clear();
        assert_eq!(m.fields.len(), 3);
        m.act("mh:up", 0);
        m.act("mh:del", 0);
        assert_eq!(m.fields.len(), 3);
    }

    #[test]
    fn speed_and_gb_reset_like_new_window() {
        let mut m = m();
        m.text_mut().push_str("x");
        m.act("mh:speed", 0);
        m.act("mh:speed", 0);
        assert_eq!(m.speed, 2);
        m.act("mh:gb", 0);
        assert!(m.gb);
        m.act("mh:reset", 0);
        assert_eq!(m.speed, 2, "Settings.haishinSpeed переживает переоткрытие");
        assert_eq!(m.fields.len(), 1);
        assert!(m.fields[0].text.is_empty());
        assert!(!m.gb);
        assert_eq!(m.now, -1);
    }

    #[test]
    fn subtitle_typing_speed_matches_show_jimaku() {
        let mut m = m();
        m.full = "abcd".into();
        m.t0 = 0;
        assert_eq!(m.subtitle(3), "a", "0.05 с/знак");
        assert_eq!(m.subtitle(12), "abcd");
        m.speed = 1;
        assert_eq!(m.subtitle(2), "ab", "0.02 с/знак");
        m.speed = 2;
        assert_eq!(m.subtitle(0), "abcd", "一瞬 — сразу");
    }

    #[test]
    fn jine_hold_matches_add_history_delay() {
        use needy::stream::Lang;
        assert_eq!(jine_hold_ms("abc", Lang::En), 3 * 120);
        assert_eq!(jine_hold_ms("abc", Lang::Ru), 3 * 120);
        assert_eq!(jine_hold_ms("あいう", Lang::Jp), 3 * 180);
        assert_eq!(jine_hold_ms("가나다", Lang::Ko), 3 * 200);
        assert_eq!(jine_hold_ms("abc", Lang::Tw), 3 * 200);
        assert_eq!(jine_hold_ms("", Lang::Ru), 0);

        use needy::stream::Lang::*;
        let token = "\u{1}line:Day0_JINE002";
        let cn = needy::scene::jine_line_text_lang("Day0_JINE002", Cn);
        assert!(!cn.is_empty());
        for lang in [Cn, Ko, Tw] {
            assert_eq!(jine_delay_ms(token, lang), cn.encode_utf16().count() as u32 * 200);
        }
        assert_eq!(jine_delay_ms(token, Ru), jine_delay_ms(token, En));
        assert_eq!(jine_delay_ms("💫", Ru), 240);

        assert!(jine_click_skips(true, false));
        assert!(!jine_click_skips(true, true));
        assert!(!jine_click_skips(false, false));
    }

    #[test]
    fn desktop_icon_hints_follow_shortcut_runtime_state() {
        let mut g = Game::new();
        let hit = |app: &str, name: &str| scene::Hit {
            name: name.into(),
            app: app.into(),
            rect: scene::Rect {
                x: 10.0,
                y: 20.0,
                w: 80.0,
                h: 90.0,
            },
            on_taskbar: false,
        };
        let new_neta = scene::sys_text("System_NewNeta").expect("System_NewNeta");
        let pills = hit("Pills", "okusuri");
        g.neta.got_alpha.insert(("Angel", 5));
        assert!(desktop_hint(&g, &pills, &[]).is_none());
        g.neta.used_alpha.insert(("Angel", 5));
        let blocked = desktop_hint(&g, &pills, &["OkusuriDaypassModerate".into()]).unwrap();
        let original = scene::tooltip_by_id("Tooltip_Angel").unwrap();
        assert_eq!(blocked.rect, pills.rect);
        assert_eq!(
            (blocked.body, blocked.speaker, blocked.icon),
            (original.body, original.speaker, original.icon)
        );

        let t = desktop_hint(&g, &hit("Asobu", "asobu"), &["EntameGame".into()]).expect("новая идея");
        assert_eq!(t.body, new_neta);
        assert_eq!(
            t.rect,
            scene::Rect {
                x: 10.0,
                y: 20.0,
                w: 80.0,
                h: 90.0
            },
            "подсказка на прямоугольнике ярлыка"
        );
        assert!(
            desktop_hint(&g, &hit("Asobu", "asobu"), &["OdekakeUeno".into()]).is_none(),
            "чужая идея не подсвечивает ярлык"
        );

        g.status.set(StatusType::DayPart, 0);
        let t = desktop_hint(&g, &hit("NetaChoose", "Live"), &[]).expect("днём стрим закрыт");
        assert_eq!(
            t.body,
            scene::sys_text("System_CollectNeta").expect("System_CollectNeta")
        );
        g.status.set(StatusType::DayPart, 1);
        assert_eq!(desktop_hint(&g, &hit("NetaChoose", "Live"), &[]).unwrap().body, t.body);

        g.status.set(StatusType::DayPart, 2);
        assert!(
            desktop_hint(&g, &hit("NetaChoose", "Live"), &[]).is_none(),
            "ночью ярлык доступен без подсказки"
        );

        g.flags.kyuusi_count = 1;
        let t = desktop_hint(&g, &hit("NetaChoose", "Live"), &[]).expect("перерыв");
        assert_eq!(
            t.body,
            scene::tooltip_by_id("tooltip_kyuusi").expect("tooltip_kyuusi").body,
            "`tooltip_kyuusi` важнее доступности"
        );
        assert!(desktop_hint(&g, &hit("@start", "StartButton"), &[]).is_none());
    }

    #[test]
    fn desktop_hint_at_picks_the_topmost_shortcut() {
        let g = Game::new();
        let hints = vec!["EntameGame".to_string(), "InternetPoketter".to_string()];
        let lower = scene::Hit {
            name: "asobu".into(),
            app: "Asobu".into(),
            rect: scene::Rect {
                x: 0.0,
                y: 0.0,
                w: 100.0,
                h: 100.0,
            },
            on_taskbar: false,
        };
        let upper = scene::Hit {
            name: "internet".into(),
            app: "Internet".into(),
            rect: scene::Rect {
                x: 20.0,
                y: 20.0,
                w: 40.0,
                h: 40.0,
            },
            on_taskbar: false,
        };
        let t = desktop_hint_at(&g, &[lower, upper], (25.0, 25.0), &hints).expect("верхний ярлык");
        assert_eq!(t.rect.x, 20.0, "побеждает верхний ярлык, а не asobu под ним");
    }

    #[test]
    fn action_tooltip_shows_stat_deltas() {
        let g = Game::new();
        let v = action_tooltip(&g, "EntameGame").expect("кнопка «Игры»");
        assert!(!v.action.is_empty());
        assert!(
            !v.command.is_empty() && !v.description.is_empty(),
            "ActionNakami/Description"
        );
        let stress = v
            .main_diffs
            .iter()
            .find(|d| d.name == scene::status_label(StatusType::Stress).unwrap())
            .expect("Stress");
        assert_eq!(stress.delta, -4, "StressDelta EntameGame");
        let love = v
            .main_diffs
            .iter()
            .find(|d| d.name == scene::status_label(StatusType::Love).unwrap())
            .expect("Love");
        assert_eq!(love.delta, 2, "FavorDelta EntameGame");

        assert!(action_tooltip(&g, "open:Keijiban").is_none());
    }

    #[test]
    fn action_tooltip_uses_prefab_status_layout() {
        let g = Game::new();
        let v = action_tooltip(&g, "EntameGame").expect("кнопка «Игры»");
        let items = scene::status_tooltip_layout(
            &v,
            scene::Rect {
                x: 0.0,
                y: 0.0,
                w: 1920.0,
                h: 1080.0,
            },
            false,
        );
        let root = items
            .iter()
            .find(|i| i.path == "/StatusTooltip2D")
            .expect("корень StatusTooltip2D");
        assert!(
            (root.rect.w - 600.0).abs() < 0.5 && (root.rect.h - 826.35).abs() < 0.5,
            "{:?}",
            root.rect
        );
        assert!(
            !items.iter().any(|i| i.path.ends_with("/ActionName")),
            "ActionName m_IsActive=0"
        );
        assert!(items.iter().any(|i| i.path.ends_with("/ActionNakami")), "имя команды");
        assert!(items.iter().any(|i| i.path.ends_with("/Description")), "описание");
        assert!(
            items
                .iter()
                .any(|i| i.path.contains("/main/") && i.path.ends_with("/StatusName")),
            "строки статусов"
        );
        assert!(
            items
                .iter()
                .any(|i| i.path.ends_with("/TimeArrows") || i.path.ends_with("/Before")),
            "время суток"
        );

        assert!(
            items
                .iter()
                .any(|i| i.path.contains("/main/") && i.path.ends_with("/Icon")),
            "иконка MainStatusdiff"
        );
        assert!(
            items
                .iter()
                .any(|i| i.path.contains("/diff/") && i.path.ends_with("/StatusName")),
            "строка счётчика"
        );
        assert!(
            !items
                .iter()
                .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())),
            "пустые строки скрыты"
        );
    }

    #[test]
    fn chip_tooltip_lists_follower_diff_and_bonuses() {
        let mut g = Game::new();
        g.status.set(StatusType::RenzokuHaishinCount, 1);
        g.status.set(StatusType::Harumagedo, 5);
        let v = chip_tooltip(&g, "ASMR", 1).expect("плашка ASMR 1");
        assert!(!v.action.is_empty());
        let f = v.follower.expect("FollowerDelta");
        assert_eq!(f.arrows, "↑↑", "FollowerDelta 10 → две стрелки");
        let ratios: Vec<&str> = f.bonuses.iter().map(|(_, r)| r.as_str()).collect();
        assert!(ratios.contains(&"×2"), "連続配信 ×2: {:?}", f.bonuses);
        assert!(!ratios.contains(&"×1.2"), "SNS-бонус не взят: {:?}", f.bonuses);
        assert!(ratios.contains(&"×0.95"), "はるまげ度 → 0.95: {:?}", f.bonuses);
        assert!(chip_tooltip(&g, "ASMR", 99).is_none());
    }
}

#[cfg(test)]
mod jine_notify_tests {
    use super::*;

    #[test]
    fn unread_jine_survives_frames_and_fifth_ignored_turn_ends_the_route() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.status.set(StatusType::DayPart, 0);
        let (mut msgs, mut births, mut part) = (vec![], vec![], None);
        for turn in 0..=5 {
            for id in ["Day0_JINE026", "Day0_JINE027"] {
                push_jine_msg_at(
                    &mut g,
                    &mut msgs,
                    &mut births,
                    &mut part,
                    0,
                    true,
                    format!("\u{1}line:{id}"),
                    turn as f64,
                );
            }
            g.windows.new_window("TaskManager", false);
            for _ in 0..60 {
                g.notifications.sync_windows(&g.windows);
            }
            assert_eq!(g.notifications.len(), 2);
            if turn == 0 {
                g.windows.new_window("Jine", false);
                g.notifications.sync_windows(&g.windows);
                assert!(g.notifications.is_empty());
            }
            assert!(g.confirm_action("InternetYoutube"));
            assert_eq!(g.midokumushi, turn);
            if turn > 0 {
                assert!(g
                    .tweet_queue
                    .iter()
                    .any(|t| t.0 == format!("Tweet_Midokumushi{turn:03}")));
            }
            assert_eq!(g.flags.now_ending, turn == 5);
            if turn < 5 {
                g.shoot_all_tweets();
                let mut notes = std::mem::take(&mut g.notifications);
                let id = notes.list()[0].id;
                let click = notes.click(id, &mut g).unwrap();
                g.notifications = notes;
                assert_eq!(click.events, ["TimePassing1"]);
                for event in g.run_time_passing_event(1) {
                    if event == "DayPassing" {
                        g.day_passing();
                    }
                }
                assert!(g.commands_enabled && !g.moved);
            }
        }
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jine"));
    }

    #[test]
    fn ame_message_notifies_only_when_jine_closed() {
        let mut g = Game::new();
        let (mut msgs, mut births) = (vec![], vec![]);
        let mut part = None;
        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            true,
            "привет".into(),
            10.0,
        );
        assert_eq!(g.notifications.len(), 1, "закрытое JINE — плашка");
        assert_eq!(
            g.notifications.list()[0].kind,
            needy::notifications::Kind::App("Jine".into())
        );
        assert_eq!(g.notifications.list()[0].text, "привет");
        assert_eq!(msgs.len(), 2, "сепаратор daypart + сообщение");
        assert_eq!(births, vec![10.0, 10.0], "у каждой ячейки своё время рождения");
        assert_eq!(g.notifications.take_sounds(), vec!["SE_jine_recieve"]);

        g.windows.new_window("Jine", false);
        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            true,
            "второе".into(),
            11.0,
        );
        assert!(g.notifications.is_empty(), "открытие JINE убирает предыдущую плашку");
        assert!(g.windows.is_app_active("Jine"));
        assert_eq!(
            g.notifications.take_sounds(),
            vec!["SE_jine_recieve"],
            "звук прихода остаётся"
        );

        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            false,
            "ответ".into(),
            12.0,
        );
        assert!(g.notifications.is_empty(), "от игрока — без плашки");
        assert!(g.notifications.take_sounds().is_empty(), "и без звука прихода");
    }

    #[test]
    fn minimized_jine_restores_and_dismisses_its_preview_on_delivery() {
        let mut g = Game::new();
        g.windows.new_window("Jine", false);
        g.windows.minimize("Jine");
        assert!(!g.windows.is_app_open("Jine"));
        let (mut msgs, mut births) = (vec![], vec![]);
        let mut part = None;
        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            true,
            "свернуто".into(),
            1.0,
        );
        assert_eq!(msgs.last(), Some(&(true, "свернуто".into())));
        assert_eq!(g.notifications.take_sounds(), ["SE_jine_recieve"]);
        assert!(g.windows.is_app_active("Jine"));
        assert!(g.notifications.is_empty(), "повторное добавление окна снимает плашку");
        g.windows.close_app("Jine");
        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            true,
            "закрыто".into(),
            2.0,
        );
        assert_eq!(g.notifications.len(), 1);
        assert_eq!(g.notifications.list()[0].text, "закрыто");
    }

    #[test]
    fn notifier_text_resolves_line_tokens_and_skips_stamps() {
        let id = "Day0_JINE002";
        let expected =
            needy::scene::strip_rich(&needy::scene::jine_line_text_lang(id, needy::settings::current_lang()));
        assert!(!expected.is_empty(), "строка есть в data/line.json");
        let mut g = Game::new();
        let (mut msgs, mut births) = (vec![], vec![]);
        let mut part = None;
        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            true,
            format!("\u{1}line:{id}"),
            1.0,
        );
        assert_eq!(
            g.notifications.list().last().unwrap().text,
            expected.replace('\r', "\n")
        );

        let mut g = Game::new();
        let (mut msgs, mut births) = (vec![], vec![]);
        let mut part = None;
        push_jine_msg_at(
            &mut g,
            &mut msgs,
            &mut births,
            &mut part,
            0,
            true,
            "\u{1}stamp:ok_5.png".into(),
            1.0,
        );
        assert_eq!(g.notifications.len(), 0, "стикер не даёт пустую плашку");
        assert!(jine_notify_text("\u{1}stamp:ok_5.png").is_none());
        assert!(jine_notify_text("\u{1}day:3").is_none());
        assert_eq!(jine_notify_text("простой текст").as_deref(), Some("простой текст"));
    }
}

#[cfg(test)]
mod gallery_tests {
    use super::*;

    fn hit(action: &str, x: f32, y: f32, w: f32, h: f32) -> scene::ActionHit {
        scene::ActionHit {
            action: action.into(),
            rect: scene::Rect { x, y, w, h },
        }
    }

    #[test]
    fn omake_gallery_cursor_follows_hits_and_viewer() {
        let hits = vec![
            hit("omake:pic:a", 10.0, 10.0, 50.0, 40.0),
            hit("omake:continue", 0.0, 100.0, 100.0, 20.0),
        ];
        assert_eq!(
            gallery_cursor(&hits, false, (200.0, 200.0)),
            cursor::Kind::Default,
            "пустое место — стрелка"
        );
        assert_eq!(
            gallery_cursor(&hits, false, (20.0, 20.0)),
            cursor::Kind::Hand,
            "над артом — рука"
        );
        assert_eq!(
            gallery_cursor(&hits, false, (90.0, 110.0)),
            cursor::Kind::Hand,
            "над Continue — рука"
        );

        assert_eq!(gallery_cursor(&hits, true, (900.0, 700.0)), cursor::Kind::Hand);
    }
}

#[cfg(test)]
mod poem_tests {
    use super::*;

    #[test]
    fn skip_completes_poem_and_blocks_further_skip() {
        let mut p = PoemShow::new("интернет".into(), 10.0, true);

        assert_eq!(needy::poem::frame(&p.text, (10.5 - p.t0) as f32).chars, 0);
        assert!(poem_finish(&mut p, 10.5));

        let f = needy::poem::frame(&p.text, (10.5 - p.t0) as f32);
        assert!(f.done);
        assert_eq!(f.chars, needy::poem::units(&p.text));

        p.clean_t0 = Some(11.0);
        assert!(!poem_finish(&mut p, 12.0));
        assert_eq!(p.clean_t0, Some(11.0));
    }

    #[test]
    fn poem_runs_to_end_without_hanging() {
        let text = needy::poem::text(
            needy::master::system_text_cached(),
            "Ending_Megaten_System001",
            needy::settings::current_lang(),
        );
        assert!(!text.is_empty());
        let mut t = 0.0f32;
        let mut f = needy::poem::frame(&text, t);
        let d = needy::poem::duration(&text);
        while !f.done && t < d + 1.0 {
            t += 0.1;
            f = needy::poem::frame(&text, t);
        }
        assert!(f.done, "поэма не завершилась за {d} с");
        assert_eq!(f.chars, needy::poem::units(&text));
        let mut c = needy::poem::clean_frame(0.0);
        let mut ct = 0.0f32;
        while !c.done && ct < needy::poem::CLEAN_FADE + 1.0 {
            ct += 0.1;
            c = needy::poem::clean_frame(ct);
        }
        assert!(c.done && c.canvas == 0.0, "CleanPoem не завершился");
    }

    #[test]
    fn second_poem_starts_after_the_first() {
        let t = needy::master::system_text_cached();
        let p1 = needy::poem::text(t, "Ending_KowaiInternet_Day4_Poem1", needy::settings::current_lang());
        let p2 = needy::poem::text(t, "Ending_KowaiInternet_Day4_Poem2", needy::settings::current_lang());
        assert!(!p1.is_empty() && !p2.is_empty());
        assert!(needy::poem::duration(&p1) > needy::poem::duration(&p2));

        let mut q = std::collections::VecDeque::from([p1.clone(), p2.clone()]);
        assert_eq!(q.pop_front().as_deref(), Some(p1.as_str()));
        assert_eq!(q.pop_front().as_deref(), Some(p2.as_str()));
    }

    #[test]
    fn lastend_dialogs_localize_and_bind_buttons() {
        let txt = |path: &str, t: &str| scene::Item {
            path: path.into(),
            rect: SRect {
                x: 0.0,
                y: 0.0,
                w: 10.0,
                h: 10.0,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: t.into(),
                size: 24.0,
                color: [0.0; 4],
                align: 0,
            },
        };
        let mut items = vec![
            txt("WindowBase/sayonalastDialog/Body/Text (TMP)", "ありがとう。"),
            txt(
                "WindowBase/sayonalastDialog/Body/ButtonRoot/ConfirmButton/Text (TMP)",
                "ＯＫ",
            ),
            txt(
                "WindowBase/sayonalastDialog/Body/ButtonRoot/CloseButton/Text (TMP)",
                "キャンセル",
            ),
        ];
        localize_dialog("sayonalastDialog", &mut items);
        let got = |i: usize| match &items[i].kind {
            Kind::Text { text, .. } => text.clone(),
            _ => unreachable!(),
        };
        assert_eq!(got(0), "あと戻りできません");
        assert_eq!(Some(got(1)), scene::sys_text("Dialog_OK"));
        assert_eq!(Some(got(2)), scene::sys_text("Dialog_Cancell"));

        let mut last = vec![txt("WindowBase/LastEnd/Body/Text (TMP)", "タイトルに戻りますか？")];
        localize_dialog("LastEnd", &mut last);
        let last_text = match &last[0].kind {
            Kind::Text { text, .. } => text.clone(),
            _ => unreachable!(),
        };
        assert_eq!(Some(last_text), scene::sys_text("adieuDialog"));

        let mut items = vec![scene::Item {
            path: "WindowBase/sayonalastDialog/Body/ButtonRoot/ConfirmButton".into(),
            rect: SRect {
                x: 500.0,
                y: 100.0,
                w: 200.0,
                h: 40.0,
            },
            alpha: 1.0,
            kind: Kind::Image {
                sprite: None,
                color: [1.0; 4],
                sliced: false,
            },
        }];
        let mut hits = vec![];
        lastend_buttons("sayonalastDialog", &mut items, &mut hits);
        assert!(hits.iter().any(|h| h.action == "lastend:ok"));
        let cancel = hits.iter().find(|h| h.action == "lastend:cancel").expect("Отмена");
        assert!(items.iter().any(|i| i.path == "lastend/cancel"));
        assert!(items.iter().any(|i| i.path == "lastend/cancel/text"));
        assert_eq!(cancel.rect.w, 200.0);

        let mut items = vec![
            scene::Item {
                path: "WindowBase/LastEnd/Body/ButtonRoot/ConfirmButton".into(),
                rect: SRect {
                    x: 500.0,
                    y: 100.0,
                    w: 200.0,
                    h: 40.0,
                },
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: None,
                    color: [1.0; 4],
                    sliced: false,
                },
            },
            scene::Item {
                path: "WindowBase/LastEnd/Body/ButtonRoot/CloseButton".into(),
                rect: SRect {
                    x: 270.0,
                    y: 100.0,
                    w: 200.0,
                    h: 40.0,
                },
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: None,
                    color: [1.0; 4],
                    sliced: false,
                },
            },
        ];
        let mut hits = vec![];
        lastend_buttons("LastEnd", &mut items, &mut hits);
        assert!(hits.iter().any(|h| h.action == "lastend:cancel"));
        assert_eq!(items.len(), 2, "синтетическая кнопка не добавляется");
    }
}

#[cfg(test)]
mod boot_tests {
    use super::*;

    #[test]
    fn welcome_flip_keeps_the_avatar_center_and_separator_fixed() {
        let template = scene::bios_scene();
        for (new_game, elapsed, width, sprite) in [
            (true, 0, 102.0, "icon_ame.png"),
            (true, 100, 25.5, "icon_ame.png"),
            (true, 200, 0.0, "icon_cho.png"),
            (true, 300, 76.5, "icon_cho.png"),
            (true, 400, 102.0, "icon_cho.png"),
            (false, 100, 102.0, "icon_cho.png"),
        ] {
            let mut roots = template.clone();
            scene::set_active(&mut roots, "Login", true);
            scene::set_alpha(&mut roots, "Login", 1.0);
            scene::set_alpha(&mut roots, "Welcome", 1.0);
            prepare_welcome(&mut roots, elapsed, new_game);
            let items = scene::draw_list(&roots, Some("Welcome"));
            let icon = items
                .iter()
                .find(|it| it.path.ends_with("/Welcome/data/Image"))
                .unwrap();
            assert_eq!(icon.sprite().unwrap().png, sprite);
            assert_eq!(
                (icon.rect.w, icon.rect.h, icon.rect.x + width / 2.0),
                (width, 102.0, 1113.0)
            );
            let line = items.iter().find(|it| it.path.ends_with("/Welcome/Image")).unwrap();
            assert_eq!(line.sprite().unwrap().png, "__solid");
            assert_eq!(
                (line.rect.x, line.rect.y, line.rect.w, line.rect.h),
                (959.0, 340.0, 2.0, 400.0)
            );
        }
        assert_eq!((welcome_duration(false), welcome_duration(true)), (1100, 1500));
    }

    #[test]
    fn boot_unlocks_and_slot_actions_match_current_save() {
        let mut settings = needy::settings::Settings::default();
        let empty = std::env::temp_dir().join(format!("empty-slot-{}", std::process::id()));
        for unlocked in [false, true] {
            if unlocked {
                settings.mita_end = needy::boot::ENDING_TYPES.iter().map(|id| id.to_string()).collect();
            }
            let (mut boot, info) = needy::boot::start(&settings, &empty);
            boot.accept();
            let mut menu = boot.choose_slot(1).unwrap();
            menu.new_account_button = unlocked;
            let mut roots = scene::bios_scene();
            scene::set_active(&mut roots, "Login", true);
            prepare_login(&mut roots, &info, Some(&menu), true);
            let items = scene::draw_list(&roots, Some("Login"));
            for suffix in ["/ChooseUser/data0/Image", "/Login/hint/Text (TMP)", "/ChooseDay/tensei"] {
                assert_eq!(items.iter().any(|i| i.path.ends_with(suffix)), unlocked, "{suffix}");
            }
            assert!(items.iter().any(|i| i.path.ends_with("/Dropdown/Label")
                && matches!(&i.kind, Kind::Text { text, .. } if text == &scene::day_text(1, false))));
            if unlocked {
                assert!(items.iter().any(|i| i.path.ends_with("/data0/Text (TMP)")
                    && matches!(&i.kind, Kind::Text { text, .. } if text == "Data0")));
            }
        }
    }

    fn bios_dropdown_rect() -> SRect {
        let mut roots = scene::bios_scene();

        scene::set_active(&mut roots, "Login", true);
        let items = scene::draw_list_ex(&roots, Some("Login"), false);
        items
            .iter()
            .find(|i| i.path.ends_with("/Dropdown"))
            .expect("Dropdown в BiosToLoad")
            .rect
    }

    #[test]
    fn dropdown_scrolls_by_rows_and_fits_the_screen() {
        let r = bios_dropdown_rect();
        assert_eq!((r.w, r.h), (300.0, 60.0), "кнопка TMP_Dropdown 300×60");

        let all: Vec<u32> = (2..=30).rev().chain([1]).collect();
        assert_eq!(dd_visible_rows(all.len()), 8, "Template 400 px ÷ Item 48 px");
        assert_eq!(dd_max_scroll(all.len()), 22.0 * DD_ROW_H);

        assert_eq!(dd_start(0.0, all.len()), 0);
        assert_eq!(dd_start(dd_max_scroll(all.len()), all.len()), 22);
        assert_eq!(dd_start(10_000.0, all.len()), 22, "дальше предела не листается");
        let start = dd_start(dd_max_scroll(all.len()), all.len());
        assert_eq!(&all[start..], &[8, 7, 6, 5, 4, 3, 2, 1]);

        let list = dd_list_rect(r, all.len());
        assert!(list.y >= 0.0, "низ списка {} за экраном", list.y);
        assert_eq!(list.y + list.h, r.y + 2.0, "смещение Template относительно кнопки");
        assert!(list.y + list.h <= CANVAS_H);
    }

    #[test]
    fn dropdown_click_selects_day_2_after_scroll() {
        let r = bios_dropdown_rect();
        let days: Vec<u32> = (2..=30).rev().chain([1]).collect();
        let scroll = dd_max_scroll(days.len());
        let start = dd_start(scroll, days.len());

        for (i, d) in days.iter().enumerate().skip(start).take(dd_visible_rows(days.len())) {
            let row = dd_row_rect(r, i - start);
            let hit = dd_day_at(&days, scroll, r, (row.x + row.w / 2.0, row.y + row.h / 2.0));
            assert_eq!(hit, Some(*d), "строка {} (день {d})", i - start);
        }

        let day2_row = dd_row_rect(r, dd_visible_rows(days.len()) - 2);
        assert_eq!(
            dd_day_at(&days, scroll, r, (day2_row.x + 1.0, day2_row.y + 1.0)),
            Some(2)
        );

        assert_eq!(dd_day_at(&days, scroll, r, (r.x - 5.0, r.y + 5.0)), None);
        assert_eq!(dd_day_at(&days, scroll, r, (r.x + 5.0, r.y + r.h + 5.0)), None);

        let chosen = days.iter().position(|d| *d == 2).unwrap();
        let s = dd_scroll_to_show(chosen, days.len());
        let st = dd_start(s, days.len());
        assert!((st..st + dd_visible_rows(days.len())).contains(&chosen));
        assert_eq!(dd_scroll_to_show(0, days.len()), 0.0, "верхний день — без сдвига");
    }

    #[test]
    fn load_opens_basic_windows_and_sets_ame_clip() {
        let clips = needy::anim::load();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 21);

        g.windows.new_window("Poketter", false);
        let clip = load_scene_windows(&mut g, &mut |_n| 0);
        assert!(g.windows.is_app_open("Webcam"), "веб-камера открыта после загрузки");
        assert!(g.windows.is_app_open("TaskManager"), "диспетчер задач открыт");
        assert!(
            !g.windows.is_app_open("Poketter"),
            "окна прошлой игры закрыты (`CleanOnLoad`)"
        );
        assert!(clip.starts_with("stream_ame_"), "клип Аме: {clip}");
        assert!(clips.contains_key(&clip), "клип есть в anims.json");

        let mut h = Game::new();
        h.flags.is_horror = true;
        let hc = load_scene_windows(&mut h, &mut |_n| 0);
        assert!(h.windows.is_app_open("Webcam") && !h.windows.is_app_open("TaskManager"));
        assert!(clips.contains_key(&hc));
    }

    #[test]
    fn autosave_skips_loaded_day_then_writes_next() {
        assert!(!autosave_needed(20, 20));
        assert!(!autosave_needed(21, 21));

        assert!(autosave_needed(21, 20));
        assert!(autosave_needed(22, 20));

        assert!(!autosave_needed(31, 30));
        assert!(autosave_needed(1, -1), "новая игра сохраняет день 1");
    }
}

#[cfg(test)]
mod mem_tests {
    use super::*;

    fn set(v: &[&str]) -> HashSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn dummy_audio() -> Audio {
        Audio {
            catalog: vec![],
            loaded: HashMap::new(),
            ctx: None,
            pending_bgm: None,
            bgm_decoder: None,
            channels: needy::audio::Channels::default(),
            bgm_vol: 1.0,
            se_vol: 1.0,
            se_last: HashMap::new(),
            looping_se: HashSet::new(),
            keep_audio: false,
            fx: needy::audio::AudioFx::default(),
        }
    }

    #[test]
    fn stopping_pending_bgm_disconnects_decoder_before_completion() {
        for stop in 0..3 {
            let mut a = dummy_audio();
            a.catalog.push(needy::audio::Sound {
                id: "bgm".into(),
                file: String::new(),
                category: "BGM".into(),
            });
            a.channels.bgm = Some("bgm".into());
            let (tx, rx) = std::sync::mpsc::channel();
            a.pending_bgm = Some(("bgm".into(), true, rx));
            match stop {
                0 => a.stop_by_type("bgm"),
                1 => a.stop(),
                _ => a.stop_all(),
            }
            assert!(a.pending_bgm.is_none());
            assert!(a.channels.bgm.is_none());
            assert!(tx.send(vec![0.5; 4].into()).is_err());
            a.evict_se(0.0);
            assert!(a.loaded.is_empty());
            assert!(a.ctx.is_none());
        }
    }

    #[test]
    fn stopping_other_bgm_keeps_pending_track_and_poll_does_not_wait() {
        let mut a = dummy_audio();
        a.keep_audio = true;
        a.catalog.push(needy::audio::Sound {
            id: "other".into(),
            file: String::new(),
            category: "BGM".into(),
        });
        a.channels.bgm = Some("bgm".into());
        let (tx, rx) = std::sync::mpsc::channel();
        a.pending_bgm = Some(("bgm".into(), true, rx));
        a.stop_by_type("other");
        a.evict_se(0.0);
        assert!(a.pending_bgm.is_some());
        assert_eq!(a.channels.bgm.as_deref(), Some("bgm"));
        drop(tx);
        a.evict_se(0.0);
        assert!(a.pending_bgm.is_none());
    }

    #[test]
    fn budget_evicts_unused_textures_and_keeps_used_and_pinned() {
        let mut c = TexCache::new();
        c.insert_sized("old".into(), None, TEX_MAX_BYTES);
        c.insert_sized("used".into(), None, 100);
        c.insert_sized("pin".into(), None, 100);
        for _ in 0..600 {
            c.tick();
        }
        let plan = c.evict_plan(&set(&["used"]), &set(&["pin"]));
        assert_eq!(plan, vec!["old".to_string()], "только старая неиспользуемая");
        let evicted = c.finish_frame(set(&["used"]), &set(&["pin"]));
        assert_eq!(evicted, 1);
        assert!(c.map.contains_key("used") && c.map.contains_key("pin"));
        assert!(!c.map.contains_key("old"));
        assert_eq!(c.total_bytes(), 200, "байты выгруженной учтены");
    }

    #[test]
    fn touched_texture_is_last_to_be_evicted() {
        let mut c = TexCache::new();
        c.insert_sized("a".into(), None, TEX_MAX_BYTES);
        c.insert_sized("b".into(), None, 10);
        for _ in 0..3 {
            c.tick();
        }
        c.touch("a");
        for _ in 0..3 {
            c.tick();
        }
        assert_eq!(c.evict_plan(&HashSet::new(), &HashSet::new()), vec!["b"]);
    }

    #[test]
    fn drawn_texture_stays_cached_between_animation_cycles() {
        let mut c = TexCache::new();
        c.insert_sized("avatar".into(), None, 10);
        for _ in 0..600 {
            c.finish_frame(set(&["avatar"]), &HashSet::new());
        }
        for _ in 0..600 {
            c.finish_frame(HashSet::new(), &HashSet::new());
            assert!(c.map.contains_key("avatar"));
        }
        c.finish_frame(HashSet::new(), &HashSet::new());
        assert!(c.map.contains_key("avatar"));
    }

    #[test]
    fn count_limit_evicts_oldest_unused_texture() {
        let mut c = TexCache::new();
        for n in 0..=TEX_MAX_COUNT {
            c.insert_sized(n.to_string(), None, 0);
            c.tick();
        }
        assert_eq!(c.finish_frame(set(&["0"]), &set(&["1"])), 1);
        assert_eq!(c.len(), TEX_MAX_COUNT);
        assert!(c.map.contains_key("0") && c.map.contains_key("1"));
        assert!(!c.map.contains_key("2"));
    }

    #[test]
    fn byte_limit_evicts_oldest_not_used() {
        let mut c = TexCache::new();
        let big = 100 * 1024 * 1024;
        for n in ["a", "b", "c"] {
            c.insert_sized(n.into(), None, big);
        }

        let plan = c.evict_plan(&set(&["c"]), &HashSet::new());
        assert!(plan.contains(&"a".to_string()) && plan.contains(&"b".to_string()));
        assert!(!plan.contains(&"c".to_string()));
    }

    #[test]
    fn se_ttl_evicts_old_but_keeps_recent_and_bgm() {
        let mut a = dummy_audio();
        a.se_last.insert("old".into(), 0.0);
        a.se_last.insert("recent".into(), 100.0);
        a.se_last.insert("bgm".into(), 0.0);
        a.channels.bgm = Some("bgm".into());
        a.evict_se(100.0);
        assert!(!a.se_last.contains_key("old"), "SE старше TTL выгружен");
        assert!(a.se_last.contains_key("recent"), "свежий SE жив");
        assert!(a.se_last.contains_key("bgm"), "BGM не трогаем");
        a.evict_se(200.0);
        assert!(a.se_last.contains_key("bgm"));
        assert!(!a.se_last.contains_key("recent"));
    }

    #[test]
    fn looped_se_is_not_evicted_by_ttl() {
        let mut a = dummy_audio();
        a.se_last.insert("SE_zarazaranoise_lv2".into(), 0.0);
        a.se_last.insert("SE_piporo".into(), 0.0);
        a.looping_se.insert("SE_zarazaranoise_lv2".into());
        a.evict_se(10_000.0);
        assert!(a.se_last.contains_key("SE_zarazaranoise_lv2"), "зацикленный SE жив");
        assert!(!a.se_last.contains_key("SE_piporo"), "обычный SE выгружен");

        a.channels.play_se("SE_zarazaranoise_lv2");
        a.stop_by_type("SE_zarazaranoise_lv2");
        a.evict_se(20_000.0);
        assert!(!a.se_last.contains_key("SE_zarazaranoise_lv2"));
    }

    #[test]
    fn bluescreen_se_fits_ttl() {
        const PCM_BYTES_PER_SEC: f64 = 44100.0 * 2.0 * 4.0;
        let secs = sound_pcm_bytes(needy::audio::SE_BLUESCREEN) as f64 / PCM_BYTES_PER_SEC;
        assert!((secs - 12.9).abs() < 0.2, "{secs}");
        assert!(secs < SE_TTL);

        let (stop_all, se) = needy::audio::ending_screen_audio();
        assert!(stop_all);
        assert_eq!(se, needy::audio::SE_BLUESCREEN);
        assert!(sound_pcm_bytes(se) > 4 * 1024 * 1024);
    }

    #[test]
    fn pcm_table_and_pinned_textures() {
        assert!(sound_pcm_bytes("BGM_InternetOverdose") > 70 * 1024 * 1024);
        assert_eq!(sound_pcm_bytes("__nope__"), 0);
        let p = pinned_textures();
        assert!(p.contains("icon_pinkheart.png"));
        assert!(p.contains("tuuti.png"));
    }

    #[test]
    fn russian_uses_dinkie_and_chinese_keeps_zpix() {
        use needy::stream::Lang;
        let ru = font_key(Lang::Ru);
        assert_eq!(font_path(ru), "assets/font/DinkieBitmap-9px_0.ttf");
        assert_eq!(label_font_key("/langRoot/Russia/Label"), Some(ru));
        let line = "Привет, ёж! ДЕНЬ 10 — продолжить";
        assert_eq!(text_runs(line, ru), vec![(ru, line)]);
        for lang in [Lang::Cn, Lang::Tw] {
            assert_eq!(font_path(font_key(lang)), "assets/font/zpix.ttf");
        }
    }

    #[test]
    fn emoji_source_rect_follows_atlas_scale() {
        let sprite = needy::emoji::Sprite {
            x: 128.0,
            y: 256.0,
            w: 64.0,
            h: 64.0,
        };
        let full = emoji_source_rect(sprite, EMOJI_ATLAS_SIZE, EMOJI_ATLAS_SIZE).unwrap();
        assert_eq!((full.x, full.y, full.w, full.h), (128.0, 4096.0 - 320.0, 64.0, 64.0));

        let half = emoji_source_rect(sprite, 2048.0, 2048.0).unwrap();
        assert_eq!((half.x, half.y, half.w, half.h), (64.0, 2048.0 - 160.0, 32.0, 32.0));
        assert!(
            emoji_source_rect(sprite, 1024.0, 1024.0).is_some(),
            "atlas 1024 тоже поддержан"
        );
        assert!(emoji_source_rect(
            needy::emoji::Sprite {
                x: 4096.0,
                y: 0.0,
                w: 64.0,
                h: 64.0
            },
            2048.0,
            2048.0
        )
        .is_none());
    }

    #[test]
    fn halving_rgba_keeps_alpha_weighted_colour() {
        let mut img = Image {
            bytes: vec![0; 4 * 4 * 4],
            width: 4,
            height: 4,
        };

        let set = |img: &mut Image, x: usize, y: usize, px: [u8; 4]| {
            let i = (y * 4 + x) * 4;
            img.bytes[i..i + 4].copy_from_slice(&px);
        };
        set(&mut img, 0, 0, [255, 0, 0, 255]);
        set(&mut img, 1, 0, [0, 0, 255, 255]);
        let out = halve_rgba(&img);
        assert_eq!((out.width, out.height), (2, 2));
        assert_eq!(&out.bytes[0..4], &[127, 0, 127, 128]);

        let same = downscale_image_to_cap(img, 4);
        assert_eq!((same.width, same.height), (4, 4), "картинка меньше лимита не трогается");
    }

    #[test]
    fn text_runs_use_slices_without_changing_boundaries() {
        let text = "▶пропустить 💙 ок";
        let runs = text_runs(text, "zh");
        assert_eq!(runs.first().map(|(k, s)| (*k, *s)), Some(("jp", "▶")));
        assert!(runs.iter().skip(1).all(|(k, _)| *k == "zh"));
        assert_eq!(runs.iter().map(|(_, s)| *s).collect::<String>(), text);
        assert!(text_runs("", "zh").is_empty());
    }
}

#[cfg(test)]
mod action_flow_tests {
    use super::*;

    #[test]
    fn tutorial_events_hold_turn_until_jine_option() {
        assert!(tutorial_holds_turn("Scenario_loop1_day0_night"));
        assert!(tutorial_holds_turn("Scenario_loop1_day0_night_AfterLogin"));
        assert!(tutorial_holds_turn("Scenario_loop1_day0_night_AfterHaisin"));
        assert!(tutorial_holds_turn("Scenario_loop1_day1_day"));

        assert!(!tutorial_holds_turn("Scenario_loop1_day1_night"));
        assert!(!tutorial_holds_turn("Event_Sea"));
        assert!(!tutorial_holds_turn("TimePassing1"));
    }

    #[test]
    fn nade_task_waits_for_three_pats() {
        let mut t = NadeTask::new("PlayIchatukuKizu");
        assert_eq!(t.need, 3);
        assert!(!t.nade(), "первое поглаживание");
        assert!(!t.nade(), "второе");
        assert!(t.nade(), "третье завершает `NadeNade` (`SE_nadenade_2`)");
        assert!(!t.nade(), "после завершения задача больше не срабатывает");
        assert_eq!(t.id, "PlayIchatukuKizu");
        assert_eq!(&NadeTask::new("PlayIchatukuIchatuku").id[..], "PlayIchatukuIchatuku");
    }

    #[test]
    fn tips_keep_one_bubble_at_a_time() {
        let mut t = Tips::default();
        let tut = scene::tutorial_by_id("tooltip_day2").expect("tooltip_day2");
        let hover = scene::tooltip_by_id("Tooltip_nadenade").expect("Tooltip_nadenade");
        assert!(t.active(None).is_none(), "пусто — пузыря нет");

        t.show_tutorial(Some(tut.clone()));
        assert_eq!(t.active(None).map(|x| x.body.clone()), Some(tut.body.clone()));
        assert_eq!(
            t.active(Some(&hover)).map(|x| x.body.clone()),
            Some(tut.body.clone()),
            "туториал показан последним"
        );

        t.hover_shown();
        assert!(t.active(None).is_none(), "туториал скрыт `Show`");
        assert_eq!(
            t.active(Some(&hover)).map(|x| x.body.clone()),
            Some(hover.body.clone()),
            "остался один пузырь — наведение"
        );

        t.show_tutorial(Some(tut.clone()));
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(tut.body.clone()));

        t.hide("test");
        assert!(t.active(None).is_none());

        let mut t = Tips::default();
        t.nade = NadeTip::new(0.0);
        t.nade.as_mut().expect("nade").tick(NADE_FAST);
        assert!(t.active(None).is_some(), "подсказка `NadeNade` видна");
        assert_eq!(
            t.active(Some(&hover)).map(|x| x.body.clone()),
            Some(hover.body.clone()),
            "наведение важнее `NadeNade`"
        );
    }

    #[test]
    fn clicking_a_window_or_confirming_an_action_hides_the_tutorial() {
        let windows: Vec<(String, SRect, needy::windows::WinKind)> = vec![(
            "Webcam".into(),
            SRect {
                x: 100.0,
                y: 100.0,
                w: 300.0,
                h: 200.0,
            },
            needy::windows::WinKind::Normal,
        )];
        assert!(click_on_window(Some((150.0, 150.0)), &windows), "клик внутри окна");
        assert!(
            !click_on_window(Some((10.0, 10.0)), &windows),
            "клик по столу окна не трогает"
        );
        assert!(!click_on_window(None, &windows));
        let mut t = Tips::default();
        t.show_tutorial(scene::tutorial_by_id("tutorial_first"));

        t.nade = NadeTip::new(0.0);
        t.nade.as_mut().expect("nade").tick(NADE_FAST);
        if click_on_window(Some((150.0, 150.0)), &windows) {
            t.hide_tutorial("click on window");
        }
        assert!(t.tutorial.is_none(), "туториал скрыт кликом по окну");
        assert!(t.active(None).is_some(), "подсказка `NadeNade` живёт своей сессией");
        assert_eq!(
            t.active(None).map(|x| x.body.clone()),
            scene::tooltip_by_id("Tooltip_nadenade").map(|x| x.body),
            "в кадре один пузырь"
        );

        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        t.hide("action");
        assert!(t.active(None).is_none());
    }

    #[test]
    fn status_panel_keeps_hover_tip_visible() {
        let mut t = Tips::default();
        let hover = scene::tooltip_by_id("Tooltip_nadenade").expect("Tooltip_nadenade");
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(hover.body.clone()));
        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        assert!(
            t.active(Some(&hover)).is_some_and(|x| x.tutorial),
            "туториал по-прежнему важнее наведения"
        );
    }

    #[test]
    fn show_tutorial_replaces_hover() {
        let mut t = Tips::default();
        let hover = scene::tooltip_by_id("Tooltip_nadenade").expect("Tooltip_nadenade");
        let tut = scene::tutorial_by_id("tooltip_firstJine").expect("tooltip_firstJine");
        t.hover_shown();
        assert_eq!(
            t.active(Some(&hover)).map(|x| x.body.clone()),
            Some(hover.body.clone()),
            "наведение"
        );
        t.show_tutorial(Some(tut.clone()));
        assert_eq!(
            t.active(Some(&hover)).map(|x| x.body.clone()),
            Some(tut.body.clone()),
            "`ShowTutorial` перекрывает наведение"
        );
        assert!(
            t.active(Some(&hover)).is_some_and(|x| x.tutorial),
            "на экране `PienTorial2D`"
        );
    }

    #[test]
    fn tutorial_hover_and_nade_never_draw_together() {
        let mut t = Tips::default();
        let hover = scene::tooltip_by_id("Tooltip_more").expect("Tooltip_more");
        t.nade = NadeTip::new(0.0);
        t.nade.as_mut().expect("nade").tick(NADE_FAST);
        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        assert!(
            t.active(Some(&hover)).is_some_and(|x| x.tutorial),
            "туториал показан последним"
        );
        t.hover_shown();
        assert_eq!(
            t.active(Some(&hover)).map(|x| x.body.clone()),
            Some(hover.body.clone()),
            "остался только hover"
        );
        assert!(t.nade.is_none(), "`ShowTutorial` погасил `NadeNade`");
    }

    #[test]
    fn opening_a_window_hides_the_tutorial() {
        let mut w = needy::windows::Windows::new();
        w.new_window("TaskManager", false).expect("TaskManager");
        let mut t = Tips::default();
        t.show_tutorial(scene::tutorial_by_id("tutorial_first"));

        let events = w.events;
        assert!(t.tutorial.is_some(), "окно, открытое до туториала, не гасит его");

        w.new_window("Webcam", false).expect("Webcam");
        assert!(w.events > events, "`NewWindow` двигает счётчик окон");
        if t.tutorial.is_some() && w.events != events {
            t.hide_tutorial("window opened");
        }
        assert!(t.tutorial.is_none(), "открытие окна после туториала скрывает его");

        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        let events = w.events;
        w.touched("TaskManager");
        assert!(w.events > events, "`Touched` двигает счётчик окон");
        if t.tutorial.is_some() && w.events != events {
            t.hide_tutorial("window opened");
        }
        assert!(t.tutorial.is_none(), "`Touched` скрывает туториал");
    }

    #[test]
    fn nade_tip_waits_for_fast_and_switches_to_more() {
        let mut t = NadeTip::new(0.0).expect("`Tooltip_nadenade`/`Tooltip_more` есть в data/tooltip.json");
        assert!(!t.visible, "в кадр старта события подсказки ещё нет");
        t.tick(NADE_FAST - 0.1);
        assert!(!t.visible, "до `Constants.FAST` (1100 мс) не показывается");
        t.tick(t.show_at);
        assert!(t.visible, "после `DelaySkippable(FAST)` — `Show(Tooltip_nadenade)`");
        let first = t.tip.body.clone();
        assert_eq!(
            t.tip.icon,
            Some(scene::TIP_ICON_AME),
            "обычный `Tooltip2D` с иконкой Аме"
        );
        assert!(!t.tip.tutorial, "`Show`, а не `ShowTutorial`");

        t.more();
        assert!(t.visible, "первая подсказка заменяется сразу");
        assert_ne!(t.tip.body, first, "текст сменён на `Tooltip_more`");
        let more = scene::tooltip_by_id("Tooltip_more").expect("Tooltip_more");
        assert_eq!(t.tip.body, more.body);

        let mut task = NadeTask::new("PlayIchatukuKizu");
        assert!(!task.nade());
        assert!(!task.nade());
        assert!(task.nade());
    }

    #[test]
    fn nade_tip_fallback_does_not_panic() {
        let more = scene::tooltip_by_id("Tooltip_more").expect("Tooltip_more");
        assert_eq!(nade_tip_from(None, Some(more.clone())).map(|t| t.body), Some(more.body));
        assert!(nade_tip_from(None, None).is_none());
        assert!(scene::tooltip_by_id("Tooltip_no_such_row").is_none());

        for id in ["Tooltip_nadenade", "Tooltip_more"] {
            let t = scene::tooltip_by_id(id).unwrap_or_else(|| panic!("{id}"));
            assert!(!t.body.is_empty() && !t.tutorial, "{}", t.body);
            assert_eq!(t.icon, Some(scene::TIP_ICON_AME));
        }
    }

    #[test]
    fn action_kinds_match_source_classes() {
        assert!(is_love_action("PlayMakeLove") && is_love_action("PlayKimeLove"));
        assert!(!is_love_action("PlayIchatukuKizu"));

        assert!(is_nade_action("PlayIchatukuIchatuku") && is_nade_action("PlayIchatukuKizu"));
        assert!(!is_nade_action("PlayIchatukuTalk"));
    }

    #[test]
    fn action_post_opens_result_after_the_action_body() {
        let mut post = ActionPost {
            due: 4400,
            tweet: "Amechan_game".into(),
            timepass: true,
            wait: ActionWait::for_command("EntameGame"),
            ..Default::default()
        };
        assert!(!post.tick_wait(&mut [], 4399, false));
        assert_eq!(post.due, 4400);
        assert!(!post.tweet.is_empty());
        assert!(post.ending.is_none());

        let end = ActionPost {
            due: 12100,
            ending: Some("Ending_Lust".into()),
            love_step: true,
            ..Default::default()
        };
        assert!(end.tweet.is_empty() && end.timepass == false && end.love_step);
    }

    #[test]
    fn time_pass_dialog_dyn_layout_has_buttons() {
        let p = scene::prefabs();
        let r = scene::Rect {
            x: 567.0,
            y: 353.0,
            w: 812.0,
            h: 352.0,
        };
        let d = scene::Dyn {
            scroll: 0.0,
            ..Default::default()
        };
        let (_items, hits) = scene::window_layout_dyn(&p, "TimePassDialog", "T", r, &|_| None, &d);
        assert!(hits.iter().any(|h| h.action == "timepass:ok"), "{hits:?}");
        assert!(hits.iter().any(|h| h.action == "timepass:cancel"), "{hits:?}");
    }
}

#[cfg(test)]
mod jine_reset_tests {
    use super::*;

    #[test]
    fn jine_conversation_reset_clears_all_parts() {
        let mut msgs = vec![(true, "\u{1}day:1".to_string()), (true, "day1 line".to_string())];
        let mut births = vec![1.0, 2.0];
        let mut opts = vec!["Гема?".to_string()];
        let mut part = Some(2);
        let mut scroll = 123.0;

        reset_jine_conversation(&mut msgs, &mut births, &mut opts, &mut part, &mut scroll);

        assert!(msgs.is_empty(), "старые сообщения должны исчезнуть");
        assert!(births.is_empty());
        assert!(opts.is_empty());
        assert_eq!(part, None, "следующая реплика заново поставит сепаратор части дня");
        assert_eq!(scroll, 0.0);

        assert_eq!(needy::scene::jine_content_height(&msgs, 574.0), 50.0);
    }

    #[test]
    fn jine_text_uses_plain_spaces_for_ru() {
        let raw = "интернет\u{a0}— отвратительное место";
        let shown = needy::scene::normalize_spaces(raw);
        assert!(!shown.contains('\u{a0}'));
        assert!(shown.contains("интернет — отвратительное место"), "{shown:?}");
        assert_eq!(shown.chars().count(), raw.chars().count());

        assert!(matches!(
            needy::scene::normalize_spaces(&shown),
            std::borrow::Cow::Borrowed(_)
        ));
    }
}
