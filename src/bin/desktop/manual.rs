use needy::scene;
use std::collections::HashMap;

#[derive(serde::Deserialize)]
pub(super) struct ManualAnims {
    pub(super) categories: Vec<AnimCategory>,
    pub(super) keys: Vec<AnimKey>,
}

#[derive(serde::Deserialize, Clone)]
pub(super) struct AnimCategory {
    pub(super) id: String,
    pub(super) icon: Option<String>,
}

#[derive(serde::Deserialize, Clone)]
pub(super) struct AnimKey {
    pub(super) id: String,
    pub(super) cat: String,
}

pub(super) fn manual_anims() -> &'static ManualAnims {
    pub(super) static T: std::sync::OnceLock<ManualAnims> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/manual_anims.json")))
            .expect("data/manual_anims.json invalid")
    })
}

#[test]
fn manual_subtitle_counts_utf16_units_without_splitting_emoji() {
    let mut m = Manual::default();
    m.speed = 0;
    m.act("mh:t=あ😀b", 10);
    m.act("mh:next", 10);
    assert_eq!(m.subtitle(13), "あ");
    assert_eq!(m.subtitle(16), "あ");
    assert_eq!(m.subtitle(19), "あ😀");
    assert_eq!(m.subtitle(22), "あ😀b");
}

#[test]
fn manual_window_shares_speed_and_history_but_not_drafts() {
    let mut settings = needy::settings::Settings::default();
    settings.haishin_speed = 1;
    let mut windows = needy::windows::Windows::new();
    let mut m = Manual::default();
    windows.new_window("ManualHaishin", false);
    m.sync_window(true, &windows, &settings);
    m.act("mh:t=a b", 0);
    m.act("mh:next", 0);
    m.act("mh:speed", 0);
    assert_eq!(m.subtitle(1), "a");
    assert!(m.typing_sound(&m.subtitle(1)));
    assert!(!m.typing_sound(&m.subtitle(1)));
    assert!(!m.typing_sound(&m.subtitle(2)));
    assert!(m.typing_sound(&m.subtitle(4)));
    m.add_history("test");
    assert!(m.sync_settings(&mut settings));
    assert_eq!(settings.haishin_speed, 2);
    assert!(!m.sync_settings(&mut settings));
    windows.close_app("ManualHaishin");
    windows.new_window("ManualHaishin", false);
    m.sync_window(true, &windows, &settings);
    assert!(m.field().text.is_empty());
    assert_eq!(m.history, ["test"]);
    m.act("mh:t=instant", 10);
    m.act("mh:next", 10);
    assert_eq!(m.subtitle(10), "instant");
    assert!(!m.typing_sound(&m.subtitle(10)));
}

#[test]
fn manual_end_card_survives_appended_lines_until_replay() {
    let mut m = Manual::default();
    m.act("mh:t=first", 0);
    assert!(!m.apply_input("mh:next", 1));
    assert!(m.apply_input("mh:next", 2));
    assert!(m.ended);
    assert!(m.typing_sound(&m.subtitle(3)));
    assert!(m.apply_input("mh:next", 4));
    assert_eq!(m.now, 2);
    for text in ["second", "third", "fourth"] {
        m.enter();
        m.text_mut().push_str(text);
    }
    assert!(!m.apply_input("mh:next", 5));
    assert_eq!(m.full, "fourth");
    assert!(m.ended);
    m.act("mh:replay", 6);
    assert!(!m.ended);
    m.act("mh:next", 7);
    assert_eq!(m.full, "first");
}

