use super::*;

fn win() -> Rect {
    let (w, h) = (883.0 * 0.926, 628.0 * 0.926);
    Rect {
        x: 100.0,
        y: 200.0,
        w,
        h,
    }
}

fn text_item(items: &[Item]) -> &Item {
    items
        .iter()
        .find(|i| i.path.ends_with("/Content/Text (TMP)"))
        .expect("текст письма")
}

#[test]
fn yachin_mail_text_starts_at_top_left_of_scroll_view() {
    let p = prefabs();
    let nk = nakami_rect(&p, "YachinMail", win()).expect("Nakami");
    let (items, _) = window_layout(&p, "YachinMail", "メール", win(), &|_| None);
    let view = items
        .iter()
        .find(|i| i.path.ends_with("/Scroll View"))
        .expect("Scroll View")
        .rect;
    assert_eq!(
        view, nk,
        "Viewport растянут ScrollRect-ом на всю область, Scroll View = Nakami"
    );
    let t = text_item(&items);

    assert!(
        (t.rect.y - (nk.y + nk.h - 20.0)).abs() < 0.01,
        "верх текста {:?} в {:?}",
        t.rect,
        nk
    );
    assert!((t.rect.x - (nk.x + 20.0)).abs() < 0.01);
    assert!(
        t.rect.y <= nk.y + nk.h && t.rect.y > nk.y,
        "текст лежит внутри окна, а не под ним"
    );
    match &t.kind {
        Kind::Text { text, size, .. } => {
            assert!(text.starts_with("平素よりお世話になっております"));
            assert_eq!(*size, 20.0, "TMP 200 в 2D-окне → 20");
        }
        _ => panic!("не текст"),
    }

    assert!((t.rect.w - (883.0 - 85.0)).abs() < 0.01);
}

#[test]
fn wheel_scroll_moves_content_up_and_is_limited() {
    let p = prefabs();
    let y0 = text_item(&window_layout(&p, "YachinMail", "m", win(), &|_| None).0)
        .rect
        .y;
    let (items, _) = window_layout_dyn(
        &p,
        "YachinMail",
        "m",
        win(),
        &|_| None,
        &Dyn {
            scroll: 120.0,
            ..Default::default()
        },
    );
    assert!(
        (text_item(&items).rect.y - (y0 + 120.0)).abs() < 0.01,
        "Content едет вверх на величину прокрутки"
    );

    let short = text_page_max_scroll(
        &window_layout(&p, "YachinMail", "m", win(), &|_| None).0,
        0.0,
        &|_, _, sz| 11.0 * sz * 1.25,
    );
    assert_eq!(short, 0.0);
    let long = text_page_max_scroll(&items, 120.0, &|_, _, sz| 60.0 * sz * 1.25);
    assert!(long > 0.0 && long < 60.0 * 20.0 * 1.25, "{long}");

    for app in TEXT_PAGES {
        let (it, _) = window_layout(&p, app, "t", win(), &|_| None);
        let t = it
            .iter()
            .find(|i| i.path.contains("/Viewport/Content/") && matches!(i.kind, Kind::Text { .. }))
            .unwrap_or_else(|| panic!("{app}: текст"));
        let nk = nakami_rect(&p, app, win()).unwrap();
        assert!(t.rect.y > nk.y && t.rect.y <= nk.y + nk.h, "{app}: {:?}", t.rect);
    }
}

#[test]
fn only_collapsed_viewport_is_stretched() {
    let p = prefabs();
    let tree = &p.apps["Jine"].tree[0];
    let find = |n: &Node, name: &str| find_by_name(n, name).map(|x| is_collapsed_viewport(x));

    assert_eq!(find(&tree.clone(), "Viewport"), Some(false));
    let y = &p.apps["YachinMail"].tree[0];
    assert_eq!(find(y, "Viewport"), Some(true));
    assert_eq!(find(y, "Content"), Some(false));
}

