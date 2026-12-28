use super::*;
use crate::stream::Lang;

#[test]
fn poketter_localizes_live_reply_labels_only() {
    crate::settings::select_lang(Lang::Ru);
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 806.0,
        h: 100000.0,
    };
    let reply = crate::poketter::ReplyView {
        user: "fan".into(),
        text: "reply".into(),
        ..Default::default()
    };
    let tweet = PokeTweet {
        text: "post".into(),
        replies: vec![reply],
        ..Default::default()
    };
    let view = PokeView {
        tweets: vec![tweet],
        ..Default::default()
    };
    let labels = |app, poke| {
        let (items, _) = window_layout_ex(&p, app, "", r, &|_| None, None, None, None, poke, None);
        items
            .into_iter()
            .filter_map(|i| match i.kind {
                Kind::Text { text, .. } if i.path == "poke/reply_user" => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(labels("Poketter", Some(&view)), ["от fan"]);
    for bare in [false, true] {
        let data = PokeData {
            tweets: vec![PokeTweet {
                bare,
                user: "fan".into(),
                ..view.tweets[0].clone()
            }],
            day: 0,
            cell: p.extra["TweetPrefab2D"][0].clone(),
            scroll: 0.0,
            extra: usize::MAX,
            clip_bottom: 0.0,
            anims: vec![],
            loading: None,
            loading_bottom: false,
            measure: None,
        };
        let (mut items, mut hits) = (vec![], vec![]);
        poke_items(&data, r, None, "from", &mut items, &mut hits);
        let names: Vec<_> = items
            .iter()
            .filter_map(|i| match &i.kind {
                Kind::Text { text, .. } if i.path == "poke/reply_user" => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["from fan"]);
    }
}

#[test]
fn login_button_sprite_tracks_password_validity() {
    let p = prefabs();
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 660.0,
        h: 493.0,
    };
    let password = sys_text("Password").unwrap();
    for (text, disabled) in [("", true), (password.as_str(), false), ("wrong", true)] {
        let login = LoginView {
            text: text.into(),
            caret: false,
        };
        let (items, _) = window_layout_dyn(
            &p,
            "Login",
            "",
            rect,
            &|_| None,
            &Dyn {
                login: Some(&login),
                ..Default::default()
            },
        );
        let button = items.iter().find(|i| i.path.ends_with("/ActionButton")).unwrap();
        assert_eq!(button.sprite().unwrap().png == "BaseButtonDisabled_0.png", disabled);
    }
}

#[test]
fn picture_folders_match_prefab_grid_and_label_anchor() {
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 384.0,
        h: 320.0,
    };
    let mut view = PicView {
        folders: vec![
            ("A".into(), false),
            ("1".into(), true),
            ("B".into(), false),
            ("C".into(), false),
            ("D".into(), false),
        ],
        ..Default::default()
    };
    for scroll in [0.0, 999.0, 0.0] {
        view.scroll = scroll;
        let (mut items, mut hits) = (vec![], vec![]);
        pic_items(&view, area, &mut items, &mut hits);
        let icons: Vec<_> = items.iter().filter(|i| i.path == "pic/icon").collect();
        assert!(!hits.iter().any(|h| h.action == "pic:folder:1"));
        if scroll > 0.0 {
            assert_eq!(hits.last().unwrap().action, "pic:folder:4");
            assert_eq!(icons.last().unwrap().rect.y, 84.0);
            continue;
        }
        assert_eq!(icons.len(), 5);
        let partial = hits.iter().find(|h| h.action == "pic:folder:4").unwrap().rect;
        assert_eq!((partial.y, partial.h), (20.0, 8.0));
        let r = hits[0].rect;
        assert_eq!((r.x, r.y, r.w, r.h), (74.0, 212.0, 64.0, 64.0));
        assert_eq!((icons[1].rect.x, icons[2].rect.y), (266.0, 88.0));
        let label = items.iter().find(|i| i.path == "pic/title").unwrap();
        assert_eq!((label.rect.x, label.rect.w, label.rect.h), (6.0, 200.0, 50.0));
        assert!((label.rect.y - 164.29).abs() < 0.001);
        assert!(matches!(
            label.kind,
            Kind::Text {
                size: 20.0,
                align: 1,
                ..
            }
        ));
    }
}

#[test]
fn load_days_match_data_prefab_icon_and_filename() {
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 400.0,
        h: 120.0,
    };
    let (mut items, mut hits) = (vec![], vec![]);
    load_day_items(1, &[7, 3], area, &mut items, &mut hits);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[1].action, "ld:load:2:3");
    for (hit, pair) in hits.iter().zip(items.chunks_exact(2)) {
        let r = hit.rect;
        let icon = pair[0].rect;
        assert_eq!((r.x, r.y, r.w, r.h), (icon.x, icon.y, icon.w, icon.h));
    }
    let icon = items[2].rect;
    assert_eq!((icon.x, icon.y, icon.w, icon.h), (278.0, 76.0, 64.0, 64.0));
    assert!(matches!(
        &items[2].kind,
        Kind::Image { sprite: Some(s), sliced: false, .. } if s.png == "icon_desktop_text_0.png"
    ));
    let label = items[3].rect;
    assert_eq!((label.x, label.y, label.w, label.h), (210.0, 40.0, 200.0, 27.0));
    assert!(matches!(&items[3].kind, Kind::Text { text, size, align: 1, .. } if text == "Data2_Day3" && *size == 16.0));
}

#[test]
fn manual_category_cards_follow_prefab_grid() {
    let p = prefabs();
    let scroll = find_by_name(&p.apps["ManualHaishin"].tree[0], "AnimationCategoryScrollView").unwrap();
    let [w, h] = scroll.xf.size.unwrap();
    let area = Rect { x: 10.0, y: 20.0, w, h };
    let grid = find_by_name(scroll, "CategoryParent").unwrap().grid.as_ref().unwrap();
    let expected = grid_slots(
        grid,
        Rect {
            x: area.x + (w - 680.) / 2.,
            y: area.y + (h - 438.) / 2.,
            w: 680.,
            h: 438.,
        },
        8,
    );
    let view = ManualView {
        categories: vec![("name".into(), "icon.png".into()); 6],
        ..Default::default()
    };
    let (mut items, mut hits) = (vec![], vec![]);
    manual_categories(&view, area, &mut items, &mut hits);
    assert_eq!(hits.len(), 8);
    for (i, hit) in hits.iter().enumerate() {
        let r = hit.rect;
        let e = expected[i];
        assert_eq!((r.x, r.y, r.w, r.h), (e.x, e.y, e.w, e.h));
        if i < 6 {
            assert_eq!(hit.action, format!("mh:catid:{i}"));
            let icon = items
                .iter()
                .find(|it| it.path == format!("manual/caticon/{i}"))
                .unwrap()
                .rect;
            assert_eq!((icon.x, icon.y, icon.w, icon.h), (r.x + 32.0, r.y + 57.5, 100.0, 100.0));
        }
    }
    assert_eq!(hits[6].action, "mh:hist");
    assert_eq!(hits[7].action, "mh:ret");
}

