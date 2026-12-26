use super::{wrap_measure, HoverTip, Item, Kind, Rect, SpriteRef, CANVAS_W, TEXT_NO_SHRINK};

const CAMERA_HALF_HEIGHT: f32 = 5.0;
const HORIZONTAL_BORDER: f32 = 9.0;
const TOP_BORDER: f32 = 5.0;
const TUTORIAL_BASE: (f32, f32) = (2.0, 90.0);

pub const TIP_FONT: f32 = 20.0;

pub const TIP_LINE: f32 = 1.25;

const TIP_ICON_W: f32 = 28.0;
const TIP_ICON_H: f32 = 29.0;
const TIP_HEADER_PAD: f32 = 12.0;
const TIP_HEADER_GAP: f32 = 18.0;

const TIP_PAD: [f32; 4] = [15.0, 10.0, 30.0, 35.0];
const TIP_PAD_TUT: [f32; 4] = [30.0, 15.0, 20.0, 35.0];
const TIP_GAP: f32 = 4.0;

const TIP_COLOR: [f32; 4] = [0.078_431_375, 0.011_764_706, 0.650_980_4, 1.0];

pub const TIP_BALLOON: &str = "tooltip_balloon.png";

pub const TIP_BALLOON_L: &str = "tooltip_balloon_l.png";

const TIP_PIEN: &str = "pien_tutorial.png";

const TIP_MIN_W: f32 = 51.0;
const TIP_MIN_H: f32 = 36.0;

fn tip_item(path: &str, rect: Rect, kind: Kind) -> Item {
    Item {
        path: path.to_string(),
        rect,
        alpha: 1.0,
        kind,
    }
}

fn tip_image(path: &str, rect: Rect, png: &str, border: [f32; 4], sliced: bool) -> Item {
    tip_item(
        path,
        rect,
        Kind::Image {
            sprite: Some(SpriteRef {
                png: png.to_string(),
                rect: None,
                border,
                pivot: [0.5, 0.5],
                ppu: 1.0,
            }),
            color: [1.0; 4],
            sliced,
        },
    )
}

pub fn tooltip_layout(
    tip: &HoverTip,
    cursor: (f32, f32),
    screen: Rect,
    measure: &dyn Fn(&str, f32) -> f32,
) -> Vec<Item> {
    tooltip_layout_with_font(tip, cursor, screen, measure, false)
}

