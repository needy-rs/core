use super::*;

#[cfg(test)]
mod picture_clip_tests;

mod manual_editor;
pub use manual_editor::ManualEditor;

#[test]
fn mail_titles_follow_app_data_for_letters_and_popups() {
    use crate::stream::Lang;
    for lang in [Lang::Jp, Lang::En, Lang::Ru] {
        let title = sys_text_lang("window_mail", lang).unwrap();
        for app in ["Mail", "YachinMail", "CrashMail"] {
            assert_eq!(app_title_lang(app, lang).as_deref(), Some(title.as_str()));
        }
        let popup = sys_text_lang("Ending_Megaten_JINE001", lang).unwrap();
        assert_eq!(app_title_lang("CrashNakami", lang), Some(popup));
    }
}

#[derive(Clone, Default)]
pub struct LoadView {
    pub slots: [(Vec<u32>, bool); 3],
}

pub(super) fn load_overrides(root: &Node, v: &LoadView, o: &mut Over) {
    let st = |id: &str| {
        crate::master::system_text_cached()
            .find(id)
            .map(|r| crate::stream::body(r, crate::settings::current_lang()).to_string())
            .unwrap_or_default()
    };
    let mut comps: Vec<&Node> = vec![];
    fn collect<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
        if n.name.starts_with("DataComponent") {
            out.push(n);
        }
        for c in &n.children {
            collect(c, out);
        }
    }
    collect(root, &mut comps);
    for (i, c) in comps.iter().take(3).enumerate() {
        if let Some(t) = c.children.iter().find(|x| x.name == "Text (TMP)") {
            o.text.insert(t.id.clone(), format!("Data{}", i + 1));
        }
        if let Some(b) = c.children.iter().find(|x| x.name == "ActionButton") {
            o.hit.insert(b.id.clone(), format!("ld:new:{}", i + 1));
            if let Some(t) = b.children.iter().find(|x| x.name == "ButtonText") {
                o.text.insert(
                    t.id.clone(),
                    st(if v.slots[i].1 {
                        "Start_Menu_Newgame01"
                    } else {
                        "Start_Menu_Newgame00"
                    }),
                );
            }
        }
        if let Some(sv) = c.children.iter().find(|x| x.name == "Scroll View") {
            o.load_slot.insert(sv.id.clone(), i);
        }
    }
}

mod load_scroll;
pub(super) use load_scroll::load_day_items;
pub use load_scroll::LoadRow;

pub fn login_password_ok(text: &str) -> bool {
    login_password_for(text, crate::settings::current_lang())
}

pub(super) fn login_password_for(text: &str, lang: crate::stream::Lang) -> bool {
    let expected = if lang == crate::stream::Lang::Fr {
        "angelikawaii2"
    } else {
        "angelkawaii2"
    };
    let localized = sys_text_lang("Password", lang);
    let matches = |input: &str| {
        input == expected
            || localized
                .as_deref()
                .is_some_and(|value| value != "N/A" && value == input && value == expected)
    };
    if text.is_empty() {
        return false;
    }
    if matches(text) {
        return true;
    }
    if text.is_ascii() {
        return false;
    }
    let normalized: String = text
        .chars()
        .map(|ch| match ch {
            '！'..='～' => char::from_u32(ch as u32 - 0xfee0).unwrap(),
            _ => ch,
        })
        .collect();
    let mut compatible = normalized.clone();
    if normalized
        .chars()
        .all(|ch| ch.is_ascii_alphabetic() || ch.is_ascii_digit())
        && normalized
            .bytes()
            .all(|byte| !byte.is_ascii_alphabetic() || byte.is_ascii_lowercase())
    {
        compatible = normalized.to_lowercase();
    }
    if matches(&compatible) {
        return true;
    }
    if normalized.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return false;
    }
    let mapped: String = normalized
        .chars()
        .map(|ch| {
            "йцукенгшщзфывапролдячсмить"
                .chars()
                .zip("qwertyuiopasdfghjklzxcvbnm".chars())
                .find_map(|(ru, en)| (ru == ch).then_some(en))
                .unwrap_or(ch)
        })
        .collect();
    matches(&mapped)
}

#[derive(Clone, Default)]
pub struct LoginView {
    pub text: String,
    pub caret: bool,
}