#[test]
fn mail_picture_is_500x300_centered_and_scales_by_whole_steps() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 512.0,
        h: 363.0,
    };
    for app in ["Mail", "CrashMail"] {
        let (items, _) = window_layout(&p, app, "メール", r, &|_| None);
        let pic: Vec<&Item> = items.iter().filter(|i| i.path.ends_with("/PostPet")).collect();
        assert_eq!(pic.len(), 1, "{app}: одна активная картинка (второй `Image` выключен)");
        let nk = nakami_rect(&p, app, r).unwrap();
        let pr = pic[0].rect;
        assert_eq!(
            (pr.w, pr.h),
            (500.0, 300.0),
            "{app}: масштаб 1 при Nakami 490×299 (Cover → ceil)"
        );
        assert!(
            ((pr.x + pr.w / 2.0) - (nk.x + nk.w / 2.0)).abs() < 0.01
                && ((pr.y + pr.h / 2.0) - (nk.y + nk.h / 2.0)).abs() < 0.01
        );
        match &pic[0].kind {
            Kind::Image { sprite, .. } => {
                assert_eq!(sprite.as_ref().map(|s| s.png.as_str()), Some("icon_window_mail.png"))
            }
            _ => panic!("не картинка"),
        }
    }

    let big = Rect {
        x: 0.0,
        y: 0.0,
        w: 1100.0,
        h: 700.0,
    };
    let (items, _) = window_layout(&p, "Mail", "m", big, &|_| None);
    let pr = items.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect;
    assert_eq!((pr.w, pr.h), (1500.0, 900.0));
}

#[test]
fn crash_mail_has_open_button_below_picture() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 512.0,
        h: 363.0,
    };
    let (mut items, _) = window_layout(&p, "CrashMail", "メール", r, &|_| None);
    let pic = items.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect;
    let btn = items.iter().find(|i| i.path.ends_with("/ActionButton")).unwrap().rect;
    assert_eq!((btn.w, btn.h), (200.0, 40.0));
    assert!(
        (btn.y + btn.h / 2.0) < pic.y + pic.h / 2.0,
        "кнопка ниже центра картинки (смещение −104)"
    );
    let hit = app_button(&mut items, "開く", "crash:CrashMail").expect("кнопка");
    assert_eq!(hit.rect, btn);
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "開く")));

    let (mail, _) = window_layout(&p, "Mail", "メール", r, &|_| None);
    assert!(!mail.iter().any(|i| i.path.ends_with("/ActionButton")));
}

#[test]
fn bank_window_shows_localized_ad_frame() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 740.0,
        h: 540.0,
    };

    let (idle, _) = window_layout(&p, "Bank", "へんしん", r, &|_| None);
    let ad = idle
        .iter()
        .find(|i| i.path.ends_with("/BankAnimation"))
        .expect("кадр рекламы");
    match &ad.kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "bank_000.png"),
        _ => panic!("кадр банка — картинка"),
    }
    let (items, _) = window_layout_dyn(
        &p,
        "Bank",
        "へんしん",
        r,
        &|_| None,
        &Dyn {
            bank_frame: Some("bank_050.png"),
            ..Default::default()
        },
    );
    let ad = items.iter().find(|i| i.path.ends_with("/BankAnimation")).unwrap();
    match &ad.kind {
        Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "bank_050.png"),
        _ => panic!("кадр банка — картинка"),
    }

    assert!(items
        .iter()
        .any(|i| i.path.ends_with("/Text (TMP)") && matches!(&i.kind, Kind::Text { .. })));
}

#[test]
fn bank_ad_is_4_by_3_and_clipped_by_nakami_mask() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 740.0,
        h: 540.0,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "Bank",
        "へんしん",
        r,
        &|_| None,
        &Dyn {
            bank_frame: Some("bank_050.png"),
            ..Default::default()
        },
    );
    let ad = items
        .iter()
        .find(|i| i.path.ends_with("/BankAnimation"))
        .expect("кадр рекламы");

    assert_eq!((ad.rect.w, ad.rect.h), (720.0, 540.0));
    assert!((ad.rect.w / ad.rect.h - 4.0 / 3.0).abs() < 1e-4);

    let nak = nakami_rect(&p, "Bank", r).expect("область Nakami");
    let clip = items
        .iter()
        .find(|i| i.path.ends_with("/Nakami/winclip"))
        .expect("маска Nakami");
    assert_eq!(clip.rect, nak);
    assert!(nak.w <= r.w && nak.h <= r.h, "область контента внутри окна");

    let y0 = ad.rect.y.max(nak.y);
    let y1 = (ad.rect.y + ad.rect.h).min(nak.y + nak.h);
    assert_eq!((ad.rect.x, y0, y1 - y0), (nak.x, nak.y, nak.h));
    assert!(y0 >= r.y && y1 <= r.y + r.h, "кадр не выходит за окно");
}

