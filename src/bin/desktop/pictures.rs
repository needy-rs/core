use super::get_time;
use super::textures::USED_TEX;
use macroquad::prelude::*;
use needy::{cursor, scene};
use std::collections::HashMap;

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
        ("", "", false, false),
        ("", "photo", false, true),
        ("N/A", "photo", false, true),
        ("”", "photo", false, true),
        ("\"", "", false, true),
        ("\"", "photo", true, true),
        ("text", "", true, true),
    ] {
        let post = scene::PokeTweet {
            text: body.into(),
            image: image.into(),
            ..Default::default()
        };
        assert_eq!(feed_cell_visible(&post, true), live);
        assert_eq!(feed_cell_visible(&post, false), history);
    }
}

pub(super) fn feed_post(t: &needy::poketter::TweetView, user: String) -> scene::PokeTweet {
    scene::PokeTweet {
        day: t.day,
        text: t.text.clone(),
        user,
        icon: t.icon.clone(),
        image: t.image.clone(),
        cmd: t.cmd.clone(),
        omote: t.omote,
        rt: t.rt,
        fav: t.fav,
        replies: t.replies.clone(),
        ..Default::default()
    }
}

#[test]
fn restored_photo_only_post_opens_viewer_from_desktop_feed() {
    use needy::{game::Game, master, poketter::Timeline, save::SaveData, stream::Lang};
    let mut game = Game::new();
    let mut timeline = Timeline::default();
    let tweets = master::tweet();
    let replies = master::krep();
    assert!(timeline.post_on(
        30,
        &tweets,
        &replies,
        "Ending_Grand_ChoutenTweet009",
        &[],
        true,
        Lang::Jp,
        1000,
        &mut |_| 0
    ));
    game.desktop_history.tweets = std::mem::take(&mut timeline.tweets);
    let bytes = serde_json::to_vec(&SaveData::capture(&game)).unwrap();
    let loaded = serde_json::from_slice::<SaveData>(&bytes).unwrap().restore().unwrap();
    timeline.tweets = loaded.desktop_history.tweets;
    timeline.restore_localized(31, &tweets, &replies, Lang::Ru, &mut |_| panic!());
    let post = feed_post(&timeline.tweets[0], String::new());
    assert!(post.text.is_empty());
    let feed = scene::PokeView {
        tweets: vec![post],
        day: 31,
        ..Default::default()
    };
    let rect = scene::Rect {
        x: 0.0,
        y: 0.0,
        w: 820.0,
        h: 600.0,
    };
    let (items, hits) = scene::window_layout_ex(
        &scene::prefabs(),
        "Poketter",
        "P",
        rect,
        &|_| None,
        None,
        None,
        None,
        Some(&feed),
        None,
    );
    let file = hits.iter().find_map(|h| image_viewer_file(&h.action)).unwrap();
    assert_eq!(file, "tweet_selfie_cho_grand_end_006");
    let png = format!("pics/{file}.png");
    assert!(items
        .iter()
        .any(|i| i.path == "poke/image0" && i.sprite().is_some_and(|s| s.png == png)));
    assert!(std::path::Path::new("assets/scene").join(png).is_file());
}

pub(super) fn unlock_credits(settings: &mut needy::settings::Settings) {
    for file in ["Ngocredits_1", "Ngocredits_2"] {
        settings.add_image(file);
    }
}

