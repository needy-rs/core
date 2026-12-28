use super::*;

#[test]
fn ideon_nico_thumbnail_masks_clip_both_layers_and_track_scroll() {
    let p = prefabs();
    let rect = Rect {
        x: 0.,
        y: 0.,
        w: 1300.,
        h: 950.,
    };
    let mut previous: Option<f32> = None;
    for scroll in [0., 80.] {
        let items = window_layout_dyn(
            &p,
            "Ideon_nico",
            "",
            rect,
            &|_| None,
            &Dyn {
                win_kind: Some(crate::windows::WinKind::Compact),
                scroll,
                ..Default::default()
            },
        )
        .0;
        let views = clip_views(&items);
        let layers: Vec<_> = items
            .iter()
            .filter(|i| i.path.contains("/rank (1)/GameObject/") && i.sprite().is_some())
            .collect();
        assert_eq!(layers.len(), 2);
        let mask = clip_for(&views, &layers[0].path).unwrap();
        assert_eq!((mask.w, mask.h), (174., 113.5));
        for layer in layers {
            let clipped = clip_for(&views, &layer.path).unwrap();
            assert_eq!(
                (clipped.x, clipped.y, clipped.w, clipped.h),
                (mask.x, mask.y, mask.w, mask.h)
            );
            assert!(layer.rect.x < mask.x && layer.rect.x + layer.rect.w > mask.x + mask.w);
        }
        if let Some(y) = previous {
            assert!((mask.y - y - scroll).abs() < 0.01);
        }
        previous = Some(mask.y);
    }
}

#[test]
fn ideon_compact_pages_show_all_seven_exported_photos() {
    let prefabs = prefabs();
    let apps = crate::windows::app_data();
    for (app, file, width, height) in [
        ("Ideon_wiki", "wikipedia", 596., 684.),
        ("Ideon_Insta", "insta", 596., 684.),
        ("Ideon_news", "news", 596., 692.),
        ("Ideon_hutaba", "futaba2", 596., 692.),
        ("Ideon_hutaba", "futaba", 596., 692.),
        ("Ideon_nico", "tweet_selfie_cho_net_disconnection", 174., 113.5),
        ("Ideon_nico", "seinarukana", 174., 113.5),
    ] {
        let data = &apps[app];
        let rect = Rect {
            x: 0.,
            y: 0.,
            w: data.w,
            h: data.h,
        };
        let draw = |scroll| {
            window_layout_dyn(
                &prefabs,
                app,
                "",
                rect,
                &|_| None,
                &Dyn {
                    win_kind: Some(crate::windows::WinKind::Compact),
                    scroll,
                    ..Default::default()
                },
            )
            .0
        };
        let png = format!("pics/{file}.png");
        assert!(std::path::Path::new("assets/scene").join(&png).is_file(), "{png}");
        let photo = |items: &[Item]| {
            let item = items
                .iter()
                .find(|i| i.sprite().is_some_and(|s| s.png == png))
                .unwrap_or_else(|| panic!("{app}: {png}"));
            assert!(item.alpha > 0.0);
            assert_eq!((item.rect.w, item.rect.h), (width, height));
            let clip = clip_for(&clip_views(items), &item.path).unwrap();
            (item.rect, clip)
        };
        let items = draw(0.0);
        let (area, view) = photo(&items);
        let limit = text_page_max_scroll(&items, 0.0, &|_, _, _| 0.0);
        let scroll = (view.y - area.y).clamp(0.0, limit);
        let (moved, clip) = photo(&draw(scroll));
        assert!((moved.y - area.y - scroll).abs() < 0.01, "{app}: {png}, {scroll}");
        let visible = visible_overlap(moved, clip);
        assert!(visible.w > 0.0 && visible.h > 0.0, "{app}: {png}, {moved:?}, {clip:?}");
    }
}

fn layout(v: &PicView) -> (Vec<Item>, Vec<ActionHit>) {
    let p = prefabs();
    window_layout_dyn(
        &p,
        "MyPicture",
        "t",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 1000.0,
            h: 560.0,
        },
        &|_| None,
        &Dyn {
            pics: Some(v),
            ..Default::default()
        },
    )
}

