use serde::Deserialize;
use std::collections::{HashMap, HashSet};

const APPS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/apps.json"));
const APP_TYPES_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/app_types.json"));

pub const CANVAS: (f32, f32) = (1920.0, 1080.0);

const MAX_ORDER: i32 = 30;
const FOREGROUND_ORDER: i32 = 40;
const MIN_ORDER: i32 = 1;

#[derive(Debug, Clone, Deserialize)]
pub struct AppData {
    pub app: String,
    pub name_jp: String,
    pub w: f32,
    pub h: f32,
    pub x: f32,
    pub y: f32,
    pub only: bool,
    pub is2d: bool,

    #[serde(default)]
    pub sys: String,
}

impl AppData {
    pub fn title(&self) -> String {
        crate::scene::sys_text(&self.sys).unwrap_or_else(|| self.name_jp.clone())
    }
}

pub fn app_data() -> HashMap<String, AppData> {
    let v: Vec<AppData> = serde_json::from_str(APPS_JSON).expect("data/apps.json invalid");

    let mut m = HashMap::new();
    for a in v {
        m.entry(a.app.clone()).or_insert(a);
    }
    m
}

pub fn app_types() -> Vec<String> {
    serde_json::from_str(APP_TYPES_JSON).expect("data/app_types.json invalid")
}

pub fn topmost_containing(rects: &[(f32, f32, f32, f32)], x: f32, y: f32) -> Option<usize> {
    rects
        .iter()
        .rposition(|&(rx, ry, rw, rh)| x >= rx && x <= rx + rw && y >= ry && y <= ry + rh)
}

pub const MIN_W: f32 = 120.0;
pub const MIN_H: f32 = 60.0;

const BORDER_W: f32 = CANVAS.0 - 2.0 * crate::scene::SIDE_BAR_W;
const BORDER_BOTTOM: f32 = 60.0;
const BORDER_H: f32 = 1080.0;

