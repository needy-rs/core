use super::*;
#[test]
fn closed_start_menu_is_not_drawn() {
    let list = draw_list(&main_scene(), None);
    assert!(
        !list.iter().any(|i| i.path.contains("/StartMenu/")),
        "боковое меню «Button» не должно торчать на рабочем столе"
    );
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
    for app in [
        "ShutDownDialog",
        "RebootDialog",
        "ControlPanel",
        "MyPicture",
        "LoadData",
        "@newgame",
    ] {
        let hit = hits
            .iter()
            .find(|h| h.on_taskbar && h.app == app && h.name != "DayButton")
            .unwrap();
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
    assert!(!hits
        .iter()
        .find(|h| h.name == "PoketterShortcut")
        .unwrap()
        .enabled(false));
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
            assert!(
                items.iter().any(
                    |i| i.path.ends_with(suffix) && matches!(&i.kind, Kind::Text { text, .. } if text == &expected)
                ),
                "{suffix}"
            );
        }
    }
}

#[test]
fn start_menu_opens_with_items() {
    let roots = main_scene();
    assert!(draw_list_ex(&roots, None, true)
        .iter()
        .any(|i| i.path.contains("/StartMenu/")));
    let closed = shortcuts_ex(&roots, false);
    assert!(closed.iter().any(|h| h.app == "@start"));
    assert!(!closed.iter().any(|h| h.app == "RebootDialog"));
    let open = shortcuts_ex(&roots, true);
    for app in [
        "@newgame",
        "LoadData",
        "MyPicture",
        "ControlPanel",
        "RebootDialog",
        "ShutDownDialog",
    ] {
        assert!(open.iter().any(|h| h.app == app), "{app}");
    }
    assert!(!closed.iter().any(|h| h.app == "@newgame"), "скрытое меню не кликается");
}

#[test]
fn dialog_confirm_and_cancel_buttons_are_bound() {
    let p = prefabs();
    let r = Rect {
        x: 300.0,
        y: 300.0,
        w: 812.0,
        h: 352.0,
    };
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
    let texts: Vec<&str> = list
        .iter()
        .filter(|i| i.path.contains("/StartMenu/"))
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    for t in [
        "はじめから",
        "つづきから",
        "マイピクチャ",
        "コントロールパネル",
        "再起動",
        "シャットダウン",
    ] {
        assert!(texts.contains(&t), "{t} нет среди {texts:?}");
    }
    let btn = |n: &str| list.iter().find(|i| i.path.ends_with(&format!("/{n}"))).unwrap().rect;
    assert!(btn("NewGameButton").y > btn("shutdown").y, "пункты идут сверху вниз");
    assert!(btn("shutdown").y >= 48.0 - 0.5, "низ меню не ниже 48 px от края");
}

#[test]
fn jine_messages_stay_inside_window() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 100.0,
        w: 574.0,
        h: 630.0,
    };
    let msgs = (0..40)
        .map(|i| (i % 2 == 0, format!("message number {i} with some text")))
        .collect();
    let (items, _) = window_layout_ex(
        &p,
        "Jine",
        "JINE",
        r,
        &|_| None,
        None,
        None,
        Some(&JineView {
            msgs,
            ..Default::default()
        }),
        None,
        None,
    );
    let top = r.y + r.h;
    for i in items.iter().filter(|i| i.path.starts_with("jine/")) {
        assert!(
            i.rect.y + i.rect.h <= top - 30.0 && i.rect.y >= r.y,
            "{} {:?} вне окна {:?}",
            i.path,
            i.rect,
            r
        );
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 620.0,
        h: 680.0,
    };
    let v = JineView {
        msgs: vec![
            (true, "first from ame".into()),
            (false, "my answer".into()),
            (true, "latest".into()),
        ],
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Jine", "JINE", r, &|_| None, None, None, Some(&v), None, None);
    let y = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap_or_else(|| panic!("{t}"))
            .rect
            .y
    };
    assert!(
        y("latest") < y("my answer") && y("my answer") < y("first from ame"),
        "новые сообщения ниже"
    );
    let ame_x = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "latest"))
        .unwrap()
        .rect
        .x;
    let me_x = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "my answer"))
        .unwrap()
        .rect
        .x;
    assert!(me_x > ame_x, "реплики игрока справа");
    assert!(items.iter().filter(|i| i.path == "jine/balloon").count() == 3);
}

#[test]
fn blocked_poketter_replaces_feed_with_localized_notice() {
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 600.0,
        h: 800.0,
    };
    let (items, _) = window_layout_dyn(
        &prefabs(),
        "Poketter",
        "",
        r,
        &|_| None,
        &Dyn {
            blocked_poketter: true,
            ..Default::default()
        },
    );
    for key in ["Poketter_Blocked_Header", "Poketter_Blocked_Description"] {
        let expected = sys_text(key).unwrap();
        assert!(
            items
                .iter()
                .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &expected)),
            "{key}"
        );
    }
    assert!(!items.iter().any(|i| i.path.contains("2DScroll View")));
}

#[test]
fn poketter_window_lists_tweets_top_down() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let tw = |text: &str| PokeTweet {
        text: text.into(),
        user: "user".into(),
        ..Default::default()
    };
    let mut newest = tw("newest tweet");
    newest.replies = vec![crate::poketter::ReplyView {
        text: "a reply".into(),
        user: "N/A".into(),
        ..Default::default()
    }];
    let v = PokeView {
        tweets: vec![newest, tw("older tweet")],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let y = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap_or_else(|| panic!("{t}"))
            .rect
            .y
    };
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
    assert!(
        (s - 1.0).abs() < 1e-6 && (a - 0.19).abs() < 0.01,
        "0.4 c: scale {s}, alpha {a}"
    );
    let (a, s) = poke_cell_show(0.8);
    assert!(
        (s - 1.0).abs() < 1e-6 && (a - 0.75).abs() < 0.01,
        "0.8 c: scale {s}, alpha {a}"
    );
    let (a, s) = poke_cell_show(1.2);
    assert!(
        (s - 1.0).abs() < 1e-6 && (a - 0.99).abs() < 0.01,
        "1.2 c: scale {s}, alpha {a}"
    );
    let (a, s) = poke_cell_show(2.0);
    assert_eq!((a, s), (1.0, 1.0));

    assert!((poke_cell_show_duration(100) - 2.3).abs() < 1e-5);
    let prefab =
        std::fs::read_to_string("assets_export/ExportedProject/Assets/GameObject/TweetPrefab2D_0.prefab").unwrap();
    let milliseconds: f32 = prefab
        .lines()
        .find_map(|line| line.trim().strip_prefix("_scrollMillisecond: "))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(POKE_SCROLL_S, milliseconds / 1000.0);
}

#[test]
fn poke_reading_click_preserves_tweens_and_next_fast_delay() {
    let source = std::fs::read_to_string("decomp/ngov3/PoketterCell2D.cs").unwrap();
    let show = source.split("private async UniTask Show()").nth(1).unwrap();
    let growth = show.find("await component.DOScaleY").unwrap();
    let fade = show.find("await fader.DOFade(1f, 1f)").unwrap();
    let reading = show
        .find("await NgoEvent.DelaySkippable(_bodyText.text.Length * 10)")
        .unwrap();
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
    assert!(
        !q.loading(),
        "последний твит снят — индикатор гаснет (`ShowLoading(false)`)"
    );
    q.push("b", 1.2);
    assert!(
        q.tick(2.0, false, 2.0).is_none(),
        "анимация предыдущего твита не прерывается"
    );
    assert!(
        q.tick(3.0, true, 2.0).is_none(),
        "клик во время анимации предыдущего теряется"
    );
    assert_eq!(q.tick(4.3, true, 1.0), Some("b"), "клик после анимации пропускает FAST");

    let mut q: PokeQueue<u8> = PokeQueue::default();
    q.push(1, 0.0);
    q.push(2, 0.0);
    assert_eq!(q.tick(0.0, true, 0.5), Some(1), "клик сразу пропускает паузу FAST");
    assert_eq!(q.tick(0.2, true, 0.5), None, "во время анимации клик не действует");
    assert_eq!(
        q.tick(0.5, false, 0.5),
        None,
        "анимация кончилась, но FAST (до 1.6 с) не вышел"
    );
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
    assert_eq!(
        poke_buzz_text(40_000, start + 1.0, start, true),
        "40K",
        "по завершении — ConvertGigaNumber"
    );
    assert_eq!(
        poke_buzz_text(40_000, start + 0.5, start, false),
        "40K",
        "ура-аккаунт не считает"
    );
    assert_eq!(
        poke_buzz_text(40_000, f32::INFINITY, start, true),
        "40K",
        "статическая ячейка"
    );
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 800.0,
    };
    let tweet = PokeTweet {
        text: "a".into(),
        replies: ["first", "second"]
            .map(|s| crate::poketter::ReplyView {
                text: s.into(),
                ..Default::default()
            })
            .to_vec(),
        ..Default::default()
    };
    let frame = |age| {
        let view = PokeView {
            tweets: vec![
                tweet.clone(),
                PokeTweet {
                    text: "older".into(),
                    ..Default::default()
                },
            ],
            anims: vec![CellAnim::at(age, 1, 2)],
            day: 3,
            scroll: 0.0,
            extra: 0,
            clip_bottom: 0.0,
            loading: None,
            loading_bottom: false,
        };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view), None);
        let y = |s: &str| {
            items
                .iter()
                .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == s))
                .map(|i| i.rect.y)
        };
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let tw = PokeTweet {
        text: "new tweet".into(),
        user: "fan".into(),
        replies: vec![crate::poketter::ReplyView {
            text: "re".into(),
            user: "N/A".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let view = |age: f32| PokeView {
        tweets: vec![tw.clone()],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        anims: vec![CellAnim::at(age, 9, 1)],
        loading: None,
        loading_bottom: false,
    };

    let (items, _) = window_layout_ex(
        &p,
        "Poketter",
        "P",
        r,
        &|_| None,
        None,
        None,
        None,
        Some(&view(0.1)),
        None,
    );
    let body = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "new tweet"))
        .expect("текст твита");
    assert_eq!(body.alpha, 0.0, "во время DOScaleY альфа 0");
    let body_h = body.rect.h;
    let text_size = match &body.kind {
        Kind::Text { size, .. } => *size,
        _ => unreachable!(),
    };
    assert!(
        body_h < POKE_LINE_H && text_size < POKE_BODY_SIZE,
        "scaleY 5/9 (OutQuad): h {body_h}, size {text_size}"
    );
    assert!(
        !items.iter().any(|i| i.path == "poke/reply_icon"),
        "ответы ещё не показаны"
    );

    let (items, _) = window_layout_ex(
        &p,
        "Poketter",
        "P",
        r,
        &|_| None,
        None,
        None,
        None,
        Some(&view(1.2)),
        None,
    );
    let body = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "new tweet"))
        .expect("текст");
    assert!(
        (body.alpha - 0.99).abs() < 0.02 && (body.rect.h - POKE_LINE_H).abs() < 0.01,
        "fade: {}",
        body.alpha
    );

    let (items, _) = window_layout_ex(
        &p,
        "Poketter",
        "P",
        r,
        &|_| None,
        None,
        None,
        None,
        Some(&view(6.0)),
        None,
    );
    assert!(items.iter().any(|i| i.path == "poke/reply_icon"), "ответ появился");
    let reply = items.iter().find(|i| i.path == "poke/reply").expect("текст ответа");
    assert!((reply.alpha - 1.0).abs() < 1e-4);
}

