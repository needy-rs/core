use super::*;

#[test]
fn load_history_reaches_all_thirty_days_in_each_resized_slot() {
    let p = prefabs();
    let app = &crate::windows::app_data()["LoadData"];
    let v = LoadView {
        slots: std::array::from_fn(|_| ((1..=30).rev().collect(), true)),
    };
    for scale in [1.0, 1.3] {
        let rect = Rect {
            x: 15.0,
            y: 27.0,
            w: app.w * scale,
            h: app.h * scale,
        };
        let native = Rect {
            w: app.w,
            h: app.h,
            ..rect
        };
        let scale = nakami_rect(&p, "LoadData", rect).unwrap().w / nakami_rect(&p, "LoadData", native).unwrap().w;
        let (mut items, mut hits) = window_layout_dyn(
            &p,
            "LoadData",
            "",
            rect,
            &|_| None,
            &Dyn {
                load: Some(&v),
                ..Default::default()
            },
        );
        let mut offsets = [-10.0, f32::MAX, 0.0];
        let rows = v.apply_scroll(&mut offsets, &mut items, &mut hits).map(Option::unwrap);
        assert_eq!(offsets, [0.0, rows[1].limit, 0.0]);
        assert!(hits.iter().any(|h| h.action == "ld:load:2:1"));
        assert!(!hits.iter().any(|h| h.action == "ld:load:2:30"));
        assert!(hits.iter().any(|h| h.action == "ld:load:1:30"));
        for k in 0..30 {
            offsets = [k as f32 * 200.0 * scale; 3];
            v.apply_scroll(&mut offsets, &mut items, &mut hits);
            let masks = clip_views(&items);
            for (slot, row) in rows.iter().enumerate() {
                let day = 30 - k;
                let name = format!("Data{}_Day{day}", slot + 1);
                let label = items
                    .iter()
                    .find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &name))
                    .unwrap();
                assert_eq!(clip_for(&masks, &label.path), Some(row.area));
                let action = format!("ld:load:{}:{day}", slot + 1);
                let mut targets = hits.iter().filter(|h| h.action == action);
                let hit = targets.next().unwrap().rect;
                assert!(targets.next().is_none());
                assert!((hit.w - 64.0 * scale).abs() < 0.01);
                assert!((hit.x - label.rect.x - 68.0 * scale).abs() < 0.01);
                assert!(row.area.contains((hit.x, hit.y)));
                assert!(!hit.contains((label.rect.x + label.rect.w / 2.0, label.rect.y)));
            }
        }
    }
}

#[test]
fn load_history_clips_partial_icons_and_resets_short_slots() {
    let p = prefabs();
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 900.0,
        h: 600.0,
    };
    let v = LoadView {
        slots: [((1..=30).rev().collect(), true), (vec![7], false), (vec![], false)],
    };
    let (mut items, mut hits) = window_layout_dyn(
        &p,
        "LoadData",
        "",
        rect,
        &|_| None,
        &Dyn {
            load: Some(&v),
            ..Default::default()
        },
    );
    let mut offsets = [100.0; 3];
    let rows = v.apply_scroll(&mut offsets, &mut items, &mut hits);
    assert_eq!(offsets, [100.0, 0.0, 0.0]);
    let area = rows[0].unwrap().area;
    let masks = clip_views(&items);
    for day in [30, 26] {
        let icon = items
            .iter()
            .find(|i| i.path.ends_with(&format!("/load/day{day}")))
            .unwrap();
        assert_eq!(icon.rect.w, 64.0);
        assert_eq!(clip_for(&masks, &icon.path), Some(area));
        let hit = hits.iter().find(|h| h.action == format!("ld:load:1:{day}")).unwrap();
        assert_eq!(hit.rect.w, 32.0);
        assert_eq!(hit.rect, visible_overlap(icon.rect, area));
    }
    offsets[0] = 132.0;
    v.apply_scroll(&mut offsets, &mut items, &mut hits);
    assert!(!hits.iter().any(|h| h.action == "ld:load:1:30"));
    assert_eq!(hits.iter().filter(|h| h.action.starts_with("ld:new:")).count(), 3);
}

#[test]
fn load_data_lists_days_and_new_game_buttons() {
    let p = prefabs();
    let v = LoadView {
        slots: [(vec![5, 1], true), (vec![], false), (vec![], false)],
    };
    let (items, hits) = window_layout_dyn(
        &p,
        "LoadData",
        "t",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 900.0,
            h: 600.0,
        },
        &|_| None,
        &Dyn {
            load: Some(&v),
            ..Default::default()
        },
    );
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    for a in ["ld:load:1:5", "ld:load:1:1", "ld:new:1", "ld:new:2", "ld:new:3"] {
        assert!(acts.contains(&a), "{a} нет в {acts:?}");
    }
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Data3")));
    assert!(!acts.iter().any(|a| a.starts_with("ld:load:2")));
}