#[test]
fn manual_picker_tracks_original_row_across_navigation_and_edits() {
    let mut m = Manual::default();
    m.act("mh:t=first", 0);
    m.enter();
    m.act("mh:t=second", 0);
    m.act("mh:cat:1", 0);
    for action in ["mh:next", "mh:reset", "mh:speed", "mh:gb", "mh:replay"] {
        assert!(!m.apply_input(action, 5));
    }
    assert_eq!((m.now, m.speed, m.gb, m.anim_t0), (-1, 0, false, 0.0));
    m.act("mh:up", 0);
    m.act("mh:enter", 0);
    m.act("mh:catid:0", 0);
    let key = m.keys[0].clone();
    m.act("mh:key:0", 0);
    assert_eq!(m.selected, 2);
    assert_eq!(m.field().anim, key);
    assert!(m.fields[1].anim.is_empty());
    m.act("mh:cat:2", 0);
    m.act("mh:up", 0);
    m.act("mh:del", 0);
    m.act("mh:ret", 0);
    assert_eq!(m.fields.len(), 2);
    assert!(m.fields[1].anim.is_empty());
    m.act("mh:cat:0", 0);
    m.create_child();
    m.act("mh:cat:1", 0);
    m.delete_item();
    assert_eq!(m.pane, scene::ManualPane::Choten);
}

#[test]
fn manual_choten_starts_unselected_and_picker_exit_clears_selection() {
    let mut m = Manual::default();
    assert!(!m.editor_ready(0));
    for exit in ["mh:close", "mh:ret", "mh:key:0"] {
        m.act("mh:cat:0", 1);
        assert_eq!(m.view(1, &Default::default()).selected, 0);
        if exit != "mh:ret" {
            m.act("mh:catid:0", 2);
        }
        m.act(exit, 3);
        assert_eq!(m.view(3, &Default::default()).selected, usize::MAX);
        assert!(!m.editor_ready(4));
        m.act("mh:sel:0", 5);
        assert!(m.editor_ready(5));
    }
    m.act("mh:reset", 6);
    assert!(!m.editor_ready(7));
}

#[test]
fn manual_animation_only_line_clears_caption_and_text_keeps_loop_until_replay() {
    let mut m = Manual::default();
    m.act("mh:t=intro", 0);
    m.create_child();
    m.create_child();
    *m.anim_mut() = "stream_cho_su".into();
    m.create_child();
    m.act("mh:t=outro", 0);
    assert!(!m.apply_input("mh:next", 1));
    assert_eq!(m.full, "intro");
    assert!(!m.apply_input("mh:next", 60));
    assert!(m.full.is_empty());
    assert!(!m.apply_input("mh:next", 90));
    assert_eq!(m.full, "outro");
    assert_eq!(m.playing_anim, "stream_cho_su");
    assert_eq!(m.loop_start, Some(1.0));
    assert!(m.apply_input("mh:next", 100));
    m.act("mh:replay", 120);
    assert_eq!(m.loop_start, Some(2.0));
    assert!(m.playing_anim.is_empty());
    assert!(!m.apply_input("mh:next", 121));
    assert_eq!(m.full, "intro");
}

#[test]
fn manual_single_unit_key_consumes_a_row_without_replacing_animation() {
    let mut m = Manual::default();
    *m.anim_mut() = "stream_cho_su".into();
    m.enter();
    *m.anim_mut() = "あ".into();
    assert!(!m.apply_input("mh:next", 60));
    assert!(!m.apply_input("mh:next", 90));
    assert_eq!(m.playing_anim, "stream_cho_su");
    assert_eq!(m.anim_t0, 1.0);
    assert!(m.apply_input("mh:next", 91));
}

#[test]
fn manual_repeated_loop_keeps_phase_and_one_shot_restarts() {
    for (name, looped, expected) in [
        ("loop", true, "later"),
        ("once", false, "start"),
        ("stream_cho_akaruku", true, "start"),
    ] {
        let clip = needy::anim::Clip {
            stop: 1.0,
            looped,
            tracks: vec![needy::anim::Track {
                path: String::new(),
                frames: vec![(0.0, "start".into()), (0.5, "later".into())],
            }],
        };
        let clips = HashMap::from([(name.to_owned(), clip)]);
        let mut m = Manual::default();
        if name == "stream_cho_akaruku" {
            assert_eq!(m.view(100, &clips).anim_frame.as_deref(), Some("start"));
        }
        for tick in [120, 150] {
            *m.anim_mut() = name.to_owned();
            m.enter();
            m.readline(tick);
            let frame = m.view(tick, &clips).anim_frame.unwrap();
            assert_eq!(frame, if tick == 120 { "start" } else { expected });
        }
    }
}