#[test]
fn manual_shell_keeps_native_controls_and_scrollable_keys() {
    let p = prefabs();
    let rect = Rect {
        x: 240.,
        y: -50.,
        w: 1440.,
        h: 1130.,
    };
    let mut view = ManualView {
        fields: vec![Default::default()],
        ..Default::default()
    };
    let layout = |v: &ManualView| {
        window_layout_dyn(
            &p,
            "ManualHaishin",
            "",
            rect,
            &|_| None,
            &Dyn {
                manual: Some(v),
                ..Default::default()
            },
        )
    };
    let (_, hits) = layout(&view);
    let button = hits.iter().find(|h| h.action == "mh:next").unwrap().rect;
    assert!(
        (button.w - 380.).abs() < 1. && (button.y - 172.).abs() < 2.,
        "{button:?}"
    );
    let editor = hits.iter().find(|h| h.action == "mh:scroll").unwrap().rect;
    assert!(
        (editor.x - 1028.).abs() < 2. && (editor.h - 441.23).abs() < 0.1,
        "{editor:?}"
    );
    view.pane = ManualPane::Keys;
    view.keys = (0..20).map(|i| i.to_string()).collect();
    for (offset, first, last) in [(0., 0, 9), (1000., 10, 19)] {
        view.key_scroll = offset;
        let (_, hits) = layout(&view);
        let area = hits.iter().find(|h| h.action == "mh:keyscroll").unwrap().rect;
        let close = hits.iter().find(|h| h.action == "mh:close").unwrap().rect;
        assert_eq!(
            hits.iter()
                .rfind(|h| h.rect.contains((close.x + 5., close.y + 5.)))
                .unwrap()
                .action,
            "mh:close"
        );
        let rows: Vec<_> = hits.iter().filter(|h| h.action.starts_with("mh:key:")).collect();
        assert_eq!(rows.first().unwrap().action, format!("mh:key:{first}"));
        assert_eq!(rows.last().unwrap().action, format!("mh:key:{last}"));
        assert!(rows
            .iter()
            .all(|h| h.rect.y >= area.y && h.rect.y + h.rect.h <= area.y + area.h + 0.001));
    }
}

#[test]
fn manual_last_input_and_hits_fit_scroll_viewport() {
    let p = prefabs();
    let scroll = find_by_name(&p.apps["ManualHaishin"].tree[0], "AnimationInputScroll").unwrap();
    let [w, h] = scroll.xf.size.unwrap();
    let area = Rect { x: 10.0, y: 20.0, w, h };
    let view = ManualView {
        fields: vec![Default::default(); 12],
        selected: 11,
        ..Default::default()
    };
    let mut items = Vec::new();
    let mut hits = Vec::new();
    manual_lines(&view, area, &mut items, &mut hits);
    assert!(items.iter().any(|i| i.path == "manual/field/11"));
    assert!(hits.iter().any(|hit| hit.action == "mh:sel:11"));
    for r in items.iter().map(|i| &i.rect).chain(hits.iter().map(|hit| &hit.rect)) {
        assert!(r.y >= area.y && r.y + r.h <= area.y + h);
    }
}

#[test]
fn manual_animation_button_matches_left_indicator_and_clipped_hit_area() {
    let view = ManualView {
        fields: vec![("hello".into(), "idle".into()), Default::default()],
        selected: 1,
        ..Default::default()
    };
    let area = Rect {
        x: 20.0,
        y: 10.0,
        w: 432.0,
        h: 80.0,
    };
    let mut items = Vec::new();
    let mut hits = Vec::new();
    manual_lines(&view, area, &mut items, &mut hits);
    let item = |path: &str| items.iter().find(|i| i.path == path).unwrap();
    let row = item("manual/field/0").rect;
    let mark = item("manual/keybtn/0").rect;
    assert_eq!((mark.w, mark.h), (25.0, 25.0));
    assert_eq!(mark.x + 12.5, row.x + 16.0);
    assert_eq!(mark.y + 12.5, row.y + row.h / 2.0);
    let input = item("manual/text/0");
    assert_eq!(input.rect.x, row.x + 35.0);
    assert_eq!(input.rect.w, 365.0);
    assert!(matches!(&input.kind, Kind::Text { text, size, .. } if text == "hello" && *size == 20.0));
    let target = hits.iter().find(|h| h.action == "mh:cat:0").unwrap().rect;
    assert_eq!((target.x, target.h), (area.x, 30.0));
    assert!((target.x + target.w - row.x - 40.47).abs() < 0.001);
    let pick = |x| {
        hits.iter()
            .rev()
            .find(|h| h.rect.contains((x, mark.y + 12.5)))
            .unwrap()
            .action
            .as_str()
    };
    assert_eq!(pick(row.x + 40.0), "mh:cat:0");
    assert_eq!(pick(row.x + 41.0), "mh:sel:0");
    assert_eq!(pick(row.x + row.w - 5.0), "mh:sel:0");
}

#[test]
fn manual_line_colors_track_selection_and_animation_independently() {
    let view = ManualView {
        fields: vec![Default::default(), (String::new(), "idle".into())],
        selected: 0,
        ..Default::default()
    };
    let mut items = Vec::new();
    manual_lines(
        &view,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 320.0,
            h: 80.0,
        },
        &mut items,
        &mut Vec::new(),
    );
    let tint = |path: &str| match &items.iter().find(|i| i.path == path).unwrap().kind {
        Kind::Image { color, .. } => *color,
        other => panic!("{other:?}"),
    };
    assert_eq!(tint("manual/field/0"), [1.0, 0.8652584, 0.6556604, 1.0]);
    assert_eq!(tint("manual/field/1"), [1.0; 4]);
    assert_eq!(tint("manual/keybtn/0"), [0.17254902, 0.39607844, 0.6862745, 1.0]);
    assert_eq!(tint("manual/keybtn/1"), tint("manual/field/0"));
}