#[test]
fn poke_loading_indicator_shows_with_pending_queue_and_shifts_cells() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let tw = PokeTweet {
        text: "tweet".into(),
        ..Default::default()
    };
    let view = |loading: Option<&str>| PokeView {
        tweets: vec![tw.clone()],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        anims: vec![CellAnim::default()],
        loading: loading.map(str::to_string),
        loading_bottom: false,
    };
    let (plain, _) = window_layout_ex(
        &p,
        "Poketter",
        "P",
        r,
        &|_| None,
        None,
        None,
        None,
        Some(&view(None)),
        None,
    );
    let (shown, _) = window_layout_ex(
        &p,
        "Poketter",
        "P",
        r,
        &|_| None,
        None,
        None,
        None,
        Some(&view(Some("icon_loading_poketter_003.png"))),
        None,
    );
    let spinner = shown.iter().find(|i| i.path == "poke/loading").expect("индикатор");
    assert!(matches!(&spinner.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_loading_poketter_003.png"));
    let y = |items: &[Item]| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "tweet"))
            .expect("текст")
            .rect
            .y
    };
    assert!(
        (y(&plain) - y(&shown) - 58.0).abs() < 0.01,
        "`_loading` занимает верхний слот (40 + зазор 18)"
    );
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 806.0,
        h: 100000.0,
    };
    let lang = crate::settings::current_lang();
    let tw = crate::master::tweet();
    let first = crate::stream::body_with(tw.find("Ending_Grand_ChoutenTweet008").unwrap(), "OmoteBody", lang);
    let (items, _) = window_layout_ex(&p, "App_Ending_Grand", "…", r, &|_| None, None, None, None, None, None);
    assert!(!items.is_empty(), "Grand: пусто");
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty() && first.contains(text.as_str()))),
        "Grand: текст первого твита из `tweet.json`"
    );
    assert!(
        items.iter().filter(|i| i.path == "poke/reply_icon").count() >= 5,
        "Grand: ответы под твитом"
    );
    let kr = crate::master::krep();
    let rep = crate::stream::body(kr.find("Ending_Setsudan_MobTweet058").unwrap(), lang);
    let (items, _) = window_layout_ex(
        &p,
        "App_Ending_Netshut",
        "…",
        r,
        &|_| None,
        None,
        None,
        None,
        None,
        None,
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty() && rep.contains(text.as_str()))),
        "NetShut: текст из `krep.json`"
    );
    assert!(
        items.iter().filter(|i| i.path == "poke/reply_icon").count() >= 10,
        "NetShut: строки статического списка"
    );
}

