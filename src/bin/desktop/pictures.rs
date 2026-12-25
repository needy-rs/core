use macroquad::prelude::*;
use super::get_time;
use needy::{cursor, scene};
use std::collections::HashMap;
use super::textures::USED_TEX;

pub(super) fn feed_cell_visible(post: &scene::PokeTweet, live: bool) -> bool {
    if live {
        !matches!(post.text.as_str(), "" | "N/A" | "”") && (post.text != "\"" || !post.image.is_empty())
    } else {
        !post.text.is_empty() || !post.image.is_empty()
    }
}

#[test]
fn live_and_history_cells_follow_separate_body_filters() {
    for (body, image, live, history) in [
        ("", "", false, false), ("", "photo", false, true), ("N/A", "photo", false, true),
        ("”", "photo", false, true), ("\"", "", false, true), ("\"", "photo", true, true),
        ("text", "", true, true),
    ] {
        let post = scene::PokeTweet { text: body.into(), image: image.into(), ..Default::default() };
        assert_eq!(feed_cell_visible(&post, true), live);
        assert_eq!(feed_cell_visible(&post, false), history);
    }
}

pub(super) fn feed_post(t: &needy::poketter::TweetView, user: String) -> scene::PokeTweet {
    scene::PokeTweet {
        day: t.day, text: t.text.clone(), user, icon: t.icon.clone(),
        image: t.image.clone(), cmd: t.cmd.clone(), omote: t.omote, rt: t.rt, fav: t.fav,
        replies: t.replies.clone(), ..Default::default()
    }
}

#[test]
fn restored_photo_only_post_opens_viewer_from_desktop_feed() {
    use needy::{game::Game, master, poketter::Timeline, save::SaveData, stream::Lang};
    let mut game = Game::new();
    let mut timeline = Timeline::default();
    let tweets = master::tweet();
    let replies = master::krep();
    assert!(timeline.post_on(30, &tweets, &replies, "Ending_Grand_ChoutenTweet009", &[], true, Lang::Jp, 1000, &mut |_| 0));
    game.desktop_history.tweets = std::mem::take(&mut timeline.tweets);
    let bytes = serde_json::to_vec(&SaveData::capture(&game)).unwrap();
    let loaded = serde_json::from_slice::<SaveData>(&bytes).unwrap().restore().unwrap();
    timeline.tweets = loaded.desktop_history.tweets;
    timeline.restore_localized(31, &tweets, &replies, Lang::Ru, &mut |_| panic!());
    let post = feed_post(&timeline.tweets[0], String::new());
    assert!(post.text.is_empty());
    let feed = scene::PokeView { tweets: vec![post], day: 31, ..Default::default() };
    let rect = scene::Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
    let (items, hits) = scene::window_layout_ex(&scene::prefabs(), "Poketter", "P", rect, &|_| None, None, None, None, Some(&feed), None);
    let file = hits.iter().find_map(|h| image_viewer_file(&h.action)).unwrap();
    assert_eq!(file, "tweet_selfie_cho_grand_end_006");
    let png = format!("pics/{file}.png");
    assert!(items.iter().any(|i| i.path == "poke/image0" && i.sprite().is_some_and(|s| s.png == png)));
    assert!(std::path::Path::new("assets/scene").join(png).is_file());
}

pub(super) fn unlock_credits(settings: &mut needy::settings::Settings) {
    for file in ["Ngocredits_1", "Ngocredits_2"] { settings.add_image(file); }
}