#[test]
fn power_dialog_prefabs_localize_before_desktop_rendering() {
    let p = prefabs();
    for (app, message) in [
        ("RebootDialog", "System_Reboot"),
        ("ShutDownDialog", "Start_Alert_ShutDown"),
    ] {
        let root = &p.apps[app].tree[0];
        for lang in [Lang::Jp, Lang::Ru, Lang::En] {
            let mut over = Over::default();
            localize_prefab_labels(root, lang, &mut over);
            for (parent, key) in [
                ("Body", message),
                ("ConfirmButton", "Dialog_OK"),
                ("CloseButton", "Dialog_Cancell"),
            ] {
                let parent = find_by_name(root, parent).unwrap();
                let label = parent.children.iter().find(|c| c.name == "Text (TMP)").unwrap();
                assert_eq!(
                    over.text.get(&label.id),
                    Some(&sys_text_lang(key, lang).unwrap()),
                    "{app} {key}"
                );
            }
        }
    }
}

#[test]
fn prefab_labels_match_original_japanese_and_localized_tables() {
    let p = prefabs();
    for app in ["NetaChoose", "TaskManagerforResult", "TaskManagerForDebug"] {
        let root = &p.apps[app].tree[0];
        let labels = if app == "NetaChoose" {
            vec![
                ("Body", "Guide", "System_CollectNeta"),
                ("OnStart", "ButtonText", "haisin_start_button"),
            ]
        } else {
            vec![
                ("Sliders", "Label", "Follower"),
                ("Sliders (1)", "Label", "Status_Stress"),
                ("Sliders (2)", "Label", "Love"),
                ("Sliders (3)", "Label", "Yami"),
            ]
        };
        for lang in [Lang::Jp, Lang::Ru, Lang::En] {
            let mut over = Over::default();
            localize_prefab_labels(root, lang, &mut over);
            assert!(over.on.is_empty() && over.off.is_empty());
            for &(parent, name, key) in &labels {
                let node = find_by_name(find_by_name(root, parent).unwrap(), name).unwrap();
                assert_eq!(node.tmp.as_ref().unwrap().text, sys_text_lang(key, Lang::Jp).unwrap());
                assert_eq!(over.text[&node.id], sys_text_lang(key, lang).unwrap());
            }
        }
    }
}

#[test]
fn neta_hidden_beta_tip_does_not_leak_into_hover_targets() {
    let p = prefabs();
    let root = &p.apps["NetaChoose"].tree[0];
    let beta = find_by_name(root, "Beta").unwrap();
    let tip = &tooltip_defs()["NetaChoose"][&beta.id];
    assert!(!beta.active && !tip.text.is_empty());
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 600.0,
    };
    assert!(window_hovers(&p, "NetaChoose", rect, &[])
        .iter()
        .all(|h| h.body != tip.text));
    for (app, key) in [
        ("Internet", "System_DoubleClickme"),
        ("Asobu", "System_DoubleClickme"),
        ("AsobuLust", "System_DoubleClickme"),
        ("PillPuron", "System_Clickme"),
    ] {
        let tip = tooltip_defs()[app]
            .values()
            .find(|d| d.kind == "None" && !d.text.is_empty())
            .unwrap();
        assert_eq!(literal_tip(&tip.text, Lang::Ru), sys_text_lang(key, Lang::Ru).unwrap());
    }
}

#[test]
fn russian_systemtext_labels_come_from_tables() {
    assert_eq!(sys_text_lang("Config_BGM", Lang::Ru).as_deref(), Some("Музыка"));
    assert_eq!(sys_text_lang("Config_SE", Lang::Ru).as_deref(), Some("Звук"));
    assert_eq!(sys_text_lang("Config_Language", Lang::Ru).as_deref(), Some("Язык"));
    assert_eq!(sys_text_lang("Dialog_OK", Lang::Ru).as_deref(), Some("Подтвердить"));
    assert_eq!(sys_text_lang("Dialog_Cancell", Lang::Ru).as_deref(), Some("Отмена"));
    assert_eq!(
        sys_text_lang("ManualHaishin_Next", Lang::Ru).as_deref(),
        Some("Продолжить")
    );
    assert_eq!(
        sys_text_lang("haisin_start_button", Lang::Ru).as_deref(),
        Some("Начать")
    );
    assert_eq!(sys_text_lang("Start_Menu_Open", Lang::Ru).as_deref(), Some("ПУСК"));

    assert_eq!(sys_text_lang("Config_BGM", Lang::Jp).as_deref(), Some("おんがく"));
}

#[test]
fn russian_act_and_app_titles_come_from_tables() {
    let ru = act_title_lang("InternetPoketter", Lang::Ru).expect("act TitleRu");
    let jp = act_title_lang("InternetPoketter", Lang::Jp).expect("act TitleJp");
    assert_ne!(ru, jp);
    assert!(!ru.is_empty());
    assert_eq!(app_title_lang("Internet", Lang::Ru).as_deref(), Some("Интернет"));
    assert_eq!(app_title_lang("Internet", Lang::Jp).as_deref(), Some("いんたーねっと"));
    assert_eq!(app_title_lang("MyPicture", Lang::Ru).as_deref(), Some("Галерея"));
    assert_eq!(
        app_title_lang("ManualHaishin", Lang::Ru).as_deref(),
        Some("Ручная трансляция")
    );
}

