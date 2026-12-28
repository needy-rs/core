use super::*;
use crate::live;

#[test]
fn scene_children_release_spare_capacity() {
    fn spare(nodes: &[Node]) -> usize {
        nodes
            .iter()
            .map(|n| n.children.capacity() - n.children.len() + spare(&n.children))
            .sum()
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
    let parent = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };

    let xf = Xf {
        ui: true,
        pos: Some([10.0, 20.0]),
        scale: None,
        amin: Some([0.5, 0.5]),
        amax: Some([0.5, 0.5]),
        size: Some([200.0, 100.0]),
        pivot: Some([0.5, 0.5]),
    };
    assert_eq!(
        layout(&xf, parent),
        Rect {
            x: 960.0 + 10.0 - 100.0,
            y: 540.0 + 20.0 - 50.0,
            w: 200.0,
            h: 100.0
        }
    );

    let xf = Xf {
        ui: true,
        pos: Some([0.0, 0.0]),
        scale: None,
        amin: Some([0.0, 0.0]),
        amax: Some([1.0, 1.0]),
        size: Some([-20.0, -40.0]),
        pivot: Some([0.5, 0.5]),
    };
    assert_eq!(
        layout(&xf, parent),
        Rect {
            x: 10.0,
            y: 20.0,
            w: 1900.0,
            h: 1040.0
        }
    );

    let xf = Xf {
        ui: true,
        pos: Some([8.0, -8.0]),
        scale: None,
        amin: Some([0.0, 1.0]),
        amax: Some([1.0, 1.0]),
        size: Some([-20.0, 26.0]),
        pivot: Some([0.0, 1.0]),
    };
    let r = layout(
        &xf,
        Rect {
            x: 100.0,
            y: 100.0,
            w: 700.0,
            h: 400.0,
        },
    );
    assert_eq!(
        r,
        Rect {
            x: 108.0,
            y: 500.0 - 8.0 - 26.0,
            w: 680.0,
            h: 26.0
        }
    );

    let t = Xf {
        ui: false,
        pos: None,
        scale: None,
        amin: None,
        amax: None,
        size: None,
        pivot: None,
    };
    assert_eq!(layout(&t, parent), parent);
}

#[test]
fn main_panel_fills_canvas_and_taskbar_is_a_bar() {
    let s = main_scene();
    let list = draw_list(&s, Some("MainPanel"));
    let panel = list
        .iter()
        .find(|i| i.path.ends_with("MainPanel"))
        .expect("панель рисуется");
    assert_eq!((panel.rect.w, panel.rect.h), (CANVAS_W, CANVAS_H));
    let bar = list
        .iter()
        .find(|i| i.path.ends_with("MainPanel/Taskbar"))
        .expect("панель задач");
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

    for (name, app) in [
        ("asobu", "Asobu"),
        ("neru", "Sleep"),
        ("okusuri", "Pills"),
        ("internet", "Internet"),
        ("Odekake", "GoOut"),
        ("Live", "NetaChoose"),
    ] {
        let h = hits
            .iter()
            .find(|h| h.name == name && h.app == app)
            .unwrap_or_else(|| panic!("{name}: {:?}", by.get(name)));
        assert!(
            h.rect.w > 10.0 && h.rect.h > 10.0 && h.rect.x >= 0.0 && h.rect.x + h.rect.w <= CANVAS_W,
            "{h:?}"
        );
    }

    for app in ["Poketter", "Jine", "TaskManager", "LoadData"] {
        let h = hits.iter().find(|h| h.app == app).unwrap_or_else(|| panic!("{app}"));
        assert!(h.on_taskbar, "{app} должен быть на панели задач");
    }
    assert!(
        !by["asobu"].on_taskbar && !by["neru"].on_taskbar,
        "ярлыки стола под окнами"
    );
    assert!(by["StartButton"].on_taskbar);
    assert!(!hits.iter().any(|h| h.app == "Hakkyo"), "служебные ярлыки не кликаются");
}

#[test]
fn hakkyo_window_shows_gjhf_and_submits_from_both_buttons() {
    let p = prefabs();
    let (items, hits) = window_layout(
        &p,
        "Hakkyo",
        "Hakkyo",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 812.0,
            h: 325.0,
        },
        &|_| None,
    );
    assert_eq!(
        hits.iter().filter(|h| h.action == "hakkyo:submit").count(),
        2,
        "{hits:?}"
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Gjhf.")),
        "текст окна"
    );
    let ok = sys_text("Dialog_OK").unwrap();
    let cancel = sys_text("Dialog_Cancell").unwrap();
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &ok)),
        "OK"
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &cancel)),
        "Cancel"
    );
}

#[test]
fn hakkyo_shortcuts_click_only_when_parent_alpha_is_on() {
    let roots = main_scene();
    assert!(
        !shortcuts(&roots).iter().any(|h| h.app == "Hakkyo"),
        "alpha = 0: ярлыки невидимы"
    );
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
    let (items, hits) = window_layout(
        &p,
        "Die",
        "Die",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 812.0,
            h: 325.0,
        },
        &|_| None,
    );
    assert_eq!(hits.iter().filter(|h| h.action == "die:submit").count(), 2, "{hits:?}");
    let ten = crate::master::ten_comment();
    let want = crate::stream::talk(&ten, "Ending_KowaiInternet_Day3_Title", crate::settings::current_lang()).unwrap();
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == want)),
        "текст `DIE` из `tencomment`"
    );

    let ok = sys_text("Dialog_OK").unwrap();
    let labels = items
        .iter()
        .filter(|i| i.path.contains("ButtonRoot") && matches!(&i.kind, Kind::Text { .. }))
        .count();
    assert!(labels >= 2, "подписи кнопок: {labels}");
    assert!(
        items
            .iter()
            .filter(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &ok))
            .count()
            >= 2
    );
}

#[test]
fn secret_txt_window_shows_system_text_with_picture_below() {
    let p = prefabs();
    let (items, _) = window_layout_dyn(
        &p,
        "TextEditor",
        "t",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 900.0,
            h: 700.0,
        },
        &|_| None,
        &Dyn::default(),
    );
    let text = items
        .iter()
        .find(|i| i.path.ends_with("/Content/Text (TMP)"))
        .expect("текст страницы");
    let Kind::Text { text: t, size, .. } = &text.kind else {
        panic!("{text:?}")
    };

    assert_eq!(
        t.replace("\r", ""),
        sys_text("System_secret_Contents").unwrap().replace('\r', "")
    );
    assert!(!t.contains("賃料"));

    assert_eq!(*size, 20.0);

    let pic = items
        .iter()
        .find(|i| i.path.ends_with("/Content/Image"))
        .expect("картинка");
    match &pic.kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "pics/auto_ending.png"),
        k => panic!("{k:?}"),
    }
    let lines: usize = t
        .replace('\r', "")
        .split('\n')
        .map(|p| crate::ui::wrap_px(p, text.rect.w, *size).len().max(1))
        .sum();
    let text_bottom = text.rect.y + text.rect.h - lines as f32 * size * 1.25;
    assert!(
        pic.rect.y + pic.rect.h <= text.rect.y + text.rect.h + 0.5,
        "картинка ниже верха текста"
    );
    assert!(
        text_bottom + 0.5 >= pic.rect.y + pic.rect.h - 40.0,
        "картинка начинается у нижнего края текста: {text_bottom} / {:?}",
        pic.rect
    );
}

#[test]
fn secret_txt_opens_only_in_completed_mode() {
    use crate::settings::Settings;

    let hits = shortcuts(&main_scene());
    let h = hits.iter().find(|h| h.name == "himitu").expect("ярлык himitu");
    assert_eq!(h.app, "TextEditor");

    let mut s = Settings::default();
    for e in crate::boot::ENDING_TYPES
        .iter()
        .filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut")
        .skip(1)
    {
        s.add_mita_end(e);
    }
    assert!(!s.all_endings_seen());
    assert!(!shortcut_openable(&h.app, false));

    let missing = *crate::boot::ENDING_TYPES
        .iter()
        .find(|e| **e != "Ending_Completed" && **e != "Ending_NetShut" && !s.has_seen(e))
        .unwrap();
    s.add_mita_end(missing);
    assert!(s.all_endings_seen());
    assert!(shortcut_openable(&h.app, true));

    assert!(shortcut_openable("Asobu", false) && shortcut_openable("Pills", false));
}

