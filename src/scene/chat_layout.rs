use super::*;
const STAMPS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/stamps.json"));

pub const USER_STAMPS: [&str; 8] = [
    "OK",
    "Saikouka",
    "Pien",
    "Waritodoudemoii",
    "Gomen",
    "Bujisibou",
    "Love",
    "Sorena",
];

const JINE_SPACING: f32 = 25.0;
const JINE_MARGIN_TOP: f32 = 20.0;
const JINE_MARGIN_BOTTOM: f32 = 30.0;
const JINE_CONTENT_INSET: f32 = 28.5;

const JINE_TEXT_SIZE: f32 = 24.0;
const JINE_TEXT_COLOR: [f32; 4] = [0.078431375, 0.011764706, 0.6509804, 1.0];

const JINE_AME_BALLOON: [f32; 4] = [0.8039216, 0.9254902, 0.99215686, 1.0];
const JINE_PI_BALLOON: [f32; 4] = [0.29803923, 0.9647059, 0.3254902, 1.0];

const JINE_SEPARATOR: [f32; 4] = [0.8039216, 0.9254902, 0.99215686, 1.0];

pub const JINE_MSG_FADE_SEC: f64 = 0.4;

pub const JINE_SEPARATOR_FADE_SEC: f64 = 0.2;

pub fn jine_msg_fade(separator: bool, age: f64) -> f32 {
    let dur = if separator {
        JINE_SEPARATOR_FADE_SEC
    } else {
        JINE_MSG_FADE_SEC
    };
    let t = (age.max(0.0) / dur).clamp(0.0, 1.0);
    (1.0 - (1.0 - t) * (1.0 - t)) as f32
}

fn stamp_lang_key(l: crate::stream::Lang) -> &'static str {
    use crate::stream::Lang::*;
    match l {
        Jp => "jp",
        En => "en",
        Cn => "cn",
        Ko => "ko",
        Tw => "tw",
        Vn => "vn",
        Fr => "fr",
        It => "it",
        Ge => "ge",
        Sp => "sp",
        Ru => "ru",
    }
}

fn stamps() -> &'static std::collections::HashMap<String, serde_json::Value> {
    static T: std::sync::OnceLock<std::collections::HashMap<String, serde_json::Value>> = std::sync::OnceLock::new();
    T.get_or_init(|| serde_json::from_str(STAMPS_JSON).unwrap_or_default())
}

pub fn stamp_file_type(ty: &str, lang: crate::stream::Lang) -> Option<String> {
    let v = stamps().get(ty)?;
    [stamp_lang_key(lang), "en", "jp"]
        .iter()
        .find_map(|k| v.get(*k).and_then(|x| x.as_str()))
        .map(str::to_string)
}

pub fn stamp_file(i: usize, lang: crate::stream::Lang) -> Option<String> {
    stamp_file_type(USER_STAMPS.get(i)?, lang)
}

pub(super) fn stamp_panel_items(
    panel: Rect,
    lang: crate::stream::Lang,
    out: &mut Vec<Item>,
    hits: &mut Vec<ActionHit>,
) {
    out.push(Item {
        path: "jine/panel".into(),
        rect: panel,
        alpha: 1.0,
        kind: Kind::Image {
            sprite: Some(SpriteRef {
                png: "__solid".into(),
                rect: None,
                border: [0.0; 4],
                pivot: [0.5, 0.5],
                ppu: 100.0,
            }),
            color: [0.67058825, 0.61960787, 0.84705883, 1.0],
            sliced: false,
        },
    });
    let (cell, gap, cols) = (112.0f32, 8.0f32, 4usize);
    let total = USER_STAMPS.len();
    let row_w = cols.min(total) as f32 * cell + (cols.min(total) as f32 - 1.0) * gap;
    let x0 = panel.x + (panel.w - row_w) / 2.0;
    for i in 0..total {
        let Some(file) = stamp_file(i, lang) else { continue };
        let (col, row) = (i % cols, i / cols);
        let rect = Rect {
            x: x0 + col as f32 * (cell + gap),
            y: panel.y + panel.h - (row as f32 + 1.0) * cell - row as f32 * gap,
            w: cell,
            h: cell,
        };
        let sprite = SpriteRef {
            png: file,
            rect: None,
            border: [0.0; 4],
            pivot: [0.5, 0.5],
            ppu: 100.0,
        };
        out.push(Item {
            path: format!("jine/stamp{i}"),
            rect,
            alpha: 1.0,
            kind: Kind::Image {
                sprite: Some(sprite),
                color: [1.0; 4],
                sliced: false,
            },
        });
        hits.push(ActionHit {
            action: format!("jine:stamp:{i}"),
            rect,
        });
    }
}