#[test]
fn control_panel_android_reflows_without_window_size() {
    let p = prefabs();
    let root = &p.apps["ControlPanel"].tree[0];
    let view = PanelView {
        bgm: 70,
        se: 30,
        lang: 10,
        res: 2,
    };
    let render = |android| {
        let mut over = Over::default();
        panel_layout(root, &view, &mut over, android);
        let mut items = vec![];
        let mut hits = vec![];
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 640.0,
            h: 600.0,
        };
        collect_window(
            root,
            bounds,
            None,
            &[],
            "",
            1.0,
            "",
            &mut items,
            &mut hits,
            &over,
            &over,
        );
        let boxes: Vec<_> = items
            .iter()
            .filter(|i| {
                i.path.ends_with("/Background") && (i.path.contains("/langRoot/") || i.path.contains("/ResRoot/"))
            })
            .collect();
        assert_eq!(boxes.len(), if android { 11 } else { 14 });
        for bg in boxes {
            assert_eq!(bg.sprite().unwrap().png, "__solid");
            assert_eq!((bg.rect.w, bg.rect.h), (30.0, 30.0));
        }
        let marks: Vec<_> = items.iter().filter(|i| i.path.ends_with("/Checkmark")).collect();
        assert_eq!(marks.len(), if android { 1 } else { 2 });
        for mark in marks {
            let parent = mark.path.strip_suffix("/Checkmark").unwrap();
            let bg = items.iter().find(|i| i.path == parent).unwrap();
            assert_eq!(mark.sprite().unwrap().png, "icon_cho_1.png");
            assert_eq!((mark.rect.w, mark.rect.h), (51.0, 51.0));
            assert_eq!(mark.rect.x - bg.rect.x, (bg.rect.w - mark.rect.w) / 2.0);
            assert_eq!(mark.rect.y - bg.rect.y, (bg.rect.h - mark.rect.h) / 2.0);
        }
        assert!(!items.iter().any(|i| i.path.contains("/Vibration/")));
        assert_eq!(items.iter().any(|i| i.path.contains("/WindowSize/")), !android);
        assert_eq!(
            hits.iter().filter(|h| h.action.starts_with("cp:res:")).count(),
            if android { 0 } else { 3 }
        );
        hits
    };
    let desktop = render(false);
    let mobile = render(true);
    let rect = |hits: &[ActionHit], action: &str| hits.iter().find(|h| h.action == action).unwrap().rect;
    let bgm = rect(&mobile, "cp:bgm");
    let se = rect(&mobile, "cp:se");
    assert!(bgm.y < rect(&desktop, "cp:bgm").y && se.y + se.h <= bgm.y);
    for action in ["cp:ok", "cp:cancel"] {
        let button = rect(&mobile, action);
        assert!(button.y > rect(&desktop, action).y && button.y >= 0.0);
        for i in 0..11 {
            let lang = rect(&mobile, &format!("cp:lang:{i}"));
            assert!(lang.y + lang.h <= se.y && button.y + button.h <= lang.y);
        }
    }
}

#[test]
fn control_panel_res_labels_are_localized_and_resroot_stretches() {
    let p = prefabs();
    let root = &p.apps["ControlPanel"].tree[0];
    let ws = find_by_name(root, "WindowSize").expect("WindowSize");
    let ids: Vec<&str> = ["max", "equal", "window"]
        .iter()
        .map(|n| {
            find_by_name(ws, n)
                .and_then(|c| find_by_name(c, "Label"))
                .and_then(|l| l.sys.as_deref())
                .unwrap_or("")
        })
        .collect();
    assert_eq!(ids, ["System_ScreenSize1", "System_ScreenSize2", "System_ScreenSize3"]);
    assert_eq!(
        find_by_name(ws, "LanguageText").and_then(|n| n.sys.as_deref()),
        Some("System_ScreenSize")
    );
    assert_eq!(
        sys_text_lang("System_ScreenSize1", Lang::Ru).as_deref(),
        Some("Максимум")
    );

    let res = find_by_name(ws, "ResRoot").expect("ResRoot");
    let l = res.layout.as_ref().expect("layout");
    assert!(!l.vertical && !l.control_w && l.expand_w && !l.control_h && !l.expand_h);
    let sizes: Vec<[f32; 2]> = res.children.iter().map(|c| c.xf.size.unwrap_or([0.0, 0.0])).collect();
    let slots = layout_slots(
        l,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 500.0,
            h: 100.0,
        },
        &sizes,
    );
    let total: f32 = slots.iter().map(|r| r.w).sum();
    assert!((total - 500.0).abs() < 0.01, "ячейки растянуты на всю ширину: {total}");
    assert!(
        slots[0].w > sizes[0][0] && slots[0].h == sizes[0][1],
        "ширина выросла, высота прежняя: {:?}",
        slots[0]
    );
    assert!(
        slots.windows(2).all(|w| w[0].x + w[0].w <= w[1].x + 0.01),
        "ячейки не налезают: {slots:?}"
    );
}

#[test]
fn goout_map_points_use_act_titles_on_player_language() {
    let p = prefabs();
    let root = &p.apps["GoOut"].tree[0];
    fn collect(n: &Node, out: &mut Vec<String>) {
        if let Some(ab) = &n.action_button {
            if ab.action.starts_with("Odekake") {
                out.push(ab.action.clone());
            }
        }
        for c in &n.children {
            collect(c, out);
        }
    }
    let mut actions = vec![];
    collect(root, &mut actions);
    assert_eq!(actions.len(), 19, "все точки карты: {actions:?}");

    for a in &actions {
        let ru = act_title_lang(a, Lang::Ru).unwrap_or_else(|| panic!("{a}: TitleRu"));
        let jp = act_title_lang(a, Lang::Jp).unwrap_or_else(|| panic!("{a}: TitleJp"));
        assert!(!ru.is_empty() && ru != jp, "{a}: ru={ru:?} jp={jp:?}");
    }
    assert_eq!(act_title_lang("OdekakeShibuya", Lang::Ru).as_deref(), Some("Сибуя"));
    assert_eq!(
        act_title_lang("OdekakeKichijoji", Lang::Ru).as_deref(),
        Some("Китидзёдзи")
    );
    assert_eq!(
        act_title_lang("OdekakeGinga", Lang::Ru).as_deref(),
        Some("Звездный путь")
    );

    let shibuya = find_by_name(root, "Shibuya").expect("Shibuya");
    assert!(shibuya.action_button.is_some() && shibuya.children.iter().any(|c| c.tmp.is_some() && c.sys.is_none()));
}