#[test]
fn kakusinikuru_webcam_covers_secret_icon() {
    let icon = shortcuts(&main_scene())
        .iter()
        .find(|h| h.name == "himitu")
        .expect("ярлык himitu")
        .rect;
    let mut wins = crate::windows::Windows::new();
    wins.new_window("Webcam", false).unwrap();

    wins.toggle_maximize("Webcam");
    wins.reset_size("Webcam");
    wins.place_window("Webcam", 591.0, 852.0);
    let w = wins.get("Webcam").unwrap();
    assert_eq!((w.x, w.y, w.w, w.h), (591.0, 852.0, 716.0, 508.0));

    let win = Rect {
        x: 242.0 + w.x,
        y: w.y - w.h,
        w: w.w,
        h: w.h,
    };
    assert!(
        win.x <= icon.x && icon.x + icon.w <= win.x + win.w,
        "ярлык по X внутри окна: {win:?} vs {icon:?}"
    );
    assert!(
        win.y <= icon.y && icon.y + icon.h <= win.y + win.h,
        "ярлык по Y внутри окна: {win:?} vs {icon:?}"
    );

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
    let r = Rect {
        x: 400.0,
        y: 300.0,
        w: 716.0,
        h: 508.0,
    };
    for (app, kind) in [
        ("Webcam", Normal),
        ("TaskManager", Normal),
        ("Login", Normal),
        ("CrashNakami", Compact),
        ("Asobu", NoInteractive),
        ("Jine", Normal),
    ] {
        let (items, _) = window_layout_dyn(
            &p,
            app,
            app,
            r,
            &|_| None,
            &Dyn {
                win_kind: Some(kind),
                ..Default::default()
            },
        );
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
    let r = Rect {
        x: 400.0,
        y: 300.0,
        w: 716.0,
        h: 508.0,
    };
    let list = window_draw_list(&p, "Jine", "JINE", r);
    let icon = list.iter().find(|i| i.path.ends_with("/Header/Icon")).unwrap();
    let title = list.iter().find(|i| i.path.ends_with("/Header/Title")).unwrap();
    assert_eq!(title.rect.x - icon.rect.x - icon.rect.w, 6.0);
    assert_eq!(frame_title_size(&title.path, crate::stream::Lang::Ru), Some(16.0));
    assert_eq!(frame_title_size(&title.path, crate::stream::Lang::En), Some(20.0));
    assert_eq!(
        frame_title_size("/WindowBase/Header/Title", crate::stream::Lang::Ru),
        Some(20.0)
    );
}

#[test]
fn app_prefabs_and_window_frame() {
    let p = prefabs();
    assert_eq!(p.apps.len(), 76);
    assert_eq!(p.apps["Internet"].prefab, "App_Internet");
    assert_eq!(p.apps["Jine"].prefab, "App_JINE_2D");
    assert_eq!(p.window_base[0].name, "WindowBase2D");
    let r = Rect {
        x: 400.0,
        y: 300.0,
        w: 716.0,
        h: 508.0,
    };
    let list = window_draw_list(&p, "Internet", "インターネット", r);
    assert!(
        list.iter().any(|i| i.path.contains("/content/")),
        "содержимое приложения внутри Nakami"
    );
    let title = list
        .iter()
        .find(|i| i.path.ends_with("/Header/Title"))
        .expect("заголовок");
    assert!(
        matches!(&title.kind, Kind::Text { text, .. } if text == "インターネット"),
        "плейсхолдер заменён именем приложения"
    );
    assert!(list.iter().any(|i| i.path.contains("/Header")), "заголовок окна");
    assert!(matches!(&title.kind, Kind::Text { size, align, .. } if *size >= 16.0 && align & TEXT_NO_SHRINK != 0));
    assert!(
        list.iter()
            .any(|i| !i.path.contains("/content/") && matches!(&i.kind, Kind::Image { sprite: Some(_), .. })),
        "рамка окна рисуется спрайтами"
    );
    for i in list.iter().filter(|i| !i.path.contains("/content/")) {
        if let Kind::Image {
            sprite: None, color, ..
        } = &i.kind
        {
            if color[3] <= 0.01 {
                continue;
            }
        }
        let (a, b) = (i.rect, r);
        assert!(
            a.x >= b.x - 1.0 && a.y >= b.y - 1.0 && a.x + a.w <= b.x + b.w + 1.0 && a.y + a.h <= b.y + b.h + 1.0,
            "{} {:?} вне {:?}",
            i.path,
            a,
            b
        );
    }
}

#[test]
fn internet_action_at_first_item() {
    let p = prefabs();
    let r = Rect {
        x: 421.0,
        y: 80.0,
        w: 595.0,
        h: 622.0,
    };

    for pt in [(560.0, 475.0), (760.0, 490.0), (880.0, 470.0)] {
        assert_eq!(
            action_at(&p, "Internet", r, pt).as_deref(),
            Some("InternetPoketter"),
            "{pt:?}"
        );
    }
    let tips = window_hovers(&p, "Internet", r, &["InternetPoketter".into()]);
    assert_eq!(
        hover_tip_at(tips, (560.0, 475.0)).unwrap().body,
        sys_text("System_NewNeta").unwrap()
    );
}

#[test]
fn window_buttons_are_bound_to_actions() {
    let p = prefabs();
    let r = Rect {
        x: 400.0,
        y: 300.0,
        w: 700.0,
        h: 400.0,
    };
    let want = [
        ("Asobu", vec!["EntameGame", "PlayIchatuku", "PlayMakeLove"]),
        ("Sleep", vec!["SleepToTwilight", "SleepToNight", "SleepToTomorrow"]),
        (
            "Internet",
            vec![
                "InternetPoketter",
                "InternetPoketterEgosa",
                "InternetYoutube",
                "open:Keijiban",
                "open:Dinder",
            ],
        ),
    ];
    for (app, acts) in want {
        let (_, hits) = window_layout(&p, app, app, r, &|_| None);
        let got: Vec<&str> = hits
            .iter()
            .map(|h| h.action.as_str())
            .filter(|a| !a.starts_with("win:"))
            .collect();
        assert_eq!(got, acts, "{app}");
        assert!(
            hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0),
            "{app}: {hits:?}"
        );
    }
    let (_, go) = window_layout(&p, "GoOut", "GoOut", r, &|_| None);
    let go: Vec<_> = go.into_iter().filter(|h| !h.action.starts_with("win:")).collect();
    assert_eq!(go.len(), 16, "19 мест, из них 3 скрыты до открытия по сюжету");
    assert!(go.iter().any(|h| h.action == "OdekakeShibuya"));
    for hidden in ["OdekakeGinga", "OdekakeZikka", "OdekakeOdaiba"] {
        assert!(!go.iter().any(|h| h.action == hidden), "{hidden} скрыто");
    }

    let open = GoOutView { ginga: true };
    let (_, g2) = window_layout_dyn(
        &p,
        "GoOut",
        "GoOut",
        r,
        &|_| None,
        &Dyn {
            goout: Some(&open),
            ..Default::default()
        },
    );
    let g2: Vec<_> = g2.into_iter().filter(|h| !h.action.starts_with("win:")).collect();
    assert_eq!(g2.len(), 17, "станция `Ginga` включена: {g2:?}");
    assert!(g2.iter().any(|h| h.action == "OdekakeGinga"));
    assert!(!g2
        .iter()
        .any(|h| h.action == "OdekakeZikka" || h.action == "OdekakeOdaiba"));
}

#[test]
fn time_pass_dialog_has_confirm_and_cancel() {
    let p = prefabs();
    let r = Rect {
        x: 320.0,
        y: 300.0,
        w: 812.0,
        h: 352.0,
    };
    let (items, hits) = window_layout(&p, "TimePassDialog", "Подтвердить", r, &|_| None);
    let body = items
        .iter()
        .find(|i| i.path.ends_with("/Body/Text (TMP)"))
        .and_then(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
    assert_eq!(body.as_deref(), sys_text("System_AlertHaishin").as_deref());
    assert!(hits.iter().any(|h| h.action == "timepass:ok"), "{hits:?}");
    assert!(hits.iter().any(|h| h.action == "timepass:cancel"), "{hits:?}");
    let label = |suffix: &str| {
        items
            .iter()
            .find(|i| i.path.ends_with(suffix))
            .and_then(|i| match &i.kind {
                Kind::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
    };
    assert_eq!(
        label("/ConfirmButton/Text (TMP)").as_deref(),
        sys_text("Dialog_OK").as_deref()
    );
    assert_eq!(
        label("/CloseButton/Text (TMP)").as_deref(),
        sys_text("Dialog_Cancell").as_deref()
    );
}

#[test]
fn task_manager_shows_live_stats() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 100.0,
        w: 600.0,
        h: 400.0,
    };
    let stat = |t: i32| Some((1000 + t, 2000 + t, format!("L{t}")));
    let (items, _) = window_layout(&p, "TaskManager", "TM", r, &stat);
    let texts: Vec<&str> = items
        .iter()
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    for t in ["1002", "1003", "1004", "1005", "/2003", "/2005"] {
        assert!(texts.contains(&t), "{t} нет среди {texts:?}");
    }
    assert!(!texts.contains(&"ストレス（+20）"), "плейсхолдер подписи заменён");
    assert!(texts.contains(&"L3"));
}

#[test]
fn graph_balloon_moves_by_local_position() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 400.0,
        h: 357.0,
    };
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(90, 100, "L".into());
    g.delta = 5;
    g.since = 2.0;
    h.insert(3, g);
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        r,
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    let content = Rect {
        x: r.x + 8.0,
        y: r.y + 22.0,
        w: r.w - 20.0,
        h: r.h - 64.0,
    };
    let balloon = items
        .iter()
        .find(|i| i.path.contains("/Stress/balloon") && !i.path.contains("/Topic"))
        .expect("балун Stress");

    let slide_w = content.w - 16.0;
    let want_x = content.x + 8.0 + 0.5 * slide_w - 38.0;

    let expect_x = want_x.min(content.x + content.w - balloon.rect.w);
    assert!(
        (balloon.rect.x - expect_x).abs() < 0.01,
        "balloon x {} ≠ {expect_x}",
        balloon.rect.x
    );

    let topic = sys_text("Status_Stress80").unwrap();
    let t = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &topic))
        .expect("Topic");
    assert!(
        t.rect.x >= content.x,
        "Topic обрезан слева: {:?} < {:?}",
        t.rect.x,
        content.x
    );
    assert!(t.rect.x < balloon.rect.x + balloon.rect.w, "Topic внутри балуна");
}