pub(super) fn input_panel_items(panel: Rect, t: &str, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let box_r = Rect {
        x: panel.x + 2.0,
        y: panel.y + 4.0,
        w: (panel.w - 4.0).max(10.0),
        h: (panel.h - 8.0).max(10.0),
    };
    let pill = SpriteRef {
        png: "JINE_date.png".into(),
        rect: None,
        border: [7.0; 4],
        pivot: [0.5, 0.5],
        ppu: 100.0,
    };
    out.push(Item {
        path: "jine/input".into(),
        rect: box_r,
        alpha: 1.0,
        kind: Kind::Image {
            sprite: Some(pill),
            color: [1.0; 4],
            sliced: true,
        },
    });
    let max_w = (box_r.w - 24.0).max(40.0);
    let mut lines = crate::ui::wrap_px(t, max_w, JINE_TEXT_SIZE);
    if lines.is_empty() {
        lines.push(String::new());
    }
    let max_lines = (((box_r.h - 16.0) / (JINE_TEXT_SIZE * 1.35)).floor() as usize).max(1);
    if lines.len() > max_lines {
        lines.drain(0..lines.len() - max_lines);
    }
    if let Some(last) = lines.last_mut() {
        last.push('_');
    } else {
        lines.push("_".into());
    }
    let line_h = JINE_TEXT_SIZE * 1.35;
    let text_top = box_r.y + box_r.h - 8.0;
    for (i, l) in lines.iter().enumerate() {
        out.push(Item {
            path: "jine/inputtext".into(),
            rect: Rect {
                x: box_r.x + 12.0,
                y: text_top - (i as f32 + 1.0) * line_h,
                w: max_w,
                h: line_h,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: l.clone(),
                size: JINE_TEXT_SIZE,
                color: [0.19607843, 0.19607843, 0.19607843, 1.0],
                align: 0,
            },
        });
    }
    out.push(Item {
        path: "jine/inputcount".into(),
        rect: Rect {
            x: box_r.x + box_r.w - 210.0,
            y: box_r.y + 10.0,
            w: 196.0,
            h: 20.0,
        },
        alpha: 1.0,
        kind: Kind::Text {
            text: format!("{} / 100  Enter", t.chars().count()),
            size: 16.0,
            color: [0.45, 0.45, 0.45, 1.0],
            align: 2,
        },
    });
    let send = Rect {
        x: box_r.x + box_r.w - 106.0,
        y: panel.y + 8.0,
        w: 40.0,
        h: (panel.h - 16.0).max(20.0),
    };
    out.push(Item {
        path: "jine/send".into(),
        rect: send,
        alpha: 1.0,
        kind: Kind::Text {
            text: "▲".into(),
            size: 16.0,
            color: [0.3019608, 0.13725491, 0.8117647, 1.0],
            align: 4,
        },
    });
    hits.push(ActionHit {
        action: "input:focus".into(),
        rect: box_r,
    });
    hits.push(ActionHit {
        action: "jine:send".into(),
        rect: send,
    });
}

