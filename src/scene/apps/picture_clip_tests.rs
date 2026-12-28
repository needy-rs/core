use super::*;

fn bounds(r: Rect) -> (f32, f32, f32, f32) {
    (r.x, r.y, r.w, r.h)
}

fn pictures(scroll: f32) -> PicView {
    PicView {
        open: Some((
            "Folder".into(),
            (0..11)
                .map(|i| (format!("Title{i}"), format!("file{i}"), i != 3))
                .collect(),
        )),
        scroll,
        ..Default::default()
    }
}

#[test]
fn picture_clip_preserves_full_image_fit_and_clips_only_hits() {
    for w in [948.0, 200.0] {
        for h in [480.0, 200.0, 80.0] {
            let area = Rect { x: 10.0, y: 20.0, w, h };
            for scroll in [0.0, 45.0, 70.0, 150.0, 172.0, 10000.0] {
                let (mut items, mut hits) = (vec![], vec![]);
                pic_items(&pictures(scroll), area, &mut items, &mut hits);
                let clips = clip_views(&items);
                for item in &items {
                    assert_eq!(bounds(clip_for(&clips, &item.path).unwrap()), bounds(area));
                    let visible = visible_overlap(item.rect, area);
                    assert!(visible.w > 0.0 && visible.h > 0.0);
                    if matches!(&item.kind, Kind::ImageFit { .. }) {
                        assert_eq!((item.rect.w, item.rect.h), (280.0, 155.0));
                        let file = item
                            .sprite()
                            .unwrap()
                            .png
                            .trim_start_matches("pics/")
                            .trim_end_matches(".png");
                        let hit = hits
                            .iter()
                            .find(|hit| hit.action == format!("pic:file:{file}"))
                            .unwrap();
                        assert_eq!(bounds(hit.rect), bounds(visible));
                    }
                    if item.path == "pic/fallback" {
                        assert!(items.iter().any(|image| matches!(image.kind, Kind::ImageFit { .. })
                            && bounds(image.rect) == bounds(item.rect)));
                    }
                }
                for hit in &hits {
                    assert_eq!(bounds(hit.rect), bounds(visible_overlap(hit.rect, area)));
                }
            }
        }
    }
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 948.0,
        h: 480.0,
    };
    let (mut items, mut hits) = (vec![], vec![]);
    pic_items(&pictures(70.0), area, &mut items, &mut hits);
    let image = items.iter().find(|item| item.path == "pic/0").unwrap();
    assert!(image.rect.y + image.rect.h > area.y + area.h);
    let hit = hits.iter().find(|hit| hit.action == "pic:file:file0").unwrap();
    assert!(hit.rect.h < image.rect.h);
    assert_eq!(hit.rect.y + hit.rect.h, area.y + area.h);
    assert!(items.iter().any(|item| item.path == "pic/fallback"));
}

#[test]
fn picture_folder_and_back_clip_independently_from_their_titles() {
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 948.0,
        h: 480.0,
    };
    let mut view = PicView {
        folders: (0..50).map(|i| (format!("Folder{i}"), i == 1)).collect(),
        scroll: 100.0,
        ..Default::default()
    };
    let (mut items, mut hits) = (vec![], vec![]);
    pic_items(&view, area, &mut items, &mut hits);
    let hit = hits.iter().find(|hit| hit.action == "pic:folder:0").unwrap();
    assert_eq!(bounds(hit.rect), (74.0, 472.0, 64.0, 28.0));
    assert!(!hits.iter().any(|hit| hit.action == "pic:folder:1"));
    view.scroll = 140.0;
    items.clear();
    hits.clear();
    pic_items(&view, area, &mut items, &mut hits);
    assert!(!hits.iter().any(|hit| hit.action == "pic:folder:0"));
    assert!(items
        .iter()
        .any(|item| matches!(&item.kind, Kind::Text { text, .. } if text == "Folder0")));
    items.clear();
    hits.clear();
    pic_items(&pictures(150.0), area, &mut items, &mut hits);
    let back = hits.iter().find(|hit| hit.action == "pic:back").unwrap();
    assert_eq!(bounds(back.rect), (140.0, 478.0, 64.0, 22.0));
    items.clear();
    hits.clear();
    pic_items(&pictures(172.0), area, &mut items, &mut hits);
    assert!(!hits.iter().any(|hit| hit.action == "pic:back"));
    assert!(items
        .iter()
        .any(|item| matches!(&item.kind, Kind::Text { text, .. } if text == "Folder")));
}