#[test]
fn action_at_finds_button_under_point() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 100.0,
        w: 578.0,
        h: 321.0,
    };
    let (_, hits) = window_layout(&p, "Asobu", "Asobu", r, &|_| None);
    let hit = hits.iter().find(|h| h.action == "EntameGame").expect("кнопка «Игры»");
    let point = (hit.rect.x + hit.rect.w / 2.0, hit.rect.y + hit.rect.h / 2.0);
    assert_eq!(action_at(&p, "Asobu", r, point).as_deref(), Some("EntameGame"));
    assert_eq!(action_at(&p, "Asobu", r, (r.x + 1.0, r.y + r.h - 1.0)), None);
}

#[test]
fn disabled_and_hidden_action_buttons_follow_set_status() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 100.0,
        w: 578.0,
        h: 321.0,
    };
    let disabled = ["EntameGame".to_string()];
    let hidden = ["PlayMakeLove".to_string()];
    let (items, hits) = window_layout_dyn(
        &p,
        "Asobu",
        "Asobu",
        r,
        &|_| None,
        &Dyn {
            disabled: Some(&disabled),
            hidden: Some(&hidden),
            ..Default::default()
        },
    );
    assert!(
        hits.iter().any(|h| h.action == "EntameGame"),
        "Yada остаётся кликабельной зоной"
    );
    assert!(
        !hits.iter().any(|h| h.action == "PlayMakeLove"),
        "Invisible не ловит клик"
    );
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
    assert!(
        dim[0] < normal[0] && dim[3] <= normal[3],
        "кнопка не погашена: {dim:?} vs {normal:?}"
    );
}

#[test]
fn vertical_group_stacks_children_top_down() {
    let l = Layout {
        vertical: true,
        pad: [0.0; 4],
        spacing: 8.0,
        align: 0,
        control_w: true,
        control_h: true,
        expand_w: true,
        expand_h: true,
    };
    let v = layout_slots(
        &l,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 416.0,
        },
        &[[0.0; 2]; 4],
    );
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
    for (&ty, v) in &h {
        assert!(!v.warning(ty));
    }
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
    for _ in 0..40 {
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, true);
    }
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

    for _ in 0..12 {
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    }
    assert_ne!(graph_value_text(&h[&2]), "100");
    for _ in 0..48 {
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    }
    assert_eq!(graph_value_text(&h[&2]), "1100");

    for _ in 0..360 {
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
    }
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
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    let bg = items
        .iter()
        .find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph"))
        .unwrap();
    let bar = |n: usize| {
        items
            .iter()
            .find(|i| i.path.contains(&format!("/Stress/graph/Image ({n})")))
            .unwrap()
    };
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
    let win = Rect {
        x: 0.0,
        y: 0.0,
        w: 400.0,
        h: 357.0,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        win,
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    let balloon = items
        .iter()
        .find(|i| i.path.ends_with("/Stress/balloon") && matches!(&i.kind, Kind::Image { .. }))
        .expect("балун");
    let topic = items
        .iter()
        .find(|i| i.path.ends_with("/Stress/balloon/Topic") && matches!(&i.kind, Kind::Text { .. }))
        .expect("тема");
    assert!(
        balloon.rect.x >= -0.01 && balloon.rect.x + balloon.rect.w <= win.w + 0.01,
        "балун вне окна: {:?} (окно {win:?})",
        balloon.rect
    );
    assert!(
        topic.rect.x >= balloon.rect.x - 0.01 && topic.rect.x + topic.rect.w <= balloon.rect.x + balloon.rect.w + 0.01,
        "текст вне балуна: {:?} / {:?}",
        topic.rect,
        balloon.rect
    );
}

#[test]
fn graph_balloon_shows_delta_then_topic() {
    let p = prefabs();
    let has_icon = |items: &[Item]| {
        items.iter().any(|i| {
            i.path.ends_with("/Stress/Moji/Image") && i.sprite().is_some_and(|s| s.png == "icon_status_stress.png")
        })
    };
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(80, 100, "L".into());
    g.delta = 5;
    g.since = 0.2;
    h.insert(3, g);
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "+5")),
        "NewValue: diffText"
    );
    assert!(has_icon(&items));
    assert!(items
        .iter()
        .any(|i| i.path.contains("/Stress/balloon") && matches!(&i.kind, Kind::Image { .. })));

    h.get_mut(&3).unwrap().since = 2.0;
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    let topic = sys_text("Status_Stress80").unwrap();
    assert!(has_icon(&items));
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.as_str() == topic)),
        "TopicStress(80)"
    );
    assert!(!items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "+5")));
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
    let (items, _) = window_layout(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| Some((10, 100, "L".into())),
    );
    for (row, png) in [
        ("Follower", "icon_status_follower.png"),
        ("Stress", "icon_status_stress.png"),
        ("Love", "icon_status_love.png"),
        ("Yami", "icon_status_yami.png"),
    ] {
        let icon = items
            .iter()
            .find(|i| i.path.contains(&format!("/{row}/Moji/Image")))
            .unwrap();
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
    let (items, _) = window_layout(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| Some((50, 100, "L".into())),
    );

    let bg = items
        .iter()
        .find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph"))
        .expect("фон графика");
    let bars: Vec<&Item> = items
        .iter()
        .filter(|i| i.path.contains("/Stress/graph/Image ("))
        .collect();
    assert_eq!(bars.len(), 30, "30 полос истории");
    for b in &bars {
        assert!(
            (b.rect.h - bg.rect.h / 2.0).abs() < 0.01,
            "заливка 50/100: {:?} из {:?}",
            b.rect,
            bg.rect
        );
        assert!((b.rect.y - bg.rect.y).abs() < 0.01, "полоса растёт от низа");
    }

    let (items, _) = window_layout(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| Some((100, 100, "L".into())),
    );
    let bg = items
        .iter()
        .find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph"))
        .unwrap();
    let bar = items
        .iter()
        .find(|i| i.path.contains("/Stress/graph/Image (1)"))
        .unwrap();
    assert!((bar.rect.h - bg.rect.h).abs() < 0.01);

    let danger = |v: i32| {
        let (items, _) = window_layout(
            &p,
            "TaskManager",
            "TM",
            Rect {
                x: 0.0,
                y: 0.0,
                w: 600.0,
                h: 400.0,
            },
            &move |t| Some((if t == 3 { v } else { 10 }, 100, "L".into())),
        );
        let value = items.iter().find(|i| i.path.contains("/Stress/Moji/Value")).unwrap();
        match &value.kind {
            Kind::Text { color, .. } => *color,
            _ => panic!(),
        }
    };
    assert!(danger(80)[0] > 0.8 && danger(80)[1] < 0.5, "Stress 80 — красный");
    assert!(danger(79)[2] > 0.7, "Stress 79 — синий");
}

#[test]
fn task_manager_bars_do_not_overlap() {
    let p = prefabs();
    let (items, _) = window_layout(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|t| Some((t, t, format!("L{t}"))),
    );
    let ys: Vec<f32> = ["L2", "L3", "L4", "L5"]
        .iter()
        .map(|l| {
            items
                .iter()
                .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == l))
                .unwrap()
                .rect
                .y
        })
        .collect();
    assert!(ys[0] > ys[1] && ys[1] > ys[2] && ys[2] > ys[3], "{ys:?}");
}