#[test]
fn goout_map_icons_select_their_destinations() {
    let p = prefabs();
    let r = Rect {
        x: 70.0,
        y: 30.0,
        w: 1000.0,
        h: 600.0,
    };
    let stations = [
        ("Kichijoji", "Kichijoji", "kichijoji"),
        ("Hospital", "Hospital", "hospital"),
        ("Park", "HikarigaokaPark", ""),
        ("Nakano", "Nakano", "nakano"),
        ("Ikebukuro", "Ikebukuro", "ikebukuro"),
        ("Ginga", "Ginga", "galaxy_station"),
        ("Shimokitazawa", "Shimokitazawa", "shimokitazawa"),
        ("Shinjyuku", "Shinjuku", "shinjyuku"),
        ("Shibuya", "Shibuya", "shibuya"),
        ("Harajyuku", "Harajuku", "harajyuku"),
        ("Ichigaya", "Ichigaya", "ichigaya"),
        ("Jinboucho", "Jinbocho", "jimbocho"),
        ("Akihabara", "Akihabara", "akihabara"),
        ("Ueno", "Ueno", "ueno"),
        ("Asakusa", "Asakusa", "asakusa"),
        ("Jikka", "Zikka", "jikka"),
        ("Odaiba", "Odaiba", "odaiba"),
        ("Toyosu", "Toyosu", "toyosu"),
        ("Land", "Gisneyland", ""),
    ];
    for ginga in [false, true] {
        let view = GoOutView { ginga };
        let d = Dyn {
            goout: Some(&view),
            ..Default::default()
        };
        let (items, hits) = window_layout_dyn(&p, "GoOut", "GoOut", r, &|_| None, &d);
        for (name, suffix, symbol) in stations {
            let visible = match name {
                "Jikka" | "Odaiba" => false,
                "Ginga" => ginga,
                _ => true,
            };
            let action = format!("Odekake{suffix}");
            assert_eq!(hits.iter().any(|h| h.action == action), visible, "{name}");
            for (child, icon) in [("Pin", "pin"), ("Symbol", symbol)] {
                let path = format!("/{name}/{child}");
                let item = items.iter().find(|i| i.path.ends_with(&path));
                assert_eq!(item.is_some(), visible && !icon.is_empty(), "{path}");
                let Some(item) = item else { continue };
                let Kind::Image {
                    sprite: Some(sprite), ..
                } = &item.kind
                else {
                    panic!("{path}")
                };
                assert_eq!(sprite.png, format!("odekake_map_{icon}.png"), "{path}");
                let b = item.rect;
                let center = (b.x + b.w * 0.5, b.y + b.h * 0.5);
                let selected = action_at_dyn(&p, "GoOut", r, center, Some(&view));
                assert_eq!(selected.as_ref(), Some(&action), "{path}");
            }
        }
    }
}

#[test]
fn remaining_windows_localize_action_and_dinder_labels() {
    let p = prefabs();

    let cases = [
        ("Asobu", "EntameGame", "Игры"),
        ("AsobuNeedy", "PlayIchatuku", "Общение"),
        ("Sleep", "SleepToTwilight", "Поспать до сумерек"),
        ("Sleep", "SleepToTomorrow", "Поспать до завтра"),
        ("Keijiban", "Internet2ch", "Опубликовать"),
        ("GoOut", "OdekakeShibuya", "Сибуя"),
    ];
    for (app, action, ru) in cases {
        assert_eq!(act_title_lang(action, Lang::Ru).as_deref(), Some(ru), "{app}/{action}");
        fn has_action(n: &Node, action: &str) -> bool {
            n.action_button.as_ref().is_some_and(|a| a.action == action)
                || n.children.iter().any(|c| has_action(c, action))
        }
        assert!(has_action(&p.apps[app].tree[0], action), "{app}: нет кнопки {action}");
        let node = {
            fn find_action<'a>(n: &'a Node, action: &str) -> Option<&'a Node> {
                if n.action_button.as_ref().is_some_and(|a| a.action == action) {
                    return Some(n);
                }
                n.children.iter().find_map(|c| find_action(c, action))
            }
            find_action(&p.apps[app].tree[0], action).unwrap()
        };
        let label = node
            .children
            .iter()
            .find(|c| (c.name == "ButtonText" || c.tmp.is_some()) && c.sys.is_none())
            .unwrap_or_else(|| panic!("{app}/{action}: подпись"));
        assert!(label.sys.is_none(), "подпись задаёт код, а не LabelLangChanger");
    }

    assert_eq!(sys_text_lang("Dinder_Like", Lang::Ru).as_deref(), Some("В моем вкусе"));
    assert_eq!(sys_text_lang("Dinder_Nope", Lang::Ru).as_deref(), Some("Ну такое..."));
    let dinder = &p.apps["Dinder"].tree[0];
    let label_of = |name: &str| -> Option<String> {
        find_by_name(dinder, name)
            .and_then(|n| find_by_name(n, "ButtonText"))
            .map(|t| {
                t.tmp
                    .as_ref()
                    .map(|x| x.text.clone())
                    .or_else(|| t.text.as_ref().map(|x| x.text.clone()))
                    .unwrap_or_default()
            })
    };
    assert_eq!(label_of("Nope").as_deref(), Some("Nope"));
    assert_eq!(label_of("ActionButton").as_deref(), Some("らいく"));

    assert_eq!(
        act_title_lang("PlayMakeLove", Lang::Ru).as_deref(),
        Some("Игры для взрослых")
    );
    fn has_script(n: &Node, name: &str) -> bool {
        n.scripts.iter().any(|s| s == name) || n.children.iter().any(|c| has_script(c, name))
    }
    assert!(has_script(&p.apps["AsobuLust"].tree[0], "ActionButtonInran"));
    assert!(has_script(&p.apps["AsobuNeedy"].tree[0], "ActionButtonNeedy"));

    assert_eq!(app_title_lang("AsobuLust", Lang::Ru).as_deref(), Some("Досуг"));
}

#[test]
fn dinder_labels_follow_language_before_cards_are_loaded() {
    let p = prefabs();
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 900.0,
        h: 900.0,
    };
    let cards = DinderView::default();
    for dinder in [None, Some(&cards), None] {
        let (items, _) = window_layout_dyn(
            &p,
            "Dinder",
            "D",
            rect,
            &|_| None,
            &Dyn {
                dinder,
                ..Default::default()
            },
        );
        for (button, key) in [("Nope", "Dinder_Nope"), ("ActionButton", "Dinder_Like")] {
            let suffix = format!("/{button}/ButtonText");
            let label = items.iter().find(|i| i.path.ends_with(&suffix)).unwrap();
            let expected = sys_text(key).unwrap();
            assert!(
                matches!(&label.kind, Kind::Text { text, .. } if text == &expected),
                "{suffix}: expected {expected}"
            );
        }
    }
}

