use super::*;

fn layout(v: &JineView) -> Vec<Item> {
    let p = prefabs();
    window_layout_dyn(
        &p,
        "Jine",
        "J",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 574.0,
            h: 630.0,
        },
        &|_| None,
        &Dyn {
            jine: Some(v),
            ..Default::default()
        },
    )
    .0
}

fn has(items: &[Item], t: &str) -> bool {
    items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
}

#[test]
fn jine_photos_match_resource_filenames_and_ame_prefab() {
    let p = prefabs();
    let image = find_by_name(&p.extra["App_Jine_Ame_2D"][0], "Image2D").unwrap();
    assert_eq!(image.xf.size, Some([299.0, 177.0]));
    let mut photos = Vec::new();
    for row in &jine_line_table().0 {
        let token = format!("\u{1}line:{}", row.id());
        let ame = row.str("Speaker") == "ame";
        let JineMsg::Text { photo, .. } = parse_jine_msg(ame, &token) else {
            panic!()
        };
        let file = row.str("ImageId");
        if matches!(file, "" | "N/A" | "”") {
            assert_eq!(photo, None);
            continue;
        }
        assert_eq!(photo, Some(file));
        assert!(std::path::Path::new(&format!("assets/scene/pics/{file}.png")).is_file());
        photos.push((row.id(), file));
        let v = JineView {
            msgs: vec![(ame, token)],
            births: vec![0.0],
            now: 0.2,
            ..Default::default()
        };
        let (items, hits) = window_layout_dyn(
            &p,
            "Jine",
            "J",
            Rect {
                x: 0.0,
                y: 0.0,
                w: 574.0,
                h: 630.0,
            },
            &|_| None,
            &Dyn {
                jine: Some(&v),
                ..Default::default()
            },
        );
        let balloon = items.iter().find(|i| i.path == "jine/balloon").unwrap();
        let pic = items.iter().find(|i| i.path == "jine/photo").unwrap();
        assert_eq!(pic.sprite().unwrap().png, format!("pics/{file}.png"));
        assert_eq!(pic.alpha, 1.0);
        assert_eq!(balloon.alpha, 0.75);
        assert_eq!(pic.rect.x, balloon.rect.x);
        assert_eq!(Some([pic.rect.w, pic.rect.h]), image.xf.size);
        assert!((balloon.rect.y - pic.rect.y - pic.rect.h - 10.0).abs() < 0.01);
        assert_eq!(
            hits.iter()
                .find(|h| h.action == format!("jine:img:{file}"))
                .unwrap()
                .rect,
            pic.rect
        );
    }
    photos.sort();
    assert_eq!(
        photos,
        [
            ("Ending_Happy_JINE001", "tweet_selfie_cho_happy_end"),
            ("Event_Flower_JINE001", "hana"),
            ("Event_Test_JINE001", "ink"),
            ("LineWeekDay022", "juuen"),
        ]
    );
}

#[test]
fn jine_photo_hit_follows_visible_part_while_scrolling() {
    let p = prefabs();
    let mut v = JineView {
        msgs: vec![(true, "old".into()); 14],
        ..Default::default()
    };
    v.msgs.push((true, "\u{1}line:Event_Flower_JINE001".into()));
    for scroll in [100.0, 210.0] {
        v.scroll = scroll;
        let (items, hits) = window_layout_dyn(
            &p,
            "Jine",
            "J",
            Rect {
                x: 45.0,
                y: 60.0,
                w: 574.0,
                h: 630.0,
            },
            &|_| None,
            &Dyn {
                jine: Some(&v),
                ..Default::default()
            },
        );
        let pic = items.iter().find(|i| i.path == "jine/photo");
        let hit = hits.iter().find(|h| h.action == "jine:img:hana");
        if scroll == 100.0 {
            let rect = pic.unwrap().rect;
            let clip = clip_for(&clip_views(&items), "jine/photo").unwrap();
            let visible = visible_overlap(rect, clip);
            assert!(visible.h > 0.0 && visible.h < rect.h);
            assert_eq!(hit.unwrap().rect, visible);
        } else {
            assert!(pic.is_none() && hit.is_none());
        }
    }
}

