use super::*;
pub(super) const POKE_CELL_W: f32 = 706.0;

pub(super) const POKE_TEXT_X: f32 = 63.0;

pub(super) const POKE_BODY_W: f32 = 624.0;
pub(super) const POKE_USER_SIZE: f32 = 20.0;
pub(super) const POKE_BODY_SIZE: f32 = 20.0;
pub(super) const POKE_LINE_H: f32 = 28.0;

pub(super) fn poke_body_height(lines: usize) -> f32 {
    if lines == 0 {
        0.0
    } else {
        POKE_BODY_SIZE + (lines - 1) as f32 * POKE_LINE_H
    }
}

pub(super) const POKE_REPLY_SIZE: f32 = 18.0;
pub(super) const POKE_REPLY_LINE_H: f32 = 22.5;

pub(super) const POKE_REPLY_BODY_COLOR: [f32; 4] = [0.078431375, 0.011764706, 0.6509804, 1.0];
pub(super) const POKE_REPLY_USER_COLOR: [f32; 4] = [0.068574235, 0.22741362, 0.6320754, 1.0];
pub(super) const POKE_IMAGE_H: f32 = 354.0;
pub(super) const POKE_IMAGE_W: f32 = 596.0;
pub const POKE_PAGE: usize = 50;
pub const POKE_PAGE_STEP: usize = 10;

pub const POKE_SCROLL_S: f32 = 0.3;

pub const POKE_CELL_FADE_S: f32 = 1.0;

pub const POKE_SPAWN_S: f32 = 1.1;

pub const POKE_REPLY_DELAY_S: f32 = 2.2;

pub const POKE_REPLY_RISE_S: f32 = 0.6;
pub const POKE_REPLY_FADE_S: f32 = 0.3;

pub const POKE_BUZZ_S: f32 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct CellAnim {
    pub age: f32,
    pub reply_ages: Vec<f32>,
}

impl Default for CellAnim {
    fn default() -> Self {
        Self {
            age: f32::INFINITY,
            reply_ages: Vec::new(),
        }
    }
}

impl CellAnim {
    pub fn at(age: f32, text_len: usize, replies: usize) -> Self {
        Self {
            age,
            reply_ages: poke_reply_ages(age, text_len, replies),
        }
    }
}

pub(super) fn out_quad(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

pub fn poke_cell_show(age: f32) -> (f32, f32) {
    (
        out_quad((age - POKE_SCROLL_S) / POKE_CELL_FADE_S),
        out_quad(age / POKE_SCROLL_S),
    )
}

pub fn poke_text_len(text: &str) -> usize {
    text.encode_utf16().count()
}

pub fn poke_cell_show_duration(text_len: usize) -> f32 {
    POKE_SCROLL_S + POKE_CELL_FADE_S + text_len as f32 * 0.01
}

pub fn poke_reply_ages(cell_age: f32, text_len: usize, replies: usize) -> Vec<f32> {
    let start = poke_cell_show_duration(text_len) + POKE_REPLY_DELAY_S;
    (0..replies)
        .map(|i| cell_age - start - i as f32 * (POKE_REPLY_RISE_S + POKE_REPLY_FADE_S))
        .collect()
}

pub fn poke_reply_alpha(age: f32) -> f32 {
    out_quad((age - POKE_REPLY_RISE_S) / POKE_REPLY_FADE_S)
}

pub fn poke_buzz_text(value: i32, age: f32, start: f32, omote: bool) -> String {
    if !omote || value <= 0 || age.is_infinite() {
        return giga_number(value);
    }
    let p = ((age - start) / POKE_BUZZ_S).clamp(0.0, 1.0);
    if p >= 1.0 {
        return giga_number(value);
    }
    let mut digits = ((value as f32 * out_quad(p)).round_ties_even() as i32).to_string();
    for pos in (1..digits.len()).rev().skip(2).step_by(3) {
        digits.insert(pos, ',');
    }
    digits
}

#[derive(Debug)]
pub struct PokeQueue<T> {
    pending: std::collections::VecDeque<T>,
    reading_at: f64,

    hold_until: f64,

    next_at: f64,
}

impl<T> Default for PokeQueue<T> {
    fn default() -> Self {
        Self {
            pending: Default::default(),
            reading_at: 0.0,
            hold_until: 0.0,
            next_at: 0.0,
        }
    }
}

impl<T: PartialEq> PokeQueue<T> {
    pub fn push(&mut self, item: T, now: f64) {
        if self.pending.is_empty() && self.hold_until <= now {
            self.next_at = self.next_at.max(now + f64::from(POKE_SPAWN_S));
        }
        self.pending.push_back(item);
    }

    pub fn contains(&self, item: &T) -> bool {
        self.pending.contains(item)
    }

    pub fn front(&self) -> Option<&T> {
        self.pending.front()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.reading_at = 0.0;
        self.hold_until = 0.0;
        self.next_at = 0.0;
    }

    pub fn resume(&mut self, now: f64) {
        if !self.pending.is_empty() {
            self.next_at = self.next_at.max(now + f64::from(POKE_SPAWN_S));
        }
    }

    pub fn skip_reading(&mut self, now: f64) -> f32 {
        if now < self.reading_at || now >= self.hold_until {
            return 0.0;
        }
        let skipped = (self.hold_until - now) as f32;
        self.hold_until = now;
        self.next_at = now + f64::from(POKE_SPAWN_S);
        skipped
    }

    pub fn tick(&mut self, now: f64, clicked: bool, show: f32) -> Option<T> {
        if self.pending.is_empty() || now < self.hold_until || (!clicked && now < self.next_at) {
            return None;
        }
        let item = self.pending.pop_front()?;
        self.reading_at = now + f64::from(show.min(POKE_SCROLL_S + POKE_CELL_FADE_S));
        self.hold_until = now + f64::from(show);
        self.next_at = self.hold_until + f64::from(POKE_SPAWN_S);
        Some(item)
    }

    pub fn loading(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn running(&self, now: f64) -> bool {
        self.loading() || now < self.hold_until
    }
}

type WrapKey = (String, u32, u32, usize);
thread_local! {
    static WRAPS: std::cell::RefCell<std::collections::HashMap<WrapKey, Vec<String>>> = Default::default();
}

pub fn clear_poke_wraps() {
    WRAPS.with(|m| m.borrow_mut().clear());
}

pub(super) fn poke_wrap(text: &str, width: f32, size: f32, measure: Option<fn(&str, f32) -> f32>) -> Vec<String> {
    let Some(measure) = measure else {
        return crate::ui::wrap_px(text, width, size);
    };
    let key = (text.to_owned(), width.to_bits(), size.to_bits(), measure as usize);
    if let Some(lines) = WRAPS.with(|m| m.borrow().get(&key).cloned()) {
        return lines;
    }
    let mut out = Vec::new();
    for para in text.lines() {
        let mut line = String::new();
        for segment in crate::emoji::segments(para, crate::emoji::map()) {
            let units: Vec<&str> = match segment {
                crate::emoji::Segment::Text(s) => s.char_indices().map(|(i, c)| &s[i..i + c.len_utf8()]).collect(),
                crate::emoji::Segment::Emoji { text, .. } => vec![text],
            };
            for unit in units {
                if line.is_empty() && unit == " " {
                    continue;
                }
                let mut candidate = line.clone();
                candidate.push_str(unit);
                if !line.is_empty() && measure(&candidate, size) > width {
                    if let Some(i) = line.rfind(' ') {
                        let rest = line.split_off(i + 1);
                        out.push(line.trim_end().to_string());
                        line = rest;
                        if !line.is_empty() && measure(&format!("{line}{unit}"), size) > width {
                            out.push(std::mem::take(&mut line));
                        }
                    } else {
                        out.push(std::mem::take(&mut line));
                    }
                    if line.is_empty() && unit == " " {
                        continue;
                    }
                }
                line.push_str(unit);
            }
        }
        out.push(line);
    }
    WRAPS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= 512 {
            m.clear();
        }
        m.insert(key, out.clone());
    });
    out
}