pub(super) fn login_overrides(root: &Node, v: &LoginView, o: &mut Over) {
    let Some(image) = find_by_name(root, "Image") else {
        return;
    };
    let child = |n: &'_ Node, name: &str| -> Option<String> {
        n.children.iter().find(|c| c.name == name).map(|c| c.id.clone())
    };
    for hidden in ["Pass", "Placeholder"] {
        if let Some(id) = child(image, hidden) {
            o.off.insert(id);
        }
    }
    if let Some(id) = child(image, "InputField (TMP)") {
        o.hit.insert(id, "input:focus".into());
    }
    if let Some(area) = image
        .children
        .iter()
        .find(|c| c.name == "InputField (TMP)")
        .and_then(|f| f.children.iter().find(|c| c.name == "Text Area"))
    {
        if let Some(id) = child(area, "Placeholder") {
            if !v.text.is_empty() {
                o.off.insert(id);
            } else if let Some(prompt) = sys_text("LoginWindow_000") {
                o.text.insert(id, prompt);
            }
        }
        if let Some(id) = child(area, "Text") {
            o.text
                .insert(id, format!("{}{}", v.text, if v.caret { "|" } else { "" }));
        }
    }
    if let Some(b) = image.children.iter().find(|c| c.name == "ActionButton") {
        if login_password_ok(&v.text) {
            o.hit.insert(b.id.clone(), "login:go".into());
        } else {
            o.img.insert(b.id.clone(), "BaseButtonDisabled_0.png".into());
            if let Some(id) = child(b, "badge") {
                o.off.insert(id);
            }
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ManualPane {
    #[default]
    Choten,
    Categories,
    Keys,
}

#[derive(Clone, Default)]
pub struct ManualView {
    pub fields: Vec<(String, String)>,
    pub selected: usize,
    pub subtitle: String,
    pub subtitle_measure: Option<fn(&str, f32) -> f32>,
    pub speed: i32,
    pub gb: bool,
    pub ended: bool,

    pub pane: ManualPane,

    pub categories: Vec<(String, String)>,

    pub keys: Vec<String>,
    pub key_scroll: f32,

    pub anim_frame: Option<String>,
}

pub(super) fn solid(png: &str) -> SpriteRef {
    SpriteRef {
        png: png.into(),
        rect: None,
        border: [0.0; 4],
        pivot: [0.5, 0.5],
        ppu: 100.0,
    }
}

pub(super) fn manual_overrides(root: &Node, v: &ManualView, o: &mut Over) {
    let st = |id: &str| {
        crate::master::system_text_cached()
            .find(id)
            .map(|r| crate::stream::body(r, crate::settings::current_lang()).to_string())
            .unwrap_or_default()
    };

    let speed = st([
        "ManualHaishin_SpeedUpNormal",
        "ManualHaishin_SpeedUpFaster",
        "ManualHaishin_SpeedUpMoment",
    ][v.speed.clamp(0, 2) as usize]);
    for (name, action, text) in [
        ("Button", "mh:speed", speed),
        ("next", "mh:next", format!("▶\n\n{}", st("ManualHaishin_Next"))),
        ("replay", "mh:replay", format!("◀◀\n\n{}", st("ManualHaishin_Replay"))),
        ("reset", "mh:reset", format!("■\n\n{}", st("ManualHaishin_Reset"))),
        ("GB", "mh:gb", format!("GB {}", st("ManualHaishin_GB"))),
    ] {
        if let Some(b) = find_by_name(root, name) {
            if v.pane == ManualPane::Choten {
                o.hit.insert(b.id.clone(), action.into());
            } else {
                o.img.insert(b.id.clone(), "BaseButtonDisabled_0.png".into());
            }
            if let Some(t) = b.children.iter().find(|c| c.name.starts_with("Text")) {
                o.text.insert(t.id.clone(), text);
            }
        }
    }

    if let Some(t) =
        find_by_name(root, "editTitle").and_then(|n| n.children.iter().find(|c| c.name.starts_with("Text")))
    {
        o.text.insert(t.id.clone(), st("TitleEdit"));
    }
    if let Some(n) = find_by_name(root, "HaisinDetail") {
        o.text
            .insert(n.id.clone(), format!("N {}", st("Haisin_Watching_Number")));
    }
    if let Some(t) = find_by_name(root, "HaishinTitleInputField (TMP)").and_then(|n| find_by_name(n, "Text")) {
        o.text.insert(t.id.clone(), st("LiveTitle"));
    }

    if let Some(t) = find_by_name(root, "HaisinTitle") {
        o.text.insert(t.id.clone(), st("LiveTitle"));
    }
    if let Some(j) = find_by_name(root, "jimaku") {
        let text = jimaku_display(&v.subtitle);
        if text.trim().is_empty() || v.ended {
            o.off.insert(j.id.clone());
        } else if let Some(label) = j.children.first() {
            let measure = v.subtitle_measure.unwrap_or(crate::ui::text_width);
            let lines = wrap_measure(&text, JIMAKU_TEXT_W, 24., &measure);
            let width = lines.iter().map(|line| measure(line, 24.)).fold(0., f32::max);
            let h = 30. * lines.len() as f32 + 20.;
            o.jimaku = Some(JimakuPlate {
                w: width.ceil().min(JIMAKU_TEXT_W) + 60.,
                h,
                y: 55.,
            });
            o.solid.insert(j.id.clone());
            o.no_shrink.insert(label.id.clone());
            o.text.insert(label.id.clone(), lines.join("\n"));
        }
    }

    let cat = find_by_name(root, "AnimationCategoryScrollView");
    let key = find_by_name(root, "AnimationKeyScrollView");
    let show = |n: &Option<&Node>, on: bool, o: &mut Over| {
        if let Some(n) = n {
            if on {
                o.on.insert(n.id.clone());
            } else {
                o.off.insert(n.id.clone());
            }
        }
    };
    show(&cat, v.pane == ManualPane::Categories, o);
    show(&key, v.pane == ManualPane::Keys, o);
    if let Some(c) = find_by_name(root, "Close") {
        o.hit.insert(c.id.clone(), "mh:close".into());
    }

    if let (Some(area), Some(f)) = (find_by_name(root, "tenArea"), &v.anim_frame) {
        if !v.ended {
            o.img.insert(area.id.clone(), format!("../tex/{f}"));
        }
    }
    if v.gb {
        if let Some(g) = find_by_name(root, "greenback") {
            o.on.insert(g.id.clone());

            o.solid.insert(g.id.clone());
        }
    }
    if v.ended {
        if let Some(g) = find_by_name(root, "EndCard") {
            o.on.insert(g.id.clone());
        }
        if let Some(a) = find_by_name(root, "tenArea") {
            o.off.insert(a.id.clone());
        }
    }
}

pub(super) fn manual_lines(v: &ManualView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    hits.push(ActionHit {
        action: "mh:scroll".into(),
        rect: area,
    });
    let mut editor = ManualEditor::default();
    editor.reveal(v.selected);
    editor.draw(v, area, 0.0, crate::ui::text_width, out, hits);
}

#[test]
fn manual_measured_rows_reposition_hits_after_viewport_resize() {
    let p = prefabs();
    let scroll = find_by_name(&p.apps["ManualHaishin"].tree[0], "AnimationInputScroll").unwrap();
    let [w, h] = scroll.xf.size.unwrap();
    let mut view = ManualView {
        fields: vec![Default::default(); 2],
        ..Default::default()
    };
    let mut editor = ManualEditor::default();
    for (count, width, height, expected) in [
        (18, w, h, 35.0),
        (19, w, h, 55.0),
        (19, 320.0, 65.0, 55.0),
        (18, 320.0, 65.0, 35.0),
        (18, 432.0, h, 35.0),
    ] {
        view.fields[0].0 = "界".repeat(count);
        let area = Rect {
            x: 15.0,
            y: 25.0,
            w: width,
            h: height,
        };
        let mut items = Vec::new();
        let mut hits = Vec::new();
        manual_lines(&view, area, &mut items, &mut hits);
        editor.layout(&view, &mut items, &mut hits, |_| 0.0, crate::ui::text_width);
        let hit = |action: &str| hits.iter().find(|hit| hit.action == action).unwrap().rect;
        let row = hit("mh:sel:0");
        let next = hit("mh:sel:1");
        let button = hit("mh:cat:0");
        assert_eq!(row.h, expected);
        assert_eq!(row.w, (width - 4.0).min(400.0));
        let clip = clip_for(&clip_views(&items), "manual/text/0").unwrap();
        assert_eq!((clip.x, clip.w), (row.x + 35.0, row.w - 35.0));
        for r in items.iter().map(|i| i.rect).chain(hits.iter().map(|hit| hit.rect)) {
            assert!(r.x >= area.x && r.x + r.w <= area.x + area.w);
            assert!(r.y >= area.y && r.y + r.h <= area.y + area.h);
        }
        assert_eq!(next.y + next.h, row.y);
        assert_eq!(next.h, (height - expected).min(30.0));
        assert_eq!(button.y + button.h / 2.0, row.y + expected / 2.0);
        let next_button = hit("mh:cat:1");
        assert_eq!((next_button.y, next_button.h), (next.y, next.h));
        assert_eq!(
            items.iter().any(|item| item.path == "manual/text/0/1"),
            expected == 55.0
        );
    }
}

pub(super) fn manual_categories(v: &ManualView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let mut rows: Vec<_> = v
        .categories
        .iter()
        .enumerate()
        .map(|(i, (label, icon))| (label.clone(), icon.as_str(), format!("mh:catid:{i}")))
        .collect();
    rows.push((
        sys_text("live_gen_history").unwrap_or_default(),
        "history.png",
        "mh:hist".into(),
    ));
    rows.push((
        sys_text("live_gen_unlock").unwrap_or_default(),
        "return.png",
        "mh:ret".into(),
    ));
    let columns = 4;
    let lines = rows.len().div_ceil(columns);
    let scale = (area.w / 680.0)
        .min(area.h / (lines as f32 * 223.0 - 8.0))
        .clamp(0.0, 1.0);
    let dx = (area.w - 680.0 * scale) * 0.5;
    let dy = (area.h - (lines as f32 * 223.0 - 8.0) * scale) * 0.5;
    out.push(Item {
        path: "manual/grid".into(),
        rect: area,
        alpha: 1.0,
        kind: Kind::Image {
            sprite: Some(solid("__solid")),
            color: [0.984, 0.839, 0.596, 1.0],
            sliced: false,
        },
    });
    for (i, (label, icon, action)) in rows.into_iter().enumerate() {
        let row = Rect {
            x: area.x + dx + (i % columns) as f32 * 172.0 * scale,
            y: area.y + area.h - dy - ((i / columns) as f32 * 223.0 + 215.0) * scale,
            w: 164.0 * scale,
            h: 215.0 * scale,
        };
        let centered = |w: f32, h: f32, offset: f32| Rect {
            x: row.x + (row.w - w * scale) / 2.0,
            y: row.y + (row.h - h * scale) / 2.0 - offset * scale,
            w: w * scale,
            h: h * scale,
        };
        out.push(Item {
            path: format!("manual/cat/{i}"),
            rect: row,
            alpha: 1.0,
            kind: Kind::Image {
                sprite: Some(solid("__solid")),
                color: [1.0, 0.9765, 0.863, 1.0],
                sliced: false,
            },
        });
        out.push(Item {
            path: format!("manual/caticon/{i}"),
            rect: centered(100.0, 100.0, 0.0),
            alpha: 1.0,
            kind: Kind::Image {
                sprite: Some(solid(icon)),
                color: [1.0; 4],
                sliced: false,
            },
        });
        out.push(Item {
            path: format!("manual/cattext/{i}"),
            rect: centered(164.0, 48.0, 75.0),
            alpha: 1.0,
            kind: Kind::Text {
                text: label,
                size: 20.0 * scale,
                color: [0.984, 0.839, 0.596, 1.0],
                align: 4,
            },
        });
        hits.push(ActionHit { action, rect: row });
    }
}

pub(super) fn manual_keys(v: &ManualView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let total = v.keys.len() as f32 * MANUAL_KEY_HEIGHT;
    let offset = v.key_scroll.clamp(0.0, (total - area.h).max(0.0));
    let track = Rect {
        x: area.x + area.w - 20.,
        w: 20.,
        ..area
    };
    let background = |path: &str, rect, color| Item {
        path: path.into(),
        rect,
        alpha: 1.,
        kind: Kind::Image {
            sprite: Some(solid("__solid")),
            color,
            sliced: false,
        },
    };
    let start = out.len();
    out.push(background("manual/keyborder", area, [1., 0.831, 0.71, 1.]));
    out.push(background(
        "manual/keybg",
        Rect {
            x: area.x + 10.,
            w: area.w - 30.,
            h: area.h - 10.,
            ..area
        },
        [1., 0.9765, 0.875, 1.],
    ));
    out.push(background("manual/keyname/rectclip", area, [0.; 4]));
    if total > area.h {
        let h = area.h * area.h / total;
        out.push(background("manual/keytrack", track, [0.67, 0.776, 0.831, 1.]));
        out.push(background(
            "manual/keythumb",
            Rect {
                y: area.y + area.h - h - offset * area.h / total,
                h,
                ..track
            },
            [0.882, 0.604, 0.875, 1.],
        ));
    }
    let hit_start = hits.iter().rposition(|h| h.action == "mh:close").unwrap_or(hits.len());
    hits.insert(
        hit_start,
        ActionHit {
            action: "mh:keyscroll".into(),
            rect: area,
        },
    );
    for (i, key) in v.keys.iter().enumerate() {
        let row = Rect {
            x: area.x + (area.w - 17. - 380.8) * 0.5,
            y: area.y + area.h + offset - (i + 1) as f32 * MANUAL_KEY_HEIGHT,
            w: 380.8,
            h: MANUAL_KEY_HEIGHT,
        };
        let visible = visible_overlap(row, area);
        if visible.h <= 0.0 {
            continue;
        }
        out.push(Item {
            path: format!("manual/keyname/{i}"),
            rect: row,
            alpha: 1.0,
            kind: Kind::Text {
                text: key.clone(),
                size: 24.0,
                color: [0.984, 0.839, 0.596, 1.0],
                align: 3 | TEXT_NO_SHRINK,
            },
        });
        hits.push(ActionHit {
            action: format!("mh:key:{i}"),
            rect: visible,
        });
    }
    if let Some(close) = out[..start]
        .iter()
        .rposition(|i| i.path.ends_with("/AnimationKeyScrollView/Close"))
    {
        let icon = out.remove(close);
        out.push(icon);
    }
}

pub const MANUAL_KEY_HEIGHT: f32 = 46.0;

#[derive(Clone, Default)]
pub struct PicView {
    pub folders: Vec<(String, bool)>,

    pub open: Option<(String, Vec<(String, String, bool)>)>,

    pub scroll: f32,
}

const PICTURES_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/pictures.json"));
pub const ZIP_COUNT: usize = 30;
pub const MISSING_PICTURE: &str = "NoImagePicture";
const PER_FOLDER: usize = 11;

pub fn picture_list() -> Vec<(String, String)> {
    let v: Vec<serde_json::Value> = serde_json::from_str(PICTURES_JSON).unwrap_or_default();
    v.iter()
        .filter_map(|o| Some((o.get("id")?.as_str()?.to_string(), o.get("file")?.as_str()?.to_string())))
        .collect()
}

pub fn picture_folders(unlocked_zip: &[i32]) -> Vec<(String, bool)> {
    let all = picture_list();
    let scen = all.iter().filter(|(i, _)| !i.starts_with('@')).count();
    let base = crate::master::system_text_cached()
        .find("PictureFolder")
        .map(|r| crate::stream::body(r, crate::settings::current_lang()).to_string())
        .unwrap_or_default();
    let mut out = vec![];
    for i in 1..=scen.div_ceil(PER_FOLDER) {
        out.push((
            if i == 1 {
                base.clone()
            } else {
                format!("{base} {}", i - 1)
            },
            false,
        ));
    }
    for z in 1..=ZIP_COUNT {
        out.push((z.to_string(), !unlocked_zip.contains(&(z as i32))));
    }
    out
}

pub fn picture_folder_cells(n: usize, seen: &dyn Fn(&str, &str) -> bool) -> Vec<(String, String, bool)> {
    let all = picture_list();
    let scen: Vec<&(String, String)> = all.iter().filter(|(i, _)| !i.starts_with('@')).collect();
    let fan: Vec<&(String, String)> = all.iter().filter(|(i, _)| i.starts_with('@')).collect();
    let folders = scen.len().div_ceil(PER_FOLDER);
    if n < folders {
        scen.iter()
            .skip(n * PER_FOLDER)
            .take(PER_FOLDER)
            .map(|(i, f)| (i.clone(), f.clone(), seen(i, f)))
            .collect()
    } else if n < folders + ZIP_COUNT {
        fan.iter()
            .skip(n - folders)
            .step_by(ZIP_COUNT)
            .map(|(i, f)| (i.clone(), f.clone(), true))
            .collect()
    } else {
        vec![]
    }
}

struct PictureGrid {
    cols: usize,
    cell: [f32; 2],
    stride: [f32; 2],
    pad: f32,
    limit: f32,
}

fn picture_grid(v: &PicView, area: Rect) -> PictureGrid {
    let (cw, ch, gap_x, gap_y, pad, end) = if v.open.is_none() {
        (64.0, 64.0, 128.0, 60.0, 64.0, 64.0)
    } else {
        (284.0, 240.0, 40.0, 40.0, 16.0, 0.0)
    };
    let width = area.w - pad - end + gap_x;
    let cols = ((width / (cw + gap_x)).floor() as usize).max(1);
    let count = v.open.as_ref().map_or(v.folders.len(), |(_, cells)| cells.len() + 1);
    let height = count.div_ceil(cols) as f32 * (ch + gap_y) - gap_y + pad + end;
    PictureGrid {
        cols,
        cell: [cw, ch],
        stride: [cw + gap_x, ch + gap_y],
        pad,
        limit: (height - area.h).max(0.0),
    }
}

pub fn picture_scroll_limit(v: &PicView, area: Rect) -> f32 {
    picture_grid(v, area).limit
}

pub(super) fn pic_items(v: &PicView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let first_item = out.len();
    let first_hit = hits.len();
    out.push(Item {
        path: "pic/clip".into(),
        rect: area,
        alpha: 0.0,
        kind: Kind::Image {
            sprite: None,
            color: [0.0; 4],
            sliced: false,
        },
    });
    let PictureGrid {
        cols,
        cell: [cw, ch],
        stride: [dx, dy],
        pad,
        limit,
    } = picture_grid(v, area);
    let scroll = v.scroll.clamp(0.0, limit);
    let icon = |name: &str| SpriteRef {
        png: name.into(),
        rect: None,
        border: [0.0; 4],
        pivot: [0.5, 0.5],
        ppu: 100.0,
    };
    let place = |i: usize| {
        let (col, row) = (i % cols, i / cols);
        Rect {
            x: area.x + pad + col as f32 * dx,
            y: area.y + area.h - pad - ch - row as f32 * dy + scroll,
            w: cw,
            h: ch,
        }
    };

    let purple = [0.302, 0.137, 0.812, 1.0];
    let folder_label = |r: Rect, name: &str, out: &mut Vec<Item>| {
        out.push(Item {
            path: "pic/title".into(),
            alpha: 1.0,
            rect: Rect {
                x: r.x + (r.w - 200.0) / 2.0,
                y: r.y - 22.71 - 25.0,
                w: 200.0,
                h: 50.0,
            },
            kind: Kind::Text {
                text: name.into(),
                size: 20.0,
                color: purple,
                align: 1,
            },
        })
    };

    let pic_label = |r: Rect, t: &str, out: &mut Vec<Item>| {
        out.push(Item {
            path: "pic/title".into(),
            rect: r,
            alpha: 1.0,
            kind: Kind::Text {
                text: t.to_string(),
                size: 20.0,
                color: purple,
                align: 4,
            },
        })
    };
    match &v.open {
        None => {
            for (i, (name, locked)) in v.folders.iter().enumerate() {
                let r = place(i);
                let sprite = icon(if *locked {
                    "icon_desktop_folder_zip_0.png"
                } else {
                    "icon_desktop_folder_open1_0.png"
                });
                out.push(Item {
                    path: "pic/icon".into(),
                    rect: r,
                    alpha: 1.0,
                    kind: Kind::Image {
                        sprite: Some(sprite),
                        color: [1.0; 4],
                        sliced: false,
                    },
                });
                folder_label(r, name, out);
                if !locked {
                    hits.push(ActionHit {
                        action: format!("pic:folder:{i}"),
                        rect: r,
                    });
                }
            }
        }
        Some((name, cells)) => {
            let r = Rect {
                x: area.x + 130.0,
                y: area.y + area.h - 172.0 + scroll,
                w: 64.0,
                h: 64.0,
            };
            out.push(Item {
                path: "pic/icon".into(),
                rect: r,
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: Some(icon("icon_desktop_folder_open2_0.png")),
                    color: [1.0; 4],
                    sliced: false,
                },
            });
            folder_label(r, name, out);
            hits.push(ActionHit {
                action: "pic:back".into(),
                rect: r,
            });
            for (i, (id, file, seen)) in cells.iter().enumerate() {
                let rect = place(i + 1);

                let (img, title) = picture_cell(rect);
                pic_label(title, id, out);
                let file = if *seen { file.as_str() } else { MISSING_PICTURE };
                if !seen {
                    out.push(Item {
                        path: "pic/fallback".into(),
                        rect: img,
                        alpha: 1.0,
                        kind: Kind::Image {
                            sprite: Some(icon("__solid")),
                            color: [0.78, 0.74, 0.9, 1.0],
                            sliced: false,
                        },
                    });
                }
                out.push(Item {
                    path: format!("pic/{i}"),
                    rect: img,
                    alpha: 1.0,
                    kind: Kind::ImageFit {
                        sprite: Some(icon(&format!("pics/{file}.png"))),
                        color: [1.0; 4],
                    },
                });
                hits.push(ActionHit {
                    action: format!("pic:file:{file}"),
                    rect: img,
                });
            }
        }
    }
    retain_in_clip(out, first_item);
    let mut index = first_hit;
    while index < hits.len() {
        hits[index].rect = visible_overlap(hits[index].rect, area);
        if hits[index].rect.w > 0.0 && hits[index].rect.h > 0.0 {
            index += 1;
        } else {
            hits.remove(index);
        }
    }
}

#[test]
fn picture_grid_wraps_at_prefab_width_and_reaches_last_row() {
    let area = Rect {
        x: 0.0,
        y: 0.0,
        w: 948.0,
        h: 536.0,
    };
    let cells = vec![("A".into(), "a".into(), true); 8];
    let mut v = PicView {
        open: Some(("3".into(), cells)),
        ..Default::default()
    };
    assert_eq!(picture_scroll_limit(&v, area), 280.0);
    assert_eq!(picture_scroll_limit(&v, Rect { w: 947.0, ..area }), 840.0);
    for (scroll, first, last) in [(0.0, "pic/0", "pic/4"), (9999.0, "pic/3", "pic/7")] {
        v.scroll = scroll;
        let (mut items, mut hits) = (vec![], vec![]);
        pic_items(&v, area, &mut items, &mut hits);
        for (path, x, y) in [(first, 342.0, 341.5), (last, 666.0, 61.5)] {
            let r = items.iter().find(|i| i.path == path).unwrap().rect;
            assert_eq!((r.x, r.y), (x, y));
            assert!(hits
                .iter()
                .any(|h| h.action == "pic:file:a" && (h.rect.x, h.rect.y) == (x, y)));
        }
    }
}

#[test]
fn picture_thumbnail_visibility_does_not_depend_on_empty_cell_padding() {
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 948.0,
        h: 480.0,
    };
    let cells = (0..8)
        .map(|i| (format!("Title{i}"), format!("file{i}"), i != 3))
        .collect();
    let mut view = PicView {
        open: Some(("Folder".into(), cells)),
        ..Default::default()
    };
    let (mut items, mut hits) = (vec![], vec![]);
    pic_items(&view, area, &mut items, &mut hits);
    for i in 2..=4 {
        let image = items.iter().find(|item| item.path == format!("pic/{i}")).unwrap();
        assert_eq!(image.rect.x, 28.0 + (i - 2) as f32 * 324.0);
        assert_eq!(image.rect.y, 25.5);
        assert_eq!(image.rect.w, 280.0);
        assert_eq!(image.rect.h, 155.0);
        let file = if i == 3 {
            MISSING_PICTURE.to_string()
        } else {
            format!("file{i}")
        };
        assert!(hits.iter().any(|hit| hit.action == format!("pic:file:{file}")
            && hit.rect.x == image.rect.x
            && hit.rect.y == image.rect.y));
        assert!(!items
            .iter()
            .any(|item| matches!(&item.kind, Kind::Text { text, .. } if text == &format!("Title{i}"))));
    }
    assert!(items
        .iter()
        .any(|item| item.path == "pic/fallback" && item.rect.y == 25.5));
    view.scroll = 70.0;
    items.clear();
    hits.clear();
    pic_items(&view, area, &mut items, &mut hits);
    assert!(items
        .iter()
        .any(|item| matches!(&item.kind, Kind::Text { text, .. } if text == "Title0")));
}

