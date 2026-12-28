use super::*;

#[derive(Default)]
pub struct ManualEditor {
    fraction: f32,
    reveal: Option<usize>,
}

impl ManualEditor {
    pub fn reveal(&mut self, row: usize) {
        self.reveal = Some(row);
    }

    pub fn bottom(&mut self) {
        self.fraction = 1.0;
        self.reveal = None;
    }

    pub fn layout(
        &mut self,
        v: &ManualView,
        items: &mut Vec<Item>,
        hits: &mut Vec<ActionHit>,
        delta: impl FnOnce(Rect) -> f32,
        measure: fn(&str, f32) -> f32,
    ) {
        let Some(area) = hits.iter().find(|h| h.action == "mh:scroll").map(|h| h.rect) else {
            return;
        };
        let row_item = |i: &Item| {
            ["manual/field/", "manual/keybtn/", "manual/text/"]
                .iter()
                .any(|p| i.path.starts_with(p))
        };
        let at = items.iter().position(row_item).unwrap_or(items.len());
        items.retain(|i| !row_item(i));
        let hit_at = hits.iter().position(|h| h.action == "mh:scroll").unwrap() + 1;
        hits.retain(|h| !h.action.starts_with("mh:sel:") && !h.action.starts_with("mh:cat:"));
        let mut rows = Vec::new();
        let mut targets = Vec::new();
        self.draw(v, area, delta(area), measure, &mut rows, &mut targets);
        items.splice(at..at, rows);
        hits.splice(hit_at..hit_at, targets);
    }