#[test]
fn latest_button_uses_the_exported_sprite_and_hit_rect() {
    let p = prefabs();
    for show_latest in [false, true] {
        let v = JineView {
            show_latest,
            ..Default::default()
        };
        let r = Rect {
            x: 120.0,
            y: 80.0,
            w: 574.0,
            h: 630.0,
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
        let button = items
            .iter()
            .find(|i| i.sprite().is_some_and(|s| s.png == "JINE_button_tobottom_0.png"));
        let target = hits.iter().find(|h| h.action == "jine:bottom");
        assert_eq!(button.is_some(), show_latest);
        assert_eq!(button.map(|i| i.rect), target.map(|h| h.rect));
    }
}

#[test]
fn jine_ru_nbsp_is_rendered_as_plain_space() {
    let raw = jine_line_text_lang("Day0_JINE004", crate::stream::Lang::Ru);
    assert!(raw.contains('\u{a0}'), "исходник содержит NBSP: {raw:?}");
    let shown = strip_rich(&raw);
    assert!(!shown
        .chars()
        .any(|c| matches!(c, '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{200a}' | '\u{202f}')));
    assert!(shown.contains("интернет — отвратительное место"), "{shown:?}");

    let tok = "\u{1}line:Day0_JINE004".to_string();
    let cell = jine_cell(true, &tok, 500.0);
    assert!(!cell.lines.is_empty());
    assert!(
        cell.lines.iter().all(|l| !l.contains('\u{a0}')),
        "в ячейке остался NBSP: {:?}",
        cell.lines
    );

    assert_eq!(shown.chars().count(), raw.replace('\u{a0}', " ").chars().count());
}

#[test]
fn jine_text_stays_inside_its_balloon() {
    let long = format!(
        "{}{}",
        "очень длинная реплика ".repeat(5),
        "интернет — отвратительное место, полное боли и пороков"
    );
    let v = JineView {
        msgs: vec![(true, long)],
        ..Default::default()
    };
    let items = layout(&v);
    let b = items.iter().find(|i| i.path == "jine/balloon").expect("балун").rect;
    let texts: Vec<&Item> = items.iter().filter(|i| i.path == "jine/text").collect();
    assert!(texts.len() > 1, "длинная реплика переносится на несколько строк");
    for t in texts {
        assert!(
            t.rect.x >= b.x - 0.01 && t.rect.x + t.rect.w <= b.x + b.w + 0.01,
            "текст шире балуна: {:?} / {:?}",
            t.rect,
            b
        );
        assert!(
            t.rect.y >= b.y - 0.01 && t.rect.y + t.rect.h <= b.y + b.h + 0.01,
            "текст вылез из балуна: {:?} / {:?}",
            t.rect,
            b
        );
    }
}

#[test]
fn jine_message_fade_matches_jine_cell2d() {
    assert_eq!(jine_msg_fade(false, 0.0), 0.0);
    assert_eq!(jine_msg_fade(false, 0.4), 1.0, "JineCell2D.setData: DOFade(0.4f, 1f)");
    assert_eq!(jine_msg_fade(false, 5.0), 1.0);
    assert_eq!(jine_msg_fade(true, 0.0), 0.0);
    assert_eq!(jine_msg_fade(true, 0.2), 1.0, "setDay/setDayPart: DOFade(0.2f, 1f)");
    let mid_msg = jine_msg_fade(false, 0.2);
    let mid_sep = jine_msg_fade(true, 0.1);
    assert_eq!(mid_msg, 0.75);
    assert_eq!(mid_sep, 0.75);
    assert_eq!(jine_msg_fade(false, -1.0), 0.0, "до рождения — прозрачно");
}

#[test]
fn jine_new_cell_fades_in_while_old_cells_stay_opaque() {
    let v = JineView {
        msgs: vec![(true, "old".into()), (true, "new".into())],
        births: vec![0.0, 0.2],
        now: 0.4,
        ..Default::default()
    };
    let items = layout(&v);
    let alpha_of = |items: &[Item], text: &str| {
        items
            .iter()
            .find(|i| matches!(&i.kind, Kind::Text { text: t, .. } if t == text))
            .map(|i| i.alpha)
            .unwrap()
    };
    assert_eq!(alpha_of(&items, "old"), 1.0);
    assert!(
        alpha_of(&items, "new") > 0.0 && alpha_of(&items, "new") < 1.0,
        "новая ячейка ещё проявляется"
    );
    let done = JineView {
        msgs: vec![(true, "new".into())],
        births: vec![0.0],
        now: 0.4,
        ..Default::default()
    };
    assert_eq!(alpha_of(&layout(&done), "new"), 1.0, "0.4 с прошло — уже непрозрачное");
    let v = JineView {
        msgs: vec![(true, "new".into())],
        births: vec![0.2],
        now: 0.2,
        ..Default::default()
    };
    let items = layout(&v);
    assert_eq!(alpha_of(&items, "new"), 0.0, "в кадр рождения ячейка прозрачна");

    let plain = JineView {
        msgs: vec![(true, "no birth".into())],
        ..Default::default()
    };
    assert_eq!(
        layout(&plain).iter().find(|i| i.path == "jine/balloon").unwrap().alpha,
        1.0
    );
}

#[test]
fn jine_separator_fades_faster_than_message() {
    let v = JineView {
        msgs: vec![(true, "\u{1}day:4".into()), (true, "\u{1}part:1".into())],
        births: vec![0.0, 0.0],
        now: 0.05,
        ..Default::default()
    };
    let items = layout(&v);
    assert!(items
        .iter()
        .filter(|i| i.path == "jine/separator")
        .all(|i| i.alpha > 0.0 && i.alpha < 1.0));
    let msg = JineView {
        msgs: vec![(true, "hi".into())],
        births: vec![0.0],
        now: 0.05,
        ..Default::default()
    };
    let msg_items = layout(&msg);
    let sep_alpha = items.iter().find(|i| i.path == "jine/separator").unwrap().alpha;
    let msg_alpha = msg_items.iter().find(|i| i.path == "jine/balloon").unwrap().alpha;
    assert!(sep_alpha > msg_alpha, "0.2 с у сепаратора против 0.4 с у сообщения");
}

#[test]
fn scrolling_reveals_old_messages_and_hides_new() {
    let msgs: Vec<(bool, String)> = (0..14).map(|i| (i % 2 == 0, format!("msg{i:02}"))).collect();
    let base = JineView {
        msgs,
        ..Default::default()
    };
    let bottom = layout(&base);
    assert!(
        has(&bottom, "msg13") && !has(&bottom, "msg00"),
        "без прокрутки видны новые"
    );
    let up = layout(&JineView {
        msgs: base.msgs.clone(),
        scroll: 700.0,
        ..Default::default()
    });
    assert!(
        has(&up, "msg00") && !has(&up, "msg13"),
        "прокрутка вверх открывает старые"
    );
}

#[test]
fn free_form_input_replaces_stickers() {
    let v = JineView {
        msgs: vec![(true, "q".into())],
        input: Some("hello".into()),
        ..Default::default()
    };
    let items = layout(&v);
    assert!(has(&items, "hello_") && has(&items, "5 / 100  Enter"));
    assert!(!items.iter().any(|i| i.path.starts_with("jine/stamp")));
}

#[test]
fn free_form_panel_has_box_counter_and_send_button() {
    let p = prefabs();
    let v = JineView {
        input: Some("abc".into()),
        ..Default::default()
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "Jine",
        "J",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 574.0,
            h: 630.0,
        },
        &|_| None,
        &Dyn {
            jine: Some(&v),
            ..Default::default()
        },
    );
    assert!(
        items.iter().any(|i| i.path == "jine/input"),
        "белая плашка `InputField (TMP)`"
    );
    assert!(has(&items, "abc_") && has(&items, "3 / 100  Enter"));
    let field = hits.iter().find(|h| h.action == "input:focus").unwrap();
    let send = hits.iter().find(|h| h.action == "jine:send").unwrap();
    for hit in [field, send] {
        let r = hit.rect;
        let point = (r.x + r.w * 0.5, r.y + r.h * 0.5);
        assert_eq!(
            hits.iter().rfind(|h| h.rect.contains(point)).unwrap().action,
            hit.action
        );
    }
}