#[test]
fn window_content_is_clipped_to_nakami_only_for_non_2d_windows() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 1346.0,
        h: 952.0,
    };

    let (items, _) = window_layout(&p, "Broadcast", "はいしん", r, &|_| None);
    let nak = nakami_rect(&p, "Broadcast", r).expect("область Nakami");
    let clip = items
        .iter()
        .find(|i| i.path.ends_with("/Nakami/winclip"))
        .expect("маска Nakami");
    assert_eq!(clip.rect, nak);
    assert!(nak.w <= r.w && nak.h <= r.h);
    let body = items.iter().find(|i| i.path.ends_with("/Body")).expect("Body");
    assert!(body.rect.w > r.w, "контент префаба шире окна: {:?}", body.rect);

    let r2 = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let (pk, _) = window_layout(&p, "Poketter", "ぽけったー", r2, &|_| None);
    let clip = pk
        .iter()
        .find(|i| i.path.ends_with("/Nakami/winclip"))
        .expect("маска 2D-окна");
    assert_eq!(clip.rect, nakami_rect(&p, "Poketter", r2).expect("Nakami Poketter"));
}

#[test]
fn dynamic_2d_content_is_clipped_to_window_after_resize() {
    let p = prefabs();

    let r = Rect {
        x: 200.0,
        y: 200.0,
        w: 320.0 * 0.926,
        h: 480.0 * 0.926,
    };
    let win = nakami_rect(&p, "Jine", r).expect("Nakami Jine");
    let v = JineView {
        msgs: vec![(true, "привет".into()), (false, "ответ".into())],
        ..Default::default()
    };
    let (items, _) = window_layout_dyn(
        &p,
        "Jine",
        "JINE",
        r,
        &|_| None,
        &Dyn {
            jine: Some(&v),
            ..Default::default()
        },
    );
    let views = clip_views(&items);
    let inside = |c: Rect| {
        c.x >= win.x - 0.51
            && c.y >= win.y - 0.51
            && c.x + c.w <= win.x + win.w + 0.51
            && c.y + c.h <= win.y + win.h + 0.51
    };

    for path in ["jine/stamp0", "jine/input", "jine/send", "jine/balloon", "jine/text"] {
        let c = clip_for(&views, path).unwrap_or_else(|| panic!("{path}: нет маски"));
        assert!(inside(c), "{path}: маска {c:?} вне окна {win:?}");
    }

    let lines = vec!["найдено".to_string()];
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 400.0 * 0.926,
        h: 300.0 * 0.926,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "EgosaResult",
        "t",
        r,
        &|_| None,
        &Dyn {
            lines: Some(&lines),
            ..Default::default()
        },
    );
    let win = nakami_rect(&p, "EgosaResult", r).expect("Nakami Egosa");
    let c = clip_for(&clip_views(&items), "list/text").expect("маска списка Egosa");
    assert!(
        c.x >= win.x - 0.51
            && c.y >= win.y - 0.51
            && c.x + c.w <= win.x + win.w + 0.51
            && c.y + c.h <= win.y + win.h + 0.51,
        "{c:?} вне {win:?}"
    );

    let pk = window_layout(
        &p,
        "Poketter",
        "t",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 300.0 * 0.926,
            h: 200.0 * 0.926,
        },
        &|_| None,
    )
    .0;
    assert!(clip_for(&clip_views(&pk), "/WindowBase2D/Nakami/content/App_Poketter_2D/Title").is_some());
}