#[test]
fn picture_back_hit_tracks_only_the_open_folder_icon() {
    let area = Rect {
        x: 10.0,
        y: 20.0,
        w: 960.0,
        h: 480.0,
    };
    let cells = vec![("A".into(), "a".into(), true); 11];
    let mut view = PicView {
        open: Some(("3".into(), cells)),
        ..Default::default()
    };
    for scroll in [0.0, 80.0] {
        view.scroll = scroll;
        let (mut items, mut hits) = (vec![], vec![]);
        pic_items(&view, area, &mut items, &mut hits);
        let icon = items.iter().find(|i| i.path == "pic/icon").unwrap().rect;
        let back = hits.iter().find(|h| h.action == "pic:back").unwrap().rect;
        for r in [icon, back] {
            assert_eq!((r.x, r.y, r.w, r.h), (140.0, 328.0 + scroll, 64.0, 64.0));
        }
        let title = items.iter().find(|i| i.path == "pic/title").unwrap();
        assert_eq!((title.rect.x, title.rect.w, title.rect.h), (72.0, 200.0, 50.0));
        assert!((title.rect.y - (icon.y - 47.71)).abs() < 0.001);
        assert!(matches!(&title.kind, Kind::Text { text, size: 20.0, align: 1, .. } if text == "3"));
    }
}