#[test]
fn task_manager_text_and_graph_rects_match_prefab() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 600.0,
        h: 400.0,
    };
    let (items, _) = window_layout(&p, "TaskManager", "TM", r, &|t| Some((t, t, format!("L{t}"))));

    let content = Rect {
        x: r.x + 8.0,
        y: r.y + 22.0,
        w: r.w - 20.0,
        h: r.h - 64.0,
    };
    let slide = Rect {
        x: content.x + 8.0,
        y: content.y + 8.0,
        w: content.w - 16.0,
        h: content.h - 16.0,
    };
    let row_h = (slide.h - 8.0 * 3.0) / 4.0;
    let row = |i: usize| Rect {
        x: slide.x,
        y: slide.y + slide.h - (i as f32 + 1.0) * row_h - i as f32 * 8.0,
        w: slide.w,
        h: row_h,
    };
    let moji = |i: usize| {
        let rw = row(i);
        Rect {
            x: rw.x,
            y: rw.y + (row_h - 40.0) / 2.0,
            w: rw.w,
            h: 40.0,
        }
    };
    let find = |suffix: &str| {
        items
            .iter()
            .find(|i| i.path.contains(suffix))
            .unwrap_or_else(|| panic!("нет {suffix}"))
    };
    for (i, name) in ["Follower", "Stress", "Love", "Yami"].iter().enumerate() {
        let m = moji(i);

        let label = find(&format!("/{name}/Moji/Label"));
        assert!(
            (label.rect.x - (m.x + 60.0)).abs() < 0.01,
            "{name} label x: {:?}",
            label.rect
        );
        assert!(
            (label.rect.y - (m.y + m.h + 2.0 - 16.0)).abs() < 0.01,
            "{name} label y: {:?}",
            label.rect
        );
        assert!(
            (label.rect.w - 400.0).abs() < 0.01 && (label.rect.h - 16.0).abs() < 0.01,
            "{name} label size: {:?}",
            label.rect
        );
        match &label.kind {
            Kind::Text { size, text, align, .. } => {
                assert_eq!(*size, 16.0, "{name} label кегль (160 × localScale 0.1)");
                assert!(
                    align & TEXT_OVERFLOW != 0,
                    "{name} label: Unity Text не ужимается (overflow)"
                );
                assert_eq!(text, &format!("L{}", 2 + i), "{name}");
            }
            k => panic!("{k:?}"),
        }

        let value = find(&format!("/{name}/Moji/Value"));
        assert!(
            (value.rect.x - (m.x + 60.0)).abs() < 0.01,
            "{name} value x: {:?}",
            value.rect
        );
        assert!(
            (value.rect.y - (m.y + 20.0 + 4.0 - 24.0)).abs() < 0.01,
            "{name} value y: {:?}",
            value.rect
        );
        assert!((value.rect.w - 72.0).abs() < 0.01 && (value.rect.h - 24.0).abs() < 0.01);
        match &value.kind {
            Kind::Text { size, align, .. } => {
                assert_eq!(*size, if i == 0 { 40.0 } else { 24.0 }, "{name} value кегль");
                assert!(
                    align & TEXT_OVERFLOW != 0,
                    "{name} value: кегль не подгоняется под 24 px"
                );
            }
            k => panic!("{k:?}"),
        }

        if i == 0 {
            assert!(
                !items.iter().any(|it| it.path.contains("/Follower/Moji/MaxStatus")),
                "у Follower нет /max"
            );
        } else {
            let max = find(&format!("/{name}/Moji/MaxStatus"));
            assert!(
                (max.rect.x - (m.x + 132.0)).abs() < 0.01,
                "{name} max x: {:?}",
                max.rect
            );
            assert!((max.rect.y - m.y).abs() < 0.01, "{name} max y: {:?}", max.rect);
            assert!((max.rect.w - 96.0).abs() < 0.01 && (max.rect.h - 16.0).abs() < 0.01);
            assert!(matches!(&max.kind, Kind::Text { text, .. } if text == &format!("/{}", 2 + i)));
        }

        if i == 0 {
            assert!(
                !items
                    .iter()
                    .any(|it| it.path.contains("/Follower/graph") && it.path.ends_with("/graph")),
                "у Follower графика нет"
            );
        } else {
            let g = items
                .iter()
                .find(|it| it.path.ends_with(&format!("/{name}/graph")))
                .expect("graphBg");
            assert!((g.rect.x - (m.x + 228.0)).abs() < 0.01, "{name} graph x: {:?}", g.rect);
            assert!(
                (g.rect.y - (row(i).y + 4.0)).abs() < 0.01,
                "{name} graph y: {:?}",
                g.rect
            );
            assert!(
                (g.rect.w - (slide.w - 232.0)).abs() < 0.01,
                "{name} graph width: {:?}",
                g.rect
            );
            assert!(
                (g.rect.h - (row_h - 8.0)).abs() < 0.01,
                "{name} graph height: {:?}",
                g.rect
            );
        }
    }
}

#[test]
fn task_manager_graph_bars_are_a_row_with_distinct_heights() {
    let p = prefabs();
    let mut h = GraphHistory::new();
    let mut g = GraphValue::new(60, 100, "L".into());
    for (i, v) in g.history.iter_mut().enumerate() {
        *v = (i as f32 + 1.0) / 30.0;
    }
    h.insert(3, g);
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    let bg = items
        .iter()
        .find(|i| i.path.ends_with("/Stress/graph"))
        .expect("graphBg");
    let bars: Vec<&Item> = (1..=30)
        .map(|n| {
            items
                .iter()
                .find(|i| i.path.ends_with(&format!("/Stress/graph/Image ({n})")))
                .unwrap_or_else(|| panic!("нет полосы {n}"))
        })
        .collect();
    let slot = bg.rect.w / 30.0;
    for (i, b) in bars.iter().enumerate() {
        assert!((b.rect.w - slot).abs() < 0.01, "ширина полосы {}: {:?}", i + 1, b.rect);
        assert!((b.rect.y - bg.rect.y).abs() < 0.01, "полоса {} растёт от низа", i + 1);
        assert!(
            (b.rect.h - bg.rect.h * (i as f32 + 1.0) / 30.0).abs() < 0.01,
            "высота полосы {}",
            i + 1
        );
        if i > 0 {
            let prev = bars[i - 1];
            assert!(
                (b.rect.x - (prev.rect.x + prev.rect.w)).abs() < 0.01,
                "полосы {} и {} идут в ряд",
                i,
                i + 1
            );
        }
    }
    assert!(bars[0].rect.h < bars[29].rect.h, "высоты разные");
    assert!(
        (bars[29].rect.x + bars[29].rect.w - (bg.rect.x + bg.rect.w)).abs() < 0.01,
        "последняя полоса у правого края"
    );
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
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );

    assert!(
        items.iter().any(|i| i.path.contains("/Follower/balloon")),
        "у Follower балун NewValue"
    );
    assert!(
        !items.iter().any(|i| i.path.contains("/Follower/graph")),
        "у Follower графика нет"
    );
    assert!(
        !items.iter().any(|i| i.path.contains("/Follower/Moji/MaxStatus")),
        "у Follower нет /max"
    );
    assert!(
        items.iter().any(|i| i.path.ends_with("/Stress/balloon")),
        "Stress: балун NewValue"
    );
    assert!(
        items.iter().any(|i| i.path.ends_with("/Stress/Moji/MaxStatus")),
        "Stress: /max"
    );

    h.get_mut(&3).unwrap().since = 2.0;
    let (items, _) = window_layout_dyn(
        &p,
        "TaskManager",
        "TM",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &|_| None,
        &Dyn {
            graph: Some(&h),
            ..Default::default()
        },
    );
    let topic = items
        .iter()
        .find(|i| i.path.ends_with("/Stress/balloon/Topic"))
        .expect("Topic");
    match &topic.kind {
        Kind::Text { text, size, align, .. } => {
            assert_eq!(text, &status_topic(3, 15).unwrap(), "TopicStress(15)");
            assert!(
                *size <= 20.0 && *size >= 6.0,
                "Topic ужимается под ширину балуна: {size}"
            );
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
    for (id, ru) in [
        ("Follower", "Подписчики"),
        ("Stress", "Напряжение"),
        ("Love", "Близость"),
        ("Yami", "Менталочка"),
    ] {
        assert_eq!(sys_text_lang(id, crate::stream::Lang::Ru).as_deref(), Some(ru), "{id}");
    }
}

#[test]
fn neta_window_shows_chips_then_start_button() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 600.0,
    };
    let chips = vec![
        NetaChip {
            alpha: "Zatudan",
            level: 1,
            genre: "ざつだんLevel１".into(),
            name: "偶像にインターネットをゆだねて".into(),
            discovered: true,
            used: false,
            clickable: true,
        },
        NetaChip {
            alpha: "Gamejikkyou",
            level: 0,
            genre: String::new(),
            name: "???".into(),
            discovered: false,
            used: false,
            clickable: false,
        },
    ];
    let (items, hits) = window_layout_ex(
        &p,
        "NetaChoose",
        "NetaChoose",
        r,
        &|_| None,
        Some(&NetaView {
            chips: chips.clone(),
            chosen: None,
            page: 0,
            pages: 2,
        }),
        None,
        None,
        None,
        None,
    );
    let texts: Vec<&str> = items
        .iter()
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&"偶像にインターネットをゆだねて"));
    assert!(texts.contains(&"???"), "неоткрытая плашка без названия");
    let acts: Vec<&str> = hits
        .iter()
        .map(|h| h.action.as_str())
        .filter(|a| !a.starts_with("win:"))
        .collect();
    assert!(acts.contains(&"chip:Zatudan"), "доступная плашка кликабельна: {acts:?}");
    assert!(!acts.iter().any(|a| *a == "chip:Gamejikkyou"), "неоткрытая — нет");
    assert!(!acts.contains(&"haishin_start"), "кнопки старта пока нет");
    assert!(
        acts.contains(&"neta:page:0") && acts.contains(&"neta:page:1"),
        "точки страниц: {acts:?}"
    );
    let (items, hits) = window_layout_ex(
        &p,
        "NetaChoose",
        "NetaChoose",
        r,
        &|_| None,
        Some(&NetaView {
            chips,
            chosen: Some(NetaChip {
                alpha: "Zatudan",
                level: 1,
                genre: "ざつだんLevel１".into(),
                name: "偶像".into(),
                discovered: true,
                used: false,
                clickable: false,
            }),
            page: 0,
            pages: 2,
        }),
        None,
        None,
        None,
        None,
    );
    assert!(hits.iter().any(|h| h.action == "haishin_start"), "{hits:?}");
    assert!(hits.iter().any(|h| h.action == "neta:reselect"));
    assert!(!hits.iter().any(|h| h.action.starts_with("chip:")));
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "偶像")));
}

#[test]
fn neta_chip_hover_exposes_status_tooltip_hit() {
    let p = prefabs();
    let r = Rect {
        x: 302.0,
        y: 20.0,
        w: 1200.0,
        h: 680.0,
    };
    let chips = vec![
        NetaChip {
            alpha: "Zatudan",
            level: 1,
            genre: "g".into(),
            name: "n".into(),
            discovered: true,
            used: false,
            clickable: true,
        },
        NetaChip {
            alpha: "Gamejikkyou",
            level: 0,
            genre: String::new(),
            name: "???".into(),
            discovered: false,
            used: false,
            clickable: false,
        },
    ];
    let (_items, hits) = window_layout_ex(
        &p,
        "NetaChoose",
        "NetaChoose",
        r,
        &|_| None,
        Some(&NetaView {
            chips,
            chosen: None,
            page: 0,
            pages: 2,
        }),
        None,
        None,
        None,
        None,
    );
    let hover = hits
        .iter()
        .position(|h| h.action == "chipstatus:Zatudan:1")
        .expect("подсказка открытой плашки");
    let click = hits
        .iter()
        .position(|h| h.action == "chip:Zatudan")
        .expect("клик по плашке");
    assert!(
        hits[hover].rect.w > 0.0 && hits[hover].rect.h > 0.0,
        "{:?}",
        hits[hover].rect
    );

    assert!(click > hover);
    assert!(
        !hits.iter().any(|h| h.action.starts_with("chipstatus:Gamejikkyou")),
        "неоткрытая — только текстовая подсказка"
    );
}

