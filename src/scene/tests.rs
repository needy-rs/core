use super::*;
use crate::live;

#[test]
fn scene_children_release_spare_capacity() {
    fn spare(nodes: &[Node]) -> usize {
        nodes.iter().map(|n| {
            n.children.capacity() - n.children.len() + spare(&n.children)
        }).sum()
    }
    let p = prefabs();
    let apps: usize = p.apps.values().map(|a| spare(&a.tree)).sum();
    let main = spare(&main_scene());
    let bios = spare(&bios_scene());
    assert_eq!(apps + main + bios, 0);
}

#[test]
fn scene_has_desktop_structure() {
    let s = main_scene();
    assert_eq!(s.len(), 16);
    let panel = find(&s, "MainPanel").expect("MainPanel");
    let names: Vec<&str> = panel.children.iter().map(|c| c.name.as_str()).collect();
    for want in ["ShortCutParent", "WindowParent", "Taskbar", "NotificationParent"] {
        assert!(names.contains(&want), "{want} in {names:?}");
    }
}

#[test]
fn layout_rules_match_unity() {
    let parent = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };

    let xf = Xf { ui: true, pos: Some([10.0, 20.0]), scale: None, amin: Some([0.5, 0.5]), amax: Some([0.5, 0.5]), size: Some([200.0, 100.0]), pivot: Some([0.5, 0.5]) };
    assert_eq!(layout(&xf, parent), Rect { x: 960.0 + 10.0 - 100.0, y: 540.0 + 20.0 - 50.0, w: 200.0, h: 100.0 });

    let xf = Xf { ui: true, pos: Some([0.0, 0.0]), scale: None, amin: Some([0.0, 0.0]), amax: Some([1.0, 1.0]), size: Some([-20.0, -40.0]), pivot: Some([0.5, 0.5]) };
    assert_eq!(layout(&xf, parent), Rect { x: 10.0, y: 20.0, w: 1900.0, h: 1040.0 });

    let xf = Xf { ui: true, pos: Some([8.0, -8.0]), scale: None, amin: Some([0.0, 1.0]), amax: Some([1.0, 1.0]), size: Some([-20.0, 26.0]), pivot: Some([0.0, 1.0]) };
    let r = layout(&xf, Rect { x: 100.0, y: 100.0, w: 700.0, h: 400.0 });
    assert_eq!(r, Rect { x: 108.0, y: 500.0 - 8.0 - 26.0, w: 680.0, h: 26.0 });

    let t = Xf { ui: false, pos: None, scale: None, amin: None, amax: None, size: None, pivot: None };
    assert_eq!(layout(&t, parent), parent);
}

#[test]
fn main_panel_fills_canvas_and_taskbar_is_a_bar() {
    let s = main_scene();
    let list = draw_list(&s, Some("MainPanel"));
    let panel = list.iter().find(|i| i.path.ends_with("MainPanel")).expect("панель рисуется");
    assert_eq!((panel.rect.w, panel.rect.h), (CANVAS_W, CANVAS_H));
    let bar = list.iter().find(|i| i.path.ends_with("MainPanel/Taskbar")).expect("панель задач");
    assert_eq!(bar.rect.h, 48.0);
    assert!(bar.rect.w > 1200.0 && bar.rect.w <= CANVAS_W, "{:?}", bar.rect);
    assert!(bar.rect.y < 60.0, "панель задач прижата к низу: {:?}", bar.rect);

    assert!(!list.iter().any(|i| i.path.contains("liveend")));

    assert!(!list.iter().any(|i| i.path.contains("DebugEventView")));
}

#[test]
fn diary_shortcuts_follow_progress_and_reset_on_older_save() {
    let mut roots = main_scene();
    for (psyche, love) in [(4, 1), (2, 4), (0, 0)] {
        sync_diaries(&mut roots, psyche, love);
        let hits = shortcuts(&roots);
        for i in 1..=4 {
            assert_eq!(hits.iter().any(|h| h.app == format!("Psyche{i}")), psyche >= i);
            assert_eq!(hits.iter().any(|h| h.app == format!("Event_Diary00{i}")), love == 5 - i);
        }
    }
}

#[test]
fn shortcuts_map_to_real_apps() {
    let hits = shortcuts(&main_scene());
    let by: std::collections::HashMap<&str, &Hit> = hits.iter().map(|h| (h.name.as_str(), h)).collect();

    for (name, app) in [("asobu", "Asobu"), ("neru", "Sleep"), ("okusuri", "Pills"), ("internet", "Internet"), ("Odekake", "GoOut"), ("Live", "NetaChoose")] {
        let h = hits.iter().find(|h| h.name == name && h.app == app).unwrap_or_else(|| panic!("{name}: {:?}", by.get(name)));
        assert!(h.rect.w > 10.0 && h.rect.h > 10.0 && h.rect.x >= 0.0 && h.rect.x + h.rect.w <= CANVAS_W, "{h:?}");
    }

    for app in ["Poketter", "Jine", "TaskManager", "LoadData"] {
        let h = hits.iter().find(|h| h.app == app).unwrap_or_else(|| panic!("{app}"));
        assert!(h.on_taskbar, "{app} должен быть на панели задач");
    }
    assert!(!by["asobu"].on_taskbar && !by["neru"].on_taskbar, "ярлыки стола под окнами");
    assert!(by["StartButton"].on_taskbar);
    assert!(!hits.iter().any(|h| h.app == "Hakkyo"), "служебные ярлыки не кликаются");
}

#[test]
fn hakkyo_window_shows_gjhf_and_submits_from_both_buttons() {

    let p = prefabs();
    let (items, hits) = window_layout(&p, "Hakkyo", "Hakkyo", Rect { x: 0.0, y: 0.0, w: 812.0, h: 325.0 }, &|_| None);
    assert_eq!(hits.iter().filter(|h| h.action == "hakkyo:submit").count(), 2, "{hits:?}");
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Gjhf.")), "текст окна");
    let ok = sys_text("Dialog_OK").unwrap();
    let cancel = sys_text("Dialog_Cancell").unwrap();
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &ok)), "OK");
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &cancel)), "Cancel");
}

#[test]
fn hakkyo_shortcuts_click_only_when_parent_alpha_is_on() {
    let roots = main_scene();
    assert!(!shortcuts(&roots).iter().any(|h| h.app == "Hakkyo"), "alpha = 0: ярлыки невидимы");
    let mut on = main_scene();
    set_alpha(&mut on, "HakkyoShortCutParent", 1.0);
    let all = shortcuts(&on);
    let hits: Vec<&Hit> = all.iter().filter(|h| h.app == "Hakkyo").collect();
    assert!(!hits.is_empty(), "день 4: кликаются как окно `Hakkyo`");
    assert!(hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0), "{hits:?}");
}

#[test]
fn die_window_shows_horror_title_and_submits_after_sine() {

    let p = prefabs();
    let (items, hits) = window_layout(&p, "Die", "Die", Rect { x: 0.0, y: 0.0, w: 812.0, h: 325.0 }, &|_| None);
    assert_eq!(hits.iter().filter(|h| h.action == "die:submit").count(), 2, "{hits:?}");
    let ten = crate::master::ten_comment();
    let want = crate::stream::talk(&ten, "Ending_KowaiInternet_Day3_Title", crate::settings::current_lang()).unwrap();
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == want)), "текст `DIE` из `tencomment`");

    let ok = sys_text("Dialog_OK").unwrap();
    let labels = items.iter().filter(|i| i.path.contains("ButtonRoot") && matches!(&i.kind, Kind::Text { .. })).count();
    assert!(labels >= 2, "подписи кнопок: {labels}");
    assert!(items.iter().filter(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &ok)).count() >= 2);
}

#[test]
fn secret_txt_window_shows_system_text_with_picture_below() {
    let p = prefabs();
    let (items, _) = window_layout_dyn(&p, "TextEditor", "t", Rect { x: 0.0, y: 0.0, w: 900.0, h: 700.0 }, &|_| None, &Dyn::default());
    let text = items.iter().find(|i| i.path.ends_with("/Content/Text (TMP)")).expect("текст страницы");
    let Kind::Text { text: t, size, .. } = &text.kind else { panic!("{text:?}") };

    assert_eq!(t.replace("\r", ""), sys_text("System_secret_Contents").unwrap().replace('\r', ""));
    assert!(!t.contains("賃料"));

    assert_eq!(*size, 20.0);

    let pic = items.iter().find(|i| i.path.ends_with("/Content/Image")).expect("картинка");
    match &pic.kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "pics/auto_ending.png"),
        k => panic!("{k:?}"),
    }
    let lines: usize = t.replace('\r', "").split('\n').map(|p| crate::ui::wrap_px(p, text.rect.w, *size).len().max(1)).sum();
    let text_bottom = text.rect.y + text.rect.h - lines as f32 * size * 1.25;
    assert!(pic.rect.y + pic.rect.h <= text.rect.y + text.rect.h + 0.5, "картинка ниже верха текста");
    assert!(text_bottom + 0.5 >= pic.rect.y + pic.rect.h - 40.0, "картинка начинается у нижнего края текста: {text_bottom} / {:?}", pic.rect);
}

#[test]
fn secret_txt_opens_only_in_completed_mode() {
    use crate::settings::Settings;

    let hits = shortcuts(&main_scene());
    let h = hits.iter().find(|h| h.name == "himitu").expect("ярлык himitu");
    assert_eq!(h.app, "TextEditor");

    let mut s = Settings::default();
    for e in crate::boot::ENDING_TYPES.iter().filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut").skip(1) {
        s.add_mita_end(e);
    }
    assert!(!s.all_endings_seen());
    assert!(!shortcut_openable(&h.app, false));

    let missing = *crate::boot::ENDING_TYPES.iter().find(|e| **e != "Ending_Completed" && **e != "Ending_NetShut" && !s.has_seen(e)).unwrap();
    s.add_mita_end(missing);
    assert!(s.all_endings_seen());
    assert!(shortcut_openable(&h.app, true));

    assert!(shortcut_openable("Asobu", false) && shortcut_openable("Pills", false));
}

#[test]
fn kakusinikuru_webcam_covers_secret_icon() {



    let icon = shortcuts(&main_scene()).iter().find(|h| h.name == "himitu").expect("ярлык himitu").rect;
    let mut wins = crate::windows::Windows::new();
    wins.new_window("Webcam", false).unwrap();

    wins.toggle_maximize("Webcam");
    wins.reset_size("Webcam");
    wins.place_window("Webcam", 591.0, 852.0);
    let w = wins.get("Webcam").unwrap();
    assert_eq!((w.x, w.y, w.w, w.h), (591.0, 852.0, 716.0, 508.0));

    let win = Rect { x: 242.0 + w.x, y: w.y - w.h, w: w.w, h: w.h };
    assert!(win.x <= icon.x && icon.x + icon.w <= win.x + win.w, "ярлык по X внутри окна: {win:?} vs {icon:?}");
    assert!(win.y <= icon.y && icon.y + icon.h <= win.y + win.h, "ярлык по Y внутри окна: {win:?} vs {icon:?}");


    wins.toggle_maximize("Webcam");
    let m = wins.get("Webcam").unwrap();
    assert_eq!((m.w, m.h), (716.0, 508.0));
    wins.toggle_maximize("Webcam");
    let m = wins.get("Webcam").unwrap();
    assert_eq!((m.x, m.w, m.h), (0.0, 1440.0, 1030.0));
}

#[test]
fn window_headers_keep_their_solid_marker_across_frame_types() {
    use crate::windows::WinKind::*;
    let p = prefabs();
    let r = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
    for (app, kind) in [("Webcam", Normal), ("TaskManager", Normal), ("Login", Normal),
                        ("CrashNakami", Compact), ("Asobu", NoInteractive), ("Jine", Normal)] {
        let (items, _) = window_layout_dyn(&p, app, app, r, &|_| None, &Dyn { win_kind: Some(kind), ..Default::default() });
        let icon = items.iter().find(|i| i.path.ends_with("/Header/Icon")).expect(app);
        let title = items.iter().find(|i| i.path.ends_with("/Header/Title")).expect(app);
        assert!(icon.rect.x + icon.rect.w <= title.rect.x, "{app}");
        assert!(icon.sprite().is_some(), "{app}");
        if app != "Jine" {
            assert_eq!(icon.sprite().unwrap().png, "__solid", "{app}");
            assert_eq!((icon.rect.w, icon.rect.h), (18.0, 18.0), "{app}");
        }
    }
}

#[test]
fn jine_window_title_starts_after_header_icon() {
    let p = prefabs();
    let r = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
    let list = window_draw_list(&p, "Jine", "JINE", r);
    let icon = list.iter().find(|i| i.path.ends_with("/Header/Icon")).unwrap();
    let title = list.iter().find(|i| i.path.ends_with("/Header/Title")).unwrap();
    assert_eq!(title.rect.x - icon.rect.x - icon.rect.w, 6.0);
    assert_eq!(frame_title_size(&title.path, crate::stream::Lang::Ru), Some(16.0));
    assert_eq!(frame_title_size(&title.path, crate::stream::Lang::En), Some(20.0));
    assert_eq!(frame_title_size("/WindowBase/Header/Title", crate::stream::Lang::Ru), Some(20.0));
}

#[test]
fn app_prefabs_and_window_frame() {
    let p = prefabs();
    assert_eq!(p.apps.len(), 76);
    assert_eq!(p.apps["Internet"].prefab, "App_Internet");
    assert_eq!(p.apps["Jine"].prefab, "App_JINE_2D");
    assert_eq!(p.window_base[0].name, "WindowBase2D");
    let r = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
    let list = window_draw_list(&p, "Internet", "インターネット", r);
    assert!(list.iter().any(|i| i.path.contains("/content/")), "содержимое приложения внутри Nakami");
    let title = list.iter().find(|i| i.path.ends_with("/Header/Title")).expect("заголовок");
    assert!(matches!(&title.kind, Kind::Text { text, .. } if text == "インターネット"), "плейсхолдер заменён именем приложения");
    assert!(list.iter().any(|i| i.path.contains("/Header")), "заголовок окна");
    assert!(matches!(&title.kind, Kind::Text { size, align, .. } if *size >= 16.0 && align & TEXT_NO_SHRINK != 0));
    assert!(list.iter().any(|i| !i.path.contains("/content/") && matches!(&i.kind, Kind::Image { sprite: Some(_), .. })), "рамка окна рисуется спрайтами");
    for i in list.iter().filter(|i| !i.path.contains("/content/")) {

        if let Kind::Image { sprite: None, color, .. } = &i.kind {
            if color[3] <= 0.01 { continue; }
        }
        let (a, b) = (i.rect, r);
        assert!(a.x >= b.x - 1.0 && a.y >= b.y - 1.0 && a.x + a.w <= b.x + b.w + 1.0 && a.y + a.h <= b.y + b.h + 1.0, "{} {:?} вне {:?}", i.path, a, b);
    }
}

#[test]
fn internet_action_at_first_item() {


    let p = prefabs();
    let r = Rect { x: 421.0, y: 80.0, w: 595.0, h: 622.0 };

    for pt in [(560.0, 475.0), (760.0, 490.0), (880.0, 470.0)] {
        assert_eq!(action_at(&p, "Internet", r, pt).as_deref(), Some("InternetPoketter"), "{pt:?}");
    }
    let tips = window_hovers(&p, "Internet", r, &["InternetPoketter".into()]);
    assert_eq!(hover_tip_at(tips, (560.0, 475.0)).unwrap().body, sys_text("System_NewNeta").unwrap());
}

#[test]
fn window_buttons_are_bound_to_actions() {
    let p = prefabs();
    let r = Rect { x: 400.0, y: 300.0, w: 700.0, h: 400.0 };
    let want = [
        ("Asobu", vec!["EntameGame", "PlayIchatuku", "PlayMakeLove"]),
        ("Sleep", vec!["SleepToTwilight", "SleepToNight", "SleepToTomorrow"]),
        ("Internet", vec!["InternetPoketter", "InternetPoketterEgosa", "InternetYoutube", "open:Keijiban", "open:Dinder"]),
    ];
    for (app, acts) in want {
        let (_, hits) = window_layout(&p, app, app, r, &|_| None);
        let got: Vec<&str> = hits.iter().map(|h| h.action.as_str()).filter(|a| !a.starts_with("win:")).collect();
        assert_eq!(got, acts, "{app}");
        assert!(hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0), "{app}: {hits:?}");
    }
    let (_, go) = window_layout(&p, "GoOut", "GoOut", r, &|_| None);
    let go: Vec<_> = go.into_iter().filter(|h| !h.action.starts_with("win:")).collect();
    assert_eq!(go.len(), 16, "19 мест, из них 3 скрыты до открытия по сюжету");
    assert!(go.iter().any(|h| h.action == "OdekakeShibuya"));
    for hidden in ["OdekakeGinga", "OdekakeZikka", "OdekakeOdaiba"] {
        assert!(!go.iter().any(|h| h.action == hidden), "{hidden} скрыто");
    }

    let open = GoOutView { ginga: true };
    let (_, g2) = window_layout_dyn(&p, "GoOut", "GoOut", r, &|_| None, &Dyn { goout: Some(&open), ..Default::default() });
    let g2: Vec<_> = g2.into_iter().filter(|h| !h.action.starts_with("win:")).collect();
    assert_eq!(g2.len(), 17, "станция `Ginga` включена: {g2:?}");
    assert!(g2.iter().any(|h| h.action == "OdekakeGinga"));
    assert!(!g2.iter().any(|h| h.action == "OdekakeZikka" || h.action == "OdekakeOdaiba"));
}

#[test]
fn time_pass_dialog_has_confirm_and_cancel() {
    let p = prefabs();
    let r = Rect { x: 320.0, y: 300.0, w: 812.0, h: 352.0 };
    let (items, hits) = window_layout(&p, "TimePassDialog", "Подтвердить", r, &|_| None);
    let body = items.iter().find(|i| i.path.ends_with("/Body/Text (TMP)")).and_then(|i| match &i.kind {
        Kind::Text { text, .. } => Some(text.clone()),
        _ => None,
    });
    assert_eq!(body.as_deref(), sys_text("System_AlertHaishin").as_deref());
    assert!(hits.iter().any(|h| h.action == "timepass:ok"), "{hits:?}");
    assert!(hits.iter().any(|h| h.action == "timepass:cancel"), "{hits:?}");
    let label = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).and_then(|i| match &i.kind {
        Kind::Text { text, .. } => Some(text.clone()),
        _ => None,
    });
    assert_eq!(label("/ConfirmButton/Text (TMP)").as_deref(), sys_text("Dialog_OK").as_deref());
    assert_eq!(label("/CloseButton/Text (TMP)").as_deref(), sys_text("Dialog_Cancell").as_deref());
}

#[test]
fn task_manager_shows_live_stats() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 100.0, w: 600.0, h: 400.0 };
    let stat = |t: i32| Some((1000 + t, 2000 + t, format!("L{t}")));
    let (items, _) = window_layout(&p, "TaskManager", "TM", r, &stat);
    let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    for t in ["1002", "1003", "1004", "1005", "/2003", "/2005"] {
        assert!(texts.contains(&t), "{t} нет среди {texts:?}");
    }
    assert!(!texts.contains(&"ストレス（+20）"), "плейсхолдер подписи заменён");
    assert!(texts.contains(&"L3"));
}




#[test]
fn graph_balloon_moves_by_local_position() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 400.0, h: 357.0 };
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(90, 100, "L".into());
    g.delta = 5;
    g.since = 2.0;
    h.insert(3, g);
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", r, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    let content = Rect { x: r.x + 8.0, y: r.y + 22.0, w: r.w - 20.0, h: r.h - 64.0 };
    let balloon = items.iter().find(|i| i.path.contains("/Stress/balloon") && !i.path.contains("/Topic")).expect("балун Stress");

    let slide_w = content.w - 16.0;
    let want_x = content.x + 8.0 + 0.5 * slide_w - 38.0;

    let expect_x = want_x.min(content.x + content.w - balloon.rect.w);
    assert!((balloon.rect.x - expect_x).abs() < 0.01, "balloon x {} ≠ {expect_x}", balloon.rect.x);

    let topic = sys_text("Status_Stress80").unwrap();
    let t = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &topic)).expect("Topic");
    assert!(t.rect.x >= content.x, "Topic обрезан слева: {:?} < {:?}", t.rect.x, content.x);
    assert!(t.rect.x < balloon.rect.x + balloon.rect.w, "Topic внутри балуна");
}


#[test]
fn action_at_finds_button_under_point() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 100.0, w: 578.0, h: 321.0 };
    let (_, hits) = window_layout(&p, "Asobu", "Asobu", r, &|_| None);
    let hit = hits.iter().find(|h| h.action == "EntameGame").expect("кнопка «Игры»");
    let point = (hit.rect.x + hit.rect.w / 2.0, hit.rect.y + hit.rect.h / 2.0);
    assert_eq!(action_at(&p, "Asobu", r, point).as_deref(), Some("EntameGame"));
    assert_eq!(action_at(&p, "Asobu", r, (r.x + 1.0, r.y + r.h - 1.0)), None);
}



#[test]
fn disabled_and_hidden_action_buttons_follow_set_status() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 100.0, w: 578.0, h: 321.0 };
    let disabled = ["EntameGame".to_string()];
    let hidden = ["PlayMakeLove".to_string()];
    let (items, hits) = window_layout_dyn(
        &p,
        "Asobu",
        "Asobu",
        r,
        &|_| None,
        &Dyn { disabled: Some(&disabled), hidden: Some(&hidden), ..Default::default() },
    );
    assert!(hits.iter().any(|h| h.action == "EntameGame"), "Yada остаётся кликабельной зоной");
    assert!(!hits.iter().any(|h| h.action == "PlayMakeLove"), "Invisible не ловит клик");
    let icon = |list: &[Item]| {
        list.iter()
            .find(|i| i.path.ends_with("/ShortcutPrefab/Image"))
            .map(|i| match &i.kind {
                Kind::Image { color, .. } => *color,
                _ => [1.0; 4],
            })
            .expect("иконка «Игры»")
    };
    let base = window_layout(&p, "Asobu", "Asobu", r, &|_| None).0;
    let dim = icon(&items);
    let normal = icon(&base);
    assert!(dim[0] < normal[0] && dim[3] <= normal[3], "кнопка не погашена: {dim:?} vs {normal:?}");
}