#[test]
fn stickers_are_four_by_two_grid_from_top() {
    let p = prefabs();
    let (items, _) = window_layout_dyn(
        &p,
        "Jine",
        "J",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 574.0,
            h: 630.0,
        },
        &|_| None,
        &Dyn {
            jine: Some(&JineView::default()),
            ..Default::default()
        },
    );
    let cells: Vec<(usize, Rect)> = items
        .iter()
        .filter_map(|i| {
            i.path
                .strip_prefix("jine/stamp")
                .and_then(|s| s.parse::<usize>().ok())
                .map(|n| (n, i.rect))
        })
        .collect();
    assert_eq!(cells.len(), 8, "все 8 стикеров `userStamplist`");
    let y = |n: usize| cells.iter().find(|(i, _)| *i == n).unwrap().1.y;
    let x = |n: usize| cells.iter().find(|(i, _)| *i == n).unwrap().1.x;
    for n in 0..4 {
        assert!((y(n) - y(0)).abs() < 0.01, "верхний ряд");
    }
    for n in 4..8 {
        assert!((y(n) - y(4)).abs() < 0.01, "нижний ряд");
    }
    assert!(y(0) > y(4), "верхний ряд выше нижнего");
    assert!(
        x(0) < x(1) && x(1) < x(2) && x(2) < x(3),
        "четыре столбца слева направо"
    );
    assert!((x(1) - x(0) - 120.0).abs() < 0.01, "ячейка 112 + зазор 8");
}