pub(super) fn options_panel_items(panel: Rect, options: &[String], out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let line_h = JINE_TEXT_SIZE * 1.35;
    let right = panel.x + panel.w - 20.0;
    let mut top = panel.y + panel.h - 2.0;
    let pill = SpriteRef {
        png: "JINE_date.png".into(),
        rect: None,
        border: [7.0; 4],
        pivot: [0.5, 0.5],
        ppu: 100.0,
    };
    for (i, o) in options.iter().enumerate() {
        let o = if let Some(v) = o.strip_prefix("\u{1}line:") {
            jine_line_text(v)
        } else {
            o.clone()
        };
        let lines = crate::ui::wrap_px(&strip_rich(&o), 420.0, JINE_TEXT_SIZE);
        let lines = if lines.is_empty() { vec![String::new()] } else { lines };
        let widest = lines
            .iter()
            .map(|l| crate::ui::text_width(l, JINE_TEXT_SIZE))
            .fold(0.0, f32::max);
        let w = (widest + 30.0).clamp(70.0, 450.0);

        let h = lines.len() as f32 * line_h + 16.0;
        if top - h < panel.y - 2.0 {
            break;
        }
        let rect = Rect {
            x: right - w,
            y: top - h,
            w,
            h,
        };
        out.push(Item {
            path: format!("jine/opt{i}"),
            rect,
            alpha: 1.0,
            kind: Kind::Image {
                sprite: Some(pill.clone()),
                color: JINE_PI_BALLOON,
                sliced: true,
            },
        });

        let block_top = top - ((h - lines.len() as f32 * line_h) / 2.0);
        for (li, l) in lines.iter().enumerate() {
            let ly = block_top - (li as f32 + 1.0) * line_h;
            out.push(Item {
                path: "jine/opttext".into(),
                rect: Rect {
                    x: rect.x + 15.0,
                    y: ly,
                    w: w - 30.0,
                    h: line_h,
                },
                alpha: 1.0,
                kind: Kind::Text {
                    text: l.clone(),
                    size: JINE_TEXT_SIZE,
                    color: JINE_TEXT_COLOR,
                    align: 0,
                },
            });
        }
        hits.push(ActionHit {
            action: format!("jine:opt:{i}"),
            rect,
        });
        top -= h + 2.0;
    }
}

pub(super) enum JineMsg<'a> {
    Stamp(&'a str),
    Day(i32),
    Part(i32),
    Separator(String),
    Text {
        ame: bool,
        text: &'a str,
        photo: Option<&'a str>,
    },
}

const JINE_PHOTO_WIDTH: f32 = 299.0;
const JINE_PHOTO_HEIGHT: f32 = 177.0;
const JINE_PHOTO_GAP: f32 = 10.0;

pub fn jine_photo_file(image_id: &str) -> Option<&str> {
    if image_id.is_empty() || image_id == "N/A" {
        return None;
    }
    static FILES: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    let files = FILES.get_or_init(|| picture_list().into_iter().map(|(_, file)| file).collect());
    files.contains(image_id).then_some(image_id)
}

pub(super) fn parse_jine_msg(from_ame: bool, raw: &str) -> JineMsg<'_> {
    if let Some(v) = raw.strip_prefix("\u{1}stamp:") {
        return JineMsg::Stamp(v);
    }
    if let Some(v) = raw.strip_prefix("\u{1}day:") {
        return JineMsg::Day(v.parse().unwrap_or(0));
    }
    if let Some(v) = raw.strip_prefix("\u{1}part:") {
        return JineMsg::Part(v.parse().unwrap_or(-1));
    }
    if let Some(v) = raw.strip_prefix("\u{1}sep:") {
        return JineMsg::Separator(strip_rich(v));
    }
    if let Some(v) = raw.strip_prefix("\u{1}sepline:") {
        return JineMsg::Separator(strip_rich(&jine_line_text(v)));
    }

    if let Some(v) = raw.strip_prefix("\u{1}line:") {
        let row = jine_line_table().find(v);
        let text = row
            .map(|r| crate::stream::body(r, crate::settings::current_lang()))
            .unwrap_or_default();
        let photo = row.filter(|_| from_ame).and_then(|r| jine_photo_file(r.str("ImageId")));
        return JineMsg::Text {
            ame: from_ame,
            text,
            photo,
        };
    }
    JineMsg::Text {
        ame: from_ame,
        text: raw,
        photo: None,
    }
}

pub(super) fn jine_line_table() -> &'static crate::master::Table {
    static T: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    T.get_or_init(crate::master::line)
}

fn jine_line_text(id: &str) -> String {
    jine_line_text_lang(id, crate::settings::current_lang())
}

pub fn jine_line_text_lang(id: &str, lang: crate::stream::Lang) -> String {
    jine_line_table()
        .find(id)
        .map(|r| crate::stream::body(r, lang).to_string())
        .unwrap_or_default()
}

fn jine_part_text(part: i32) -> String {
    match part {
        -1 => "---".into(),
        0..=3 => sys_text(&format!("System_Daypart{part}")).unwrap_or_default(),
        _ => sys_text("System_Daypart3").unwrap_or_default(),
    }
}

pub(super) struct JineCell<'a> {
    kind: JineMsg<'a>,
    pub(super) lines: Vec<String>,
    w: f32,
    h: f32,
    cell_h: f32,
    size: f32,
}