#[test]
fn manual_row_text_strips_newlines_without_truncating_or_consuming_break_markup() {
    let mut m = Manual::default();
    let long = "😀".repeat(512);
    m.act(&format!("mh:t=a\r\nb\rc\n{long}_d<br>e"), 0);
    assert_eq!(m.field().text, format!("abc{long}_d<br>e"));
    m.readline(0);
    assert_eq!(m.full, format!("abc{long}\nd\ne"));
}

#[derive(Default, Clone)]
pub(super) struct MhField {
    pub(super) text: String,
    pub(super) anim: String,
}

#[test]
fn manual_scrolls_on_tick_after_append_only() {
    let mut m = Manual::default();
    m.fields.resize(20, MhField::default());
    m.select(19);
    m.act("mh:t=end", 5);
    m.act("mh:enter", 5);
    let top = |m: &mut Manual, tick, delta| {
        let view = m.view(tick, &Default::default());
        let area = scene::Rect {
            x: 0.,
            y: 0.,
            w: 399.,
            h: 441.23,
        };
        let mut hits = vec![scene::ActionHit {
            action: "mh:scroll".into(),
            rect: area,
        }];
        m.editor
            .layout(&view, &mut vec![], &mut hits, |_| delta, needy::ui::text_width);
        hits.iter().any(|h| h.action == "mh:sel:0")
    };
    assert!(top(&mut m, 5, 0.));
    assert!(!top(&mut m, 6, 0.));
    assert!(top(&mut m, 7, 1000.));
    m.act("mh:sel:1", 7);
    m.act("mh:t=middle", 7);
    m.act("mh:enter", 7);
    assert!(top(&mut m, 8, 0.));
}

#[derive(Default)]
pub(super) struct Editor(scene::ManualEditor);

impl Editor {
    pub(super) fn layout(
        &mut self,
        view: &scene::ManualView,
        items: &mut Vec<scene::Item>,
        hits: &mut Vec<scene::ActionHit>,
        delta: impl FnOnce(scene::Rect) -> f32,
        measure: fn(&str, f32) -> f32,
    ) {
        let _font = super::fonts::override_font(super::fonts::MANUAL_FONT);
        self.0.layout(view, items, hits, delta, measure);
    }
}

pub(super) struct Manual {
    pub(super) fields: Vec<MhField>,
    pub(super) selected: usize,
    pub(super) editor: Editor,
    editor_tick: u64,
    focused: bool,
    focus_due: Option<u64>,
    bottom_due: Option<u64>,
    pub(super) now: i32,
    pub(super) full: String,
    pub(super) t0: u64,
    pub(super) speed: i32,
    line_speed: Option<i32>,
    shown_bytes: usize,
    window: Option<(bool, u64)>,
    pub(super) gb: bool,
    pub(super) ended: bool,

    pub(super) pane: scene::ManualPane,
    picker_row: Option<usize>,

    pub(super) keys: Vec<String>,
    key_scroll: f32,

    pub(super) history: Vec<String>,

    pub(super) playing_anim: String,
    pub(super) anim_t0: f64,
    loop_start: Option<f64>,
}

impl Default for Manual {
    fn default() -> Self {
        Self {
            fields: vec![MhField::default()],
            selected: 0,
            editor: Editor::default(),
            editor_tick: 0,
            focused: false,
            focus_due: None,
            bottom_due: None,
            now: -1,
            full: String::new(),
            t0: 0,
            speed: 0,
            line_speed: None,
            shown_bytes: 0,
            window: None,
            gb: false,
            ended: false,
            pane: scene::ManualPane::Choten,
            picker_row: None,
            keys: vec![],
            key_scroll: 0.,
            history: vec![],
            playing_anim: String::new(),
            anim_t0: 0.0,
            loop_start: None,
        }
    }
}