#[test]
fn picture_edges_clip_fallback_and_text_without_resizing_them() {
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 948.0,
        h: 400.0,
    };
    let (mut items, mut hits) = (vec![], vec![]);
    pic_items(&pictures(0.0), area, &mut items, &mut hits);
    let fallback = items.iter().find(|item| item.path == "pic/fallback").unwrap();
    assert_eq!(bounds(fallback.rect), (352.0, -54.5, 280.0, 155.0));
    let hit = hits.iter().find(|hit| hit.action == "pic:file:NoImagePicture").unwrap();
    assert_eq!(bounds(hit.rect), (352.0, 20.0, 280.0, 80.5));
    let area = Rect { h: 480.0, ..area };
    items.clear();
    hits.clear();
    pic_items(&pictures(210.0), area, &mut items, &mut hits);
    let title = items
        .iter()
        .find(|item| matches!(&item.kind, Kind::Text { text, .. } if text == "Title0"))
        .unwrap();
    assert_eq!((title.rect.y, title.rect.h), (477.5, 26.0));
    assert_eq!(visible_overlap(title.rect, area).h, 22.5);
    assert!(!hits.iter().any(|hit| hit.action == "pic:file:file0"));
    let area = Rect { w: 150.0, ..area };
    items.clear();
    hits.clear();
    pic_items(&pictures(0.0), area, &mut items, &mut hits);
    let back = hits.iter().find(|hit| hit.action == "pic:back").unwrap();
    assert_eq!((back.rect.x, back.rect.w), (140.0, 20.0));
    let title = items
        .iter()
        .find(|item| matches!(&item.kind, Kind::Text { text, .. } if text == "Folder"))
        .unwrap();
    assert_eq!(title.rect.w, 200.0);
    assert_eq!(visible_overlap(title.rect, area).w, 88.0);
}

#[test]
fn picture_window_clip_intersects_viewport_and_matches_hits() {
    let p = prefabs();
    for (open, w, h) in [
        (false, 1000.0, 560.0),
        (false, 500.0, 300.0),
        (false, 1200.0, 700.0),
        (true, 1000.0, 560.0),
        (true, 500.0, 300.0),
        (true, 1200.0, 700.0),
    ] {
        let view = if open {
            pictures(150.0)
        } else {
            PicView {
                folders: vec![("Folder".into(), false); 50],
                scroll: 100.0,
                ..Default::default()
            }
        };
        let (items, hits) = window_layout_dyn(
            &p,
            "MyPicture",
            "t",
            Rect { x: 0.0, y: 0.0, w, h },
            &|_| None,
            &Dyn {
                pics: Some(&view),
                ..Default::default()
            },
        );
        let viewport = items.iter().find(|item| item.path == "pic/clip").unwrap().rect;
        let window = items.iter().find(|item| item.path.ends_with("/winclip")).unwrap().rect;
        let expected = visible_overlap(viewport, window);
        let clips = clip_views(&items);
        for item in items.iter().filter(|item| item.path.starts_with("pic/")) {
            assert_eq!(bounds(clip_for(&clips, &item.path).unwrap()), bounds(expected));
        }
        for hit in hits.iter().filter(|hit| hit.action.starts_with("pic:")) {
            assert_eq!(bounds(hit.rect), bounds(visible_overlap(hit.rect, expected)));
        }
        assert!(clip_for(&clips, "unrelated/image").is_none());
    }
}