pub(super) fn jine_cell<'a>(from_ame: bool, raw: &'a str, content_w: f32) -> JineCell<'a> {
    let kind = parse_jine_msg(from_ame, raw);
    match &kind {
        JineMsg::Stamp(_) => JineCell {
            kind,
            lines: vec![],
            w: 112.0,
            h: 112.0,
            cell_h: 112.0,
            size: 0.0,
        },
        JineMsg::Day(d) => {
            let text = day_text(*d, false);
            let w = (crate::ui::text_width(&text, 16.0) + 24.0).clamp(160.0, 450.0);
            JineCell {
                kind,
                lines: vec![text],
                w,
                h: 24.0,
                cell_h: 40.0,
                size: 16.0,
            }
        }
        JineMsg::Part(p) => {
            let text = jine_part_text(*p);
            let w = (crate::ui::text_width(&text, 16.0) + 24.0).clamp(160.0, 450.0);
            JineCell {
                kind,
                lines: vec![text],
                w,
                h: 20.0,
                cell_h: 20.0,
                size: 16.0,
            }
        }
        JineMsg::Separator(text) => {
            let lines = crate::ui::wrap_px(text, 420.0, 16.0);
            let widest = lines.iter().map(|l| crate::ui::text_width(l, 16.0)).fold(0.0, f32::max);
            let w = (widest + 24.0).clamp(160.0, 450.0);
            let h = (lines.len() as f32 * 16.0 * 1.3 + 8.0).max(20.0);
            JineCell {
                kind,
                lines,
                w,
                h,
                cell_h: 20.0f32.max(h),
                size: 16.0,
            }
        }
        JineMsg::Text { ame, text, photo } => {
            let max_w = 450.0f32.min(content_w.max(80.0));
            let lines = crate::ui::wrap_px(&strip_rich(text), (max_w - 30.0).max(40.0), JINE_TEXT_SIZE);
            let lines = if lines.is_empty() { vec![String::new()] } else { lines };
            let widest = lines
                .iter()
                .map(|l| crate::ui::text_width(l, JINE_TEXT_SIZE))
                .fold(0.0, f32::max);
            let w = (widest + 30.0).clamp(70.0, max_w);
            let line_h = JINE_TEXT_SIZE * 1.35;

            let h = lines.len() as f32 * line_h + if *ame { 16.0 } else { 11.0 };
            let cell_h = if photo.is_some() {
                h + JINE_PHOTO_GAP + JINE_PHOTO_HEIGHT
            } else if *ame {
                h.max(50.0)
            } else {
                h
            };
            JineCell {
                kind,
                lines,
                w,
                h,
                cell_h,
                size: JINE_TEXT_SIZE,
            }
        }
    }
}

struct JineHeights {
    lang: crate::stream::Lang,
    width: f32,
    rows: Vec<((bool, String), f32)>,
}

impl JineHeights {
    fn update(&mut self, msgs: &[(bool, String)]) -> f32 {
        let shared = self
            .rows
            .iter()
            .zip(msgs)
            .take_while(|((old, _), msg)| old == *msg)
            .count();
        self.rows.truncate(shared);
        let mut total = self.rows.last().map_or(JINE_MARGIN_TOP + JINE_MARGIN_BOTTOM, |r| r.1);
        for msg in &msgs[shared..] {
            if !self.rows.is_empty() {
                total += JINE_SPACING;
            }
            total += jine_cell(msg.0, &msg.1, self.width).cell_h;
            self.rows.push((msg.clone(), total));
        }
        total
    }
}

pub fn jine_content_height(msgs: &[(bool, String)], area_w: f32) -> f32 {
    thread_local! {
        static HEIGHTS: std::cell::RefCell<Vec<JineHeights>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let width = (area_w - 2.0 * JINE_CONTENT_INSET).clamp(80.0, 450.0);
    let lang = crate::settings::current_lang();
    HEIGHTS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(layout) = cache.iter_mut().find(|c| c.width == width && c.lang == lang) {
            return layout.update(msgs);
        }
        if cache.len() == 2 {
            cache.remove(0);
        }
        let mut layout = JineHeights {
            lang,
            width,
            rows: Vec::new(),
        };
        let height = layout.update(msgs);
        cache.push(layout);
        height
    })
}

pub fn jine_scroll_limit(msgs: &[(bool, String)], area_w: f32, area_h: f32) -> f32 {
    (jine_content_height(msgs, area_w) - area_h).max(0.0)
}

