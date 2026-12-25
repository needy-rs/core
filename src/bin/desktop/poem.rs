use super::get_time;
use super::{render::draw_items, textures::TexCache};
use macroquad::prelude::*;
use needy::scene::{self, Kind, Rect as SRect, CANVAS_H, CANVAS_W};
use needy::stream::Lang;

pub(super) struct PoemShow {
    pub(super) text: String,
    pub(super) t0: f64,

    pub(super) clean_t0: Option<f64>,

    pub(super) last_chars: usize,

    pub(super) blocking: bool,
}

impl PoemShow {
    pub(super) fn new(text: String, now: f64, blocking: bool) -> Self {
        PoemShow {
            text,
            t0: now,
            clean_t0: None,
            last_chars: 0,
            blocking,
        }
    }
}

pub(super) fn start_day_four_poems(
    queue: &mut std::collections::VecDeque<String>,
    lang: Lang,
    now: f64,
) -> PoemShow {
    let [first, second] = needy::poem::DAY_FOUR;
    queue.clear();
    queue.push_back(second.into());
    localized_poem(first, lang, now)
}

fn localized_poem(id: &str, lang: Lang, now: f64) -> PoemShow {
    let text = needy::poem::text(needy::master::system_text_cached(), id, lang);
    PoemShow::new(text, now, false)
}

pub(super) fn skip_poem_on_click(show: &mut Option<PoemShow>, now: f64, pb_wait: &mut f64) -> bool {
    let Some(p) = show else { return false };
    if !poem_finish(p, now) {
        return false;
    }
    if p.blocking {
        *pb_wait = 0.0;
    }
    true
}

pub(super) fn poem_finish(p: &mut PoemShow, now: f64) -> bool {
    let duration = needy::poem::duration(&p.text);
    if p.clean_t0.is_some() || (now - p.t0) as f32 >= duration {
        return false;
    }
    p.t0 = now - f64::from(duration);
    true
}