#[test]
fn chip_get_cover_shows_card_and_next_button() {
    let roots = main_scene();
    let chip = crate::neta::discovered_chip("Imbouron", 1).expect("плашка есть в данных");
    let (items, hits) = chip_get_layout(&roots, &chip, 0.5);
    let text = |suffix: &str| {
        items
            .iter()
            .find(|i| i.path.ends_with(suffix))
            .and_then(|i| match &i.kind {
                Kind::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
    };
    assert_eq!(text("/WindowBase/Header/Title"), sys_text("neta_get").as_deref());
    assert_eq!(
        text("/WindowBase/Nakami/Text (TMP)"),
        sys_text("System_NetaGet").as_deref()
    );
    assert_eq!(
        text("/WindowBase/Nakami/BaseButton/ButtonText"),
        sys_text("Dialog_OK").as_deref()
    );
    assert_eq!(text("/WindowBase/Nakami/ChipAlpha/Genre"), Some(chip.genre.as_str()));
    assert_eq!(text("/WindowBase/Nakami/ChipAlpha/Name"), Some(chip.name.as_str()));
    assert!(items.iter().any(|i| i.path.ends_with("/ChipAlpha/ChipAlpha")
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "netachip_001_0.png")));
    assert!(hits.iter().any(|h| h.action == "chipget:next"), "кнопка Next: {hits:?}");

    let root = items
        .iter()
        .find(|i| i.path == "/ChipGetCover")
        .expect("фон-затемнение");
    assert!((root.alpha - 0.5).abs() < 1e-6);
    assert!(items.iter().all(|i| i.alpha <= 0.5 + 1e-6), "дети не ярче корня");
    assert!(
        !hits.iter().any(|h| h.action.starts_with("win:")),
        "у карточки нет кнопок рамки"
    );
}

#[test]
fn compact_and_nointeractive_frames_drop_extra_buttons() {
    let p = prefabs();
    assert!(
        !p.window_base_compact.is_empty(),
        "data/prefabs.json: window_base_compact"
    );
    assert!(
        !p.window_base_nointeractive.is_empty(),
        "data/prefabs.json: window_base_nointeractive"
    );
    assert_eq!(p.window_base_compact[0].name, "WindowBase_Compact");
    assert_eq!(p.window_base_nointeractive[0].name, "WindowBase_NoInteractive");
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 700.0,
        h: 400.0,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Asobu",
        "Досуг",
        r,
        &|_| None,
        &Dyn {
            win_kind: Some(crate::windows::WinKind::Compact),
            ..Default::default()
        },
    );
    assert!(
        items.iter().any(|i| i.path.starts_with("/WindowBase_Compact/")),
        "рамка WindowBase_Compact"
    );
    assert!(items.iter().any(|i| i.path.ends_with("/Button_Close")));
    assert!(
        !items.iter().any(|i| i.path.ends_with("/Button_Minimize")),
        "у Window_Compact нет minimize"
    );
    assert!(
        !items.iter().any(|i| i.path.ends_with("/Button_Maximize")),
        "у Window_Compact нет maximize"
    );
    assert!(hits.iter().any(|h| h.action == "win:close"), "крестик работает");
    assert!(
        !hits.iter().any(|h| h.action == "win:grab"),
        "компактное окно не таскается"
    );
    let (items, hits) = window_layout_dyn(
        &p,
        "PillPuron_Horror",
        "P",
        r,
        &|_| None,
        &Dyn {
            win_kind: Some(crate::windows::WinKind::NoInteractive),
            ..Default::default()
        },
    );
    assert!(
        items.iter().any(|i| i.path.starts_with("/WindowBase_NoInteractive/")),
        "рамка WindowBase_NoInteractive"
    );
    assert!(
        !hits.iter().any(|h| h.action.starts_with("win:")),
        "кнопки нарисованы, но обработчиков нет: {hits:?}"
    );
}

#[test]
fn neta_chips_fill_two_columns_top_down() {
    let p = prefabs();
    let chips: Vec<NetaChip> = (0..10)
        .map(|i| NetaChip {
            alpha: crate::neta::ALPHAS[i],
            level: 0,
            genre: String::new(),
            name: "???".into(),
            discovered: false,
            used: false,
            clickable: false,
        })
        .collect();
    let (items, _) = window_layout_ex(
        &p,
        "NetaChoose",
        "NetaChoose",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 1000.0,
            h: 600.0,
        },
        &|_| None,
        Some(&NetaView {
            chips,
            chosen: None,
            page: 0,
            pages: 2,
        }),
        None,
        None,
        None,
        None,
    );
    let names: Vec<Rect> = items
        .iter()
        .filter(|i| i.path.ends_with("/Name"))
        .map(|i| i.rect)
        .collect();
    assert_eq!(names.len(), 10, "десять плашек: {names:?}");
    assert!(names[0].x < names[5].x, "вторая колонка правее: {:?}", &names[..6]);
    assert!(
        (names[0].x - names[4].x).abs() < 0.5 && (names[5].x - names[9].x).abs() < 0.5,
        "две колонки"
    );
    assert!(
        names[0].y > names[1].y && names[1].y > names[2].y && names[4].y < names[0].y,
        "сверху вниз: {names:?}"
    );
}

#[test]
fn neta_choose_uses_twelve_prefab_slots_and_keeps_placeholders_off() {
    let p = prefabs();
    let chips: Vec<NetaChip> = (0..12)
        .map(|i| NetaChip {
            alpha: crate::neta::ALPHAS[i],
            level: 0,
            genre: String::new(),
            name: "???".into(),
            discovered: false,
            used: false,
            clickable: false,
        })
        .collect();
    let (items, hits) = window_layout_ex(
        &p,
        "NetaChoose",
        "NetaChoose",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 1200.0,
            h: 680.0,
        },
        &|_| None,
        Some(&NetaView {
            chips,
            chosen: None,
            page: 0,
            pages: 1,
        }),
        None,
        None,
        None,
        None,
    );
    let names: Vec<Rect> = items
        .iter()
        .filter(|i| i.path.ends_with("/Name"))
        .map(|i| i.rect)
        .collect();
    assert_eq!(names.len(), 12, "12 плашек префаба: {names:?}");
    assert!(
        !hits.iter().any(|h| h.action.starts_with("neta:page")),
        "Pager не активируется: {hits:?}"
    );
    assert!(!items.iter().any(|i| i.path.contains("/Pager")), "Pager: m_IsActive 0");
    assert!(
        (names[0].x - names[5].x).abs() < 0.5,
        "левая колонка: {:?}",
        &names[..6]
    );
    assert!(
        (names[6].x - names[11].x).abs() < 0.5,
        "правая колонка: {:?}",
        &names[6..]
    );
    assert!(names[0].x < names[6].x, "вторая колонка правее");
    let step = names[0].y - names[1].y;
    assert!(
        (step - (60.0 + 24.0) * 1.2).abs() < 0.5,
        "шаг строк 60+24 с localScale 1.2: {step}"
    );

    assert!(
        (names[0].w - 418.0).abs() < 0.5,
        "Name 418 внутри ячейки: {}",
        names[0].w
    );

    assert!(
        !items.iter().any(|i| i.path.contains("TextNeta_")),
        "TextNeta_*: m_IsActive 0"
    );
    assert!(
        !items.iter().any(|i| i.path.ends_with("/Guide")),
        "Guide: родитель m_IsActive 0"
    );
    assert!(
        !items.iter().any(|i| i.path.contains("/OnStart")),
        "OnStart — только после выбора плашки"
    );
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
    for (ty, expected) in [
        (DayIndex, "Day"),
        (MadeLoveCounter, "sxx Counter"),
        (TestAlphaLevel, "netaLevel"),
    ] {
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
        rows.push(DiffRowView {
            name: "zero".into(),
            ..Default::default()
        });
    }
    let items = status_tooltip_layout(
        &v,
        Rect {
            x: 0.0,
            y: 0.0,
            w: CANVAS_W,
            h: CANVAS_H,
        },
        false,
    );
    let style = |label: &str| {
        items.iter().find_map(|i| match &i.kind {
            Kind::Text { text, size, color, .. } if text == label => Some((*size, *color)),
            _ => None,
        })
    };
    assert_eq!(style("ABCD🌙").unwrap().0, 20.0);
    assert_eq!(style("ABCDE").unwrap().0, 40.0);
    assert!(style("↑↑↑↑").unwrap().1[2] > 0.8);
    assert!(style("↑↑").unwrap().1[2] < 0.3);
    assert!(style("zero").is_none());
}