#[test]
fn ending_dialog_uses_reason_and_submit_button() {
    let p = prefabs();
    let r = Rect {
        x: 300.0,
        y: 300.0,
        w: 812.0,
        h: 325.0,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "EndingDialog",
        "おしまい",
        r,
        &|_| None,
        &Dyn {
            ending: Some("Ending_Normal"),
            ..Default::default()
        },
    );
    let reason = crate::endings::reason(
        &crate::master::ending(),
        "Ending_Normal",
        crate::settings::current_lang(),
    )
    .unwrap();
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &reason)),
        "причина концовки в `Body/Text (TMP)`"
    );
    assert!(
        hits.iter().any(|h| h.action == "ending:submit"),
        "ConfirmButton → EndingManager"
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("Dialog_OK").unwrap_or_default())),
        "кнопка `Dialog_OK`"
    );
}

#[test]
fn current_ending_fades_with_its_four_outline_copies() {
    let p = prefabs();
    let seen = ["Ending_Normal".into(), "Ending_Work".into()];
    for (time, alpha) in [(0., 1.), (0.5, 0.25), (1., 0.), (1.5, 0.25), (2., 1.), (7., 0.)] {
        let (items, blocks) = ending_screen_items_at(&p, "Ending_Normal", &seen, time);
        assert_eq!(blocks.len(), 24);
        for b in blocks {
            let path = format!("ending/block/{}", b.id);
            let parts: Vec<_> = items.iter().filter(|i| i.path.starts_with(&path)).collect();
            assert_eq!(parts.len(), 5);
            assert_eq!(parts[4].rect, b.rect);
            for item in &parts[..4] {
                assert_eq!((item.rect.x - b.rect.x).abs(), 2.0);
                assert_eq!((item.rect.y - b.rect.y).abs(), 2.0);
            }
            assert!(parts
                .iter()
                .all(|i| i.alpha == if b.id == "Ending_Normal" { alpha } else { 1.0 }));
        }
    }
}

