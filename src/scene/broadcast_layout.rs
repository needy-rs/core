use super::*;
pub struct StreamView {
    pub title: String,
    pub detail: String,
    pub anti: Option<String>,
    pub speed_tint: f32,

    pub jimaku: String,

    pub jimaku_plate: Option<JimakuPlate>,

    pub comments: Vec<StreamComment>,

    pub read_comments: Vec<StreamComment>,

    pub hover: Option<u32>,
    pub deletion_tints: std::collections::HashMap<u32, [f32; 4]>,

    pub scroll: f32,

    pub ame_frame: Option<String>,

    pub bg: Option<&'static str>,

    pub no_chair: bool,

    pub speed: i32,
    pub speed_locked: bool,

    pub paused: bool,

    pub start_read: bool,
    pub uncontrollable: bool,

    pub progress: f32,

    pub end_card: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JimakuPlate {
    pub w: f32,
    pub h: f32,

    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StreamComment {
    pub id: u32,
    pub text: String,

    pub clickable: bool,

    pub pickable: bool,

    pub bg: Option<[f32; 4]>,
    pub height: f32,

    #[doc(hidden)]
    pub deleted: bool,
}

pub fn jimaku_display(text: &str) -> String {
    strip_rich(&text.replace("\\n", "\n"))
}

pub const JIMAKU_TEXT_W: f32 = 636.0;

pub fn wrap_measure(text: &str, max_px: f32, size: f32, measure: &dyn Fn(&str, f32) -> f32) -> Vec<String> {
    let out = crate::emoji::wrap_text(text, max_px, &|s| measure(s, size));
    if out.is_empty() {
        vec![String::new()]
    } else {
        out
    }
}

pub fn jimaku_plate_from(lines: &[String], measure: &dyn Fn(&str, f32) -> f32) -> JimakuPlate {
    let n = lines.len().max(1);
    let widest = lines.iter().map(|l| measure(l, 24.0)).fold(0.0, f32::max);

    let line_h = 24.0 * 1.25;

    let y = if n == 6 {
        115.0
    } else if n == 5 {
        95.0
    } else if n == 4 {
        75.0
    } else {
        55.0
    };
    JimakuPlate {
        w: (widest + 60.0).clamp(460.0, JIMAKU_TEXT_W + 60.0),
        h: n as f32 * line_h + 20.0,
        y,
    }
}

pub fn jimaku_layout(text: &str, measure: &dyn Fn(&str, f32) -> f32) -> (Vec<String>, JimakuPlate) {
    let lines = wrap_measure(&jimaku_display(text), JIMAKU_TEXT_W, 24.0, measure);
    let plate = jimaku_plate_from(&lines, measure);
    (lines, plate)
}

pub(super) fn stream_overrides(root: &Node, v: &StreamView, o: &mut Over) {
    if let (Some(balloon), Some(text)) = (find_by_name(root, "anti"), &v.anti) {
        o.on.insert(balloon.id.clone());
        o.solid.insert(balloon.id.clone());
        if let Some(label) = balloon.children.iter().find(|c| c.tmp.is_some()) {
            let measure = crate::ui::text_width;
            let lines = wrap_measure(text, 520.0, 24.0, &measure);
            let width = lines.iter().map(|line| measure(line, 24.0)).fold(0.0, f32::max);
            let label_width = (width + 20.0).max(176.0);
            let label_height = (30.0 * lines.len() as f32).max(51.0);
            let width = label_width + 131.0;
            let prefab_width = balloon.xf.size.map_or(width, |size| size[0]);
            o.shift.insert(balloon.id.clone(), ((prefab_width - width) / 2.0, 0.0));
            o.size
                .insert(balloon.id.clone(), [width, (label_height + 20.0).max(91.0)]);
            o.size.insert(label.id.clone(), [label_width, label_height]);
            o.text.insert(label.id.clone(), lines.join("\n"));
        }
    }
    if let (Some(area), Some(f)) = (find_by_name(root, "tenArea"), &v.ame_frame) {
        o.ame = Some((area.id.clone(), f.clone()));
    }

    if let (Some(bg), Some(file)) = (find_by_name(root, "tenBg"), v.bg) {
        o.img.insert(bg.id.clone(), file.to_string());
    }
    if !v.no_chair {
        if let Some(nc) = find_by_name(root, "nochair") {
            o.off.insert(nc.id.clone());
        }
    }
    if v.end_card {
        if let Some(n) = find_by_name(root, "EndCard") {
            o.on.insert(n.id.clone());
        }
        if let Some(a) = find_by_name(root, "tenArea") {
            o.off.insert(a.id.clone());
        }
    }

    if let Some(b) = find_by_name(root, "Button") {
        if v.speed_locked {
            o.off.insert(b.id.clone());
        } else {
            o.hit.insert(b.id.clone(), "live:speed".into());
        }
        if let Some(image) = b.image.as_ref().filter(|_| v.speed_tint > 0.0) {
            let mut color = image.color;
            color[1] *= 1.0 - 0.2 * v.speed_tint;
            color[2] *= 1.0 - 0.2 * v.speed_tint;
            o.color.insert(b.id.clone(), color);
        }
    }
    if let Some(s) = find_by_name(root, "'SkipButton '") {
        if v.speed_locked {
            o.off.insert(s.id.clone());
        } else {
            o.hit.insert(s.id.clone(), "live:skip".into());
        }
    }
    if let Some(b) = find_by_name(root, "Button").filter(|b| b.children.iter().any(|c| c.name.starts_with("Text"))) {
        let label = if v.paused {
            sys_text("System_ChoosingComment")
        } else {
            sys_text(match v.speed {
                1 => "HaishinSpeed_2",
                0 | 3 => "HaishinSpeed_1",
                _ => "HaishinSpeed_3",
            })
        };
        if let (Some(t), Some(txt)) = (b.children.iter().find(|c| c.name.starts_with("Text")), label) {
            o.text.insert(t.id.clone(), txt);
        }
    }

    if let Some(l) = find_by_name(root, "commentLabel") {
        if let Some(t) = sys_text(if v.uncontrollable {
            "Sysyem_NotReadComment"
        } else if v.start_read {
            "Sysyem_StartRead"
        } else {
            "Sysyem_ReadComment"
        }) {
            o.text.insert(l.id.clone(), t);
        }
    }
    if v.uncontrollable {
        if let Some(y) = find_by_name(root, "YomucommentParent") {
            o.off.insert(y.id.clone());
        }
    }
    for (name, text) in [("HaisinTitle", &v.title), ("HaisinDetail", &v.detail)] {
        if let Some(n) = find_by_name(root, name) {
            o.text.insert(n.id.clone(), text.clone());
        }
    }

    if let Some(slider) = find_by_name(root, "Slider") {
        o.shift.insert(slider.id.clone(), (0.0, -1.5));
        let ew = find_by_name(root, "eizo")
            .and_then(|e| e.xf.size)
            .map_or(696.0, |s| s[0]);
        let ss = slider.xf.size.unwrap_or([-40.0, 4.0]);
        let sw = ew + ss[0];
        let track_h = ss[1] * 0.5;
        if let Some(bg) = slider.children.iter().find(|c| c.name == "Background") {
            o.solid.insert(bg.id.clone());
            o.size.insert(bg.id.clone(), [sw, track_h]);
        }
        if let Some(fill) = find_by_name(slider, "Fill") {
            let area_w = find_by_name(slider, "Fill Area")
                .and_then(|a| a.xf.size)
                .map_or(sw - 20.0, |s| sw + s[0]);
            let base = fill.xf.size.map_or([10.0, 0.0], |s| s);
            o.solid.insert(fill.id.clone());
            o.size
                .insert(fill.id.clone(), [v.progress.clamp(0.0, 1.0) * area_w, track_h]);

            o.shift.insert(fill.id.clone(), (base[0] * 0.5, 0.0));
        }
    }
    if let Some(j) = find_by_name(root, "jimaku") {
        o.solid.insert(j.id.clone());

        if let Some(t) = j.children.iter().find(|c| c.name.starts_with("Text")) {
            o.text.insert(t.id.clone(), v.jimaku.clone());
        }
        match v.jimaku_plate {
            Some(plate) if !v.jimaku.is_empty() => o.jimaku = Some(plate),
            _ => {
                o.off.insert(j.id.clone());
            }
        }
    }

    if let Some(sv) = find_by_name(root, "Scroll View") {
        o.solid.insert(sv.id.clone());
        o.color.insert(
            sv.id.clone(),
            crate::live::read_panel_background(v.uncontrollable, v.start_read),
        );
        o.hit.insert(sv.id.clone(), "live:scroll".into());
    }
    if let Some(parent) = find_by_name(root, "CommentParent") {
        let view_h = find_by_name(root, "Scroll View")
            .and_then(|s| s.xf.size)
            .map_or(STREAM_COMMENT_VIEW_H, |s| s[1]);

        let oldest = v.comments.len().saturating_sub(parent.children.len());
        let all = &v.comments[oldest..];
        let content: f32 = all.iter().map(|c| c.height).sum();
        let scroll = v.scroll.clamp(0.0, (content - view_h).max(0.0));

        let mut total = 0.0f32;
        let mut first = all.len();
        for c in all.iter().rev() {
            if !all.is_empty() && total >= view_h + scroll {
                break;
            }
            let prev = total;
            total += c.height;
            first -= 1;

            if scroll <= 0.01 && prev + c.height > view_h + 0.01 {
                total = prev;
                first += 1;
                break;
            }
        }
        let mut top = total - view_h - scroll;
        for (i, slot) in parent.children.iter().enumerate() {
            match all.get(first + i) {
                Some(c) if c.deleted && !v.deletion_tints.contains_key(&c.id) => {
                    o.off.insert(slot.id.clone());
                    top -= c.height;
                }
                Some(c) => {
                    let sz = slot.xf.size.unwrap_or([380.0, 46.0]);
                    let pos = slot.xf.pos.unwrap_or([0.0, 0.0]);
                    let pivot = slot.xf.pivot.unwrap_or([0.5, 0.5]);
                    let prefab_top = pos[1] + (1.0 - pivot[1]) * sz[1];
                    o.on.insert(slot.id.clone());
                    o.shift.insert(slot.id.clone(), (0.0, top - prefab_top));
                    o.size.insert(slot.id.clone(), [sz[0], c.height]);

                    if let Some(bg) = c.bg {
                        o.solid.insert(slot.id.clone());
                        o.color.insert(slot.id.clone(), bg);
                    }
                    let hovered = v.hover == Some(c.id);
                    for ch in &slot.children {
                        if ch.name == "Text" {
                            o.text.insert(ch.id.clone(), c.text.clone());
                            if let Some(tint) = v.deletion_tints.get(&c.id) {
                                let mut color = ch.tmp.as_ref().map_or([1.0; 4], |t| t.color);
                                for (channel, factor) in color.iter_mut().zip(tint) {
                                    *channel *= factor;
                                }
                                o.color.insert(ch.id.clone(), color);
                            }

                            o.no_shrink.insert(ch.id.clone());

                            if c.height > 10.5 {
                                let ts = ch.xf.size.unwrap_or([296.0, 26.0]);
                                o.size.insert(ch.id.clone(), [ts[0], c.height]);

                                o.shift.insert(ch.id.clone(), (0.0, c.height / 2.0 - ts[1] / 2.0));
                                o.text_top.insert(ch.id.clone());
                            }
                        }
                    }
                    if hovered {
                        if c.pickable {
                            o.solid.insert(slot.id.clone());
                            o.color
                                .insert(slot.id.clone(), [250.0 / 255.0, 1.0, 141.0 / 255.0, 1.0]);
                        } else if c.clickable {
                            if let Some(alert) = slot.children.iter().find(|ch| ch.name == "Alert") {
                                o.on.insert(alert.id.clone());
                            }
                        }
                    }

                    if c.clickable && top <= 0.01 && top - c.height >= -view_h - 0.01 {
                        o.hit.insert(slot.id.clone(), format!("comment:{}", c.id));
                    }
                    top -= c.height;
                }
                None => {
                    o.off.insert(slot.id.clone());
                }
            }
        }
    }
    let _ = v.progress;
}

pub const STREAM_COMMENT_VIEW_H: f32 = 440.0;

pub fn stream_content_height(comments: &[StreamComment]) -> f32 {
    comments.iter().map(|c| c.height).sum()
}

pub fn stream_scroll_limit(comments: &[StreamComment]) -> f32 {
    (stream_content_height(comments) - STREAM_COMMENT_VIEW_H).max(0.0)
}