pub(super) fn pic_view(settings: &needy::settings::Settings, open: Option<usize>, scroll: f32) -> scene::PicView {
    let folders = scene::picture_folders(&settings.unlocked_zip);
    let open_n = std::env::var("NEEDY_PICS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let list = scene::picture_list();
    let seen = |_: &str, file: &str| {
        list.iter().take(open_n).any(|(_, f)| f == file) || settings.image_history.iter().any(|i| i == file)
    };
    let open = open
        .filter(|n| folders.get(*n).is_some_and(|(_, locked)| !locked))
        .map(|n| (folders[n].0.clone(), scene::picture_folder_cells(n, &seen)));
    scene::PicView { folders, open, scroll }
}

pub(super) fn image_viewer_file(action: &str) -> Option<&str> {
    let f = action
        .strip_prefix("poke:img:")
        .or_else(|| action.strip_prefix("jine:img:"))?;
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
        if open.is_some() || n >= scene::picture_folders(&[]).len() {
            return None;
        }
        FOLDER_LIST_SCROLL.with(|saved| saved.set(*scroll));
        *open = Some(n);
        *scroll = 0.0;
        return None;
    }
    let folder = (*open)?;
    let file = rest.strip_prefix("file:")?;
    let cells = scene::picture_folder_cells(folder, &|_, _| true);
    cells
        .iter()
        .any(|(id, name, _)| name == file || (!id.starts_with('@') && file == scene::MISSING_PICTURE))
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
    assert_eq!(
        pic_action(photo, &mut open, &mut scroll).as_deref(),
        Some("Ngocredits_1")
    );
    assert_eq!(
        pic_action("pic:file:NoImagePicture", &mut open, &mut scroll).as_deref(),
        Some(scene::MISSING_PICTURE)
    );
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
    assert_eq!(
        cells.into_iter().map(|(id, f, _)| (id, f)).collect::<Vec<_>>(),
        scene::omake_pics(30)
    );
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
    let rect = scene::Rect {
        x: 0.0,
        y: 0.0,
        w: 1400.0,
        h: 894.0,
    };
    let (_, hits) = scene::window_layout_dyn(
        &scene::prefabs(),
        "MyPicture",
        "",
        rect,
        &|_| None,
        &scene::Dyn {
            pics: Some(&view),
            ..Default::default()
        },
    );
    let files: Vec<_> = hits
        .iter()
        .filter(|h| h.action.starts_with("pic:file:"))
        .filter_map(|h| pic_action(&h.action, &mut open, &mut scroll))
        .take(2)
        .collect();
    assert_eq!(files, ["Ngocredits_1", "Ngocredits_2"]);
}

fn photo_rect(area: scene::Rect, width: f32, height: f32) -> scene::Rect {
    let fit = (area.w / width).min(area.h / height);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let (w, h) = (width * scale, height * scale);
    scene::Rect {
        x: area.x + (area.w - w) * 0.5,
        y: area.y + (area.h - h) * 0.5,
        w,
        h,
    }
}

fn viewer_rect(sw: f32, sh: f32, width: f32, height: f32) -> (f32, f32, f32, f32) {
    let canvas = scene::Rect {
        x: 0.,
        y: 0.,
        w: scene::CANVAS_W,
        h: scene::CANVAS_H,
    };
    let photo = photo_rect(canvas, width, height);
    let k = (sw / scene::CANVAS_W).min(sh / scene::CANVAS_H);
    let (w, h) = (photo.w * k, photo.h * k);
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
    pub fn instant(file: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            start: None,
        }
    }

    fn visible_fraction(&self, now: f64, screen_h: f32, top: f32, height: f32) -> f32 {
        let Some(start) = self.start else { return 1.0 };
        let progress = (now - start).clamp(0.0, 1.0).powi(3) as f32;
        ((screen_h * progress - top) / height.max(0.001)).clamp(0.0, 1.0)
    }
}

#[derive(Default)]
pub(super) struct PhotoWindows(HashMap<u64, PictureViewer>);

impl PhotoWindows {
    pub(super) fn sync(&mut self, windows: &needy::windows::Windows) {
        self.0
            .retain(|id, _| windows.list().iter().any(|w| w.id == *id && w.app == "ImageViewer"));
    }

    pub(super) fn open(
        &mut self,
        windows: &mut needy::windows::Windows,
        file: impl Into<String>,
        unique: bool,
        now: f64,
    ) {
        self.sync(windows);
        let file = file.into();
        if unique && self.0.values().any(|v| v.file == file) {
            return;
        }
        if let Some(w) = windows.new_window("ImageViewer", true) {
            self.0.insert(w.id, PictureViewer { file, start: Some(now) });
        }
    }

    pub(super) fn png(&self, id: u64) -> Option<String> {
        self.0.get(&id).map(|v| format!("pics/{}.png", v.file))
    }

    pub(super) fn open_kyouso(&mut self, windows: &mut needy::windows::Windows, file: &str, now: f64) {
        self.open(windows, file, true, now);
        let Some(key) = windows
            .list()
            .iter()
            .find(|w| self.0.get(&w.id).is_some_and(|photo| photo.file == file))
            .map(|w| w.input_key())
        else {
            return;
        };
        windows.maximize(&key);
        windows.unmovable(&key);
    }