#[test]
fn vertical_group_stacks_children_top_down() {
    let l = Layout { vertical: true, pad: [0.0; 4], spacing: 8.0, align: 0, control_w: true, control_h: true, expand_w: true, expand_h: true };
    let v = layout_slots(&l, Rect { x: 0.0, y: 0.0, w: 100.0, h: 416.0 }, &[[0.0; 2]; 4]);
    assert_eq!(v.len(), 4);
    assert!(v[0].y > v[1].y && v[1].y > v[2].y, "первый сверху");
    assert!((v[0].h - 98.0).abs() < 0.01 && (v[0].y - 318.0).abs() < 0.01);
    assert!((v[3].y - 0.0).abs() < 0.01);
}

#[test]
fn graph_ideon_samples_every_frame_without_advancing_normal_timer() {
    let mut timer = 0.0;
    assert!(!graph_sample_due(&mut timer, 1.5, None));
    let mut history = GraphHistory::new();
    for value in 1..=31 {
        let due = graph_sample_due(&mut timer, 0.016, Some("Ideon"));
        assert!(due);
        update_graphs(&mut history, |_| (value, 100), |_| String::new(), 0.016, due);
    }
    assert_eq!(history[&3].history.len(), 30);
    assert_eq!(history[&3].history[0], 0.02);
    assert_eq!(history[&3].history[29], 0.31);
    assert!(history[&2].history.iter().all(|v| *v == 0.0));
    assert_eq!(timer, 1.5);
    assert!(!graph_sample_due(&mut timer, 0.4, Some("Grand")));
    assert!(graph_sample_due(&mut timer, 0.2, None));
    assert_eq!(timer, 0.0);
}

#[test]
fn graph_warning_shakes_only_critical_values_and_pauses_when_safe() {
    let mut h = GraphHistory::new();
    let update = |h: &mut GraphHistory, values: [i32; 4], dt| {
        update_graphs(h, |ty| (values[ty as usize - 2], 100), |_| String::new(), dt, false);
    };
    update(&mut h, [0, 79, 99, 1], 0.01);
    for (&ty, v) in &h { assert!(!v.warning(ty)); }
    update(&mut h, [0, 80, 100, 0], 0.01);
    for ty in [3, 4, 5] {
        assert!(h[&ty].warning(ty));
        assert_eq!(h[&ty].warning_offset(), (5.0, 0.0));
    }
    update(&mut h, [0, 79, 0, 1], 0.05);
    assert!(h[&4].warning(4));
    assert_eq!(h[&3].warning_phase, 0.01);
    assert_eq!(h[&5].warning_phase, 0.01);
    update(&mut h, [0, 80, 50, 0], 0.2);
    assert_eq!(h[&3].warning_offset(), (5.0, 0.0));
}

#[test]
fn graph_history_samples_on_tick() {
    let mut h = GraphHistory::new();
    let stress = std::cell::Cell::new(50);
    let get = |t: i32| match t {
        2 => (7, 100),
        3 => (stress.get(), 100),
        _ => (10, 100),
    };
    update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    let g = &h[&3];
    assert_eq!(g.history.len(), 30, "Initialize: 30 нулей");
    assert!(g.history.iter().all(|x| *x == 0.0));
    assert_eq!(g.delta, 0, "первый кадр — не изменение");

    update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, true);
    let g = &h[&3];
    assert_eq!(*g.history.last().unwrap(), 0.5);
    assert_eq!(g.history.len(), 30);

    stress.set(80);
    update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    let g = &h[&3];
    assert_eq!(g.delta, 30, "NewValue: +30");
    assert_eq!(*g.history.last().unwrap(), 0.5);
    for _ in 0..40 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, true); }
    let g = &h[&3];
    assert_eq!(g.history.len(), 30, "держим 30 отсчётов");
    assert_eq!(*g.history.last().unwrap(), 0.8);

    let f = &h[&2];
    assert!(f.history.iter().all(|x| *x == 0.0));
    assert_eq!(f.delta, 0);
}



#[test]
fn follower_value_counts_up_without_bars() {
    let mut h = GraphHistory::new();
    let fol = std::cell::Cell::new(100);
    let get = |t: i32| if t == 2 { (fol.get(), 100) } else { (10, 100) };
    update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    fol.set(1100);
    update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    let f = &h[&2];
    assert_eq!(f.delta, 1000);
    assert_eq!(f.value, 1100);
    assert!(f.history.iter().all(|x| *x == 0.0), "история подписчиков не пишется");
    assert_eq!(graph_value_text(f), "100", "до 0.2 с — прежнее значение");

    for _ in 0..12 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false); }
    assert_ne!(graph_value_text(&h[&2]), "100");
    for _ in 0..48 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false); }
    assert_eq!(graph_value_text(&h[&2]), "1100");

    for _ in 0..360 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false); }
    assert_eq!(h[&2].delta, 0);
}

#[test]
fn graph_bars_use_their_own_history() {
    let p = prefabs();
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(60, 100, "L".into());
    g.history[28] = 0.3;
    g.history[29] = 0.6;
    h.insert(3, g);
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    let bg = items.iter().find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph")).unwrap();
    let bar = |n: usize| items.iter().find(|i| i.path.contains(&format!("/Stress/graph/Image ({n})"))).unwrap();
    assert!((bar(30).rect.h - bg.rect.h * 0.6).abs() < 0.01, "своё значение истории");
    assert!((bar(29).rect.h - bg.rect.h * 0.3).abs() < 0.01);
    assert_eq!(bar(1).rect.h, 0.0, "незаполненный отсчёт — 0");
    assert!((bar(1).rect.y - bg.rect.y).abs() < 0.01);
}



#[test]
fn taskmanager_graph_balloon_fits_window() {
    let p = prefabs();
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(59, 100, "L".into());
    g.delta = 39;
    g.since = 2.0;
    h.insert(3, g);
    let win = Rect { x: 0.0, y: 0.0, w: 400.0, h: 357.0 };
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", win, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    let balloon = items.iter().find(|i| i.path.ends_with("/Stress/balloon") && matches!(&i.kind, Kind::Image { .. })).expect("балун");
    let topic = items.iter().find(|i| i.path.ends_with("/Stress/balloon/Topic") && matches!(&i.kind, Kind::Text { .. })).expect("тема");
    assert!(balloon.rect.x >= -0.01 && balloon.rect.x + balloon.rect.w <= win.w + 0.01, "балун вне окна: {:?} (окно {win:?})", balloon.rect);
    assert!(topic.rect.x >= balloon.rect.x - 0.01 && topic.rect.x + topic.rect.w <= balloon.rect.x + balloon.rect.w + 0.01, "текст вне балуна: {:?} / {:?}", topic.rect, balloon.rect);
}

#[test]
fn graph_balloon_shows_delta_then_topic() {
    let p = prefabs();
    let has_icon = |items: &[Item]| items.iter().any(|i| i.path.ends_with("/Stress/Moji/Image") && i.sprite().is_some_and(|s| s.png == "icon_status_stress.png"));
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(80, 100, "L".into());
    g.delta = 5;
    g.since = 0.2;
    h.insert(3, g);
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "+5")), "NewValue: diffText");
    assert!(has_icon(&items));
    assert!(items.iter().any(|i| i.path.contains("/Stress/balloon") && matches!(&i.kind, Kind::Image { .. })));

    h.get_mut(&3).unwrap().since = 2.0;
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    let topic = sys_text("Status_Stress80").unwrap();
    assert!(has_icon(&items));
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.as_str() == topic)), "TopicStress(80)");
    assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "+5")));
}

#[test]
fn graph_delta_scrambles_before_balloon_slides() {
    assert_eq!(graph_delta_text(42, 0.0), "");
    assert_ne!(graph_delta_text(42, 0.1), "+42");
    assert_eq!(graph_delta_text(42, 0.2), "+42");
    assert_eq!(graph_delta_text(-12, 0.2), "-12");
    assert_eq!(graph_balloon_x(0.8), -140.0);
    assert!((-64.0..=-63.0).contains(&graph_balloon_x(0.9)));
    assert_eq!(graph_balloon_x(1.0), -38.0);
    assert_eq!(graph_balloon_x(5.79), -38.0);
}

#[test]
fn graph_value_typing_shows_old_then_new() {
    let mut g = GraphValue::new(90, 100, "L".into());
    g.delta = 85;
    g.since = 0.1;
    assert_eq!(graph_value_text(&g), "5", "до 0.2 с — прежнее значение");
    g.since = 0.5;
    let mid = graph_value_text(&g);
    assert_eq!(mid.chars().count(), 2, "две цифры нового значения: {mid}");
    g.since = 0.9;
    assert_eq!(graph_value_text(&g), "90", "после 0.8 с — новое значение");
}

#[test]
fn status_icon_matches_status() {
    assert_eq!(status_icon(2), Some("icon_status_follower.png"));
    assert_eq!(status_icon(3), Some("icon_status_stress.png"));
    assert_eq!(status_icon(4), Some("icon_status_love.png"));
    assert_eq!(status_icon(5), Some("icon_status_yami.png"));
    let p = prefabs();
    let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| Some((10, 100, "L".into())));
    for (row, png) in [("Follower", "icon_status_follower.png"), ("Stress", "icon_status_stress.png"), ("Love", "icon_status_love.png"), ("Yami", "icon_status_yami.png")] {
        let icon = items.iter().find(|i| i.path.contains(&format!("/{row}/Moji/Image"))).unwrap();
        match &icon.kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, png, "{row}"),
            k => panic!("{row}: {k:?}"),
        }
    }
}

#[test]
fn status_topic_follows_value_thresholds() {
    assert_eq!(status_topic(3, 0).unwrap(), sys_text("Status_Stress00").unwrap());
    assert_eq!(status_topic(3, 19).unwrap(), sys_text("Status_Stress00").unwrap());
    assert_eq!(status_topic(3, 20).unwrap(), sys_text("Status_Stress20").unwrap());
    assert_eq!(status_topic(3, 79).unwrap(), sys_text("Status_Stress60").unwrap());
    assert_eq!(status_topic(3, 80).unwrap(), sys_text("Status_Stress80").unwrap());
    assert_eq!(status_topic(4, 40).unwrap(), sys_text("Status_Affection40").unwrap());
    assert_eq!(status_topic(5, 0).unwrap(), sys_text("Status_Mental00").unwrap());
    assert!(status_topic(2, 0).is_none(), "у Follower темы нет");
}

#[test]
fn graph_bars_fill_by_value_over_max() {
    let p = prefabs();
    let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| Some((50, 100, "L".into())));

    let bg = items.iter().find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph")).expect("фон графика");
    let bars: Vec<&Item> = items.iter().filter(|i| i.path.contains("/Stress/graph/Image (")).collect();
    assert_eq!(bars.len(), 30, "30 полос истории");
    for b in &bars {
        assert!((b.rect.h - bg.rect.h / 2.0).abs() < 0.01, "заливка 50/100: {:?} из {:?}", b.rect, bg.rect);
        assert!((b.rect.y - bg.rect.y).abs() < 0.01, "полоса растёт от низа");
    }

    let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| Some((100, 100, "L".into())));
    let bg = items.iter().find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph")).unwrap();
    let bar = items.iter().find(|i| i.path.contains("/Stress/graph/Image (1)")).unwrap();
    assert!((bar.rect.h - bg.rect.h).abs() < 0.01);

    let danger = |v: i32| {
        let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &move |t| Some((if t == 3 { v } else { 10 }, 100, "L".into())));
        let value = items.iter().find(|i| i.path.contains("/Stress/Moji/Value")).unwrap();
        match &value.kind { Kind::Text { color, .. } => *color, _ => panic!() }
    };
    assert!(danger(80)[0] > 0.8 && danger(80)[1] < 0.5, "Stress 80 — красный");
    assert!(danger(79)[2] > 0.7, "Stress 79 — синий");
}

#[test]
fn task_manager_bars_do_not_overlap() {
    let p = prefabs();
    let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|t| Some((t, t, format!("L{t}"))));
    let ys: Vec<f32> = ["L2", "L3", "L4", "L5"].iter().map(|l| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == l)).unwrap().rect.y).collect();
    assert!(ys[0] > ys[1] && ys[1] > ys[2] && ys[2] > ys[3], "{ys:?}");
}





#[test]
fn task_manager_text_and_graph_rects_match_prefab() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 600.0, h: 400.0 };
    let (items, _) = window_layout(&p, "TaskManager", "TM", r, &|t| Some((t, t, format!("L{t}"))));

    let content = Rect { x: r.x + 8.0, y: r.y + 22.0, w: r.w - 20.0, h: r.h - 64.0 };
    let slide = Rect { x: content.x + 8.0, y: content.y + 8.0, w: content.w - 16.0, h: content.h - 16.0 };
    let row_h = (slide.h - 8.0 * 3.0) / 4.0;
    let row = |i: usize| Rect { x: slide.x, y: slide.y + slide.h - (i as f32 + 1.0) * row_h - i as f32 * 8.0, w: slide.w, h: row_h };
    let moji = |i: usize| { let rw = row(i); Rect { x: rw.x, y: rw.y + (row_h - 40.0) / 2.0, w: rw.w, h: 40.0 } };
    let find = |suffix: &str| items.iter().find(|i| i.path.contains(suffix)).unwrap_or_else(|| panic!("нет {suffix}"));
    for (i, name) in ["Follower", "Stress", "Love", "Yami"].iter().enumerate() {
        let m = moji(i);

        let label = find(&format!("/{name}/Moji/Label"));
        assert!((label.rect.x - (m.x + 60.0)).abs() < 0.01, "{name} label x: {:?}", label.rect);
        assert!((label.rect.y - (m.y + m.h + 2.0 - 16.0)).abs() < 0.01, "{name} label y: {:?}", label.rect);
        assert!((label.rect.w - 400.0).abs() < 0.01 && (label.rect.h - 16.0).abs() < 0.01, "{name} label size: {:?}", label.rect);
        match &label.kind {
            Kind::Text { size, text, align, .. } => {
                assert_eq!(*size, 16.0, "{name} label кегль (160 × localScale 0.1)");
                assert!(align & TEXT_OVERFLOW != 0, "{name} label: Unity Text не ужимается (overflow)");
                assert_eq!(text, &format!("L{}", 2 + i), "{name}");
            }
            k => panic!("{k:?}"),
        }

        let value = find(&format!("/{name}/Moji/Value"));
        assert!((value.rect.x - (m.x + 60.0)).abs() < 0.01, "{name} value x: {:?}", value.rect);
        assert!((value.rect.y - (m.y + 20.0 + 4.0 - 24.0)).abs() < 0.01, "{name} value y: {:?}", value.rect);
        assert!((value.rect.w - 72.0).abs() < 0.01 && (value.rect.h - 24.0).abs() < 0.01);
        match &value.kind {
            Kind::Text { size, align, .. } => {
                assert_eq!(*size, if i == 0 { 40.0 } else { 24.0 }, "{name} value кегль");
                assert!(align & TEXT_OVERFLOW != 0, "{name} value: кегль не подгоняется под 24 px");
            }
            k => panic!("{k:?}"),
        }

        if i == 0 {
            assert!(!items.iter().any(|it| it.path.contains("/Follower/Moji/MaxStatus")), "у Follower нет /max");
        } else {
            let max = find(&format!("/{name}/Moji/MaxStatus"));
            assert!((max.rect.x - (m.x + 132.0)).abs() < 0.01, "{name} max x: {:?}", max.rect);
            assert!((max.rect.y - m.y).abs() < 0.01, "{name} max y: {:?}", max.rect);
            assert!((max.rect.w - 96.0).abs() < 0.01 && (max.rect.h - 16.0).abs() < 0.01);
            assert!(matches!(&max.kind, Kind::Text { text, .. } if text == &format!("/{}", 2 + i)));
        }

        if i == 0 {
            assert!(!items.iter().any(|it| it.path.contains("/Follower/graph") && it.path.ends_with("/graph")), "у Follower графика нет");
        } else {
            let g = items.iter().find(|it| it.path.ends_with(&format!("/{name}/graph"))).expect("graphBg");
            assert!((g.rect.x - (m.x + 228.0)).abs() < 0.01, "{name} graph x: {:?}", g.rect);
            assert!((g.rect.y - (row(i).y + 4.0)).abs() < 0.01, "{name} graph y: {:?}", g.rect);
            assert!((g.rect.w - (slide.w - 232.0)).abs() < 0.01, "{name} graph width: {:?}", g.rect);
            assert!((g.rect.h - (row_h - 8.0)).abs() < 0.01, "{name} graph height: {:?}", g.rect);
        }
    }
}



#[test]
fn task_manager_graph_bars_are_a_row_with_distinct_heights() {
    let p = prefabs();
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(60, 100, "L".into());
    for (i, v) in g.history.iter_mut().enumerate() { *v = (i as f32 + 1.0) / 30.0; }
    h.insert(3, g);
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    let bg = items.iter().find(|i| i.path.ends_with("/Stress/graph")).expect("graphBg");
    let bars: Vec<&Item> = (1..=30).map(|n| items.iter().find(|i| i.path.ends_with(&format!("/Stress/graph/Image ({n})"))).unwrap_or_else(|| panic!("нет полосы {n}"))).collect();
    let slot = bg.rect.w / 30.0;
    for (i, b) in bars.iter().enumerate() {
        assert!((b.rect.w - slot).abs() < 0.01, "ширина полосы {}: {:?}", i + 1, b.rect);
        assert!((b.rect.y - bg.rect.y).abs() < 0.01, "полоса {} растёт от низа", i + 1);
        assert!((b.rect.h - bg.rect.h * (i as f32 + 1.0) / 30.0).abs() < 0.01, "высота полосы {}", i + 1);
        if i > 0 {
            let prev = bars[i - 1];
            assert!((b.rect.x - (prev.rect.x + prev.rect.w)).abs() < 0.01, "полосы {} и {} идут в ряд", i, i + 1);
        }
    }
    assert!(bars[0].rect.h < bars[29].rect.h, "высоты разные");
    assert!((bars[29].rect.x + bars[29].rect.w - (bg.rect.x + bg.rect.w)).abs() < 0.01, "последняя полоса у правого края");
}



#[test]
fn task_manager_follower_has_no_balloon_or_graph() {
    let p = prefabs();
    let mut h = GraphHistory::new();
    let mut f = GraphValue::new(1, 100, "L".into());
    f.delta = 5;
    f.since = 0.2;
    h.insert(2, f);
    let mut s = GraphValue::new(15, 100, "L".into());
    s.delta = 5;
    s.since = 0.2;
    h.insert(3, s);
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });

    assert!(items.iter().any(|i| i.path.contains("/Follower/balloon")), "у Follower балун NewValue");
    assert!(!items.iter().any(|i| i.path.contains("/Follower/graph")), "у Follower графика нет");
    assert!(!items.iter().any(|i| i.path.contains("/Follower/Moji/MaxStatus")), "у Follower нет /max");
    assert!(items.iter().any(|i| i.path.ends_with("/Stress/balloon")), "Stress: балун NewValue");
    assert!(items.iter().any(|i| i.path.ends_with("/Stress/Moji/MaxStatus")), "Stress: /max");

    h.get_mut(&3).unwrap().since = 2.0;
    let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
    let topic = items.iter().find(|i| i.path.ends_with("/Stress/balloon/Topic")).expect("Topic");
    match &topic.kind {
        Kind::Text { text, size, align, .. } => {
            assert_eq!(text, &status_topic(3, 15).unwrap(), "TopicStress(15)");
            assert!(*size <= 20.0 && *size >= 6.0, "Topic ужимается под ширину балуна: {size}");
            assert!(align & TEXT_OVERFLOW != 0);
        }
        k => panic!("{k:?}"),
    }
}

#[test]
fn graph_interval_matches_prefab_serialized_value() {

    assert_eq!(GRAPH_INTERVAL, 2.0);
}



#[test]
fn task_manager_status_labels_come_from_systemtext() {
    for (id, ru) in [("Follower", "Подписчики"), ("Stress", "Напряжение"), ("Love", "Близость"), ("Yami", "Менталочка")] {
        assert_eq!(sys_text_lang(id, crate::stream::Lang::Ru).as_deref(), Some(ru), "{id}");
    }
}

#[test]
fn neta_window_shows_chips_then_start_button() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 600.0 };
    let chips = vec![
        NetaChip { alpha: "Zatudan", level: 1, genre: "ざつだんLevel１".into(), name: "偶像にインターネットをゆだねて".into(), discovered: true, used: false, clickable: true },
        NetaChip { alpha: "Gamejikkyou", level: 0, genre: String::new(), name: "???".into(), discovered: false, used: false, clickable: false },
    ];
    let (items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", r, &|_| None, Some(&NetaView { chips: chips.clone(), chosen: None, page: 0, pages: 2 }), None, None, None, None);
    let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    assert!(texts.contains(&"偶像にインターネットをゆだねて"));
    assert!(texts.contains(&"???"), "неоткрытая плашка без названия");
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).filter(|a| !a.starts_with("win:")).collect();
    assert!(acts.contains(&"chip:Zatudan"), "доступная плашка кликабельна: {acts:?}");
    assert!(!acts.iter().any(|a| *a == "chip:Gamejikkyou"), "неоткрытая — нет");
    assert!(!acts.contains(&"haishin_start"), "кнопки старта пока нет");
    assert!(acts.contains(&"neta:page:0") && acts.contains(&"neta:page:1"), "точки страниц: {acts:?}");
    let (items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", r, &|_| None, Some(&NetaView {
        chips,
        chosen: Some(NetaChip { alpha: "Zatudan", level: 1, genre: "ざつだんLevel１".into(), name: "偶像".into(), discovered: true, used: false, clickable: false }),
        page: 0,
        pages: 2,
    }), None, None, None, None);
    assert!(hits.iter().any(|h| h.action == "haishin_start"), "{hits:?}");
    assert!(hits.iter().any(|h| h.action == "neta:reselect"));
    assert!(!hits.iter().any(|h| h.action.starts_with("chip:")));
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "偶像")));
}

