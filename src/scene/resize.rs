use super::*;

pub(super) fn poketter_scrollbar(view: &PokeView, measure: Option<fn(&str, f32) -> f32>, items: &mut [Item]) {
    let Some(clip) = items.iter().find(|i| i.path == "poke").map(|i| i.rect) else {
        return;
    };
    let Some(track) = items
        .iter()
        .find(|i| i.path.ends_with("/App_Poketter_2D/Scrollbar Vertical"))
        .map(|i| i.rect)
    else {
        return;
    };
    let Some(handle) = items
        .iter_mut()
        .find(|i| i.path.ends_with("/Scrollbar Vertical/Sliding Area/Handle"))
    else {
        return;
    };
    let total = poke_content_height_measured(&view.tweets, view.extra, clip.w, measure)
        + if view.loading.is_some() { 58.0 } else { 0.0 };
    let fraction = (clip.h / total.max(1.0)).min(1.0);
    let progress = (view.scroll / (total - clip.h).max(1.0)).clamp(0.0, 1.0);
    handle.rect.h = track.h * fraction + (1.0 - fraction) * 20.0f32.min(track.h);
    handle.rect.y = track.y + (track.h - handle.rect.h) * (1.0 - progress);
}

#[test]
fn poketter_localized_heading_and_scrollbar_follow_the_visible_feed() {
    let p = prefabs();
    let rect = Rect {
        x: 450.0,
        y: 258.0,
        w: 820.0,
        h: 600.0,
    };
    let layout = |scroll| {
        let view = PokeView {
            tweets: vec![
                PokeTweet {
                    text: "a\nb".into(),
                    ..Default::default()
                };
                8
            ],
            scroll,
            ..Default::default()
        };
        window_layout_dyn(
            &p,
            "Poketter",
            "Window",
            rect,
            &|_| None,
            &Dyn {
                poke: Some(&view),
                ..Default::default()
            },
        )
        .0
    };
    let first = layout(0.0);
    let title = first
        .iter()
        .find(|i| i.path.ends_with("/App_Poketter_2D/Title"))
        .unwrap();
    assert!(matches!(&title.kind, Kind::Text { text, .. } if Some(text.clone()) == sys_text("poketter_name")));
    let track = first
        .iter()
        .find(|i| i.path.ends_with("/Scrollbar Vertical"))
        .unwrap()
        .rect;
    let handle = |items: &[Item]| {
        items
            .iter()
            .find(|i| i.path.ends_with("/Sliding Area/Handle"))
            .unwrap()
            .rect
    };
    let top = handle(&first);
    assert!(top.h > 20.0 && top.h < track.h);
    assert!((top.y + top.h - track.y - track.h).abs() < 0.01);
    assert_eq!(handle(&layout(5000.0)).y, track.y);
    assert_eq!(poke_body_height(2), 48.0);
    assert_eq!(poke_body_height(5), 132.0);
    assert_eq!(poke_body_height(6), 160.0);
}

pub(super) fn poketter_header(p: &Prefabs, app: &str, rect: Rect, items: &mut [Item]) {
    let data = crate::windows::app_data();
    let Some(spec) = data.get(app) else { return };
    if rect.w >= spec.w {
        return;
    }
    let native = Rect { w: spec.w, ..rect };
    let (Some(src), Some(dst)) = (nakami_rect(p, app, native), nakami_rect(p, app, rect)) else {
        return;
    };
    let Some(root) = p.apps.get(app).and_then(|a| a.tree.first()) else {
        return;
    };
    let Some(title) = root.children.iter().find(|n| n.name == "Title") else {
        return;
    };
    let scale = (dst.w / src.w).clamp(0.0, 1.0);
    let mut header = layout(&title.xf, layout(&root.xf, src));
    header.x = dst.x + (header.x - src.x) * scale;
    header.y += header.h * (1.0 - scale);
    header.w *= scale;
    header.h *= scale;
    if let Some(item) = items.iter_mut().find(|i| i.path.ends_with("/App_Poketter_2D/Title")) {
        item.rect = header;
        if let Kind::Text { size, .. } = &mut item.kind {
            *size *= scale;
        }
    }
}