#[test]
fn poketter_clip_marker_stays_inside_window_and_reserves_button() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 100.0,
        w: 759.0,
        h: 556.0,
    };
    let photo = PokeTweet {
        text: "photo".into(),
        image: "yakiniku".into(),
        ..Default::default()
    };
    let v = PokeView {
        tweets: vec![photo.clone()],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let m = items.iter().find(|i| i.path == "poke").expect("clip marker");
    assert!(
        m.rect.x >= r.x - 0.5 && m.rect.x + m.rect.w <= r.x + r.w + 0.5,
        "клип по X внутри окна: {:?}",
        m.rect
    );
    assert!(
        m.rect.y >= r.y - 0.5 && m.rect.y + m.rect.h <= r.y + r.h + 0.5,
        "клип по Y внутри окна: {:?}",
        m.rect
    );
    for i in items.iter().filter(|i| i.path.starts_with("poke/")) {
        assert!(
            i.rect.x < m.rect.x + m.rect.w && i.rect.x + i.rect.w > m.rect.x,
            "{} пересекает клип",
            i.path
        );
        assert!(
            i.rect.y < m.rect.y + m.rect.h && i.rect.y + i.rect.h > m.rect.y,
            "{} пересекает клип",
            i.path
        );
    }
    let v = PokeView {
        tweets: vec![photo],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 62.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Result", "R", r, &|_| None, None, None, None, Some(&v), None);
    let m = items.iter().find(|i| i.path == "poke").expect("clip marker");
    assert!(
        m.rect.y >= r.y + 61.5,
        "низ клипа поднят над кнопкой «Все»: {:?}",
        m.rect
    );
}

#[test]
fn poke_cell_height_counts_wrapped_lines_and_image() {
    let short = PokeTweet {
        text: "short".into(),
        ..Default::default()
    };
    let long = PokeTweet {
        text: "とても長い文章を何度も繰り返して折り返しを発生させる".repeat(8),
        ..Default::default()
    };
    let with_img = PokeTweet {
        text: "short".into(),
        image: "yakiniku".into(),
        ..Default::default()
    };
    assert!(poke_cell_height(&long) > poke_cell_height(&short) + 100.0);
    assert!(
        (poke_cell_height(&with_img) - poke_cell_height(&short) - 360.0).abs() < 0.01,
        "картинка добавляет 354+6"
    );
    assert!(
        poke_wrap(&long.text, POKE_BODY_W, POKE_BODY_SIZE, None).len() >= 2,
        "длинный текст переносится"
    );
}

#[test]
fn poke_body_and_reply_lines_do_not_autoshrink() {
    let p = prefabs();
    let tweet = PokeTweet {
        text: "Wide WWW text ".repeat(12),
        replies: vec![crate::poketter::ReplyView {
            text: "Wide WWW reply ".repeat(12),
            user: "fan".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let v = PokeView {
        tweets: vec![tweet],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 1200.0,
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let lines: Vec<_> = items
        .iter()
        .filter(|i| i.path == "poke/body" || i.path == "poke/reply")
        .collect();
    assert!(lines.len() > 2);
    assert!(lines
        .iter()
        .all(|i| matches!(&i.kind, Kind::Text { align, .. } if align & TEXT_NO_SHRINK != 0)));
}

#[test]
fn poke_measured_layout_and_scroll_share_line_breaks() {
    fn measure(s: &str, size: f32) -> f32 {
        s.chars().map(|c| if c == 'W' { size } else { size * 0.3 }).sum()
    }
    let p = prefabs();
    let tweet = PokeTweet {
        text: "WWWWWWWW words ".repeat(12),
        replies: vec![crate::poketter::ReplyView {
            text: "WWWWWWWW reply ".repeat(8),
            user: "fan".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 420.0,
        h: 450.0,
    };
    let view = |scroll| PokeView {
        tweets: vec![tweet.clone()],
        scroll,
        ..Default::default()
    };
    let layout = |v: &PokeView| {
        window_layout_dyn(
            &p,
            "Poketter",
            "P",
            r,
            &|_| None,
            &Dyn {
                poke: Some(v),
                poke_measure: Some(measure),
                ..Default::default()
            },
        )
        .0
    };
    let first = layout(&view(0.0));
    let clip = first.iter().find(|i| i.path == "poke").unwrap().rect;
    let height = poke_content_height_measured(std::slice::from_ref(&tweet), 0, clip.w, Some(measure));
    let items = layout(&view((height - clip.h).max(0.0)));
    for item in first
        .iter()
        .chain(&items)
        .filter(|i| i.path == "poke/body" || i.path == "poke/reply")
    {
        if let Kind::Text { text, size, .. } = &item.kind {
            assert!(measure(text, *size) <= item.rect.w + 0.01, "{text:?} {:?}", item.rect);
            assert!(item.rect.x + item.rect.w <= clip.x + clip.w + 0.01);
        }
    }
    assert!(
        items.iter().any(|i| i.path == "poke/sen"),
        "last cell reachable at scroll limit"
    );
}

#[test]
fn poke_photo_reserves_space_for_counts_replies_and_the_next_post() {
    let p = prefabs();
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 1024.0,
    };
    let post = PokeTweet {
        text: "First line\nSecond line\n\nLast line".into(),
        omote: true,
        rt: 39,
        fav: 991,
        replies: vec![crate::poketter::ReplyView {
            text: "Reply".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let older = PokeTweet {
        text: "Earlier post".into(),
        ..Default::default()
    };
    for app in ["Result", "Poketter"] {
        let mut view = PokeView {
            tweets: vec![post.clone(), older.clone()],
            day: 18,
            ..Default::default()
        };
        let layout = |v: &PokeView| window_layout_ex(&p, app, "", rect, &|_| None, None, None, None, Some(v), None).0;
        let plain = layout(&view);
        view.tweets[0].image = "tweet_selfie_cho_happy_002".into();
        for animated in [false, true] {
            if animated {
                view.anims.push(CellAnim::at(10.0, poke_text_len(&post.text), 1));
            }
            let items = layout(&view);
            let photo = items.iter().find(|i| i.path == "poke/image0").unwrap().rect;
            assert_eq!((photo.w, photo.h), (596.0, 354.0));
            for path in ["poke/rt", "poke/fav", "poke/date", "poke/reply", "poke/user"] {
                let position = |list: &[Item]| {
                    list.iter()
                        .filter(|i| i.path == path)
                        .nth(usize::from(path == "poke/user"))
                        .unwrap()
                        .rect
                };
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let post = PokeTweet {
        day: Some(30),
        text: "post".into(),
        ..Default::default()
    };
    let old = PokeTweet {
        day: Some(7),
        ..post.clone()
    };
    let mut v = PokeView {
        tweets: vec![post, old],
        day: 31,
        ..Default::default()
    };
    let layout = |v: &PokeView| window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(v), None);
    let (items, _) = layout(&v);
    let dates: Vec<_> = items
        .iter()
        .filter(|i| i.path == "poke/date")
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(dates, [String::from("????"), day_text(7, false)]);
    v.tweets[0].replies.push(crate::poketter::ReplyView {
        text: "art".into(),
        image: "'@_cab8d9_'".into(),
        ..Default::default()
    });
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 900.0,
    };
    for (name, w, h) in [
        ("'@00_900_00'", 550.0, 550.0 * 680.0 / 1024.0),
        ("'@0Amogi'", 550.0 * 633.0 / 1024.0, 550.0),
    ] {
        let reply = crate::poketter::ReplyView {
            text: "art".into(),
            ..Default::default()
        };
        let mut post = PokeTweet {
            text: "post".into(),
            replies: vec![reply],
            ..Default::default()
        };
        let base = poke_cell_height(&post);
        post.replies[0].image = name.into();
        assert!((poke_cell_height(&post) - base - h - 6.0).abs() < 0.01);
        let v = PokeView {
            tweets: vec![post],
            ..Default::default()
        };
        let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let clip = items.iter().find(|i| i.path == "poke").unwrap().rect;
        let rect = items.iter().find(|i| i.path == "poke/reply_image0_0").unwrap().rect;
        assert!((rect.w - w).abs() < 0.01 && (rect.h - h).abs() < 0.01, "{rect:?}");
        let hit = hits
            .iter()
            .find(|hit| hit.action == format!("poke:img:{name}"))
            .unwrap();
        assert_eq!(hit.rect, intersect(rect, clip));
    }
}

#[test]
fn poke_tweet_image_is_drawn_and_clickable() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let photo = PokeTweet {
        text: "photo".into(),
        image: "yakiniku".into(),
        ..Default::default()
    };
    let v = PokeView {
        tweets: vec![photo],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let img = items.iter().find(|i| i.path == "poke/image0").expect("картинка твита");
    assert!(matches!(&img.kind, Kind::Image { sprite: Some(s), .. } if s.png == "pics/yakiniku.png"));
    assert!(hits.iter().any(|h| h.action == "poke:img:yakiniku"));
    let mv = PokeTweet {
        text: "mv".into(),
        image: "MV_thumbnail".into(),
        ..Default::default()
    };
    let v = PokeView {
        tweets: vec![mv],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "pics/MV_thumbnail.png")));
    assert!(
        hits.iter().any(|h| h.action == "poke:mv"),
        "MV_thumbnail запускает ролик"
    );
}

#[test]
fn poketter_reply_avatars_are_available_in_scene_assets() {
    let replies = crate::master::krep();
    let explicit = replies
        .0
        .iter()
        .map(|r| r.str("IconId"))
        .filter(|id| !id.is_empty() && *id != "N/A");
    for id in SUTEAKA_ICONS.into_iter().chain(explicit) {
        let path = format!("assets/scene/{id}.png");
        let bytes = std::fs::read(&path).unwrap_or_else(|err| panic!("{path}: {err}"));
        image::load_from_memory(&bytes).unwrap_or_else(|err| panic!("{path}: {err}"));
    }
}

#[test]
fn poke_reply_uses_kusorep_2d_metrics_name_and_colors() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 700.0,
    };
    let long = "ответ на твит ".repeat(16);
    let tweet = PokeTweet {
        text: "tweet".into(),
        replies: vec![
            crate::poketter::ReplyView {
                text: long.clone(),
                user: "fan".into(),
                ..Default::default()
            },
            crate::poketter::ReplyView {
                text: "short".into(),
                user: "N/A".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let v = PokeView {
        tweets: vec![tweet.clone()],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let rep = items
        .iter()
        .find(|i| {
            i.path == "poke/reply" && matches!(&i.kind, Kind::Text { text, .. } if text.starts_with("ответ на твит"))
        })
        .expect("текст ответа");
    match &rep.kind {
        Kind::Text { size, color, .. } => {
            assert_eq!(*size, POKE_REPLY_SIZE, "KusoRep2DPrefab.Body2D: 180 → 18 px");
            assert_eq!(*color, POKE_REPLY_BODY_COLOR, "цвет Body2D");
        }
        k => panic!("{k:?}"),
    }
    let from = sys_text("From").unwrap_or_else(|| "from".into());
    let user = items
        .iter()
        .find(|i| i.path == "poke/reply_user")
        .expect("имя автора ответа");
    match &user.kind {
        Kind::Text { text, size, color, .. } => {
            assert_eq!(text, &format!("{from} fan"), "`SystemTextType.From` на языке игрока");
            assert_eq!(*size, 20.0, "UserName2D 200 → 20");
            assert_eq!(*color, POKE_REPLY_USER_COLOR);
        }
        k => panic!("{k:?}"),
    }

    assert!(
        (poke_reply_height(&long, "fan", 566.0, None) - poke_reply_height(&long, "N/A", 566.0, None) - 30.0).abs()
            < 0.01
    );
    assert!(
        poke_cell_height(&tweet)
            > poke_cell_height(&PokeTweet {
                text: "tweet".into(),
                replies: vec![
                    crate::poketter::ReplyView {
                        text: long,
                        user: "N/A".into(),
                        ..Default::default()
                    },
                    crate::poketter::ReplyView {
                        text: "short".into(),
                        user: "N/A".into(),
                        ..Default::default()
                    }
                ],
                ..Default::default()
            })
    );

    let arrow = items
        .iter()
        .find(|i| i.path == "poke/reply_arrow")
        .expect("стрелка ответа");
    match &arrow.kind {
        Kind::Image { sprite: Some(s), .. } => assert!(
            std::path::Path::new(&format!("assets/scene/{}", s.png)).exists(),
            "нет спрайта {}",
            s.png
        ),
        k => panic!("{k:?}"),
    }

    let reply_icon = items
        .iter()
        .find(|i| i.path == "poke/reply_icon")
        .expect("иконка ответа");
    match &reply_icon.kind {
        Kind::Image { sprite: Some(s), .. } => {
            assert!(s.png.starts_with("icon_kusoripu"), "у фаната чужая аватарка {}", s.png)
        }
        k => panic!("{k:?}"),
    }
}

#[test]
fn poke_buzz_uses_fav_pivot_and_feed_stays_inside_clip() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 100.0,
        w: 759.0,
        h: 556.0,
    };
    let tweet = PokeTweet {
        text: "short".into(),
        ..Default::default()
    };
    let v = PokeView {
        tweets: vec![tweet],
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let body = items.iter().find(|i| i.path == "poke/body").expect("текст твита").rect;
    let fav = items
        .iter()
        .find(|i| i.path == "poke/fav_icon")
        .expect("звезда Fav")
        .rect;
    let num = items.iter().find(|i| i.path == "poke/fav").expect("число Fav").rect;

    assert!(
        (fav.x - (body.x + 213.0)).abs() < 0.01,
        "FavIcon x: {:?} / body {:?}",
        fav,
        body
    );
    assert!(
        (num.x - (body.x + 213.0 + 40.83)).abs() < 0.01,
        "FavNumber x: {:?}",
        num
    );

    let clip = items.iter().find(|i| i.path == "poke").expect("маска").rect;
    assert!(
        (body.x - (clip.x + 20.0 + POKE_TEXT_X)).abs() < 0.01,
        "текст Body от левого края `Body` (63), а не от `anchoredPosition` 113: {:?} / {:?}",
        body,
        clip
    );
    for it in items.iter().filter(|i| i.path.starts_with("poke/")) {
        assert!(
            it.rect.x >= clip.x - 0.01 && it.rect.x + it.rect.w <= clip.x + clip.w + 0.01,
            "{} вне маски: {:?} / {:?}",
            it.path,
            it.rect,
            clip
        );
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
                    assert!(
                        crate::commands::choose_command(&ab.action, st, false).is_some(),
                        "{}: действие `{}` без команды",
                        n.name,
                        ab.action
                    );
                }
            }
            walk(&n.children, st);
        }
    }
    for app in p.apps.values() {
        walk(&app.tree, &st);
    }

    let (_, hits) = window_layout(
        &p,
        "Ideon_taiki",
        "t",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 900.0,
            h: 700.0,
        },
        &|_| None,
    );
    assert!(
        hits.iter().any(|h| h.action == "ideon:start"),
        "нет клика по кнопке `start` окна Ideon: {:?}",
        hits
    );
    assert!(
        hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0),
        "мелкие хитбоксы: {hits:?}"
    );
}

#[test]
fn poke_paging_is_50_then_10() {
    let tweets: Vec<PokeTweet> = (0..65)
        .map(|i| PokeTweet {
            text: format!("tweet {i}"),
            ..Default::default()
        })
        .collect();
    assert_eq!(poke_range(65, 0), 0..50);
    assert_eq!(poke_range(65, 1), 10..60);
    assert_eq!(poke_range(65, 2), 15..65);
    assert_eq!(poke_content_height(&tweets, 1), poke_content_height(&tweets, 0));

    assert_eq!(tweets[0].text, "tweet 0");
}

#[test]
fn poketter_scrolls_to_last_tweet_inside_clip() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let tweets: Vec<PokeTweet> = (0..20)
        .map(|i| PokeTweet {
            text: format!("tweet {i}"),
            ..Default::default()
        })
        .collect();
    let v = PokeView {
        tweets: tweets.clone(),
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert!(
        !items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "tweet 19")),
        "в начале последнего твита не видно"
    );
    let total = poke_content_height(&tweets, 0);
    let v = PokeView {
        tweets,
        day: 3,
        scroll: (total - 300.0).max(0.0),
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    let texts: Vec<&str> = items
        .iter()
        .filter_map(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let m = items.iter().find(|i| i.path == "poke").unwrap();
    assert!(
        texts.contains(&"tweet 19"),
        "доскроллили до последнего твита: {texts:?} total={total} scroll={} clip={:?}",
        (total - 300.0).max(0.0),
        m.rect
    );
    let m = items.iter().find(|i| i.path == "poke").unwrap();
    for i in items.iter().filter(|i| i.path.starts_with("poke/")) {
        assert!(
            i.rect.x < m.rect.x + m.rect.w && i.rect.x + i.rect.w > m.rect.x,
            "{} в клипе",
            i.path
        );
    }
}

#[test]
fn poke_paging_renders_first_page_then_loads_ten() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 100000.0,
    };
    let tweets: Vec<PokeTweet> = (0..65)
        .map(|i| PokeTweet {
            text: format!("tweet {i}"),
            ..Default::default()
        })
        .collect();
    let v = PokeView {
        tweets: tweets.clone(),
        day: 3,
        scroll: 0.0,
        extra: 0,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert_eq!(items.iter().filter(|i| i.path == "poke/user").count(), 50);
    let v = PokeView {
        tweets,
        day: 3,
        scroll: 0.0,
        extra: 1,
        clip_bottom: 0.0,
        ..Default::default()
    };
    let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
    assert_eq!(items.iter().filter(|i| i.path == "poke/user").count(), 50);
    for (body, visible) in [
        ("tweet 0", false),
        ("tweet 10", true),
        ("tweet 59", true),
        ("tweet 60", false),
    ] {
        assert_eq!(
            items
                .iter()
                .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == body)),
            visible
        );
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
    assert!(!draw_list(&roots, Some("Bios"))
        .iter()
        .any(|i| i.path.ends_with("/Bios/nso")));
}

#[test]
fn bios_scene_has_boot_screens() {
    let mut roots = bios_scene();
    for n in ["Login", "Caution", "ChooseUser"] {
        set_active(&mut roots, n, true);
        set_alpha(&mut roots, n, 1.0);
    }
    let login = draw_list(&roots, Some("Login"));
    assert!(
        login
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Data1")),
        "слоты выбора пользователя"
    );
    assert!(
        login.iter().any(|i| i.path.ends_with("/OK")),
        "кнопка OK предупреждения"
    );
    assert!(
        login
            .iter()
            .filter(|i| i.path.contains("/Caution"))
            .all(|i| i.alpha > 0.99),
        "экран входа виден"
    );
    let bios = draw_list(&roots, Some("Bios"));
    assert!(bios
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("Booting"))));
    assert!(!draw_list(&roots, Some("Splash")).is_empty());
}