pub struct PanelView {
    pub bgm: i32,
    pub se: i32,
    pub lang: usize,

    pub res: usize,
}

const LANG_NODES: [&str; 11] = [
    "Japanese", "English", "Chinese", "Korean", "Taiwan", "Viet", "French", "Italian", "Germany", "Spanish", "Russia",
];

fn panel_toggle(node: &Node, selected: bool, o: &mut Over) {
    let Some(bg) = find_by_name(node, "Background") else {
        return;
    };
    o.solid.insert(bg.id.clone());
    o.color
        .insert(bg.id.clone(), [196.0 / 255.0, 227.0 / 255.0, 243.0 / 255.0, 1.0]);
    let Some(mark) = find_by_name(bg, "Checkmark") else {
        return;
    };
    if !selected {
        o.off.insert(mark.id.clone());
        return;
    }
    o.on.insert(mark.id.clone());
}

pub(super) fn panel_overrides(root: &Node, v: &PanelView, o: &mut Over) {
    panel_layout(root, v, o, cfg!(target_os = "android"));
}

pub(super) fn panel_layout(root: &Node, v: &PanelView, o: &mut Over, android: bool) {
    o.solid.insert(root.id.clone());
    o.color
        .insert(root.id.clone(), [252.0 / 255.0, 241.0 / 255.0, 1.0, 1.0]);
    for (id, node) in [
        ("Config_BGM", "BGMText"),
        ("Config_SE", "SEText"),
        ("Config_Language", "LanguageText"),
    ] {
        if let (Some(t), Some(txt)) = (find_by_name(root, node), sys_text(id)) {
            o.text.insert(t.id.clone(), txt);
        }
    }
    for (node, id) in [("ConfirmButton", "Dialog_OK"), ("CloseButton", "Dialog_Cancell")] {
        if let (Some(t), Some(txt)) = (
            find_by_name(root, node).and_then(|b| find_by_name(b, "Text (TMP)")),
            sys_text(id),
        ) {
            o.text.insert(t.id.clone(), txt);
        }
    }

    o.sliders = Some((v.bgm, v.se));
    for (slider, value, val) in [("BGMSlider", "BGMValue", v.bgm), ("SESlider", "SEValue", v.se)] {
        if let Some(t) = find_by_name(root, value) {
            o.text.insert(t.id.clone(), val.to_string());
        }
        if let Some(sl) = find_by_name(root, slider) {
            o.hit.insert(
                sl.id.clone(),
                format!("cp:{}", if slider == "BGMSlider" { "bgm" } else { "se" }),
            );
        }
    }
    for (i, n) in LANG_NODES.iter().enumerate() {
        if let Some(t) = find_by_name(root, n) {
            o.hit.insert(t.id.clone(), format!("cp:lang:{i}"));
            if *n == "Korean" {
                if let Some(label) = find_by_name(t, "Label") {
                    o.shift.insert(label.id.clone(), (0.0, -4.0));
                }
            }
            panel_toggle(t, i == v.lang, o);
        }
    }

    if let Some(row) = find_by_name(root, "WindowSize") {
        if android {
            o.off.insert(row.id.clone());
            let gap = row.xf.size.unwrap_or_default()[1] / 5.0;
            for (name, steps) in [("BGM", 1.0), ("SE", 2.0), ("Language", 3.0), ("ButtonRoot", -1.0)] {
                if let Some(node) = find_by_name(root, name) {
                    o.shift.insert(node.id.clone(), (0.0, -gap * steps));
                }
            }
        } else {
            for (i, name) in ["max", "equal", "window"].into_iter().enumerate() {
                if let Some(n) = find_by_name(row, name) {
                    o.hit.insert(n.id.clone(), format!("cp:res:{i}"));
                    if i > 0 {
                        if let Some(label) = find_by_name(n, "Label") {
                            o.text.insert(label.id.clone(), format!("x{i}"));
                        }
                    }
                    panel_toggle(n, i == v.res, o);
                }
            }
        }
    }
    if let Some(v) = find_by_name(root, "Vibration") {
        o.off.insert(v.id.clone());
    }
    if let Some(b) = find_by_name(root, "ConfirmButton") {
        o.hit.insert(b.id.clone(), "cp:ok".into());
    }
    if let Some(b) = find_by_name(root, "CloseButton") {
        o.hit.insert(b.id.clone(), "cp:cancel".into());
    }
}