pub(super) fn pic_view(settings: &needy::settings::Settings, open: Option<usize>, scroll: f32) -> scene::PicView {
    let folders = scene::picture_folders(&settings.unlocked_zip);
    let open_n = std::env::var("NEEDY_PICS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let list = scene::picture_list();
    let seen = |_: &str, file: &str| list.iter().take(open_n).any(|(_, f)| f == file) || settings.image_history.iter().any(|i| i == file);
    let open = open.filter(|n| folders.get(*n).is_some_and(|(_, locked)| !locked)).map(|n| (folders[n].0.clone(), scene::picture_folder_cells(n, &seen)));
    scene::PicView { folders, open, scroll }
}




pub(super) fn image_viewer_file(action: &str) -> Option<&str> {
    let f = action.strip_prefix("poke:img:")?;
    (!f.is_empty() && f != "MV_thumbnail").then_some(f)
}

thread_local! {
    static FOLDER_LIST_SCROLL: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

pub(super) fn pic_action(act: &str, open: &mut Option<usize>, scroll: &mut f32) -> Option<String> {
    let rest = act.strip_prefix("pic:")?;
    if rest == "back" {
        if open.take().is_some() {
            *scroll = FOLDER_LIST_SCROLL.with(|saved| saved.replace(0.0));
        }
        return None;
    }
    if let Some(n) = rest.strip_prefix("folder:").and_then(|n| n.parse().ok()) {
        if open.is_some() || n >= scene::picture_folders(&[]).len() { return None; }
        FOLDER_LIST_SCROLL.with(|saved| saved.set(*scroll));
        *open = Some(n);
        *scroll = 0.0;
        return None;
    }
    let folder = (*open)?;
    let file = rest.strip_prefix("file:")?;
    let cells = scene::picture_folder_cells(folder, &|_, _| true);
    cells.iter().any(|(id, name, _)| name == file || (!id.starts_with('@') && file == scene::MISSING_PICTURE))
        .then(|| file.to_owned())
}

#[test]
fn picture_actions_follow_active_folder_and_discard_returned_cells() {
    let mut open = None;
    let mut scroll = 124.0;
    let photo = "pic:file:Ngocredits_1";
    pic_action("pic:folder:999", &mut open, &mut scroll);
    assert_eq!((open, scroll), (None, 124.0));
    pic_action("pic:folder:0", &mut open, &mut scroll);
    scroll = 42.0;
    pic_action("pic:folder:1", &mut open, &mut scroll);
    assert_eq!((open, scroll), (Some(0), 42.0));
    assert_eq!(pic_action(photo, &mut open, &mut scroll).as_deref(), Some("Ngocredits_1"));
    assert_eq!(pic_action("pic:file:NoImagePicture", &mut open, &mut scroll).as_deref(), Some(scene::MISSING_PICTURE));
    assert_eq!(pic_action("pic:Credits", &mut open, &mut scroll), None);
    pic_action("pic:back", &mut open, &mut scroll);
    assert_eq!(pic_action(photo, &mut open, &mut scroll), None);
    pic_action("pic:folder:1", &mut open, &mut scroll);
    assert_eq!(pic_action(photo, &mut open, &mut scroll), None);
    pic_action("pic:back", &mut open, &mut scroll);
    assert_eq!(scroll, 124.0);
}

#[test]
fn back_restores_folder_list_scroll_after_browsing_zip() {
    let last = scene::picture_folders(&[30]).len() - 1;
    let mut open = None;
    for offset in [2480.0, 0.0] {
        let mut scroll = offset;
        pic_action(&format!("pic:folder:{last}"), &mut open, &mut scroll);
        assert_eq!(open, Some(last));
        assert_eq!(scroll, 0.0);
        scroll = 496.0;
        pic_action("pic:back", &mut open, &mut scroll);
        assert_eq!(open, None);
        assert_eq!(scroll, offset);
        pic_action("pic:back", &mut open, &mut scroll);
        assert_eq!(scroll, offset);
    }
}

#[test]
fn zip_selection_requires_unlock_and_preserves_master_order() {
    let mut settings = needy::settings::Settings::default();
    let first = scene::picture_folders(&[]).len() - scene::ZIP_COUNT;
    settings.unlocked_zip.push(30);
    assert!(pic_view(&settings, Some(first), 0.0).open.is_none());
    assert!(pic_view(&settings, Some(first + 30), 0.0).open.is_none());
    let (label, cells) = pic_view(&settings, Some(first + 29), 0.0).open.unwrap();
    assert_eq!(label, "30");
    assert_eq!(cells.len(), 14);
    assert!(cells.iter().all(|c| c.2));
    assert_eq!(cells.into_iter().map(|(id, f, _)| (id, f)).collect::<Vec<_>>(), scene::omake_pics(30));
}

#[test]
fn credit_pages_with_equal_titles_open_distinct_images() {
    let mut settings = needy::settings::Settings::default();
    unlock_credits(&mut settings);
    unlock_credits(&mut settings);
    assert_eq!(settings.image_history.len(), 2);
    let mut open = Some(0);
    let mut scroll = 0.0;
    let view = pic_view(&settings, open, scroll);
    let rect = scene::Rect { x: 0.0, y: 0.0, w: 1400.0, h: 894.0 };
    let (_, hits) = scene::window_layout_dyn(&scene::prefabs(), "MyPicture", "", rect, &|_| None, &scene::Dyn { pics: Some(&view), ..Default::default() });
    let files: Vec<_> = hits.iter().filter(|h| h.action.starts_with("pic:file:"))
        .filter_map(|h| pic_action(&h.action, &mut open, &mut scroll)).take(2).collect();
    assert_eq!(files, ["Ngocredits_1", "Ngocredits_2"]);
}


fn viewer_rect(sw: f32, sh: f32, width: f32, height: f32) -> (f32, f32, f32, f32) {
    let fit = (scene::CANVAS_W / width).min(scene::CANVAS_H / height);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let k = (sw / scene::CANVAS_W).min(sh / scene::CANVAS_H);
    let (w, h) = (width * scale * k, height * scale * k);
    ((sw - w) * 0.5, (sh - h) * 0.5, w, h)
}

#[test]
fn viewer_centers_integer_upscales_and_fractional_downscales_inside_letterbox() {
    assert_eq!(viewer_rect(960., 540., 400., 300.), (180., 45., 600., 450.));
    assert_eq!(viewer_rect(2400., 1080., 3840., 2160.), (240., 0., 1920., 1080.));
    assert_eq!(viewer_rect(1920., 1200., 540., 1080.), (690., 60., 540., 1080.));
    assert_eq!(viewer_rect(0., 0., 640., 360.), (0., 0., 0., 0.));
}

pub(super) struct PictureViewer {
    pub file: String,
    start: Option<f64>,
}

impl PictureViewer {
    pub fn open(file: impl Into<String>) -> Self {
        Self { file: file.into(), start: Some(get_time()) }
    }

    pub fn instant(file: impl Into<String>) -> Self {
        Self { file: file.into(), start: None }
    }

    fn visible_fraction(&self, now: f64, screen_h: f32, top: f32, height: f32) -> f32 {
        let Some(start) = self.start else { return 1.0 };
        let progress = (now - start).clamp(0.0, 1.0).powi(3) as f32;
        ((screen_h * progress - top) / height.max(0.001)).clamp(0.0, 1.0)
    }
}

#[test]
fn viewer_reveals_from_top_with_cubic_mask_and_preserves_gallery() {
    let photo = PictureViewer { file: String::new(), start: Some(5.0) };
    assert_eq!(photo.visible_fraction(5.0, 1080., 0., 1080.), 0.0);
    assert_eq!(photo.visible_fraction(5.5, 1080., 0., 1080.), 0.125);
    assert_eq!(photo.visible_fraction(5.5, 1080., 140., 800.), 0.0);
    assert_eq!(photo.visible_fraction(6.0, 1080., 140., 800.), 1.0);
    assert_eq!(PictureViewer::instant("gallery").visible_fraction(0.0, 1080., 140., 800.), 1.0);
}

pub(super) fn draw_viewer(tex: &HashMap<String, Option<Texture2D>>, viewer: &PictureViewer) {
    let file = &viewer.file;
    USED_TEX.with(|u| { u.borrow_mut().insert(format!("pics/{file}.png")); });
    set_default_camera();
    let (sw, sh) = (screen_width(), screen_height());
    let backdrop = if super::ADAPTIVE { Color::new(0.0, 0.0, 1.0, 0.85) } else { Color::new(0.0, 0.0, 0.0, 0.85) };
    draw_rectangle(0.0, 0.0, sw, sh, backdrop);
    let texture = tex.get(&format!("pics/{file}.png")).and_then(Option::as_ref);
    let (width, height) = texture.map_or((scene::CANVAS_W, scene::CANVAS_H), |t| (t.width(), t.height()));
    let (x, y, w, h) = viewer_rect(sw, sh, width, height);
    let canvas_h = (sw / scene::CANVAS_W * scene::CANVAS_H).min(sh);
    let visible = viewer.visible_fraction(get_time(), canvas_h, y - (sh - canvas_h) * 0.5, h);
    if visible <= 0.0 { return; }
    if let Some(t) = texture {
        draw_texture_ex(t, x, y, WHITE, DrawTextureParams {
            dest_size: Some(vec2(w, h * visible)),
            source: Some(Rect::new(0.0, 0.0, width, height * visible)),
            ..Default::default()
        });
    } else if file == scene::MISSING_PICTURE {
        draw_rectangle(x, y, w, h * visible, Color::new(0.78, 0.74, 0.9, 1.0));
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