#[test]
fn poketter_and_result_keep_wrapped_text_clear_of_scrollbar() {
    let p = prefabs();
    fn measure(s: &str, size: f32) -> f32 {
        static FONT: std::sync::OnceLock<fontdue::Font> = std::sync::OnceLock::new();
        let font = FONT.get_or_init(|| {
            let bytes = std::fs::read("assets/font/DinkieBitmap-9px_0.ttf").unwrap();
            fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap()
        });
        s.chars().map(|ch| font.metrics(ch, size).advance_width).sum()
    }
    let text = crate::master::tweet()
        .find("Dougasite_Tweet007")
        .unwrap()
        .str("UraBodyRu")
        .to_owned();
    assert!(!text.is_empty());
    let view = PokeView {
        tweets: vec![
            PokeTweet {
                text,
                day: Some(5),
                ..Default::default()
            };
            8
        ],
        ..Default::default()
    };
    for (app, w, h) in [
        ("Poketter", 820., 600.),
        ("Result", 820. * 0.926, 1028. * 0.926),
        ("Poketter", 690., 600.),
        ("Result", 690., 800.),
    ] {
        let rect = Rect { x: 40., y: 30., w, h };
        let items = window_layout_dyn(
            &p,
            app,
            "Window",
            rect,
            &|_| None,
            &Dyn {
                poke: Some(&view),
                poke_measure: Some(measure),
                ..Default::default()
            },
        )
        .0;
        let masks = clip_views(&items);
        let find = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).unwrap();
        let title = find("/App_Poketter_2D/Title");
        let area = clip_for(&masks, &title.path).unwrap();
        assert!((title.rect.x - area.x - 23. * area.w / 798.).abs() < 0.1);
        let track = find("/Scrollbar Vertical").rect;
        let handle = find("/Sliding Area/Handle").rect;
        assert!(handle.h < track.h && (handle.y + handle.h - track.y - track.h).abs() < 0.01);
        let body = find("poke/body").rect;
        if w == 820. {
            assert_eq!((body.x - rect.x, body.w, title.rect.h), (132., 624., 26.));
        }
        for i in items.iter().filter(|i| i.path == "poke/body") {
            let Kind::Text { text, size, .. } = &i.kind else {
                panic!()
            };
            assert!(measure(text, *size) <= i.rect.w);
            assert!(i.rect.x + i.rect.w <= track.x, "{app} {w}: {:?} {track:?}", i.rect);
        }
    }
}

#[test]
fn poketter_header_preserves_original_inset_when_window_is_narrow() {
    let p = prefabs();
    let app = &crate::windows::app_data()["Poketter"];
    let native = Rect {
        x: 40.0,
        y: 30.0,
        w: app.w,
        h: app.h,
    };
    let source = nakami_rect(&p, "Poketter", native).unwrap();
    let (original, _) = window_layout(&p, "Poketter", "Цвитор", native, &|_| None);
    let title = |items: &[Item]| {
        items
            .iter()
            .find(|i| i.path.ends_with("/App_Poketter_2D/Title"))
            .unwrap()
            .rect
    };
    let expected = title(&original);
    assert!((expected.x - source.x - 23.0).abs() < 0.1);
    for (w, h) in [(app.w * 0.926, app.h * 0.926), (app.w * 0.926, 800.0)] {
        let rect = Rect { w, h, ..native };
        let area = nakami_rect(&p, "Poketter", rect).unwrap();
        let (items, _) = window_layout(&p, "Poketter", "Цвитор", rect, &|_| None);
        let actual = title(&items);
        assert!(actual.x > area.x && actual.x + actual.w <= area.x + area.w);
        assert!(((actual.x - area.x) / area.w - (expected.x - source.x) / source.w).abs() < 0.0001);
    }
}

#[test]
fn poketter_header_keeps_prefab_top_center_anchor_on_expansion() {
    let p = prefabs();
    for (w, h) in [(820., 600.), (1200., 600.), (820., 1030.), (1200., 1030.)] {
        let rect = Rect {
            x: 1436. - w,
            y: 1030. - h,
            w,
            h,
        };
        let area = nakami_rect(&p, "Poketter", rect).unwrap();
        let (items, _) = window_layout(&p, "Poketter", "Цвитор", rect, &|_| None);
        let title = items
            .iter()
            .find(|i| i.path.ends_with("/App_Poketter_2D/Title"))
            .unwrap()
            .rect;
        assert!(
            (title.x - (area.x + area.w * 0.5 - 376.)).abs() < 0.1,
            "{rect:?} {title:?}"
        );
        assert!((title.y + title.h - area.y - area.h).abs() < 0.1);
        assert!((title.w - 474.).abs() < 0.1 && (title.h - 26.).abs() < 0.1);
    }
}