#[test]
fn status_tooltip_draws_prefab_panel_rows_and_hides_empty() {
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        w: CANVAS_W,
        h: CANVAS_H,
    };
    let items = status_tooltip_layout(&tooltip_view(), screen, false);
    let has_text = |t: &str| {
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
    };
    let root = items
        .iter()
        .find(|i| i.path == "/StatusTooltip2D")
        .expect("корень подсказки");
    assert!(
        (root.rect.w - 600.0).abs() < 0.5 && (root.rect.h - 826.35).abs() < 0.5,
        "{:?}",
        root.rect
    );
    assert!(matches!(&root.kind, Kind::Image { sprite: Some(s), .. } if s.png == "tuuti.png"));
    let Kind::Image { color, .. } = &root.kind else {
        unreachable!()
    };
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
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_status_stress.png")),
        "иконка главного стата"
    );

    let arrow_color = |t: &str| {
        items.iter().find_map(|i| match &i.kind {
            Kind::Text { text, color, .. } if text == t => Some(*color),
            _ => None,
        })
    };
    assert!(
        arrow_color("↑↑↑↑").is_some_and(|c| c[2] > 0.8 && c[0] < 0.2),
        "синие стрелки главного стата"
    );
    assert!(
        arrow_color("↓↓").is_some_and(|c| c[0] > 0.5 && c[2] < 0.3),
        "красные стрелки счётчика"
    );

    assert!(!items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())));
}

#[test]
fn status_tooltip_slides_to_opposite_side() {
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        w: CANVAS_W,
        h: CANVAS_H,
    };
    let right = status_tooltip_layout(&tooltip_view(), screen, false);
    let left = status_tooltip_layout(&tooltip_view(), screen, true);
    let rect = |v: &[Item]| v.iter().find(|i| i.path == "/StatusTooltip2D").unwrap().rect;
    assert!(rect(&right).x > 960.0 - 300.0, "{:?}", rect(&right));
    assert!(rect(&left).x < 960.0 - 300.0, "{:?}", rect(&left));
    assert!((rect(&right).x + rect(&right).w / 2.0 - (960.0 + 406.0)).abs() < 0.5);
    assert!((rect(&left).x + rect(&left).w / 2.0 - (960.0 - 406.0)).abs() < 0.5);

    let empty = StatusTooltipView::default();
    let items = status_tooltip_layout(&empty, screen, false);
    assert!(items
        .iter()
        .all(|i| !matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())));
    assert!(!items.iter().any(|i| i.path.contains("/TimeArrows")
        || i.path.ends_with("/Before")
        || i.path.ends_with("/After")
        || i.path.ends_with("/TimePass")));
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
            StreamComment {
                id: 7,
                text: "かわいい".into(),
                clickable: true,
                pickable: false,
                bg: None,
                height: 30.0,
                deleted: false,
            },
            StreamComment {
                id: 8,
                text: "草".into(),
                clickable: false,
                pickable: false,
                bg: None,
                height: 30.0,
                deleted: false,
            },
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let (_, hits) = window_layout_ex(
        &prefabs(),
        "Broadcast",
        "B",
        r,
        &|_| None,
        None,
        Some(&v),
        None,
        None,
        None,
    );
    assert!(!hits
        .iter()
        .any(|h| matches!(h.action.as_str(), "live:speed" | "live:skip")));
}

#[test]
fn stream_window_shows_comments_and_subtitle() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let v = stream_view();
    let ame_items = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None).0;
    assert!(
        ame_items.iter().any(|i| i.path.ends_with("/tenArea/ame")
            && matches!(
                &i.kind,
                Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_ame_idle_normal_000_0.png")
            )),
        "Аме рисуется в tenArea"
    );
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let at = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap_or_else(|| panic!("{t}"))
            .rect
    };

    assert!(
        (at("かわいい").y - at("草").y - 30.0).abs() < 0.5,
        "строки комментариев идут сверху вниз по высоте плашки: {:?} {:?}",
        at("かわいい"),
        at("草")
    );
    at("こんにちは");
    at("5人が視聴中");
    assert!(
        !items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "顔がいい")),
        "плейсхолдеры скрыты"
    );
    assert_eq!(hits.iter().filter(|h| h.action.starts_with("comment:")).count(), 1);
    assert!(hits.iter().any(|h| h.action == "live:speed"), "{hits:?}");
    assert!(hits.iter().any(|h| h.action == "live:skip"), "{hits:?}");

    let fill = items
        .iter()
        .find(|i| i.path.ends_with("/Slider/Fill Area/Fill"))
        .expect("Fill");
    assert!((fill.rect.w - 318.0).abs() < 0.5, "{:?}", fill.rect);
}

#[test]
fn stream_comments_use_source_heights_and_show_tail() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };

    let comments: Vec<StreamComment> = (0..20)
        .map(|i| StreamComment {
            id: i,
            text: format!("коммент {i}"),
            clickable: true,
            pickable: false,
            bg: None,
            height: 30.0,
            deleted: false,
        })
        .collect();
    let mut v = stream_view();
    v.comments = comments;
    let (items, _hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let texts: Vec<&str> = items
        .iter()
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&"коммент 19"), "последний комментарий виден");
    assert!(
        !texts.contains(&"коммент 0"),
        "старые за пределами Viewport не рисуются"
    );

    let mut v2 = stream_view();
    v2.comments = vec![StreamComment {
        id: 1,
        text: "SUPER".into(),
        clickable: false,
        pickable: false,
        bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]),
        height: 10.0,
        deleted: false,
    }];
    let (items2, hits2) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v2), None, None, None);
    assert!(items2
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "SUPER")));
    assert!(
        !hits2.iter().any(|h| h.action.starts_with("comment:")),
        "цветной суперчат не кликабелен"
    );

    let bar = items2
        .iter()
        .find(|i| matches!(&i.kind, Kind::Image { color, .. } if (color[0] - 161.0 / 255.0).abs() < 1e-6))
        .expect("цветная плашка суперчата");
    assert!(
        matches!(&bar.kind, Kind::Image { sprite: Some(s), .. } if s.png == "__solid"),
        "фон суперчата — заливка"
    );
    assert!((bar.rect.h - 10.0).abs() < 0.1);

    let mut v3 = stream_view();
    v3.comments = vec![StreamComment {
        id: 2,
        text: "с ответом".into(),
        clickable: true,
        pickable: true,
        bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]),
        height: 10.0,
        deleted: false,
    }];
    v3.hover = Some(2);
    let items3 = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v3), None, None, None).0;
    assert!(
        items3.iter().any(|i| matches!(
            &i.kind,
            Kind::Image { sprite: Some(s), color, .. } if s.png == "__solid" && (color[0] - 250.0 / 255.0).abs() < 1e-6
        )),
        "жёлтая подсветка hirou"
    );
    assert_eq!(live::slot_height("", true), 10.0);
    assert_eq!(live::slot_height("abc", false), 30.0);
}

#[test]
fn stream_comments_are_bottom_aligned_and_drop_old_slots() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let comments: Vec<StreamComment> = (0..20)
        .map(|i| StreamComment {
            id: i,
            text: format!("коммент {i}"),
            clickable: true,
            pickable: false,
            bg: None,
            height: 30.0,
            deleted: false,
        })
        .collect();
    let mut v = stream_view();
    v.comments = comments;
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let view = items
        .iter()
        .find(|i| i.path.ends_with("/Scroll View/Viewport"))
        .expect("Viewport")
        .rect;

    let mut seen: Vec<(u32, Rect)> = hits
        .iter()
        .filter_map(|h| {
            h.action
                .strip_prefix("comment:")
                .and_then(|i| i.parse().ok())
                .map(|id| (id, h.rect))
        })
        .collect();
    seen.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(seen.first().map(|x| x.0), Some(6), "видны комментарии 6..19: {seen:?}");
    assert_eq!(seen.last().map(|x| x.0), Some(19));
    for (id, rect) in &seen {
        assert!(
            rect.y >= view.y - 0.01 && rect.y + rect.h <= view.y + view.h + 0.01,
            "комментарий {id} вне Viewport: {rect:?} vs {view:?}"
        );
    }
    let newest = seen.last().unwrap().1;
    assert!(
        (newest.y - view.y).abs() < 0.01,
        "новый комментарий прижат к низу: {newest:?} vs {view:?}"
    );

    assert!(((seen[seen.len() - 1].1.y - seen[seen.len() - 2].1.y).abs() - 30.0).abs() < 0.01);
}

#[test]
fn stream_comment_scroll_reveals_older_and_keeps_hits_inside_viewport() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let comments: Vec<StreamComment> = (0..20)
        .map(|i| StreamComment {
            id: i,
            text: format!("коммент {i}"),
            clickable: true,
            pickable: false,
            bg: None,
            height: 30.0,
            deleted: false,
        })
        .collect();
    let limit = stream_scroll_limit(&comments);
    assert!((limit - 160.0).abs() < 0.01, "20*30 - 440 = 160: {limit}");
    let mut v = stream_view();
    v.comments = comments.clone();
    let (_, rest) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let newest_at_rest = rest
        .iter()
        .find(|h| h.action == "comment:19")
        .expect("новый виден")
        .rect;
    v.scroll = 90.0;
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let view = items
        .iter()
        .find(|i| i.path.ends_with("/Scroll View/Viewport"))
        .expect("Viewport")
        .rect;
    let ids: Vec<u32> = hits
        .iter()
        .filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok()))
        .collect();
    assert!(
        !ids.contains(&19),
        "последний комментарий ушёл под нижний край: {ids:?}"
    );
    assert!(
        !ids.contains(&0) || ids.contains(&1),
        "старые дорисовываются по мере прокрутки: {ids:?}"
    );
    for h in hits.iter().filter(|h| h.action.starts_with("comment:")) {
        assert!(
            h.rect.y >= view.y - 0.01 && h.rect.y + h.rect.h <= view.y + view.h + 0.01,
            "{} вне Viewport: {:?} vs {view:?}",
            h.action,
            h.rect
        );
    }

    let moved = hits.iter().find(|h| h.action == "comment:15").expect("15 в кадре").rect;
    let before = rest.iter().find(|h| h.action == "comment:15").unwrap().rect;
    assert!(
        (before.y - moved.y - 90.0).abs() < 0.01,
        "сдвиг ленты: {before:?} → {moved:?}"
    );
    let _ = (newest_at_rest, items);

    v.scroll = limit;
    let (_, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(
        hits.iter().any(|h| h.action == "comment:0"),
        "наверху истории первый комментарий"
    );
    assert!(hits.iter().any(|h| h.action == "comment:13"), "новые ещё в кадре");
}