#[test]
fn neta_chip_hover_exposes_status_tooltip_hit() {
    let p = prefabs();
    let r = Rect { x: 302.0, y: 20.0, w: 1200.0, h: 680.0 };
    let chips = vec![
        NetaChip { alpha: "Zatudan", level: 1, genre: "g".into(), name: "n".into(), discovered: true, used: false, clickable: true },
        NetaChip { alpha: "Gamejikkyou", level: 0, genre: String::new(), name: "???".into(), discovered: false, used: false, clickable: false },
    ];
    let (_items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", r, &|_| None, Some(&NetaView { chips, chosen: None, page: 0, pages: 2 }), None, None, None, None);
    let hover = hits.iter().position(|h| h.action == "chipstatus:Zatudan:1").expect("подсказка открытой плашки");
    let click = hits.iter().position(|h| h.action == "chip:Zatudan").expect("клик по плашке");
    assert!(hits[hover].rect.w > 0.0 && hits[hover].rect.h > 0.0, "{:?}", hits[hover].rect);

    assert!(click > hover);
    assert!(!hits.iter().any(|h| h.action.starts_with("chipstatus:Gamejikkyou")), "неоткрытая — только текстовая подсказка");
}

#[test]
fn chip_get_cover_shows_card_and_next_button() {
    let roots = main_scene();
    let chip = crate::neta::discovered_chip("Imbouron", 1).expect("плашка есть в данных");
    let (items, hits) = chip_get_layout(&roots, &chip, 0.5);
    let text = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).and_then(|i| match &i.kind {
        Kind::Text { text, .. } => Some(text.as_str()),
        _ => None,
    });
    assert_eq!(text("/WindowBase/Header/Title"), sys_text("neta_get").as_deref());
    assert_eq!(text("/WindowBase/Nakami/Text (TMP)"), sys_text("System_NetaGet").as_deref());
    assert_eq!(text("/WindowBase/Nakami/BaseButton/ButtonText"), sys_text("Dialog_OK").as_deref());
    assert_eq!(text("/WindowBase/Nakami/ChipAlpha/Genre"), Some(chip.genre.as_str()));
    assert_eq!(text("/WindowBase/Nakami/ChipAlpha/Name"), Some(chip.name.as_str()));
    assert!(items.iter().any(|i| i.path.ends_with("/ChipAlpha/ChipAlpha") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "netachip_001_0.png")));
    assert!(hits.iter().any(|h| h.action == "chipget:next"), "кнопка Next: {hits:?}");

    let root = items.iter().find(|i| i.path == "/ChipGetCover").expect("фон-затемнение");
    assert!((root.alpha - 0.5).abs() < 1e-6);
    assert!(items.iter().all(|i| i.alpha <= 0.5 + 1e-6), "дети не ярче корня");
    assert!(!hits.iter().any(|h| h.action.starts_with("win:")), "у карточки нет кнопок рамки");
}

#[test]
fn compact_and_nointeractive_frames_drop_extra_buttons() {
    let p = prefabs();
    assert!(!p.window_base_compact.is_empty(), "data/prefabs.json: window_base_compact");
    assert!(!p.window_base_nointeractive.is_empty(), "data/prefabs.json: window_base_nointeractive");
    assert_eq!(p.window_base_compact[0].name, "WindowBase_Compact");
    assert_eq!(p.window_base_nointeractive[0].name, "WindowBase_NoInteractive");
    let r = Rect { x: 0.0, y: 0.0, w: 700.0, h: 400.0 };
    let (items, hits) = window_layout_dyn(&p, "Asobu", "Досуг", r, &|_| None, &Dyn { win_kind: Some(crate::windows::WinKind::Compact), ..Default::default() });
    assert!(items.iter().any(|i| i.path.starts_with("/WindowBase_Compact/")), "рамка WindowBase_Compact");
    assert!(items.iter().any(|i| i.path.ends_with("/Button_Close")));
    assert!(!items.iter().any(|i| i.path.ends_with("/Button_Minimize")), "у Window_Compact нет minimize");
    assert!(!items.iter().any(|i| i.path.ends_with("/Button_Maximize")), "у Window_Compact нет maximize");
    assert!(hits.iter().any(|h| h.action == "win:close"), "крестик работает");
    assert!(!hits.iter().any(|h| h.action == "win:grab"), "компактное окно не таскается");
    let (items, hits) = window_layout_dyn(&p, "PillPuron_Horror", "P", r, &|_| None, &Dyn { win_kind: Some(crate::windows::WinKind::NoInteractive), ..Default::default() });
    assert!(items.iter().any(|i| i.path.starts_with("/WindowBase_NoInteractive/")), "рамка WindowBase_NoInteractive");
    assert!(!hits.iter().any(|h| h.action.starts_with("win:")), "кнопки нарисованы, но обработчиков нет: {hits:?}");
}

#[test]
fn neta_chips_fill_two_columns_top_down() {
    let p = prefabs();
    let chips: Vec<NetaChip> = (0..10).map(|i| NetaChip {
        alpha: crate::neta::ALPHAS[i], level: 0, genre: String::new(), name: "???".into(),
        discovered: false, used: false, clickable: false,
    }).collect();
    let (items, _) = window_layout_ex(&p, "NetaChoose", "NetaChoose", Rect { x: 0.0, y: 0.0, w: 1000.0, h: 600.0 }, &|_| None,
        Some(&NetaView { chips, chosen: None, page: 0, pages: 2 }), None, None, None, None);
    let names: Vec<Rect> = items.iter().filter(|i| i.path.ends_with("/Name")).map(|i| i.rect).collect();
    assert_eq!(names.len(), 10, "десять плашек: {names:?}");
    assert!(names[0].x < names[5].x, "вторая колонка правее: {:?}", &names[..6]);
    assert!((names[0].x - names[4].x).abs() < 0.5 && (names[5].x - names[9].x).abs() < 0.5, "две колонки");
    assert!(names[0].y > names[1].y && names[1].y > names[2].y && names[4].y < names[0].y, "сверху вниз: {names:?}");
}



#[test]
fn neta_choose_uses_twelve_prefab_slots_and_keeps_placeholders_off() {
    let p = prefabs();
    let chips: Vec<NetaChip> = (0..12).map(|i| NetaChip {
        alpha: crate::neta::ALPHAS[i], level: 0, genre: String::new(), name: "???".into(),
        discovered: false, used: false, clickable: false,
    }).collect();
    let (items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", Rect { x: 0.0, y: 0.0, w: 1200.0, h: 680.0 }, &|_| None,
        Some(&NetaView { chips, chosen: None, page: 0, pages: 1 }), None, None, None, None);
    let names: Vec<Rect> = items.iter().filter(|i| i.path.ends_with("/Name")).map(|i| i.rect).collect();
    assert_eq!(names.len(), 12, "12 плашек префаба: {names:?}");
    assert!(!hits.iter().any(|h| h.action.starts_with("neta:page")), "Pager не активируется: {hits:?}");
    assert!(!items.iter().any(|i| i.path.contains("/Pager")), "Pager: m_IsActive 0");
    assert!((names[0].x - names[5].x).abs() < 0.5, "левая колонка: {:?}", &names[..6]);
    assert!((names[6].x - names[11].x).abs() < 0.5, "правая колонка: {:?}", &names[6..]);
    assert!(names[0].x < names[6].x, "вторая колонка правее");
    let step = names[0].y - names[1].y;
    assert!((step - (60.0 + 24.0) * 1.2).abs() < 0.5, "шаг строк 60+24 с localScale 1.2: {step}");

    assert!((names[0].w - 418.0).abs() < 0.5, "Name 418 внутри ячейки: {}", names[0].w);

    assert!(!items.iter().any(|i| i.path.contains("TextNeta_")), "TextNeta_*: m_IsActive 0");
    assert!(!items.iter().any(|i| i.path.ends_with("/Guide")), "Guide: родитель m_IsActive 0");
    assert!(!items.iter().any(|i| i.path.contains("/OnStart")), "OnStart — только после выбора плашки");
}

fn tooltip_view() -> StatusTooltipView {
    StatusTooltipView {
        action: "あそぶ".into(),
        command: "Поболтаем?!!".into(),
        description: "Можно обсудить со зрителями любую тему.".into(),
        bonus_line: Some("Бонусы за стрим".into()),
        follower: Some(FollowerDiffView {
            name: "Подписчики".into(),
            arrows: "↑".into(),
            bonuses: vec![("Прилежный стример: бонус".into(), "×2".into())],
        }),
        main_diffs: vec![DiffRowView {
            icon: Some("icon_status_stress.png".into()),
            name: "Напряжение".into(),
            current: "5".into(),
            arrows: "↑↑↑↑".into(),
            new: "25".into(),
            delta: 20,
            positive: true,
        }],
        diffs: vec![DiffRowView {
            icon: None,
            name: "Комментарии".into(),
            current: "2".into(),
            arrows: "↓↓".into(),
            new: "1".into(),
            delta: -1,
            positive: false,
        }],
        time: Some(TimeDiffView {
            arrows: "▶".into(),
            before: "Вечер".into(),
            after: "Ночь".into(),
            pass: "Наступит новый день".into(),
        }),
    }
}



#[test]
fn status_tooltip_uses_original_status_labels() {
    use crate::status::StatusType::*;
    for (ty, expected) in [(DayIndex, "Day"), (MadeLoveCounter, "sxx Counter"), (TestAlphaLevel, "netaLevel")] {
        assert_eq!(status_label(ty).as_deref(), Some(expected));
    }
}

#[test]
fn status_tooltip_forecasts_use_row_type_and_utf16_length() {
    let mut v = tooltip_view();
    v.main_diffs[0].icon = None;
    v.main_diffs[0].name = "ABCD🌙".into();
    v.diffs[0].name = "ABCDE".into();
    v.diffs[0].positive = true;
    v.diffs[0].delta = 2;
    v.diffs[0].arrows = "↑↑".into();
    for rows in [&mut v.main_diffs, &mut v.diffs] {
        rows.push(DiffRowView { name: "zero".into(), ..Default::default() });
    }
    let items = status_tooltip_layout(&v, Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H }, false);
    let style = |label: &str| items.iter().find_map(|i| match &i.kind {
        Kind::Text { text, size, color, .. } if text == label => Some((*size, *color)),
        _ => None,
    });
    assert_eq!(style("ABCD🌙").unwrap().0, 20.0);
    assert_eq!(style("ABCDE").unwrap().0, 40.0);
    assert!(style("↑↑↑↑").unwrap().1[2] > 0.8);
    assert!(style("↑↑").unwrap().1[2] < 0.3);
    assert!(style("zero").is_none());
}

#[test]
fn status_tooltip_draws_prefab_panel_rows_and_hides_empty() {
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    let items = status_tooltip_layout(&tooltip_view(), screen, false);
    let has_text = |t: &str| items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t));
    let root = items.iter().find(|i| i.path == "/StatusTooltip2D").expect("корень подсказки");
    assert!((root.rect.w - 600.0).abs() < 0.5 && (root.rect.h - 826.35).abs() < 0.5, "{:?}", root.rect);
    assert!(matches!(&root.kind, Kind::Image { sprite: Some(s), .. } if s.png == "tuuti.png"));
    let Kind::Image { color, .. } = &root.kind else { unreachable!() };
    let alpha = color[3] * root.alpha;
    for (behind, expected) in [([249, 227, 255], [208, 235, 252]), ([77, 35, 207], [196, 226, 248])] {
        for (i, base) in [205, 236, 253].into_iter().enumerate() {
            let value = base as f32 * alpha + behind[i] as f32 * (1.0 - alpha);
            assert!((value - expected[i] as f32).abs() <= 3.0, "{behind:?}: {i} {value}");
        }
    }
    assert!(!has_text("あそぶ"), "ActionName: m_IsActive 0 и код не включает");
    assert!(has_text("Поболтаем?!!") && has_text("Можно обсудить со зрителями любую тему."));
    assert!(has_text("Подписчики") && has_text("↑") && has_text("Прилежный стример: бонус") && has_text("×2"));
    assert!(has_text("Напряжение") && has_text("5") && has_text("↑↑↑↑") && has_text("→") && has_text("25"));
    assert!(has_text("Комментарии") && has_text("2") && has_text("1"));
    assert!(has_text("Бонусы за стрим"));
    assert!(has_text("Вечер") && has_text("Ночь") && has_text("▶") && has_text("Наступит новый день"));
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_status_stress.png")), "иконка главного стата");

    let arrow_color = |t: &str| items.iter().find_map(|i| match &i.kind {
        Kind::Text { text, color, .. } if text == t => Some(*color),
        _ => None,
    });
    assert!(arrow_color("↑↑↑↑").is_some_and(|c| c[2] > 0.8 && c[0] < 0.2), "синие стрелки главного стата");
    assert!(arrow_color("↓↓").is_some_and(|c| c[0] > 0.5 && c[2] < 0.3), "красные стрелки счётчика");

    assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())));
}


#[test]
fn status_tooltip_slides_to_opposite_side() {
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    let right = status_tooltip_layout(&tooltip_view(), screen, false);
    let left = status_tooltip_layout(&tooltip_view(), screen, true);
    let rect = |v: &[Item]| v.iter().find(|i| i.path == "/StatusTooltip2D").unwrap().rect;
    assert!(rect(&right).x > 960.0 - 300.0, "{:?}", rect(&right));
    assert!(rect(&left).x < 960.0 - 300.0, "{:?}", rect(&left));
    assert!((rect(&right).x + rect(&right).w / 2.0 - (960.0 + 406.0)).abs() < 0.5);
    assert!((rect(&left).x + rect(&left).w / 2.0 - (960.0 - 406.0)).abs() < 0.5);

    let empty = StatusTooltipView::default();
    let items = status_tooltip_layout(&empty, screen, false);
    assert!(items.iter().all(|i| !matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())));
    assert!(!items.iter().any(|i| i.path.contains("/TimeArrows") || i.path.ends_with("/Before") || i.path.ends_with("/After") || i.path.ends_with("/TimePass")));
    assert!(!items.iter().any(|i| i.path.contains("/BonusLine")));
}

fn m(s: &str, size: f32) -> f32 {
    crate::ui::text_width(s, size)
}


fn set_jimaku(v: &mut StreamView, text: &str, shown: usize) {
    let (_, plate) = jimaku_layout(text, &m);
    let visible: String = jimaku_display(text).chars().take(shown).collect();
    v.jimaku = wrap_measure(&visible, JIMAKU_TEXT_W, 24.0, &m).join("\n");
    v.jimaku_plate = Some(plate);
}

fn stream_view() -> StreamView {
    let mut v = StreamView {
        anti: None,
        speed_tint: 0.0,
        title: "T".into(),
        detail: "5人が視聴中".into(),
        jimaku: String::new(),
        jimaku_plate: None,
        comments: vec![
            StreamComment { id: 7, text: "かわいい".into(), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false },
            StreamComment { id: 8, text: "草".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false },
        ],
        read_comments: vec![],
        hover: None,
        deletion_tints: std::collections::HashMap::new(),
        scroll: 0.0,
        ame_frame: Some("stream_ame_idle_normal_000_0.png".into()),
        bg: None,
        no_chair: true,
        speed: 0,
        speed_locked: false,
        paused: false,
        start_read: false,
        uncontrollable: false,
        progress: 0.5,
        end_card: false,
    };
    set_jimaku(&mut v, "こんにちは", 5);
    v
}

#[test]
fn ideon_hides_speed_and_skip_hits() {
    let mut v = stream_view();
    v.speed_locked = true;
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let (_, hits) = window_layout_ex(&prefabs(), "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(!hits.iter().any(|h| matches!(h.action.as_str(), "live:speed" | "live:skip")));
}

#[test]
fn stream_window_shows_comments_and_subtitle() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let v = stream_view();
    let ame_items = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None).0;
    assert!(ame_items.iter().any(|i| i.path.ends_with("/tenArea/ame") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_ame_idle_normal_000_0.png"))), "Аме рисуется в tenArea");
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let at = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect;

    assert!((at("かわいい").y - at("草").y - 30.0).abs() < 0.5, "строки комментариев идут сверху вниз по высоте плашки: {:?} {:?}", at("かわいい"), at("草"));
    at("こんにちは");
    at("5人が視聴中");
    assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "顔がいい")), "плейсхолдеры скрыты");
    assert_eq!(hits.iter().filter(|h| h.action.starts_with("comment:")).count(), 1);
    assert!(hits.iter().any(|h| h.action == "live:speed"), "{hits:?}");
    assert!(hits.iter().any(|h| h.action == "live:skip"), "{hits:?}");

    let fill = items.iter().find(|i| i.path.ends_with("/Slider/Fill Area/Fill")).expect("Fill");
    assert!((fill.rect.w - 318.0).abs() < 0.5, "{:?}", fill.rect);
}

#[test]
fn stream_comments_use_source_heights_and_show_tail() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };

    let comments: Vec<StreamComment> = (0..20)
        .map(|i| StreamComment { id: i, text: format!("коммент {i}"), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false })
        .collect();
    let mut v = stream_view();
    v.comments = comments;
    let (items, _hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    assert!(texts.contains(&"коммент 19"), "последний комментарий виден");
    assert!(!texts.contains(&"коммент 0"), "старые за пределами Viewport не рисуются");

    let mut v2 = stream_view();
    v2.comments = vec![StreamComment { id: 1, text: "SUPER".into(), clickable: false, pickable: false, bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]), height: 10.0, deleted: false }];
    let (items2, hits2) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v2), None, None, None);
    assert!(items2.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "SUPER")));
    assert!(!hits2.iter().any(|h| h.action.starts_with("comment:")), "цветной суперчат не кликабелен");

    let bar = items2.iter().find(|i| matches!(&i.kind, Kind::Image { color, .. } if (color[0] - 161.0 / 255.0).abs() < 1e-6)).expect("цветная плашка суперчата");
    assert!(matches!(&bar.kind, Kind::Image { sprite: Some(s), .. } if s.png == "__solid"), "фон суперчата — заливка");
    assert!((bar.rect.h - 10.0).abs() < 0.1);

    let mut v3 = stream_view();
    v3.comments = vec![StreamComment { id: 2, text: "с ответом".into(), clickable: true, pickable: true, bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]), height: 10.0, deleted: false }];
    v3.hover = Some(2);
    let items3 = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v3), None, None, None).0;
    assert!(items3.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), color, .. } if s.png == "__solid" && (color[0] - 250.0 / 255.0).abs() < 1e-6)), "жёлтая подсветка hirou");
    assert_eq!(live::slot_height("", true), 10.0);
    assert_eq!(live::slot_height("abc", false), 30.0);
}

#[test]
fn stream_comments_are_bottom_aligned_and_drop_old_slots() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let comments: Vec<StreamComment> = (0..20)
        .map(|i| StreamComment { id: i, text: format!("коммент {i}"), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false })
        .collect();
    let mut v = stream_view();
    v.comments = comments;
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let view = items.iter().find(|i| i.path.ends_with("/Scroll View/Viewport")).expect("Viewport").rect;

    let mut seen: Vec<(u32, Rect)> = hits.iter().filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok()).map(|id| (id, h.rect))).collect();
    seen.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(seen.first().map(|x| x.0), Some(6), "видны комментарии 6..19: {seen:?}");
    assert_eq!(seen.last().map(|x| x.0), Some(19));
    for (id, rect) in &seen {
        assert!(rect.y >= view.y - 0.01 && rect.y + rect.h <= view.y + view.h + 0.01, "комментарий {id} вне Viewport: {rect:?} vs {view:?}");
    }
    let newest = seen.last().unwrap().1;
    assert!((newest.y - view.y).abs() < 0.01, "новый комментарий прижат к низу: {newest:?} vs {view:?}");

    assert!(((seen[seen.len() - 1].1.y - seen[seen.len() - 2].1.y).abs() - 30.0).abs() < 0.01);
}

#[test]
fn stream_comment_scroll_reveals_older_and_keeps_hits_inside_viewport() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let comments: Vec<StreamComment> = (0..20)
        .map(|i| StreamComment { id: i, text: format!("коммент {i}"), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false })
        .collect();
    let limit = stream_scroll_limit(&comments);
    assert!((limit - 160.0).abs() < 0.01, "20*30 - 440 = 160: {limit}");
    let mut v = stream_view();
    v.comments = comments.clone();
    let (_, rest) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let newest_at_rest = rest.iter().find(|h| h.action == "comment:19").expect("новый виден").rect;
    v.scroll = 90.0;
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let view = items.iter().find(|i| i.path.ends_with("/Scroll View/Viewport")).expect("Viewport").rect;
    let ids: Vec<u32> = hits.iter().filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok())).collect();
    assert!(!ids.contains(&19), "последний комментарий ушёл под нижний край: {ids:?}");
    assert!(!ids.contains(&0) || ids.contains(&1), "старые дорисовываются по мере прокрутки: {ids:?}");
    for h in hits.iter().filter(|h| h.action.starts_with("comment:")) {
        assert!(h.rect.y >= view.y - 0.01 && h.rect.y + h.rect.h <= view.y + view.h + 0.01, "{} вне Viewport: {:?} vs {view:?}", h.action, h.rect);
    }

    let moved = hits.iter().find(|h| h.action == "comment:15").expect("15 в кадре").rect;
    let before = rest.iter().find(|h| h.action == "comment:15").unwrap().rect;
    assert!((before.y - moved.y - 90.0).abs() < 0.01, "сдвиг ленты: {before:?} → {moved:?}");
    let _ = (newest_at_rest, items);

    v.scroll = limit;
    let (_, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(hits.iter().any(|h| h.action == "comment:0"), "наверху истории первый комментарий");
    assert!(hits.iter().any(|h| h.action == "comment:13"), "новые ещё в кадре");
}