pub struct PillView {
    pub headers: [String; 5],
    pub values: [String; 5],
}

pub(super) fn badge_overrides(n: &Node, hinted: &[String], o: &mut Over) {
    if let Some(ab) = &n.action_button {
        let on = hinted.contains(&ab.action);
        for c in &n.children {
            if c.name == "Badge" || c.name == "badge" || c.name == "_Hint" || c.name == "Hint" {
                if on {
                    o.on.insert(c.id.clone());
                } else {
                    o.off.insert(c.id.clone());
                }
            }
        }
    }
    for c in &n.children {
        badge_overrides(c, hinted, o);
    }
}

pub(super) fn localize_prefab_labels(root: &Node, lang: crate::stream::Lang, o: &mut Over) {
    let mut apply = |node: &Node, id: &str| {
        if node.sys.is_none() {
            if let Some(text) = sys_text_lang(id, lang).filter(|s| !s.is_empty()) {
                o.text.entry(node.id.clone()).or_insert(text);
            }
        }
    };
    match root.name.as_str() {
        "RebootDialog" | "ShutDowntDialog" => {
            let message = if root.name == "RebootDialog" {
                "System_Reboot"
            } else {
                "Start_Alert_ShutDown"
            };
            for (parent, key) in [
                ("Body", message),
                ("ConfirmButton", "Dialog_OK"),
                ("CloseButton", "Dialog_Cancell"),
            ] {
                if let Some(label) =
                    find_by_name(root, parent).and_then(|n| n.children.iter().find(|c| c.name == "Text (TMP)"))
                {
                    apply(label, key);
                }
            }
        }
        "App_Deai" => {
            for (button, key) in [("Nope", "Dinder_Nope"), ("ActionButton", "Dinder_Like")] {
                if let Some(label) = find_by_name(root, button).and_then(|n| find_by_name(n, "ButtonText")) {
                    apply(label, key);
                }
            }
        }
        "App_NetaChoose" => {
            if let Some(guide) = find_by_name(root, "Guide") {
                apply(guide, "System_CollectNeta");
            }
            if let Some(start) = find_by_name(root, "OnStart").and_then(|n| find_by_name(n, "ButtonText")) {
                apply(start, "haisin_start_button");
            }
        }
        "App_ResultManager" | "App_TaskManagerForDebug" => {
            for (name, id) in [
                ("Sliders", "Follower"),
                ("Sliders (1)", "Status_Stress"),
                ("Sliders (2)", "Love"),
                ("Sliders (3)", "Yami"),
            ] {
                if let Some(label) = find_by_name(root, name).and_then(|n| find_by_name(n, "Label")) {
                    apply(label, id);
                }
            }
        }
        _ => {}
    }
}