#[test]
fn window2d_content_is_clipped_to_app_bounds() {
    let p = prefabs();

    for (app, w, h) in [
        ("Poketter", 820.0, 600.0),
        ("Jine", 620.0, 680.0),
        ("Result", 820.0, 1028.0),
        ("EgosaResult", 700.0, 400.0),
    ] {
        let r = Rect {
            x: 120.0,
            y: 80.0,
            w: w * 0.926,
            h: h * 0.926,
        };
        let (items, _) = window_layout(&p, app, "t", r, &|_| None);
        let nk = nakami_rect(&p, app, r).unwrap_or_else(|| panic!("{app}: Nakami"));
        let clip = items
            .iter()
            .find(|i| i.path.ends_with("/Nakami/winclip"))
            .unwrap_or_else(|| panic!("{app}: маска 2D-окна"));
        assert_eq!(clip.rect, nk, "{app}");
        assert!(
            nk.x >= r.x - 0.01
                && nk.y >= r.y - 0.01
                && nk.x + nk.w <= r.x + r.w + 0.01
                && nk.y + nk.h <= r.y + r.h + 0.01,
            "{app}: Nakami внутри окна"
        );

        for it in items
            .iter()
            .filter(|i| !i.path.ends_with("/winclip") && i.path.contains("/Nakami/"))
        {
            assert!(it.path.contains("/Nakami/content/"), "{app}: {} вне клипа", it.path);
        }
    }

    let clip_of = |r| {
        window_layout(&p, "Poketter", "t", r, &|_| None)
            .0
            .into_iter()
            .find(|i| i.path.ends_with("/Nakami/winclip"))
            .unwrap()
            .rect
    };
    let big = Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0 * 0.926,
        h: 600.0 * 0.926,
    };
    let small = Rect {
        x: 0.0,
        y: 0.0,
        w: 300.0 * 0.926,
        h: 200.0 * 0.926,
    };
    let (a, b) = (clip_of(big), clip_of(small));
    assert!(b.w < a.w && b.h < a.h, "маска следует за ресайзом: {a:?} -> {b:?}");
    let (items, _) = window_layout(&p, "Poketter", "t", small, &|_| None);
    let title = items
        .iter()
        .find(|i| i.path.contains("/Nakami/content/") && i.path.ends_with("/Title"))
        .expect("Title префаба");
    assert!(
        title.rect.x >= b.x && title.rect.x + title.rect.w <= b.x + b.w,
        "Title сохраняет отступы внутри суженного окна"
    );
    assert!(
        title.path.starts_with("/WindowBase2D/Nakami/content/"),
        "Title остаётся внутри маски приложения"
    );
}

#[test]
fn wristcut_window_colors_bar_and_scars() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 400.0,
        h: 400.0,
    };
    let v = WristView {
        bar_y: 50.0,
        scars: vec![-100.0, 50.0],
        label: "2".into(),
        scripted: false,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Darkness",
        "だーくねす",
        r,
        &|_| None,
        &Dyn {
            wrist: Some(&v),
            ..Default::default()
        },
    );

    for name in ["BackGround", "Wrist", "WristcutBar"] {
        let it = items
            .iter()
            .find(|i| i.path.ends_with(&format!("/{name}")))
            .unwrap_or_else(|| panic!("{name}"));
        match &it.kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "__solid", "{name}"),
            _ => panic!("{name} — картинка"),
        }
    }

    let bar = items.iter().find(|i| i.path.ends_with("/WristcutBar")).unwrap().rect;
    let scars: Vec<&Item> = items.iter().filter(|i| i.path.ends_with("/Wrist/scar")).collect();
    assert_eq!(scars.len(), 2);
    assert_eq!((scars[0].rect.w, scars[0].rect.h), (140.0, 4.0));
    let wrist = items.iter().find(|i| i.path.ends_with("/Wrist")).unwrap().rect;
    assert!((bar.y - (wrist.y + wrist.h / 2.0 + 50.0 - 2.0)).abs() < 0.01);
    assert!((scars[1].rect.y - bar.y).abs() < 0.01, "разрез на месте полосы");
    let clips = clip_views(&items);
    assert!(
        scars.iter().all(|scar| clip_for(&clips, &scar.path).is_some()),
        "разрезы обрезаются границами окна"
    );
    let last_scar = items.iter().rposition(|i| i.path.ends_with("/Wrist/scar")).unwrap();
    assert!(
        items[last_scar + 1..]
            .iter()
            .any(|i| !i.path.contains("/Nakami/content/")),
        "рамка рисуется поверх содержимого"
    );

    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "2")));
    assert!(hits.iter().any(|h| h.action == "wrist:go"));
    let v = WristView { scripted: true, ..v };
    let (items, hits) = window_layout_dyn(
        &p,
        "Darkness",
        "",
        r,
        &|_| None,
        &Dyn {
            wrist: Some(&v),
            ..Default::default()
        },
    );
    assert!(!items
        .iter()
        .any(|i| i.path.contains("/GoButton") || i.path.contains("/ActionButton (1)")));
    assert!(!hits.iter().any(|h| h.action == "wrist:go"));
}