pub(super) fn source(p: &Prefabs, app: &str, rect: Rect) -> Option<Rect> {
    static DATA: std::sync::OnceLock<std::collections::HashMap<String, crate::windows::AppData>> =
        std::sync::OnceLock::new();
    let d = DATA.get_or_init(crate::windows::app_data).get(app)?;
    if d.is2d
        || matches!(
            app,
            "ManualHaishin"
                | "Webcam"
                | "Dinder"
                | "TaskManager"
                | "TaskManagerforResult"
                | "TaskManagerForDebug"
                | "MyPicture"
                | "ImageViewer"
                | "medamaImage"
                | "Keijiban"
                | "KeijibanMini"
                | "Mail"
                | "CrashMail"
        )
        || TEXT_PAGES.contains(&app)
        || app.starts_with("Ideon_") && app != "Ideon_taiki"
    {
        return None;
    }
    if app == "GoOut" && rect.w >= d.w && rect.h >= d.h {
        return Some(Rect {
            w: 1048.,
            h: 712.,
            ..rect
        });
    }
    if rect.w <= d.w && rect.h <= d.h {
        return None;
    }
    let base = Rect {
        w: rect.w.min(d.w),
        h: rect.h.min(d.h),
        ..rect
    };
    nakami_rect(p, app, base).filter(|r| r.w > 0.0 && r.h > 0.0)
}

pub(super) fn place(r: &mut Rect, src: Rect, dst: Rect) {
    let (sx, sy) = (dst.w / src.w, dst.h / src.h);
    r.x = dst.x + (r.x - src.x) * sx;
    r.y = dst.y + (r.y - src.y) * sy;
    r.w *= sx;
    r.h *= sy;
}

pub(super) fn content(items: &mut [Item], hits: &mut [ActionHit], src: Rect, dst: Rect) {
    let (sx, sy) = (dst.w / src.w, dst.h / src.h);
    let scale = sx.min(sy);
    for item in items {
        let r = &mut item.rect;
        place(r, src, dst);
        match &mut item.kind {
            Kind::Text { size, .. } => {
                *size *= scale;
                if item.path.contains("/Map/") {
                    r.w = r.w.min(dst.w);
                    r.x = r.x.clamp(dst.x, (dst.x + dst.w - r.w).max(dst.x));
                }
            }
            Kind::Image {
                sliced: false,
                sprite: Some(_),
                ..
            } if item.path.contains("/Map/") || item.path.contains("/ShortcutPrefab") => {
                let (w, h) = (r.w * scale / sx, r.h * scale / sy);
                r.x += (r.w - w) * 0.5;
                r.y += (r.h - h) * 0.5;
                r.w = w;
                r.h = h;
            }
            _ => {}
        }
    }
    for hit in hits {
        place(&mut hit.rect, src, dst);
    }
}

#[test]
fn all_app_templates_handle_axis_and_desktop_resizes() {
    let p = prefabs();
    let data = crate::windows::app_data();
    for app in p.apps.keys() {
        let d = &data[app];
        let sc = if d.is2d { 0.926 } else { 1.0 };
        for (w, h) in [
            (d.w * sc, d.h * sc),
            (1436., d.h * sc),
            (d.w * sc, 1030.),
            (1436., 1030.),
            (1920., 1030.),
        ] {
            let rect = Rect { x: 37., y: 29., w, h };
            let (items, mut hits) = window_layout(&p, app, app, rect, &|_| None);
            clip_window_hits(&items, &mut hits);
            for r in items.iter().map(|i| i.rect).chain(hits.iter().map(|i| i.rect)) {
                assert!([r.x, r.y, r.w, r.h].into_iter().all(f32::is_finite), "{app} {rect:?}");
            }
            let area = nakami_rect(&p, app, rect).unwrap();
            if app == "GoOut" {
                let map = items.iter().find(|i| i.path.ends_with("/Map")).unwrap().rect;
                assert!((map.w - area.w).abs() < 0.1 && (map.h - area.h).abs() < 0.1);
                for pin in items.iter().filter(|i| i.path.ends_with("/Pin")) {
                    let r = pin.rect;
                    let pt = (r.x + r.w * 0.5, r.y + r.h * 0.5);
                    let action = action_at(&p, app, rect, pt).unwrap();
                    assert!(hits.iter().any(|h| h.action == action && h.rect.contains(pt)));
                }
            }
            if matches!(app.as_str(), "Asobu" | "Sleep") {
                let buttons: Vec<_> = hits.iter().filter(|h| !h.action.starts_with("win:")).collect();
                assert_eq!(buttons.len(), 3);
                for b in &buttons {
                    let pt = (b.rect.x + b.rect.w * 0.5, b.rect.y + b.rect.h * 0.5);
                    assert_eq!(action_at(&p, app, rect, pt).as_ref(), Some(&b.action));
                    assert!((pt.1 - area.y) / area.h > 0.15 && (pt.1 - area.y) / area.h < 0.65);
                }
                assert!(buttons.last().unwrap().rect.x - buttons[0].rect.x > area.w * 0.45);
            }
        }
    }
}