#[test]
fn folder_list_then_open_folder_with_back_cell() {
    let folders = picture_folders(&[3]);
    assert_eq!(
        folders.len(),
        picture_list()
            .iter()
            .filter(|(i, _)| !i.starts_with('@'))
            .count()
            .div_ceil(11)
            + 30
    );
    let (items, hits) = layout(&PicView {
        folders: folders.clone(),
        ..Default::default()
    });
    assert!(hits.iter().any(|h| h.action == "pic:folder:0"), "первая папка открыта");
    assert!(items.iter().any(|i| i.path == "pic/icon"));

    let cells = picture_folder_cells(0, &|id, _| id == picture_list()[1].0);
    assert!(cells.len() <= 11 && cells.iter().filter(|c| c.2).count() <= 2);
    let (items, hits) = layout(&PicView {
        folders,
        open: Some(("F".into(), cells)),
        scroll: 0.0,
    });
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    assert!(acts.contains(&"pic:back"), "{acts:?}");
    assert!(!acts.iter().any(|a| a.starts_with("pic:folder")), "список папок скрыт");
    assert!(
        items
            .iter()
            .filter(|i| i.path.starts_with("pic/") && i.path.as_bytes()[4].is_ascii_digit())
            .count()
            >= 2
    );
}

#[test]
fn picture_visible_zip_only_accepts_hits_after_unlock() {
    for unlocked in [false, true] {
        let folders = picture_folders(if unlocked { &[30] } else { &[] });
        let action = format!("pic:folder:{}", folders.len() - 1);
        let (items, hits) = layout(&PicView {
            folders,
            scroll: 10000.0,
            open: None,
        });
        let icon = items.iter().rfind(|i| i.path == "pic/icon").unwrap();
        let sprite = if unlocked {
            "icon_desktop_folder_open1_0.png"
        } else {
            "icon_desktop_folder_zip_0.png"
        };
        assert_eq!(icon.sprite().unwrap().png, sprite);
        assert!(items
            .iter()
            .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "30")));
        let center = (icon.rect.x + 32.0, icon.rect.y + 32.0);
        assert_eq!(
            hits.iter().any(|h| h.action == action && h.rect.contains(center)),
            unlocked
        );
    }
}

#[test]
fn open_folder_pictures_fit_without_stretching() {
    let cells = picture_folder_cells(0, &|id, _| id == picture_list()[1].0);
    let (items, _) = layout(&PicView {
        folders: picture_folders(&[]),
        open: Some(("F".into(), cells.clone())),
        scroll: 0.0,
    });
    let imgs: Vec<&Item> = items
        .iter()
        .filter(|i| matches!(i.kind, Kind::ImageFit { .. }))
        .collect();
    assert_eq!(
        imgs.iter()
            .filter(|i| i.sprite().unwrap().png != "pics/NoImagePicture.png")
            .count(),
        cells.iter().filter(|c| c.2).count()
    );
    assert!(
        imgs.iter().all(|i| i.rect.w <= 280.01 && i.rect.h <= 155.01),
        "{:?}",
        imgs.iter().map(|i| i.rect).collect::<Vec<_>>()
    );
    let overlap = |a: Rect, b: Rect| a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
    for t in items.iter().filter(|i| i.path == "pic/title") {
        assert!(
            !imgs.iter().any(|i| overlap(i.rect, t.rect)),
            "подпись {:?} на картинке",
            t.rect
        );
    }
}

#[test]
fn unseen_picture_keeps_title_and_only_opens_placeholder() {
    let cells = picture_folder_cells(0, &|_, _| false);
    let mut view = PicView {
        folders: picture_folders(&[]),
        open: Some(("F".into(), cells)),
        scroll: 0.0,
    };
    let (items, hits) = layout(&view);
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Credits")));
    assert!(hits.iter().any(|h| h.action == "pic:file:NoImagePicture"));
    assert!(items
        .iter()
        .any(|i| i.sprite().is_some_and(|s| s.png == "pics/NoImagePicture.png")));
    assert!(hits
        .iter()
        .filter(|h| h.action.starts_with("pic:"))
        .all(|h| h.action == "pic:back" || h.action == "pic:file:NoImagePicture"));
    view.scroll = 10000.0;
    let (items, hits) = layout(&view);
    assert!(items.iter().any(|i| i.path == "pic/10"));
    assert!(!hits.iter().any(|h| h.action == "pic:back"));
}