#[test]
fn separators_follow_jine_cell2d() {
    let v = JineView {
        msgs: vec![
            (true, "hello".into()),
            (true, "\u{1}day:4".into()),
            (true, "\u{1}part:0".into()),
            (true, "\u{1}part:-1".into()),
            (true, "\u{1}sep:---".into()),
            (true, "\u{1}sepline:Jine_Label_Neta".into()),
        ],
        ..Default::default()
    };
    let items = layout(&v);
    use crate::stream::Lang;
    let langs = [
        Lang::Jp,
        Lang::En,
        Lang::Cn,
        Lang::Ko,
        Lang::Tw,
        Lang::Vn,
        Lang::Fr,
        Lang::It,
        Lang::Ge,
        Lang::Sp,
        Lang::Ru,
    ];
    let sys = crate::master::system_text_cached();
    let day_row = sys.find("Day").expect("systemtext Day");
    let day_variants: Vec<String> = langs
        .iter()
        .map(|l| {
            let base = strip_rich(crate::stream::body(day_row, *l));
            if matches!(l, Lang::Cn | Lang::Tw) {
                base.replace('N', "4")
            } else {
                format!("{base} 4")
            }
        })
        .collect();
    assert!(
        day_variants.iter().any(|t| has(&items, t)),
        "разделитель дня `NgoEx.DayText`: {day_variants:?}"
    );
    let any_lang = |id: &str, table: &crate::master::Table| {
        let r = table.find(id).unwrap_or_else(|| panic!("{id}"));
        langs.iter().any(|l| has(&items, crate::stream::body(r, *l)))
    };
    assert!(any_lang("System_Daypart0", sys), "часть дня из `System_Daypart0`");
    assert!(has(&items, "---"), "`---` для DayPart -1");
    assert!(
        any_lang("Jine_Label_Neta", jine_line_table()),
        "событийный разделитель из `line`"
    );
    assert_eq!(
        items.iter().filter(|i| i.path == "jine/separator").count(),
        5,
        "все разделители рисуются плашкой"
    );
}

#[test]
fn short_feed_starts_at_top_of_content() {
    let v = JineView {
        msgs: vec![(true, "only message".into())],
        ..Default::default()
    };
    let items = layout(&v);
    let y = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "only message"))
        .unwrap()
        .rect
        .y;
    assert!(y > 630.0 / 2.0, "`Content` прижат к верху: {y}");
}

#[test]
fn jine_stamp_accessories_follow_prefab_anchors_and_fader_lists() {
    let mut v = JineView {
        msgs: vec![(true, "\u{1}stamp:ok_5.png".into())],
        births: vec![0.0],
        now: 0.1,
        ..Default::default()
    };
    let items = layout(&v);
    let icon = items.iter().find(|i| i.path == "jine/icon").unwrap();
    let stamp = items.iter().find(|i| i.path == "jine/stampmsg").unwrap();
    assert_eq!(stamp.rect.x, icon.rect.x + 58.0);
    assert_eq!(stamp.rect.y + stamp.rect.h, icon.rect.y + icon.rect.h);
    assert_eq!(icon.alpha, jine_msg_fade(false, v.now));
    assert_eq!(stamp.alpha, 1.0);
    assert!(!items.iter().any(|i| i.path == "jine/balloon"));
    v.msgs[0].0 = false;
    assert!(!layout(&v)
        .iter()
        .any(|i| matches!(i.path.as_str(), "jine/icon" | "jine/kidoku")));
    v.read_receipts = vec![true];
    for path in ["jine/stampmsg", "jine/balloon"] {
        let items = layout(&v);
        let body = items.iter().find(|i| i.path == path).unwrap();
        let read = items.iter().find(|i| i.path == "jine/kidoku").unwrap();
        assert_eq!(read.rect.x, body.rect.x);
        assert!((read.rect.y - (body.rect.y - 20.0)).abs() < 0.001);
        assert_eq!(read.alpha, 1.0);
        v.msgs[0].1 = "OK".into();
    }
}

