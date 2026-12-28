use super::*;

#[derive(Clone, Copy, Debug)]
pub struct LoadRow {
    pub area: Rect,
    pub limit: f32,
}

struct DayLayout {
    path: String,
    area: Rect,
    clip: Rect,
    sx: f32,
    sy: f32,
}

impl DayLayout {
    fn draw(&self, slot: usize, days: &[u32], offset: f32, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
        let w = 200.0 * self.sx;
        let top = self.area.y + self.area.h;
        for (k, d) in days.iter().enumerate() {
            let x = self.area.x + k as f32 * w - offset;
            if x >= self.clip.x + self.clip.w {
                break;
            }
            if x + w <= self.clip.x {
                continue;
            }
            let icon = Rect {
                x: x + 68.0 * self.sx,
                y: top - 64.0 * self.sy,
                w: 64.0 * self.sx,
                h: 64.0 * self.sy,
            };
            let rect = visible_overlap(icon, self.clip);
            if rect.w > 0.0 && rect.h > 0.0 {
                out.push(Item {
                    path: format!("{}/day{d}", self.path),
                    rect: icon,
                    alpha: 1.0,
                    kind: Kind::Image {
                        sprite: Some(solid("icon_desktop_text_0.png")),
                        color: [1.0; 4],
                        sliced: false,
                    },
                });
                hits.push(ActionHit {
                    action: format!("ld:load:{}:{d}", slot + 1),
                    rect,
                });
            }
            out.push(Item {
                path: format!("{}/label{d}", self.path),
                rect: Rect {
                    x,
                    y: top - 100.0 * self.sy,
                    w,
                    h: 27.0 * self.sy,
                },
                alpha: 1.0,
                kind: Kind::Text {
                    text: format!("Data{}_Day{d}", slot + 1),
                    size: 16.0 * self.sx.min(self.sy),
                    color: [0.302, 0.137, 0.812, 1.0],
                    align: 1,
                },
            });
        }
    }
}

pub(in crate::scene) fn load_day_items(
    slot: usize,
    days: &[u32],
    area: Rect,
    out: &mut Vec<Item>,
    hits: &mut Vec<ActionHit>,
) {
    let parent = out
        .iter()
        .rev()
        .find_map(|i| i.path.strip_suffix("/ActionButton"))
        .unwrap_or("");
    let path = format!("{parent}/Scroll View/Viewport/load");
    DayLayout {
        path,
        area,
        clip: area,
        sx: 1.0,
        sy: 1.0,
    }
    .draw(slot, days, 0.0, out, hits);
}

impl LoadView {
    pub fn apply_scroll(
        &self,
        offsets: &mut [f32; 3],
        items: &mut Vec<Item>,
        hits: &mut Vec<ActionHit>,
    ) -> [Option<LoadRow>; 3] {
        let window = items.iter().find(|i| i.path.ends_with("/winclip")).map(|i| i.rect);
        let mut rows = [None; 3];
        for (slot, offset) in offsets.iter_mut().enumerate() {
            let Some(view) = items.iter().filter(|i| i.path.ends_with("/Scroll View")).nth(slot) else {
                continue;
            };
            let area = view.rect;
            let clip = window.map_or(area, |r| visible_overlap(area, r));
            let path = format!("{}/Viewport/load", view.path);
            let days = &self.slots[slot].0;
            let Some(index) = items.iter().position(|i| i.path.starts_with(&path)) else {
                *offset = 0.0;
                continue;
            };
            let Some(label) = items[index..]
                .iter()
                .find(|i| i.path.starts_with(&path) && matches!(i.kind, Kind::Text { .. }))
            else {
                continue;
            };
            let limit = (days.len() as f32 * label.rect.w - area.w).max(0.0);
            *offset = offset.clamp(0.0, limit);
            let layout = DayLayout {
                path,
                area,
                clip,
                sx: label.rect.w / 200.0,
                sy: label.rect.h / 27.0,
            };
            items.retain(|i| !i.path.starts_with(&layout.path));
            let prefix = format!("ld:load:{}:", slot + 1);
            hits.retain(|h| !h.action.starts_with(&prefix));
            if clip.w <= 0.0 || clip.h <= 0.0 {
                continue;
            }
            rows[slot] = Some(LoadRow { area: clip, limit });
            let start = items.len();
            layout.draw(slot, days, *offset, items, hits);
            let count = items.len() - start;
            items[index..].rotate_right(count);
        }
        rows
    }
}