impl Manual {
    pub(super) fn sync_window(
        &mut self,
        boot: bool,
        windows: &needy::windows::Windows,
        settings: &needy::settings::Settings,
    ) {
        let current = windows.get("ManualHaishin").map(|w| (boot, w.id));
        if self.window != current {
            self.window = current;
            self.reset();
            self.speed = settings.haishin_speed;
        }
    }

    pub(super) fn sync_settings(&self, settings: &mut needy::settings::Settings) -> bool {
        if self.window.is_none()
            || (settings.haishin_speed == self.speed && settings.manual_animation_history == self.history)
        {
            return false;
        }
        settings.haishin_speed = self.speed;
        settings.manual_animation_history.clone_from(&self.history);
        true
    }

    pub(super) fn typing_sound(&mut self, subtitle: &str) -> bool {
        let changed = self.shown_bytes != subtitle.len();
        self.shown_bytes = subtitle.len();
        changed && self.line_speed != Some(2) && subtitle.ends_with(|ch| !matches!(ch, '\n' | ' ' | '\u{3000}'))
    }

    pub(super) fn clamp_selected(&mut self) {
        if self.fields.is_empty() {
            self.fields.push(MhField::default());
        }
        self.selected = self.selected.min(self.fields.len() - 1);
    }

    pub(super) fn field(&self) -> &MhField {
        &self.fields[self.selected.min(self.fields.len().saturating_sub(1))]
    }

    pub(super) fn text_mut(&mut self) -> &mut String {
        self.clamp_selected();
        &mut self.fields[self.selected].text
    }

    pub(super) fn anim_mut(&mut self) -> &mut String {
        self.clamp_selected();
        &mut self.fields[self.selected].anim
    }

    pub(super) fn select(&mut self, i: usize) {
        self.clamp_selected();
        if i < self.fields.len() {
            self.selected = i;
            self.focused = true;
            self.focus_due = None;
        }
    }

    pub(super) fn editor_ready(&mut self, tick: u64) -> bool {
        self.editor_tick = tick;
        if self.bottom_due.is_some_and(|due| tick >= due) {
            self.bottom_due = None;
            self.editor.0.bottom();
        }
        if self.focus_due.is_some_and(|due| tick >= due) {
            self.focus_due = None;
            self.focused = true;
            self.editor.0.reveal(self.selected);
        }
        self.focused
    }

    pub(super) fn create_child(&mut self) {
        self.clamp_selected();
        let at = self.selected + 1;
        if let Some(row) = &mut self.picker_row {
            if *row >= at {
                *row += 1;
            }
        }
        self.fields.insert(at, MhField::default());
        self.select(at);
        if at + 1 == self.fields.len() {
            self.bottom_due = Some(self.editor_tick + 1);
        }
    }

    pub(super) fn enter(&mut self) {
        self.clamp_selected();
        let f = &self.fields[self.selected];
        if !f.text.is_empty() || !f.anim.is_empty() {
            self.create_child();
        }
    }

    pub(super) fn delete_item(&mut self) {
        self.clamp_selected();
        if self.fields.len() <= 1 || self.selected == 0 || !self.field().text.is_empty() {
            return;
        }
        match self.picker_row {
            Some(row) if row == self.selected => self.close_picker(),
            Some(row) if row > self.selected => self.picker_row = Some(row - 1),
            _ => {}
        }
        self.fields.remove(self.selected);
        self.selected -= 1;
        self.bottom_due = None;
        self.focused = false;
        self.focus_due = Some(self.editor_tick + 60);
    }

    pub(super) fn readable(&self) -> Vec<usize> {
        (0..self.fields.len())
            .filter(|i| !self.fields[*i].text.is_empty() || !self.fields[*i].anim.is_empty())
            .collect()
    }

