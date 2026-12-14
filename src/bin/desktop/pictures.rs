use macroquad::prelude::*;
use super::get_time;
use needy::{cursor, scene};
use std::collections::HashMap;
use super::textures::USED_TEX;

pub(super) fn pic_view(settings: &needy::settings::Settings, open: Option<usize>, scroll: f32) -> scene::PicView {
    let folders = scene::picture_folders(&settings.unlocked_zip);
    let open_n = std::env::var("NEEDY_PICS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let list = scene::picture_list();
    let seen = |id: &str, file: &str| list.iter().position(|(i, _)| i == id).is_some_and(|p| p < open_n) || settings.image_history.iter().any(|i| i == file);
    let open = open.filter(|n| *n < folders.len()).map(|n| (folders[n].0.clone(), scene::picture_folder_cells(n, &seen)));
    scene::PicView { folders, open, scroll }
}




pub(super) fn image_viewer_file(action: &str) -> Option<&str> {
    let f = action.strip_prefix("poke:img:")?;
    (!f.is_empty() && f != "MV_thumbnail").then_some(f)
}

pub(super) fn pic_action(act: &str, open: &mut Option<usize>, scroll: &mut f32) -> Option<String> {
    let rest = act.strip_prefix("pic:")?;
    if rest == "back" { *open = None; *scroll = 0.0; return None; }
    if let Some(n) = rest.strip_prefix("folder:").and_then(|n| n.parse().ok()) { *open = Some(n); *scroll = 0.0; return None; }
    scene::picture_list().into_iter().find(|(i, _)| i == rest).map(|(_, f)| f)
}


pub(super) fn draw_viewer(tex: &HashMap<String, Option<Texture2D>>, file: &str) {
    USED_TEX.with(|u| { u.borrow_mut().insert(format!("pics/{file}.png")); });
    let backdrop = if super::ADAPTIVE { Color::new(0.0, 0.0, 1.0, 0.85) } else { Color::new(0.0, 0.0, 0.0, 0.85) };
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), backdrop);
    if let Some(Some(t)) = tex.get(&format!("pics/{file}.png")) {
        let sc = ((screen_width() - 40.0) / t.width()).min((screen_height() - 40.0) / t.height());
        let (w, h) = (t.width() * sc, t.height() * sc);
        draw_texture_ex(t, (screen_width() - w) / 2.0, (screen_height() - h) / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }
}

pub(super) struct OmakeState {
    pub(super) open: Option<usize>,
    pub(super) revealed: usize,
    pub(super) next_reveal: f64,
    pub(super) show_continue: bool,
    pub(super) finished_open: bool,
}

impl OmakeState {
    pub(super) fn new(open: Option<usize>) -> Self {
        let revealed = open.map(|n| scene::omake_pics(n).len()).unwrap_or(0);
        Self { open, revealed, next_reveal: get_time(), show_continue: open.is_some(), finished_open: open.is_some() }
    }
}

pub(super) fn gallery_cursor(hits: &[scene::ActionHit], viewer_open: bool, pt: (f32, f32)) -> cursor::Kind {
    let over_clickable = viewer_open || hits.iter().any(|h| h.rect.contains(pt));
    cursor::pick(cursor::Hover { over_clickable, edge: None, waiting: false, denied: false })
}