pub(super) fn jine_items(j: &JineData, area: Rect, bounds: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let view = intersect(area, bounds);
    let top = view.y + view.h;

    out.push(Item {
        path: "jine/clip".into(),
        rect: view,
        alpha: 0.0,
        kind: Kind::Image {
            sprite: None,
            color: [0.0; 4],
            sliced: false,
        },
    });
    let content_w = (area.w - 2.0 * JINE_CONTENT_INSET).max(80.0);
    let content_x = area.x + JINE_CONTENT_INSET;
    let content_right = content_x + content_w;
    let total = jine_content_height(&j.msgs, area.w);
    let limit = (total - area.h).max(0.0);

    let top_shift = (area.h - total).max(0.0);
    let scroll = j.scroll.clamp(0.0, limit);
    let sprite_of = |n: &Node, name: &str| {
        find_by_name(n, name)
            .and_then(|b| b.sprite_renderer.as_ref())
            .map(|s| (s.sprite.clone(), s.color))
    };
    let tail_of = |n: &Node| sprite_of(n, "Tail_2D");
    let balloon = |ame: bool| sprite_of(if ame { &j.ame } else { &j.pi }, "Balloon_2D");
    let mut y = area.y + JINE_MARGIN_BOTTOM - scroll + top_shift;
    for (idx, (from_ame, raw)) in j.msgs.iter().enumerate().rev() {
        let cell = jine_cell(*from_ame, raw, content_w);
        let ch = cell.cell_h;
        if y + ch <= area.y {
            y += ch + JINE_SPACING;
            continue;
        }
        if y >= top {
            break;
        }
        let cell_top = y + ch;
        let fade = j.births.get(idx).map_or(1.0, |&born| {
            jine_msg_fade(matches!(&cell.kind, JineMsg::Day(_) | JineMsg::Part(_)), j.now - born)
        });
        match &cell.kind {
            JineMsg::Stamp(file) => {
                let h = cell.h;
                let x = if *from_ame {
                    content_x + 58.0
                } else {
                    content_right - cell.w
                };
                let sprite = SpriteRef {
                    png: file.to_string(),
                    rect: None,
                    border: [0.0; 4],
                    pivot: [0.5, 0.5],
                    ppu: 100.0,
                };
                out.push(Item {
                    path: "jine/stampmsg".into(),
                    rect: Rect {
                        x,
                        y: cell_top - h,
                        w: h,
                        h,
                    },
                    alpha: 1.0,
                    kind: Kind::Image {
                        sprite: Some(sprite),
                        color: [1.0; 4],
                        sliced: false,
                    },
                });
            }
            JineMsg::Day(_) | JineMsg::Part(_) | JineMsg::Separator(_) => {
                let bx = content_x + (content_w - cell.w) / 2.0;
                let by = cell_top - cell.h;
                let pill = SpriteRef {
                    png: "JINE_date.png".into(),
                    rect: None,
                    border: [7.0; 4],
                    pivot: [0.5, 0.5],
                    ppu: 100.0,
                };
                out.push(Item {
                    path: "jine/separator".into(),
                    rect: Rect {
                        x: bx,
                        y: by,
                        w: cell.w,
                        h: cell.h,
                    },
                    alpha: fade,
                    kind: Kind::Image {
                        sprite: Some(pill),
                        color: JINE_SEPARATOR,
                        sliced: true,
                    },
                });
                let line_h = cell.size * 1.35;
                let block_top = by + (cell.h + cell.lines.len() as f32 * line_h) / 2.0;
                for (i, l) in cell.lines.iter().enumerate() {
                    out.push(Item {
                        path: "jine/separatortext".into(),
                        rect: Rect {
                            x: bx + 6.0,
                            y: block_top - (i as f32 + 1.0) * line_h,
                            w: cell.w - 12.0,
                            h: line_h,
                        },
                        alpha: fade,
                        kind: Kind::Text {
                            text: l.clone(),
                            size: cell.size,
                            color: JINE_TEXT_COLOR,
                            align: 1,
                        },
                    });
                }
            }
            JineMsg::Text { ame, photo, .. } => {
                let bx = if *ame { content_x + 58.0 } else { content_right - cell.w };
                let by = cell_top - cell.h;
                if let Some(file) = photo {
                    let rect = Rect {
                        x: bx,
                        y,
                        w: JINE_PHOTO_WIDTH,
                        h: JINE_PHOTO_HEIGHT,
                    };
                    let visible = visible_overlap(rect, view);
                    if visible.w > 0.0 && visible.h > 0.0 {
                        let sprite = SpriteRef {
                            png: format!("pics/{file}.png"),
                            rect: None,
                            border: [0.0; 4],
                            pivot: [0.5, 0.5],
                            ppu: 100.0,
                        };
                        out.push(Item {
                            path: "jine/photo".into(),
                            rect,
                            alpha: 1.0,
                            kind: Kind::Image {
                                sprite: Some(sprite),
                                color: [1.0; 4],
                                sliced: false,
                            },
                        });
                        hits.push(ActionHit {
                            action: format!("jine:img:{file}"),
                            rect: visible,
                        });
                    }
                }
                let (sprite, color) = balloon(*ame).unwrap_or_else(|| {
                    let s = SpriteRef {
                        png: "JINE_date.png".into(),
                        rect: None,
                        border: [7.0; 4],
                        pivot: [0.5, 0.5],
                        ppu: 100.0,
                    };
                    (Some(s), if *ame { JINE_AME_BALLOON } else { JINE_PI_BALLOON })
                });
                out.push(Item {
                    path: "jine/balloon".into(),
                    rect: Rect {
                        x: bx,
                        y: by,
                        w: cell.w,
                        h: cell.h,
                    },
                    alpha: fade,
                    kind: Kind::Image {
                        sprite,
                        color,
                        sliced: true,
                    },
                });
                if let Some((sprite, c)) = tail_of(if *ame { &j.ame } else { &j.pi }) {
                    let tail = if *ame {
                        Rect {
                            x: bx - 7.69,
                            y: cell_top - 24.0,
                            w: 8.0,
                            h: 24.0,
                        }
                    } else {
                        Rect {
                            x: bx + cell.w,
                            y: cell_top - 24.0,
                            w: 8.0,
                            h: 24.0,
                        }
                    };
                    out.push(Item {
                        path: "jine/tail".into(),
                        rect: tail,
                        alpha: fade,
                        kind: Kind::Image {
                            sprite,
                            color: c,
                            sliced: false,
                        },
                    });
                }
                let line_h = cell.size * 1.35;
                let block_top = if *ame {
                    by + cell.h - 8.0
                } else {
                    by + (cell.h + cell.lines.len() as f32 * line_h) / 2.0
                };
                for (i, l) in cell.lines.iter().enumerate() {
                    out.push(Item {
                        path: "jine/text".into(),
                        rect: Rect {
                            x: bx + 15.0,
                            y: block_top - (i as f32 + 1.0) * line_h,
                            w: (cell.w - 30.0).max(10.0),
                            h: line_h,
                        },
                        alpha: fade,
                        kind: Kind::Text {
                            text: l.clone(),
                            size: cell.size,
                            color: JINE_TEXT_COLOR,
                            align: 0,
                        },
                    });
                }
            }
        }
        if matches!(cell.kind, JineMsg::Text { .. } | JineMsg::Stamp(_)) {
            if *from_ame {
                if let Some((sprite, c)) = sprite_of(&j.ame, "Icon2D") {
                    out.push(Item {
                        path: "jine/icon".into(),
                        rect: Rect {
                            x: content_x,
                            y: cell_top - 50.0,
                            w: 50.0,
                            h: 50.0,
                        },
                        alpha: fade,
                        kind: Kind::Image {
                            sprite,
                            color: c,
                            sliced: false,
                        },
                    });
                }
            } else if j.read_receipts.get(idx).copied().unwrap_or(false) {
                if let Some(t) = sys_text("JINE_Kidoku") {
                    out.push(Item {
                        path: "jine/kidoku".into(),
                        rect: Rect {
                            x: content_right - cell.w,
                            y: y - 20.0,
                            w: 40.0,
                            h: 16.0,
                        },
                        alpha: 1.0,
                        kind: Kind::Text {
                            text: t,
                            size: 16.0,
                            color: [1.0; 4],
                            align: 0,
                        },
                    });
                }
            }
        }
        y += ch + JINE_SPACING;
    }
}

#[derive(Default)]
pub struct JineView {
    pub show_latest: bool,
    pub stamps_hidden: bool,

    pub msgs: Vec<(bool, String)>,

    pub births: Vec<f64>,

    pub now: f64,

    pub options: Vec<String>,
    pub options_age: f64,

    pub input: Option<String>,

    pub scroll: f32,

    pub read_receipts: Vec<bool>,
}