    pub(super) fn readline(&mut self, frame: u64) {
        let readable = self.readable();
        self.now = self.now.saturating_add(1);
        match readable.get(self.now as usize) {
            Some(&i) => {
                let f = &self.fields[i];
                self.full = f.text.replace('_', "\n").replace("<br>", "\n");
                self.t0 = frame;
                self.line_speed = Some(self.speed);
                self.shown_bytes = 0;
                if f.anim.encode_utf16().nth(1).is_some() {
                    self.anim_t0 = frame as f64 / 60.0;
                    if self.playing_anim != f.anim || f.anim == "stream_cho_akaruku" {
                        self.loop_start = Some(self.anim_t0);
                    }
                    self.playing_anim.clone_from(&f.anim);
                }
            }
            None => {
                self.ended = true;
            }
        }
    }

    pub(super) fn rewind(&mut self, frame: u64) {
        self.now = -1;
        self.full.clear();
        self.line_speed = None;
        self.shown_bytes = 0;
        self.ended = false;
        self.playing_anim.clear();
        self.anim_t0 = frame as f64 / 60.0;
        self.loop_start = Some(self.anim_t0);
    }

    pub(super) fn reset(&mut self) {
        let speed = self.speed;
        let history = std::mem::take(&mut self.history);
        *self = Manual {
            speed,
            history,
            window: self.window,
            ..Default::default()
        };
    }

    pub(super) fn add_history(&mut self, id: &str) {
        let mut seen = std::collections::HashSet::new();
        self.history.retain(|k| seen.insert(k.clone()));
        if self.history.len() >= 15 {
            self.history.remove(0);
        }
        self.history.push(id.to_string());
        self.history.truncate(15);
    }

    pub(super) fn show_categories(&mut self) {
        self.key_scroll = 0.;
        self.picker_row = Some(self.selected);
        self.pane = scene::ManualPane::Categories;
        self.keys.clear();
    }

    pub(super) fn show_category(&mut self, i: usize) {
        if let Some(cat) = manual_anims().categories.get(i) {
            self.keys = manual_anims()
                .keys
                .iter()
                .filter(|k| k.cat == cat.id)
                .map(|k| k.id.clone())
                .collect();
            self.pane = scene::ManualPane::Keys;
        }
    }

    pub(super) fn show_history(&mut self) {
        self.keys = self
            .history
            .iter()
            .rev()
            .filter_map(|h| manual_anims().keys.iter().find(|k| &k.id == h).map(|k| k.id.clone()))
            .collect();
        self.pane = scene::ManualPane::Keys;
    }

    pub(super) fn choose_key(&mut self, i: usize) {
        if let Some(id) = self.keys.get(i).cloned() {
            self.add_history(&id);
            if let Some(row) = self.picker_row {
                self.select(row);
            }
            *self.anim_mut() = id;
            self.close_picker();
        }
    }

    pub(super) fn return_to_choten(&mut self) {
        self.fields[self.picker_row.unwrap_or(self.selected)].anim.clear();
        self.close_picker();
    }

    fn close_picker(&mut self) {
        self.focused = false;
        self.picker_row = None;
        self.pane = scene::ManualPane::Choten;
        self.keys.clear();
    }

    pub(super) fn apply_input(&mut self, action: &str, frame: u64) -> bool {
        if self.pane != scene::ManualPane::Choten
            && matches!(action, "mh:next" | "mh:reset" | "mh:replay" | "mh:speed" | "mh:gb")
        {
            return false;
        }
        self.act(action, frame);
        action == "mh:next" && self.now as usize >= self.readable().len()
    }

