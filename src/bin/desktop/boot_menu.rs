use needy::{game::Game, scene::Rect as SRect};

pub(super) const DD_ROW_H: f32 = 48.0;



pub(super) fn dd_visible_rows(n: usize) -> usize {
    n.min(8)
}


pub(super) fn dd_max_scroll(n: usize) -> f32 {
    n.saturating_sub(dd_visible_rows(n)) as f32 * DD_ROW_H
}



pub(super) fn dd_start(scroll: f32, n: usize) -> usize {
    ((scroll.max(0.0) / DD_ROW_H).round() as usize).min(n.saturating_sub(dd_visible_rows(n)))
}


pub(super) fn dd_row_rect(r: SRect, row: usize) -> SRect {
    SRect { x: r.x, y: r.y - (row as f32 + 1.0) * DD_ROW_H, w: r.w, h: DD_ROW_H }
}


pub(super) fn dd_list_rect(r: SRect, n: usize) -> SRect {
    let rows = dd_visible_rows(n) as f32;
    SRect { x: r.x, y: r.y - rows * DD_ROW_H, w: r.w, h: rows * DD_ROW_H }
}


pub(super) fn dd_day_at(days: &[u32], scroll: f32, r: SRect, (cx, cy): (f32, f32)) -> Option<u32> {
    let start = dd_start(scroll, days.len());
    let rows = dd_visible_rows(days.len());
    days.iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .find(|(i, _)| {
            let it = dd_row_rect(r, i - start);
            cx >= it.x && cx <= it.x + it.w && cy >= it.y && cy <= it.y + it.h
        })
        .map(|(_, d)| *d)
}


pub(super) fn dd_scroll_to_show(idx: usize, n: usize) -> f32 {
    let rows = dd_visible_rows(n);
    let s = (idx + 1).saturating_sub(rows) as f32 * DD_ROW_H;
    s.clamp(0.0, dd_max_scroll(n))
}




pub(super) fn autosave_needed(day_now: i32, last_saved_day: i32) -> bool {
    day_now != last_saved_day && day_now < 31
}




pub(super) fn load_scene_windows(g: &mut Game, roll: &mut dyn FnMut(u32) -> u32) -> String {
    g.windows.clean_on_load(g.flags.is_horror);
    needy::webcam::randomize(&g.status, g.flags.is_horror, roll)
}