#[test]
fn stream_background_and_chair_follow_live_bg_view() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    v.bg = Some("bg_stream_shield_silver.png");
    v.no_chair = false;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);

    assert!(items.iter().any(|i| i.path.ends_with("/eizo/tenBg")
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bg_stream_shield_silver.png")));

    assert!(!items.iter().any(|i| i.path.ends_with("/eizo/nochair")));
    v.no_chair = true;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(items.iter().any(|i| i.path.ends_with("/eizo/nochair")
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bg_stream_no_chair.png")));
}

#[test]
fn stream_multiline_comment_lines_do_not_overlap() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    let text = "какая миленькая! СИМПОТЯЖКА";
    let lines = crate::ui::wrap_px(&live::display_text(text), 296.0, 24.0);
    assert!(lines.len() >= 2, "тест должен быть многострочным: {lines:?}");

    let height = live::slot_height(text, false);
    assert!(
        (height - 30.0 * lines.len() as f32).abs() < 0.01,
        "{height} vs {} строк",
        lines.len()
    );
    v.comments = vec![StreamComment {
        id: 1,
        text: text.into(),
        clickable: true,
        pickable: false,
        bg: None,
        height,
        deleted: false,
    }];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let slot = items
        .iter()
        .find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)"))
        .unwrap()
        .rect;
    let (trect, size, align) = items
        .iter()
        .find_map(|i| match &i.kind {
            Kind::Text { size, align, .. } if i.path.ends_with("/CommentParent/HaishinComment (1)/Text") => {
                Some((i.rect, *size, *align))
            }
            _ => None,
        })
        .expect("текст комментария");

    let row = (align & 15) / 3;
    assert_eq!(row, 0, "многострочный текст прижат к верху слота");
    assert!(
        trect.h >= lines.len() as f32 * size * 1.25 - 0.01,
        "рект текста покрывает все строки: {trect:?}, {} строк",
        lines.len()
    );
    assert!(
        (trect.y - slot.y).abs() < 0.01 && (trect.h - slot.h).abs() < 0.01,
        "рект текста = слот: {trect:?} {slot:?}"
    );

    let lh = size * 1.25;
    let block_top = crate::ui::text_block_top(trect.y, trect.h, lh, lines.len(), row);
    let mut prev_bottom = f32::MIN;
    for i in 0..lines.len() {
        let baseline = block_top + size + i as f32 * lh - size * 0.2;
        let cell_top = baseline - size;
        assert!(
            cell_top >= prev_bottom - 0.01,
            "строка {i} наезжает на предыдущую: {cell_top} < {prev_bottom}"
        );
        prev_bottom = baseline;
        assert!(
            baseline <= slot.y + slot.h + 0.01,
            "строка {i} вылезает из слота: {baseline} > {}",
            slot.y + slot.h
        );
    }
    assert!(
        block_top >= slot.y - 0.01,
        "блок строк не уезжает выше слота: {block_top} < {}",
        slot.y
    );
}

#[test]
fn stream_comment_text_rect_stays_inside_slot() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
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
    let slot = items
        .iter()
        .find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)"))
        .unwrap()
        .rect;
    let text = items
        .iter()
        .find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)/Text"))
        .unwrap()
        .rect;
    assert!(
        (text.y - slot.y).abs() < 0.01,
        "текст начинается от верха слота: {text:?} {slot:?}"
    );
    assert!(
        text.y >= slot.y - 0.01 && text.y + text.h <= slot.y + slot.h + 0.01,
        "текст внутри слота: {text:?} {slot:?}"
    );
}

#[test]
fn stream_comment_icon_is_fixed_from_prefab() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    v.comments = vec![StreamComment {
        id: 1,
        text: "草".into(),
        clickable: true,
        pickable: false,
        bg: None,
        height: 30.0,
        deleted: false,
    }];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);

    let icons: Vec<&Item> = items
        .iter()
        .filter(|i| i.path.contains("/CommentParent/") && i.path.ends_with("/Icon"))
        .collect();
    assert_eq!(icons.len(), 1, "значок только у видимого слота");
    let icon = icons[0];
    assert!(matches!(&icon.kind, Kind::Image { sprite: Some(s), .. } if s.png == "CommentIcon_0.png"));
    assert_eq!((icon.rect.w, icon.rect.h), (16.0, 16.0));
    let slot_left = items
        .iter()
        .find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)"))
        .expect("слот")
        .rect
        .x;
    assert!(
        (icon.rect.x - (slot_left + 10.0)).abs() < 0.01,
        "Icon в 10 px от левого края: {:?}",
        icon.rect
    );
}

#[test]
fn stream_comment_click_and_hover_match_livecomment() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    v.comments = vec![
        StreamComment {
            id: 1,
            text: "обычный".into(),
            clickable: true,
            pickable: false,
            bg: None,
            height: 30.0,
            deleted: false,
        },
        StreamComment {
            id: 2,
            text: "с ответом".into(),
            clickable: true,
            pickable: true,
            bg: None,
            height: 30.0,
            deleted: false,
        },
        StreamComment {
            id: 3,
            text: "SUPER".into(),
            clickable: false,
            pickable: false,
            bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]),
            height: 10.0,
            deleted: false,
        },
    ];
    v.hover = Some(2);
    let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let acts: Vec<&str> = hits
        .iter()
        .filter(|h| h.action.starts_with("comment:"))
        .map(|h| h.action.as_str())
        .collect();
    assert!(
        acts.contains(&"comment:1") && acts.contains(&"comment:2"),
        "клики hirou/sakujo: {acts:?}"
    );
    assert!(!acts.contains(&"comment:3"), "цветной суперчат не кликабелен");

    let pick = items
        .iter()
        .find(|i| i.path.ends_with("/CommentParent/HaishinComment (2)"))
        .expect("слот 2");
    assert!(
        matches!(&pick.kind, Kind::Image { color, .. } if (color[0] - 250.0 / 255.0).abs() < 0.01 && color[3] == 1.0),
        "{:?}",
        pick.kind
    );

    assert!(!items.iter().any(|i| i.path.ends_with("/Alert")));
    v.hover = Some(1);
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(
        items
            .iter()
            .any(|i| i.path.ends_with("/CommentParent/HaishinComment (1)/Alert")),
        "значок удаления у обычного комментария"
    );

    let sup = items
        .iter()
        .find(|i| i.path.ends_with("/CommentParent/HaishinComment (3)"))
        .expect("слот 3");
    assert!(
        matches!(&sup.kind, Kind::Image { color, .. } if (color[0] - 161.0 / 255.0).abs() < 0.01),
        "{:?}",
        sup.kind
    );
}

#[test]
fn broadcast_scroll_background_tracks_reading_state() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    for (disabled, reading) in [(false, false), (true, false), (false, true)] {
        let mut v = stream_view();
        v.uncontrollable = disabled;
        v.start_read = reading;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let panel = items.iter().find(|i| i.path.ends_with("/Body/Scroll View")).unwrap();
        assert_eq!(panel.sprite().unwrap().png, "__solid");
        assert!(matches!(
            panel.kind,
            Kind::Image { color, .. } if color == crate::live::read_panel_background(disabled, reading)
        ));
    }
}

#[test]
fn stream_read_panel_shows_two_picked_comments() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    v.read_comments = vec![
        StreamComment {
            id: 5,
            text: "первый".into(),
            clickable: false,
            pickable: false,
            bg: None,
            height: 30.0,
            deleted: false,
        },
        StreamComment {
            id: 6,
            text: "второй".into(),
            clickable: false,
            pickable: false,
            bg: None,
            height: 30.0,
            deleted: false,
        },
    ];
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let panel = items
        .iter()
        .find(|i| i.path.ends_with("/YomucommentParent"))
        .expect("панель よむコメント")
        .rect;
    let a = items
        .iter()
        .find(|i| i.path == "stream/yomu/0/text")
        .expect("первый подобранный");
    let b = items
        .iter()
        .find(|i| i.path == "stream/yomu/1/text")
        .expect("второй подобранный");
    assert!(matches!(&a.kind, Kind::Text { text, .. } if text == "первый"));
    assert!(matches!(&b.kind, Kind::Text { text, .. } if text == "второй"));
    assert!((b.rect.x - a.rect.x - 380.0).abs() < 0.01, "вторая ячейка через 20 px");
    assert!(a.rect.y >= panel.y && b.rect.y + b.rect.h <= panel.y + panel.h);
    assert!(items.iter().any(|i| i.path == "stream/yomu/0/icon"
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "CommentIcon_0.png")));

    v.read_comments.push(StreamComment {
        id: 7,
        text: "третий".into(),
        clickable: false,
        pickable: false,
        bg: None,
        height: 30.0,
        deleted: false,
    });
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
    assert!(
        !items.iter().any(|i| i.path.ends_with("/YomucommentParent")),
        "панель скрыта"
    );
    assert!(!items.iter().any(|i| i.path.starts_with("stream/yomu/")));
}