#[test]
fn stream_background_and_chair_follow_live_bg_view() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    v.bg = Some("bg_stream_shield_silver.png");
    v.no_chair = false;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);

    assert!(items.iter().any(|i| i.path.ends_with("/eizo/tenBg") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bg_stream_shield_silver.png")));

    assert!(!items.iter().any(|i| i.path.ends_with("/eizo/nochair")));
    v.no_chair = true;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(items.iter().any(|i| i.path.ends_with("/eizo/nochair") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bg_stream_no_chair.png")));
}

#[test]
fn stream_multiline_comment_lines_do_not_overlap() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    let text = "какая миленькая! СИМПОТЯЖКА";
    let lines = crate::ui::wrap_px(&live::display_text(text), 296.0, 24.0);
    assert!(lines.len() >= 2, "тест должен быть многострочным: {lines:?}");

    let height = live::slot_height(text, false);
    assert!((height - 30.0 * lines.len() as f32).abs() < 0.01, "{height} vs {} строк", lines.len());
    v.comments = vec![StreamComment { id: 1, text: text.into(), clickable: true, pickable: false, bg: None, height, deleted: false }];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let slot = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)")).unwrap().rect;
    let (trect, size, align) = items.iter().find_map(|i| match &i.kind {
        Kind::Text { size, align, .. } if i.path.ends_with("/CommentParent/HaishinComment (1)/Text") => Some((i.rect, *size, *align)),
        _ => None,
    }).expect("текст комментария");

    let row = (align & 15) / 3;
    assert_eq!(row, 0, "многострочный текст прижат к верху слота");
    assert!(trect.h >= lines.len() as f32 * size * 1.25 - 0.01, "рект текста покрывает все строки: {trect:?}, {} строк", lines.len());
    assert!((trect.y - slot.y).abs() < 0.01 && (trect.h - slot.h).abs() < 0.01, "рект текста = слот: {trect:?} {slot:?}");


    let lh = size * 1.25;
    let block_top = crate::ui::text_block_top(trect.y, trect.h, lh, lines.len(), row);
    let mut prev_bottom = f32::MIN;
    for i in 0..lines.len() {
        let baseline = block_top + size + i as f32 * lh - size * 0.2;
        let cell_top = baseline - size;
        assert!(cell_top >= prev_bottom - 0.01, "строка {i} наезжает на предыдущую: {cell_top} < {prev_bottom}");
        prev_bottom = baseline;
        assert!(baseline <= slot.y + slot.h + 0.01, "строка {i} вылезает из слота: {baseline} > {}", slot.y + slot.h);
    }
    assert!(block_top >= slot.y - 0.01, "блок строк не уезжает выше слота: {block_top} < {}", slot.y);
}

#[test]
fn stream_comment_text_rect_stays_inside_slot() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();

    v.comments = vec![StreamComment {
        id: 1,
        text: "один\nдва\nтри\nчетыре\nпять".into(),
        clickable: true,
        pickable: false,
        bg: None,
        height: 120.0,
        deleted: false,
    }];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let slot = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)")).unwrap().rect;
    let text = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)/Text")).unwrap().rect;
    assert!((text.y - slot.y).abs() < 0.01, "текст начинается от верха слота: {text:?} {slot:?}");
    assert!(text.y >= slot.y - 0.01 && text.y + text.h <= slot.y + slot.h + 0.01, "текст внутри слота: {text:?} {slot:?}");
}

#[test]
fn stream_comment_icon_is_fixed_from_prefab() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    v.comments = vec![StreamComment { id: 1, text: "草".into(), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false }];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);


    let icons: Vec<&Item> = items.iter().filter(|i| i.path.contains("/CommentParent/") && i.path.ends_with("/Icon")).collect();
    assert_eq!(icons.len(), 1, "значок только у видимого слота");
    let icon = icons[0];
    assert!(matches!(&icon.kind, Kind::Image { sprite: Some(s), .. } if s.png == "CommentIcon_0.png"));
    assert_eq!((icon.rect.w, icon.rect.h), (16.0, 16.0));
    let slot_left = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)")).expect("слот").rect.x;
    assert!((icon.rect.x - (slot_left + 10.0)).abs() < 0.01, "Icon в 10 px от левого края: {:?}", icon.rect);
}

#[test]
fn stream_comment_click_and_hover_match_livecomment() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    v.comments = vec![
        StreamComment { id: 1, text: "обычный".into(), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false },
        StreamComment { id: 2, text: "с ответом".into(), clickable: true, pickable: true, bg: None, height: 30.0, deleted: false },
        StreamComment { id: 3, text: "SUPER".into(), clickable: false, pickable: false, bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]), height: 10.0, deleted: false },
    ];
    v.hover = Some(2);
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let acts: Vec<&str> = hits.iter().filter(|h| h.action.starts_with("comment:")).map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"comment:1") && acts.contains(&"comment:2"), "клики hirou/sakujo: {acts:?}");
    assert!(!acts.contains(&"comment:3"), "цветной суперчат не кликабелен");

    let pick = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (2)")).expect("слот 2");
    assert!(matches!(&pick.kind, Kind::Image { color, .. } if (color[0] - 250.0 / 255.0).abs() < 0.01 && color[3] == 1.0), "{:?}", pick.kind);

    assert!(!items.iter().any(|i| i.path.ends_with("/Alert")));
    v.hover = Some(1);
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(items.iter().any(|i| i.path.ends_with("/CommentParent/HaishinComment (1)/Alert")), "значок удаления у обычного комментария");

    let sup = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (3)")).expect("слот 3");
    assert!(matches!(&sup.kind, Kind::Image { color, .. } if (color[0] - 161.0 / 255.0).abs() < 0.01), "{:?}", sup.kind);
}

#[test]
fn broadcast_scroll_background_tracks_reading_state() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    for (disabled, reading) in [(false, false), (true, false), (false, true)] {
        let mut v = stream_view();
        v.uncontrollable = disabled;
        v.start_read = reading;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let panel = items.iter().find(|i| i.path.ends_with("/Body/Scroll View")).unwrap();
        assert_eq!(panel.sprite().unwrap().png, "__solid");
        assert!(matches!(panel.kind, Kind::Image {color, ..} if color == crate::live::read_panel_background(disabled, reading)));
    }
}

#[test]
fn stream_read_panel_shows_two_picked_comments() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    v.read_comments = vec![
        StreamComment { id: 5, text: "первый".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false },
        StreamComment { id: 6, text: "второй".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false },
    ];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let panel = items.iter().find(|i| i.path.ends_with("/YomucommentParent")).expect("панель よむコメント").rect;
    let a = items.iter().find(|i| i.path == "stream/yomu/0/text").expect("первый подобранный");
    let b = items.iter().find(|i| i.path == "stream/yomu/1/text").expect("второй подобранный");
    assert!(matches!(&a.kind, Kind::Text { text, .. } if text == "первый"));
    assert!(matches!(&b.kind, Kind::Text { text, .. } if text == "второй"));
    assert!((b.rect.x - a.rect.x - 380.0).abs() < 0.01, "вторая ячейка через 20 px");
    assert!(a.rect.y >= panel.y && b.rect.y + b.rect.h <= panel.y + panel.h);
    assert!(items.iter().any(|i| i.path == "stream/yomu/0/icon" && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "CommentIcon_0.png")));

    v.read_comments.push(StreamComment { id: 7, text: "третий".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false });
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(!items.iter().any(|i| i.path == "stream/yomu/2/text"));

    let mut empty = stream_view();
    empty.read_comments.clear();
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&empty), None, None, None);
    assert!(!items.iter().any(|i| i.path.starts_with("stream/yomu/")));
    let mut off = stream_view();
    off.read_comments = v.read_comments.clone();
    off.uncontrollable = true;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&off), None, None, None);
    assert!(!items.iter().any(|i| i.path.ends_with("/YomucommentParent")), "панель скрыта");
    assert!(!items.iter().any(|i| i.path.starts_with("stream/yomu/")));
}

#[test]
fn stream_speed_label_and_end_card_follow_live() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    v.speed = 1;
    v.paused = false;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("HaishinSpeed_2").unwrap())), "подпись скорости 2");
    v.paused = true;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("System_ChoosingComment").unwrap())), "при наведении — «выбираю комментарий»");
    v.paused = false;
    v.end_card = true;
    v.ame_frame = None;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(items.iter().any(|i| i.path.ends_with("/EndCard") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_cho_end.png"))), "заставка конца стрима");
    assert!(!items.iter().any(|i| i.path.ends_with("/tenArea/ame")), "Аме скрыта за заставкой");
}

#[test]
fn stream_anti_balloon_uses_script_text() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    let layout = |v: &StreamView| window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(v), None, None, None).0;
    assert!(!layout(&v).iter().any(|i| i.path.contains("/eizo/anti")));
    v.anti = Some("Test anti-comment".into());
    let items = layout(&v);
    let balloon = items.iter().find(|i| i.path.ends_with("/eizo/anti")).unwrap();
    let label = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Test anti-comment")).unwrap();
    assert!(label.rect.x >= balloon.rect.x && label.rect.x + label.rect.w <= balloon.rect.x + balloon.rect.w);
}

#[test]
fn stream_jimaku_is_typed_by_chars() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    set_jimaku(&mut v, "こんにちは", 2);
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    assert!(texts.contains(&"こん"), "показаны первые два символа: {texts:?}");
    assert!(!texts.contains(&"こんにちは"));

    let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).expect("плашка").rect;
    assert!(plate.w > 20.0 && plate.h > 20.0);
}

#[test]
fn stream_jimaku_russian_reference_crop() {
    let p = prefabs();
    let mut v = stream_view();
    set_jimaku(&mut v, "Всем привет с небес!", 100);
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let item = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).unwrap();
    let video = item("/eizo/tenBg").rect;
    let plate = item("/eizo/jimaku");
    let text = item("/eizo/jimaku/Text (TMP)");
    let k = 702.0 / video.w;
    let x = |v: f32| 17.0 + (v - video.x) * k;
    let y = |v: f32| 214.0 - (v - video.y) * k;
    let b = plate.rect;
    assert!((x(b.x) - 136.0).abs() < 1.0 && (x(b.x + b.w) - 600.0).abs() < 1.0);
    assert!((y(b.y) - 161.0).abs() < 2.0 && (y(b.y + b.h) - 110.0).abs() < 2.0);
    assert!(matches!(plate.kind, Kind::Image { color: [0.3019608, 0.13725491, 0.8117647, 0.8], .. }));
    assert!(matches!(text.kind, Kind::Text { color: [1.0, 1.0, 1.0, 1.0], .. }));
    assert!((x(text.rect.x + text.rect.w / 2.0) - 368.0).abs() < 1.0);
    assert!((y(text.rect.y + text.rect.h / 2.0) - 133.0).abs() < 1.0);
    let track = item("/Slider/Background").rect;
    assert!((y(track.y + track.h / 2.0) - 179.0).abs() < 2.0);
}

#[test]
fn stream_jimaku_plate_is_sized_and_placed_by_content() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let mut v = stream_view();
    set_jimaku(&mut v, "короткая\nстрока подлиннее", 1000);
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).expect("плашка").rect;
    let text = items.iter().find(|i| i.path.ends_with("/eizo/jimaku/Text (TMP)")).expect("текст").rect;
    let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).expect("eizo").rect;

    let eizo_bottom = eizo.y;
    let widest = crate::ui::text_width("строка подлиннее", 24.0).max(crate::ui::text_width("короткая", 24.0));
    assert!((plate.w - (widest + 60.0).max(460.0)).abs() < 0.5, "ширина = max(460, строки+60): {plate:?} widest={widest}");
    assert!((plate.h - (2.0 * 30.0 + 20.0)).abs() < 0.5, "высота = строки*30+20: {plate:?}");

    assert!((plate.y + plate.h / 2.0 - (eizo_bottom + 93.0)).abs() < 0.5, "2 строки: центр на 93 от низа eizo: {plate:?} {eizo:?}");
    assert!(plate.y >= eizo_bottom && plate.y + plate.h <= eizo_bottom + eizo.h / 2.0, "плашка в нижней половине кадра: {plate:?} {eizo:?}");
    assert!((plate.x + plate.w / 2.0 - (eizo.x + eizo.w / 2.0)).abs() < 0.5, "плашка по центру eizo");
    assert!(text.x >= plate.x + 30.0 - 0.01 && text.x + text.w <= plate.x + plate.w - 30.0 + 0.01, "текст внутри по X: {text:?} {plate:?}");
    assert!(text.y >= plate.y && text.y + text.h <= plate.y + plate.h, "текст внутри по Y: {text:?} {plate:?}");

    let fill_i = items.iter().position(|i| i.path.ends_with("/Slider/Fill Area/Fill")).expect("fill");
    let jim_i = items.iter().position(|i| i.path.ends_with("/eizo/jimaku")).expect("jimaku");
    assert!(jim_i > fill_i, "субтитр рисуется поверх слайдера");
    let fill = items[fill_i].rect;
    assert!(fill.y >= eizo.y && fill.y + fill.h <= eizo.y + eizo.h * 0.25, "слайдер в нижней части eizo: {fill:?} {eizo:?}");
    assert!(plate.y > fill.y + fill.h, "плашка над дорожкой: {fill:?} {plate:?}");
}

#[test]
fn stream_jimaku_long_line_wraps_inside_eizo() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
    let long = "Я ваша кавайная ангел-гяру... Или по-простому Ан-гяр! Самая милая на свете девушка и настоящий ангел.";
    for text in [long.to_string(), "I am your cute angel-gyaru... Or simply An-gyar! The cutest girl in the world and a real angel.".to_string()] {
        let mut v = stream_view();
        set_jimaku(&mut v, &text, 9999);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).expect("плашка").rect;
        let text_item = items.iter().find(|i| i.path.ends_with("/eizo/jimaku/Text (TMP)")).expect("текст");
        let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).expect("eizo").rect;
        assert!(plate.w <= JIMAKU_TEXT_W + 60.0 + 0.5, "плашка не шире eizo: {plate:?}");
        assert!(plate.x >= eizo.x - 0.01 && plate.x + plate.w <= eizo.x + eizo.w + 0.01, "плашка внутри eizo: {plate:?} {eizo:?}");
        assert!((plate.x + plate.w / 2.0 - (eizo.x + eizo.w / 2.0)).abs() < 0.5, "центр плашки = центр eizo");
        let shown = match &text_item.kind { Kind::Text { text, .. } => text.clone(), _ => panic!() };
        assert!(shown.contains('\n'), "длинная строка переносится по словам: {shown:?}");
        for line in shown.split('\n') {
            let lw = m(line, 24.0);
            assert!(lw <= plate.w - 60.0 + 0.01, "строка шире плашки: {line:?} {plate:?}");

            let lx = text_item.rect.x + (text_item.rect.w - lw) / 2.0;
            assert!(lx >= plate.x + 30.0 - 0.01, "строка левее плашки: {line:?} lx={lx} plate={plate:?}");
        }
        assert!(text_item.rect.x >= plate.x + 30.0 - 0.01 && text_item.rect.x + text_item.rect.w <= plate.x + plate.w - 30.0 + 0.01);
    }
}

#[test]
fn stream_jimaku_y_follows_line_count() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };

    for (lines, y) in [(1usize, 78.0f32), (3, 108.0), (4, 123.0), (5, 138.0), (6, 153.0), (7, 168.0)] {
        let text = (0..lines).map(|i| format!("строка {i}")).collect::<Vec<_>>().join("\n");
        let mut v = stream_view();
        set_jimaku(&mut v, &text, 9999);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).unwrap().rect;
        let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).unwrap().rect;
        let eizo_bottom = eizo.y;
        assert!((plate.y + plate.h / 2.0 - (eizo_bottom + y)).abs() < 0.5, "{lines} строк: {plate:?} {eizo:?}");
        assert!((plate.h - (lines as f32 * 30.0 + 20.0)).abs() < 0.5, "{lines} строк: {plate:?}");
        assert!(plate.y >= eizo_bottom - 0.01 && plate.y + plate.h <= eizo_bottom + eizo.h, "{lines} строк выходит за кадр: {plate:?} {eizo:?}");
    }
    let lines = wrap_measure("одна\nдве\nтри", JIMAKU_TEXT_W, 24.0, &m);
    let pl = jimaku_plate_from(&lines, &m);
    assert_eq!(pl.y, 55.0);
    assert_eq!(pl.h, 3.0 * 30.0 + 20.0);
}

#[test]
fn closed_start_menu_is_not_drawn() {
    let list = draw_list(&main_scene(), None);
    assert!(!list.iter().any(|i| i.path.contains("/StartMenu/")), "боковое меню «Button» не должно торчать на рабочем столе");
}

#[test]
fn start_menu_awake_restores_visible_rows_and_taskbar_actions() {
    let mut roots = main_scene();
    for name in ["NewGameButton", "LoadGame", "shutdown"] {
        set_active(&mut roots, name, false);
    }
    set_active(&mut roots, "ControllerGuide", true);
    init_start_menu(&mut roots);
    let items = draw_list_ex(&roots, None, true);
    assert!(!items.iter().any(|i| i.path.contains("/StartMenu/ControllerGuide")));
    let hits = shortcuts_ex(&roots, true);
    let menu = items.iter().find(|i| i.path.ends_with("/StartMenu")).unwrap().rect;
    assert_eq!(hits.iter().filter(|h| h.is_start_entry()).count(), 6);
    assert!(!shortcuts_ex(&roots, false).iter().any(Hit::is_start_entry));
    let mut y = menu.y;
    for app in ["ShutDownDialog", "RebootDialog", "ControlPanel", "MyPicture", "LoadData", "@newgame"] {
        let hit = hits.iter().find(|h| h.on_taskbar && h.app == app && h.name != "DayButton").unwrap();
        assert!(hit.enabled(false), "{app}");
        let suffix = format!("/StartMenu/{}", hit.name);
        let row = items.iter().find(|i| i.path.ends_with(&suffix)).unwrap().rect;
        assert_eq!(row.x, menu.x + 12.0);
        assert_eq!(row.x + row.w, menu.x + menu.w);
        assert_eq!((hit.rect.x, hit.rect.w), (row.x, row.w));
        assert_eq!(hit.rect.y, y);
        y += hit.rect.h;
    }
    assert!(hits.iter().find(|h| h.app == "@start").unwrap().enabled(false));
    assert!(!hits.iter().find(|h| h.name == "DayButton").unwrap().enabled(false));
    assert!(!hits.iter().find(|h| h.name == "PoketterShortcut").unwrap().enabled(false));
}

#[test]
fn start_menu_localizes_button_and_open_menu() {
    let roots = main_scene();
    for open in [false, true] {
        let items = draw_list_ex(&roots, None, open);
        for (suffix, id) in [
            ("/StartButton/Text (TMP)", "Start_Menu_Open"),
            ("/StartMenu/logo", "Common_NGO"),
            ("/StartMenu/NewGameButton/ButtonText", "Start_Menu_Newgame00"),
            ("/StartMenu/LoadGame/ButtonText", "Start_Menu_Continue"),
        ] {
            if !open && suffix.starts_with("/StartMenu/") {
                continue;
            }
            let expected = sys_text(id).unwrap();
            assert!(items.iter().any(|i| i.path.ends_with(suffix) && matches!(&i.kind, Kind::Text { text, .. } if text == &expected)), "{suffix}");
        }
    }
}

#[test]
fn start_menu_opens_with_items() {
    let roots = main_scene();
    assert!(draw_list_ex(&roots, None, true).iter().any(|i| i.path.contains("/StartMenu/")));
    let closed = shortcuts_ex(&roots, false);
    assert!(closed.iter().any(|h| h.app == "@start"));
    assert!(!closed.iter().any(|h| h.app == "RebootDialog"));
    let open = shortcuts_ex(&roots, true);
    for app in ["@newgame", "LoadData", "MyPicture", "ControlPanel", "RebootDialog", "ShutDownDialog"] {
        assert!(open.iter().any(|h| h.app == app), "{app}");
    }
    assert!(!closed.iter().any(|h| h.app == "@newgame"), "скрытое меню не кликается");
}

#[test]
fn dialog_confirm_and_cancel_buttons_are_bound() {
    let p = prefabs();
    let r = Rect { x: 300.0, y: 300.0, w: 812.0, h: 352.0 };
    for (app, ok, cancel) in [
        ("RebootDialog", "reboot:ok", "reboot:cancel"),
        ("ShutDownDialog", "shutdown:ok", "shutdown:cancel"),
    ] {
        let (_, hits) = window_layout(&p, app, app, r, &|_| None);
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&ok), "{app}: {acts:?}");
        assert!(acts.contains(&cancel), "{app}: {acts:?}");
        for a in [ok, cancel] {
            let h = hits.iter().find(|h| h.action == a).unwrap();
            assert!(h.rect.w > 10.0 && h.rect.h > 10.0, "{a}: {:?}", h.rect);
        }
    }
}

#[test]
fn open_start_menu_sits_above_taskbar_with_localized_labels() {
    let list = draw_list_ex(&main_scene(), None, true);
    let texts: Vec<&str> = list.iter().filter(|i| i.path.contains("/StartMenu/")).filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    for t in ["はじめから", "つづきから", "マイピクチャ", "コントロールパネル", "再起動", "シャットダウン"] {
        assert!(texts.contains(&t), "{t} нет среди {texts:?}");
    }
    let btn = |n: &str| list.iter().find(|i| i.path.ends_with(&format!("/{n}"))).unwrap().rect;
    assert!(btn("NewGameButton").y > btn("shutdown").y, "пункты идут сверху вниз");
    assert!(btn("shutdown").y >= 48.0 - 0.5, "низ меню не ниже 48 px от края");
}

#[test]
fn jine_messages_stay_inside_window() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 100.0, w: 574.0, h: 630.0 };
    let msgs = (0..40).map(|i| (i % 2 == 0, format!("message number {i} with some text"))).collect();
    let (items, _) = window_layout_ex(&p, "Jine", "JINE", r, &|_| None, None, None, Some(&JineView { msgs, ..Default::default() }), None, None);
    let top = r.y + r.h;
    for i in items.iter().filter(|i| i.path.starts_with("jine/")) {
        assert!(i.rect.y + i.rect.h <= top - 30.0 && i.rect.y >= r.y, "{} {:?} вне окна {:?}", i.path, i.rect, r);
    }
    assert!(items.iter().any(|i| i.path == "jine/balloon"));
}

#[test]
fn jine_height_after_replacing_history_and_resizing() {
    let mut msgs = vec![(true, "а".into()); 40];
    let original = jine_content_height(&msgs, 550.0);
    msgs[4].1 = "Аме 💙 ".repeat(60);
    let changed = jine_content_height(&msgs, 550.0);
    assert!(changed > original);
    assert!(jine_content_height(&msgs, 240.0) > changed);
    msgs.truncate(4);
    msgs.resize(40, (true, "а".into()));
    assert_eq!(jine_content_height(&msgs, 550.0), original);
}

#[test]
fn jine_window_draws_balloons_bottom_up() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 620.0, h: 680.0 };
    let v = JineView { msgs: vec![(true, "first from ame".into()), (false, "my answer".into()), (true, "latest".into())], ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Jine", "JINE", r, &|_| None, None, None, Some(&v), None, None);
    let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
    assert!(y("latest") < y("my answer") && y("my answer") < y("first from ame"), "новые сообщения ниже");
    let ame_x = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "latest")).unwrap().rect.x;
    let me_x = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "my answer")).unwrap().rect.x;
    assert!(me_x > ame_x, "реплики игрока справа");
    assert!(items.iter().filter(|i| i.path == "jine/balloon").count() == 3);
}

#[test]
fn blocked_poketter_replaces_feed_with_localized_notice() {
    let r = Rect { x: 0.0, y: 0.0, w: 600.0, h: 800.0 };
    let (items, _) = window_layout_dyn(&prefabs(), "Poketter", "", r, &|_| None, &Dyn { blocked_poketter: true, ..Default::default() });
    for key in ["Poketter_Blocked_Header", "Poketter_Blocked_Description"] {
        let expected = sys_text(key).unwrap();
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &expected)), "{key}");
    }
    assert!(!items.iter().any(|i| i.path.contains("2DScroll View")));
}