pub fn tooltip_layout_with_font(
    tip: &HoverTip,
    cursor: (f32, f32),
    screen: Rect,
    measure: &dyn Fn(&str, f32) -> f32,
    dinkie: bool,
) -> Vec<Item> {
    let (padl, padt, padr, padb) = if tip.tutorial {
        (
            TIP_PAD_TUT[0],
            TIP_PAD_TUT[1],
            TIP_PAD_TUT[2],
            TIP_PAD_TUT[3],
        )
    } else {
        (TIP_PAD[0], TIP_PAD[1], TIP_PAD[2], TIP_PAD[3])
    };

    let cap = if dinkie { screen.w } else if tip.tutorial { 500.0_f32 } else { 400.0_f32 };
    let max_body = cap.min(screen.w - padl - padr);

    let body = tip.body.replace("\\n", "\n");
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    if lines.is_empty() {
        lines.push(String::new());
    }
    let widest = lines
        .iter()
        .map(|l| measure(l, TIP_FONT))
        .fold(0.0_f32, f32::max);
    if widest > max_body {
        let wrapped = wrap_measure(&body, max_body.max(160.0), TIP_FONT, measure);
        if !wrapped.is_empty() {
            lines = wrapped;
        }
    }
    let body_w = lines
        .iter()
        .map(|l| measure(l, TIP_FONT))
        .fold(0.0_f32, f32::max);

    let header_w = if tip.icon.is_some() {
        TIP_HEADER_PAD + TIP_ICON_W + TIP_HEADER_GAP + measure(&tip.speaker, TIP_FONT)
    } else {
        0.0
    };
    let content_w = body_w.max(header_w).max(1.0);
    let lh = if dinkie { if tip.tutorial { 24.0 } else { 20.0 } } else { TIP_FONT * TIP_LINE };
    let header_h = if tip.icon.is_some() {
        TIP_ICON_H + TIP_GAP
    } else {
        0.0
    };
    let bw = (content_w + padl + padr).max(TIP_MIN_W);
    let body_h = lines.len() as f32 * lh - if dinkie && tip.tutorial { 4.0 } else { 0.0 };
    let bh = (padt + padb + header_h + body_h).max(TIP_MIN_H);
    let pixels_per_unit = screen.h / (2.0 * CAMERA_HALF_HEIGHT);
    let extension = (screen.w - CANVAS_W).max(0.0) / 2.0;
    let half_span = HORIZONTAL_BORDER * pixels_per_unit + extension;
    let center_x = screen.x + screen.w / 2.0;
    let top_edge = screen.y + screen.h / 2.0 + TOP_BORDER * pixels_per_unit;
    let (bx, by) = if tip.tutorial {
        let left = cursor.0 + TUTORIAL_BASE.0 - bw;
        (
            left.max(center_x - half_span),
            (cursor.1 + TUTORIAL_BASE.1).min(top_edge - bh),
        )
    } else {
        (
            cursor.0.min(center_x + half_span - bw),
            cursor.1.min(top_edge - bh),
        )
    };
    let mut out = vec![if !tip.tutorial {
        tip_image(
            "/Tooltip2D/Baloon",
            Rect {
                x: bx,
                y: by,
                w: bw,
                h: bh,
            },
            TIP_BALLOON_L,
            [42.0, 28.0, 9.0, 8.0],
            true,
        )
    } else {
        tip_image(
            "/Tooltip2D/Baloon",
            Rect {
                x: bx,
                y: by,
                w: bw,
                h: bh,
            },
            TIP_BALLOON,
            [9.0, 28.0, 42.0, 8.0],
            true,
        )
    }];
    let left = bx + padl;
    let top = by + bh - padt;
    if let Some(icon) = tip.icon {
        out.push(tip_image(
            "/Tooltip2D/Header/Icon",
            Rect {
                x: left + TIP_HEADER_PAD,
                y: top - TIP_ICON_H,
                w: TIP_ICON_W,
                h: TIP_ICON_H,
            },
            icon,
            [0.0; 4],
            false,
        ));
        out.push(tip_item(
            "/Tooltip2D/Header/Name",
            Rect {
                x: left + TIP_HEADER_PAD + TIP_ICON_W + TIP_HEADER_GAP,
                y: top - TIP_ICON_H,
                w: content_w - TIP_HEADER_PAD - TIP_ICON_W - TIP_HEADER_GAP,
                h: TIP_ICON_H,
            },
            Kind::Text {
                text: tip.speaker.clone(),
                size: TIP_FONT,
                color: TIP_COLOR,
                align: 3 | TEXT_NO_SHRINK,
            },
        ));
    }
    out.push(tip_item(
        "/Tooltip2D/Body",
        Rect {
            x: left,
            y: top - header_h - body_h,
            w: content_w,
            h: body_h,
        },
        Kind::Text {
            text: lines.join("\n"),
            size: TIP_FONT,
            color: TIP_COLOR,
            align: TEXT_NO_SHRINK,
        },
    ));
    if tip.tutorial {
        let root = (bx + bw - TUTORIAL_BASE.0, by - TUTORIAL_BASE.1);
        out.push(tip_image(
            "/PienTorial2D/Pien",
            Rect {
                x: root.0 + 40.0 - 56.0,
                y: root.1 + 50.0 - 55.0,
                w: 112.0,
                h: 110.0,
            },
            TIP_PIEN,
            [0.0; 4],
            false,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };

    fn layout(tutorial: bool, cursor: (f32, f32), screen: Rect) -> Vec<Item> {
        let tip = HoverTip {
            rect: screen,
            speaker: "A".into(),
            body: "0123456789".into(),
            icon: (!tutorial).then_some(super::super::TIP_ICON_AME),
            tutorial,
        };
        tooltip_layout(&tip, cursor, screen, &|s, _| s.len() as f32 * 10.0)
    }

    fn check_balloon(item: &Item, png: &str, border: [f32; 4]) {
        let Kind::Image {
            sprite: Some(sprite),
            sliced: true,
            ..
        } = &item.kind
        else {
            panic!("expected a sliced balloon");
        };
        assert_eq!(sprite.png, png);
        assert_eq!(sprite.border, border);
    }

    #[test]
    fn dinkie_tutorial_keeps_the_three_authored_follower_lines() {
        let tip = HoverTip {
            rect: SCREEN,
            speaker: String::new(),
            body: "a\r\nb\r\nc".into(),
            icon: None,
            tutorial: true,
        };
        let items = tooltip_layout_with_font(&tip, (960.0, 564.0), SCREEN, &|_, _| 670.0, true);
        let bubble = items[0].rect;
        assert_eq!((bubble.x, bubble.y, bubble.w, bubble.h), (242.0, 654.0, 720.0, 118.0));
        assert!(matches!(&items[1].kind, Kind::Text { text, .. } if text == "a\nb\nc"));
    }

    #[test]
    fn hover_slides_at_camera_borders_without_changing_flip() {
        for (cursor, expected) in [
            ((0.0, 0.0), (0.0, 0.0)),
            ((1786.0, 976.0), (1786.0, 976.0)),
            ((1787.0, 977.0), (1787.0, 977.0)),
            ((1788.0, 978.0), (1787.0, 977.0)),
            ((1920.0, 1080.0), (1787.0, 977.0)),
        ] {
            let items = layout(false, cursor, SCREEN);
            let b = items[0].rect;
            assert_eq!((b.w, b.h), (145.0, 103.0));
            assert_eq!((b.x, b.y), expected);
            check_balloon(&items[0], TIP_BALLOON_L, [42.0, 28.0, 9.0, 8.0]);
        }
    }

    #[test]
    fn tutorial_base_and_pien_share_left_and_top_corrections() {
        for (cursor, expected) in [
            ((1920.0, 0.0), (1772.0, 90.0)),
            ((137.0, 914.0), (-11.0, 1004.0)),
            ((136.0, 915.0), (-12.0, 1005.0)),
            ((0.0, 1080.0), (-12.0, 1005.0)),
        ] {
            let items = layout(true, cursor, SCREEN);
            let b = items[0].rect;
            assert_eq!((b.x, b.y), expected);
            assert_eq!((b.w, b.h), (150.0, 75.0));
            let pien = items[2].rect;
            assert_eq!((pien.x, pien.y), (b.x + b.w - 18.0, b.y - 95.0));
            assert_eq!((pien.w, pien.h), (112.0, 110.0));
            check_balloon(&items[0], TIP_BALLOON, [9.0, 28.0, 42.0, 8.0]);
        }
    }

    #[test]
    fn localized_hints_and_day_two_tutorial_fit_at_top_corners() {
        use crate::stream::{body, Lang};
        use crate::ui::text_width;

        let compact = |s: &str| s.split_whitespace().collect::<String>();
        for lang in [
            Lang::Jp,
            Lang::En,
            Lang::Cn,
            Lang::Ko,
            Lang::Tw,
            Lang::Vn,
            Lang::Fr,
            Lang::It,
            Lang::Ge,
            Lang::Sp,
            Lang::Ru,
        ] {
            for (id, tutorial, x, cap) in [
                ("ToolTip_Update", false, 1920.0, 400.0),
                ("tooltip_day2", true, 0.0, 500.0),
            ] {
                let row = super::super::tooltip_table().find(id).unwrap();
                let tip = HoverTip {
                    rect: SCREEN,
                    speaker: super::super::sys_text_lang("Tooltip_Os", lang).unwrap(),
                    body: body(row, lang).into(),
                    icon: (!tutorial).then_some(super::super::TIP_ICON_OS),
                    tutorial,
                };
                let items = tooltip_layout(&tip, (x, 1080.0), SCREEN, &text_width);
                let balloon = items[0].rect;
                let edge = if tutorial { -12.0 } else { 1932.0 - balloon.w };
                assert_eq!(balloon.x, edge, "{lang:?} {id}");
                assert_eq!(balloon.y + balloon.h, 1080.0, "{lang:?} {id}");
                assert!(balloon.y >= 0.0, "{lang:?} {id}");
                let item = items.iter().find(|i| i.path == "/Tooltip2D/Body").unwrap();
                let Kind::Text { text, size, .. } = &item.kind else {
                    panic!("expected tooltip text");
                };
                assert!(!text.is_empty(), "{lang:?} {id}");
                assert_eq!(
                    compact(text),
                    compact(&tip.body.replace("\\n", "\n")),
                    "{lang:?} {id}"
                );
                assert!(item.rect.w <= cap + 0.01, "{lang:?} {id}");
                assert!(
                    item.rect.x >= 0.0 && item.rect.x + item.rect.w <= SCREEN.w,
                    "{lang:?} {id}"
                );
                assert!(
                    item.rect.y >= balloon.y && item.rect.y + item.rect.h <= SCREEN.h,
                    "{lang:?} {id}"
                );
                for line in text.lines() {
                    assert!(
                        text_width(line, *size) <= item.rect.w + 0.01,
                        "{lang:?} {id}"
                    );
                }
            }
        }
    }

    #[test]
    fn adaptive_camera_extends_both_horizontal_borders() {
        let screen = Rect {
            x: -300.0,
            w: 2520.0,
            ..SCREEN
        };
        let hover = layout(false, (2210.0, 500.0), screen)[0].rect;
        let tutorial = layout(true, (-290.0, 500.0), screen)[0].rect;
        assert_eq!(hover.x + hover.w, 2232.0);
        assert_eq!(tutorial.x, -312.0);
    }
}
