use super::*;

pub(super) fn poketter_header(p: &Prefabs, rect: Rect, items: &mut [Item]) {
    let data = crate::windows::app_data();
    let Some(app) = data.get("Poketter") else { return };
    if rect.w >= app.w { return; }
    let native = Rect { w: app.w, ..rect };
    let (Some(src), Some(dst)) = (nakami_rect(p, "Poketter", native), nakami_rect(p, "Poketter", rect)) else { return };
    let Some(root) = p.apps.get("Poketter").and_then(|a| a.tree.first()) else { return };
    let Some(title) = root.children.iter().find(|n| n.name == "Title") else { return };
    let scale = (dst.w / src.w).clamp(0.0, 1.0);
    let mut header = layout(&title.xf, layout(&root.xf, src));
    header.x = dst.x + (header.x - src.x) * scale;
    header.y += header.h * (1.0 - scale);
    header.w *= scale;
    header.h *= scale;
    if let Some(item) = items.iter_mut().find(|i| i.path.ends_with("/App_Poketter_2D/Title")) {
        item.rect = header;
        if let Kind::Text { size, .. } = &mut item.kind { *size *= scale; }
    }
}

#[test]
fn poketter_header_preserves_original_inset_when_window_is_narrow() {
    let p = prefabs();
    let app = &crate::windows::app_data()["Poketter"];
    let native = Rect { x: 40.0, y: 30.0, w: app.w, h: app.h };
    let source = nakami_rect(&p, "Poketter", native).unwrap();
    let (original, _) = window_layout(&p, "Poketter", "Цвитор", native, &|_| None);
    let title = |items: &[Item]| items.iter().find(|i| i.path.ends_with("/App_Poketter_2D/Title")).unwrap().rect;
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
        let rect = Rect { x: 1436. - w, y: 1030. - h, w, h };
        let area = nakami_rect(&p, "Poketter", rect).unwrap();
        let (items, _) = window_layout(&p, "Poketter", "Цвитор", rect, &|_| None);
        let title = items.iter().find(|i| i.path.ends_with("/App_Poketter_2D/Title")).unwrap().rect;
        assert!((title.x - (area.x + area.w * 0.5 - 376.)).abs() < 0.1, "{rect:?} {title:?}");
        assert!((title.y + title.h - area.y - area.h).abs() < 0.1);
        assert!((title.w - 474.).abs() < 0.1 && (title.h - 26.).abs() < 0.1);
    }
}

pub(super) fn source(p: &Prefabs, app: &str, rect: Rect) -> Option<Rect> {
    static DATA: std::sync::OnceLock<std::collections::HashMap<String, crate::windows::AppData>> = std::sync::OnceLock::new();
    let d = DATA.get_or_init(crate::windows::app_data).get(app)?;
    if d.is2d || matches!(app, "Webcam" | "Dinder" | "TaskManager" | "TaskManagerforResult" | "TaskManagerForDebug"
        | "MyPicture" | "ImageViewer" | "medamaImage" | "Keijiban" | "KeijibanMini" | "Mail" | "CrashMail")
        || TEXT_PAGES.contains(&app) || app.starts_with("Ideon_") && app != "Ideon_taiki" {
        return None;
    }
    if app == "GoOut" && rect.w >= d.w && rect.h >= d.h {
        return Some(Rect { w: 1048., h: 712., ..rect });
    }
    if rect.w <= d.w && rect.h <= d.h { return None; }
    let base = Rect { w: rect.w.min(d.w), h: rect.h.min(d.h), ..rect };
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
            Kind::Image { sliced: false, sprite: Some(_), .. } if item.path.contains("/Map/") || item.path.contains("/ShortcutPrefab") => {
                let (w, h) = (r.w * scale / sx, r.h * scale / sy);
                r.x += (r.w - w) * 0.5;
                r.y += (r.h - h) * 0.5;
                r.w = w;
                r.h = h;
            }
            _ => {}
        }
    }
    for hit in hits { place(&mut hit.rect, src, dst); }
}

#[test]
fn all_app_templates_handle_axis_and_desktop_resizes() {
    let p = prefabs();
    let data = crate::windows::app_data();
    for app in p.apps.keys() {
        let d = &data[app];
        let sc = if d.is2d { 0.926 } else { 1.0 };
        for (w, h) in [(d.w * sc, d.h * sc), (1436., d.h * sc), (d.w * sc, 1030.), (1436., 1030.), (1920., 1030.)] {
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