#[test]
fn egosa_search_then_fade_then_scroll() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 700.0,
        h: 400.0,
    };
    let lines = vec!["результат".to_owned(); 10];
    let layout = |ms, scroll| {
        window_layout_dyn(
            &p,
            "EgosaResult",
            "E",
            r,
            &|_| None,
            &Dyn {
                lines: Some(&lines),
                egosa_ms: Some(ms),
                scroll,
                ..Default::default()
            },
        )
        .0
    };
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
        followers: 500,
        day: 25,
        day_part: 0,
        horror: true,
        last_haishin_cmd: None,
        hint_pr5: false,
    };
    let mut rolls = [0, 31].into_iter();
    let (_, icons) = crate::egosa::page_with_icons(&crate::master::egosa(), crate::stream::Lang::En, &ctx, &mut |n| {
        assert_eq!(n, 32);
        rolls.next().unwrap()
    });
    assert_eq!(rolls.next(), None);
    assert_eq!(icons, ["icon_kusoripu32.png", "icon_kusoripu_black.png"]);
    let area = Rect {
        x: 0.0,
        y: 0.0,
        w: 600.0,
        h: 400.0,
    };
    for scroll in [0.0, 42.0] {
        let mut items = vec![];
        egosa_items(&["same".into(), "same".into()], area, scroll, &mut items);
        apply_egosa_icons(&mut items, &icons);
        let drawn: Vec<_> = items
            .iter()
            .filter(|i| i.path == "list/icon")
            .map(|i| &i.sprite().unwrap().png)
            .collect();
        assert_eq!(drawn, icons.iter().collect::<Vec<_>>());
        assert!(items.iter().any(
            |i| matches!(&i.kind, Kind::Text { color, .. } if *color == [20.0/255.0, 3.0/255.0, 166.0/255.0, 1.0])
        ));
    }
}

#[test]
fn egosa_window_lists_search_results() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 700.0,
        h: 400.0,
    };
    let lines = vec!["first result".to_string(), "second result".to_string()];
    let (items, _) = window_layout_ex(
        &p,
        "EgosaResult",
        "E",
        r,
        &|_| None,
        None,
        None,
        None,
        None,
        Some(&lines),
    );
    let y = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap_or_else(|| panic!("{t}"))
            .rect
            .y
    };
    assert!(y("first result") > y("second result"), "результаты идут сверху вниз");
    let search = sys_text("Search_egosa").unwrap();
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &search)),
        "строка поиска `Search_egosa` на языке игрока"
    );
    assert_eq!(
        items.iter().filter(|i| i.path == "list/icon").count(),
        2,
        "у каждой строки иконка `EgosaPrefab2D`"
    );
    assert_eq!(items.iter().filter(|i| i.path == "list/text").count(), 2);
    assert!(
        !items.iter().any(|i| i.path.contains("musimegane")),
        "лупа скрыта после анимации"
    );
}

#[test]
fn crash_mail_windows_preserve_prefab_text_and_register_one_hit() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 512.0,
        h: 363.0,
    };
    for app in ["CrashMail", "CrashNakami", "CrashMail"] {
        let (items, hits) = window_layout(&p, app, app, r, &|_| None);
        let mut crash = hits.iter().filter(|h| h.action.starts_with("crash:"));
        let hit = crash.next().unwrap();
        assert_eq!(hit.action, format!("crash:{app}"));
        assert!(crash.next().is_none());
        assert!(hit.rect.w > 10.0 && hit.rect.h > 10.0);
        let check = |suffix: &str| {
            let name = suffix.rsplit('/').next().unwrap();
            let node = p.apps[app]
                .tree
                .iter()
                .find_map(|root| find_by_name(root, name))
                .unwrap();
            let expected = &node.tmp.as_ref().unwrap().text.replace("\\n", "\n");
            assert!(!expected.is_empty());
            assert!(
                items.iter().any(|i| i.path.ends_with(suffix)
                    && matches!(
                        &i.kind,
                        Kind::Text { text, .. } if text == expected
                    )),
                "{app}: {suffix}"
            );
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
    let r = Rect {
        x: 0.,
        y: 0.,
        w: 500.,
        h: 535.,
    };
    let mut deck = crate::dinder::Deck::new(crate::dinder::card_files(), &mut |_| 0).unwrap();
    let next = deck.shown[1].clone();
    assert!(deck.reject_at(0));
    assert!(!deck.reject_at(400));
    let view = deck.frame(410, &mut |_| 0);
    let (items, hits) = window_layout_dyn(
        &p,
        "Dinder",
        "",
        r,
        &|_| None,
        &Dyn {
            dinder: Some(&view),
            ..Default::default()
        },
    );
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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 500.0,
        h: 535.0,
    };
    let v = DinderView {
        front: "card_a.png".into(),
        ..Default::default()
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Dinder",
        "D",
        r,
        &|_| None,
        &Dyn {
            dinder: Some(&v),
            ..Default::default()
        },
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tinder/card_a.png")),
        "карточка рисуется"
    );
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(
        acts.contains(&"dinder:nope") && acts.contains(&"dinder:like"),
        "{acts:?}"
    );
    let v2 = DinderView { chosen: true, ..v };
    let (_, hits2) = window_layout_dyn(
        &p,
        "Dinder",
        "D",
        r,
        &|_| None,
        &Dyn {
            dinder: Some(&v2),
            ..Default::default()
        },
    );
    assert!(
        !hits2.iter().any(|h| h.action.starts_with("dinder:")),
        "после лайка кнопок Nope/Like нет"
    );
}

#[test]
fn manual_subtitle_plate_tracks_visible_lines_and_disappears_on_rewind() {
    let p = prefabs();
    let r = Rect {
        x: 240.,
        y: -50.,
        w: 1440.,
        h: 1130.,
    };
    for (text, ended, rows) in [
        ("", false, 0),
        ("Привет!", false, 1),
        ("один\nдва\nтри", false, 3),
        ("конец", true, 0),
    ] {
        let view = ManualView {
            subtitle: text.into(),
            ended,
            ..Default::default()
        };
        let items = window_layout_dyn(
            &p,
            "ManualHaishin",
            "",
            r,
            &|_| None,
            &Dyn {
                manual: Some(&view),
                ..Default::default()
            },
        )
        .0;
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku"));
        assert_eq!(plate.is_some(), rows != 0);
        let Some(plate) = plate else { continue };
        assert_eq!(plate.sprite().unwrap().png, "__solid");
        let video = items.iter().find(|i| i.path.ends_with("/eizo/tenArea")).unwrap().rect;
        let label = items
            .iter()
            .find(|i| i.path.ends_with("/jimaku/Text (TMP)"))
            .unwrap()
            .rect;
        assert_eq!(plate.rect.h, 30. * rows as f32 + 20.);
        assert!(plate.rect.w <= video.w && plate.rect.y >= video.y - 2.);
        assert!(label.w > 0. && label.x == plate.rect.x + 30. && label.w == plate.rect.w - 60.);
    }
}

#[test]
fn manual_window_shows_rows_anim_frame_and_panes() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 680.0,
        h: 720.0,
    };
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
    let (items, hits) = window_layout_dyn(
        &p,
        "ManualHaishin",
        "M",
        r,
        &|_| None,
        &Dyn {
            manual: Some(&v),
            ..Default::default()
        },
    );
    assert!(!hits
        .iter()
        .any(|h| matches!(h.action.as_str(), "win:min" | "win:max" | "win:grab")));
    assert!(hits.iter().any(|h| h.action == "win:close"));
    assert!(!items.iter().any(|i| i
        .path
        .split('/')
        .any(|p| matches!(p, "Button_Minimize" | "Button_Maximize"))));
    assert!(
        items.iter().any(|i| i.path.ends_with("/tenArea")
            && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_cho_su_000.png"))),
        "кадр анимации в tenArea"
    );
    assert!(
        items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("hi"))),
        "строка ввода"
    );
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"mh:sel:0") && acts.contains(&"mh:cat:0"), "{acts:?}");
    let mut v2 = v.clone();
    v2.pane = ManualPane::Categories;
    let (items2, hits2) = window_layout_dyn(
        &p,
        "ManualHaishin",
        "M",
        r,
        &|_| None,
        &Dyn {
            manual: Some(&v2),
            ..Default::default()
        },
    );
    assert!(
        items2
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Normal")),
        "подпись категории"
    );
    let acts2: Vec<&str> = hits2.iter().map(|h| h.action.as_str()).collect();
    assert!(
        acts2.contains(&"mh:catid:0") && acts2.contains(&"mh:hist") && acts2.contains(&"mh:ret"),
        "{acts2:?}"
    );
    let mut v3 = v.clone();
    v3.pane = ManualPane::Keys;
    v3.keys = vec!["stream_cho_su".into()];
    let (_, hits3) = window_layout_dyn(
        &p,
        "ManualHaishin",
        "M",
        r,
        &|_| None,
        &Dyn {
            manual: Some(&v3),
            ..Default::default()
        },
    );
    let acts3: Vec<&str> = hits3.iter().map(|h| h.action.as_str()).collect();
    assert!(acts3.contains(&"mh:key:0") && acts3.contains(&"mh:close"), "{acts3:?}");

    let mut v4 = v.clone();
    v4.ended = true;
    let (items4, _) = window_layout_dyn(
        &p,
        "ManualHaishin",
        "M",
        r,
        &|_| None,
        &Dyn {
            manual: Some(&v4),
            ..Default::default()
        },
    );
    assert!(!items4.iter().any(|i| i.path.ends_with("/tenArea")), "аниматор скрыт");
    assert!(
        items4.iter().any(|i| i.path.ends_with("/EndCard")
            && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "stream_cho_end.png")),
        "EndCard"
    );
}

#[test]
fn keijiban_window_lists_replies() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 880.0,
    };
    let mut v = KeijibanView {
        title: "Thread title".into(),
        input: "draft".into(),
        replies: vec![
            (1, "anon".into(), "first reply".into()),
            (2, "anon".into(), "second reply".into()),
        ],
        read_only: false,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "Keijiban",
        "K",
        r,
        &|_| None,
        &Dyn {
            keijiban: Some(&v),
            ..Default::default()
        },
    );
    let y = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap_or_else(|| panic!("{t}"))
            .rect
            .y
    };
    assert!(y("first reply") > y("second reply"), "ответы сверху вниз");
    y("Thread title");
    assert!(items
        .iter()
        .any(|i| i.path.contains("/InputText") && matches!(&i.kind, Kind::Text { text, .. } if text == "draft")));
    v.input.clear();
    let (sent, _) = window_layout_dyn(
        &p,
        "Keijiban",
        "K",
        r,
        &|_| None,
        &Dyn {
            keijiban: Some(&v),
            ..Default::default()
        },
    );
    assert!(!sent
        .iter()
        .any(|i| i.path.contains("/InputText") && matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty())));
    assert!(
        !items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("顔がいい"))),
        "плейсхолдер треда заменён"
    );
}