#[test]
fn poketter_window_lists_tweets_top_down() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let tw = |text: &str| PokeTweet { text: text.into(), user: "user".into(), ..Default::default() };
    let mut newest = tw("newest tweet");
    newest.replies = vec![crate::poketter::ReplyView { text: "a reply".into(), user: "N/A".into(), ..Default::default() }];
    let v = PokeView { tweets: vec![newest, tw("older tweet")], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
    assert!(y("newest tweet") > y("older tweet"), "новые твиты сверху");
    y("a reply");
    y(&day_text(3, false));
    assert!(items.iter().any(|i| i.path == "poke/icon"));
    assert!(items.iter().filter(|i| i.path == "poke/reply_icon").count() == 1);
}

#[test]
fn poke_cell_show_matches_poketter_cell_2d_tween() {


    assert_eq!(poke_cell_show(0.0), (0.0, 0.0));
    let (a, s) = poke_cell_show(0.1);
    assert!((s - 5.0 / 9.0).abs() < 0.01 && a == 0.0, "0.1 c: scale {s}, alpha {a}");
    let (a, s) = poke_cell_show(0.4);
    assert!((s - 1.0).abs() < 1e-6 && (a - 0.19).abs() < 0.01, "0.4 c: scale {s}, alpha {a}");
    let (a, s) = poke_cell_show(0.8);
    assert!((s - 1.0).abs() < 1e-6 && (a - 0.75).abs() < 0.01, "0.8 c: scale {s}, alpha {a}");
    let (a, s) = poke_cell_show(1.2);
    assert!((s - 1.0).abs() < 1e-6 && (a - 0.99).abs() < 0.01, "1.2 c: scale {s}, alpha {a}");
    let (a, s) = poke_cell_show(2.0);
    assert_eq!((a, s), (1.0, 1.0));

    assert!((poke_cell_show_duration(100) - 2.3).abs() < 1e-5);
    let prefab = std::fs::read_to_string("assets_export/ExportedProject/Assets/GameObject/TweetPrefab2D_0.prefab").unwrap();
    let milliseconds: f32 = prefab.lines().find_map(|line| line.trim().strip_prefix("_scrollMillisecond: ")).unwrap().parse().unwrap();
    assert_eq!(POKE_SCROLL_S, milliseconds / 1000.0);
}

#[test]
fn poke_reading_click_preserves_tweens_and_next_fast_delay() {
    let source = std::fs::read_to_string("decomp/ngov3/PoketterCell2D.cs").unwrap();
    let show = source.split("private async UniTask Show()").nth(1).unwrap();
    let growth = show.find("await component.DOScaleY").unwrap();
    let fade = show.find("await fader.DOFade(1f, 1f)").unwrap();
    let reading = show.find("await NgoEvent.DelaySkippable(_bodyText.text.Length * 10)").unwrap();
    assert!(growth < fade && fade < reading);
    assert_eq!(poke_text_len("a💖あ"), 4);
    let duration = poke_cell_show_duration(poke_text_len("💖"));
    assert!((duration - 1.32).abs() < 1e-6);
    let mut queue = PokeQueue::default();
    queue.push(1, 0.0);
    queue.push(2, 0.0);
    let duration = poke_cell_show_duration(100);
    assert_eq!(queue.tick(0.0, true, duration), Some(1));
    assert_eq!(queue.skip_reading(1.29), 0.0);
    assert_eq!(queue.tick(1.29, true, duration), None);
    let skipped = queue.skip_reading(1.31);
    assert!((skipped - 0.99).abs() < 1e-5);
    assert_eq!(queue.tick(1.31, false, duration), None);
    assert_eq!(queue.tick(2.40, false, duration), None);
    assert_eq!(queue.tick(2.42, false, duration), Some(2));
    let ages = poke_reply_ages(1.31 + skipped, 100, 1);
    assert!((ages[0] + POKE_REPLY_DELAY_S).abs() < 1e-5);
    let mut single = PokeQueue::default();
    single.push(1, 0.0);
    assert_eq!(single.tick(0.0, true, duration), Some(1));
    assert!(single.skip_reading(1.31) > 0.0);
    single.clear();
    assert_eq!(single.skip_reading(1.31), 0.0);
}

#[test]
fn result_owns_publication_until_the_final_cell_finishes() {
    let mut queue = PokeQueue::default();
    let show = poke_cell_show_duration(100);
    queue.push(1, 0.0);
    assert!(queue.running(0.5));
    assert_eq!(queue.tick(1.101, false, show), Some(1));
    assert!(!queue.loading());
    assert!(queue.running(1.5));
    assert!(queue.running(3.400));
    assert!(!queue.running(3.402));
    queue.push(2, 1.5);
    assert_eq!(queue.tick(4.500, false, show), None);
    assert_eq!(queue.tick(4.502, false, show), Some(2));
    assert!(queue.skip_reading(6.0) > 0.0);
    assert!(!queue.running(6.0));
}

#[test]
fn poke_spawn_all_waits_fast_click_and_previous_animation() {

    let mut q: PokeQueue<&str> = PokeQueue::default();
    q.push("a", 0.0);
    assert!(q.loading(), "`_loading` активен, пока очередь не пуста");
    assert!(q.tick(1.0, false, 2.0).is_none(), "до FAST 1.1 с твит не появляется");
    assert_eq!(q.tick(1.11, false, 2.0), Some("a"));
    assert!(!q.loading(), "последний твит снят — индикатор гаснет (`ShowLoading(false)`)");
    q.push("b", 1.2);
    assert!(q.tick(2.0, false, 2.0).is_none(), "анимация предыдущего твита не прерывается");
    assert!(q.tick(3.0, true, 2.0).is_none(), "клик во время анимации предыдущего теряется");
    assert_eq!(q.tick(4.3, true, 1.0), Some("b"), "клик после анимации пропускает FAST");

    let mut q: PokeQueue<u8> = PokeQueue::default();
    q.push(1, 0.0);
    q.push(2, 0.0);
    assert_eq!(q.tick(0.0, true, 0.5), Some(1), "клик сразу пропускает паузу FAST");
    assert_eq!(q.tick(0.2, true, 0.5), None, "во время анимации клик не действует");
    assert_eq!(q.tick(0.5, false, 0.5), None, "анимация кончилась, но FAST (до 1.6 с) не вышел");
    assert_eq!(q.tick(0.5, true, 0.5), Some(2), "клик после анимации ускоряет FAST");
    assert!(q.is_empty() && !q.loading());


    let mut q: PokeQueue<u8> = PokeQueue::default();
    q.push(1, 0.0);
    assert_eq!(q.tick(1.11, false, 1.0), Some(1));
    q.push(2, 5.0);
    q.resume(10.0);
    assert!(q.tick(10.2, false, 1.0).is_none());
    assert_eq!(q.tick(11.11, false, 1.0), Some(2));
}

#[test]
fn poke_buzz_counts_up_one_second_like_favrtmove() {

    let start = poke_cell_show_duration(10);
    assert_eq!(poke_buzz_text(40_000, start, start, true), "0");
    assert_eq!(poke_buzz_text(40_000, start + 0.5, start, true), "30,000");
    assert_eq!(poke_buzz_text(2_000_000, 0.5, 0.0, true), "1,500,000");
    assert_eq!(poke_buzz_text(2, 0.5, 0.0, true), "2");
    assert_eq!(poke_buzz_text(6, 0.5, 0.0, true), "4");
    assert_eq!(poke_buzz_text(40_000, start + 1.0, start, true), "40K", "по завершении — ConvertGigaNumber");
    assert_eq!(poke_buzz_text(40_000, start + 0.5, start, false), "40K", "ура-аккаунт не считает");
    assert_eq!(poke_buzz_text(40_000, f32::INFINITY, start, true), "40K", "статическая ячейка");
}

#[test]
fn poke_replies_fade_in_after_middle_like_kusorep() {


    let len = 10;
    let ages = poke_reply_ages(5.0, len, 2);
    assert!((ages[0] - 1.4).abs() < 1e-4, "первый ответ: {:?}", ages);
    assert!((ages[1] - 0.5).abs() < 1e-4, "второй — через 0.9 с: {:?}", ages);
    assert_eq!(poke_reply_alpha(-0.1), 0.0, "до своего `Show` ответ невидим");
    assert_eq!(poke_reply_alpha(0.3), 0.0, "рост minHeight 0.6 с — `fader` = 0");
    assert!((poke_reply_alpha(0.75) - 0.75).abs() < 0.02, "fade 0.3 с (OutQuad)");
    assert_eq!(poke_reply_alpha(0.9), 1.0);
}

#[test]
fn poke_feed_expands_and_inserts_each_reply_first() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 800.0 };
    let tweet = PokeTweet {
        text: "a".into(),
        replies: ["first", "second"].map(|s| crate::poketter::ReplyView {
            text: s.into(), ..Default::default()
        }).to_vec(),
        ..Default::default()
    };
    let frame = |age| {
        let view = PokeView {
            tweets: vec![tweet.clone(), PokeTweet { text: "older".into(), ..Default::default() }],
            anims: vec![CellAnim::at(age, 1, 2)], day: 3, scroll: 0.0, extra: 0,
            clip_bottom: 0.0, loading: None, loading_bottom: false,
        };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view), None);
        let y = |s: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == s)).map(|i| i.rect.y);
        (y("older").unwrap(), y("first"), y("second"))
    };
    assert!(frame(0.1).0 > frame(0.3).0);
    let start = poke_cell_show_duration(1) + POKE_REPLY_DELAY_S;
    let before = frame(start);
    let mid = frame(start + 0.3);
    let one = frame(start + 0.8);
    assert!(((before.0 - mid.0) / (before.0 - one.0) - 0.75).abs() < 0.001);
    assert!(mid.1.is_none() && one.1.is_some() && one.2.is_none());
    let both = frame(6.0);
    assert!(both.2.unwrap() > both.1.unwrap());
    assert_eq!(both, frame(f32::INFINITY));
}

#[test]
fn poke_new_tweet_animates_alpha_scale_and_replies_inside_window() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let tw = PokeTweet { text: "new tweet".into(), user: "fan".into(), replies: vec![crate::poketter::ReplyView { text: "re".into(), user: "N/A".into(), ..Default::default() }], ..Default::default() };
    let view = |age: f32| PokeView { tweets: vec![tw.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, anims: vec![CellAnim::at(age, 9, 1)], loading: None, loading_bottom: false };

    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(0.1)), None);
    let body = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "new tweet")).expect("текст твита");
    assert_eq!(body.alpha, 0.0, "во время DOScaleY альфа 0");
    let body_h = body.rect.h;
    let text_size = match &body.kind { Kind::Text { size, .. } => *size, _ => unreachable!() };
    assert!(body_h < POKE_LINE_H && text_size < POKE_BODY_SIZE, "scaleY 5/9 (OutQuad): h {body_h}, size {text_size}");
    assert!(!items.iter().any(|i| i.path == "poke/reply_icon"), "ответы ещё не показаны");

    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(1.2)), None);
    let body = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "new tweet")).expect("текст");
    assert!((body.alpha - 0.99).abs() < 0.02 && (body.rect.h - POKE_LINE_H).abs() < 0.01, "fade: {}", body.alpha);

    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(6.0)), None);
    assert!(items.iter().any(|i| i.path == "poke/reply_icon"), "ответ появился");
    let reply = items.iter().find(|i| i.path == "poke/reply").expect("текст ответа");
    assert!((reply.alpha - 1.0).abs() < 1e-4);
}

#[test]
fn poke_loading_indicator_shows_with_pending_queue_and_shifts_cells() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let tw = PokeTweet { text: "tweet".into(), ..Default::default() };
    let view = |loading: Option<&str>| PokeView { tweets: vec![tw.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, anims: vec![CellAnim::default()], loading: loading.map(str::to_string), loading_bottom: false };
    let (plain, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(None)), None);
    let (shown, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(Some("icon_loading_poketter_003.png"))), None);
    let spinner = shown.iter().find(|i| i.path == "poke/loading").expect("индикатор");
    assert!(matches!(&spinner.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_loading_poketter_003.png"));
    let y = |items: &[Item]| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "tweet")).expect("текст").rect.y;
    assert!((y(&plain) - y(&shown) - 58.0).abs() < 0.01, "`_loading` занимает верхний слот (40 + зазор 18)");
    let mut bottom = view(Some("icon_loading_poketter_003.png"));
    bottom.loading_bottom = true;
    let (older, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&bottom), None);
    let clip = older.iter().find(|i| i.path == "poke").unwrap().rect;
    let loader = older.iter().find(|i| i.path == "poke/loading").unwrap().rect;
    assert_eq!(loader.y, clip.y + 18.0);
    assert_eq!(y(&plain), y(&older));
}

#[test]
fn ending_static_lists_are_drawn() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 806.0, h: 100000.0 };
    let lang = crate::settings::current_lang();
    let tw = crate::master::tweet();
    let first = crate::stream::body_with(tw.find("Ending_Grand_ChoutenTweet008").unwrap(), "OmoteBody", lang);
    let (items, _) = window_layout_ex(&p, "App_Ending_Grand", "…", r, &|_| None, None, None, None, None, None);
    assert!(!items.is_empty(), "Grand: пусто");
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty() && first.contains(text.as_str()))), "Grand: текст первого твита из `tweet.json`");
    assert!(items.iter().filter(|i| i.path == "poke/reply_icon").count() >= 5, "Grand: ответы под твитом");
    let kr = crate::master::krep();
    let rep = crate::stream::body(kr.find("Ending_Setsudan_MobTweet058").unwrap(), lang);
    let (items, _) = window_layout_ex(&p, "App_Ending_Netshut", "…", r, &|_| None, None, None, None, None, None);
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty() && rep.contains(text.as_str()))), "NetShut: текст из `krep.json`");
    assert!(items.iter().filter(|i| i.path == "poke/reply_icon").count() >= 10, "NetShut: строки статического списка");
}

#[test]
fn poketter_clip_marker_stays_inside_window_and_reserves_button() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 100.0, w: 759.0, h: 556.0 };
    let photo = PokeTweet { text: "photo".into(), image: "yakiniku".into(), ..Default::default() };
    let v = PokeView { tweets: vec![photo.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let m = items.iter().find(|i| i.path == "poke").expect("clip marker");
    assert!(m.rect.x >= r.x - 0.5 && m.rect.x + m.rect.w <= r.x + r.w + 0.5, "клип по X внутри окна: {:?}", m.rect);
    assert!(m.rect.y >= r.y - 0.5 && m.rect.y + m.rect.h <= r.y + r.h + 0.5, "клип по Y внутри окна: {:?}", m.rect);
    for i in items.iter().filter(|i| i.path.starts_with("poke/")) {
        assert!(i.rect.x < m.rect.x + m.rect.w && i.rect.x + i.rect.w > m.rect.x, "{} пересекает клип", i.path);
        assert!(i.rect.y < m.rect.y + m.rect.h && i.rect.y + i.rect.h > m.rect.y, "{} пересекает клип", i.path);
    }
    let v = PokeView { tweets: vec![photo], day: 3, scroll: 0.0, extra: 0, clip_bottom: 62.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Result", "R", r, &|_| None, None, None, None, Some(&v), None);
    let m = items.iter().find(|i| i.path == "poke").expect("clip marker");
    assert!(m.rect.y >= r.y + 61.5, "низ клипа поднят над кнопкой «Все»: {:?}", m.rect);
}

#[test]
fn poke_cell_height_counts_wrapped_lines_and_image() {
    let short = PokeTweet { text: "short".into(), ..Default::default() };
    let long = PokeTweet { text: "とても長い文章を何度も繰り返して折り返しを発生させる".repeat(8), ..Default::default() };
    let with_img = PokeTweet { text: "short".into(), image: "yakiniku".into(), ..Default::default() };
    assert!(poke_cell_height(&long) > poke_cell_height(&short) + 100.0);
    assert!((poke_cell_height(&with_img) - poke_cell_height(&short) - 360.0).abs() < 0.01, "картинка добавляет 354+6");
    assert!(poke_wrap(&long.text, POKE_BODY_W, POKE_BODY_SIZE, None).len() >= 2, "длинный текст переносится");
}

#[test]
fn poke_body_and_reply_lines_do_not_autoshrink() {
    let p = prefabs();
    let tweet = PokeTweet { text: "Wide WWW text ".repeat(12), replies: vec![crate::poketter::ReplyView { text: "Wide WWW reply ".repeat(12), user: "fan".into(), ..Default::default() }], ..Default::default() };
    let v = PokeView { tweets: vec![tweet], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 1200.0 };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let lines: Vec<_> = items.iter().filter(|i| i.path == "poke/body" || i.path == "poke/reply").collect();
    assert!(lines.len() > 2);
    assert!(lines.iter().all(|i| matches!(&i.kind, Kind::Text { align, .. } if align & TEXT_NO_SHRINK != 0)));
}

#[test]
fn poke_measured_layout_and_scroll_share_line_breaks() {
    fn measure(s: &str, size: f32) -> f32 {
        s.chars().map(|c| if c == 'W' { size } else { size * 0.3 }).sum()
    }
    let p = prefabs();
    let tweet = PokeTweet { text: "WWWWWWWW words ".repeat(12), replies: vec![crate::poketter::ReplyView { text: "WWWWWWWW reply ".repeat(8), user: "fan".into(), ..Default::default() }], ..Default::default() };
    let r = Rect { x: 0.0, y: 0.0, w: 420.0, h: 450.0 };
    let view = |scroll| PokeView { tweets: vec![tweet.clone()], scroll, ..Default::default() };
    let layout = |v: &PokeView| window_layout_dyn(&p, "Poketter", "P", r, &|_| None, &Dyn { poke: Some(v), poke_measure: Some(measure), ..Default::default() }).0;
    let first = layout(&view(0.0));
    let clip = first.iter().find(|i| i.path == "poke").unwrap().rect;
    let height = poke_content_height_measured(std::slice::from_ref(&tweet), 0, clip.w, Some(measure));
    let items = layout(&view((height - clip.h).max(0.0)));
    for item in first.iter().chain(&items).filter(|i| i.path == "poke/body" || i.path == "poke/reply") {
        if let Kind::Text { text, size, .. } = &item.kind {
            assert!(measure(text, *size) <= item.rect.w + 0.01, "{text:?} {:?}", item.rect);
            assert!(item.rect.x + item.rect.w <= clip.x + clip.w + 0.01);
        }
    }
    assert!(items.iter().any(|i| i.path == "poke/sen"), "last cell reachable at scroll limit");
}

#[test]
fn poke_photo_reserves_space_for_counts_replies_and_the_next_post() {
    let p = prefabs();
    let rect = Rect { x: 0.0, y: 0.0, w: 820.0, h: 1024.0 };
    let post = PokeTweet {
        text: "First line\nSecond line\n\nLast line".into(),
        omote: true, rt: 39, fav: 991,
        replies: vec![crate::poketter::ReplyView { text: "Reply".into(), ..Default::default() }],
        ..Default::default()
    };
    let older = PokeTweet { text: "Earlier post".into(), ..Default::default() };
    for app in ["Result", "Poketter"] {
        let mut view = PokeView { tweets: vec![post.clone(), older.clone()], day: 18, ..Default::default() };
        let layout = |v: &PokeView| window_layout_ex(&p, app, "", rect, &|_| None, None, None, None, Some(v), None).0;
        let plain = layout(&view);
        view.tweets[0].image = "tweet_selfie_cho_happy_002".into();
        for animated in [false, true] {
            if animated { view.anims.push(CellAnim::at(10.0, poke_text_len(&post.text), 1)); }
            let items = layout(&view);
            let photo = items.iter().find(|i| i.path == "poke/image0").unwrap().rect;
            assert_eq!((photo.w, photo.h), (596.0, 354.0));
            for path in ["poke/rt", "poke/fav", "poke/date", "poke/reply", "poke/user"] {
                let position = |list: &[Item]| list.iter().filter(|i| i.path == path)
                    .nth(usize::from(path == "poke/user")).unwrap().rect;
                let r = position(&items);
                assert!(r.y + r.h <= photo.y, "{app}: {path} overlaps photo");
                assert!((position(&plain).y - r.y - 360.0).abs() < 0.01, "{app}: {path}");
            }
        }
    }
}

#[test]
fn poke_dates_and_reply_picture_follow_the_post_and_clip() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let post = PokeTweet { day: Some(30), text: "post".into(), ..Default::default() };
    let old = PokeTweet { day: Some(7), ..post.clone() };
    let mut v = PokeView { tweets: vec![post, old], day: 31, ..Default::default() };
    let layout = |v: &PokeView| window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(v), None);
    let (items, _) = layout(&v);
    let dates: Vec<_> = items.iter().filter(|i| i.path == "poke/date").filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.clone()), _ => None }).collect();
    assert_eq!(dates, [String::from("????"), day_text(7, false)]);
    v.tweets[0].replies.push(crate::poketter::ReplyView { text: "art".into(), image: "'@_cab8d9_'".into(), ..Default::default() });
    let (items, hits) = layout(&v);
    let clip = items.iter().find(|i| i.path == "poke").unwrap().rect;
    let action = "poke:img:'@_cab8d9_'";
    let hit = hits.iter().find(|h| h.action == action).unwrap();
    let image = items.iter().find(|i| i.path == "poke/reply_image0_0").unwrap();
    assert_eq!(hit.rect, intersect(image.rect, clip));
    v.anims.push(CellAnim::at(0.1, 4, 1));
    assert!(!layout(&v).1.iter().any(|h| h.action == action));
    v.anims.clear();
    v.scroll = 1500.0;
    assert!(!layout(&v).1.iter().any(|h| h.action == action));
}

#[test]
fn poke_reply_picture_preserves_aspect_in_scroll_and_hits() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 900.0 };
    for (name, w, h) in [("'@00_900_00'", 550.0, 550.0 * 680.0 / 1024.0),
                         ("'@0Amogi'", 550.0 * 633.0 / 1024.0, 550.0)] {
        let reply = crate::poketter::ReplyView { text: "art".into(), ..Default::default() };
        let mut post = PokeTweet { text: "post".into(), replies: vec![reply], ..Default::default() };
        let base = poke_cell_height(&post);
        post.replies[0].image = name.into();
        assert!((poke_cell_height(&post) - base - h - 6.0).abs() < 0.01);
        let v = PokeView { tweets: vec![post], ..Default::default() };
        let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let clip = items.iter().find(|i| i.path == "poke").unwrap().rect;
        let rect = items.iter().find(|i| i.path == "poke/reply_image0_0").unwrap().rect;
        assert!((rect.w - w).abs() < 0.01 && (rect.h - h).abs() < 0.01, "{rect:?}");
        let hit = hits.iter().find(|hit| hit.action == format!("poke:img:{name}")).unwrap();
        assert_eq!(hit.rect, intersect(rect, clip));
    }
}