fn advance_poem(
    poem_show: &mut Option<PoemShow>,
    poem_queue: &mut std::collections::VecDeque<String>,
    poem_morning_pending: &mut bool,
    fx_queue: &mut Vec<(u64, needy::actionfx::Fx)>,
    event_hold_until: &mut u64,
    want_se: &mut Vec<String>,
    now_ms: u64,
    now: f64,
    current_lang: impl FnOnce() -> Lang,
) {
    if let Some(mut p) = poem_show.take() {
        if p.clean_t0.is_none() {
            let f = needy::poem::frame(&p.text, (now - p.t0) as f32);
            if !f.done {
                if f.visible_chars > p.last_chars
                    && needy::poem::typing_sound(&p.text, f.visible_chars)
                {
                    want_se.push("SE_per".into());
                }
                p.last_chars = f.visible_chars;
            }
            if f.done && !p.blocking {
                p.clean_t0 = Some(now);
                if let Some(next) = poem_queue.pop_front() {
                    *poem_show = Some(localized_poem(&next, current_lang(), now));
                } else if *poem_morning_pending {
                    *poem_morning_pending = false;
                    for (delay, fx) in
                        needy::actionfx::shader_ops("Scenario_horror_day4_Afterhaisin")
                    {
                        fx_queue.push((now_ms + u64::from(delay), fx));
                    }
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
    }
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
    let now = get_time();
    advance_poem(
        poem_show,
        poem_queue,
        poem_morning_pending,
        fx_queue,
        event_hold_until,
        want_se,
        now_ms,
        now,
        needy::settings::current_lang,
    );
    let mut poem_noise = 0.0f32;
    if let Some(p) = poem_show.as_ref() {
        let (alpha, chars, noise) = match p.clean_t0 {
            Some(c0) => {
                let c = needy::poem::clean_frame((now - c0) as f32);
                (c.canvas, needy::poem::units(&p.text), c.noise)
            }
            None => {
                let f = needy::poem::frame(&p.text, (now - p.t0) as f32);
                (f.canvas, f.visible_chars, f.noise)
            }
        };
        poem_noise = noise;
        if alpha > 0.001 {
            let c = needy::poem::COVER_COLOR;
            draw_rectangle(
                super::cover_left(),
                0.0,
                screen_width(),
                screen_height(),
                Color::new(c[0], c[1], c[2], alpha),
            );
            let shown = needy::poem::reveal(&p.text, chars);
            let m = needy::poem::TEXT_MARGIN;
            let items = [scene::Item {
                path: "poem/text".into(),
                rect: SRect {
                    x: m,
                    y: m,
                    w: CANVAS_W - 2.0 * m,
                    h: CANVAS_H - 2.0 * m,
                },
                alpha,

                kind: Kind::Text {
                    text: shown,
                    size: needy::poem::TEXT_SIZE,
                    color: [1.0; 4],
                    align: 3 | 16 | scene::TEXT_NO_SHRINK,
                },
            }];
            draw_items(&items, tex, k);
        }
    }
    poem_noise
}

#[cfg(test)]
mod tests {
    use super::*;
    use needy::actionfx::Fx;

    #[test]
    fn day_four_selects_language_at_each_start_and_releases_cleanup_clicks() {
        let mut queue = std::collections::VecDeque::from(["stale".into()]);
        let mut show = Some(start_day_four_poems(&mut queue, Lang::En, 1.0));
        let first = show.as_ref().unwrap();
        let table = needy::master::system_text_cached();
        assert_eq!(
            first.text,
            needy::poem::text(table, needy::poem::DAY_FOUR[0], Lang::En)
        );
        assert_eq!(queue, [needy::poem::DAY_FOUR[1]]);
        let end = first.t0 + f64::from(needy::poem::duration(&first.text));
        let mut pending = true;
        let mut fx = Vec::new();
        let mut hold = u64::MAX;
        let mut sounds = Vec::new();
        let mut wait = 99.0;
        let mut tick = |show: &mut Option<PoemShow>, now: f64| {
            advance_poem(
                show,
                &mut queue,
                &mut pending,
                &mut fx,
                &mut hold,
                &mut sounds,
                (now * 1000.0) as u64,
                now,
                || {
                    assert_eq!(now, end);
                    Lang::Ru
                },
            );
        };
        tick(&mut show, end - 0.001);
        assert!(!skip_poem_on_click(&mut show, end, &mut wait));
        tick(&mut show, end);
        let second = show.as_ref().unwrap();
        assert_eq!(second.t0, end);
        assert_eq!(second.text, "ПОМОГИТЕ");
        assert!(skip_poem_on_click(&mut show, end + 0.1, &mut wait));
        assert!(!skip_poem_on_click(&mut show, end + 0.1, &mut wait));
        tick(&mut show, end + 0.1);
        assert_eq!(show.as_ref().unwrap().clean_t0, Some(end + 0.1));
        assert!(!skip_poem_on_click(&mut show, end + 0.2, &mut wait));
        assert_eq!(wait, 99.0);
        assert!(!pending);
        assert_eq!(fx.len(), 2);
    }

    #[test]
    fn poem_click_releases_only_the_active_blocking_wait() {
        let mut wait = 7.0;
        let mut show = None;
        assert!(!skip_poem_on_click(&mut show, 1.0, &mut wait));
        let mut p = PoemShow::new("a".into(), 1.0, true);
        p.clean_t0 = Some(1.1);
        show = Some(p);
        assert!(!skip_poem_on_click(&mut show, 1.2, &mut wait));
        assert_eq!(wait, 7.0);
        show = Some(PoemShow::new("a".into(), 1.3, true));
        assert!(skip_poem_on_click(&mut show, 1.4, &mut wait));
        assert_eq!(wait, 0.0);
    }

    #[test]
    fn poem_skip_only_finishes_active_playback_once() {
        let mut p = PoemShow::new("a".into(), 10.0, true);
        assert!(poem_finish(&mut p, 10.1));
        let origin = p.t0;
        assert!(!poem_finish(&mut p, 10.2));
        assert_eq!(p.t0, origin);
        let mut p = PoemShow::new("a".into(), 10.0, true);
        assert!(!poem_finish(&mut p, 14.0));
    }

    #[test]
    fn poem_queue_resets_typing_and_clears_shader_before_morning_once() {
        let mut show = Some(PoemShow::new("a\nb".into(), 0.0, false));
        let mut queue = std::collections::VecDeque::from([needy::poem::DAY_FOUR[1].into()]);
        let mut pending = true;
        let mut fx = Vec::new();
        let mut hold = u64::MAX;
        let mut sounds = Vec::new();
        let mut tick = |show: &mut Option<PoemShow>, ms: u64| {
            advance_poem(
                show,
                &mut queue,
                &mut pending,
                &mut fx,
                &mut hold,
                &mut sounds,
                ms,
                ms as f64 / 1000.0,
                || Lang::Ru,
            );
        };
        tick(&mut show, 500);
        tick(&mut show, 510);
        tick(&mut show, 600);
        assert_eq!(show.as_ref().unwrap().last_chars, 2);
        assert!(poem_finish(show.as_mut().unwrap(), 0.7));
        tick(&mut show, 700);
        let second = show.as_ref().unwrap();
        assert_eq!(second.text, "ПОМОГИТЕ");
        assert_eq!(second.last_chars, 0);
        assert_eq!(second.clean_t0, None);
        tick(&mut show, 1200);
        tick(&mut show, 4059);
        assert_eq!(show.as_ref().unwrap().clean_t0, None);
        tick(&mut show, 4061);
        assert_eq!(show.as_ref().unwrap().clean_t0, Some(4.061));
        tick(&mut show, 5560);
        assert!(show.is_none());
        assert_eq!(sounds, ["SE_per", "SE_per", "SE_per"]);
        assert!(!pending);
        assert_eq!(hold, 4061);
        assert!(
            matches!(fx.as_slice(), [(4061, Fx::Shader { op, weight: 0.0, .. }), (4061, Fx::Morning)] if op == "weight")
        );
    }
}