pub(super) fn poke_reply_height(reply: &str, user: &str, width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let lines = poke_wrap(reply, width, POKE_REPLY_SIZE, measure).len().max(1);
    let body = lines as f32 * POKE_REPLY_LINE_H + 6.0;
    let user_h = if user.is_empty() || user == "N/A" {
        0.0
    } else {
        24.0 + 6.0
    };
    (user_h + body).max(51.0)
}

pub(super) fn reply_height(
    reply: &crate::poketter::ReplyView,
    width: f32,
    measure: Option<fn(&str, f32) -> f32>,
) -> f32 {
    let text = poke_reply_height(&reply.text, &reply.user, width, measure);
    if reply.image.is_empty() {
        text
    } else {
        text + reply_picture::size(&reply.image, width).1 + 6.0
    }
}

pub fn poke_cell_height(t: &PokeTweet) -> f32 {
    poke_cell_height_measured(t, POKE_CELL_W + 40.0, None)
}

pub(super) fn poke_widths(clip_width: f32) -> (f32, f32, f32) {
    let cell = POKE_CELL_W.min((clip_width - 40.0).max(1.0));
    let body = POKE_BODY_W.min((cell - POKE_TEXT_X).max(1.0));
    let reply = poke_reply_width(cell - 28.0);
    (cell, body, reply)
}

pub(super) fn poke_reply_width(width: f32) -> f32 {
    (width - 95.7).clamp(1.0, 566.0)
}

pub fn poke_cell_height_measured(t: &PokeTweet, clip_width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let (cell_w, body_w, reply_w) = poke_widths(clip_width);
    let bare_w = poke_reply_width(cell_w);
    if t.bare {
        let lines = poke_wrap(&t.text, bare_w, POKE_BODY_SIZE, measure).len().max(1);
        let body = lines as f32 * POKE_LINE_H + 6.0;
        let user = if t.user.is_empty() || t.user == "N/A" {
            0.0
        } else {
            30.0
        };
        return (user + body).max(51.0);
    }
    let body_h = poke_body_height(poke_wrap(&t.text, body_w, POKE_BODY_SIZE, measure).len());
    let image = if t.image.is_empty() { 0.0 } else { POKE_IMAGE_H + 6.0 };
    let num = POKE_USER_SIZE + 6.0 + body_h + 6.0 + image + 20.0 + 6.0 + 30.0;
    let reps = if t.replies.is_empty() {
        0.0
    } else {
        t.replies.iter().map(|r| reply_height(r, reply_w, measure)).sum::<f32>() + 16.0 * (t.replies.len() as f32 - 1.0)
    };
    num + 12.0 + reps
}