#[test]
fn pill_window_shows_card_and_action_buttons() {
    let p = prefabs();

    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 810.0,
        h: 400.0,
    };
    let v = PillView {
        headers: ["H0".into(), "H1".into(), "H2".into(), "H3".into(), "H4".into()],
        values: ["V0".into(), "V1".into(), "V2".into(), "V3".into(), "V4".into()],
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "PillDypass",
        "P",
        r,
        &|_| None,
        &Dyn {
            pill: Some(&v),
            ..Default::default()
        },
    );
    for t in ["H0", "V0", "H2", "V2", "H3", "V3", "H4", "V4"] {
        assert!(
            items
                .iter()
                .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)),
            "{t}"
        );
    }

    for t in ["H1", "V1"] {
        assert!(
            !items
                .iter()
                .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)),
            "{t} скрыта префабом"
        );
    }
    let card = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap()
            .rect
    };
    let (h0, v0) = (card("H0"), card("V0"));

    assert!(h0.y > v0.y, "подпись над значением");
    assert!((h0.x - v0.x).abs() < 0.01 && (h0.w - 410.0).abs() < 0.01, "{h0:?}");

    for i in items.iter().filter(|i| i.path.contains("/yakjoo/")) {
        assert!(
            i.rect.x >= h0.x - 0.01 && i.rect.x + i.rect.w <= h0.x + 410.01,
            "{} {:?}",
            i.path,
            i.rect
        );
    }
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(
        acts.contains(&"OkusuriDaypassModerate") && acts.contains(&"OkusuriDaypassOverdose"),
        "{acts:?}"
    );
}

#[test]
fn keijiban_post_layout_matches_prefab() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 880.0,
    };
    let long = "очень длинный ответ на пост ".repeat(12);
    let v = KeijibanView {
        title: "Заголовок треда".into(),
        input: String::new(),
        replies: vec![(1, "anon".into(), long), (2, "anon".into(), "короткий".into())],
        read_only: false,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "Keijiban",
        "K",
        r,
        &|_| None,
        &Dyn {
            keijiban: Some(&v),
            ..Default::default()
        },
    );
    let get = |suffix: &str| {
        items
            .iter()
            .find(|i| i.path.ends_with(suffix))
            .unwrap_or_else(|| panic!("{suffix}"))
    };
    let title = get("/title/0").rect;
    let no1 = get("/res1/no");
    let handle1 = get("/res1/handle");
    let lines: Vec<&Item> = items.iter().filter(|i| i.path.contains("/res1/line")).collect();
    assert!(lines.len() > 1, "длинный ответ переносится: {}", lines.len());

    assert!(title.y > lines[0].rect.y && title.y > no1.rect.y, "заголовок сверху");
    assert!(
        (no1.rect.x - title.x).abs() < 0.01,
        "номер у левого края: {:?} / {:?}",
        no1.rect,
        title
    );
    assert!((handle1.rect.x - (title.x + 60.0)).abs() < 0.01, "имя на +60 px");
    assert_eq!(
        match &no1.kind {
            Kind::Text { text, .. } => text.as_str(),
            _ => "",
        },
        "1："
    );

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
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 880.0,
    };
    let replies: Vec<(i64, String, String)> = (1..=12)
        .map(|n| (n as i64, "anon".into(), format!("ответ {n}")))
        .collect();
    let v = KeijibanView {
        title: "Тред".into(),
        input: String::new(),
        replies,
        read_only: false,
    };
    let layout = |scroll: f32| {
        window_layout_dyn(
            &p,
            "Keijiban",
            "K",
            r,
            &|_| None,
            &Dyn {
                keijiban: Some(&v),
                scroll,
                ..Default::default()
            },
        )
        .0
    };
    let base = layout(0.0);
    let title_y = |items: &[Item]| items.iter().find(|i| i.path.ends_with("/title/0")).unwrap().rect.y;
    let y0 = title_y(&base);
    assert!(!base.iter().any(|i| i.path.contains("/res12/")), "низ треда обрезан");

    let y1 = title_y(&layout(100.0));
    assert!((y1 - y0 - 100.0).abs() < 0.01, "{y0} → {y1}");

    let end = layout(1e6);
    let half = window_layout_dyn(
        &p,
        "Keijiban",
        "K",
        r,
        &|_| None,
        &Dyn {
            keijiban: Some(&v),
            thread_progress: Some(0.5),
            ..Default::default()
        },
    )
    .0;
    assert!((title_y(&half) - y0 - (title_y(&end) - y0) * 0.25).abs() < 0.01);
    assert!(
        end.iter().any(|i| i.path.contains("/res12/")),
        "последний ответ после прокрутки"
    );
}

#[test]
fn keijiban_title_and_endings_layout() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1000.0,
        h: 880.0,
    };

    let long_title =
        "Очень длинный заголовок треда, который точно не помещается в одну строку и должен переноситься. ".repeat(3);
    let v = KeijibanView {
        title: long_title,
        input: "draft".into(),
        replies: vec![(1, "anon".into(), "ответ".into())],
        read_only: true,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "Keijiban",
        "K",
        r,
        &|_| None,
        &Dyn {
            keijiban: Some(&v),
            ..Default::default()
        },
    );
    let title: Vec<&Item> = items.iter().filter(|i| i.path.contains("/title/")).collect();
    assert_eq!(title.len(), 2, "в высоту 60 px влезают две строки");
    for l in &title {
        assert!(l.rect.w <= r.w && l.rect.x + l.rect.w <= r.x + r.w, "{:?}", l.rect);
    }

    assert!(
        !items.iter().any(|i| i.path.contains("/ButtonRoot")),
        "кнопки скрыты в режиме только для чтения"
    );
}

#[test]
fn inran_and_needy_action_buttons_are_wired() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 578.0,
        h: 321.0,
    };
    let label = act_title("PlayMakeLove").unwrap();

    let (items, hits) = window_layout(&p, "AsobuLust", "A", r, &|_| None);
    assert_eq!(hits.iter().filter(|h| h.action == "ending:Lust").count(), 3);
    assert_eq!(
        items
            .iter()
            .filter(|i| matches!(&i.kind, Kind::Text { text, .. } if *text == label))
            .count(),
        3,
        "подпись `CommandTitle(PlayMakeLove)`"
    );

    let (items, hits) = window_layout(&p, "AsobuNeedy", "A", r, &|_| None);
    assert_eq!(hits.iter().filter(|h| h.action == "ending:Needy").count(), 3);
    assert!(
        !hits.iter().any(|h| h.action == "-1" || h.action == "None"),
        "заглушки без действия не кликаются"
    );
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if *text == label)));
}

#[test]
fn window_frame_has_close_and_minimize_buttons() {
    let p = prefabs();
    let (_, hits) = window_layout(
        &p,
        "Internet",
        "I",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 500.0,
        },
        &|_| None,
    );
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(
        acts.contains(&"win:close") && acts.contains(&"win:min") && acts.contains(&"win:grab"),
        "{acts:?}"
    );
}

#[test]
fn window_close_button_wins_over_2d_drag_grabber() {
    let p = prefabs();
    let (_, hits) = window_layout(
        &p,
        "Jine",
        "J",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 620.0,
            h: 680.0,
        },
        &|_| None,
    );
    let close = hits.iter().find(|h| h.action == "win:close").expect("крестик Jine");
    let (cx, cy) = (close.rect.x + close.rect.w / 2.0, close.rect.y + close.rect.h / 2.0);
    let picked = hits
        .iter()
        .rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h);
    assert_eq!(
        picked.map(|h| h.action.as_str()),
        Some("win:close"),
        "клик по центру крестика закрывает окно"
    );
    assert!(
        hits.iter().any(|h| h.action == "win:grab"),
        "шапка всё ещё таскает окно"
    );

    let (hx, hy) = (close.rect.x - 120.0, close.rect.y + close.rect.h / 2.0);
    let drag = hits
        .iter()
        .rfind(|h| hx >= h.rect.x && hx <= h.rect.x + h.rect.w && hy >= h.rect.y && hy <= h.rect.y + h.rect.h);
    assert_eq!(
        drag.map(|h| h.action.as_str()),
        Some("win:grab"),
        "пустая шапка таскает окно"
    );
}

#[test]
fn window_3d_frame_buttons_win_over_header_grab() {
    let p = prefabs();
    let (_, hits) = window_layout(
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
    );
    let center = |act: &str| {
        let b = hits
            .iter()
            .find(|h| h.action == act)
            .unwrap_or_else(|| panic!("нет хита {act}"));
        (b.rect.x + b.rect.w / 2.0, b.rect.y + b.rect.h / 2.0)
    };
    for act in ["win:close", "win:min", "win:max"] {
        let (cx, cy) = center(act);
        let picked = hits
            .iter()
            .rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h);
        assert_eq!(
            picked.map(|h| h.action.as_str()),
            Some(act),
            "клик по центру {act} достаётся кнопке, а не хвату шапки"
        );
    }

    let (hx, hy) = {
        let c = center("win:close");
        (c.0 - 120.0, c.1)
    };
    let drag = hits
        .iter()
        .rfind(|h| hx >= h.rect.x && hx <= h.rect.x + h.rect.w && hy >= h.rect.y && hy <= h.rect.y + h.rect.h);
    assert_eq!(
        drag.map(|h| h.action.as_str()),
        Some("win:grab"),
        "пустая шапка таскает окно"
    );
}

#[test]
fn uncontrolled_group_keeps_child_sizes_and_alignment() {
    let l = Layout {
        vertical: true,
        pad: [0.0; 4],
        spacing: 10.0,
        align: 1,
        control_w: false,
        control_h: false,
        expand_w: true,
        expand_h: true,
    };
    let v = layout_slots(
        &l,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 500.0,
            h: 400.0,
        },
        &[[200.0, 60.0], [200.0, 60.0]],
    );
    assert_eq!((v[0].w, v[0].h), (200.0, 60.0), "свой размер");
    assert_eq!(v[0].x, 150.0, "по центру горизонтали");
    assert_eq!(v[0].y, 340.0, "стопка прижата кверху");
    assert_eq!(v[1].y, 270.0, "шаг = высота + отступ");
    let mid = Layout { align: 4, ..l };
    let m = layout_slots(
        &mid,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 500.0,
            h: 400.0,
        },
        &[[200.0, 60.0], [200.0, 60.0]],
    );
    assert_eq!(m[0].y, 400.0 - (400.0 - 130.0) / 2.0 - 60.0, "по центру вертикали");
}

#[test]
fn internet_window_labels_stay_inside() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 595.0,
        h: 622.0,
    };
    let (items, _) = window_layout(&p, "Internet", "I", r, &|_| None);

    let t = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "SNS"))
        .expect("подпись");
    assert!(
        t.rect.x >= r.x && t.rect.x + t.rect.w <= r.x + r.w + 1.0,
        "{:?} вне окна {:?}",
        t.rect,
        r
    );
}