pub(super) fn localize_action_labels(n: &Node, o: &mut Over) {
    localize_prefab_labels(n, crate::settings::current_lang(), o);
    localize_buttons(n, o);
}

fn localize_buttons(n: &Node, o: &mut Over) {
    if let Some(ab) = &n.action_button {
        let target = n
            .children
            .iter()
            .find(|c| c.name == "ButtonText" && c.sys.is_none())
            .or_else(|| {
                n.children
                    .iter()
                    .find(|c| (c.tmp.is_some() || c.text.is_some()) && c.sys.is_none())
            });
        if let (Some(t), Some(label)) = (target, act_title(&ab.action)) {
            o.text.entry(t.id.clone()).or_insert(label);
        }
    }
    for c in &n.children {
        localize_buttons(c, o);
    }
}

fn label_action_buttons(n: &Node, o: &mut Over) {
    if let Some(ab) = &n.action_button {
        if let Some(t) = n.children.iter().find(|c| c.name == "ButtonText") {
            if let Some(label) = act_title(&ab.action) {
                o.text.insert(t.id.clone(), label);
            }
        }
    }
    for c in &n.children {
        label_action_buttons(c, o);
    }
}

pub(super) fn label_special_buttons(n: &Node, o: &mut Over) {
    if n.scripts
        .iter()
        .any(|s| s == "ActionButtonInran" || s == "ActionButtonNeedy")
    {
        if let (Some(t), Some(tmp)) = (act_title("PlayMakeLove"), n.children.iter().find(|c| c.tmp.is_some())) {
            o.text.insert(tmp.id.clone(), t);
        }
    }
    for c in &n.children {
        label_special_buttons(c, o);
    }
}