    pub(super) fn layout(
        &self,
        id: u64,
        prefabs: &scene::Prefabs,
        frame: scene::Rect,
        items: &mut Vec<scene::Item>,
        tex: &HashMap<String, Option<Texture2D>>,
        now: f64,
    ) {
        let Some(photo) = self.0.get(&id) else { return };
        let Some(area) = scene::nakami_rect(prefabs, "ImageViewer", frame) else {
            return;
        };
        let png = format!("pics/{}.png", photo.file);
        let size = tex.get(&png).and_then(Option::as_ref).map(|t| (t.width(), t.height()));
        photo.place(items, area, png, size, now);
    }
}

impl PictureViewer {
    fn place(&self, items: &mut Vec<scene::Item>, area: scene::Rect, png: String, size: Option<(f32, f32)>, now: f64) {
        items.retain(|i| !i.path.contains("/content/App_ImageView/"));
        if area.w <= 0.0 || area.h <= 0.0 {
            return;
        }
        let layer = |path: &str, rect, png, color| scene::Item {
            path: path.into(),
            rect,
            alpha: 1.0,
            kind: scene::Kind::Image {
                sprite: Some(scene::SpriteRef {
                    png,
                    rect: None,
                    border: [0.; 4],
                    pivot: [0.5; 2],
                    ppu: 100.,
                }),
                color,
                sliced: false,
            },
        };
        items.push(layer("viewer/bg", area, "__solid".into(), [1.; 4]));
        let (image, color) = match size {
            Some((w, h)) if w > 0. && h > 0. => (photo_rect(area, w, h), [1.; 4]),
            _ if self.file == scene::MISSING_PICTURE => (area, [0.78, 0.74, 0.9, 1.0]),
            _ => return,
        };
        let h = area.h * self.visible_fraction(now, area.h, 0., area.h);
        let mask = scene::Rect {
            y: area.y + area.h - h,
            h,
            ..area
        };
        if mask.y >= image.y + image.h {
            return;
        }
        items.push(scene::Item {
            path: "viewer/photo/rectclip".into(),
            rect: mask,
            alpha: 0.,
            kind: scene::Kind::Image {
                sprite: None,
                color: [0.; 4],
                sliced: false,
            },
        });
        let sprite = if size.is_some() { png } else { "__solid".into() };
        items.push(layer("viewer/photo/image", image, sprite, color));
    }
}

#[test]
fn kyouso_maximizes_only_the_ending_photo_and_keeps_it_behind_the_dialog() {
    let mut game = needy::game::Game::new();
    let mut photos = PhotoWindows::default();
    photos.open(&mut game.windows, "hana", true, 0.);
    let other = game.windows.list().last().unwrap().clone();
    let file = super::endings::ending_images("Ending_Kyouso")[0];
    photos.open_kyouso(&mut game.windows, file, 1.);
    let ending = game.windows.list().last().unwrap().clone();
    assert_eq!(photos.0[&ending.id].file, file);
    assert!(game.windows.is_maximized(ending.id));
    assert!(!ending.movable && ending.closeable);
    assert!(!game.windows.move_window(&ending.input_key(), 12., 15.));
    assert!(!game.windows.is_maximized(other.id));
    assert!(game.windows.get(&other.input_key()).unwrap().movable);
    super::endings::finish_cast_dialog(&mut game, "Ending_Kyouso");
    assert!(game.windows.is_app_active("EndingDialog"));
    assert!(game.windows.is_app_open(&ending.input_key()));
}

#[test]
fn photo_windows_keep_duplicate_album_entries_and_reject_repeat_chat_links() {
    let mut windows = needy::windows::Windows::new();
    let mut photos = PhotoWindows::default();
    let file = image_viewer_file("jine:img:hana").unwrap();
    photos.open(&mut windows, file, false, 1.);
    photos.open(&mut windows, file, false, 2.);
    photos.open(&mut windows, file, true, 3.);
    assert_eq!(windows.count(), 2);
    let first = windows.list()[0].clone();
    let second = windows.list()[1].clone();
    assert_eq!(photos.0[&first.id].start, Some(1.));
    assert_eq!(photos.0[&second.id].start, Some(2.));
    windows.close_button(&second.input_key());
    photos.open(&mut windows, image_viewer_file("poke:img:yakiniku").unwrap(), true, 4.);
    assert_eq!(photos.png(second.id), None);
    assert_eq!(photos.png(first.id).as_deref(), Some("pics/hana.png"));
    windows.close_button(&first.input_key());
    photos.open(&mut windows, file, true, 5.);
    assert_eq!(windows.count(), 2);
    assert_eq!(photos.0[&windows.list().last().unwrap().id].start, Some(5.));
    windows.clean_all();
    photos.sync(&windows);
    assert!(photos.0.is_empty());
}