#[test]
fn stream_speed_label_and_end_card_follow_live() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    v.speed = 1;
    v.paused = false;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("HaishinSpeed_2").unwrap())),
        "подпись скорости 2"
    );
    v.paused = true;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(
        items.iter().any(
            |i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("System_ChoosingComment").unwrap())
        ),
        "при наведении — «выбираю комментарий»"
    );
    v.paused = false;
    v.end_card = true;
    v.ame_frame = None;
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    assert!(
        items.iter().any(|i| i.path.ends_with("/EndCard")
            && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_cho_end.png"))),
        "заставка конца стрима"
    );
    assert!(
        !items.iter().any(|i| i.path.ends_with("/tenArea/ame")),
        "Аме скрыта за заставкой"
    );
}

#[test]
fn stream_anti_balloon_uses_script_text() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    let layout =
        |v: &StreamView| window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(v), None, None, None).0;
    assert!(!layout(&v).iter().any(|i| i.path.contains("/eizo/anti")));
    v.anti = Some("Test anti-comment".into());
    let items = layout(&v);
    let balloon = items.iter().find(|i| i.path.ends_with("/eizo/anti")).unwrap();
    let label = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Test anti-comment"))
        .unwrap();
    assert!(label.rect.x >= balloon.rect.x && label.rect.x + label.rect.w <= balloon.rect.x + balloon.rect.w);
}

#[test]
fn stream_jimaku_is_typed_by_chars() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    set_jimaku(&mut v, "こんにちは", 2);
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let texts: Vec<&str> = items
        .iter()
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&"こん"), "показаны первые два символа: {texts:?}");
    assert!(!texts.contains(&"こんにちは"));

    let plate = items
        .iter()
        .find(|i| i.path.ends_with("/eizo/jimaku"))
        .expect("плашка")
        .rect;
    assert!(plate.w > 20.0 && plate.h > 20.0);
}

#[test]
fn stream_jimaku_russian_reference_crop() {
    let p = prefabs();
    let mut v = stream_view();
    set_jimaku(&mut v, "Всем привет с небес!", 100);
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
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
    assert!(matches!(
        plate.kind,
        Kind::Image {
            color: [0.3019608, 0.13725491, 0.8117647, 0.8],
            ..
        }
    ));
    assert!(matches!(
        text.kind,
        Kind::Text {
            color: [1.0, 1.0, 1.0, 1.0],
            ..
        }
    ));
    assert!((x(text.rect.x + text.rect.w / 2.0) - 368.0).abs() < 1.0);
    assert!((y(text.rect.y + text.rect.h / 2.0) - 133.0).abs() < 1.0);
    let track = item("/Slider/Background").rect;
    assert!((y(track.y + track.h / 2.0) - 179.0).abs() < 2.0);
}

#[test]
fn stream_jimaku_plate_is_sized_and_placed_by_content() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let mut v = stream_view();
    set_jimaku(&mut v, "короткая\nстрока подлиннее", 1000);
    let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
    let plate = items
        .iter()
        .find(|i| i.path.ends_with("/eizo/jimaku"))
        .expect("плашка")
        .rect;
    let text = items
        .iter()
        .find(|i| i.path.ends_with("/eizo/jimaku/Text (TMP)"))
        .expect("текст")
        .rect;
    let eizo = items
        .iter()
        .find(|i| i.path.ends_with("/eizo/tenBg"))
        .expect("eizo")
        .rect;

    let eizo_bottom = eizo.y;
    let widest = crate::ui::text_width("строка подлиннее", 24.0).max(crate::ui::text_width("короткая", 24.0));
    assert!(
        (plate.w - (widest + 60.0).max(460.0)).abs() < 0.5,
        "ширина = max(460, строки+60): {plate:?} widest={widest}"
    );
    assert!(
        (plate.h - (2.0 * 30.0 + 20.0)).abs() < 0.5,
        "высота = строки*30+20: {plate:?}"
    );

    assert!(
        (plate.y + plate.h / 2.0 - (eizo_bottom + 93.0)).abs() < 0.5,
        "2 строки: центр на 93 от низа eizo: {plate:?} {eizo:?}"
    );
    assert!(
        plate.y >= eizo_bottom && plate.y + plate.h <= eizo_bottom + eizo.h / 2.0,
        "плашка в нижней половине кадра: {plate:?} {eizo:?}"
    );
    assert!(
        (plate.x + plate.w / 2.0 - (eizo.x + eizo.w / 2.0)).abs() < 0.5,
        "плашка по центру eizo"
    );
    assert!(
        text.x >= plate.x + 30.0 - 0.01 && text.x + text.w <= plate.x + plate.w - 30.0 + 0.01,
        "текст внутри по X: {text:?} {plate:?}"
    );
    assert!(
        text.y >= plate.y && text.y + text.h <= plate.y + plate.h,
        "текст внутри по Y: {text:?} {plate:?}"
    );

    let fill_i = items
        .iter()
        .position(|i| i.path.ends_with("/Slider/Fill Area/Fill"))
        .expect("fill");
    let jim_i = items
        .iter()
        .position(|i| i.path.ends_with("/eizo/jimaku"))
        .expect("jimaku");
    assert!(jim_i > fill_i, "субтитр рисуется поверх слайдера");
    let fill = items[fill_i].rect;
    assert!(
        fill.y >= eizo.y && fill.y + fill.h <= eizo.y + eizo.h * 0.25,
        "слайдер в нижней части eizo: {fill:?} {eizo:?}"
    );
    assert!(plate.y > fill.y + fill.h, "плашка над дорожкой: {fill:?} {plate:?}");
}

#[test]
fn stream_jimaku_long_line_wraps_inside_eizo() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };
    let long = "Я ваша кавайная ангел-гяру... Или по-простому Ан-гяр! Самая милая на свете девушка и настоящий ангел.";
    for text in [
        long.to_string(),
        "I am your cute angel-gyaru... Or simply An-gyar! The cutest girl in the world and a real angel.".to_string(),
    ] {
        let mut v = stream_view();
        set_jimaku(&mut v, &text, 9999);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let plate = items
            .iter()
            .find(|i| i.path.ends_with("/eizo/jimaku"))
            .expect("плашка")
            .rect;
        let text_item = items
            .iter()
            .find(|i| i.path.ends_with("/eizo/jimaku/Text (TMP)"))
            .expect("текст");
        let eizo = items
            .iter()
            .find(|i| i.path.ends_with("/eizo/tenBg"))
            .expect("eizo")
            .rect;
        assert!(plate.w <= JIMAKU_TEXT_W + 60.0 + 0.5, "плашка не шире eizo: {plate:?}");
        assert!(
            plate.x >= eizo.x - 0.01 && plate.x + plate.w <= eizo.x + eizo.w + 0.01,
            "плашка внутри eizo: {plate:?} {eizo:?}"
        );
        assert!(
            (plate.x + plate.w / 2.0 - (eizo.x + eizo.w / 2.0)).abs() < 0.5,
            "центр плашки = центр eizo"
        );
        let shown = match &text_item.kind {
            Kind::Text { text, .. } => text.clone(),
            _ => panic!(),
        };
        assert!(shown.contains('\n'), "длинная строка переносится по словам: {shown:?}");
        for line in shown.split('\n') {
            let lw = m(line, 24.0);
            assert!(lw <= plate.w - 60.0 + 0.01, "строка шире плашки: {line:?} {plate:?}");

            let lx = text_item.rect.x + (text_item.rect.w - lw) / 2.0;
            assert!(
                lx >= plate.x + 30.0 - 0.01,
                "строка левее плашки: {line:?} lx={lx} plate={plate:?}"
            );
        }
        assert!(
            text_item.rect.x >= plate.x + 30.0 - 0.01
                && text_item.rect.x + text_item.rect.w <= plate.x + plate.w - 30.0 + 0.01
        );
    }
}

#[test]
fn stream_jimaku_y_follows_line_count() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };

    for (lines, y) in [
        (1usize, 78.0f32),
        (3, 108.0),
        (4, 123.0),
        (5, 138.0),
        (6, 153.0),
        (7, 168.0),
    ] {
        let text = (0..lines).map(|i| format!("строка {i}")).collect::<Vec<_>>().join("\n");
        let mut v = stream_view();
        set_jimaku(&mut v, &text, 9999);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).unwrap().rect;
        let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).unwrap().rect;
        let eizo_bottom = eizo.y;
        assert!(
            (plate.y + plate.h / 2.0 - (eizo_bottom + y)).abs() < 0.5,
            "{lines} строк: {plate:?} {eizo:?}"
        );
        assert!(
            (plate.h - (lines as f32 * 30.0 + 20.0)).abs() < 0.5,
            "{lines} строк: {plate:?}"
        );
        assert!(
            plate.y >= eizo_bottom - 0.01 && plate.y + plate.h <= eizo_bottom + eizo.h,
            "{lines} строк выходит за кадр: {plate:?} {eizo:?}"
        );
    }
    let lines = wrap_measure("одна\nдве\nтри", JIMAKU_TEXT_W, 24.0, &m);
    let pl = jimaku_plate_from(&lines, &m);
    assert_eq!(pl.y, 55.0);
    assert_eq!(pl.h, 3.0 * 30.0 + 20.0);
}

mod desktop_apps;