#[test]
fn internet_nested_action_hints_show_on_shortcuts() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 595.0,
        h: 622.0,
    };
    for (action, shortcut, target) in [
        ("Internet2ch", "ShortcutPrefab (3)", "open:Keijiban"),
        ("InternetDeai", "ShortcutPrefab (4)", "open:Dinder"),
    ] {
        let hinted = [action.to_string()];
        let (items, hits) = window_layout_dyn(
            &p,
            "Internet",
            "I",
            r,
            &|_| None,
            &Dyn {
                hinted: Some(&hinted),
                ..Default::default()
            },
        );
        let badges: Vec<_> = items
            .iter()
            .filter(|i| i.path.contains("/List/") && i.path.ends_with("/Badge"))
            .collect();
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
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 595.0,
        h: 622.0,
    };
    let (items, hits) = window_layout(&p, "Internet", "I", r, &|_| None);
    let by = |suffix: &str| -> Vec<&Item> {
        items
            .iter()
            .filter(|i| i.path.contains("/content/") && i.path.ends_with(suffix))
            .collect()
    };

    let base = by("/BG/Base");
    assert_eq!(base.len(), 1);
    assert!(
        base[0].rect.w > r.w - 40.0 && base[0].rect.h > r.h - 100.0,
        "{:?}",
        base[0].rect
    );

    let logo = by("/Base/Title")[0].rect;
    let labels: Vec<&Item> = items
        .iter()
        .filter(|i| i.path.contains("/List/ShortcutPrefab") && i.path.ends_with("/Text (TMP)"))
        .collect();
    assert_eq!(labels.len(), 5);

    let ys: Vec<f32> = labels.iter().map(|l| l.rect.y).collect();
    assert!(
        ys.windows(2).all(|w| (w[0] - w[1] - (61.373505 + 10.0)).abs() < 0.5),
        "{ys:?}"
    );
    assert!(
        labels[0].rect.y + labels[0].rect.h <= logo.y + 1.0,
        "список не залезает на логотип: {:?} / {:?}",
        labels[0].rect,
        logo
    );

    for i in items.iter().filter(|i| i.path.contains("/List/")) {
        assert!(
            i.rect.x >= r.x - 1.0
                && i.rect.x + i.rect.w <= r.x + r.w + 1.0
                && i.rect.y >= r.y - 1.0
                && i.rect.y + i.rect.h <= r.y + r.h + 1.0,
            "{} {:?} вне окна",
            i.path,
            i.rect
        );
    }

    let texts: Vec<String> = labels
        .iter()
        .map(|l| match &l.kind {
            Kind::Text { text, .. } => text.clone(),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(
        texts,
        vec![
            act_title("InternetPoketter").unwrap(),
            act_title("InternetPoketterEgosa").unwrap(),
            act_title("InternetYoutube").unwrap(),
            app_title("Keijiban").unwrap(),
            app_title("Dinder").unwrap()
        ]
    );
    assert_eq!(texts[3], "けいじばん");
    assert_eq!(app_title("Internet").unwrap(), "いんたーねっと");

    assert!(!items
        .iter()
        .any(|i| i.path.contains("/List/") && i.path.ends_with("/Badge")));
    let hinted = ["InternetPoketterEgosa".to_string()];
    let (hi, _) = window_layout_dyn(
        &p,
        "Internet",
        "I",
        r,
        &|_| None,
        &Dyn {
            hinted: Some(&hinted),
            ..Default::default()
        },
    );
    let badges: Vec<&Item> = hi
        .iter()
        .filter(|i| i.path.ends_with("/Badge") && i.path.contains("/List/"))
        .collect();
    assert_eq!(badges.len(), 1);
    assert!(badges[0].path.contains("ShortcutPrefab (1)/"), "{}", badges[0].path);

    assert!(items
        .iter()
        .any(|i| i.path.ends_with("/Line")
            && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "__solid")));

    let acts: Vec<&str> = hits
        .iter()
        .map(|h| h.action.as_str())
        .filter(|a| !a.starts_with("win:"))
        .collect();
    assert_eq!(
        acts,
        [
            "InternetPoketter",
            "InternetPoketterEgosa",
            "InternetYoutube",
            "open:Keijiban",
            "open:Dinder"
        ]
    );
    let open = hits.iter().find(|h| h.action == "open:Keijiban").unwrap();
    let lab = labels[3];
    assert!(
        open.rect.y <= lab.rect.y + lab.rect.h && open.rect.y + open.rect.h >= lab.rect.y,
        "{:?} vs {:?}",
        open.rect,
        lab.rect
    );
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
    let used: Vec<&str> = list
        .iter()
        .filter_map(|i| match &i.kind {
            Kind::Image { sprite: Some(s), .. } => s.png.strip_prefix("../tex/"),
            _ => None,
        })
        .collect();
    for f in frames {
        assert!(used.contains(&f), "{f} не подставлен: {used:?}");
    }
    assert!(!chance_effect(&mut roots, "Nope", None));
}

#[test]
fn webcam_window_shows_ame_frame() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 716.0,
        h: 508.0,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "Webcam",
        "W",
        r,
        &|_| None,
        &Dyn {
            webcam: Some("stream_ame_idle_normal_004_2.png"),
            ..Default::default()
        },
    );
    assert!(
        items.iter().any(|i| matches!(
            &i.kind,
            Kind::Image { sprite: Some(s), .. } if s.png == "../tex/stream_ame_idle_normal_004_2.png"
        )),
        "кадр Аме в окне"
    );
    assert!(
        !items.iter().any(|i| i.path.ends_with("/BG_screensaver")),
        "заставка скрыта"
    );

    let (side, _) = window_layout_dyn(
        &p,
        "Webcam",
        "W",
        r,
        &|_| None,
        &Dyn {
            webcam: Some("stream_ame_hair_side_000.png"),
            ..Default::default()
        },
    );
    let ame = side
        .iter()
        .find(|i| {
            matches!(
                &i.kind,
                Kind::Image { sprite: Some(s), .. } if s.png == "../tex/stream_ame_hair_side_000.png"
            )
        })
        .expect("кадр hair_side")
        .rect;
    assert!(
        ame.x >= r.x && ame.x + ame.w <= r.x + r.w && ame.y >= r.y && ame.y + ame.h <= r.y + r.h,
        "hair_side вылезает за окно: {ame:?} / {r:?}"
    );
}

#[test]
fn webcam_ame_and_bg_follow_set_image_scale() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 716.0,
        h: 508.0,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Webcam",
        "W",
        r,
        &|_| None,
        &Dyn {
            webcam: Some("stream_ame_idle_normal_004_2.png"),
            ..Default::default()
        },
    );
    let nakami = nakami_rect(&p, "Webcam", r).unwrap();

    let scale = (nakami.w / 348.0).max(nakami.h / 227.0).ceil().max(1.0);
    let (ew, eh) = (348.0 * scale, 227.0 * scale);
    assert_eq!(scale, 2.0, "для окна 716×508 `ScaleToParent` даёт 2: {nakami:?}");
    let ame = items
        .iter()
        .find(|i| {
            matches!(
                &i.kind,
                Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_ame_idle_normal_004_2.png")
            )
        })
        .expect("Аме нарисована")
        .rect;
    let bg = items
        .iter()
        .find(|i| i.path.ends_with("/BG"))
        .expect("фон комнаты")
        .rect;

    for (label, rect) in [("Аме", ame), ("BG", bg)] {
        assert!(
            (rect.w - ew).abs() < 0.5 && (rect.h - eh).abs() < 0.5,
            "{label} не по `SetImageScale`: {rect:?}, ждём {ew}×{eh}"
        );
        assert!(
            (rect.x + rect.w / 2.0 - (nakami.x + nakami.w / 2.0)).abs() < 0.5,
            "{label} не по центру `Nakami`: {rect:?} / {nakami:?}"
        );
        assert!(
            (rect.y + rect.h / 2.0 - (nakami.y + nakami.h / 2.0)).abs() < 0.5,
            "{label} не по центру `Nakami`: {rect:?} / {nakami:?}"
        );
    }

    assert!(
        (bg.w - 696.0).abs() < 0.5 && (bg.h - 454.0).abs() < 0.5,
        "BG растянут: {bg:?}"
    );

    assert!(
        ame.x >= r.x && ame.x + ame.w <= r.x + r.w && ame.y >= r.y && ame.y + ame.h <= r.y + r.h,
        "Аме вне окна: {ame:?} / {r:?}"
    );

    let head = hits.iter().find(|h| h.action == "ame:nade").expect("зона головы Аме");
    let exact = nade_rect(ame);
    assert_eq!(head.rect, nade_hit(ame));
    assert!(
        head.rect.x <= exact.x
            && head.rect.y <= exact.y
            && head.rect.x + head.rect.w >= exact.x + exact.w
            && head.rect.y + head.rect.h >= exact.y + exact.h,
        "запас не сужает зону"
    );
    assert!(
        head.rect.x > ame.x && head.rect.x + head.rect.w < ame.x + ame.w,
        "зона головы по ширине вне Аме: {head:?} / {ame:?}"
    );
    assert!(
        head.rect.y > ame.y && head.rect.y + head.rect.h < ame.y + ame.h,
        "зона головы по высоте вне Аме: {head:?} / {ame:?}"
    );

    let hc = (head.rect.x + head.rect.w / 2.0, head.rect.y + head.rect.h / 2.0);
    let hit_at = hits
        .iter()
        .rfind(|h| hc.0 >= h.rect.x && hc.0 <= h.rect.x + h.rect.w && hc.1 >= h.rect.y && hc.1 <= h.rect.y + h.rect.h);
    assert_eq!(
        hit_at.map(|h| h.action.as_str()),
        Some("ame:nade"),
        "центр зоны не поглаживает: {hit_at:?}"
    );
    for g in hits.iter().filter(|h| h.action == "win:grab") {
        assert!(
            !(hc.0 >= g.rect.x && hc.0 <= g.rect.x + g.rect.w && hc.1 >= g.rect.y && hc.1 <= g.rect.y + g.rect.h),
            "зона головы в зоне перетаскивания"
        );
    }

    let (_, plain) = window_layout(&p, "Webcam", "W", r, &|_| None);
    assert!(!plain.iter().any(|h| h.action == "ame:nade"));
}

#[test]
fn default_window_sizes_keep_map_and_load_actions_visible() {
    let p = prefabs();
    let data = crate::windows::app_data();
    let load = LoadView {
        slots: [(vec![5, 1], true), (vec![], false), (vec![], false)],
    };
    for app in ["GoOut", "LoadData", "Internet", "Asobu"] {
        let d = &data[app];
        for (dw, dh) in [(0., 0.), (100., 0.), (0., 80.)] {
            let rect = Rect {
                x: 10.,
                y: 30.,
                w: d.w + dw,
                h: d.h + dh,
            };
            let (items, mut hits) = window_layout_dyn(
                &p,
                app,
                "",
                rect,
                &|_| None,
                &Dyn {
                    load: (app == "LoadData").then_some(&load),
                    ..Default::default()
                },
            );
            let count = hits.len();
            clip_window_hits(&items, &mut hits);
            assert_eq!(hits.len(), count, "{app} {rect:?}");
        }
    }
}

#[test]
fn resized_window_clips_nested_scroll_views_and_webcam_input() {
    let outer = Rect {
        x: 10.,
        y: 30.,
        w: 200.,
        h: 100.,
    };
    let inner = Rect {
        x: 50.,
        y: 20.,
        w: 200.,
        h: 80.,
    };
    let masks = vec![("app/".into(), outer), ("app/list/".into(), inner)];
    let c = clip_for(&masks, "app/list/item").unwrap();
    assert_eq!((c.x, c.y, c.w, c.h), (50., 30., 160., 70.));
    let p = prefabs();
    for (w, h) in [(1400., 508.), (716., 1010.)] {
        let rect = Rect { x: 0., y: 0., w, h };
        let (items, mut hits) = window_layout_dyn(
            &p,
            "Webcam",
            "",
            rect,
            &|_| None,
            &Dyn {
                webcam: Some("test"),
                ..Default::default()
            },
        );
        clip_window_hits(&items, &mut hits);
        let area = items.iter().find(|i| i.path.ends_with("/winclip")).unwrap().rect;
        let r = hits.iter().find(|h| h.action == "ame:nade").unwrap().rect;
        assert!(
            r.x >= area.x
                && r.y >= area.y
                && r.x + r.w <= area.x + area.w + 0.01
                && r.y + r.h <= area.y + area.h + 0.01
        );
    }
}