#[test]
fn horror_puron_sheet_follows_scripted_doses_without_pill_input() {
    let p = prefabs();
    let app = "PillPuron_Horror";
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 475.0,
        h: 550.0,
    };
    let mut resting_y = None;
    for dose in 0..=4 {
        let shake = if dose == 1 { -10.0 } else { 0.0 };
        let v = PillSheetView {
            app,
            dose,
            tekiryou: 1,
            shake,
        };
        let (items, hits) = window_layout_dyn(
            &p,
            app,
            "プロン",
            r,
            &|_| None,
            &Dyn {
                pill_sheet: Some(&v),
                win_kind: Some(crate::windows::WinKind::NoInteractive),
                ..Default::default()
            },
        );
        let sheet = items
            .iter()
            .find(|i| i.path.ends_with("/App_KusuriPuron_horror/BG/BronLayout"))
            .unwrap();
        let y = *resting_y.get_or_insert(sheet.rect.y);
        assert!((sheet.rect.y - y - shake).abs() < 0.01, "dose {dose}");
        for n in 1..=4 {
            let path = format!("/BronLayout/Tablet{n}");
            assert_eq!(
                items.iter().any(|i| i.path.ends_with(&path)),
                n > dose,
                "Tablet{n}, dose {dose}"
            );
        }
        assert_eq!(
            items.iter().any(|i| i.path.ends_with("/ActionButton/ButtonText")),
            dose > 1,
            "dose {dose}"
        );
        assert!(hits.is_empty(), "dose {dose}");
    }
}

