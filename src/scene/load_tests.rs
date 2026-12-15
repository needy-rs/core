use super::*;

#[test]
fn load_data_lists_days_and_new_game_buttons() {
    let p = prefabs();
    let v = LoadView { slots: [(vec![5, 1], true), (vec![], false), (vec![], false)] };
    let (items, hits) = window_layout_dyn(&p, "LoadData", "t", Rect { x: 0.0, y: 0.0, w: 900.0, h: 600.0 }, &|_| None, &Dyn { load: Some(&v), ..Default::default() });
    let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
    for a in ["ld:load:1:5", "ld:load:1:1", "ld:new:1", "ld:new:2", "ld:new:3"] { assert!(acts.contains(&a), "{a} нет в {acts:?}"); }
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Data3")));
    assert!(!acts.iter().any(|a| a.starts_with("ld:load:2")));
}