#[test]
fn webcam_scale_is_smooth_and_covers_nakami_on_resize() {
    let p = prefabs();
    let frame = "stream_ame_idle_normal_004_2.png";
    let at = |w: f32, h: f32| {
        let r = Rect {
            x: 100.0,
            y: 50.0,
            w,
            h,
        };
        let (items, _) = window_layout_dyn(
            &p,
            "Webcam",
            "W",
            r,
            &|_| None,
            &Dyn {
                webcam: Some(frame),
                ..Default::default()
            },
        );
        let nk = nakami_rect(&p, "Webcam", r).unwrap();
        let rect = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.rect).unwrap();
        (nk, rect("/App_Webcam/BG"), rect("/App_Webcam/stream_ame_handspinner"))
    };
    for (w, h) in [
        (716.0, 508.0),
        (717.0, 508.0),
        (715.0, 460.0),
        (1000.0, 700.0),
        (1263.0, 68.0),
        (120.0, 700.0),
        (1436.0, 1032.0),
    ] {
        let (nk, bg, ame) = at(w, h);
        for (label, r) in [("BG", bg), ("Аме", ame)] {
            assert!(
                r.x <= nk.x + 0.01 && r.x + r.w >= nk.x + nk.w - 0.01,
                "{label} {w}×{h}: щель справа {r:?} / {nk:?}"
            );
            assert!(
                r.y <= nk.y + 0.01 && r.y + r.h >= nk.y + nk.h - 0.01,
                "{label} {w}×{h}: щель снизу {r:?} / {nk:?}"
            );

            assert!(
                (r.w / r.h - 348.0 / 227.0).abs() < 1e-3,
                "{label} {w}×{h}: пропорции {r:?}"
            );
            assert!(
                (r.x + r.w / 2.0 - (nk.x + nk.w / 2.0)).abs() < 0.01,
                "{label} {w}×{h}: не по центру X"
            );
            assert!(
                (r.y + r.h / 2.0 - (nk.y + nk.h / 2.0)).abs() < 0.01,
                "{label} {w}×{h}: не по центру Y"
            );
        }
    }

    let base = at(716.0, 508.0).2.w;
    let plus = at(717.0, 508.0).2.w;
    assert!((plus - base).abs() < 5.0, "скачок масштаба при +1 px: {base} → {plus}");

    let (mail, _) = window_layout(
        &p,
        "Mail",
        "m",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 1100.0,
            h: 700.0,
        },
        &|_| None,
    );
    assert_eq!(
        (
            mail.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect.w,
            mail.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect.h
        ),
        (1500.0, 900.0)
    );
}

#[test]
fn webcam_clip_offset_does_not_change_when_window_is_dragged() {
    let p = prefabs();
    let frame = "stream_ame_idle_normal_004_2.png";
    let base = Rect {
        x: 400.0,
        y: 300.0,
        w: 716.0,
        h: 508.0,
    };
    let moved = Rect {
        x: 612.0,
        y: 244.0,
        w: 716.0,
        h: 508.0,
    };
    let layout_at = |r: Rect| {
        window_layout_dyn(
            &p,
            "Webcam",
            "W",
            r,
            &|_| None,
            &Dyn {
                webcam: Some(frame),
                ..Default::default()
            },
        )
        .0
    };
    let (a, b) = (layout_at(base), layout_at(moved));
    let rect = |items: &[Item], suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.rect).unwrap();
    for suffix in ["/App_Webcam/BG", "/App_Webcam/stream_ame_handspinner"] {
        let (ra, rb) = (rect(&a, suffix), rect(&b, suffix));
        assert!(
            (ra.w - rb.w).abs() < 0.001 && (ra.h - rb.h).abs() < 0.001,
            "{suffix}: drag меняет размер {ra:?} → {rb:?}"
        );
        assert!(
            ((rb.x - ra.x) - (moved.x - base.x)).abs() < 0.001,
            "{suffix}: drag сдвигает клип не на дельту окна: {ra:?} → {rb:?}"
        );
        assert!(
            ((rb.y - ra.y) - (moved.y - base.y)).abs() < 0.001,
            "{suffix}: drag сдвигает клип не на дельту окна: {ra:?} → {rb:?}"
        );
    }

    let hit = |items: &[Item]| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with(frame)))
            .unwrap()
            .rect
    };
    assert!(
        ((hit(&b).x - hit(&a).x) - (moved.x - base.x)).abs() < 0.001,
        "кадр Аме не переехал с окном"
    );
}

#[test]
fn clip_px_rounds_outward_so_content_edges_are_not_cut() {
    let c = Rect {
        x: 423.0,
        y: 534.0,
        w: 696.0,
        h: 444.0,
    };
    for k in [0.5f32, 0.625, 2.0 / 3.0, 0.926, 1.0, 1.333] {
        let (x, y, w, h) = clip_px(c, k, 1.0);
        let (l, b) = (c.x * k, (CANVAS_H - c.y - c.h) * k);
        let (r, t) = ((c.x + c.w) * k, (CANVAS_H - c.y) * k);
        assert!(
            x as f32 <= l && (x + w) as f32 >= r,
            "scissor срезает край по X при k={k}: {}..{} vs {l}..{r}",
            x,
            x + w
        );
        assert!(
            y as f32 <= b && (y + h) as f32 >= t,
            "scissor срезает край по Y при k={k}: {}..{} vs {b}..{t}",
            y,
            y + h
        );
    }

    let (_, _, w, h) = clip_px(
        Rect {
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: -4.0,
        },
        1.0,
        1.0,
    );
    assert_eq!((w, h), (10, 0));
}

#[test]
fn clip_px_accounts_for_letterbox_offset_and_dpi() {
    let c = Rect {
        x: 100.0,
        y: 200.0,
        w: 300.0,
        h: 400.0,
    };
    let (x, y, w, h) = clip_px(c, 0.5, 1.0);
    let (ox, oy) = (40.0, 15.0);
    let (px, py, pw, ph) = clip_px_at(c, 0.5, 1.0, ox, oy);
    assert!(
        (px - (x + ox as i32)).abs() <= 1,
        "смещение X не учтено: {px} vs {}",
        x + 40
    );
    assert!(
        (py - (y + oy as i32)).abs() <= 1,
        "смещение Y не учтено: {py} vs {}",
        y + 15
    );
    assert_eq!((pw, ph), (w, h), "размер клипа не должен зависеть от смещения");

    let (qx, qy, qw, qh) = clip_px_at(c, 0.5, 2.0, ox, oy);
    assert!(
        (qx - (px * 2)).abs() <= 2 && (qy - (py * 2)).abs() <= 2,
        "dpi не применён к смещению: {qx},{qy}"
    );
    assert!(
        (qw - pw * 2).abs() <= 3 && (qh - ph * 2).abs() <= 3,
        "dpi не применён к размеру: {qw}x{qh}"
    );
}

#[test]
fn hover_tip_at_prefers_the_last_drawn_caller() {
    let a = tip_of("Амэ", "низ", false, Some(TIP_ICON_AME));
    let mut b = tip_of("ОС", "верх", false, Some(TIP_ICON_OS));
    b.rect = Rect {
        x: 20.0,
        y: 20.0,
        w: 40.0,
        h: 40.0,
    };
    let picked = hover_tip_at(vec![a, b.clone()], (25.0, 25.0)).expect("верхний тултип");
    assert_eq!(
        picked.body, b.body,
        "побеждает последний в обходе (верхний по отрисовке)"
    );
    assert!(
        hover_tip_at(vec![b], (200.0, 200.0)).is_none(),
        "мимо прямоугольника — пусто"
    );
}

#[test]
fn empty_tooltip_callers_are_silent() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 900.0,
        h: 700.0,
    };

    assert!(window_hovers(&p, "Test", r, &[]).is_empty());

    assert!(window_hovers(&p, "AsobuLust", r, &[]).is_empty());
}

#[test]
fn pill_sheet_tooltip_switches_at_the_medical_dose() {
    let p = prefabs();
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 500.0,
        h: 400.0,
    };
    let sheet = pill_sheet_rect(&p, "PillDypass", r).expect("DaypassSheet_Layout");
    let before = pill_sheet_tip(&p, "PillDypass", r, 0, 2).expect("System_Clickme");
    assert_eq!(
        before.body,
        tooltip_by_id("System_Clickme").expect("System_Clickme").body
    );
    assert_eq!(before.rect, sheet, "тултип привязан к листу таблеток");
    let at = pill_sheet_tip(&p, "PillDypass", r, 2, 2).expect("Tooltip_more");
    assert_eq!(at.body, tooltip_by_id("Tooltip_more").expect("Tooltip_more").body);
    assert!(
        pill_sheet_tip(&p, "PillHappa", r, 0, 1).is_none(),
        "у PillHappa нет SheetView"
    );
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
    let r = Rect {
        x: 100.0,
        y: 50.0,
        w: 700.0,
        h: 500.0,
    };

    for app in ["Internet", "Asobu", "PillPuron"] {
        let id = if app == "PillPuron" {
            "System_Clickme"
        } else {
            "System_DoubleClickme"
        };
        let jp = sys_text_lang(id, crate::stream::Lang::Jp).unwrap();
        let ru = sys_text_lang(id, crate::stream::Lang::Ru).unwrap();
        assert_ne!(ru, jp);
        let defs = &tooltip_defs()[app];
        assert!(defs.values().any(|d| d.show && d.text == jp));
        assert_eq!(literal_tip(&jp, crate::stream::Lang::Ru), ru);
        assert_eq!(literal_tip(&jp, crate::stream::Lang::Jp), jp);
    }

    let hinted = window_hovers(&p, "Internet", r, &["InternetPoketter".into()]);
    assert!(
        hinted.iter().any(|t| t.body.contains("идея")
            || t.body.contains("新しい")
            || t.body.contains("new idea")
            || t.body.contains("ネタ")),
        "{:?}",
        hinted.iter().map(|t| &t.body).collect::<Vec<_>>()
    );

    let tm = window_hovers(
        &p,
        "TaskManager",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 400.0,
        },
        &[],
    );
    assert!(tm.len() >= 4 && tm.iter().all(|t| !t.body.is_empty()), "{tm:?}");
    assert!(
        tm.iter().all(|t| t.tutorial && t.icon.is_none()),
        "туториал: `PienTorial2D` без иконки/имени"
    );

    assert!(window_hovers(&p, "Sleep", r, &[]).is_empty());
}