#[test]
fn pill_sheet_hides_tablets_and_switches_buttons() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 810.0,
        h: 400.0,
    };

    let v = PillSheetView {
        app: "PillPuron",
        dose: 0,
        tekiryou: 1,
        shake: 0.0,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "PillPuron",
        "プロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    assert!(items.iter().any(|i| i.path.ends_with("/BronLayout")
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bron_base.png")));
    for n in 1..=4 {
        assert!(
            items.iter().any(|i| i.path.contains(&format!("/Tablet{n}"))),
            "Tablet{n} видна"
        );
    }
    assert!(
        !items.iter().any(|i| i.path.contains("/ActionButton")),
        "кнопки скрыты до дозы"
    );
    assert!(
        !items.iter().any(|i| i.path.contains("/Badge")),
        "значков-подсказок нет"
    );
    assert!(hits.iter().any(|h| h.action == "pill:dose:PillPuron"));

    let v = PillSheetView {
        app: "PillPuron",
        dose: 1,
        tekiryou: 1,
        shake: -10.0,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "PillPuron",
        "プロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    assert!(!items.iter().any(|i| i.path.contains("/Tablet1")), "Tablet1 скрыта");
    assert!(items.iter().any(|i| i.path.contains("/ActionButton/ButtonText")));
    assert!(
        !items.iter().any(|i| i.path.contains("/ActionButton (1)/ButtonText")),
        "GO ещё нет"
    );
    assert!(hits.iter().any(|h| h.action == "OkusuriPuronModerate"));

    let v = PillSheetView {
        app: "PillPuron",
        dose: 2,
        tekiryou: 1,
        shake: 0.0,
    };
    let (_, hits) = window_layout_dyn(
        &p,
        "PillPuron",
        "プロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    assert!(hits.iter().any(|h| h.action == "OkusuriPuronOverdose"));

    let v = PillSheetView {
        app: "PillDypass",
        dose: 2,
        tekiryou: 2,
        shake: 0.0,
    };
    let (items, _) = window_layout_dyn(
        &p,
        "PillDypass",
        "ディパス",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    let shown = items.iter().filter(|i| i.path.contains("/Tablet")).count();
    assert!(shown > 0 && shown < 6 * 2, "часть капсул скрыта: {shown}");
    assert!(items.iter().any(|i| i.path.ends_with("/DaypassSheet_Layout")
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_window_daypass_none.png")));

    let v = PillSheetView {
        app: "PillHipron",
        dose: 0,
        tekiryou: 3,
        shake: 0.0,
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "PillHipron",
        "ハイポロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    assert!(items.iter().any(|i| i.path.ends_with("/HiporonSheet_Layout")
        && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_window_hiporon_none.png")));
    let capsules = items
        .iter()
        .filter(|i| i.path.ends_with("/Tablet") && i.path.contains("/HiporonSheet_Layout/"))
        .count();
    assert!(capsules >= 6, "капсулы хайполона: {capsules}");
    assert!(
        !items.iter().any(|i| i.path.contains("/ActionButton")),
        "кнопки скрыты до дозы"
    );
    assert!(hits.iter().any(|h| h.action == "pill:dose:PillHipron"));
    let v = PillSheetView {
        app: "PillHipron",
        dose: 3,
        tekiryou: 3,
        shake: 0.0,
    };
    let (_, hits) = window_layout_dyn(
        &p,
        "PillHipron",
        "ハイポロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    assert!(hits.iter().any(|h| h.action == "OkusuriHipuronModerate"));
    let v = PillSheetView {
        app: "PillHipron",
        dose: 4,
        tekiryou: 3,
        shake: 0.0,
    };
    let (_, hits) = window_layout_dyn(
        &p,
        "PillHipron",
        "ハイポロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            ..Default::default()
        },
    );
    assert!(hits.iter().any(|h| h.action == "OkusuriHiPuronOverdose"));
}

#[test]
fn pill_badges_follow_sheet_and_button_actions_independently() {
    let p = prefabs();
    let r = Rect {
        x: 0.0,
        y: 0.0,
        w: 810.0,
        h: 400.0,
    };
    let has = |items: &[Item], suffix: &str| items.iter().any(|i| i.path.ends_with(suffix));

    let v = PillSheetView {
        app: "PillDypass",
        dose: 3,
        tekiryou: 2,
        shake: 0.0,
    };
    let hint = ["OkusuriDaypassOverdose".to_string()];
    let (items, _) = window_layout_dyn(
        &p,
        "PillDypass",
        "ディパス",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            hinted: Some(&hint),
            ..Default::default()
        },
    );
    assert!(
        has(&items, "/ActionButton (1)/badge"),
        "badge подсказанной таблетки: {:?}",
        items.iter().map(|i| &i.path).collect::<Vec<_>>()
    );
    assert!(has(&items, "/DaypassSheet_Layout/Badge"));

    let v = PillSheetView {
        app: "PillDypass",
        dose: 2,
        tekiryou: 2,
        shake: 0.0,
    };
    let hint = ["OkusuriDaypassModerate".to_string()];
    let (items, _) = window_layout_dyn(
        &p,
        "PillDypass",
        "ディパス",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            hinted: Some(&hint),
            ..Default::default()
        },
    );
    assert!(has(&items, "/ActionButton/badge"), "badge «適量»");
    assert!(
        !has(&items, "/ActionButton (1)/badge"),
        "у неподсказанной GO значка нет"
    );

    let (items, _) = window_layout_dyn(
        &p,
        "PillDypass",
        "ディパス",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            hinted: Some(&[]),
            ..Default::default()
        },
    );
    assert!(
        !items
            .iter()
            .any(|i| i.path.ends_with("/badge") || i.path.ends_with("/Badge")),
        "без hints значков нет"
    );

    let v = PillSheetView {
        app: "PillPuron",
        dose: 2,
        tekiryou: 1,
        shake: 0.0,
    };
    let hint = ["OkusuriPuronOverdose".to_string()];
    let (items, _) = window_layout_dyn(
        &p,
        "PillPuron",
        "プロン",
        r,
        &|_| None,
        &Dyn {
            pill_sheet: Some(&v),
            hinted: Some(&hint),
            ..Default::default()
        },
    );
    assert!(has(&items, "/ActionButton (1)/badge"));
    assert!(has(&items, "/BronLayout/Badge"));

    for (app, tekiryou, total, action, sheet_badges) in [
        ("PillDypass", 2, 6, "OkusuriDaypassOverdose", 1),
        ("PillPuron", 1, 4, "OkusuriPuronOverdose", 1),
        ("PillHipron", 3, 6, "OkusuriHiPuronOverdose", 0),
    ] {
        for dose in 0..=total + 1 {
            let v = PillSheetView {
                app,
                dose,
                tekiryou,
                shake: 0.0,
            };
            let hint = [action.to_string(), "OkusuriPsyche".to_string()];
            let (items, _) = window_layout_dyn(
                &p,
                app,
                "",
                r,
                &|_| None,
                &Dyn {
                    pill_sheet: Some(&v),
                    hinted: Some(&hint),
                    ..Default::default()
                },
            );
            let badges = items
                .iter()
                .filter(|i| i.path.ends_with("/Badge") || i.path.ends_with("/badge"))
                .count();
            assert_eq!(badges, sheet_badges + usize::from(dose > tekiryou), "{app} dose {dose}");
            let tablets = items.iter().filter(|i| i.path.contains("/Tablet")).count();
            assert_eq!(tablets, (total - dose).max(0) as usize, "{app} dose {dose}");
        }
    }
}