#[test]
fn player_message_gets_kidoku_after_read() {
    let v = JineView {
        msgs: vec![(false, "mine".into())],
        read_receipts: vec![true],
        ..Default::default()
    };
    let items = layout(&v);
    assert!(
        items.iter().any(|i| i.path == "jine/kidoku"),
        "«既読» под ответом игрока"
    );
    let mut unread = JineView {
        msgs: vec![(false, "mine".into())],
        read_receipts: vec![false],
        ..Default::default()
    };
    unread.msgs.push((true, "reply".into()));
    assert!(
        !layout(&unread).iter().any(|i| i.path == "jine/kidoku"),
        "сразу после отправки ещё не прочитано"
    );
}

#[test]
fn scroll_limit_uses_real_content_height() {
    let msgs: Vec<(bool, String)> = (0..10).map(|i| (i % 2 == 0, format!("message {i}"))).collect();
    let total = jine_content_height(&msgs, 566.0);
    assert!((jine_scroll_limit(&msgs, 566.0, 382.0) - (total - 382.0)).abs() < 0.01);
    let short = vec![(true, "hi".to_string())];
    assert_eq!(
        jine_scroll_limit(&short, 566.0, 382.0),
        0.0,
        "короткая лента не прокручивается"
    );
}

fn clip_rect(items: &[Item]) -> Rect {
    items.iter().find(|i| i.path == "jine/clip").expect("маска ленты").rect
}

#[test]
fn two_replies_are_drawn_inside_the_viewport() {
    let v = JineView {
        msgs: vec![(true, "первая".into()), (false, "вторая".into())],
        ..Default::default()
    };
    let items = layout(&v);
    let clip = clip_rect(&items);
    let balloons: Vec<&Item> = items.iter().filter(|i| i.path == "jine/balloon").collect();
    assert_eq!(balloons.len(), 2, "обе реплики в списке отрисовки");
    for b in balloons {
        assert!(
            b.rect.y >= clip.y - 0.01 && b.rect.y + b.rect.h <= clip.y + clip.h + 0.01,
            "пузырь {:?} вне Viewport {:?}",
            b.rect,
            clip
        );
    }
    assert!(has(&items, "первая") && has(&items, "вторая"));
}

#[test]
fn tall_reply_does_not_hide_the_next_one() {
    let long = "скажи, я умница в последнее время? прямо молодчинка! очень стараюсь! ".repeat(6);
    let v = JineView {
        msgs: vec![(true, long), (true, "уряяя".into())],
        ..Default::default()
    };
    let items = layout(&v);
    let clip = clip_rect(&items);
    assert_eq!(
        items.iter().filter(|i| i.path == "jine/balloon").count(),
        2,
        "обе реплики в списке отрисовки"
    );
    assert!(has(&items, "уряяя"), "последняя реплика видна");
    let last = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "уряяя"))
        .unwrap();
    assert!(
        last.rect.y >= clip.y - 0.01 && last.rect.y + last.rect.h <= clip.y + clip.h + 0.01,
        "новое сообщение внутри Viewport: {:?} vs {:?}",
        last.rect,
        clip
    );
    let old = items
        .iter()
        .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("молодчинка")))
        .unwrap();
    assert!(old.rect.y + old.rect.h > clip.y, "старая длинная реплика не исчезла");
}

#[test]
fn scroll_to_bottom_shows_the_latest_reply() {
    let msgs: Vec<(bool, String)> = (0..12).map(|i| (i % 2 == 0, format!("msg{i:02}"))).collect();
    let bottom = layout(&JineView {
        msgs: msgs.clone(),
        scroll: 0.0,
        ..Default::default()
    });
    assert!(
        has(&bottom, "msg11") && !has(&bottom, "msg00"),
        "внизу видна последняя реплика"
    );
    let top = layout(&JineView {
        msgs,
        scroll: 9999.0,
        ..Default::default()
    });
    assert!(
        has(&top, "msg00") && !has(&top, "msg11"),
        "прокрутка вверх открывает старые"
    );
}