    pub(super) fn draw(
        &mut self,
        v: &ManualView,
        area: Rect,
        delta: f32,
        measure: fn(&str, f32) -> f32,
        out: &mut Vec<Item>,
        hits: &mut Vec<ActionHit>,
    ) {
        let width = 400.0;
        let x = area.x + 4.0;
        let text_area = visible_overlap(
            Rect {
                x: x + 35.0,
                w: width - 35.0,
                ..area
            },
            area,
        );
        if text_area.w > 0.0 && text_area.h > 0.0 {
            out.push(Item {
                path: "manual/text/rectclip".into(),
                rect: text_area,
                alpha: 0.0,
                kind: Kind::Image {
                    sprite: None,
                    color: [0.0; 4],
                    sliced: false,
                },
            });
        }
        let mut height = 0.0;
        let mut rows = Vec::new();
        for (text, _) in &v.fields {
            let lines = wrap_measure(text, width - 35.0, 20.0, &measure);
            let h = if text.is_empty() {
                30.0
            } else {
                lines.len() as f32 * 20.0 + 15.0
            };
            rows.push((height, h, lines));
            height += h;
        }
        let limit = (height - area.h).max(0.0);
        let mut offset = self.fraction * limit;
        if let Some((top, h, _)) = self.reveal.take().and_then(|i| rows.get(i)) {
            offset = offset.min(*top).max(top + h - area.h);
        }
        offset = (offset - delta).clamp(0.0, limit);
        if limit > 0.0 {
            self.fraction = offset / limit;
        }
        let highlight = [1.0, 0.8652584, 0.6556604, 1.0];
        let placeholder = sys_text("live_gen_text_limt").unwrap_or_default();
        for (i, (top, h, mut lines)) in rows.into_iter().enumerate() {
            let row = Rect {
                x,
                y: area.y + area.h - (top + h - offset),
                w: width,
                h,
            };
            let visible = visible_overlap(row, area);
            if visible.h <= 0.0 || visible.w <= 0.0 {
                continue;
            }
            let (text, anim) = &v.fields[i];
            let selected = i == v.selected;
            let bg = if selected { highlight } else { [1.0; 4] };
            out.push(Item {
                path: format!("manual/field/{i}"),
                rect: visible,
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: Some(solid("__solid")),
                    color: bg,
                    sliced: false,
                },
            });
            hits.push(ActionHit {
                action: format!("mh:sel:{i}"),
                rect: visible,
            });
            let cx = row.x + 16.0;
            let cy = row.y + h / 2.0;
            let btn = visible_overlap(
                Rect {
                    x: cx - 12.5,
                    y: cy - 12.5,
                    w: 25.0,
                    h: 25.0,
                },
                area,
            );
            if btn.w > 0.0 && btn.h > 0.0 {
                let color = if anim.is_empty() {
                    [0.17254902, 0.39607844, 0.6862745, 1.0]
                } else {
                    highlight
                };
                out.push(Item {
                    path: format!("manual/keybtn/{i}"),
                    rect: btn,
                    alpha: 1.0,
                    kind: Kind::Image {
                        sprite: Some(solid("__solid")),
                        color,
                        sliced: false,
                    },
                });
            }
            let target = visible_overlap(
                Rect {
                    x: cx - 24.47,
                    y: cy - 15.0,
                    w: 48.94,
                    h: 30.0,
                },
                area,
            );
            if target.w > 0.0 && target.h > 0.0 {
                hits.push(ActionHit {
                    action: format!("mh:cat:{i}"),
                    rect: target,
                });
            }
            if text_area.w <= 0.0 {
                continue;
            }
            let hint = text.is_empty() && (!selected || v.pane != ManualPane::Choten);
            if hint {
                lines[0].clone_from(&placeholder);
            }
            if selected && v.pane == ManualPane::Choten {
                lines.last_mut().unwrap().push('_');
            }
            let size = if hint { 25.5 } else { 20.0 };
            let color = [0.19607843, 0.19607843, 0.19607843, if hint { 0.5 } else { 1.0 }];
            let first = cy + (lines.len() - 1) as f32 * 10.0;
            for (j, text) in lines.into_iter().enumerate() {
                let y = first - j as f32 * 20.0 - size / 2.0;
                if y < area.y || y + size > area.y + area.h {
                    continue;
                }
                let rect = Rect {
                    y,
                    h: size,
                    ..text_area
                };
                let path = if j == 0 {
                    format!("manual/text/{i}")
                } else {
                    format!("manual/text/{i}/{j}")
                };
                let align = if hint { 3 } else { TEXT_OVERFLOW };
                out.push(Item {
                    path,
                    rect,
                    alpha: 1.0,
                    kind: Kind::Text {
                        text,
                        size,
                        color,
                        align,
                    },
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(editor: &mut ManualEditor, view: &ManualView, h: f32, delta: f32) -> (Vec<Item>, Vec<ActionHit>) {
        let area = Rect {
            x: 10.0,
            y: 20.0,
            w: 432.0,
            h,
        };
        let mut items = vec![];
        let mut hits = vec![];
        manual_lines(view, area, &mut items, &mut hits);
        editor.layout(view, &mut items, &mut hits, |_| delta, crate::ui::text_width);
        for rect in items.iter().map(|i| i.rect).chain(hits.iter().map(|h| h.rect)) {
            assert!(rect.y >= area.y && rect.y + rect.h <= area.y + h);
        }
        (items, hits)
    }

    #[test]
    fn manual_wrapped_height_tracks_text_without_counting_caret() {
        let mut v = ManualView {
            fields: vec![("界".repeat(18), String::new()), Default::default()],
            ..Default::default()
        };
        for (count, h) in [(18, 35.0), (19, 55.0), (0, 30.0)] {
            v.fields[0].0 = "界".repeat(count);
            let (items, hits) = layout(&mut ManualEditor::default(), &v, 100.0, 0.0);
            let row = hits.iter().find(|h| h.action == "mh:sel:0").unwrap().rect;
            let next = hits.iter().find(|h| h.action == "mh:sel:1").unwrap().rect;
            assert_eq!((row.h, next.y + next.h), (h, row.y));
            assert_eq!(items.iter().any(|i| i.path == "manual/text/0/1"), count == 19);
        }
    }

    #[test]
    fn manual_scroll_preserves_fraction_and_clips_tall_input() {
        let mut editor = ManualEditor::default();
        let mut v = ManualView {
            fields: vec![Default::default(); 4],
            ..Default::default()
        };
        layout(&mut editor, &v, 80.0, -20.0);
        assert_eq!(editor.fraction, 0.5);
        v.fields[1].0 = "界".repeat(180);
        let (_, hits) = layout(&mut editor, &v, 80.0, 0.0);
        assert_eq!(editor.fraction, 0.5);
        assert_eq!(hits.iter().find(|h| h.action == "mh:sel:1").unwrap().rect.h, 80.0);
        assert!(!hits.iter().any(|h| h.action == "mh:sel:0"));
        editor.bottom();
        let (_, hits) = layout(&mut editor, &v, 80.0, 0.0);
        assert_eq!(hits.iter().find(|h| h.action == "mh:sel:3").unwrap().rect.y, 20.0);
        editor.reveal(0);
        layout(&mut editor, &v, 80.0, 0.0);
        assert_eq!(editor.fraction, 0.0);
    }
}
