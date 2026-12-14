use macroquad::prelude::*;
use super::get_time;
use needy::scene::{self, Kind, Rect as SRect, CANVAS_H, CANVAS_W};
use super::{render::draw_items, textures::TexCache};

pub(super) struct PoemShow {
    pub(super) text: String,
    pub(super) t0: f64,

    pub(super) clean_t0: Option<f64>,

    pub(super) last_chars: usize,

    pub(super) blocking: bool,
}

impl PoemShow {
    pub(super) fn new(text: String, now: f64, blocking: bool) -> Self {
        PoemShow { text, t0: now, clean_t0: None, last_chars: 0, blocking }
    }
}



pub(super) fn poem_finish(p: &mut PoemShow, now: f64) -> bool {
    if p.clean_t0.is_some() {
        return false;
    }
    p.t0 = now - needy::poem::duration(&p.text) as f64;
    true
}

pub(super) fn draw_poem(
    poem_show: &mut Option<PoemShow>,
    poem_queue: &mut std::collections::VecDeque<String>,
    poem_morning_pending: &mut bool,
    fx_queue: &mut Vec<(u64, needy::actionfx::Fx)>,
    event_hold_until: &mut u64,
    want_se: &mut Vec<String>,
    tex: &TexCache,
    now_ms: u64,
    k: f32,
) -> f32 {
    let mut poem_noise = 0.0f32;
    if let Some(mut p) = poem_show.take() {
        let now = get_time();
        if p.clean_t0.is_none() {
            let f = needy::poem::frame(&p.text, (now - p.t0) as f32);
            if f.typing {
                if f.chars > p.last_chars && needy::poem::typing_sound(&p.text, f.chars) {

                    want_se.push("SE_per".into());
                }
                if f.chars > p.last_chars { p.last_chars = f.chars; }
            }
            if f.done && !p.blocking {

                p.clean_t0 = Some(now);
                if let Some(next) = poem_queue.pop_front() {
                    *poem_show = Some(PoemShow::new(next, now, false));
                } else if *poem_morning_pending {

                    *poem_morning_pending = false;
                    fx_queue.push((now_ms, needy::actionfx::Fx::Morning));
                    *event_hold_until = now_ms;
                }
            }
            if poem_show.is_none() {

                *poem_show = Some(p);
            }
        } else {
            let c = needy::poem::clean_frame((now - p.clean_t0.unwrap_or(now)) as f32);
            if c.done {
                *poem_show = None;
            } else {
                *poem_show = Some(p);
            }
        }

        if let Some(p) = poem_show.as_ref() {
            let now = get_time();
            let (alpha, chars, noise) = match p.clean_t0 {
                Some(c0) => { let c = needy::poem::clean_frame((now - c0) as f32); (c.canvas, needy::poem::units(&p.text), c.noise) }
                None => { let f = needy::poem::frame(&p.text, (now - p.t0) as f32); (f.canvas, f.chars, f.noise) }
            };
            poem_noise = noise;
            if alpha > 0.001 {
                let c = needy::poem::COVER_COLOR;
                draw_rectangle(super::cover_left(), 0.0, screen_width(), screen_height(), Color::new(c[0], c[1], c[2], alpha));
                let shown = needy::poem::reveal(&p.text, chars);
                let m = needy::poem::TEXT_MARGIN;
                let items = [scene::Item {
                    path: "poem/text".into(),
                    rect: SRect { x: m, y: m, w: CANVAS_W - 2.0 * m, h: CANVAS_H - 2.0 * m },
                    alpha,

                    kind: Kind::Text { text: shown, size: needy::poem::TEXT_SIZE, color: [1.0; 4], align: 3 | 16 | scene::TEXT_NO_SHRINK },
                }];
                draw_items(&items, tex, k);
            }
        }
    }
    poem_noise
}