#[test]
fn tutorial_by_id_returns_pien_without_speaker() {
    let t = tutorial_by_id("tooltip_day2").expect("tooltip_day2");
    assert!(t.tutorial && t.speaker.is_empty() && t.icon.is_none());
    assert!(
        t.body.contains("времени суток") || t.body.contains("stages") || t.body.contains("時間"),
        "{}",
        t.body
    );
    assert!(tutorial_by_id("tutorial_first").is_some());
    assert!(tutorial_by_id("no_such_tooltip").is_none());
}

fn tip_measure(s: &str, size: f32) -> f32 {
    s.chars().count() as f32 * size * 0.5
}

fn tip_of(speaker: &str, body: &str, tutorial: bool, icon: Option<&'static str>) -> HoverTip {
    HoverTip {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
        },
        speaker: speaker.into(),
        body: body.into(),
        icon,
        tutorial,
    }
}

fn tip_item_of<'a>(items: &'a [Item], path: &str) -> &'a Item {
    items
        .iter()
        .find(|i| i.path == path)
        .unwrap_or_else(|| panic!("нет {path}"))
}

fn tip_text(it: &Item) -> (&str, f32, i32) {
    match &it.kind {
        Kind::Text { text, size, align, .. } => (text.as_str(), *size, *align),
        _ => panic!("{} не текст", it.path),
    }
}

#[test]
fn tooltip_balloon_uses_prefab_padding_and_header() {
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };
    let items = tooltip_layout(
        &tip_of("Амэ", "первая строка\nвторая", false, Some(TIP_ICON_AME)),
        (600.0, 400.0),
        screen,
        &tip_measure,
    );
    let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;

    assert_eq!(
        (bal.w, bal.h),
        (130.0 + 15.0 + 30.0, 10.0 + 29.0 + 4.0 + 2.0 * 25.0 + 35.0)
    );

    assert_eq!((bal.x, bal.y), (600.0, 400.0));
    match &tip_item_of(&items, "/Tooltip2D/Baloon").kind {
        Kind::Image {
            sprite: Some(s),
            sliced,
            ..
        } => {
            assert_eq!(s.png, TIP_BALLOON_L);
            assert_eq!(s.border, [42.0, 28.0, 9.0, 8.0]);
            assert!(*sliced, "9-slice");
        }
        _ => panic!("пузырь не картинка"),
    }
    let icon = tip_item_of(&items, "/Tooltip2D/Header/Icon").rect;
    assert_eq!(
        (icon.x, icon.y, icon.w, icon.h),
        (615.0 + 12.0, bal.y + bal.h - 10.0 - 29.0, 28.0, 29.0)
    );
    let (name, size, align) = tip_text(tip_item_of(&items, "/Tooltip2D/Header/Name"));
    assert_eq!((name, size), ("Амэ", TIP_FONT));
    assert_eq!(align & 15, 3, "лево-середина, как `m_VerticalAlignment: 512`");
    let (body, size, align) = tip_text(tip_item_of(&items, "/Tooltip2D/Body"));
    assert_eq!((body, size), ("первая строка\nвторая", TIP_FONT));
    assert!(align & TEXT_NO_SHRINK != 0, "TMP без auto-size");

    let os = tooltip_layout(
        &tip_of("ОС", "текст", false, Some(TIP_ICON_OS)),
        (600.0, 400.0),
        screen,
        &tip_measure,
    );
    match &tip_item_of(&os, "/Tooltip2D/Header/Icon").kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, TIP_ICON_OS),
        _ => unreachable!(),
    }
}

#[test]
fn tooltip_tutorial_is_pientorial() {
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };
    let items = tooltip_layout(
        &tip_of("", "строка один\nстрока два", true, None),
        (900.0, 500.0),
        screen,
        &tip_measure,
    );
    assert!(
        !items.iter().any(|i| i.path.starts_with("/Tooltip2D/Header")),
        "у туториала нет имени/иконки"
    );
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
    assert_eq!(
        (pien.x, pien.y, pien.w, pien.h),
        (900.0 + 40.0 - 56.0, 500.0 + 50.0 - 55.0, 112.0, 110.0)
    );
}

#[test]
fn tooltip_stays_on_screen_and_wraps_long_text() {
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };

    let long = "очень длинная строка подсказки, которая не влезает в префабную ширину пузыря";
    let items = tooltip_layout(
        &tip_of("Амэ", long, false, Some(TIP_ICON_AME)),
        (1900.0, 1060.0),
        screen,
        &tip_measure,
    );
    let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;
    assert_eq!((bal.x + bal.w, bal.y + bal.h), (1932.0, 1080.0));
    assert!(
        bal.w <= 400.0 + 45.0 + 0.01,
        "ширина по префабу 445, текст переносится: {}",
        bal.w
    );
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
    let g = Grid {
        cell: [140.0, 50.0],
        spacing: [0.0, 0.0],
        constraint: 1,
        count: 4,
        corner: 0,
        axis: 0,
        align: 0,
        pad: [0.0; 4],
    };
    let v = grid_slots(
        &g,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 600.0,
            h: 300.0,
        },
        6,
    );
    assert_eq!(v.len(), 6);
    assert_eq!((v[0].x, v[1].x, v[3].x), (0.0, 140.0, 420.0), "4 столбца");
    assert_eq!(v[4].x, 0.0, "пятая ячейка — на новой строке");
    assert!(v[4].y < v[0].y, "вторая строка ниже");
}

#[test]
fn control_panel_language_toggles_do_not_overlap() {
    let p = prefabs();
    let (items, _) = window_layout(
        &p,
        "ControlPanel",
        "C",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 680.0,
            h: 700.0,
        },
        &|_| None,
    );
    let pos: Vec<(i32, i32)> = items
        .iter()
        .filter(|i| i.path.contains("/langRoot/") && i.path.ends_with("/Background"))
        .map(|i| (i.rect.x as i32, i.rect.y as i32))
        .collect();
    assert_eq!(pos.len(), 11);
    let uniq: std::collections::HashSet<_> = pos.iter().collect();
    assert_eq!(uniq.len(), 11, "11 переключателей языка в разных местах: {pos:?}");
}

#[test]
fn control_panel_shows_values_and_has_actions() {
    let p = prefabs();
    let v = PanelView {
        bgm: 70,
        se: 30,
        lang: 1,
        res: 1,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "ControlPanel",
        "C",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 680.0,
            h: 700.0,
        },
        &|_| None,
        &Dyn {
            panel: Some(&v),
            ..Default::default()
        },
    );
    for t in ["70", "30"] {
        assert!(
            items
                .iter()
                .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)),
            "{t}"
        );
    }
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    for a in ["cp:bgm", "cp:se", "cp:lang:0", "cp:lang:10", "cp:ok", "cp:cancel"] {
        assert!(acts.contains(&a), "{a} нет среди {acts:?}");
    }
    let checks = items
        .iter()
        .filter(|i| i.path.contains("/langRoot/") && i.path.ends_with("/Checkmark"))
        .count();
    assert_eq!(checks, 1, "галочка только у выбранного языка: {checks}");
}

#[test]
fn jine_has_sticker_panel_and_sticker_messages() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 574.0,
        h: 630.0,
    };
    let v = JineView {
        msgs: vec![(false, "\u{1}stamp:ok_5.png".to_string())],
        ..Default::default()
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Jine",
        "J",
        r,
        &|_| None,
        &Dyn {
            jine: Some(&v),
            ..Default::default()
        },
    );
    assert!(
        hits.iter().any(|h| h.action == "jine:stamp:0"),
        "стикеры внизу окна кликабельны"
    );
    assert_eq!(
        items
            .iter()
            .filter(|i| i.path.starts_with("jine/stamp") && i.path != "jine/stampmsg")
            .count(),
        8,
        "все 8 стикеров сеткой"
    );
    assert!(
        items.iter().any(|i| i.path == "jine/stampmsg"),
        "отправленный стикер в ленте"
    );
    assert!(
        stamp_file(0, crate::stream::Lang::Jp).as_deref() == Some("ok_5.png")
            && stamp_file(7, crate::stream::Lang::Ru).is_some()
    );
    assert_ne!(
        stamp_file(0, crate::stream::Lang::Ru),
        stamp_file(0, crate::stream::Lang::Jp),
        "русские стикеры отличаются"
    );
}

#[test]
fn jine_waiting_for_stamps_does_not_show_input_actions() {
    let p = prefabs();
    let rect = Rect {
        x: 100.0,
        y: 100.0,
        w: 600.0,
        h: 700.0,
    };
    for hidden in [true, false] {
        let view = JineView {
            stamps_hidden: hidden,
            ..Default::default()
        };
        let (_, hits) = window_layout_ex(&p, "Jine", "JINE", rect, &|_| None, None, None, Some(&view), None, None);
        assert_eq!(hits.iter().any(|hit| hit.action.starts_with("jine:stamp:")), !hidden);
    }
}

#[test]
fn jine_options_replace_stickers_and_are_clickable() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 574.0,
        h: 630.0,
    };
    let v = JineView {
        msgs: vec![(true, "question".into())],
        options: vec!["yes".into(), "no thanks".into()],
        ..Default::default()
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Jine",
        "J",
        r,
        &|_| None,
        &Dyn {
            jine: Some(&v),
            ..Default::default()
        },
    );
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"jine:opt:0") && acts.contains(&"jine:opt:1"), "{acts:?}");
    assert!(
        !acts.iter().any(|a| a.starts_with("jine:stamp")),
        "стикеров нет, пока есть варианты"
    );
    let y = |t: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
            .unwrap()
            .rect
            .y
    };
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
    s.chars()
        .any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff | 0xff66..=0xff9f))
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
    assert_eq!(
        app_title_lang("TaskManager", Lang::Ru).as_deref(),
        Some("Диспетчер задач")
    );
    assert_eq!(app_title_lang("TaskManager", Lang::En).as_deref(), Some("Task Manager"));
    assert_eq!(
        app_title_lang("YachinMail", Lang::Ru).as_deref(),
        Some("Электронная почта")
    );
    assert_eq!(app_title_lang("YachinMail", Lang::En).as_deref(), Some("E-Mail"));
    assert_eq!(sys_text_lang("Start_Menu_Open", Lang::Ru).as_deref(), Some("ПУСК"));
    assert_eq!(sys_text_lang("Start_Menu_Open", Lang::En).as_deref(), Some("START"));
    for app in [
        "TaskManager",
        "Jine",
        "Poketter",
        "NetaChoose",
        "ManualHaishin",
        "ControlPanel",
        "TextEditor",
    ] {
        let ru = app_title_lang(app, Lang::Ru).unwrap_or_else(|| panic!("{app}"));
        assert!(!has_japanese(&ru), "{app}: заголовок на Ru содержит японский: {ru}");
    }

    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 716.0,
        h: 508.0,
    };
    for lang in [Lang::En, Lang::Ru] {
        let title = app_title_lang("TaskManager", lang).unwrap();
        let list = window_draw_list(&p, "TaskManager", &title, r);
        let drawn = list
            .iter()
            .find(|i| i.path.ends_with("/Header/Title"))
            .expect("заголовок");
        assert!(
            matches!(&drawn.kind, Kind::Text { text, .. } if text == &title),
            "{lang:?}"
        );
    }
}