pub const PARENT2D: (f32, f32) = (1432.7327, 1041.4048);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edge {
    pub fn touch_extension(w: f32, h: f32, x: f32, y: f32) -> Option<Edge> {
        let px = x.clamp(0.0, w);
        let py = y.clamp(0.0, h);
        let distance = (x - px).hypot(y - py);
        if distance == 0.0 || distance > 20.0 {
            return None;
        }
        Self::hit(false, w, h, px, py)
    }

    pub fn hit(is2d: bool, w: f32, h: f32, lx: f32, ly: f32) -> Option<Edge> {
        type Z = (f32, f32, f32, f32);
        let (corners, edges): ([Z; 4], [Z; 4]) = if is2d {
            let ey = 7.27;
            (
                [
                    (-16.0, 24.0, -16.6, 23.4),
                    (w - 32.0, w + 8.0, -12.7, 27.3),
                    (-20.0, 20.0, h - 20.0, h + 20.0),
                    (w - 32.0, w + 8.0, h - 20.0, h + 20.0),
                ],
                [
                    (-28.1, 20.0, ey + 8.0, h - 8.0),
                    (w - 20.0, w + 19.4, ey + 8.0, h - 8.0),
                    (8.0, w - 20.0, h - 8.0, h + 22.0),
                    (8.0, w - 20.0, -7.7, 34.7),
                ],
            )
        } else {
            (
                [
                    (-10.0, 10.0, -10.0, 10.0),
                    (w - 10.0, w + 10.0, -10.0, 10.0),
                    (-10.0, 10.0, h - 10.0, h + 10.0),
                    (w - 10.0, w + 10.0, h - 10.0, h + 10.0),
                ],
                [
                    (-4.0, 4.0, 8.0, h - 8.0),
                    (w - 4.0, w + 4.0, 8.0, h - 8.0),
                    (8.0, w - 8.0, h - 4.0, h + 4.0),
                    (8.0, w - 8.0, -4.0, 4.0),
                ],
            )
        };
        let inside = |z: &Z| lx >= z.0 && lx <= z.1 && ly >= z.2 && ly <= z.3;
        let flags = [
            (true, false, false, true),
            (false, true, false, true),
            (true, false, true, false),
            (false, true, true, false),
        ];
        for (z, f) in corners.iter().zip(flags) {
            if inside(z) {
                return Some(Edge {
                    left: f.0,
                    right: f.1,
                    top: f.2,
                    bottom: f.3,
                });
            }
        }
        let eflags = [
            (true, false, false, false),
            (false, true, false, false),
            (false, false, true, false),
            (false, false, false, true),
        ];
        for (z, f) in edges.iter().zip(eflags) {
            if inside(z) {
                return Some(Edge {
                    left: f.0,
                    right: f.1,
                    top: f.2,
                    bottom: f.3,
                });
            }
        }
        None
    }

    pub fn apply(self, orig: (f32, f32, f32, f32), tdx: f32, tdy: f32, is2d: bool) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = orig;

        let (mut l, mut r) = if is2d { (x - w / 2.0, x + w / 2.0) } else { (x, x + w) };
        let (mut b, mut t) = if is2d { (y - h / 2.0, y + h / 2.0) } else { (y - h, y) };
        if self.left {
            l = (l + tdx).min(r - MIN_W);
        }
        if self.right {
            r = (r + tdx).max(l + MIN_W);
        }
        if self.bottom {
            b = (b + tdy).min(t - MIN_H);
        }
        if self.top {
            t = (t + tdy).max(b + MIN_H);
        }
        let (nw, nh) = (r - l, t - b);
        if is2d {
            ((l + r) / 2.0, (b + t) / 2.0, nw, nh)
        } else {
            (l, t, nw, nh)
        }
    }

    pub fn cursor_kind(self) -> u8 {
        match (self.left || self.right, self.top || self.bottom) {
            (true, false) => 0,
            (false, true) => 1,
            _ if self.left == self.bottom => 2,
            _ => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Opened,
    Minimized,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WinKind {
    #[default]
    Normal,

    Compact,

    NoInteractive,
}

#[derive(Debug, Clone)]
pub struct Window {
    pub id: u64,
    pub app: String,
    pub state: State,
    pub order: i32,
    pub active: bool,
    pub closeable: bool,
    pub movable: bool,

    pub kind: WinKind,

    pub task_button: bool,
    pub task_order: u64,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,

    pub tag: Option<String>,
}

impl Window {
    pub fn input_key(&self) -> String {
        if self.app == "ImageViewer" {
            format!("ImageViewer#{}", self.id)
        } else {
            self.app.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedWindow {
    pub app: String,

    pub number: i32,
    pub open: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CachedWindowStore {
    windows: Vec<CachedWindow>,
}

impl CachedWindowStore {
    pub fn new(apps: &[&str]) -> Self {
        Self {
            windows: apps
                .iter()
                .map(|a| CachedWindow {
                    app: (*a).to_string(),
                    number: 0,
                    open: false,
                })
                .collect(),
        }
    }

    pub fn pop(&self) -> Option<usize> {
        self.windows.iter().position(|w| !w.open)
    }

    pub fn open(&mut self, i: usize, number: i32) -> bool {
        let Some(w) = self.windows.get_mut(i) else { return false };
        if w.open {
            return false;
        }
        w.open = true;
        w.number = number;
        true
    }

    pub fn close(&mut self, i: usize) -> bool {
        let Some(w) = self.windows.get_mut(i) else { return false };
        if !w.open {
            return false;
        }
        w.open = false;
        true
    }

    pub fn is_open(&self, i: usize) -> bool {
        self.windows.get(i).is_some_and(|w| w.open)
    }

    pub fn number(&self, i: usize) -> Option<i32> {
        self.windows.get(i).map(|w| w.number)
    }

    pub fn len(&self) -> usize {
        self.windows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    pub fn open_count(&self) -> usize {
        self.windows.iter().filter(|w| w.open).count()
    }
}

#[derive(Debug)]

pub struct Windows {
    margin_extension: f32,
    list: Vec<Window>,
    latest_add: HashMap<String, u64>,
    data: HashMap<String, AppData>,

    pub sounds: Vec<&'static str>,

    maximized: HashSet<u64>,

    storage: Vec<String>,

    stored: HashMap<String, (f32, f32, f32, f32)>,

    pub events: u64,
}

impl Default for Windows {
    fn default() -> Self {
        Self::new()
    }
}

impl Windows {
    pub fn new() -> Self {
        Self {
            list: vec![],
            latest_add: HashMap::new(),
            margin_extension: 0.0,
            data: app_data(),
            sounds: vec![],
            maximized: HashSet::new(),
            storage: vec!["Poketter".into(), "Jine".into(), "EgosaResult".into()],
            stored: HashMap::new(),
            events: 0,
        }
    }

    fn maximized_width(extra: f32) -> f32 {
        if extra > 0.0 {
            BORDER_W + 2.0 * extra
        } else {
            1440.0
        }
    }

    pub fn extend_desktop(&mut self, extra: f32) {
        let extra = extra.max(0.0);
        if self.margin_extension == extra {
            return;
        }
        let delta = extra - self.margin_extension;
        let jine_shift = Self::jine_offset(extra) - Self::jine_offset(self.margin_extension);
        self.margin_extension = extra;
        for win in &mut self.list {
            let is2d = self.data.get(&win.app).is_some_and(|d| d.is2d);
            if self.maximized.contains(&win.id) {
                if is2d {
                    win.w = 1440.0 + 2.0 * extra / 0.926;
                } else {
                    win.x = -extra;
                    win.w = Self::maximized_width(extra);
                }
                continue;
            }
            win.x += Self::anchor_offset(&win.app, delta);
            if win.app == "Jine" {
                win.y += jine_shift;
            }
            if delta < 0.0 && win.movable {
                if is2d {
                    win.w = win.w.min(PARENT2D.0 + 2.0 * extra / 0.926);
                } else {
                    win.w = win.w.min(BORDER_W + 2.0 * extra);
                }
                win.x = Self::clamp_in_desktop(is2d, win.w, win.h, win.x, win.y, extra).0;
            }
        }
    }

    fn jine_offset(extra: f32) -> f32 {
        if extra > 0.0 {
            -54.0
        } else {
            0.0
        }
    }

    fn anchor_offset(app: &str, extra: f32) -> f32 {
        match app {
            "Webcam" => -extra,
            "TaskManager" => extra,
            "Jine" => extra / 0.926,
            _ => 0.0,
        }
    }

    pub fn list(&self) -> &[Window] {
        &self.list
    }

    pub fn is_maximized(&self, id: u64) -> bool {
        self.maximized.contains(&id)
    }

    pub fn app_info(&self, app: &str) -> Option<&AppData> {
        let name = if app.starts_with("ImageViewer#") {
            &self.get(app)?.app
        } else {
            app
        };
        self.data.get(name)
    }

    pub fn count(&self) -> usize {
        self.list.len()
    }

    pub fn get(&self, app: &str) -> Option<&Window> {
        self.list.get(self.idx(app)?)
    }

    fn idx(&self, app: &str) -> Option<usize> {
        if let Some(suffix) = app.strip_prefix("ImageViewer#") {
            let id = suffix.parse::<u64>().ok()?;
            if suffix.starts_with('+') || (suffix.len() > 1 && suffix.starts_with('0')) {
                return None;
            }
            return self.list.iter().position(|w| w.id == id && w.app == "ImageViewer");
        }
        self.list.iter().position(|w| w.app == app)
    }

    pub fn is_app_open(&self, app: &str) -> bool {
        self.get(app)
            .is_some_and(|w| !matches!(w.state, State::Minimized | State::Closed))
    }

    pub fn is_app_active(&self, app: &str) -> bool {
        self.is_app_open(app) && self.get(app).is_some_and(|w| w.active)
    }

    fn activate_first(&mut self) {
        for w in &mut self.list {
            w.active = false;
        }
        if let Some(w) = self.list.last_mut() {
            w.active = true;
            self.set_foreground(self.list.len() - 1);
        }
    }

    fn set_foreground(&mut self, i: usize) {
        let order = self.list[i].order;
        for w in &mut self.list {
            if w.order >= order {
                w.order = (w.order - 1).clamp(MIN_ORDER, MAX_ORDER);
            }
        }
        self.list[i].order = FOREGROUND_ORDER;
    }

    pub(crate) fn added_since(&self, app: &str, epoch: u64) -> bool {
        self.latest_add.get(app).is_some_and(|&event| event >= epoch)
    }

    fn append_window(&mut self, window: Window) {
        if let Some(event) = self.latest_add.get_mut(&window.app) {
            *event = self.events;
        } else {
            self.latest_add.insert(window.app.clone(), self.events);
        }
        self.list.push(window);
        self.events = self.events.wrapping_add(1);
    }

    pub fn new_window(&mut self, app: &str, play_se: bool) -> Option<&Window> {
        if app == "MediaPlayer" {
            if self.idx(app).is_some() {
                self.touched(app);
                return self.get(app);
            }
            self.append_window(Window {
                id: self.events,
                app: app.into(),
                state: State::Opened,
                order: FOREGROUND_ORDER,
                active: false,
                closeable: true,
                movable: true,
                kind: WinKind::Normal,
                task_button: true,
                task_order: self.events,
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
                tag: None,
            });
            self.activate_first();
            return self.list.last();
        }
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            return self.get(app);
        }

        self.stored.remove(app);
        let x = if d.is2d {
            d.x
        } else {
            d.x.clamp(0.0, (BORDER_W - d.w).max(0.0))
        };
        let x = x + Self::anchor_offset(app, self.margin_extension);
        let y = if app == "Jine" {
            d.y + Self::jine_offset(self.margin_extension)
        } else {
            d.y
        };
        self.append_window(Window {
            id: self.events,
            app: app.into(),
            state: State::Opened,
            order: MIN_ORDER,
            active: false,
            closeable: true,
            movable: true,
            kind: WinKind::Normal,
            task_button: true,
            task_order: self.events,
            x,
            y,
            w: d.w,
            h: d.h,
            tag: None,
        });
        if app == "ManualHaishin" {
            let w = self.list.last_mut().unwrap();
            w.movable = false;
            w.x = 0.0;
            w.y = 1080.0;
            w.w = 1440.0;
            w.h = 1130.0;
        }
        if play_se {
            self.sounds.push("SE_kari");
        }
        self.activate_first();
        self.list.last()
    }

    fn push_window(&mut self, app: &str, d: &AppData, kind: WinKind, play_se: bool, task_button: bool) -> &Window {
        let (closeable, movable) = match kind {
            WinKind::Normal => (true, true),

            WinKind::Compact => (true, false),

            WinKind::NoInteractive => (false, false),
        };
        self.stored.remove(app);
        self.append_window(Window {
            id: self.events,
            app: app.into(),
            state: State::Opened,
            order: MIN_ORDER,
            active: false,
            closeable,
            movable,
            kind,
            task_button,
            task_order: self.events,
            x: d.x,
            y: d.y,
            w: d.w,
            h: d.h,
            tag: None,
        });
        if play_se {
            self.sounds.push("SE_kari");
        }
        self.activate_first();
        self.list.last().expect("только что добавлено")
    }

    pub fn new_window_compact(&mut self, app: &str, play_se: bool, make_task_button: bool) -> Option<&Window> {
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            return self.get(app);
        }
        Some(self.push_window(app, &d, WinKind::Compact, play_se, make_task_button))
    }

    pub fn new_window_compact_tagged(
        &mut self,
        app: &str,
        tag: &str,
        play_se: bool,
        make_task_button: bool,
    ) -> Option<&Window> {
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            let w = self.get_tagged_or_last_mut(app)?;
            w.tag = Some(tag.to_string());
            return Some(w);
        }
        self.push_window(app, &d, WinKind::Compact, play_se, make_task_button);
        let w = self.list.last_mut()?;
        w.tag = Some(tag.to_string());
        Some(w)
    }

    fn get_tagged_or_last_mut(&mut self, app: &str) -> Option<&mut Window> {
        let i = self.list.iter().rposition(|w| w.app == app)?;
        self.list.get_mut(i)
    }

    pub fn get_tagged(&self, app: &str, tag: &str) -> Option<&Window> {
        self.list.iter().find(|w| w.app == app && w.tag.as_deref() == Some(tag))
    }

    pub fn move_tagged(&mut self, app: &str, tag: &str, dx: f32, dy: f32) -> bool {
        match self
            .list
            .iter_mut()
            .find(|w| w.app == app && w.tag.as_deref() == Some(tag))
        {
            Some(w) => {
                w.x += dx;
                w.y += dy;
                true
            }
            None => false,
        }
    }

    pub(crate) fn reveal_compact(&mut self, app: &str, tag: &str, offset: f32) {
        let Some(i) = self
            .list
            .iter()
            .position(|w| w.app == app && w.tag.as_deref() == Some(tag))
        else {
            return;
        };
        let w = &mut self.list[i];
        w.x -= offset;
        w.y -= offset;
        w.task_button = true;
        w.task_order = self.events;
        self.touch_at(i);
        self.sounds.push("SE_kari");
    }

    pub fn touched_tagged(&mut self, app: &str, tag: &str) {
        let Some(i) = self
            .list
            .iter()
            .position(|w| w.app == app && w.tag.as_deref() == Some(tag))
        else {
            return;
        };
        self.touch_at(i);
    }

    pub fn new_window_nointeractive(&mut self, app: &str) -> Option<&Window> {
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            return self.get(app);
        }
        Some(self.push_window(app, &d, WinKind::NoInteractive, true, true))
    }

    pub fn is_target_window(&self, app: &str) -> bool {
        self.storage.iter().any(|a| a == app)
    }

    pub fn pick_window_from_storage(&mut self, app: &str) -> bool {
        self.stored.remove(app).is_some()
    }

    pub fn store_window_in_storage(&mut self, app: &str) -> bool {
        if !self.is_target_window(app) {
            return false;
        }
        let Some(i) = self.idx(app) else { return false };
        let w = &self.list[i];
        self.stored.insert(app.to_string(), (w.x, w.y, w.w, w.h));
        self.maximized.remove(&w.id);
        self.list.remove(i);
        self.activate_first();
        true
    }

    pub fn was_stored(&self, app: &str) -> bool {
        self.stored.contains_key(app)
    }

    pub fn touched(&mut self, app: &str) {
        let Some(i) = self.idx(app) else { return };
        self.touch_at(i);
    }

    fn touch_at(&mut self, i: usize) {
        if self.is_app_open("EndingDialog") && self.list[i].app != "EndingDialog" {
            return;
        }
        if self.list[i].state == State::Minimized {
            self.restore_at(i);
        }
        let w = self.list.remove(i);
        self.append_window(w);
        self.activate_first();
    }

    pub fn close(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.close_at(i);
        }
    }

    pub fn close_instance(&mut self, id: u64) {
        if let Some(i) = self.list.iter().position(|w| w.id == id) {
            self.close_at(i);
        }
    }

    fn close_at(&mut self, i: usize) {
        let w = self.list.remove(i);
        if self.is_target_window(&w.app) {
            self.stored.insert(w.app, (w.x, w.y, w.w, w.h));
        }
        self.maximized.remove(&w.id);
        self.events = self.events.wrapping_add(1);
        self.sounds.push("SE_window_close");
        self.activate_first();
    }

    pub fn maximize(&mut self, app: &str) {
        if self.get(app).is_some_and(|w| !self.maximized.contains(&w.id)) {
            self.toggle_maximize(app);
        }
    }

    pub fn toggle_maximize(&mut self, app: &str) -> bool {
        let Some(i) = self.idx(app) else { return false };
        let id = self.list[i].id;
        self.touched(app);
        let Some(i) = self.list.iter().position(|w| w.id == id) else {
            return false;
        };
        if self.maximized.remove(&self.list[i].id) {
            let Some(d) = self.data.get(&self.list[i].app) else {
                return false;
            };
            let win = &mut self.list[i];
            (win.w, win.h) = (d.w, d.h);
            self.sounds.push("SE_pirodown");
        } else {
            let is2d = self.data.get(&self.list[i].app).is_some_and(|d| d.is2d);
            let win = &mut self.list[i];
            self.maximized.insert(win.id);
            self.sounds.push("SE_kari");
            if is2d {
                (win.x, win.y, win.w, win.h) = (0.0, 0.0, 1440.0 + 2.0 * self.margin_extension / 0.926, 1030.0);
            } else {
                (win.x, win.y, win.w, win.h) = (
                    -self.margin_extension,
                    CANVAS.1,
                    Self::maximized_width(self.margin_extension),
                    1030.0,
                );
            }
        }
        true
    }

    pub fn place_window(&mut self, app: &str, x: f32, y: f32) -> bool {
        match self.idx(app) {
            Some(i) => {
                self.list[i].x = x;
                self.list[i].y = y;
                true
            }
            None => false,
        }
    }

    pub fn reset_size(&mut self, app: &str) -> bool {
        match self.idx(app) {
            Some(i) => {
                if let Some(a) = self.data.get(&self.list[i].app) {
                    self.list[i].w = a.w;
                    self.list[i].h = a.h;
                }
                true
            }
            None => false,
        }
    }

    pub fn clamp_position(is2d: bool, w: f32, h: f32, x: f32, y: f32) -> (f32, f32) {
        Self::clamp_in_desktop(is2d, w, h, x, y, 0.0)
    }

    fn clamp_in_desktop(is2d: bool, w: f32, h: f32, x: f32, y: f32, extra: f32) -> (f32, f32) {
        if is2d {
            let hw = ((PARENT2D.0 - w) / 2.0 + extra / 0.926).max(0.0);
            let hh = ((PARENT2D.1 - h) / 2.0).max(0.0);
            (x.round().clamp(-hw, hw), y.round().clamp(-hh, hh))
        } else {
            let x_max = (BORDER_W + extra - w).max(-extra);

            let y_min = (h + BORDER_BOTTOM).min(CANVAS.1);
            (
                x.round_ties_even().clamp(-extra, x_max),
                y.round_ties_even().clamp(y_min, CANVAS.1),
            )
        }
    }

    fn resize_axis(
        start: f32,
        size: f32,
        delta: f32,
        low: bool,
        high: bool,
        min_size: f32,
        lower: f32,
        upper: f32,
    ) -> (f32, f32) {
        if low {
            let end = (start + size).clamp(lower + min_size, upper);
            let start = (start + delta).clamp(lower, (end - min_size).max(lower));
            (start, end - start)
        } else if high {
            let start = start.clamp(lower, upper - min_size);
            let size = (size + delta).clamp(min_size, (upper - start).max(min_size));
            (start, size)
        } else {
            let size = size.clamp(min_size, upper - lower);
            (start.clamp(lower, (upper - size).max(lower)), size)
        }
    }

    pub fn move_window(&mut self, app: &str, dx: f32, dy: f32) -> bool {
        let Some(i) = self.idx(app) else { return false };
        if !self.list[i].movable {
            return false;
        }
        let is2d = self.data.get(&self.list[i].app).is_some_and(|d| d.is2d);
        let (w, h) = (self.list[i].w, self.list[i].h);
        let (x, y) = Self::clamp_in_desktop(
            is2d,
            w,
            h,
            self.list[i].x + dx,
            self.list[i].y + dy,
            self.margin_extension,
        );
        self.list[i].x = x;
        self.list[i].y = y;
        true
    }

    pub fn resize_window(
        &mut self,
        app: &str,
        orig: (f32, f32, f32, f32),
        edge: Edge,
        tdx: f32,
        tdy: f32,
        is2d: bool,
    ) -> bool {
        let Some(i) = self.idx(app) else { return false };
        if !is2d && !self.list[i].movable {
            return false;
        }
        let (x, y, w, h) = orig;
        if ![x, y, w, h, tdx, tdy].iter().all(|v| v.is_finite()) {
            return false;
        }
        let extra = self.margin_extension;
        let (left, bottom, xmin, xmax, ymin, ymax) = if is2d {
            let hw = PARENT2D.0 / 2.0 + extra / 0.926;
            let hh = PARENT2D.1 / 2.0;
            (x - w / 2.0, y - h / 2.0, -hw, hw, -hh, hh)
        } else {
            (x, y - h, -extra, BORDER_W + extra, BORDER_BOTTOM, CANVAS.1)
        };
        let (mw, mh) = match self.data.get(&self.list[i].app) {
            Some(d) if d.app != "ImageViewer" => (d.w.clamp(MIN_W, xmax - xmin), d.h.clamp(MIN_H, ymax - ymin)),
            _ => (MIN_W, MIN_H),
        };
        let (left, w) = Self::resize_axis(left, w, tdx, edge.left, edge.right, mw, xmin, xmax);
        let (bottom, h) = Self::resize_axis(bottom, h, tdy, edge.bottom, edge.top, mh, ymin, ymax);
        let (x, y) = if is2d {
            (left + w / 2.0, bottom + h / 2.0)
        } else {
            (left, bottom + h)
        };
        let win = &mut self.list[i];
        (win.x, win.y, win.w, win.h) = (x, y, w, h);
        true
    }

    pub fn close_app(&mut self, app: &str) {
        if self.is_app_open(app) {
            self.close(app);
        }
    }

    pub fn close_button(&mut self, app: &str) {
        if !self.get(app).is_some_and(|w| w.closeable) {
            return;
        }
        if app == "Webcam" {
            self.minify_app(app);
        } else {
            self.close_app(app);
        }
    }

    pub fn minimize(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.minimize_at(i);
        }
    }

    fn minimize_at(&mut self, i: usize) {
        self.maximized.remove(&self.list[i].id);
        self.list[i].state = State::Minimized;
        if self.list[i].task_button {
            self.sounds.push("SE_pirodown");
        }
    }

    pub fn toggle_desktop(&mut self) {
        let eligible = |w: &Window| w.task_button && !matches!(w.app.as_str(), "Webcam" | "WebcamMini");
        let hide = self.list.iter().any(|w| eligible(w) && w.state == State::Opened);
        for i in 0..self.list.len() {
            let w = &self.list[i];
            if !eligible(w) {
                continue;
            }
            match (hide, w.state) {
                (true, State::Opened) if w.closeable && w.kind == WinKind::Normal => self.minimize_at(i),
                (false, State::Minimized) => self.list[i].state = State::Opened,
                _ => {}
            }
        }
        if !hide {
            self.activate_first();
        }
    }

    pub fn cycle_task(&mut self, backwards: bool) {
        let mut tasks: Vec<_> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, w)| w.task_button && w.state != State::Closed)
            .collect();
        tasks.sort_unstable_by_key(|(_, w)| w.task_order);
        let count = self.list.len();
        if count == 0 {
            return;
        }
        let next = match tasks.iter().position(|(_, w)| w.active) {
            Some(i) if backwards => (i + count - 1) % count,
            Some(i) => (i + 1) % count,
            None if backwards => count - 1,
            None => 0,
        };
        if let Some(&(index, _)) = tasks.get(next) {
            self.touch_at(index);
        }
    }

    pub fn toggle_task_button(&mut self, id: u64) {
        let Some(i) = self.list.iter().position(|w| w.id == id && w.task_button) else {
            return;
        };
        if self.is_app_open("EndingDialog") && self.list[i].app != "EndingDialog" {
            return;
        }
        match self.list[i].state {
            State::Opened => self.minimize_at(i),
            State::Minimized => self.touch_at(i),
            State::Closed => {}
        }
    }

    pub fn minify_app(&mut self, app: &str) {
        if self.is_app_open(app) {
            self.minimize(app);
        }
    }

    pub fn pop(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.maximized.remove(&self.list[i].id);
            self.restore_at(i);
            if self.list[i].task_button {
                self.touch_at(i);
            }
        }
    }

    fn restore_at(&mut self, i: usize) {
        self.list[i].state = State::Opened;
        if self.list[i].task_button {
            self.sounds.push("SE_kari");
        }
    }

    pub fn uncloseable(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].closeable = false;
        }
    }

    pub fn closeable(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].closeable = true;
        }
    }

    pub fn unmovable(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].movable = false;
        }
    }

    pub fn clean_on_command(&mut self, is_2ch: bool, is_deai: bool) {
        let keep = |app: &str| {
            matches!(app, "Webcam" | "TaskManager" | "MediaPlayer")
                || (is_2ch && app == "Keijiban")
                || (is_deai && app == "Dinder")
        };
        let kill: Vec<String> = self
            .list
            .iter()
            .filter(|w| !keep(&w.app))
            .map(|w| w.app.clone())
            .collect();
        for a in kill {
            self.close(&a);
        }
    }

    pub fn clean_all(&mut self) {
        let all: Vec<String> = self.list.iter().map(|w| w.app.clone()).collect();
        for a in all {
            self.close(&a);
        }
    }

    pub fn clean(&mut self) {
        self.minify_app("Poketter");
        if !self.is_app_open("WebcamMini") {
            self.new_window("Webcam", true);
        }
    }

    pub fn open_basic_window(&mut self, horror: bool) {
        if !horror {
            self.new_window("TaskManager", false);
        }
        self.new_window("Webcam", false);
    }

    pub fn clean_on_load(&mut self, horror: bool) {
        self.clean_all();
        self.open_basic_window(horror);
    }

    pub fn random_position(w: f32, h: f32, roll: &mut dyn FnMut(u32) -> u32) -> (f32, f32) {
        Self::random_window_position(w, h, roll)
    }

    pub fn new_window_random(&mut self, app: &str, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        let Some(w) = self.new_window(app, false) else {
            return false;
        };
        let id = w.id;
        self.randomize_instance(id, roll);
        true
    }

    pub fn randomize_instance(&mut self, id: u64, roll: &mut dyn FnMut(u32) -> u32) {
        if let Some(w) = self.list.iter_mut().find(|w| w.id == id) {
            (w.x, w.y) = Self::random_position(w.w, w.h, roll);
        }
    }

    pub fn random_window_position(w: f32, h: f32, roll: &mut dyn FnMut(u32) -> u32) -> (f32, f32) {
        let x = roll(((BORDER_W - w).max(1.0)) as u32) as f32;
        let y = h + roll(((BORDER_H - h).max(1.0)) as u32) as f32;
        (x, y)
    }

    pub fn new_window_tagged(&mut self, app: &str, tag: &str, roll: &mut dyn FnMut(u32) -> u32) -> Option<&Window> {
        let window = self.new_window(app, false)?;
        let (id, w, h) = (window.id, window.w, window.h);
        let (x, y) = Self::random_window_position(w, h, roll);
        let last = self.list.iter_mut().find(|w| w.id == id)?;
        last.tag = Some(tag.to_string());
        last.x = x;
        last.y = y;
        Some(last)
    }

    pub fn crash_burst(&mut self, n: usize, roll: &mut dyn FnMut(u32) -> u32) -> usize {
        (0..n).filter(|_| self.new_window_random("CrashNakami", roll)).count()
    }

    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_keys_keep_geometry_and_task_buttons_independent() {
        let mut windows = Windows::new();
        let first = windows.new_window("ImageViewer", true).unwrap().clone();
        let second = windows.new_window("ImageViewer", true).unwrap().clone();
        let (a, b) = (first.input_key(), second.input_key());
        assert_eq!(a, format!("ImageViewer#{}", first.id));
        assert_ne!(a, b);
        assert_eq!(windows.get("ImageViewer").unwrap().id, first.id);
        let data = windows.app_info(&b).unwrap();
        assert_eq!(data.app, "ImageViewer");
        assert!(!data.only && !data.is2d);
        let orig = (second.x, second.y, second.w, second.h);
        assert_eq!(orig, (300., 780., 700., 480.));
        let frame = crate::scene::Rect {
            x: 242. + second.x,
            y: second.y - second.h,
            w: second.w,
            h: second.h,
        };
        let area = crate::scene::nakami_rect(&crate::scene::prefabs(), &second.app, frame).unwrap();
        assert_eq!((area.x, area.y, area.w, area.h), (550., 322., 680., 416.));

        assert!(windows.resize_window(&b, orig, edge(false, true, false, true), 80., -40., false));
        assert!(windows.move_window(&b, 10., 20.));
        let moved = windows.get(&b).unwrap();
        assert_eq!((moved.x, moved.y, moved.w, moved.h), (310., 800., 780., 520.));
        assert!(windows.reset_size(&b));
        assert_eq!(windows.get(&b).unwrap().w, 700.);
        windows.touched(&a);
        assert!(windows.is_app_active(&a));
        windows.maximize(&b);
        assert!(windows.is_maximized(second.id));
        assert!(!windows.is_maximized(first.id));
        assert!(windows.toggle_maximize(&b));
        let restored = windows.get(&b).unwrap();
        assert_eq!((restored.w, restored.h), (700., 480.));
        assert_eq!((restored.id, restored.task_order), (second.id, second.task_order));
        windows.minify_app(&b);
        assert!(!windows.is_app_open(&b));
        assert!(windows.is_app_open(&a));
        windows.toggle_task_button(second.id);
        assert!(windows.is_app_active(&b));
        windows.minimize(&a);
        windows.pop(&a);
        let unchanged = windows.get(&a).unwrap();
        assert!(unchanged.active);
        assert_eq!((unchanged.x, unchanged.y, unchanged.w, unchanged.h), orig);
    }

    #[test]
    fn viewer_resize_uses_frame_minimum_and_preserves_opposite_corner() {
        let mut windows = Windows::new();
        let first = windows.new_window("ImageViewer", false).unwrap().input_key();
        let second = windows.new_window("ImageViewer", false).unwrap().input_key();
        let orig = (300., 780., 700., 480.);
        let geometry = |w: &Window| (w.x, w.y, w.w, w.h);
        assert!(windows.resize_window(&second, orig, edge(false, true, false, true), -900., 900., false));
        assert_eq!(geometry(windows.get(&second).unwrap()), (300., 780., 120., 60.));
        assert_eq!(geometry(windows.get(&first).unwrap()), orig);
        assert!(windows.reset_size(&second));
        assert_eq!(geometry(windows.get(&second).unwrap()), orig);
        assert!(windows.resize_window("ImageViewer", orig, edge(true, false, true, false), 900., -900., false));
        assert_eq!(geometry(windows.get(&first).unwrap()), (880., 360., 120., 60.));
    }

    #[test]
    fn stale_viewer_keys_cannot_control_other_windows() {
        let mut windows = Windows::new();
        let other = windows.new_window("Jine", false).unwrap();
        assert_eq!(other.input_key(), "Jine");
        let wrong = format!("ImageViewer#{}", other.id);
        let a = windows.new_window("ImageViewer", true).unwrap().input_key();
        let b = windows.new_window("ImageViewer", true).unwrap().input_key();
        windows.uncloseable(&b);
        windows.close_button(&b);
        assert!(windows.is_app_open(&b));
        windows.closeable(&b);
        windows.close_button(&b);
        let c = windows.new_window("ImageViewer", true).unwrap().input_key();
        windows.take_sounds();
        for key in [wrong.as_str(), &b, "ImageViewer#", "ImageViewer#bad", "ImageViewer#01"] {
            assert!(windows.get(key).is_none());
            assert!(windows.app_info(key).is_none());
            windows.touched(key);
            windows.minify_app(key);
            windows.close(key);
            assert!(!windows.toggle_maximize(key));
            assert!(!windows.move_window(key, 10., 20.));
            assert!(!windows.reset_size(key));
        }
        assert!(windows.take_sounds().is_empty());
        assert!(windows.is_app_active(&c));
        assert!(windows.is_app_open(&a));
        assert!(windows.is_app_open("Jine"));
        windows.close_app(&a);
        assert_eq!(windows.get("ImageViewer").unwrap().input_key(), c);
    }

    #[test]
    fn opening_and_closing_raise_the_active_window() {
        let mut w = Windows::new();
        w.new_window("Webcam", false).unwrap();
        w.new_window("Jine", false).unwrap();
        assert_eq!(w.get("Jine").unwrap().order, FOREGROUND_ORDER);
        assert_eq!(w.get("Webcam").unwrap().order, MAX_ORDER);
        w.close("Jine");
        assert_eq!(w.get("Webcam").unwrap().order, FOREGROUND_ORDER);
    }

    #[test]
    fn opening_four_windows_lowers_every_background_layer() {
        let mut w = Windows::new();
        w.new_window("Webcam", false).unwrap();
        w.new_window("Jine", false).unwrap();
        w.new_window_compact("Asobu", false, false).unwrap();
        w.new_window_nointeractive("Poketter").unwrap();
        let layers = |w: &Windows| w.list().iter().map(|w| w.order).collect::<Vec<_>>();
        assert_eq!(layers(&w), [28, 29, 30, 40]);
        w.touched("Jine");
        assert_eq!(layers(&w), [28, 29, 30, 40]);
        assert!(w.is_app_active("Jine"));
    }

    #[test]
    fn closing_above_a_minimized_task_keeps_it_as_the_cycle_origin() {
        for (backwards, expected) in [(false, "TaskManager"), (true, "Webcam")] {
            let mut w = Windows::new();
            for app in ["Webcam", "Jine", "TaskManager"] {
                w.new_window(app, false).unwrap();
            }
            w.touched("Jine");
            w.minimize("Jine");
            w.new_window("Asobu", false).unwrap();
            w.close("Asobu");
            assert!(w.get("Jine").unwrap().active);
            assert!(!w.is_app_active("Jine"));
            assert_eq!(w.get("Jine").unwrap().order, FOREGROUND_ORDER);
            w.cycle_task(backwards);
            assert!(w.is_app_active(expected));
            assert_eq!(w.get("Jine").unwrap().state, State::Minimized);
        }
    }

    #[test]
    fn app_data_matches_assets() {
        let d = app_data();

        assert_eq!(d.len(), 84);
        assert_eq!(app_types().len(), 92);
        let w = &d["Webcam"];
        assert_eq!((w.w, w.h, w.only), (716.0, 508.0, true));
        for app in d.keys() {
            assert!(app_types().contains(app), "{app}");
        }
    }

    #[test]
    fn bank_and_broadcast_windows_keep_assets_rects() {
        let d = app_data();

        let b = &d["Bank"];
        assert_eq!((b.x, b.y, b.w, b.h), (353.0, 850.0, 740.0, 540.0));
        let s = &d["Broadcast"];
        assert_eq!((s.x, s.y, s.w, s.h), (48.0, 1030.0, 1346.0, 952.0));
        assert!(s.w < CANVAS.0 && s.h < CANVAS.1, "окно стрима не полноэкранное");
        let mut w = Windows::new();
        let b = w.new_window("Bank", false).unwrap();
        assert_eq!((b.x, b.y, b.w, b.h), (353.0, 850.0, 740.0, 540.0));
        let s = w.new_window("Broadcast", false).unwrap();
        assert_eq!((s.x, s.y, s.w, s.h), (48.0, 1030.0, 1346.0, 952.0));
    }

    #[test]
    fn manual_haishin_uses_fixed_live_generator_shell() {
        let mut windows = Windows::new();
        let w = windows.new_window("ManualHaishin", false).unwrap();
        assert_eq!((w.x, w.y, w.w, w.h), (0.0, 1080.0, 1440.0, 1130.0));
        assert!(!w.movable);
        assert!(w.closeable);
        assert!(!windows.move_window("ManualHaishin", 20.0, 20.0));
    }

    #[test]
    fn single_instance_windows_are_raised_not_duplicated() {
        let mut w = Windows::new();
        w.new_window("Webcam", true);
        w.new_window("Jine", true);
        w.new_window("Webcam", true);
        assert_eq!(w.count(), 2);
        assert_eq!(w.list().last().unwrap().app, "Webcam", "поднято наверх");
        assert!(w.is_app_active("Webcam") && !w.is_app_active("Jine"));
        assert_eq!(w.get("Webcam").unwrap().order, FOREGROUND_ORDER);
        assert!(w.get("Jine").unwrap().order <= MAX_ORDER);

        assert_eq!(w.take_sounds(), vec!["SE_kari", "SE_kari"]);
        assert!(w.new_window("NoSuchApp", true).is_none());

        w.new_window("MediaPlayer", true);
        w.new_window("MediaPlayer", true);
        assert_eq!(w.list().iter().filter(|x| x.app == "MediaPlayer").count(), 1);
    }

    #[test]
    fn maximize_toggles_and_restores() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let before = {
            let a = w.get("Asobu").unwrap();
            (a.x, a.y, a.w, a.h)
        };
        assert!(w.toggle_maximize("Asobu"));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y, a.w, a.h), (0.0, CANVAS.1, 1440.0, 1030.0));
        assert!(w.toggle_maximize("Asobu"));
        let a = w.get("Asobu").unwrap();
        assert_eq!(
            (a.x, a.y, a.w, a.h),
            (0.0, CANVAS.1, before.2, before.3),
            "размер возвращается, позиция остаётся"
        );
        assert!(!w.toggle_maximize("Nope"));
    }

    #[test]
    fn maximize_state_is_scoped_to_live_instances() {
        let mut windows = Windows::new();
        for app in ["Asobu", "Poketter"] {
            windows.new_window(app, false);
            windows.toggle_maximize(app);
            windows.close(app);
            assert!(windows.maximized.is_empty());
            windows.new_window(app, false);
            let d = &windows.data[app];
            let window = windows.get(app).unwrap();
            assert_eq!((window.x, window.y, window.w, window.h), (d.x, d.y, d.w, d.h));
            windows.toggle_maximize(app);
            assert_eq!(windows.get(app).unwrap().w, 1440.0);
            windows.close(app);
        }
        windows.new_window("CrashNakami", false);
        windows.new_window("CrashNakami", false);
        let first = windows.list()[0].id;
        windows.toggle_maximize("CrashNakami");
        assert!(windows.maximized.contains(&first));
        windows.toggle_maximize("CrashNakami");
        assert_eq!(windows.maximized.len(), 2);
        windows.clean_all();
        assert!(windows.maximized.is_empty());
    }

    #[test]
    fn maximize_restore_uses_initial_size_and_minimize_clears_state() {
        let mut windows = Windows::new();
        windows.new_window("Asobu", false);
        windows.toggle_maximize("Asobu");
        windows.reset_size("Asobu");
        windows.toggle_maximize("Asobu");
        assert!(windows.maximized.is_empty());
        assert_eq!(windows.take_sounds(), ["SE_kari", "SE_pirodown"]);
        windows.toggle_maximize("Asobu");
        windows.minimize("Asobu");
        windows.new_window("Asobu", false);
        windows.toggle_maximize("Asobu");
        assert_eq!(windows.get("Asobu").unwrap().w, 1440.0);
        assert_eq!(windows.maximized.len(), 1);
    }

    #[test]
    fn reused_random_and_tagged_windows_do_not_move_ending_dialog() {
        let mut windows = Windows::new();
        windows.new_window("Asobu", false);
        windows.new_window("EndingDialog", false);
        let dialog = windows.get("EndingDialog").unwrap().clone();
        windows.new_window_random("Asobu", &mut |_| 0);
        assert_eq!(windows.get("Asobu").unwrap().x, 0.0);
        windows.new_window_tagged("Asobu", "reuse", &mut |_| 0).unwrap();
        assert_eq!(windows.get("Asobu").unwrap().tag.as_deref(), Some("reuse"));
        let after = windows.get("EndingDialog").unwrap();
        assert_eq!(
            (after.x, after.y, after.tag.as_ref()),
            (dialog.x, dialog.y, dialog.tag.as_ref())
        );
        assert_eq!(windows.list().last().unwrap().app, "EndingDialog");
    }

    #[test]
    fn stored_maximized_window_reopens_with_app_geometry() {
        let mut windows = Windows::new();
        windows.new_window("Poketter", false);
        windows.toggle_maximize("Poketter");
        assert!(windows.store_window_in_storage("Poketter"));
        assert!(windows.maximized.is_empty());
        windows.new_window("Poketter", false);
        let d = &windows.data["Poketter"];
        let window = windows.get("Poketter").unwrap();
        assert_eq!((window.x, window.y, window.w, window.h), (d.x, d.y, d.w, d.h));
    }

    #[test]
    fn compact_window_minimize_and_restore_sounds_require_task_button() {
        for task_button in [false, true] {
            let mut windows = Windows::new();
            windows.new_window_compact("Poketter", true, task_button).unwrap();
            assert_eq!(windows.take_sounds(), ["SE_kari"]);
            windows.minimize("Poketter");
            windows.pop("Poketter");
            assert_eq!(windows.get("Poketter").unwrap().state, State::Opened);
            windows.minimize("Poketter");
            windows.touched("Poketter");
            assert!(windows.is_app_active("Poketter"));
            if task_button {
                assert_eq!(
                    windows.take_sounds(),
                    ["SE_pirodown", "SE_kari", "SE_pirodown", "SE_kari"]
                );
            } else {
                assert!(windows.take_sounds().is_empty());
            }
        }
    }

    #[test]
    fn switching_open_windows_is_silent_and_close_plays_once() {
        let mut windows = Windows::new();
        windows.new_window("Poketter", true).unwrap();
        windows.new_window("MediaPlayer", true).unwrap();
        assert_eq!(windows.take_sounds(), ["SE_kari"]);
        windows.cycle_task(false);
        assert!(windows.is_app_active("Poketter"));
        windows.touched("MediaPlayer");
        assert!(windows.take_sounds().is_empty());
        windows.close_app("MediaPlayer");
        windows.close_app("MediaPlayer");
        assert_eq!(windows.take_sounds(), ["SE_window_close"]);
    }

    #[test]
    fn touched_tagged_restores_minimized_instance() {
        let mut windows = Windows::new();
        let id = windows
            .new_window_tagged("CrashNakami", "first", &mut |_| 0)
            .unwrap()
            .id;
        windows.new_window_tagged("CrashNakami", "second", &mut |_| 0);
        windows.toggle_task_button(id);
        windows.touched_tagged("CrashNakami", "first");
        let window = windows.list().last().unwrap();
        assert_eq!(window.id, id);
        assert_eq!(window.state, State::Opened);
        assert!(window.active);
        assert_eq!(windows.take_sounds(), ["SE_pirodown", "SE_kari"]);
    }

    #[test]
    fn ordinary_drag_rounds_half_pixels_to_even() {
        let mut windows = Windows::new();
        windows.new_window("Asobu", false);
        assert!(windows.place_window("Asobu", 100.0, 1000.0));
        assert!(windows.move_window("Asobu", 0.5, 0.5));
        let win = windows.get("Asobu").unwrap();
        assert_eq!((win.x, win.y), (100.0, 1000.0));
        assert!(windows.move_window("Asobu", 1.5, -1.5));
        let win = windows.get("Asobu").unwrap();
        assert_eq!((win.x, win.y), (102.0, 998.0));
    }

    #[test]
    fn dragging_moves_only_movable_windows() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let (x0, y0) = {
            let a = w.get("Asobu").unwrap();
            (a.x, a.y)
        };
        assert!(w.move_window("Asobu", 10.0, -5.0));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y), (x0 + 10.0, y0 - 5.0));
        w.unmovable("Asobu");
        assert!(!w.move_window("Asobu", 1.0, 1.0), "UnMovable окно не двигается");
        assert!(!w.move_window("Nope", 1.0, 1.0));
    }

    fn edge(l: bool, r: bool, t: bool, b: bool) -> Edge {
        Edge {
            left: l,
            right: r,
            top: t,
            bottom: b,
        }
    }

    #[test]
    fn resize_keeps_opposite_edge_fixed() {
        let o = (100.0, 500.0, 300.0, 200.0);
        assert_eq!(
            edge(false, true, false, false).apply(o, 50.0, 7.0, false),
            (100.0, 500.0, 350.0, 200.0),
            "правый край: растёт ширина"
        );
        assert_eq!(
            edge(true, false, false, false).apply(o, -40.0, 0.0, false),
            (60.0, 500.0, 340.0, 200.0),
            "левый край сдвигает x, правый стоит"
        );
        assert_eq!(
            edge(false, false, true, false).apply(o, 0.0, 30.0, false),
            (100.0, 530.0, 300.0, 230.0),
            "верхний край вверх"
        );
        assert_eq!(
            edge(false, false, false, true).apply(o, 0.0, -30.0, false),
            (100.0, 500.0, 300.0, 230.0),
            "нижний край вниз: верх на месте"
        );
        let (x, y, w, h) = edge(true, false, true, false).apply(o, 10.0, 10.0, false);
        assert_eq!((x, y, w, h), (110.0, 510.0, 290.0, 210.0));
        assert_eq!((x + w, y - h), (400.0, 300.0), "правый нижний угол не сдвинулся");

        let o2 = (0.0, 0.0, 400.0, 200.0);
        assert_eq!(
            edge(false, true, false, false).apply(o2, 100.0, 0.0, true),
            (50.0, 0.0, 500.0, 200.0)
        );
        assert_eq!(
            edge(true, false, false, false).apply(o2, -100.0, 0.0, true),
            (-50.0, 0.0, 500.0, 200.0)
        );
        assert_eq!(
            edge(false, false, true, false).apply(o2, 0.0, 40.0, true),
            (0.0, 20.0, 400.0, 240.0)
        );
        assert_eq!(
            edge(false, false, false, true).apply(o2, 0.0, -40.0, true),
            (0.0, -20.0, 400.0, 240.0)
        );
    }

    #[test]
    fn resize_respects_minimum_size_and_fixed_edge() {
        let o = (100.0, 500.0, 300.0, 200.0);

        assert_eq!(
            edge(false, true, false, false).apply(o, -1000.0, 0.0, false),
            (100.0, 500.0, MIN_W, 200.0)
        );

        let (x, _, w, _) = edge(true, false, false, false).apply(o, 1000.0, 0.0, false);
        assert_eq!((x, w), (400.0 - MIN_W, MIN_W));

        let (_, y, _, h) = edge(false, false, true, false).apply(o, 0.0, -1000.0, false);
        assert_eq!((y, h), (300.0 + MIN_H, MIN_H));

        let (_, y, _, h) = edge(false, false, false, true).apply(o, 0.0, 1000.0, false);
        assert_eq!((y, h), (500.0, MIN_H));

        let (x, y, w, h) = edge(true, false, false, true).apply((0.0, 0.0, 400.0, 200.0), 1000.0, 1000.0, true);
        assert_eq!((w, h), (MIN_W, MIN_H));
        assert_eq!(
            (x + w / 2.0, y + h / 2.0),
            (200.0, 100.0),
            "правый верхний угол не сдвинулся"
        );

        assert_eq!(edge(false, true, false, false).apply(o, 0.0, 0.0, false), o);
    }

    #[test]
    fn touch_extension_only_reaches_outside_normal_windows() {
        let hit = |x, y| Edge::touch_extension(300.0, 200.0, x, y);
        assert_eq!(hit(-20.0, 100.0), Some(edge(true, false, false, false)));
        assert_eq!(hit(312.0, -12.0), Some(edge(false, true, false, true)));
        assert_eq!(hit(150.0, 215.0), Some(edge(false, false, true, false)));
        assert_eq!(hit(315.0, 215.0), None);
        assert_eq!(hit(8.0, 100.0), None);
        assert_eq!(Edge::hit(false, 300.0, 200.0, -20.0, 100.0), None);
    }

    #[test]
    fn resize_zones_follow_prefab_geometry() {
        let (w, h) = (300.0, 200.0);
        let hit = |x, y| Edge::hit(false, w, h, x, y);
        assert_eq!(hit(150.0, 100.0), None, "середина окна — не зона");
        assert_eq!(
            hit(w + 3.0, 100.0),
            Some(edge(false, true, false, false)),
            "правое ребро: 8 px по границе"
        );
        assert_eq!(hit(w + 6.0, 100.0), None);
        assert_eq!(hit(-3.0, 100.0), Some(edge(true, false, false, false)));
        assert_eq!(hit(150.0, h + 3.0), Some(edge(false, false, true, false)));
        assert_eq!(hit(150.0, -3.0), Some(edge(false, false, false, true)));
        assert_eq!(
            hit(w + 8.0, h + 8.0),
            Some(edge(false, true, true, false)),
            "угол 20×20 приоритетнее ребра"
        );
        assert_eq!(hit(-8.0, -8.0), Some(edge(true, false, false, true)));
        assert_eq!(hit(5.0, h - 5.0), Some(edge(true, false, true, false)));
        assert_eq!(hit(w - 5.0, 5.0), Some(edge(false, true, false, true)));

        let hit2 = |x, y| Edge::hit(true, w, h, x, y);
        assert_eq!(hit2(150.0, 100.0), None);
        assert_eq!(hit2(150.0, h + 15.0), Some(edge(false, false, true, false)));
        assert_eq!(hit2(w + 15.0, 100.0), Some(edge(false, true, false, false)));
        assert_eq!(hit2(w, h), Some(edge(false, true, true, false)));
        assert_eq!(hit2(0.0, 0.0), Some(edge(true, false, false, true)));
        assert_eq!(hit2(150.0, 20.0), Some(edge(false, false, false, true)));
    }

    #[test]
    fn resize_cursor_kinds() {
        assert_eq!(edge(true, false, false, false).cursor_kind(), 0);
        assert_eq!(edge(false, false, true, false).cursor_kind(), 1);
        assert_eq!(edge(true, false, false, true).cursor_kind(), 2);
        assert_eq!(edge(false, true, true, false).cursor_kind(), 2);
        assert_eq!(edge(true, false, true, false).cursor_kind(), 3);
        assert_eq!(edge(false, true, false, true).cursor_kind(), 3);
    }

    #[test]
    fn resize_window_updates_model_and_obeys_unmovable() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let o = {
            let a = w.get("Asobu").unwrap();
            (a.x, a.y, a.w, a.h)
        };
        assert!(w.resize_window("Asobu", o, edge(false, true, false, true), 20.0, -10.0, false));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y, a.w, a.h), (o.0, o.1, o.2 + 20.0, o.3 + 10.0));

        w.resize_window("Asobu", o, edge(false, true, false, true), 20.0, -10.0, false);
        assert_eq!(w.get("Asobu").unwrap().w, o.2 + 20.0);
        w.unmovable("Asobu");
        assert!(
            !w.resize_window("Asobu", o, edge(false, true, false, false), 5.0, 0.0, false),
            "UnMovable: обычное окно не растягивается"
        );
        assert!(
            w.resize_window("Asobu", o, edge(false, true, false, false), 5.0, 0.0, true),
            "2D-окно растягивается всегда"
        );
        assert!(!w.resize_window("Nope", o, edge(false, true, false, false), 5.0, 0.0, false));
    }

    #[test]
    fn resize_preserves_app_content_and_fixed_corner() {
        let mut windows = Windows::new();
        for app in [
            "Webcam",
            "Jine",
            "TaskManager",
            "Poketter",
            "Internet",
            "Asobu",
            "ControlPanel",
        ] {
            let is2d = windows.data[app].is2d;
            let (mw, mh) = (windows.data[app].w, windows.data[app].h);
            windows.new_window(app, false).unwrap();
            let orig = if is2d {
                (0.0, 0.0, 900.0, 800.0)
            } else {
                (100.0, 900.0, 900.0, 800.0)
            };
            for left in [true, false] {
                let delta = if left { 5000.0 } else { -5000.0 };
                assert!(windows.resize_window(app, orig, edge(left, !left, left, !left), delta, -delta, is2d));
                let w = windows.get(app).unwrap();
                assert_eq!((w.w, w.h), (mw, mh));
                let expected = match (is2d, left) {
                    (true, true) => (450.0 - mw / 2.0, mh / 2.0 - 400.0),
                    (true, false) => (mw / 2.0 - 450.0, 400.0 - mh / 2.0),
                    (false, true) => (1000.0 - mw, 100.0 + mh),
                    (false, false) => (100.0, 900.0),
                };
                assert_eq!((w.x, w.y), expected);
            }
        }
    }

    #[test]
    fn webcam_drag_stays_inside_visible_screen() {
        let mut windows = Windows::new();
        windows.new_window("Webcam", false).unwrap();
        windows.move_window("Webcam", 5000.0, 0.0);
        let webcam = windows.get("Webcam").unwrap();
        assert_eq!(webcam.x + webcam.w, BORDER_W);
    }

    #[test]
    fn dragging_clamps_window_inside_parent() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let (aw, ah) = {
            let a = w.get("Asobu").unwrap();
            (a.w, a.h)
        };
        assert!(w.move_window("Asobu", 5000.0, 5000.0));
        let a = w.get("Asobu").unwrap();
        assert_eq!(
            (a.x, a.y),
            (BORDER_W - aw, CANVAS.1),
            "правый/верхний предел: верх окна у верха экрана"
        );
        assert!(
            a.x + a.w <= BORDER_W + 0.01 && a.y <= CANVAS.1 + 0.01,
            "окно не уезжает за холст"
        );
        assert!(w.move_window("Asobu", -5000.0, -5000.0));
        let a = w.get("Asobu").unwrap();
        assert_eq!(
            (a.x, a.y),
            (0.0, ah + BORDER_BOTTOM),
            "левый/нижний предел: низ над панелью задач"
        );

        w.new_window("Poketter", false);
        assert!(w.move_window("Poketter", 9999.0, 9999.0));
        let p = w.get("Poketter").unwrap();
        let hw = (PARENT2D.0 - p.w) / 2.0;
        let hh = (PARENT2D.1 - p.h) / 2.0;
        assert_eq!((p.x, p.y), (hw, hh));

        assert!(p.x + p.w / 2.0 <= PARENT2D.0 / 2.0 + 0.51 && p.y + p.h / 2.0 <= PARENT2D.1 / 2.0 + 0.51);
        assert!(w.move_window("Poketter", -9999.0, -9999.0));
        let p = w.get("Poketter").unwrap();
        assert_eq!((p.x, p.y), (-hw, -hh));
        assert!(p.x - p.w / 2.0 >= -PARENT2D.0 / 2.0 - 0.51 && p.y - p.h / 2.0 >= -PARENT2D.1 / 2.0 - 0.51);

        for _ in 0..100 {
            w.move_window("Asobu", 50.0, 0.0);
        }
        assert_eq!(w.get("Asobu").unwrap().x, BORDER_W - aw);
    }

    #[test]
    fn dragging_normal_window_reaches_desktop_top() {
        let mut w = Windows::new();

        w.new_window("ControlPanel", false);
        assert_eq!(
            Windows::clamp_position(false, 680.0, 700.0, 337.0, 880.0),
            (337.0, 880.0),
            "стартовая позиция не должна прыгать при первом сдвиге"
        );
        assert!(w.move_window("ControlPanel", 0.0, 1.0));
        assert_eq!(
            w.get("ControlPanel").unwrap().y,
            881.0,
            "первый сдвиг не зажимает окно вниз"
        );

        assert!(w.move_window("ControlPanel", 0.0, 5000.0));
        let a = w.get("ControlPanel").unwrap();
        assert_eq!(a.y, CANVAS.1, "верх окна доезжает до верха десктопа");
        assert!(a.y > 380.0, "не застревает на старом пределе CANVAS.1 - h");
        assert!(a.y - a.h >= BORDER_BOTTOM - 0.01, "низ остаётся видимым");

        assert!(w.move_window("ControlPanel", 0.0, -5000.0));
        let a = w.get("ControlPanel").unwrap();
        assert_eq!(a.y, 700.0 + BORDER_BOTTOM, "вниз — до панели задач");
        assert!(
            (a.y - a.h - BORDER_BOTTOM).abs() < 0.01,
            "низ упирается в BORDER_BOTTOM"
        );
    }

    #[test]
    fn window_taller_than_desktop_clamps_sanely() {
        assert_eq!(
            Windows::clamp_position(false, 800.0, 1300.0, 100.0, 5000.0),
            (100.0, CANVAS.1)
        );
        assert_eq!(
            Windows::clamp_position(false, 800.0, 1300.0, 100.0, -5000.0),
            (100.0, CANVAS.1)
        );

        assert_eq!(
            Windows::clamp_position(false, 800.0, CANVAS.1, 100.0, 0.0),
            (100.0, CANVAS.1)
        );
    }

    #[test]
    fn topmost_hover_ignores_windows_under_another() {
        let rects = [
            (1280.0, 703.0, 400.0, 357.0),
            (969.0, 120.0, 574.0, 630.0),
            (500.0, 500.0, 200.0, 200.0),
        ];

        assert_eq!(topmost_containing(&rects, 1400.0, 800.0), Some(0));

        assert_eq!(topmost_containing(&rects, 1300.0, 600.0), Some(1));

        assert_eq!(topmost_containing(&rects, 600.0, 600.0), Some(2));

        assert_eq!(topmost_containing(&rects, 100.0, 400.0), None);

        assert_eq!(topmost_containing(&rects, 500.0, 500.0), Some(2));
        assert_eq!(topmost_containing(&rects, 1680.0, 1060.0), Some(0));
    }

    #[test]
    fn window2d_center_clamp_respects_fractional_bounds() {
        let hw = (PARENT2D.0 - 820.0) / 2.0;
        let hh = (PARENT2D.1 - 600.0) / 2.0;
        assert_eq!(Windows::clamp_position(true, 820.0, 600.0, 5000.0, 5000.0), (hw, hh));
        assert_eq!(
            Windows::clamp_position(true, 820.0, 600.0, -5000.0, -5000.0),
            (-hw, -hh)
        );
    }

    #[test]
    fn resizing_from_top_keeps_bottom_and_does_not_jump() {
        let mut w = Windows::new();
        w.new_window("ControlPanel", false);
        let o = (337.0, 880.0, 680.0, 700.0);

        assert!(w.resize_window("ControlPanel", o, edge(false, false, true, false), 0.0, 5000.0, false));
        let a = w.get("ControlPanel").unwrap();
        assert_eq!(a.y, CANVAS.1, "{a:?}");
        assert!((a.y - a.h - (o.1 - o.3)).abs() < 0.01, "нижний край не прыгает: {a:?}");

        assert!(w.resize_window("ControlPanel", o, edge(false, false, false, true), 0.0, -5000.0, false));
        let a = w.get("ControlPanel").unwrap();
        assert_eq!(a.y, o.1, "верхний край не прыгает: {a:?}");
        assert!((a.y - a.h - BORDER_BOTTOM).abs() < 0.01, "{a:?}");
    }

    #[test]
    fn resize_keeps_window_inside_parent() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let o = {
            let a = w.get("Asobu").unwrap();
            (a.x, a.y, a.w, a.h)
        };

        assert!(w.resize_window("Asobu", o, edge(true, false, false, false), -5000.0, 0.0, false));
        let a = w.get("Asobu").unwrap();
        assert_eq!(a.x, 0.0);
        assert!(a.x + a.w <= BORDER_W + 0.01, "{a:?}");

        assert!(w.resize_window("Asobu", o, edge(false, true, false, false), 5000.0, 0.0, false));
        let a = w.get("Asobu").unwrap();
        assert!((a.x + a.w - BORDER_W).abs() < 0.01, "{a:?}");

        assert!(w.resize_window("Asobu", o, edge(false, false, false, true), 0.0, -5000.0, false));
        let a = w.get("Asobu").unwrap();
        assert!(a.y - a.h >= -0.01, "{a:?}");

        assert!(w.resize_window("Asobu", o, edge(false, false, true, false), 0.0, 5000.0, false));
        let a = w.get("Asobu").unwrap();
        assert!(a.y <= 1080.0 + 0.01 && a.y - a.h >= -0.01, "{a:?}");

        w.new_window("Poketter", false);
        let o = {
            let p = w.get("Poketter").unwrap();
            (p.x, p.y, p.w, p.h)
        };
        assert!(w.resize_window("Poketter", o, edge(true, false, true, false), -5000.0, 5000.0, true));
        let p = w.get("Poketter").unwrap();
        assert!(
            p.x - p.w / 2.0 >= -PARENT2D.0 / 2.0 - 0.01 && p.y + p.h / 2.0 <= PARENT2D.1 / 2.0 + 0.01,
            "{p:?}"
        );
        assert!(p.w >= MIN_W && p.h >= MIN_H);
    }

    #[test]
    fn minimize_pop_and_close_rules() {
        let mut w = Windows::new();
        w.new_window("Poketter", false);
        w.new_window("Jine", false);
        w.minify_app("Jine");
        assert!(!w.is_app_open("Jine"));
        w.minify_app("Jine");
        assert_eq!(w.take_sounds(), vec!["SE_pirodown"]);
        w.touched("Jine");
        assert!(w.is_app_open("Jine"));
        assert_eq!(w.list().last().unwrap().app, "Jine");
        w.close_app("Poketter");
        assert!(w.get("Poketter").is_none());
        w.close_app("Poketter");
        assert!(w.take_sounds().contains(&"SE_window_close"));
        w.uncloseable("Jine");
        assert!(!w.get("Jine").unwrap().closeable);
        w.closeable("Jine");
        w.unmovable("Jine");
        assert!(w.get("Jine").unwrap().closeable && !w.get("Jine").unwrap().movable);
    }

    #[test]
    fn desktop_toggle_preserves_camera_and_restores_every_task_in_order() {
        let mut w = Windows::new();
        for app in ["Webcam", "Jine", "Poketter", "TaskManager"] {
            w.new_window(app, false).unwrap();
        }
        w.minimize("Jine");
        w.maximize("Poketter");
        let order: Vec<_> = w.list().iter().map(|w| w.id).collect();
        w.take_sounds();
        w.toggle_desktop();
        assert!(w.is_app_open("Webcam"));
        assert!(!w.is_app_active("Webcam"));
        assert!(w.get("Poketter").unwrap().active);
        assert_eq!(w.take_sounds(), ["SE_pirodown", "SE_pirodown"]);
        assert_eq!(w.list().iter().filter(|w| w.state == State::Minimized).count(), 3);
        w.toggle_desktop();
        assert!(w.take_sounds().is_empty());
        assert!(w.list().iter().all(|w| w.state == State::Opened));
        assert!(w.list().last().unwrap().active);
        assert_eq!(order, w.list().iter().map(|w| w.id).collect::<Vec<_>>());
    }

    #[test]
    fn desktop_toggle_skips_compact_task_without_minimize_button() {
        let mut windows = Windows::new();
        windows.new_window_compact("Asobu", false, true).unwrap();
        windows.toggle_desktop();
        assert!(windows.is_app_open("Asobu"));
        assert!(windows.take_sounds().is_empty());
    }

    #[test]
    fn desktop_toggle_skips_locked_windows_until_controls_are_enabled() {
        let mut windows = Windows::new();
        windows.new_window("Jine", false).unwrap();
        let id = windows.new_window("TaskManager", false).unwrap().id;
        windows.maximize("TaskManager");
        windows.uncloseable("TaskManager");
        windows.take_sounds();

        for expected in [vec!["SE_pirodown"], vec![]] {
            windows.toggle_desktop();
            assert!(windows.is_maximized(id));
            assert!(windows.is_app_open("TaskManager"));
            assert_eq!(windows.get("Jine").unwrap().state, State::Minimized);
            assert_eq!(windows.take_sounds(), expected);
        }

        windows.closeable("TaskManager");
        windows.toggle_desktop();
        assert!(!windows.is_maximized(id));
        assert_eq!(windows.get("TaskManager").unwrap().state, State::Minimized);
        assert_eq!(windows.take_sounds(), ["SE_pirodown"]);
        windows.toggle_desktop();
        assert!(windows.list().iter().all(|w| w.state == State::Opened));
    }

    #[test]
    fn cycle_tasks_uses_button_order_and_respects_modal_focus() {
        let mut w = Windows::new();
        w.cycle_task(true);
        for app in ["Webcam", "Jine", "TaskManager"] {
            w.new_window(app, false).unwrap();
        }
        w.minimize("Jine");
        w.new_window_compact("Asobu", false, false).unwrap();
        for (backwards, app) in [
            (false, "Webcam"),
            (true, "Webcam"),
            (false, "Jine"),
            (false, "TaskManager"),
            (false, "TaskManager"),
        ] {
            w.cycle_task(backwards);
            assert!(w.is_app_active(app), "{app}");
        }
        w.close("Asobu");
        w.cycle_task(false);
        assert!(w.is_app_active("Webcam"));
        w.cycle_task(true);
        assert!(w.is_app_active("TaskManager"));
        w.new_window("EndingDialog", false).unwrap();
        w.cycle_task(false);
        assert!(w.is_app_active("EndingDialog"));
    }

    #[test]
    fn background_task_minimize_preserves_focus_until_restore() {
        let mut windows = Windows::new();
        let camera = windows.new_window("Webcam", false).unwrap().id;
        let chat = windows.new_window("Jine", false).unwrap().id;
        let manager = windows.new_window("TaskManager", false).unwrap().id;
        let stack = |windows: &Windows| {
            windows
                .list()
                .iter()
                .map(|w| (w.id, w.order, w.active))
                .collect::<Vec<_>>()
        };
        let slots = |windows: &Windows| {
            let mut tasks: Vec<_> = windows.list().iter().map(|w| (w.task_order, w.id)).collect();
            tasks.sort_unstable();
            tasks
        };
        let original_slots = slots(&windows);
        for _ in 0..2 {
            windows.toggle_task_button(camera);
            assert_eq!(windows.get("Webcam").unwrap().state, State::Minimized);
            assert_eq!(
                stack(&windows),
                [(camera, 29, false), (chat, 30, false), (manager, 40, true)]
            );
            windows.toggle_task_button(camera);
            assert!(windows.is_app_active("Webcam"));
            assert_eq!(
                stack(&windows),
                [(chat, 29, false), (manager, 30, false), (camera, 40, true)]
            );
            assert_eq!(slots(&windows), original_slots);
            windows.touched("Jine");
            windows.touched("TaskManager");
            assert_eq!(windows.take_sounds(), ["SE_pirodown", "SE_kari"]);
        }
        windows.close("TaskManager");
        assert_eq!(stack(&windows), [(camera, 29, false), (chat, 40, true)]);
    }

    #[test]
    fn task_button_toggles_the_exact_window_and_restores_focus() {
        let mut windows = Windows::new();
        let first = windows.new_window("CrashNakami", false).unwrap().id;
        let second = windows.new_window("CrashNakami", false).unwrap().id;
        let hidden = windows.new_window_compact("Asobu", false, false).unwrap().id;
        windows.toggle_task_button(hidden);
        assert!(windows.is_app_active("Asobu"));

        windows.toggle_task_button(second);
        assert_eq!(windows.list()[0].state, State::Opened);
        assert_eq!(windows.list()[1].state, State::Minimized);
        windows.toggle_task_button(second);
        assert_eq!(windows.list().last().unwrap().id, second);
        assert!(windows.list().last().unwrap().active);
        windows.toggle_task_button(second);
        assert_eq!(windows.list().iter().find(|w| w.active).unwrap().id, second);
        assert!(!windows.is_app_active("Asobu"));
        assert_eq!(windows.list()[0].id, first);
        assert_eq!(windows.take_sounds(), ["SE_pirodown", "SE_kari", "SE_pirodown"]);
    }

    #[test]
    fn pop_raises_only_windows_with_task_buttons() {
        for button in [true, false] {
            let mut windows = Windows::new();
            windows.new_window_compact("Asobu", false, button).unwrap();
            windows.minimize("Asobu");
            windows.new_window("Jine", false).unwrap();
            windows.pop("Asobu");
            assert!(windows.is_app_open("Asobu"));
            assert_eq!(windows.is_app_active("Asobu"), button);
            assert_eq!(windows.is_app_active("Jine"), !button);
        }
    }

    #[test]
    fn locked_stream_ignores_close_button_until_script_closes_it() {
        for app in ["Broadcast", "LiveDark"] {
            let mut windows = Windows::new();
            windows.new_window(app, false).unwrap();
            windows.uncloseable(app);
            windows.close_button(app);
            assert!(windows.is_app_open(app));
            windows.close(app);
            assert!(windows.get(app).is_none());
        }
    }

    #[test]
    fn webcam_close_button_minimizes_and_keeps_window() {
        let mut w = Windows::new();
        w.new_window("Webcam", false);
        w.new_window("TaskManager", false);
        w.new_window("Jine", false);
        w.close_button("Webcam");
        let wc = w.get("Webcam").expect("окно веб-камеры остаётся в списке");
        assert_eq!(wc.state, State::Minimized);
        assert!(!w.is_app_open("Webcam"), "свёрнутая веб-камера не считается открытой");
        assert_eq!(w.count(), 3, "крестик не удаляет окно из панели задач");

        w.close_button("TaskManager");
        assert!(w.get("TaskManager").is_none());
        w.close_button("Jine");
        assert!(w.get("Jine").is_none());
    }

    #[test]
    fn clean_on_command_keeps_core_windows() {
        let mut w = Windows::new();
        for a in ["Webcam", "TaskManager", "Jine", "Poketter", "Keijiban", "Dinder"] {
            w.new_window(a, false);
        }
        w.clean_on_command(false, false);
        let left: Vec<_> = w.list().iter().map(|x| x.app.as_str()).collect();
        assert_eq!(left, vec!["Webcam", "TaskManager"]);
        let mut w = Windows::new();
        for a in ["Webcam", "Keijiban", "Dinder", "Jine"] {
            w.new_window(a, false);
        }
        w.clean_on_command(true, false);
        assert_eq!(
            w.list().iter().map(|x| x.app.as_str()).collect::<Vec<_>>(),
            vec!["Webcam", "Keijiban"]
        );
        w.new_window("Dinder", false);
        w.clean_on_command(false, true);
        assert_eq!(
            w.list().iter().map(|x| x.app.as_str()).collect::<Vec<_>>(),
            vec!["Webcam", "Dinder"]
        );
    }

    #[test]
    fn basic_clean_and_load() {
        let mut w = Windows::new();
        w.open_basic_window(false);
        assert_eq!(w.count(), 2);
        w.clean_on_load(true);
        assert_eq!(
            w.list().iter().map(|x| x.app.as_str()).collect::<Vec<_>>(),
            vec!["Webcam"]
        );
        w.new_window("Poketter", false);
        w.minify_app("Webcam");
        w.clean();
        assert!(!w.is_app_open("Poketter"));
        assert!(w.is_app_open("Webcam") || w.count() > 1);
        w.clean_all();
        assert_eq!(w.count(), 0);
    }

    #[test]
    fn random_position_stays_on_canvas_and_crash_burst_opens_many() {
        let (x, y) = Windows::random_position(512.0, 325.0, &mut |_| 0);
        assert_eq!((x, y), (0.0, 325.0));
        let (x, y) = Windows::random_position(512.0, 325.0, &mut |n| n - 1);
        assert_eq!((x, y), (BORDER_W - 512.0 - 1.0, CANVAS.1 - 1.0));
        let mut w = Windows::new();
        let mut seq = 7u32;
        let n = w.crash_burst(30, &mut |m| {
            seq = seq.wrapping_mul(1103515245).wrapping_add(12345);
            (seq >> 8) % m.max(1)
        });
        assert_eq!(n, 30);
        assert_eq!(
            w.list().iter().filter(|x| x.app == "CrashNakami").count(),
            30,
            "CrashNakami — не одиночное окно"
        );
        for c in w.list() {
            assert!(
                c.x >= 0.0 && c.x + c.w <= BORDER_W && c.y >= c.h && c.y <= CANVAS.1,
                "{c:?}"
            );
        }
        let distinct: std::collections::HashSet<(i32, i32)> =
            w.list().iter().map(|c| (c.x as i32, c.y as i32)).collect();
        assert!(distinct.len() > 20, "позиции случайны");
        assert_eq!(w.take_sounds().len(), 0, "без звука открытия");
    }

    #[test]
    fn ending_dialog_blocks_touch() {
        let mut w = Windows::new();
        w.new_window("Webcam", false);
        w.new_window("Jine", false);
        w.new_window("EndingDialog", false);
        w.touched("Webcam");
        assert_eq!(
            w.list().last().unwrap().app,
            "EndingDialog",
            "пока открыт EndingDialog остальные не поднимаются"
        );
        w.touched("EndingDialog");
        assert_eq!(w.list().last().unwrap().app, "EndingDialog");
    }

    #[test]
    fn compact_window_has_close_only_and_does_not_move() {
        let mut w = Windows::new();
        let c = w.new_window_compact("Asobu", false, false).expect("окно из Apps.asset");
        assert_eq!(c.kind, WinKind::Compact);
        assert!(c.closeable, "`Window_Compact` умеет закрываться");
        assert!(
            !c.movable,
            "`Window_Compact.UnMovable()` — пустой метод, края/хедер не двигают окно"
        );
        assert!(!c.task_button, "makeTaskButton: false");
        assert_eq!(w.take_sounds(), Vec::<&str>::new(), "playSe: false");

        w.new_window_compact("Asobu", true, true);
        assert_eq!(w.count(), 1);
        assert_eq!(
            w.take_sounds(),
            Vec::<&str>::new(),
            "повторное открытие — `Touched` без нового окна и без SE"
        );
        assert_eq!(w.get("Asobu").unwrap().kind, WinKind::Compact);
    }

    #[test]
    fn nointeractive_window_blocks_close_and_drag() {
        let mut w = Windows::new();
        let n = w
            .new_window_nointeractive("PillPuron_Horror")
            .expect("окно из Apps.asset");
        assert_eq!(n.kind, WinKind::NoInteractive);
        assert!(!n.closeable && !n.movable);
        assert!(n.task_button, "NewWindow_NoInteractive создаёт кнопку панели задач");
        assert_eq!(
            w.take_sounds(),
            vec!["SE_kari"],
            "NewWindow_NoInteractive всегда играет SE_kari"
        );
        assert!(
            !w.move_window("PillPuron_Horror", 10.0, 10.0),
            "UnMovable: сдвиг отклонён"
        );

        w.new_window_nointeractive("PillPuron_Horror");
        assert_eq!(w.count(), 2);
        assert!(w.list().iter().all(|x| x.kind == WinKind::NoInteractive));
    }

    #[test]
    fn cached_window_store_pops_each_once_like_horror_day3() {
        let mut store = CachedWindowStore::new(&vec!["ImageViewer"; 22]);
        assert_eq!(store.len(), 22);
        let mut opened = vec![];
        for eye in 1..=22 {
            let i = store.pop().expect("свободное окно");
            assert!(store.open(i, eye));
            assert_eq!(store.number(i), Some(eye));
            assert!(store.is_open(i));
            opened.push(i);
        }
        assert_eq!(store.pop(), None, "все 22 открыты — свободных нет");
        assert_eq!(store.open_count(), 22);

        assert!(store.close(opened[0]));
        assert!(!store.is_open(opened[0]));
        assert_eq!(store.open_count(), 21);
        assert_eq!(store.pop(), Some(opened[0]));
        assert!(store.open(opened[0], 99));
        assert_eq!(store.number(opened[0]), Some(99));
        assert!(!store.close(999));
        assert!(!store.open(999, 1));
    }

    #[test]
    fn window2d_storage_reopens_prepared_instances() {
        let mut w = Windows::new();
        for app in ["Poketter", "Jine", "EgosaResult"] {
            assert!(w.is_target_window(app), "{app} подготовлен в Window2DStorage");
        }
        assert!(!w.is_target_window("Asobu"));
        w.new_window("Poketter", false);
        assert_eq!(w.count(), 1);
        w.close("Poketter");
        assert_eq!(w.count(), 0, "как и оригинал, закрытое окно уходит из WindowList");
        assert!(w.was_stored("Poketter"), "экземпляр сохранён в Window2DStorage");
        assert!(w.take_sounds().contains(&"SE_window_close"));

        assert!(
            w.pick_window_from_storage("Poketter"),
            "PickWindowFromStorage нашёл окно"
        );
        w.new_window("Poketter", false);
        assert_eq!(w.count(), 1);
        assert!(!w.was_stored("Poketter"));

        w.new_window("Asobu", false);
        w.close("Asobu");
        assert!(!w.was_stored("Asobu"));

        w.new_window("Jine", false);
        assert!(w.store_window_in_storage("Jine"));
        assert_eq!(w.count(), 1, "осталось открытое Poketter");
        assert!(!w.is_app_open("Jine"));
        assert!(w.was_stored("Jine"));
        assert!(!w.store_window_in_storage("Asobu"));
    }

    #[test]
    fn resize_bounds_preserve_anchors_and_recover_offscreen_origins() {
        let mut windows = Windows::new();
        windows.new_window("Poketter", false).unwrap();
        let corner = edge(true, false, true, false);
        for extra in [0.0, 150.0] {
            windows.extend_desktop(extra);
            let orig = (0.0, 0.0, 800.0, 600.0);
            assert!(windows.resize_window("Poketter", orig, corner, -5000.0, 5000.0, true));
            let p = windows.get("Poketter").unwrap();
            assert!((p.x + p.w / 2.0 - 400.0).abs() < 0.001);
            assert!((p.y - p.h / 2.0 + 300.0).abs() < 0.001);
            assert!((p.x - p.w / 2.0 + PARENT2D.0 / 2.0 + extra / 0.926).abs() < 0.001);
            assert!((p.y + p.h / 2.0 - PARENT2D.1 / 2.0).abs() < 0.001);
        }
        windows.extend_desktop(0.0);
        windows.new_window("Asobu", false).unwrap();
        let orig = (-2000.0, 3000.0, 400.0, 300.0);
        assert!(windows.resize_window("Asobu", orig, corner, 0.0, 0.0, false));
        let w = windows.get("Asobu").unwrap();
        assert_eq!((w.x, w.y, w.w, w.h), (0.0, CANVAS.1, 578.0, 321.0));
    }

    #[test]
    fn maximize_2d_window_is_centered() {
        let mut w = Windows::new();
        w.new_window("Poketter", false);
        let o = {
            let p = w.get("Poketter").unwrap();
            (p.x, p.y, p.w, p.h)
        };
        assert!(w.toggle_maximize("Poketter"));
        let p = w.get("Poketter").unwrap();
        assert_eq!((p.x, p.y), (0.0, 0.0));
        assert_eq!((p.w, p.h), (1440.0, 1030.0));
        assert!(p.y + p.h / 2.0 <= PARENT2D.1 / 2.0 + 1.0, "верх окна не за экраном");
        assert!(w.toggle_maximize("Poketter"));
        let p = w.get("Poketter").unwrap();
        assert_eq!((p.x, p.y, p.w, p.h), (0.0, 0.0, o.2, o.3));
    }
}