#[test]
fn poke_tweet_image_is_drawn_and_clickable() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let photo = PokeTweet { text: "photo".into(), image: "yakiniku".into(), ..Default::default() };
    let v = PokeView { tweets: vec![photo], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let img = items.iter().find(|i| i.path == "poke/image0").expect("картинка твита");
    assert!(matches!(&img.kind, Kind::Image { sprite: Some(s), .. } if s.png == "pics/yakiniku.png"));
    assert!(hits.iter().any(|h| h.action == "poke:img:yakiniku"));
    let mv = PokeTweet { text: "mv".into(), image: "MV_thumbnail".into(), ..Default::default() };
    let v = PokeView { tweets: vec![mv], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "pics/MV_thumbnail.png")));
    assert!(hits.iter().any(|h| h.action == "poke:mv"), "MV_thumbnail запускает ролик");
}

#[test]
fn poketter_reply_avatars_are_available_in_scene_assets() {
    let replies = crate::master::krep();
    let explicit = replies.0.iter().map(|r| r.str("IconId")).filter(|id| !id.is_empty() && *id != "N/A");
    for id in SUTEAKA_ICONS.into_iter().chain(explicit) {
        let path = format!("assets/scene/{id}.png");
        let bytes = std::fs::read(&path).unwrap_or_else(|err| panic!("{path}: {err}"));
        image::load_from_memory(&bytes).unwrap_or_else(|err| panic!("{path}: {err}"));
    }
}

#[test]
fn poke_reply_uses_kusorep_2d_metrics_name_and_colors() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 700.0 };
    let long = "ответ на твит ".repeat(16);
    let tweet = PokeTweet { text: "tweet".into(), replies: vec![crate::poketter::ReplyView { text: long.clone(), user: "fan".into(), ..Default::default() }, crate::poketter::ReplyView { text: "short".into(), user: "N/A".into(), ..Default::default() }], ..Default::default() };
    let v = PokeView { tweets: vec![tweet.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let rep = items.iter().find(|i| i.path == "poke/reply" && matches!(&i.kind, Kind::Text { text, .. } if text.starts_with("ответ на твит"))).expect("текст ответа");
    match &rep.kind {
        Kind::Text { size, color, .. } => {
            assert_eq!(*size, POKE_REPLY_SIZE, "KusoRep2DPrefab.Body2D: 180 → 18 px");
            assert_eq!(*color, POKE_REPLY_BODY_COLOR, "цвет Body2D");
        }
        k => panic!("{k:?}"),
    }
    let from = sys_text("From").unwrap_or_else(|| "from".into());
    let user = items.iter().find(|i| i.path == "poke/reply_user").expect("имя автора ответа");
    match &user.kind {
        Kind::Text { text, size, color, .. } => {
            assert_eq!(text, &format!("{from} fan"), "`SystemTextType.From` на языке игрока");
            assert_eq!(*size, 20.0, "UserName2D 200 → 20");
            assert_eq!(*color, POKE_REPLY_USER_COLOR);
        }
        k => panic!("{k:?}"),
    }

    assert!((poke_reply_height(&long, "fan", 566.0, None) - poke_reply_height(&long, "N/A", 566.0, None) - 30.0).abs() < 0.01);
    assert!(poke_cell_height(&tweet) > poke_cell_height(&PokeTweet { text: "tweet".into(), replies: vec![crate::poketter::ReplyView { text: long, user: "N/A".into(), ..Default::default() }, crate::poketter::ReplyView { text: "short".into(), user: "N/A".into(), ..Default::default() }], ..Default::default() }));

    let arrow = items.iter().find(|i| i.path == "poke/reply_arrow").expect("стрелка ответа");
    match &arrow.kind {
        Kind::Image { sprite: Some(s), .. } => assert!(std::path::Path::new(&format!("assets/scene/{}", s.png)).exists(), "нет спрайта {}", s.png),
        k => panic!("{k:?}"),
    }

    let reply_icon = items.iter().find(|i| i.path == "poke/reply_icon").expect("иконка ответа");
    match &reply_icon.kind {
        Kind::Image { sprite: Some(s), .. } => assert!(s.png.starts_with("icon_kusoripu"), "у фаната чужая аватарка {}", s.png),
        k => panic!("{k:?}"),
    }
}

#[test]
fn poke_buzz_uses_fav_pivot_and_feed_stays_inside_clip() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 100.0, w: 759.0, h: 556.0 };
    let tweet = PokeTweet { text: "short".into(), ..Default::default() };
    let v = PokeView { tweets: vec![tweet], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let body = items.iter().find(|i| i.path == "poke/body").expect("текст твита").rect;
    let fav = items.iter().find(|i| i.path == "poke/fav_icon").expect("звезда Fav").rect;
    let num = items.iter().find(|i| i.path == "poke/fav").expect("число Fav").rect;

    assert!((fav.x - (body.x + 213.0)).abs() < 0.01, "FavIcon x: {:?} / body {:?}", fav, body);
    assert!((num.x - (body.x + 213.0 + 40.83)).abs() < 0.01, "FavNumber x: {:?}", num);

    let clip = items.iter().find(|i| i.path == "poke").expect("маска").rect;
    assert!((body.x - (clip.x + 20.0 + POKE_TEXT_X)).abs() < 0.01, "текст Body от левого края `Body` (63), а не от `anchoredPosition` 113: {:?} / {:?}", body, clip);
    for it in items.iter().filter(|i| i.path.starts_with("poke/")) {
        assert!(it.rect.x >= clip.x - 0.01 && it.rect.x + it.rect.w <= clip.x + clip.w + 0.01, "{} вне маски: {:?} / {:?}", it.path, it.rect, clip);
    }
}

#[test]
fn every_action_button_has_a_command_and_ideon_button_is_wired() {
    let p = prefabs();
    let st = crate::status::StatusManager::new();
    fn walk(nodes: &[Node], st: &crate::status::StatusManager) {
        for n in nodes {
            if let Some(ab) = &n.action_button {
                if ab.action != "-1" && ab.action != "None" {
                    assert!(crate::commands::choose_command(&ab.action, st, false).is_some(), "{}: действие `{}` без команды", n.name, ab.action);
                }
            }
            walk(&n.children, st);
        }
    }
    for app in p.apps.values() { walk(&app.tree, &st); }

    let (_, hits) = window_layout(&p, "Ideon_taiki", "t", Rect { x: 0.0, y: 0.0, w: 900.0, h: 700.0 }, &|_| None);
    assert!(hits.iter().any(|h| h.action == "ideon:start"), "нет клика по кнопке `start` окна Ideon: {:?}", hits);
    assert!(hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0), "мелкие хитбоксы: {hits:?}");
}

#[test]
fn poke_paging_is_50_then_10() {
    let tweets: Vec<PokeTweet> = (0..65).map(|i| PokeTweet { text: format!("tweet {i}"), ..Default::default() }).collect();
    assert_eq!(poke_range(65, 0), 0..50);
    assert_eq!(poke_range(65, 1), 10..60);
    assert_eq!(poke_range(65, 2), 15..65);
    assert_eq!(poke_content_height(&tweets, 1), poke_content_height(&tweets, 0));

    assert_eq!(tweets[0].text, "tweet 0");
}

#[test]
fn poketter_scrolls_to_last_tweet_inside_clip() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let tweets: Vec<PokeTweet> = (0..20).map(|i| PokeTweet { text: format!("tweet {i}"), ..Default::default() }).collect();
    let v = PokeView { tweets: tweets.clone(), day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "tweet 19")), "в начале последнего твита не видно");
    let total = poke_content_height(&tweets, 0);
    let v = PokeView { tweets, day: 3, scroll: (total - 300.0).max(0.0), extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    let m = items.iter().find(|i| i.path == "poke").unwrap();
    assert!(texts.contains(&"tweet 19"), "доскроллили до последнего твита: {texts:?} total={total} scroll={} clip={:?}", (total - 300.0).max(0.0), m.rect);
    let m = items.iter().find(|i| i.path == "poke").unwrap();
    for i in items.iter().filter(|i| i.path.starts_with("poke/")) {
        assert!(i.rect.x < m.rect.x + m.rect.w && i.rect.x + i.rect.w > m.rect.x, "{} в клипе", i.path);
    }
}

#[test]
fn poke_paging_renders_first_page_then_loads_ten() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 100000.0 };
    let tweets: Vec<PokeTweet> = (0..65).map(|i| PokeTweet { text: format!("tweet {i}"), ..Default::default() }).collect();
    let v = PokeView { tweets: tweets.clone(), day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert_eq!(items.iter().filter(|i| i.path == "poke/user").count(), 50);
    let v = PokeView { tweets, day: 3, scroll: 0.0, extra: 1, clip_bottom: 0.0, ..Default::default() };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert_eq!(items.iter().filter(|i| i.path == "poke/user").count(), 50);
    for (body, visible) in [("tweet 0", false), ("tweet 10", true), ("tweet 59", true), ("tweet 60", false)] {
        assert_eq!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == body)), visible);
    }
}

#[test]
fn side_bars_follow_day_part() {
    assert_eq!(side_bar_sprite(0), "bg_side_bar_noon2.png");
    assert_eq!(side_bar_sprite(1), "bg_side_bar_evening2.png");
    assert_eq!(side_bar_sprite(2), "bg_side_bar_night2.png");
    assert_eq!(side_bar_sprite(3), "bg_side_bar_night2.png");
    for p in 0..4 {
        assert!(std::path::Path::new(&format!("assets/scene/{}", side_bar_sprite(p))).exists());
    }
}

#[test]
fn bios_english_title_covers_the_original_heading_and_shows_build_version() {
    let mut roots = bios_scene();
    set_active(&mut roots, "nso", true);
    let items = draw_list(&roots, Some("Bios"));
    let title = items.iter().find(|i| i.path.ends_with("/Bios/nso")).unwrap().rect;
    assert!((title.x - 251.0).abs() < 0.01);
    assert!((CANVAS_H - title.y - title.h - 11.729858).abs() < 0.01);
    assert!((title.w - 491.11).abs() < 0.01);
    assert!((title.h - 46.23).abs() < 0.01);
    let version = items.iter().find(|i| i.path.ends_with("/Bios/version")).unwrap();
    assert!(matches!(&version.kind, Kind::Text { text, .. } if text == concat!("v", env!("CARGO_PKG_VERSION"))));
    set_active(&mut roots, "nso", false);
    assert!(!draw_list(&roots, Some("Bios")).iter().any(|i| i.path.ends_with("/Bios/nso")));
}

#[test]
fn bios_scene_has_boot_screens() {
    let mut roots = bios_scene();
    for n in ["Login", "Caution", "ChooseUser"] {
        set_active(&mut roots, n, true);
        set_alpha(&mut roots, n, 1.0);
    }
    let login = draw_list(&roots, Some("Login"));
    assert!(login.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Data1")), "слоты выбора пользователя");
    assert!(login.iter().any(|i| i.path.ends_with("/OK")), "кнопка OK предупреждения");
    assert!(login.iter().filter(|i| i.path.contains("/Caution")).all(|i| i.alpha > 0.99), "экран входа виден");
    let bios = draw_list(&roots, Some("Bios"));
    assert!(bios.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("Booting"))));
    assert!(!draw_list(&roots, Some("Splash")).is_empty());
}

#[test]
fn egosa_search_then_fade_then_scroll() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 700.0, h: 400.0 };
    let lines = vec!["результат".to_owned(); 10];
    let layout = |ms, scroll| window_layout_dyn(&p, "EgosaResult", "E", r, &|_| None, &Dyn { lines: Some(&lines), egosa_ms: Some(ms), scroll, ..Default::default() }).0;
    let search = layout(120, 0.0);
    assert!(search.iter().any(|i| i.path.ends_with("/musimegane2D")));
    assert!(!search.iter().any(|i| i.path == "list/text"));
    let first = |ms, scroll| layout(ms, scroll).into_iter().find(|i| i.path == "list/text").unwrap();
    assert_eq!(first(1700, 0.0).alpha, 0.75);
    assert_eq!(first(2200, 30.0).rect.y - first(2200, 0.0).rect.y, 30.0);
}

#[test]
fn egosa_avatars_follow_creation_order_and_stay_fixed_on_scroll() {
    let ctx = crate::egosa::EgosaCtx {
        followers: 500, day: 25, day_part: 0, horror: true, last_haishin_cmd: None, hint_pr5: false,
    };
    let mut rolls = [0, 31].into_iter();
    let (_, icons) = crate::egosa::page_with_icons(&crate::master::egosa(), crate::stream::Lang::En, &ctx, &mut |n| {
        assert_eq!(n, 32);
        rolls.next().unwrap()
    });
    assert_eq!(rolls.next(), None);
    assert_eq!(icons, ["icon_kusoripu32.png", "icon_kusoripu_black.png"]);
    let area = Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 };
    for scroll in [0.0, 42.0] {
        let mut items = vec![];
        egosa_items(&["same".into(), "same".into()], area, scroll, &mut items);
        apply_egosa_icons(&mut items, &icons);
        let drawn: Vec<_> = items.iter().filter(|i| i.path == "list/icon").map(|i| &i.sprite().unwrap().png).collect();
        assert_eq!(drawn, icons.iter().collect::<Vec<_>>());
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { color, .. } if *color == [20.0/255.0, 3.0/255.0, 166.0/255.0, 1.0])));
    }
}

#[test]
fn egosa_window_lists_search_results() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 700.0, h: 400.0 };
    let lines = vec!["first result".to_string(), "second result".to_string()];
    let (items, _) = window_layout_ex(&p, "EgosaResult", "E", r, &|_| None, None, None, None, None, Some(&lines));
    let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
    assert!(y("first result") > y("second result"), "результаты идут сверху вниз");
    let search = sys_text("Search_egosa").unwrap();
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &search)), "строка поиска `Search_egosa` на языке игрока");
    assert_eq!(items.iter().filter(|i| i.path == "list/icon").count(), 2, "у каждой строки иконка `EgosaPrefab2D`");
    assert_eq!(items.iter().filter(|i| i.path == "list/text").count(), 2);
    assert!(!items.iter().any(|i| i.path.contains("musimegane")), "лупа скрыта после анимации");
}

#[test]
fn crash_mail_windows_preserve_prefab_text_and_register_one_hit() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 512.0, h: 363.0 };
    for app in ["CrashMail", "CrashNakami", "CrashMail"] {
        let (items, hits) = window_layout(&p, app, app, r, &|_| None);
        let mut crash = hits.iter().filter(|h| h.action.starts_with("crash:"));
        let hit = crash.next().unwrap();
        assert_eq!(hit.action, format!("crash:{app}"));
        assert!(crash.next().is_none());
        assert!(hit.rect.w > 10.0 && hit.rect.h > 10.0);
        let check = |suffix: &str| {
            let name = suffix.rsplit('/').next().unwrap();
            let node = p.apps[app].tree.iter().find_map(|root| find_by_name(root, name)).unwrap();
            let expected = &node.tmp.as_ref().unwrap().text.replace("\\n", "\n");
            assert!(!expected.is_empty());
            assert!(items.iter().any(|i| i.path.ends_with(suffix) && matches!(&i.kind, Kind::Text { text, .. } if text == expected)), "{app}: {suffix}");
        };
        check("/ActionButton/ButtonText");
        if app == "CrashNakami" {
            check("/headerr");
            check("/honbun");
        }
    }
    let (_, hits) = window_layout(&p, "Mail", "Mail", r, &|_| None);
    assert!(!hits.iter().any(|h| h.action.starts_with("crash:")));
}

#[test]
fn dinder_swipe_reveals_next_card_and_locks_nope() {
    let p = prefabs();
    let r = Rect { x: 0., y: 0., w: 500., h: 535. };
    let mut deck = crate::dinder::Deck::new(crate::dinder::card_files(), &mut |_| 0).unwrap();
    let next = deck.shown[1].clone();
    assert!(deck.reject_at(0));
    assert!(!deck.reject_at(400));
    let view = deck.frame(410, &mut |_| 0);
    let (items, hits) = window_layout_dyn(&p, "Dinder", "", r, &|_| None, &Dyn { dinder: Some(&view), ..Default::default() });
    assert!(!hits.iter().any(|h| h.action == "dinder:nope"));
    let x = |name: &str| items.iter().find(|i| i.path.ends_with(name)).unwrap().rect.x;
    assert!(x("otoko1") < x("otoko2"));
    assert_eq!(deck.frame(810, &mut |_| 0).front, next);
    assert!(!deck.frame(910, &mut |_| 0).busy);
    assert_eq!(deck.front(), next);
    deck.choose_at(1000);
    assert_eq!(deck.frame(1500, &mut |_| 0).y, 1080.);
}

#[test]
fn dinder_window_shows_card_and_buttons() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 500.0, h: 535.0 };
    let v = DinderView { front: "card_a.png".into(), ..Default::default() };
    let (items, hits) = window_layout_dyn(&p, "Dinder", "D", r, &|_| None, &Dyn { dinder: Some(&v), ..Default::default() });
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tinder/card_a.png")), "карточка рисуется");
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"dinder:nope") && acts.contains(&"dinder:like"), "{acts:?}");
    let v2 = DinderView { chosen: true, ..v };
    let (_, hits2) = window_layout_dyn(&p, "Dinder", "D", r, &|_| None, &Dyn { dinder: Some(&v2), ..Default::default() });
    assert!(!hits2.iter().any(|h| h.action.starts_with("dinder:")), "после лайка кнопок Nope/Like нет");
}

#[test]
fn manual_subtitle_plate_tracks_visible_lines_and_disappears_on_rewind() {
    let p = prefabs();
    let r = Rect { x: 240., y: -50., w: 1440., h: 1130. };
    for (text, ended, rows) in [("", false, 0), ("Привет!", false, 1), ("один\nдва\nтри", false, 3), ("конец", true, 0)] {
        let view = ManualView { subtitle: text.into(), ended, ..Default::default() };
        let items = window_layout_dyn(&p, "ManualHaishin", "", r, &|_| None, &Dyn { manual: Some(&view), ..Default::default() }).0;
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku"));
        assert_eq!(plate.is_some(), rows != 0);
        let Some(plate) = plate else { continue };
        assert_eq!(plate.sprite().unwrap().png, "__solid");
        let video = items.iter().find(|i| i.path.ends_with("/eizo/tenArea")).unwrap().rect;
        let label = items.iter().find(|i| i.path.ends_with("/jimaku/Text (TMP)")).unwrap().rect;
        assert_eq!(plate.rect.h, 30. * rows as f32 + 20.);
        assert!(plate.rect.w <= video.w && plate.rect.y >= video.y - 2.);
        assert!(label.w > 0. && label.x == plate.rect.x + 30. && label.w == plate.rect.w - 60.);
    }
}

#[test]
fn manual_window_shows_rows_anim_frame_and_panes() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 680.0, h: 720.0 };
    let v = ManualView {
        fields: vec![("hi".into(), "stream_cho_su".into()), (String::new(), String::new())],
        selected: 0,
        subtitle: "hi".into(),
        subtitle_measure: None,
        speed: 1,
        gb: false,
        ended: false,
        pane: ManualPane::Choten,
        categories: vec![("Normal".into(), "../tex/normal.png".into())],
        keys: vec![],
        key_scroll: 0.,
        anim_frame: Some("stream_cho_su_000.png".into()),
    };
    let (items, hits) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v), ..Default::default() });
    assert!(!hits.iter().any(|h| matches!(h.action.as_str(), "win:min" | "win:max" | "win:grab")));
    assert!(hits.iter().any(|h| h.action == "win:close"));
    assert!(!items.iter().any(|i| i.path.split('/').any(|p| matches!(p, "Button_Minimize" | "Button_Maximize"))));
    assert!(items.iter().any(|i| i.path.ends_with("/tenArea") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_cho_su_000.png"))), "кадр анимации в tenArea");
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("hi"))), "строка ввода");
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"mh:sel:0") && acts.contains(&"mh:cat:0"), "{acts:?}");
    let mut v2 = v.clone();
    v2.pane = ManualPane::Categories;
    let (items2, hits2) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v2), ..Default::default() });
    assert!(items2.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Normal")), "подпись категории");
    let acts2: Vec<&str> = hits2.iter().map(|h| h.action.as_str()).collect();
    assert!(acts2.contains(&"mh:catid:0") && acts2.contains(&"mh:hist") && acts2.contains(&"mh:ret"), "{acts2:?}");
    let mut v3 = v.clone();
    v3.pane = ManualPane::Keys;
    v3.keys = vec!["stream_cho_su".into()];
    let (_, hits3) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v3), ..Default::default() });
    let acts3: Vec<&str> = hits3.iter().map(|h| h.action.as_str()).collect();
    assert!(acts3.contains(&"mh:key:0") && acts3.contains(&"mh:close"), "{acts3:?}");

    let mut v4 = v.clone();
    v4.ended = true;
    let (items4, _) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v4), ..Default::default() });
    assert!(!items4.iter().any(|i| i.path.ends_with("/tenArea")), "аниматор скрыт");
    assert!(items4.iter().any(|i| i.path.ends_with("/EndCard") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "stream_cho_end.png")), "EndCard");
}

#[test]
fn keijiban_window_lists_replies() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
    let mut v = KeijibanView { title: "Thread title".into(), input: "draft".into(), replies: vec![(1, "anon".into(), "first reply".into()), (2, "anon".into(), "second reply".into())], read_only: false };
    let (items, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
    let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
    assert!(y("first reply") > y("second reply"), "ответы сверху вниз");
    y("Thread title");
    assert!(items.iter().any(|i| i.path.contains("/InputText") && matches!(&i.kind, Kind::Text { text, .. } if text == "draft")));
    v.input.clear();
    let (sent, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
    assert!(!sent.iter().any(|i| i.path.contains("/InputText") && matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty())));
    assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("顔がいい"))), "плейсхолдер треда заменён");
}