pub(super) fn pill_overrides(root: &Node, v: &PillView, o: &mut Over) {
    let Some(unit) = find_by_name(root, "yakjoo") else {
        return;
    };
    let texts: Vec<&Node> = unit
        .children
        .iter()
        .filter(|c| c.tmp.is_some() || c.text.is_some())
        .collect();
    for (i, n) in texts.iter().enumerate().take(10) {
        let text = if i % 2 == 0 {
            v.headers[i / 2].clone()
        } else {
            v.values[i / 2].clone()
        };
        o.text.insert(n.id.clone(), text);
    }

    if let Some(b) = find_by_name(root, "ModerateButton_Dummy") {
        o.off.insert(b.id.clone());
    }
    label_action_buttons(root, o);
}

pub struct KeijibanView {
    pub title: String,
    pub input: String,
    pub replies: Vec<(i64, String, String)>,

    pub read_only: bool,
}

pub(super) fn keijiban_overrides(root: &Node, v: &KeijibanView, o: &mut Over) {
    for name in ["TextSuretaiLegacy", "ResNakami"] {
        if let Some(n) = find_by_name(root, name) {
            o.off.insert(n.id.clone());
        }
    }
    if v.read_only {
        if let Some(b) = find_by_name(root, "ButtonRoot") {
            o.off.insert(b.id.clone());
        }

        if let (Some(sv), Some(b)) = (find_by_name(root, "Scroll View"), o.bounds) {
            let scroll = layout(&sv.xf, b);
            o.shift.insert(sv.id.clone(), (b.x - scroll.x, 0.0));
            o.size.insert(
                sv.id.clone(),
                [
                    (scroll.x + scroll.w - b.x).max(1.0),
                    (scroll.y + scroll.h - b.y).max(1.0),
                ],
            );
        }
    } else if let Some(input) = find_by_name(root, "InputText") {
        o.text.insert(input.id.clone(), v.input.clone());
    }
    o.kthread = Some(KThreadData {
        title: v.title.clone(),
        replies: v.replies.clone(),
        ..Default::default()
    });

    if let Some(l) = find_by_name(root, "Image (1)") {
        o.solid.insert(l.id.clone());
    }

    label_action_buttons(root, o);
}