    pub(super) fn act(&mut self, a: &str, frame: u64) {
        self.editor_ready(frame);
        let a = a.strip_prefix("mh:").unwrap_or(a);
        if let Some(x) = a.strip_prefix("t=") {
            self.text_mut().extend(x.chars().filter(|c| !matches!(c, '\r' | '\n')));
            return;
        }
        if let Some(n) = a.strip_prefix("sel:").and_then(|s| s.parse().ok()) {
            self.select(n);
            return;
        }
        if let Some(n) = a.strip_prefix("cat:").and_then(|s| s.parse().ok()) {
            if n < self.fields.len() {
                self.select(n);
                self.show_categories();
            }
            return;
        }
        if let Some(n) = a.strip_prefix("catid:").and_then(|s| s.parse().ok()) {
            self.show_category(n);
            return;
        }
        if let Some(n) = a.strip_prefix("key:").and_then(|s| s.parse().ok()) {
            self.choose_key(n);
            return;
        }
        match a {
            "next" => self.readline(frame),
            "replay" => self.rewind(frame),
            "reset" => self.reset(),
            "speed" => self.speed = (self.speed + 1) % 3,
            "gb" => self.gb = !self.gb,
            "enter" => self.enter(),
            "del" => self.delete_item(),
            "up" | "down" => {
                self.select(if a == "up" {
                    self.selected.saturating_sub(1)
                } else {
                    self.selected + 1
                });
                self.editor.0.reveal(self.selected);
            }
            "cat" => self.show_categories(),
            "hist" => self.show_history(),
            "ret" => self.return_to_choten(),
            "close" => self.close_picker(),
            _ => {}
        }
    }

    pub(super) fn subtitle(&self, frame: u64) -> String {
        let per = match self.line_speed.unwrap_or(self.speed) {
            0 => 3.0,
            2 => 0.0,
            _ => 1.2,
        };
        if per == 0.0 {
            return self.full.clone();
        }

        let mut units = (frame.saturating_sub(self.t0) as f32 / per).ceil() as usize;
        self.full
            .chars()
            .take_while(|ch| {
                if units < ch.len_utf16() {
                    return false;
                }
                units -= ch.len_utf16();
                true
            })
            .collect()
    }

    pub(super) fn scroll_keys(&mut self, pointer: &super::input::Frame) {
        if self.pane != scene::ManualPane::Keys {
            return;
        }
        let mut delta = pointer.delta("mh:keyscroll");
        if pointer.wheel_target.as_deref() == Some("mh:keyscroll") {
            delta += macroquad::prelude::mouse_wheel().1 * 40.;
        }
        let max = (self.keys.len() as f32 * scene::MANUAL_KEY_HEIGHT - 454.).max(0.);
        self.key_scroll = (self.key_scroll - delta).clamp(0., max);
    }

    pub(super) fn view(&mut self, frame: u64, clips: &HashMap<String, needy::anim::Clip>) -> scene::ManualView {
        let focused = self.editor_ready(frame);
        let now = frame as f64 / 60.0;
        if self.loop_start.is_none() {
            self.anim_t0 = now;
        }
        let loop_start = *self.loop_start.get_or_insert(now);
        let clip = if self.playing_anim.is_empty() {
            "stream_cho_akaruku"
        } else {
            self.playing_anim.as_str()
        };
        let anim_frame = clips.get(clip).map(|c| {
            let start = if c.looped { loop_start } else { self.anim_t0 };
            c.frame_at((now - start) as f32).to_string()
        });
        scene::ManualView {
            fields: self.fields.iter().map(|f| (f.text.clone(), f.anim.clone())).collect(),
            selected: if focused { self.selected } else { usize::MAX },
            subtitle: self.subtitle(frame),
            subtitle_measure: Some(|text, size| {
                let _font = super::fonts::override_font("zh");
                super::fonts::measure_scene_text(text, size)
            }),
            speed: self.speed,
            gb: self.gb,
            ended: self.ended,
            pane: self.pane,
            categories: manual_anims()
                .categories
                .iter()
                .map(|c| {
                    let label = scene::sys_text(&c.id).unwrap_or_else(|| c.id.clone());
                    (
                        label,
                        c.icon.as_ref().map(|i| format!("../tex/{i}")).unwrap_or_default(),
                    )
                })
                .collect(),
            keys: self.keys.clone(),
            key_scroll: self.key_scroll,
            anim_frame,
        }
    }
}