#[test]
fn pill_window_shows_card_and_action_buttons() {
    let p = prefabs();

    let r = Rect { x: 0.0, y: 0.0, w: 810.0, h: 400.0 };
    let v = PillView { headers: ["H0".into(), "H1".into(), "H2".into(), "H3".into(), "H4".into()], values: ["V0".into(), "V1".into(), "V2".into(), "V3".into(), "V4".into()] };
    let (items, hits) = window_layout_dyn(&p, "PillDypass", "P", r, &|_| None, &Dyn { pill: Some(&v), ..Default::default() });
    for t in ["H0", "V0", "H2", "V2", "H3", "V3", "H4", "V4"] {
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)), "{t}");
    }

    for t in ["H1", "V1"] {
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)), "{t} скрыта префабом");
    }
    let card = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap().rect;
    let (h0, v0) = (card("H0"), card("V0"));

    assert!(h0.y > v0.y, "подпись над значением");
    assert!((h0.x - v0.x).abs() < 0.01 && (h0.w - 410.0).abs() < 0.01, "{h0:?}");

    for i in items.iter().filter(|i| i.path.contains("/yakjoo/")) {
        assert!(i.rect.x >= h0.x - 0.01 && i.rect.x + i.rect.w <= h0.x + 410.01, "{} {:?}", i.path, i.rect);
    }
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"OkusuriDaypassModerate") && acts.contains(&"OkusuriDaypassOverdose"), "{acts:?}");
}

#[test]
fn keijiban_post_layout_matches_prefab() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
    let long = "очень длинный ответ на пост ".repeat(12);
    let v = KeijibanView { title: "Заголовок треда".into(), input: String::new(), replies: vec![(1, "anon".into(), long), (2, "anon".into(), "короткий".into())], read_only: false };
    let (items, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
    let get = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).unwrap_or_else(|| panic!("{suffix}"));
    let title = get("/title/0").rect;
    let no1 = get("/res1/no");
    let handle1 = get("/res1/handle");
    let lines: Vec<&Item> = items.iter().filter(|i| i.path.contains("/res1/line")).collect();
    assert!(lines.len() > 1, "длинный ответ переносится: {}", lines.len());

    assert!(title.y > lines[0].rect.y && title.y > no1.rect.y, "заголовок сверху");
    assert!((no1.rect.x - title.x).abs() < 0.01, "номер у левого края: {:?} / {:?}", no1.rect, title);
    assert!((handle1.rect.x - (title.x + 60.0)).abs() < 0.01, "имя на +60 px");
    assert_eq!(match &no1.kind { Kind::Text { text, .. } => text.as_str(), _ => "" }, "1：");

    for l in &lines {
        assert!(l.rect.x >= title.x + 60.0 - 0.01 && l.rect.w <= 800.01, "{:?}", l.rect);
        assert!(l.rect.x + l.rect.w <= r.x + r.w, "строка вне окна: {:?}", l.rect);
    }

    let no2 = get("/res2/no").rect;
    assert!(lines.iter().all(|l| l.rect.y > no2.y), "второй ответ ниже первого");
}

#[test]
fn keijiban_scroll_moves_content_and_clamps_to_end() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
    let replies: Vec<(i64, String, String)> = (1..=12).map(|n| (n as i64, "anon".into(), format!("ответ {n}"))).collect();
    let v = KeijibanView { title: "Тред".into(), input: String::new(), replies, read_only: false };
    let layout = |scroll: f32| window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), scroll, ..Default::default() }).0;
    let base = layout(0.0);
    let title_y = |items: &[Item]| items.iter().find(|i| i.path.ends_with("/title/0")).unwrap().rect.y;
    let y0 = title_y(&base);
    assert!(!base.iter().any(|i| i.path.contains("/res12/")), "низ треда обрезан");

    let y1 = title_y(&layout(100.0));
    assert!((y1 - y0 - 100.0).abs() < 0.01, "{y0} → {y1}");

    let end = layout(1e6);
    let half = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), thread_progress: Some(0.5), ..Default::default() }).0;
    assert!((title_y(&half) - y0 - (title_y(&end) - y0) * 0.25).abs() < 0.01);
    assert!(end.iter().any(|i| i.path.contains("/res12/")), "последний ответ после прокрутки");
}

#[test]
fn keijiban_title_and_endings_layout() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };

    let long_title = "Очень длинный заголовок треда, который точно не помещается в одну строку и должен переноситься. ".repeat(3);
    let v = KeijibanView { title: long_title, input: "draft".into(), replies: vec![(1, "anon".into(), "ответ".into())], read_only: true };
    let (items, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
    let title: Vec<&Item> = items.iter().filter(|i| i.path.contains("/title/")).collect();
    assert_eq!(title.len(), 2, "в высоту 60 px влезают две строки");
    for l in &title {
        assert!(l.rect.w <= r.w && l.rect.x + l.rect.w <= r.x + r.w, "{:?}", l.rect);
    }

    assert!(!items.iter().any(|i| i.path.contains("/ButtonRoot")), "кнопки скрыты в режиме только для чтения");
}

#[test]
fn inran_and_needy_action_buttons_are_wired() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 578.0, h: 321.0 };
    let label = act_title("PlayMakeLove").unwrap();

    let (items, hits) = window_layout(&p, "AsobuLust", "A", r, &|_| None);
    assert_eq!(hits.iter().filter(|h| h.action == "ending:Lust").count(), 3);
    assert_eq!(items.iter().filter(|i| matches!(&i.kind, Kind::Text { text, .. } if *text == label)).count(), 3, "подпись `CommandTitle(PlayMakeLove)`");

    let (items, hits) = window_layout(&p, "AsobuNeedy", "A", r, &|_| None);
    assert_eq!(hits.iter().filter(|h| h.action == "ending:Needy").count(), 3);
    assert!(!hits.iter().any(|h| h.action == "-1" || h.action == "None"), "заглушки без действия не кликаются");
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if *text == label)));
}

#[test]
fn window_frame_has_close_and_minimize_buttons() {
    let p = prefabs();
    let (_, hits) = window_layout(&p, "Internet", "I", Rect { x: 0.0, y: 0.0, w: 600.0, h: 500.0 }, &|_| None);
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"win:close") && acts.contains(&"win:min") && acts.contains(&"win:grab"), "{acts:?}");
}

#[test]
fn window_close_button_wins_over_2d_drag_grabber() {


    let p = prefabs();
    let (_, hits) = window_layout(&p, "Jine", "J", Rect { x: 0.0, y: 0.0, w: 620.0, h: 680.0 }, &|_| None);
    let close = hits.iter().find(|h| h.action == "win:close").expect("крестик Jine");
    let (cx, cy) = (close.rect.x + close.rect.w / 2.0, close.rect.y + close.rect.h / 2.0);
    let picked = hits.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h);
    assert_eq!(picked.map(|h| h.action.as_str()), Some("win:close"), "клик по центру крестика закрывает окно");
    assert!(hits.iter().any(|h| h.action == "win:grab"), "шапка всё ещё таскает окно");

    let (hx, hy) = (close.rect.x - 120.0, close.rect.y + close.rect.h / 2.0);
    let drag = hits.iter().rfind(|h| hx >= h.rect.x && hx <= h.rect.x + h.rect.w && hy >= h.rect.y && hy <= h.rect.y + h.rect.h);
    assert_eq!(drag.map(|h| h.action.as_str()), Some("win:grab"), "пустая шапка таскает окно");
}

#[test]
fn window_3d_frame_buttons_win_over_header_grab() {



    let p = prefabs();
    let (_, hits) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None);
    let center = |act: &str| {
        let b = hits.iter().find(|h| h.action == act).unwrap_or_else(|| panic!("нет хита {act}"));
        (b.rect.x + b.rect.w / 2.0, b.rect.y + b.rect.h / 2.0)
    };
    for act in ["win:close", "win:min", "win:max"] {
        let (cx, cy) = center(act);
        let picked = hits.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h);
        assert_eq!(picked.map(|h| h.action.as_str()), Some(act), "клик по центру {act} достаётся кнопке, а не хвату шапки");
    }

    let (hx, hy) = { let c = center("win:close"); (c.0 - 120.0, c.1) };
    let drag = hits.iter().rfind(|h| hx >= h.rect.x && hx <= h.rect.x + h.rect.w && hy >= h.rect.y && hy <= h.rect.y + h.rect.h);
    assert_eq!(drag.map(|h| h.action.as_str()), Some("win:grab"), "пустая шапка таскает окно");
}

#[test]
fn uncontrolled_group_keeps_child_sizes_and_alignment() {

    let l = Layout { vertical: true, pad: [0.0; 4], spacing: 10.0, align: 1, control_w: false, control_h: false, expand_w: true, expand_h: true };
    let v = layout_slots(&l, Rect { x: 0.0, y: 0.0, w: 500.0, h: 400.0 }, &[[200.0, 60.0], [200.0, 60.0]]);
    assert_eq!((v[0].w, v[0].h), (200.0, 60.0), "свой размер");
    assert_eq!(v[0].x, 150.0, "по центру горизонтали");
    assert_eq!(v[0].y, 340.0, "стопка прижата кверху");
    assert_eq!(v[1].y, 270.0, "шаг = высота + отступ");
    let mid = Layout { align: 4, ..l };
    let m = layout_slots(&mid, Rect { x: 0.0, y: 0.0, w: 500.0, h: 400.0 }, &[[200.0, 60.0], [200.0, 60.0]]);
    assert_eq!(m[0].y, 400.0 - (400.0 - 130.0) / 2.0 - 60.0, "по центру вертикали");
}

#[test]
fn internet_window_labels_stay_inside() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 595.0, h: 622.0 };
    let (items, _) = window_layout(&p, "Internet", "I", r, &|_| None);

    let t = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "SNS")).expect("подпись");
    assert!(t.rect.x >= r.x && t.rect.x + t.rect.w <= r.x + r.w + 1.0, "{:?} вне окна {:?}", t.rect, r);
}

#[test]
fn internet_nested_action_hints_show_on_shortcuts() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 595.0, h: 622.0 };
    for (action, shortcut, target) in [("Internet2ch", "ShortcutPrefab (3)", "open:Keijiban"), ("InternetDeai", "ShortcutPrefab (4)", "open:Dinder")] {
        let hinted = [action.to_string()];
        let (items, hits) = window_layout_dyn(&p, "Internet", "I", r, &|_| None, &Dyn { hinted: Some(&hinted), ..Default::default() });
        let badges: Vec<_> = items.iter().filter(|i| i.path.contains("/List/") && i.path.ends_with("/Badge")).collect();
        assert_eq!(badges.len(), 1, "{action}");
        assert!(badges[0].path.contains(&format!("/{shortcut}/")), "{}", badges[0].path);
        let hit = hits.iter().find(|h| h.action == target).unwrap().rect;
        let tips = window_hovers(&p, "Internet", r, &hinted);
        assert_eq!(tips.len(), 1, "{action}: {tips:?}");
        let tip = hover_tip_at(tips, (hit.x + hit.w / 2.0, hit.y + hit.h / 2.0)).unwrap();
        assert_eq!(tip.body, sys_text("System_NewNeta").unwrap());
        assert_eq!(tip.icon, Some(TIP_ICON_AME));
        assert!(window_hovers(&p, "Internet", r, &[]).is_empty());
    }
}

#[test]
fn internet_window_is_a_left_aligned_list_with_titles_and_shortcuts() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 595.0, h: 622.0 };
    let (items, hits) = window_layout(&p, "Internet", "I", r, &|_| None);
    let by = |suffix: &str| -> Vec<&Item> { items.iter().filter(|i| i.path.contains("/content/") && i.path.ends_with(suffix)).collect() };

    let base = by("/BG/Base");
    assert_eq!(base.len(), 1);
    assert!(base[0].rect.w > r.w - 40.0 && base[0].rect.h > r.h - 100.0, "{:?}", base[0].rect);

    let logo = by("/Base/Title")[0].rect;
    let labels: Vec<&Item> = items.iter().filter(|i| i.path.contains("/List/ShortcutPrefab") && i.path.ends_with("/Text (TMP)")).collect();
    assert_eq!(labels.len(), 5);

    let ys: Vec<f32> = labels.iter().map(|l| l.rect.y).collect();
    assert!(ys.windows(2).all(|w| (w[0] - w[1] - (61.373505 + 10.0)).abs() < 0.5), "{ys:?}");
    assert!(labels[0].rect.y + labels[0].rect.h <= logo.y + 1.0, "список не залезает на логотип: {:?} / {:?}", labels[0].rect, logo);

    for i in items.iter().filter(|i| i.path.contains("/List/")) {
        assert!(i.rect.x >= r.x - 1.0 && i.rect.x + i.rect.w <= r.x + r.w + 1.0 && i.rect.y >= r.y - 1.0 && i.rect.y + i.rect.h <= r.y + r.h + 1.0, "{} {:?} вне окна", i.path, i.rect);
    }

    let texts: Vec<String> = labels.iter().map(|l| match &l.kind { Kind::Text { text, .. } => text.clone(), _ => unreachable!() }).collect();
    assert_eq!(texts, vec![act_title("InternetPoketter").unwrap(), act_title("InternetPoketterEgosa").unwrap(), act_title("InternetYoutube").unwrap(), app_title("Keijiban").unwrap(), app_title("Dinder").unwrap()]);
    assert_eq!(texts[3], "けいじばん");
    assert_eq!(app_title("Internet").unwrap(), "いんたーねっと");

    assert!(!items.iter().any(|i| i.path.contains("/List/") && i.path.ends_with("/Badge")));
    let hinted = ["InternetPoketterEgosa".to_string()];
    let (hi, _) = window_layout_dyn(&p, "Internet", "I", r, &|_| None, &Dyn { hinted: Some(&hinted), ..Default::default() });
    let badges: Vec<&Item> = hi.iter().filter(|i| i.path.ends_with("/Badge") && i.path.contains("/List/")).collect();
    assert_eq!(badges.len(), 1);
    assert!(badges[0].path.contains("ShortcutPrefab (1)/"), "{}", badges[0].path);

    assert!(items.iter().any(|i| i.path.ends_with("/Line") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "__solid")));

    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).filter(|a| !a.starts_with("win:")).collect();
    assert_eq!(acts, ["InternetPoketter", "InternetPoketterEgosa", "InternetYoutube", "open:Keijiban", "open:Dinder"]);
    let open = hits.iter().find(|h| h.action == "open:Keijiban").unwrap();
    let lab = labels[3];
    assert!(open.rect.y <= lab.rect.y + lab.rect.h && open.rect.y + open.rect.h >= lab.rect.y, "{:?} vs {:?}", open.rect, lab.rect);
}

#[test]
fn chance_effect_layout_follows_clip_frames() {
    let mut roots = main_scene();
    let clips = crate::anim::load();
    let clip = clips.get("ide_invoke").expect("клип");
    assert!(chance_effect(&mut roots, "Ide", Some((clip, 0.2))));
    let list = draw_list(&roots, Some("ChanceEffect_IdeLayout"));
    assert!(!list.is_empty(), "макет Ide виден");
    let frames: Vec<&str> = clip.frames_at(0.2).into_iter().map(|(_, f)| f).collect();
    let used: Vec<&str> = list.iter().filter_map(|i| match &i.kind { Kind::Image { sprite: Some(s), .. } => s.png.strip_prefix("../tex/"), _ => None }).collect();
    for f in frames {
        assert!(used.contains(&f), "{f} не подставлен: {used:?}");
    }
    assert!(!chance_effect(&mut roots, "Nope", None));
}

#[test]
fn webcam_window_shows_ame_frame() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 716.0, h: 508.0 };
    let (items, _) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some("stream_ame_idle_normal_004_2.png"), ..Default::default() });
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tex/stream_ame_idle_normal_004_2.png")), "кадр Аме в окне");
    assert!(!items.iter().any(|i| i.path.ends_with("/BG_screensaver")), "заставка скрыта");

    let (side, _) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some("stream_ame_hair_side_000.png"), ..Default::default() });
    let ame = side.iter().find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tex/stream_ame_hair_side_000.png")).expect("кадр hair_side").rect;
    assert!(ame.x >= r.x && ame.x + ame.w <= r.x + r.w && ame.y >= r.y && ame.y + ame.h <= r.y + r.h, "hair_side вылезает за окно: {ame:?} / {r:?}");
}

#[test]
fn webcam_ame_and_bg_follow_set_image_scale() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 716.0, h: 508.0 };
    let (items, hits) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some("stream_ame_idle_normal_004_2.png"), ..Default::default() });
    let nakami = nakami_rect(&p, "Webcam", r).unwrap();



    let scale = (nakami.w / 348.0).max(nakami.h / 227.0).ceil().max(1.0);
    let (ew, eh) = (348.0 * scale, 227.0 * scale);
    assert_eq!(scale, 2.0, "для окна 716×508 `ScaleToParent` даёт 2: {nakami:?}");
    let ame = items.iter().find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_ame_idle_normal_004_2.png"))).expect("Аме нарисована").rect;
    let bg = items.iter().find(|i| i.path.ends_with("/BG")).expect("фон комнаты").rect;

    for (label, rect) in [("Аме", ame), ("BG", bg)] {
        assert!((rect.w - ew).abs() < 0.5 && (rect.h - eh).abs() < 0.5, "{label} не по `SetImageScale`: {rect:?}, ждём {ew}×{eh}");
        assert!((rect.x + rect.w / 2.0 - (nakami.x + nakami.w / 2.0)).abs() < 0.5, "{label} не по центру `Nakami`: {rect:?} / {nakami:?}");
        assert!((rect.y + rect.h / 2.0 - (nakami.y + nakami.h / 2.0)).abs() < 0.5, "{label} не по центру `Nakami`: {rect:?} / {nakami:?}");
    }

    assert!((bg.w - 696.0).abs() < 0.5 && (bg.h - 454.0).abs() < 0.5, "BG растянут: {bg:?}");

    assert!(ame.x >= r.x && ame.x + ame.w <= r.x + r.w && ame.y >= r.y && ame.y + ame.h <= r.y + r.h, "Аме вне окна: {ame:?} / {r:?}");

    let head = hits.iter().find(|h| h.action == "ame:nade").expect("зона головы Аме");
    let exact = nade_rect(ame);
    assert_eq!(head.rect, nade_hit(ame));
    assert!(head.rect.x <= exact.x && head.rect.y <= exact.y && head.rect.x + head.rect.w >= exact.x + exact.w && head.rect.y + head.rect.h >= exact.y + exact.h, "запас не сужает зону");
    assert!(head.rect.x > ame.x && head.rect.x + head.rect.w < ame.x + ame.w, "зона головы по ширине вне Аме: {head:?} / {ame:?}");
    assert!(head.rect.y > ame.y && head.rect.y + head.rect.h < ame.y + ame.h, "зона головы по высоте вне Аме: {head:?} / {ame:?}");

    let hc = (head.rect.x + head.rect.w / 2.0, head.rect.y + head.rect.h / 2.0);
    let hit_at = hits.iter().rfind(|h| hc.0 >= h.rect.x && hc.0 <= h.rect.x + h.rect.w && hc.1 >= h.rect.y && hc.1 <= h.rect.y + h.rect.h);
    assert_eq!(hit_at.map(|h| h.action.as_str()), Some("ame:nade"), "центр зоны не поглаживает: {hit_at:?}");
    for g in hits.iter().filter(|h| h.action == "win:grab") {
        assert!(!(hc.0 >= g.rect.x && hc.0 <= g.rect.x + g.rect.w && hc.1 >= g.rect.y && hc.1 <= g.rect.y + g.rect.h), "зона головы в зоне перетаскивания");
    }

    let (_, plain) = window_layout(&p, "Webcam", "W", r, &|_| None);
    assert!(!plain.iter().any(|h| h.action == "ame:nade"));
}

#[test]
fn default_window_sizes_keep_map_and_load_actions_visible() {
    let p = prefabs();
    let data = crate::windows::app_data();
    let load = LoadView { slots: [(vec![5, 1], true), (vec![], false), (vec![], false)] };
    for app in ["GoOut", "LoadData", "Internet", "Asobu"] {
        let d = &data[app];
        for (dw, dh) in [(0., 0.), (100., 0.), (0., 80.)] {
            let rect = Rect { x: 10., y: 30., w: d.w + dw, h: d.h + dh };
            let (items, mut hits) = window_layout_dyn(&p, app, "", rect, &|_| None, &Dyn { load: (app == "LoadData").then_some(&load), ..Default::default() });
            let count = hits.len();
            clip_window_hits(&items, &mut hits);
            assert_eq!(hits.len(), count, "{app} {rect:?}");
        }
    }
}

#[test]
fn resized_window_clips_nested_scroll_views_and_webcam_input() {
    let outer = Rect { x: 10., y: 30., w: 200., h: 100. };
    let inner = Rect { x: 50., y: 20., w: 200., h: 80. };
    let masks = vec![("app/".into(), outer), ("app/list/".into(), inner)];
    let c = clip_for(&masks, "app/list/item").unwrap();
    assert_eq!((c.x, c.y, c.w, c.h), (50., 30., 160., 70.));
    let p = prefabs();
    for (w, h) in [(1400., 508.), (716., 1010.)] {
        let rect = Rect { x: 0., y: 0., w, h };
        let (items, mut hits) = window_layout_dyn(&p, "Webcam", "", rect, &|_| None, &Dyn { webcam: Some("test"), ..Default::default() });
        clip_window_hits(&items, &mut hits);
        let area = items.iter().find(|i| i.path.ends_with("/winclip")).unwrap().rect;
        let r = hits.iter().find(|h| h.action == "ame:nade").unwrap().rect;
        assert!(r.x >= area.x && r.y >= area.y && r.x + r.w <= area.x + area.w + 0.01 && r.y + r.h <= area.y + area.h + 0.01);
    }
}

#[test]
fn webcam_scale_is_smooth_and_covers_nakami_on_resize() {


    let p = prefabs();
    let frame = "stream_ame_idle_normal_004_2.png";
    let at = |w: f32, h: f32| {
        let r = Rect { x: 100.0, y: 50.0, w, h };
        let (items, _) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some(frame), ..Default::default() });
        let nk = nakami_rect(&p, "Webcam", r).unwrap();
        let rect = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.rect).unwrap();
        (nk, rect("/App_Webcam/BG"), rect("/App_Webcam/stream_ame_handspinner"))
    };
    for (w, h) in [(716.0, 508.0), (717.0, 508.0), (715.0, 460.0), (1000.0, 700.0), (1263.0, 68.0), (120.0, 700.0), (1436.0, 1032.0)] {
        let (nk, bg, ame) = at(w, h);
        for (label, r) in [("BG", bg), ("Аме", ame)] {

            assert!(r.x <= nk.x + 0.01 && r.x + r.w >= nk.x + nk.w - 0.01, "{label} {w}×{h}: щель справа {r:?} / {nk:?}");
            assert!(r.y <= nk.y + 0.01 && r.y + r.h >= nk.y + nk.h - 0.01, "{label} {w}×{h}: щель снизу {r:?} / {nk:?}");

            assert!((r.w / r.h - 348.0 / 227.0).abs() < 1e-3, "{label} {w}×{h}: пропорции {r:?}");
            assert!((r.x + r.w / 2.0 - (nk.x + nk.w / 2.0)).abs() < 0.01, "{label} {w}×{h}: не по центру X");
            assert!((r.y + r.h / 2.0 - (nk.y + nk.h / 2.0)).abs() < 0.01, "{label} {w}×{h}: не по центру Y");
        }
    }

    let base = at(716.0, 508.0).2.w;
    let plus = at(717.0, 508.0).2.w;
    assert!((plus - base).abs() < 5.0, "скачок масштаба при +1 px: {base} → {plus}");

    let (mail, _) = window_layout(&p, "Mail", "m", Rect { x: 0.0, y: 0.0, w: 1100.0, h: 700.0 }, &|_| None);
    assert_eq!((mail.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect.w, mail.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect.h), (1500.0, 900.0));
}