#[test]
fn keijiban_read_only_clears_lower_left_offset_and_hides_post_controls() {
    let p = prefabs();
    let r = Rect {
        x: 37.0,
        y: 51.0,
        w: 1000.0,
        h: 880.0,
    };
    let layout_thread = |read_only| {
        let view = KeijibanView {
            title: "Thread".into(),
            input: "draft".into(),
            replies: (1..=15).map(|n| (n, "anon".into(), "reply".into())).collect(),
            read_only,
        };
        window_layout_dyn(
            &p,
            "Keijiban",
            "K",
            r,
            &|_| None,
            &Dyn {
                keijiban: Some(&view),
                ..Default::default()
            },
        )
    };
    let (normal, hits) = layout_thread(false);
    let (reading, hidden_hits) = layout_thread(true);
    assert!(normal.iter().any(|i| i.path.contains("/ButtonRoot/ActionButton")));
    assert!(!reading.iter().any(|i| i.path.contains("/ButtonRoot")));
    assert!(hits.len() > hidden_hits.len());
    let rect = |items: &[Item], suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).unwrap().rect;
    for suffix in ["/title/0", "/res1/no", "/res1/line0"] {
        let a = rect(&normal, suffix);
        let b = rect(&reading, suffix);
        assert_eq!(b.y, a.y);
        assert_eq!(b.x, a.x - 10.0);
    }
    let a = rect(&normal, "/title/0");
    let b = rect(&reading, "/title/0");
    assert_eq!(a.x + a.w, b.x + b.w);
    assert_eq!(
        rect(&normal, "thread/limit").h - rect(&reading, "thread/limit").h,
        220.0
    );
}

#[derive(Default)]
pub struct DinderView {
    pub front: String,
    pub back: String,
    pub front_x: f32,
    pub back_x: f32,
    pub y: f32,
    pub busy: bool,
    pub chosen: bool,
}

pub(super) fn dinder_overrides(root: &Node, v: &DinderView, o: &mut Over) {
    for (name, image, x) in [("otoko1", &v.front, v.front_x), ("otoko2", &v.back, v.back_x)] {
        if let Some(n) = find_by_name(root, name) {
            if image.is_empty() {
                o.off.insert(n.id.clone());
                continue;
            }
            o.img.insert(n.id.clone(), format!("../tinder/{image}"));
            o.shift.insert(n.id.clone(), (x, v.y));
        }
    }
    if v.chosen {
        if let Some(n) = find_by_name(root, "ButtonRoot") {
            o.off.insert(n.id.clone());
        }
    } else {
        if let Some(n) = find_by_name(root, "Nope") {
            if v.busy {
                o.img.insert(n.id.clone(), "BaseButtonDisabled_0.png".into());
            } else {
                o.hit.insert(n.id.clone(), "dinder:nope".into());
            }
        }
        if let Some(b) = find_by_name(root, "ButtonRoot").and_then(|r| find_by_name(r, "ActionButton")) {
            o.hit.insert(b.id.clone(), "dinder:like".into());
        }
    }
}

pub struct WristView {
    pub scripted: bool,

    pub bar_y: f32,

    pub scars: Vec<f32>,

    pub label: String,
}

pub(super) fn wrist_overrides(root: &Node, v: &WristView, o: &mut Over) {
    for name in ["BackGround", "Wrist", "WristcutBar"] {
        if let Some(n) = find_by_name(root, name) {
            o.solid.insert(n.id.clone());
        }
    }

    if let Some(b) = find_by_name(root, "WristcutBar") {
        o.shift.insert(b.id.clone(), (0.0, v.bar_y + 100.0));
    }

    if v.scripted {
        for name in ["GoButton", "ActionButton (1)"] {
            if let Some(b) = find_by_name(root, name) {
                o.off.insert(b.id.clone());
            }
        }
        return;
    }
    if let Some(b) = find_by_name(root, "GoButton") {
        o.hit.insert(b.id.clone(), "wrist:go".into());
        if let Some(t) = find_by_name(b, "ButtonText") {
            o.text.insert(t.id.clone(), v.label.clone());
        }
    }
}

pub struct PillSheetView<'a> {
    pub app: &'a str,

    pub dose: i32,

    pub tekiryou: i32,

    pub shake: f32,
}

fn pill_tablets<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
    if n.scripts.iter().any(|s| s == "TabletView") {
        out.push(n);
        return;
    }
    for c in &n.children {
        pill_tablets(c, out);
    }
}

pub(super) fn pill_sheet_overrides(root: &Node, v: &PillSheetView, hinted: &[String], o: &mut Over) {
    let Some(sheet) = super::pill_sheet_node(root) else {
        return;
    };

    let horror = v.app == "PillPuron_Horror";
    if !horror {
        o.hit.insert(sheet.id.clone(), format!("pill:dose:{}", v.app));
    }
    if v.shake != 0.0 {
        o.shift.insert(sheet.id.clone(), (0.0, v.shake));
    }
    let mut tabs = vec![];
    pill_tablets(sheet, &mut tabs);
    if tabs.is_empty() {
        fn images<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
            if n.name == "Tablet" && n.image.is_some() {
                out.push(n);
            }
            for c in &n.children {
                images(c, out);
            }
        }
        images(sheet, &mut tabs);

        tabs.sort_by(|a, b| {
            b.xf.pos
                .map_or(0.0, |p| p[1])
                .partial_cmp(&a.xf.pos.map_or(0.0, |p| p[1]))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    tabs.sort_by(|a, b| a.name.cmp(&b.name));
    for t in tabs.iter().take(v.dose.max(0) as usize) {
        o.off.insert(t.id.clone());
    }

    let overdose = v.dose > v.tekiryou;
    let first_visible = if horror { overdose } else { v.dose == v.tekiryou };
    let mut sheet_hint = false;
    for (n, show) in [
        (find_by_name(root, "ActionButton"), first_visible),
        (find_by_name(root, "ActionButton (1)"), overdose),
    ] {
        if let Some(n) = n {
            sheet_hint |= n.action_button.as_ref().is_some_and(|ab| hinted.contains(&ab.action));
            if show {
                o.on.insert(n.id.clone());
            } else {
                o.off.insert(n.id.clone());
            }
        }
    }
    if let Some(badge) = find_by_name(sheet, "Badge") {
        if sheet_hint {
            o.on.insert(badge.id.clone());
        } else {
            o.off.insert(badge.id.clone());
        }
    }

    if let Some(unit) = find_by_name(root, "yakjoo") {
        fn reset(n: &Node, o: &mut Over) {
            if n.tmp.is_some() || n.text.is_some() {
                o.shift.insert(n.id.clone(), (0.0, 0.0));
            }
            for c in &n.children {
                reset(c, o);
            }
        }
        reset(unit, o);
    }
}