#[test]
fn ending_screen_draws_title_and_achievement_strip() {
    let p = prefabs();
    let (items, blocks) = ending_screen_items(&p, "Ending_Normal", &[]);

    assert_eq!(blocks.len(), 24);
    let title = crate::endings::title(
        &crate::master::ending(),
        "Ending_Normal",
        crate::settings::current_lang(),
    )
    .unwrap();
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &title)),
        "Summary = имя концовки"
    );
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "GAME OVER")));

    let color = |id: &str| {
        items
            .iter()
            .find(|i| i.path == format!("ending/block/{id}"))
            .and_then(|i| match &i.kind {
                Kind::Image { color, .. } => Some(*color),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(color("Ending_Normal"), [1.0, 1.0, 1.0, 1.0]);
    assert_ne!(color("Ending_Happy"), [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(
        blocks
            .iter()
            .map(|b| &b.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        24
    );
}

#[test]
fn omake_gallery_shows_30_zips_and_open_folder() {
    let p = prefabs();

    let (items, hits) = omake_items(&p, None, 0, false, &[]);
    assert_eq!(hits.iter().filter(|h| h.action.starts_with("omake:zip:")).count(), 30);
    assert!(items.iter().any(|i| i.path == "omake/zip/1"));
    let opened = omake_items(&p, None, 0, false, &[1]);
    assert!(
        !opened.1.iter().any(|h| h.action == "omake:zip:1"),
        "открытая папка не кликается"
    );
    let color = |items: &[Item], path: &str| {
        items
            .iter()
            .find(|i| i.path == path)
            .and_then(|i| match &i.kind {
                Kind::Image { color, .. } => Some(*color),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(color(&items, "omake/zip/1"), [1.0, 1.0, 1.0, 1.0]);
    assert_ne!(color(&opened.0, "omake/zip/1"), [1.0, 1.0, 1.0, 1.0]);

    let pics = omake_pics(1);
    assert_eq!(pics.len(), 420usize.div_ceil(ZIP_COUNT));
    let (open_items, open_hits) = omake_items(&p, Some(1), pics.len(), true, &[1]);
    assert!(open_items.iter().any(|i| i.path == "omake/open_folder"));
    assert!(open_hits.iter().any(|h| h.action == "omake:continue"));
    assert!(
        open_hits.iter().any(|h| h.action.starts_with("omake:pic:")),
        "картинки кликаются для просмотра"
    );
}

#[test]
fn fit_rect_keeps_aspect_and_centers() {
    let frame = Rect {
        x: 100.0,
        y: 50.0,
        w: 280.0,
        h: 155.0,
    };

    let sq = fit_rect(frame, (1024.0, 1024.0));
    assert!((sq.w - 155.0).abs() < 0.01 && (sq.h - 155.0).abs() < 0.01, "{sq:?}");
    assert!(
        (sq.x - 162.5).abs() < 0.01 && (sq.y - 50.0).abs() < 0.01,
        "центр: {sq:?}"
    );

    let wide = fit_rect(frame, (1024.0, 680.0));
    assert!(
        (wide.w - 233.41).abs() < 0.05 && (wide.h - 155.0).abs() < 0.01,
        "{wide:?}"
    );
    assert!(
        (wide.y - 50.0).abs() < 0.01 && (wide.x - 123.29).abs() < 0.05,
        "центр: {wide:?}"
    );

    let tall = fit_rect(frame, (633.0, 1024.0));
    assert!((tall.h - 155.0).abs() < 0.01 && tall.w < 155.0, "{tall:?}");
    assert!(
        (tall.w / tall.h - 633.0 / 1024.0).abs() < 0.001,
        "пропорции источника: {tall:?}"
    );

    assert_eq!(fit_rect(frame, (0.0, 0.0)), frame);
}

#[test]
fn omake_pictures_fit_frame_and_titles_sit_under_them() {
    let p = prefabs();
    let pics = omake_pics(5);
    let (items, hits) = omake_items(&p, Some(5), pics.len(), true, &[]);
    let imgs: Vec<Rect> = items
        .iter()
        .filter(|i| matches!(i.kind, Kind::ImageFit { .. }))
        .map(|i| i.rect)
        .collect();
    assert!(!imgs.is_empty());
    assert_eq!(
        imgs.len(),
        hits.iter().filter(|h| h.action.starts_with("omake:pic:")).count(),
        "каждый арт кликается"
    );
    assert!(
        imgs.iter().all(|r| r.w <= 280.01 && r.h <= 155.01),
        "рамка `Mask`: {imgs:?}"
    );
    let titles: Vec<Rect> = items
        .iter()
        .filter(|i| i.path == "omake/pic_title")
        .map(|i| i.rect)
        .collect();
    assert_eq!(titles.len(), imgs.len());
    for t in &titles {
        assert!(
            !imgs
                .iter()
                .any(|r| t.x < r.x + r.w && t.x + t.w > r.x && t.y < r.y + r.h && t.y + t.h > r.y),
            "подпись {t:?} наезжает на арт"
        );

        let own = imgs
            .iter()
            .filter(|r| (r.x + r.w / 2.0 - (t.x + t.w / 2.0)).abs() < 1.0 && r.y >= t.y + t.h - 0.1)
            .min_by(|a, b| a.y.partial_cmp(&b.y).unwrap())
            .expect("картинка над подписью");
        assert!(
            (own.y - (t.y + t.h) - 12.0).abs() < 0.01,
            "подпись должна быть под картинкой: {t:?} vs {own:?}"
        );
    }

    let screen = Rect {
        x: 0.0,
        y: 0.0,
        w: CANVAS_W,
        h: CANVAS_H,
    };
    let nakami = rect_of(&p.omake_scene, "Nakami", screen).expect("Nakami");
    for i in items
        .iter()
        .filter(|i| i.path.starts_with("omake/pic") || i.path.starts_with("omake/open_"))
    {
        assert!(
            i.rect.y >= nakami.y - 0.01 && i.rect.y + i.rect.h <= nakami.y + nakami.h + 0.01,
            "{} вне окна: {:?}",
            i.path,
            i.rect
        );
    }

    let file0 = &pics[0].1;
    let h = hits
        .iter()
        .find(|h| h.action == format!("omake:pic:{file0}"))
        .expect("клик арта");
    let center = (h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0);
    assert_eq!(
        hits.iter()
            .rev()
            .find(|h| h.rect.contains(center))
            .map(|h| h.action.clone()),
        Some(format!("omake:pic:{file0}"))
    );
}

#[test]
fn window_badges_only_for_hinted_actions() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 600.0,
    };

    let (none, _) = window_layout_dyn(&p, "Asobu", "Досуг", r, &|_| None, &Dyn::default());
    assert!(
        !none.iter().any(|i| i.path.ends_with("/Badge")),
        "без hints значки `!` не горят"
    );
    let hinted = ["EntameGame".to_string()];
    let (one, _) = window_layout_dyn(
        &p,
        "Asobu",
        "Досуг",
        r,
        &|_| None,
        &Dyn {
            hinted: Some(&hinted),
            ..Default::default()
        },
    );
    let badges: Vec<&Item> = one.iter().filter(|i| i.path.ends_with("/Badge")).collect();
    assert_eq!(badges.len(), 1, "только у `EntameGame`");
    assert!(badges[0].path.contains("ShortcutPrefab/"), "{}", badges[0].path);

    let (go_none, _) = window_layout_dyn(&p, "GoOut", "Прогулка", r, &|_| None, &Dyn::default());
    assert!(
        !go_none.iter().any(|i| i.path.ends_with("/Hint")),
        "GoOut: без hints нет `!`"
    );
    let go_hint = ["OdekakeNakano".to_string()];
    let (go_one, _) = window_layout_dyn(
        &p,
        "GoOut",
        "Прогулка",
        r,
        &|_| None,
        &Dyn {
            hinted: Some(&go_hint),
            ..Default::default()
        },
    );
    let hints: Vec<&Item> = go_one.iter().filter(|i| i.path.ends_with("/Hint")).collect();
    assert_eq!(hints.len(), 1, "только Накано");
    assert!(hints[0].path.contains("/Nakano/"), "{}", hints[0].path);
}

#[test]
fn uratter_shows_followers_then_tweets_and_blocks() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 740.0,
        h: 680.0,
    };
    let text_of = |items: &[Item], suffix: &str| -> Option<String> {
        items
            .iter()
            .find(|i| i.path.ends_with(suffix))
            .and_then(|i| match &i.kind {
                Kind::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
    };
    let alpha_of = |items: &[Item], suffix: &str| -> Option<f32> {
        items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.alpha)
    };
    let mut v = crate::uraura::View::open(0.0);
    let f = v.frame(0.0);
    let (items, hits) = window_layout_dyn(
        &p,
        "Uratter",
        "покеттер",
        r,
        &|_| None,
        &Dyn {
            uraura: Some(&f),
            ..Default::default()
        },
    );

    assert_eq!(
        text_of(&items, "Followers/FolloweText").as_deref(),
        Some(
            crate::uraura::Texts::new(&crate::master::system_text(), crate::settings::current_lang())
                .follower_label
                .as_str()
        )
    );
    assert!(text_of(&items, "Followers/UserPrefab (1)/Post/Body/UserText").is_some());
    assert!(
        hits.iter().any(|h| h.action == "uraura:tweets"),
        "клик по `_uraUraAccount` (Hint)"
    );
    assert!(!hits.iter().any(|h| h.action == "uraura:follow"), "твиты ещё скрыты");
    assert!(
        !items.iter().any(|i| i.path.contains("/Tweets/")),
        "префаб `Tweets` выключен до клика"
    );

    assert!(alpha_of(&items, "Followers/Hint").unwrap() < 0.01);
    let f_half = v.frame(0.5);
    let (half_items, _) = window_layout_dyn(
        &p,
        "Uratter",
        "покеттер",
        r,
        &|_| None,
        &Dyn {
            uraura: Some(&f_half),
            ..Default::default()
        },
    );
    let hint = half_items
        .iter()
        .find(|i| i.path.ends_with("Followers/Hint"))
        .expect("Hint");
    assert!((hint.alpha - 0.5).abs() < 1e-3, "{}", hint.alpha);
    assert!(matches!(&hint.kind, Kind::Image { sprite: Some(s), .. } if s.png == "balloon_0.png"));

    v.click_account(0.0);
    let f = v.frame(1.1);
    let (items, hits) = window_layout_dyn(
        &p,
        "Uratter",
        "покеттер",
        r,
        &|_| None,
        &Dyn {
            uraura: Some(&f),
            ..Default::default()
        },
    );
    assert!(
        !items.iter().any(|i| i.path.contains("/Followers/")),
        "`_followers.SetActive(false)`"
    );
    let t1 = text_of(&items, "UrauraTweetView (4)/Post/Body/BodyText").expect("первый твит внизу");
    assert!(!t1.is_empty());
    assert!(
        (alpha_of(&items, "UrauraTweetView (4)").unwrap() - 0.75).abs() < 1e-4,
        "OutQuad на середине"
    );
    assert_eq!(
        alpha_of(&items, "UrauraTweetView").unwrap(),
        0.0,
        "верхний твит ещё скрыт"
    );
    assert!(
        hits.iter().any(|h| h.action == "uraura:follow"),
        "кнопка запроса на подписку"
    );

    v.click_follow(1.1);
    let f = v.frame(3.3);
    let (items, hits) = window_layout_dyn(
        &p,
        "Uratter",
        "покеттер",
        r,
        &|_| None,
        &Dyn {
            uraura: Some(&f),
            ..Default::default()
        },
    );
    assert_eq!(alpha_of(&items, "blocked").unwrap(), 1.0);
    assert!(!hits.iter().any(|h| h.action == "uraura:follow"));

    assert!(v.osimai_due(5.5));
}

#[test]
fn odekake_train_window_uses_clip_pose() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 524.0,
        h: 356.0,
    };
    let items_at = |t: f32| {
        let pose = crate::goout::odekake_pose("Train", t).unwrap();
        let (items, _) = window_layout_dyn(
            &p,
            "Train",
            "Train",
            r,
            &|_| None,
            &Dyn {
                train: Some(&pose),
                ..Default::default()
            },
        );
        items
    };
    let find = |items: &[Item], name: &str| items.iter().find(|i| i.path.ends_with(&format!("/{name}"))).cloned();
    let base = items_at(0.0);
    let g0 = find(&base, "Ground").expect("Ground");
    let clip = clip_for(&clip_views(&base), &g0.path).expect("поезд обрезается по области окна");
    assert!(clip.w <= r.w && clip.h < r.h);

    for t in [0.0f32, 0.5, 1.0, 1.5, 2.0] {
        let pose = crate::goout::odekake_pose("Train", t).unwrap();
        let pose0 = crate::goout::odekake_pose("Train", 0.0).unwrap();
        let items = items_at(t);
        let ground = find(&items, "Ground").expect("Ground");
        assert!(
            (ground.rect.x - g0.rect.x - (pose.ground_x - pose0.ground_x)).abs() < 0.01,
            "t={t}: {:?}",
            ground.rect
        );
        let ground1 = find(&items, "Ground (1)").expect("Ground (1)");
        assert!(
            (ground1.rect.x - g0.rect.x - (pose.ground1_x - pose0.ground_x)).abs() < 0.01,
            "t={t}"
        );

        for g in [&ground, &ground1] {
            assert!(
                (g.rect.h - 64.0).abs() < 0.01 && (g.rect.y - g0.rect.y).abs() < 0.01,
                "t={t}: {:?}",
                g.rect
            );
        }
        let train = find(&items, "Train").expect("Train");
        match &train.kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, pose.sprite),
            k => panic!("{k:?}"),
        }

        let train0 = find(&base, "Train").expect("Train");
        assert!(
            (train.rect.x - train0.rect.x - (pose.train_x - pose0.train_x)).abs() < 0.01,
            "t={t}"
        );
    }

    let at = |t: f32| find(&items_at(t), "Train").unwrap().rect;
    assert!(at(2.0).x > at(3.2).x, "поезд въезжает справа налево");
    let inside = |w: Rect| w.x < r.w && w.x + w.w > 0.0;
    assert!(
        inside(at(2.0)) && inside(at(3.2)) && inside(at(5.0)) && inside(at(9.4)),
        "поезд в окне"
    );
    assert!(!inside(at(0.0)) && !inside(at(11.5)), "до выезда и после — за краем");

    let i11 = items_at(11.0);
    assert!(find(&i11, "Fence").is_some() && find(&i11, "Pole").is_some());
    let i12 = items_at(12.0);
    assert!(
        find(&i12, "Fence").is_none() && find(&i12, "Pole").is_none(),
        "шкаф и столб скрыты"
    );
    assert!(find(&i12, "Line").is_some());
}

#[test]
fn odekake_galaxy_train_keeps_prefab_sprite_crop() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 524.0,
        h: 356.0,
    };
    let pose = crate::goout::odekake_pose("Train_Ginga", 3.2).unwrap();
    let (items, _) = window_layout_dyn(
        &p,
        "Train_Ginga",
        "Train_Ginga",
        r,
        &|_| None,
        &Dyn {
            train: Some(&pose),
            ..Default::default()
        },
    );
    let train = items.iter().find(|i| i.path.ends_with("/Train")).expect("Train");
    match &train.kind {
        Kind::Image { sprite: Some(s), .. } => {
            assert_eq!(s.png, "odekake_train_ge_001.png");

            let rect = s.rect.expect("вырезка спрайта");
            assert!((rect[2] - 147.847_75).abs() < 0.01, "{rect:?}");
            assert!((s.pivot[0] - 0.493_236_33).abs() < 1e-4, "{:?}", s.pivot);
        }
        k => panic!("{k:?}"),
    }

    let p13 = crate::goout::odekake_pose("Train_Ginga", 13.1).unwrap();
    let (items, _) = window_layout_dyn(
        &p,
        "Train_Ginga",
        "Train_Ginga",
        r,
        &|_| None,
        &Dyn {
            train: Some(&p13),
            ..Default::default()
        },
    );
    let shine = items.iter().find(|i| i.path.ends_with("/Shine")).unwrap();
    assert_eq!(shine.sprite().unwrap().png, p13.shine_sprite.unwrap());
    assert_ne!(p13.shine_sprite, pose.shine_sprite);
    assert!(items.iter().any(|i| i.path.ends_with("/Line")));
    let p0 = crate::goout::odekake_pose("Train_Ginga", 1.0).unwrap();
    let (items, _) = window_layout_dyn(
        &p,
        "Train_Ginga",
        "Train_Ginga",
        r,
        &|_| None,
        &Dyn {
            train: Some(&p0),
            ..Default::default()
        },
    );
    assert!(!items.iter().any(|i| i.path.ends_with("/Line")));
    assert!(
        !items.iter().any(|i| i.path.ends_with("/Pole")),
        "в `_galaxy` `Pole` выключен"
    );
}