#[test]
fn webcam_clip_offset_does_not_change_when_window_is_dragged() {

    let p = prefabs();
    let frame = "stream_ame_idle_normal_004_2.png";
    let base = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
    let moved = Rect { x: 612.0, y: 244.0, w: 716.0, h: 508.0 };
    let layout_at = |r: Rect| window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some(frame), ..Default::default() }).0;
    let (a, b) = (layout_at(base), layout_at(moved));
    let rect = |items: &[Item], suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.rect).unwrap();
    for suffix in ["/App_Webcam/BG", "/App_Webcam/stream_ame_handspinner"] {
        let (ra, rb) = (rect(&a, suffix), rect(&b, suffix));
        assert!((ra.w - rb.w).abs() < 0.001 && (ra.h - rb.h).abs() < 0.001, "{suffix}: drag меняет размер {ra:?} → {rb:?}");
        assert!(((rb.x - ra.x) - (moved.x - base.x)).abs() < 0.001, "{suffix}: drag сдвигает клип не на дельту окна: {ra:?} → {rb:?}");
        assert!(((rb.y - ra.y) - (moved.y - base.y)).abs() < 0.001, "{suffix}: drag сдвигает клип не на дельту окна: {ra:?} → {rb:?}");
    }

    let hit = |items: &[Item]| items.iter().find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with(frame))).unwrap().rect;
    assert!(((hit(&b).x - hit(&a).x) - (moved.x - base.x)).abs() < 0.001, "кадр Аме не переехал с окном");
}

#[test]
fn clip_px_rounds_outward_so_content_edges_are_not_cut() {

    let c = Rect { x: 423.0, y: 534.0, w: 696.0, h: 444.0 };
    for k in [0.5f32, 0.625, 2.0 / 3.0, 0.926, 1.0, 1.333] {
        let (x, y, w, h) = clip_px(c, k, 1.0);
        let (l, b) = (c.x * k, (CANVAS_H - c.y - c.h) * k);
        let (r, t) = ((c.x + c.w) * k, (CANVAS_H - c.y) * k);
        assert!(x as f32 <= l && (x + w) as f32 >= r, "scissor срезает край по X при k={k}: {}..{} vs {l}..{r}", x, x + w);
        assert!(y as f32 <= b && (y + h) as f32 >= t, "scissor срезает край по Y при k={k}: {}..{} vs {b}..{t}", y, y + h);
    }

    let (_, _, w, h) = clip_px(Rect { x: 0.0, y: 0.0, w: 10.0, h: -4.0 }, 1.0, 1.0);
    assert_eq!((w, h), (10, 0));
}

#[test]
fn clip_px_accounts_for_letterbox_offset_and_dpi() {
    let c = Rect { x: 100.0, y: 200.0, w: 300.0, h: 400.0 };
    let (x, y, w, h) = clip_px(c, 0.5, 1.0);
    let (ox, oy) = (40.0, 15.0);
    let (px, py, pw, ph) = clip_px_at(c, 0.5, 1.0, ox, oy);
    assert!((px - (x + ox as i32)).abs() <= 1, "смещение X не учтено: {px} vs {}", x + 40);
    assert!((py - (y + oy as i32)).abs() <= 1, "смещение Y не учтено: {py} vs {}", y + 15);
    assert_eq!((pw, ph), (w, h), "размер клипа не должен зависеть от смещения");

    let (qx, qy, qw, qh) = clip_px_at(c, 0.5, 2.0, ox, oy);
    assert!((qx - (px * 2)).abs() <= 2 && (qy - (py * 2)).abs() <= 2, "dpi не применён к смещению: {qx},{qy}");
    assert!((qw - pw * 2).abs() <= 3 && (qh - ph * 2).abs() <= 3, "dpi не применён к размеру: {qw}x{qh}");
}

#[test]
fn hover_tip_at_prefers_the_last_drawn_caller() {
    let a = tip_of("Амэ", "низ", false, Some(TIP_ICON_AME));
    let mut b = tip_of("ОС", "верх", false, Some(TIP_ICON_OS));
    b.rect = Rect { x: 20.0, y: 20.0, w: 40.0, h: 40.0 };
    let picked = hover_tip_at(vec![a, b.clone()], (25.0, 25.0)).expect("верхний тултип");
    assert_eq!(picked.body, b.body, "побеждает последний в обходе (верхний по отрисовке)");
    assert!(hover_tip_at(vec![b], (200.0, 200.0)).is_none(), "мимо прямоугольника — пусто");
}

#[test]
fn empty_tooltip_callers_are_silent() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 900.0, h: 700.0 };


    assert!(window_hovers(&p, "Test", r, &[]).is_empty());

    assert!(window_hovers(&p, "AsobuLust", r, &[]).is_empty());
}

#[test]
fn pill_sheet_tooltip_switches_at_the_medical_dose() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 500.0, h: 400.0 };
    let sheet = pill_sheet_rect(&p, "PillDypass", r).expect("DaypassSheet_Layout");
    let before = pill_sheet_tip(&p, "PillDypass", r, 0, 2).expect("System_Clickme");
    assert_eq!(before.body, tooltip_by_id("System_Clickme").expect("System_Clickme").body);
    assert_eq!(before.rect, sheet, "тултип привязан к листу таблеток");
    let at = pill_sheet_tip(&p, "PillDypass", r, 2, 2).expect("Tooltip_more");
    assert_eq!(at.body, tooltip_by_id("Tooltip_more").expect("Tooltip_more").body);
    assert!(pill_sheet_tip(&p, "PillHappa", r, 0, 1).is_none(), "у PillHappa нет SheetView");
    assert!(pill_sheet_tip(&p, "PillPuron", r, 0, 1).is_some());
    for dose in [0, 3, 4] {
        assert!(pill_sheet_tip(&p, "PillHipron", r, dose, 3).is_none());
    }
    let tips = window_hovers(&p, "PillHipron", r, &["OkusuriHiPuronOverdose".into()]);
    assert_eq!(tips.len(), 1);
    assert_eq!(tips[0].body, sys_text("System_NewNeta").unwrap());
}

#[test]
fn tooltips_follow_prefab_and_hints() {
    let p = prefabs();
    let r = Rect { x: 100.0, y: 50.0, w: 700.0, h: 500.0 };

    for app in ["Internet", "Asobu", "PillPuron"] {
        let id = if app == "PillPuron" { "System_Clickme" } else { "System_DoubleClickme" };
        let jp = sys_text_lang(id, crate::stream::Lang::Jp).unwrap();
        let ru = sys_text_lang(id, crate::stream::Lang::Ru).unwrap();
        assert_ne!(ru, jp);
        let defs = &tooltip_defs()[app];
        assert!(defs.values().any(|d| d.show && d.text == jp));
        assert_eq!(literal_tip(&jp, crate::stream::Lang::Ru), ru);
        assert_eq!(literal_tip(&jp, crate::stream::Lang::Jp), jp);
    }

    let hinted = window_hovers(&p, "Internet", r, &["InternetPoketter".into()]);
    assert!(hinted.iter().any(|t| t.body.contains("идея") || t.body.contains("新しい") || t.body.contains("new idea") || t.body.contains("ネタ")), "{:?}", hinted.iter().map(|t| &t.body).collect::<Vec<_>>());

    let tm = window_hovers(&p, "TaskManager", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &[]);
    assert!(tm.len() >= 4 && tm.iter().all(|t| !t.body.is_empty()), "{tm:?}");
    assert!(tm.iter().all(|t| t.tutorial && t.icon.is_none()), "туториал: `PienTorial2D` без иконки/имени");

    assert!(window_hovers(&p, "Sleep", r, &[]).is_empty());
}


#[test]
fn tutorial_by_id_returns_pien_without_speaker() {
    let t = tutorial_by_id("tooltip_day2").expect("tooltip_day2");
    assert!(t.tutorial && t.speaker.is_empty() && t.icon.is_none());
    assert!(t.body.contains("времени суток") || t.body.contains("stages") || t.body.contains("時間"), "{}", t.body);
    assert!(tutorial_by_id("tutorial_first").is_some());
    assert!(tutorial_by_id("no_such_tooltip").is_none());
}


fn tip_measure(s: &str, size: f32) -> f32 {
    s.chars().count() as f32 * size * 0.5
}

fn tip_of(speaker: &str, body: &str, tutorial: bool, icon: Option<&'static str>) -> HoverTip {
    HoverTip { rect: Rect { x: 0.0, y: 0.0, w: 10.0, h: 10.0 }, speaker: speaker.into(), body: body.into(), icon, tutorial }
}

fn tip_item_of<'a>(items: &'a [Item], path: &str) -> &'a Item {
    items.iter().find(|i| i.path == path).unwrap_or_else(|| panic!("нет {path}"))
}

fn tip_text(it: &Item) -> (&str, f32, i32) {
    match &it.kind {
        Kind::Text { text, size, align, .. } => (text.as_str(), *size, *align),
        _ => panic!("{} не текст", it.path),
    }
}

#[test]
fn tooltip_balloon_uses_prefab_padding_and_header() {


    let screen = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
    let items = tooltip_layout(&tip_of("Амэ", "первая строка\nвторая", false, Some(TIP_ICON_AME)), (600.0, 400.0), screen, &tip_measure);
    let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;

    assert_eq!((bal.w, bal.h), (130.0 + 15.0 + 30.0, 10.0 + 29.0 + 4.0 + 2.0 * 25.0 + 35.0));

    assert_eq!((bal.x, bal.y), (600.0, 400.0));
    match &tip_item_of(&items, "/Tooltip2D/Baloon").kind {

        Kind::Image { sprite: Some(s), sliced, .. } => {
            assert_eq!(s.png, TIP_BALLOON_L);
            assert_eq!(s.border, [42.0, 28.0, 9.0, 8.0]);
            assert!(*sliced, "9-slice");
        }
        _ => panic!("пузырь не картинка"),
    }
    let icon = tip_item_of(&items, "/Tooltip2D/Header/Icon").rect;
    assert_eq!((icon.x, icon.y, icon.w, icon.h), (615.0 + 12.0, bal.y + bal.h - 10.0 - 29.0, 28.0, 29.0));
    let (name, size, align) = tip_text(tip_item_of(&items, "/Tooltip2D/Header/Name"));
    assert_eq!((name, size), ("Амэ", TIP_FONT));
    assert_eq!(align & 15, 3, "лево-середина, как `m_VerticalAlignment: 512`");
    let (body, size, align) = tip_text(tip_item_of(&items, "/Tooltip2D/Body"));
    assert_eq!((body, size), ("первая строка\nвторая", TIP_FONT));
    assert!(align & TEXT_NO_SHRINK != 0, "TMP без auto-size");

    let os = tooltip_layout(&tip_of("ОС", "текст", false, Some(TIP_ICON_OS)), (600.0, 400.0), screen, &tip_measure);
    match &tip_item_of(&os, "/Tooltip2D/Header/Icon").kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, TIP_ICON_OS),
        _ => unreachable!(),
    }
}

#[test]
fn tooltip_tutorial_is_pientorial() {


    let screen = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
    let items = tooltip_layout(&tip_of("", "строка один\nстрока два", true, None), (900.0, 500.0), screen, &tip_measure);
    assert!(!items.iter().any(|i| i.path.starts_with("/Tooltip2D/Header")), "у туториала нет имени/иконки");
    let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;
    assert_eq!((bal.x + bal.w, bal.y), (902.0, 590.0));
    assert_eq!(bal.w, 11.0 * 10.0 + 30.0 + 20.0);
    assert_eq!(bal.h, 15.0 + 35.0 + 2.0 * 25.0);
    match &tip_item_of(&items, "/Tooltip2D/Baloon").kind {
        Kind::Image { sprite: Some(s), .. } => {
            assert_eq!(s.png, TIP_BALLOON);
            assert_eq!(s.border, [9.0, 28.0, 42.0, 8.0]);
        }
        _ => unreachable!(),
    }
    let pien = tip_item_of(&items, "/PienTorial2D/Pien").rect;
    assert_eq!((pien.x, pien.y, pien.w, pien.h), (900.0 + 40.0 - 56.0, 500.0 + 50.0 - 55.0, 112.0, 110.0));
}

#[test]
fn tooltip_stays_on_screen_and_wraps_long_text() {
    let screen = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };

    let long = "очень длинная строка подсказки, которая не влезает в префабную ширину пузыря";
    let items = tooltip_layout(&tip_of("Амэ", long, false, Some(TIP_ICON_AME)), (1900.0, 1060.0), screen, &tip_measure);
    let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;
    assert_eq!((bal.x + bal.w, bal.y + bal.h), (1932.0, 1080.0));
    assert!(bal.w <= 400.0 + 45.0 + 0.01, "ширина по префабу 445, текст переносится: {}", bal.w);
    let (body, ..) = tip_text(tip_item_of(&items, "/Tooltip2D/Body"));
    assert!(body.lines().count() > 1, "текст перенесён: {body:?}");

    let tut = tooltip_layout(&tip_of("", long, true, None), (10.0, 600.0), screen, &tip_measure);
    let b = tip_item_of(&tut, "/Tooltip2D/Baloon").rect;
    assert_eq!(b.x, -12.0);
    match &tip_item_of(&tut, "/Tooltip2D/Baloon").kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, TIP_BALLOON, "`PienTorial2D` без `m_FlipX`"),
        _ => unreachable!(),
    }
}

#[test]
fn grid_group_places_cells_in_rows() {
    let g = Grid { cell: [140.0, 50.0], spacing: [0.0, 0.0], constraint: 1, count: 4, corner: 0, axis: 0, align: 0, pad: [0.0; 4] };
    let v = grid_slots(&g, Rect { x: 0.0, y: 0.0, w: 600.0, h: 300.0 }, 6);
    assert_eq!(v.len(), 6);
    assert_eq!((v[0].x, v[1].x, v[3].x), (0.0, 140.0, 420.0), "4 столбца");
    assert_eq!(v[4].x, 0.0, "пятая ячейка — на новой строке");
    assert!(v[4].y < v[0].y, "вторая строка ниже");
}

#[test]
fn control_panel_language_toggles_do_not_overlap() {
    let p = prefabs();
    let (items, _) = window_layout(&p, "ControlPanel", "C", Rect { x: 0.0, y: 0.0, w: 680.0, h: 700.0 }, &|_| None);
    let pos: Vec<(i32, i32)> = items.iter().filter(|i| i.path.contains("/langRoot/") && i.path.ends_with("/Background")).map(|i| (i.rect.x as i32, i.rect.y as i32)).collect();
    assert_eq!(pos.len(), 11);
    let uniq: std::collections::HashSet<_> = pos.iter().collect();
    assert_eq!(uniq.len(), 11, "11 переключателей языка в разных местах: {pos:?}");
}

#[test]
fn control_panel_shows_values_and_has_actions() {
    let p = prefabs();
    let v = PanelView { bgm: 70, se: 30, lang: 1, res: 1 };
    let (items, hits) = window_layout_dyn(&p, "ControlPanel", "C", Rect { x: 0.0, y: 0.0, w: 680.0, h: 700.0 }, &|_| None, &Dyn { panel: Some(&v), ..Default::default() });
    for t in ["70", "30"] {
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)), "{t}");
    }
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    for a in ["cp:bgm", "cp:se", "cp:lang:0", "cp:lang:10", "cp:ok", "cp:cancel"] {
        assert!(acts.contains(&a), "{a} нет среди {acts:?}");
    }
    let checks = items.iter().filter(|i| i.path.contains("/langRoot/") && i.path.ends_with("/Checkmark")).count();
    assert_eq!(checks, 1, "галочка только у выбранного языка: {checks}");
}

#[test]
fn jine_has_sticker_panel_and_sticker_messages() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 };
    let v = JineView { msgs: vec![(false, "\u{1}stamp:ok_5.png".to_string())], ..Default::default() };
    let (items, hits) = window_layout_dyn(&p, "Jine", "J", r, &|_| None, &Dyn { jine: Some(&v), ..Default::default() });
    assert!(hits.iter().any(|h| h.action == "jine:stamp:0"), "стикеры внизу окна кликабельны");
    assert_eq!(items.iter().filter(|i| i.path.starts_with("jine/stamp") && i.path != "jine/stampmsg").count(), 8, "все 8 стикеров сеткой");
    assert!(items.iter().any(|i| i.path == "jine/stampmsg"), "отправленный стикер в ленте");
    assert!(stamp_file(0, crate::stream::Lang::Jp).as_deref() == Some("ok_5.png") && stamp_file(7, crate::stream::Lang::Ru).is_some());
    assert_ne!(stamp_file(0, crate::stream::Lang::Ru), stamp_file(0, crate::stream::Lang::Jp), "русские стикеры отличаются");
}

#[test]
fn jine_waiting_for_stamps_does_not_show_input_actions() {
    let p = prefabs();
    let rect = Rect { x: 100.0, y: 100.0, w: 600.0, h: 700.0 };
    for hidden in [true, false] {
        let view = JineView { stamps_hidden: hidden, ..Default::default() };
        let (_, hits) = window_layout_ex(&p, "Jine", "JINE", rect, &|_| None, None, None, Some(&view), None, None);
        assert_eq!(hits.iter().any(|hit| hit.action.starts_with("jine:stamp:")), !hidden);
    }
}

#[test]
fn jine_options_replace_stickers_and_are_clickable() {
    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 };
    let v = JineView { msgs: vec![(true, "question".into())], options: vec!["yes".into(), "no thanks".into()], ..Default::default() };
    let (items, hits) = window_layout_dyn(&p, "Jine", "J", r, &|_| None, &Dyn { jine: Some(&v), ..Default::default() });
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"jine:opt:0") && acts.contains(&"jine:opt:1"), "{acts:?}");
    assert!(!acts.iter().any(|a| a.starts_with("jine:stamp")), "стикеров нет, пока есть варианты");
    let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap().rect.y;
    assert!(y("yes") > y("no thanks"), "варианты сверху вниз");
}

#[test]
fn draw_order_is_parent_before_children() {
    let list = draw_list(&main_scene(), Some("MainPanel"));
    let p = list.iter().position(|i| i.path.ends_with("MainPanel")).unwrap();
    let t = list.iter().position(|i| i.path.ends_with("MainPanel/Taskbar")).unwrap();
    assert!(p < t);
    assert!(list.len() > 100, "{}", list.len());
}

fn has_japanese(s: &str) -> bool {
    s.chars().any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff | 0xff66..=0xff9f))
}

#[test]
fn jine_tokens_resolve_by_language() {

    use crate::stream::Lang;
    let id = "Jine_BeforeEnding_Needy000";
    let jp = jine_line_text_lang(id, Lang::Jp);
    let ru = jine_line_text_lang(id, Lang::Ru);
    assert!(!jp.is_empty() && !ru.is_empty());
    assert_ne!(jp, ru);
    assert!(!has_japanese(&ru), "{ru}");

    assert!(jine_line_text_lang("NoSuchLine", Lang::Ru).is_empty());
}

#[test]
fn text_pages_take_body_from_systemtext_on_language() {


    for (app, id) in [
        ("YachinMail", "Event_Aim_Rent_Mail001"),
        ("Psyche1", "Event_Psyche_Nikki_1"),
        ("Psyche4", "Event_Psyche_Nikki_4"),
        ("Event_Diary001", "Event_Diary001"),
        ("Event_Diary004", "Event_Diary004"),
        ("HintTextAfterEnding", "NetShutHint"),
        ("TextEditor", "System_secret_Contents"),
    ] {
        assert_eq!(text_page_id(app), Some(id), "{app}");
        let jp = page_text_lang(app, crate::stream::Lang::Jp).expect(app);
        let ru = page_text_lang(app, crate::stream::Lang::Ru).expect(app);
        assert!(!jp.is_empty() && !ru.is_empty(), "{app}");
        assert_ne!(jp, ru, "{app}: текст не переключился");
        assert!(!has_japanese(&ru), "{app}: японский текст на Ru");
    }
}

#[test]
fn key_window_titles_and_menu_labels_follow_language() {


    use crate::stream::Lang;
    assert_eq!(app_title_lang("TaskManager", Lang::Ru).as_deref(), Some("Диспетчер задач"));
    assert_eq!(app_title_lang("TaskManager", Lang::En).as_deref(), Some("Task Manager"));
    assert_eq!(app_title_lang("YachinMail", Lang::Ru).as_deref(), Some("Электронная почта"));
    assert_eq!(app_title_lang("YachinMail", Lang::En).as_deref(), Some("E-Mail"));
    assert_eq!(sys_text_lang("Start_Menu_Open", Lang::Ru).as_deref(), Some("ПУСК"));
    assert_eq!(sys_text_lang("Start_Menu_Open", Lang::En).as_deref(), Some("START"));
    for app in ["TaskManager", "Jine", "Poketter", "NetaChoose", "ManualHaishin", "ControlPanel", "TextEditor"] {
        let ru = app_title_lang(app, Lang::Ru).unwrap_or_else(|| panic!("{app}"));
        assert!(!has_japanese(&ru), "{app}: заголовок на Ru содержит японский: {ru}");
    }

    let p = prefabs();
    let r = Rect { x: 0.0, y: 0.0, w: 716.0, h: 508.0 };
    for lang in [Lang::En, Lang::Ru] {
        let title = app_title_lang("TaskManager", lang).unwrap();
        let list = window_draw_list(&p, "TaskManager", &title, r);
        let drawn = list.iter().find(|i| i.path.ends_with("/Header/Title")).expect("заголовок");
        assert!(matches!(&drawn.kind, Kind::Text { text, .. } if text == &title), "{lang:?}");
    }
}