#[test]
fn photo_window_mask_tracks_content_and_clips_letterboxed_images() {
    use scene::Rect;
    let p = scene::prefabs();
    let frame = Rect {
        x: 542.,
        y: 300.,
        w: 700.,
        h: 480.,
    };
    let area = scene::nakami_rect(&p, "ImageViewer", frame).unwrap();
    let photo = PictureViewer {
        file: "hana".into(),
        start: Some(2.),
    };
    let render = |area, size, now| {
        let mut items = scene::window_draw_list(&p, "ImageViewer", "", frame);
        photo.place(&mut items, area, "pics/hana.png".into(), Some(size), now);
        items
    };
    let early = render(area, (320., 140.), 2.5);
    assert!(!early.iter().any(|it| it.path == "viewer/photo/image"));
    assert_eq!(early.last().unwrap().rect, area);
    let half = render(area, (680., 416.), 2.5);
    assert_eq!(
        scene::clip_for(&scene::clip_views(&half), "viewer/photo/image"),
        Some(Rect {
            x: 550.,
            y: 686.,
            w: 680.,
            h: 52.
        })
    );
    let complete = render(area, (320., 140.), 3.);
    assert_eq!(
        complete.last().unwrap().rect,
        Rect {
            x: 570.,
            y: 390.,
            w: 640.,
            h: 280.
        }
    );
    assert_eq!(photo_rect(area, 1360., 832.), area);
    let collapsed = scene::nakami_rect(
        &p,
        "ImageViewer",
        Rect {
            w: 120.,
            h: 60.,
            ..frame
        },
    )
    .unwrap();
    assert!(!render(collapsed, (680., 416.), 3.)
        .iter()
        .any(|i| i.path.starts_with("viewer/")));
}

#[test]
fn viewer_reveals_from_top_with_cubic_mask_and_preserves_gallery() {
    let photo = PictureViewer {
        file: String::new(),
        start: Some(5.0),
    };
    assert_eq!(photo.visible_fraction(5.0, 1080., 0., 1080.), 0.0);
    assert_eq!(photo.visible_fraction(5.5, 1080., 0., 1080.), 0.125);
    assert_eq!(photo.visible_fraction(5.5, 1080., 140., 800.), 0.0);
    assert_eq!(photo.visible_fraction(6.0, 1080., 140., 800.), 1.0);
    assert_eq!(
        PictureViewer::instant("gallery").visible_fraction(0.0, 1080., 140., 800.),
        1.0
    );
}

pub(super) fn draw_viewer(tex: &HashMap<String, Option<Texture2D>>, viewer: &PictureViewer) {
    let file = &viewer.file;
    USED_TEX.with(|u| {
        u.borrow_mut().insert(format!("pics/{file}.png"));
    });
    set_default_camera();
    let (sw, sh) = (screen_width(), screen_height());
    let backdrop = if super::ADAPTIVE {
        Color::new(0.0, 0.0, 1.0, 0.85)
    } else {
        Color::new(0.0, 0.0, 0.0, 0.85)
    };
    draw_rectangle(0.0, 0.0, sw, sh, backdrop);
    let texture = tex.get(&format!("pics/{file}.png")).and_then(Option::as_ref);
    let (width, height) = texture.map_or((scene::CANVAS_W, scene::CANVAS_H), |t| (t.width(), t.height()));
    let (x, y, w, h) = viewer_rect(sw, sh, width, height);
    let canvas_h = (sw / scene::CANVAS_W * scene::CANVAS_H).min(sh);
    let visible = viewer.visible_fraction(get_time(), canvas_h, y - (sh - canvas_h) * 0.5, h);
    if visible <= 0.0 {
        return;
    }
    if let Some(t) = texture {
        draw_texture_ex(
            t,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h * visible)),
                source: Some(Rect::new(0.0, 0.0, width, height * visible)),
                ..Default::default()
            },
        );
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
        Self {
            open,
            revealed,
            next_reveal: get_time(),
            show_continue: open.is_some(),
            finished_open: open.is_some(),
        }
    }
}

pub(super) fn gallery_cursor(hits: &[scene::ActionHit], viewer_open: bool, pt: (f32, f32)) -> cursor::Kind {
    let over_clickable = viewer_open || hits.iter().any(|h| h.rect.contains(pt));
    cursor::pick(cursor::Hover {
        over_clickable,
        edge: None,
        waiting: false,
        denied: false,
    })
}
