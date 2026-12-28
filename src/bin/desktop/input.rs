use super::{Manual, SRect, Viewport};
use macroquad::miniquad::{EventHandler, MouseButton, TouchPhase};
use macroquad::prelude::{get_char_pressed, is_key_pressed, KeyCode};
use needy::{scene, windows::Edge};

type Point = (f32, f32);

pub(super) fn load_history(
    view: &scene::LoadView,
    offsets: &mut [f32; 3],
    items: &mut Vec<scene::Item>,
    hits: &mut Vec<scene::ActionHit>,
    delta: impl Fn(&str, SRect) -> f32,
) {
    let rows = view.apply_scroll(offsets, items, hits);
    let old = *offsets;
    for (slot, row) in rows.into_iter().enumerate() {
        let Some(row) = row else { continue };
        if row.limit == 0.0 {
            continue;
        }
        let action = format!("ld:scroll:{slot}");
        offsets[slot] = (offsets[slot] - delta(&action, row.area)).clamp(0.0, row.limit);
        hits.insert(0, scene::ActionHit { action, rect: row.area });
    }
    if old != *offsets {
        view.apply_scroll(offsets, items, hits);
    }
}

fn list_motion(app: &str, last: Point, point: Point) -> f32 {
    if app.starts_with("ld:scroll:") {
        point.0 - last.0
    } else {
        last.1 - point.1
    }
}

pub(super) fn picture_area(items: &[scene::Item], view: &scene::PicView, scroll: &mut f32) -> Option<SRect> {
    let area = items
        .iter()
        .find(|i| i.path.ends_with("/ChooseFolderView/Viewport") || i.path.ends_with("/PictureVIew/Viewport"))?
        .rect;
    *scroll = scroll.clamp(0.0, scene::picture_scroll_limit(view, area));
    Some(area)
}

#[cfg(any(test, target_os = "android"))]
pub(super) fn wants_keyboard(windows: &needy::windows::Windows, jine_field: bool, blocked: bool) -> bool {
    !blocked
        && (windows.is_app_active("Login")
            || windows.is_app_active("ManualHaishin")
            || (jine_field && windows.is_app_active("Jine")))
}

#[cfg(any(test, target_os = "android"))]
pub(super) fn field_bottom(view: Viewport, hits: &[scene::ActionHit], selected: usize, dpi: f32) -> Option<i32> {
    let field = hits.iter().find(|h| {
        h.action == "input:focus" || h.action.strip_prefix("mh:sel:").and_then(|s| s.parse().ok()) == Some(selected)
    })?;
    Some((view.to_screen(0.0, field.rect.y - 12.0).1 * dpi).ceil() as i32)
}

#[cfg(target_os = "android")]
pub(super) fn position_keyboard(bottom: i32) {
    use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
    unsafe {
        let env = attach_jni_env();
        let activity = ACTIVITY;
        if env.is_null() || activity.is_null() {
            return;
        }
        let jni = &**env;
        let class = jni.GetObjectClass.unwrap()(env, activity);
        if !class.is_null() {
            let method = jni.GetMethodID.unwrap()(env, class, c"setFieldBottom".as_ptr(), c"(I)V".as_ptr());
            if !method.is_null() {
                jni.CallVoidMethod.unwrap()(env, activity, method, bottom);
            }
            jni.DeleteLocalRef.unwrap()(env, class);
        }
        if jni.ExceptionCheck.unwrap()(env) != 0 {
            jni.ExceptionClear.unwrap()(env);
        }
    }
}

struct Contact {
    id: u64,
    start: Point,
    last: Point,
    target: Target,
    moved: bool,
}

#[derive(Clone)]
enum Target {
    Tap,
    Window(String),
    WindowButton(String),
    Command,
    Drag(DragTarget),
    Edge(bool, String),
    OuterEdge(String),
    List(String, Option<u32>),
}

#[derive(Clone)]
enum DragTarget {
    Header(String),
    Resize(String),
    Slider(String),
}

#[derive(Default)]
pub(super) struct Frame {
    pub press: Option<Point>,
    pub drag: Option<Point>,
    pub touch: bool,
    pub extended_resize: bool,
    tap_action: Option<String>,
    drag_ended: bool,
    tap_after_drag: bool,
    scroll: Vec<(String, f32)>,
    pub(super) wheel_target: Option<String>,
}

impl Frame {
    pub(super) fn accepts_hit(&self, action: Option<&str>) -> bool {
        !self.touch || self.tap_action.as_deref() == action.filter(|a| window_button(a) || comment_id(a).is_some())
    }

    pub(super) fn slider_start(&self, capture: &mut Option<(String, SRect)>, action: &str, rect: SRect, x: f32) -> f32 {
        if !matches!(action, "cp:bgm" | "cp:se") || !self.press.is_some_and(|p| p.0 == x && rect.contains(p)) {
            return x;
        }
        *capture = (!self.drag_ended && (!self.touch || self.drag.is_some())).then(|| (action.into(), rect));
        if self.tap_after_drag {
            x
        } else {
            self.drag.map_or(x, |p| p.0)
        }
    }

    pub(super) fn slider_update(
        &self,
        capture: &mut Option<(String, SRect)>,
        point: Option<Point>,
        cp: Option<&mut super::Cp>,
    ) -> Option<&'static str> {
        let (action, rect) = capture.take()?;
        if self.press.is_some() && !self.tap_after_drag {
            return None;
        }
        let (x, _) = point?;
        let cp = cp?;
        let old = (cp.bgm, cp.se);
        super::cp_action(&action, rect, x, cp);
        let changed = (cp.bgm, cp.se) != old;
        let channel = if action == "cp:se" { "cp:se" } else { "cp:bgm" };
        if !self.drag_ended {
            *capture = Some((action, rect));
        }
        changed.then_some(channel)
    }

    fn finish_contact(&mut self, current: &mut Frame) {
        if self.press.is_none() && self.drag.is_none() {
            self.press = current.press;
            self.tap_action = current.tap_action.take();
            self.drag = current.drag;
            self.extended_resize = current.extended_resize;
            self.drag_ended = current.drag_ended;
        } else if self.drag_ended && self.press.is_none() && current.press.is_some() && current.drag.is_none() {
            self.press = current.press;
            self.tap_action = current.tap_action.take();
            self.tap_after_drag = true;
        }
        for (app, delta) in current.scroll.drain(..) {
            if let Some((_, dy)) = self.scroll.iter_mut().find(|(name, _)| *name == app) {
                *dy += delta;
            } else {
                self.scroll.push((app, delta));
            }
        }
        *current = Frame::default();
    }

    pub(super) fn delta(&self, app: &str) -> f32 {
        self.scroll
            .iter()
            .find(|(name, _)| name == app)
            .map_or(0.0, |(_, dy)| *dy)
    }
}

#[derive(Default)]
pub(super) struct PointerInput {
    shortcut_tap: Option<(Point, f64)>,
    overlay_active: bool,
    transform: Option<[f32; 4]>,
    suppress_mouse: bool,
    mouse: Option<Point>,
    mouse_path: Vec<(Point, bool)>,
    mouse_list: Option<Contact>,
    events: Vec<(TouchPhase, u64, Point)>,
    contact: Option<Contact>,
    regions: Vec<(SRect, Target)>,
    gallery_scroll: f32,
}

fn comment_id(action: &str) -> Option<u32> {
    action.strip_prefix("comment:")?.parse().ok()
}

fn window_button(action: &str) -> bool {
    action.starts_with("win:") && !action.starts_with("win:grab:")
}

impl PointerInput {
    pub(super) fn hold_shortcut(&mut self, point: Point, now: f64) {
        self.shortcut_tap = Some((point, now + 2.5));
    }

    pub(super) fn shortcut_point(&mut self, now: f64, enabled: bool) -> Option<Point> {
        let (point, until) = self.shortcut_tap?;
        if enabled && now < until && Self::target_at(&self.regions, point).is_none() {
            return Some(point);
        }
        self.shortcut_tap = None;
        None
    }

    pub(super) fn reset_slot(&mut self) {
        *self = Self {
            suppress_mouse: true,
            ..Self::default()
        };
    }

    pub(super) fn block_calendar_input(&mut self) -> Frame {
        self.window_minimized_event();
        Frame {
            touch: true,
            ..Frame::default()
        }
    }

    #[cfg(target_os = "android")]
    pub(super) fn discard_pending(&mut self, subscriber: usize) {
        macroquad::input::utils::repeat_all_miniquad_input(self, subscriber);
        self.window_minimized_event();
    }

    pub(super) fn next_frame(&mut self, subscriber: usize, view: Viewport, blocked: bool) -> Frame {
        macroquad::input::utils::repeat_all_miniquad_input(self, subscriber);
        self.prepare_regions(blocked);
        let dpi = macroquad::miniquad::window::dpi_scale();
        let target =
            if macroquad::prelude::mouse_wheel().1 != 0.0 && self.transform == Some([view.k, view.ox, view.oy, dpi]) {
                let (x, y) = macroquad::prelude::mouse_position();
                self.wheel_target(view.to_canvas(x, y))
            } else {
                None
            };
        let mut frame = self.project(view, dpi);
        frame.wheel_target = target;
        frame
    }

    fn wheel_target(&self, point: Point) -> Option<String> {
        match Self::target_at(&self.regions, point) {
            Some(Target::List(name, _)) => Some(name.clone()),
            _ => None,
        }
    }

    fn prepare_regions(&mut self, blocked: bool) {
        if self.overlay_active != blocked {
            self.shortcut_tap = None;
            self.overlay_active = blocked;
            self.mouse_list = None;
            self.contact = None;
            self.regions.clear();
        }
        if blocked {
            self.regions.clear();
        }
        if let Some(c) = &self.contact {
            let valid = match &c.target {
                Target::Tap => Self::target_at(&self.regions, c.start).is_none(),
                Target::Drag(DragTarget::Slider(action)) => {
                    matches!(
                        Self::target_at(&self.regions, c.start),
                        Some(Target::Drag(DragTarget::Slider(current))) if current == action
                    )
                }
                Target::Drag(DragTarget::Header(app)) => self
                    .regions
                    .iter()
                    .any(|(_, t)| matches!(t, Target::Drag(DragTarget::Header(name)) if name == app)),
                Target::Drag(DragTarget::Resize(app)) => self
                    .regions
                    .iter()
                    .any(|(_, t)| matches!(t, Target::Edge(_, name) if name == app)),
                Target::OuterEdge(app) => {
                    Self::target_at(&self.regions, c.start).is_none()
                        && Self::outer_edge_at(&self.regions, c.start) == Some(app.as_str())
                }
                Target::List(app, _) if !c.moved => {
                    matches!(Self::target_at(&self.regions, c.start), Some(Target::List(name, _)) if name == app)
                }
                Target::List(app, _) => self
                    .regions
                    .iter()
                    .any(|(_, t)| matches!(t, Target::List(name, _) if name == app)),
                Target::WindowButton(action) => {
                    matches!(
                        Self::target_at(&self.regions, c.start),
                        Some(Target::WindowButton(current)) if current == action
                    )
                }
                Target::Window(app) => {
                    matches!(Self::target_at(&self.regions, c.start), Some(Target::Window(current)) if current == app)
                }
                _ => true,
            };
            if !valid {
                self.contact = None;
            }
        }
    }

    fn project(&mut self, view: Viewport, dpi: f32) -> Frame {
        let transform = [view.k, view.ox, view.oy, dpi];
        if self.transform.replace(transform).is_some_and(|old| old != transform) {
            *self = Self {
                transform: Some(transform),
                overlay_active: self.overlay_active,
                gallery_scroll: self.gallery_scroll,
                suppress_mouse: true,
                ..Self::default()
            };
        }
        self.consume(|(x, y)| view.to_canvas(x / dpi, y / dpi))
    }

    pub(super) fn list(&mut self, rect: SRect, name: &str) {
        self.regions.push((rect, Target::List(name.into(), None)));
    }

    pub(super) fn gallery(
        &mut self,
        area: SRect,
        delta: f32,
        pics: &[(String, String)],
        items: &mut Vec<scene::Item>,
        hits: &mut Vec<scene::ActionHit>,
    ) {
        self.list(area, "Omake");
        let cols = (area.w / 284.0).floor().max(1.0) as usize;
        let limit = ((pics.len() + 1).div_ceil(cols) as f32 * 240.0 - area.h).max(0.0);
        self.gallery_scroll = (self.gallery_scroll - delta).clamp(0.0, limit);
        let dy = self.gallery_scroll;
        if dy == 0.0 {
            return;
        }
        let Some(image) = items.iter().find(|i| i.path.starts_with("omake/pic/")).cloned() else {
            return;
        };
        let Some(title) = items.iter().find(|i| i.path == "omake/pic_title").cloned() else {
            return;
        };
        items.retain_mut(|i| {
            if i.path.starts_with("omake/open_") {
                i.rect.y += dy;
                return i.rect.y + i.rect.h <= area.y + area.h;
            }
            !i.path.starts_with("omake/pic/") && i.path != "omake/pic_title"
        });
        let buttons = std::mem::take(hits);
        for (index, (id, file)) in pics.iter().enumerate() {
            let slot = index + 1;
            let x = area.x + (slot % cols) as f32 * 284.0;
            let y = area.y + area.h - (slot / cols + 1) as f32 * 240.0 + dy;
            let (rect, label) = scene::picture_cell(SRect {
                x,
                y,
                w: 284.0,
                h: 240.0,
            });
            if label.y < area.y || rect.y + rect.h > area.y + area.h {
                continue;
            }
            let mut img = image.clone();
            img.path = format!("omake/pic/{file}");
            img.rect = rect;
            if let scene::Kind::ImageFit { sprite: Some(s), .. } = &mut img.kind {
                s.png = format!("pics/{file}.png");
            }
            let mut caption = title.clone();
            caption.rect = label;
            if let scene::Kind::Text { text, .. } = &mut caption.kind {
                text.clone_from(id);
            }
            items.extend([img, caption]);
            hits.push(scene::ActionHit {
                rect,
                action: format!("omake:pic:{file}"),
            });
        }
        hits.extend(buttons.into_iter().filter(|h| !h.action.starts_with("omake:pic:")));
    }

    pub(super) fn reset_gallery(&mut self) {
        self.gallery_scroll = 0.0;
    }

    #[cfg(test)]
    pub(super) fn window(&mut self, app: &str, r: SRect, hits: &[scene::ActionHit], resize: Option<bool>) {
        self.window_area(app, r, hits, resize, None);
    }

    pub(super) fn window_area(
        &mut self,
        app: &str,
        r: SRect,
        hits: &[scene::ActionHit],
        resize: Option<bool>,
        area: Option<SRect>,
    ) {
        let list = scene::scrollable_page(app)
            || matches!(
                app,
                "MyPicture"
                    | "Jine"
                    | "Poketter"
                    | "Result"
                    | "App_Ending_Grand"
                    | "App_Ending_Netshut"
                    | "EgosaResult"
                    | "Keijiban"
            );
        self.regions.push((r, Target::Window(app.into())));
        if list {
            self.list(area.unwrap_or(r), app);
        }
        if let Some(is2d) = resize {
            self.regions.push((r, Target::Edge(is2d, app.into())));
        }
        for h in hits {
            if matches!(h.action.as_str(), "live:scroll" | "mh:scroll") {
                self.list(h.rect, app);
            }
            if h.action.starts_with("ld:scroll:") || h.action == "mh:keyscroll" {
                self.list(h.rect, &h.action);
            }
        }
        for h in hits {
            if !list && !h.action.contains(':') && needy::master::act_cached().find(&h.action).is_some() {
                self.regions.push((h.rect, Target::Command));
            }
            if let Some(id) = comment_id(&h.action) {
                self.regions.push((h.rect, Target::List(app.into(), Some(id))));
            }
            if h.action.starts_with("win:grab:") {
                self.regions
                    .push((h.rect, Target::Drag(DragTarget::Header(app.into()))));
            } else if matches!(h.action.as_str(), "cp:bgm" | "cp:se") {
                self.regions
                    .push((h.rect, Target::Drag(DragTarget::Slider(h.action.clone()))));
            }
        }
        for h in hits {
            if window_button(&h.action) {
                self.regions.push((h.rect, Target::WindowButton(h.action.clone())));
            }
        }
    }

    fn target_at(regions: &[(SRect, Target)], p: Point) -> Option<&Target> {
        regions.iter().rev().find_map(|(r, target)| {
            if let Target::Edge(is2d, app) = target {
                let sc = super::windows::window_scale(app, *is2d);
                Edge::hit(*is2d, r.w / sc, r.h / sc, (p.0 - r.x) / sc, (p.1 - r.y) / sc).map(|_| target)
            } else {
                r.contains(p).then_some(target)
            }
        })
    }

    fn outer_edge_at(regions: &[(SRect, Target)], p: Point) -> Option<&str> {
        regions.iter().rev().find_map(|(r, target)| {
            let Target::Edge(false, app) = target else { return None };
            Edge::touch_extension(r.w, r.h, p.0 - r.x, p.1 - r.y).map(|_| app.as_str())
        })
    }

    fn consume(&mut self, canvas: impl Fn(Point) -> Point) -> Frame {
        let mut frame = Frame::default();
        if self.contact.is_some() || self.events.iter().any(|(phase, _, _)| *phase == TouchPhase::Started) {
            self.suppress_mouse = true;
        } else if self.mouse.is_some() {
            self.suppress_mouse = false;
        }
        frame.touch = self.suppress_mouse;
        if frame.touch {
            self.mouse_list = None;
        } else {
            if self.mouse.is_some() {
                self.shortcut_tap = None;
            }
            frame.press = self.mouse.map(&canvas);
            if let Some(start) = frame.press {
                self.mouse_list = None;
                if let Some(target @ Target::List(app, _)) = Self::target_at(&self.regions, start) {
                    if matches!(app.as_str(), "Jine" | "Poketter") || app.starts_with("ld:scroll:") {
                        self.mouse_list = Some(Contact {
                            id: 0,
                            start,
                            last: start,
                            target: target.clone(),
                            moved: false,
                        });
                        frame.press = None;
                    }
                }
            }
            if let Some(mut c) = self.mouse_list.take() {
                if let Some(Target::List(app, _)) = Self::target_at(&self.regions, c.start) {
                    if matches!(&c.target, Target::List(original, _) if original == app) {
                        let mut ended = false;
                        let mut dy = 0.0;
                        for &(raw, up) in &self.mouse_path {
                            let p = canvas(raw);
                            c.moved |= (p.0 - c.start.0).hypot(p.1 - c.start.1) >= 10.0;
                            if c.moved {
                                dy += list_motion(app, c.last, p);
                                c.last = p;
                            }
                            if up {
                                ended = true;
                                break;
                            }
                        }
                        if dy != 0.0 {
                            frame.scroll.push((app.clone(), dy));
                        }
                        if !ended {
                            self.mouse_list = Some(c);
                        } else if !c.moved {
                            frame.press = Some(c.start);
                        }
                    }
                }
            }
        }
        self.mouse_path.clear();
        self.mouse = None;
        let mut completed = Frame {
            touch: frame.touch,
            ..Frame::default()
        };
        for (phase, id, raw) in self.events.drain(..) {
            let p = canvas(raw);
            if phase == TouchPhase::Started {
                if let Some(active) = &self.contact {
                    if active.id != id {
                        continue;
                    }
                    frame = Frame {
                        touch: true,
                        ..Frame::default()
                    };
                }
                self.shortcut_tap = None;
                let target = Self::target_at(&self.regions, p)
                    .map(|target| match target {
                        Target::Edge(_, app) => Target::Drag(DragTarget::Resize(app.clone())),
                        _ => target.clone(),
                    })
                    .unwrap_or_else(|| {
                        Self::outer_edge_at(&self.regions, p).map_or(Target::Tap, |app| Target::OuterEdge(app.into()))
                    });
                if matches!(target, Target::Drag(_) | Target::OuterEdge(_))
                    && (completed.press.is_some() || completed.drag.is_some())
                {
                    continue;
                }
                if matches!(target, Target::Drag(_) | Target::Command) {
                    frame.press = Some(p);
                }
                self.contact = Some(Contact {
                    id,
                    start: p,
                    last: p,
                    target,
                    moved: false,
                });
                continue;
            }
            let Some(c) = self.contact.as_mut().filter(|c| c.id == id) else {
                continue;
            };
            if phase == TouchPhase::Cancelled {
                self.contact = None;
                frame = Frame {
                    touch: true,
                    ..Frame::default()
                };
                continue;
            }
            c.moved |= (p.0 - c.start.0).hypot(p.1 - c.start.1) >= 10.0;
            if c.moved {
                if let Target::OuterEdge(app) = &c.target {
                    frame.press = Some(c.start);
                    frame.extended_resize = true;
                    c.target = Target::Drag(DragTarget::Resize(app.clone()));
                }
                if let Target::List(app, _) = &c.target {
                    let delta = list_motion(app, c.last, p);
                    if let Some((_, dy)) = frame.scroll.iter_mut().find(|(name, _)| name == app) {
                        *dy += delta;
                    } else {
                        frame.scroll.push((app.clone(), delta));
                    }
                }
                c.last = p;
            }
            if matches!(c.target, Target::Drag(_)) {
                c.last = p;
                frame.drag = Some(p);
            }
            if phase == TouchPhase::Ended {
                frame.drag_ended = frame.drag.is_some();
                if !c.moved && !matches!(c.target, Target::Drag(_) | Target::Command) {
                    if let Target::List(app, id) = &c.target {
                        if matches!(Self::target_at(&self.regions, c.start), Some(Target::List(name, _)) if name == app)
                        {
                            frame.press = Some(c.start);
                            frame.tap_action = id.map(|id| format!("comment:{id}"));
                        }
                    } else if let Target::WindowButton(action) = &c.target {
                        if matches!(
                            Self::target_at(&self.regions, c.start),
                            Some(Target::WindowButton(current)) if current == action
                        ) {
                            frame.press = Some(c.start);
                            frame.tap_action = Some(action.clone());
                        }
                    } else if let Target::Window(app) = &c.target {
                        if matches!(
                            Self::target_at(&self.regions, c.start),
                            Some(Target::Window(current)) if current == app
                        ) {
                            frame.press = Some(c.start);
                        }
                    } else if Self::target_at(&self.regions, c.start).is_none() {
                        frame.press.get_or_insert(c.start);
                    }
                }
                completed.finish_contact(&mut frame);
                self.contact = None;
            }
        }
        if let Some(c) = &self.contact {
            if matches!(c.target, Target::Drag(_)) {
                frame.drag = Some(c.last);
            }
        }
        self.regions.clear();
        completed.finish_contact(&mut frame);
        completed
    }
}

impl EventHandler for PointerInput {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            if self.mouse.is_none() {
                self.mouse_path.clear();
            }
            self.mouse.get_or_insert((x, y));
        }
    }

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        if self.mouse.is_some() || self.mouse_list.is_some() {
            self.mouse_path.push(((x, y), false));
        }
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            self.mouse_path.push(((x, y), true));
        }
    }

    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        self.events.push((phase, id, (x, y)));
    }

    fn window_minimized_event(&mut self) {
        *self = Self {
            suppress_mouse: true,
            gallery_scroll: self.gallery_scroll,
            ..Self::default()
        };
    }
}

pub(super) fn focus_field(action: &str) {
    if action == "input:focus" || action.starts_with("mh:sel:") {
        #[cfg(target_os = "android")]
        super::SOFT_KB.store(true, std::sync::atomic::Ordering::Relaxed);
        #[cfg(target_os = "android")]
        macroquad::miniquad::window::show_keyboard(true);
    }
}

fn edit(text: &mut String, c: char) {
    if c == '\u{8}' {
        text.pop();
    } else if !c.is_control() {
        text.push(c);
    }
}

pub(super) fn read_text(text: &mut String) {
    while let Some(c) = get_char_pressed() {
        edit(text, c);
    }
}

pub(super) fn discard_text() {
    while get_char_pressed().is_some() {}
}

fn manual_edit(mh: &mut Manual, c: char) {
    if c == '\u{8}' {
        if mh.text_mut().pop().is_none() {
            mh.delete_item();
        }
    } else {
        edit(mh.text_mut(), c);
    }
}

fn manual_batch(mh: &mut Manual, tick: u64, chars: impl Iterator<Item = char>, backspace: bool) -> bool {
    let mut received = false;
    for c in chars {
        received |= c == '\u{8}';
        if mh.editor_ready(tick) {
            manual_edit(mh, c);
        }
    }
    if mh.editor_ready(tick) && backspace && !received {
        manual_edit(mh, '\u{8}');
    }
    mh.editor_ready(tick)
}

pub(super) fn manual_keys(mh: &mut Manual, tick: u64) {
    if !manual_batch(
        mh,
        tick,
        std::iter::from_fn(get_char_pressed),
        is_key_pressed(KeyCode::Backspace),
    ) {
        return;
    }
    if is_key_pressed(KeyCode::Delete) {
        mh.delete_item();
    }
    if !mh.editor_ready(tick) {
        return;
    }
    if is_key_pressed(KeyCode::Up) {
        mh.act("mh:up", tick);
    }
    if is_key_pressed(KeyCode::Down) {
        mh.act("mh:down", tick);
    }
    if is_key_pressed(KeyCode::Enter) {
        mh.act("mh:enter", tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_tracks_active_editor_and_overlay() {
        for app in ["Login", "ManualHaishin"] {
            let mut windows = needy::windows::Windows::new();
            windows.new_window(app, false);
            assert!(wants_keyboard(&windows, false, false));
            assert!(!wants_keyboard(&windows, false, true));
            windows.new_window("Webcam", false);
            assert!(windows.is_app_open(app));
            assert!(!wants_keyboard(&windows, false, false));
            windows.touched(app);
            assert!(wants_keyboard(&windows, false, false));
            windows.minimize(app);
            assert!(!wants_keyboard(&windows, false, false));
        }
    }

    #[test]
    fn keyboard_dismisses_after_jine_submission_or_window_switch() {
        let mut windows = needy::windows::Windows::new();
        windows.new_window("Jine", false);
        assert!(wants_keyboard(&windows, true, false));
        assert!(!wants_keyboard(&windows, false, false));
        assert!(!wants_keyboard(&windows, true, true));
        windows.new_window("Webcam", false);
        assert!(!wants_keyboard(&windows, true, false));
        windows.touched("Jine");
        assert!(wants_keyboard(&windows, true, false));
    }

    #[test]
    fn outer_edge_waits_for_motion_and_keeps_taps() {
        let mut input = PointerInput::default();
        for dx in [3.0, 20.0] {
            input.window("Jine", AREA, &[], Some(false));
            input.touch_event(TouchPhase::Started, 1, 215.0, 100.0);
            assert_eq!(input.consume(|p| p).press, None);
            input.touch_event(TouchPhase::Ended, 1, 215.0 + dx, 100.0);
            let frame = input.consume(|p| p);
            assert_eq!(frame.press, Some((215.0, 100.0)));
            assert_eq!(frame.extended_resize, dx >= 10.0);
            assert_eq!(frame.drag, (dx >= 10.0).then_some((235.0, 100.0)));
        }
    }

    #[test]
    fn pending_outer_resize_requires_the_original_uncovered_window() {
        for current in [Some("Jine"), Some("Poketter"), Some("covered"), None] {
            let mut input = PointerInput::default();
            input.window("Jine", AREA, &[], Some(false));
            input.touch_event(TouchPhase::Started, 0, 215., 100.);
            assert_eq!(input.take_press(), None);
            match current {
                Some("covered") => {
                    input.window("Jine", AREA, &[], Some(false));
                    input.window("Poketter", SRect { x: 150., ..AREA }, &[], None);
                }
                Some(app) => input.window(app, AREA, &[], Some(false)),
                None => {}
            }
            input.prepare_regions(false);
            input.touch_event(TouchPhase::Ended, 0, 235., 100.);
            let frame = input.consume(|p| p);
            let valid = current == Some("Jine");
            assert_eq!(frame.extended_resize, valid, "{current:?}");
            assert_eq!(frame.press, valid.then_some((215., 100.)));
            assert_eq!(frame.drag, valid.then_some((235., 100.)));
        }
    }

    #[test]
    fn outer_edge_yields_to_another_windows_scroll_and_header() {
        for grab in [false, true] {
            let mut input = PointerInput::default();
            let rect = SRect { x: 150.0, ..AREA };
            let header = scene::ActionHit {
                action: "win:grab:Jine".into(),
                rect,
            };
            input.window(
                "Jine",
                rect,
                if grab { std::slice::from_ref(&header) } else { &[] },
                Some(false),
            );
            input.window("Poketter", AREA, &[], Some(false));
            input.touch_event(TouchPhase::Started, 1, 215.0, 100.0);
            input.touch_event(TouchPhase::Moved, 1, 215.0, 140.0);
            let frame = input.consume(|p| p);
            assert!(!frame.extended_resize);
            assert_eq!(frame.drag.is_some(), grab);
            assert_eq!(frame.delta("Jine"), if grab { 0.0 } else { -40.0 });
        }
    }

    #[test]
    fn ime_batch_preserves_unicode_and_delete_order() {
        let mut text = String::new();
        for c in "Привет🌸あ\u{8}\u{8}!\n".chars() {
            edit(&mut text, c);
        }
        assert_eq!(text, "Привет!");
    }

    #[test]
    fn ime_backspaces_apply_before_the_next_commit_in_one_frame() {
        let mut text = String::from("Я");
        for c in "🌸\u{8}あ🚀\u{8}\u{8}界".chars() {
            edit(&mut text, c);
        }
        assert_eq!(text, "Я界");
    }

    #[test]
    fn manual_ime_backspace_removes_empty_row_like_keyboard() {
        let mut mh = Manual::default();
        mh.text_mut().push_str("first");
        mh.enter();
        mh.text_mut().push('🌸');
        manual_edit(&mut mh, '\u{8}');
        assert_eq!(mh.fields.len(), 2);
        assert_eq!(mh.selected, 1);
        assert!(mh.field().text.is_empty());
        manual_edit(&mut mh, '\u{8}');
        assert_eq!(mh.fields.len(), 1);
        assert_eq!(mh.selected, 0);
        assert_eq!(mh.field().text, "first");
    }

    #[test]
    fn manual_ime_batch_waits_for_previous_row_after_delete() {
        let mut mh = Manual::default();
        mh.text_mut().push_str("Я");
        mh.enter();
        assert!(!manual_batch(&mut mh, 12, "🌸\u{8}\u{8}界".chars(), false));
        assert_eq!(mh.fields.len(), 1);
        assert_eq!(mh.field().text, "Я");
        assert!(!manual_batch(&mut mh, 71, "x".chars(), true));
        assert!(manual_batch(&mut mh, 72, "界".chars(), false));
        assert_eq!(mh.field().text, "Я界");
        assert!(manual_batch(&mut mh, 73, "\u{8}".chars(), true));
        assert_eq!(mh.field().text, "Я");
        manual_batch(&mut mh, 74, "\u{8}\u{8}!\n".chars(), false);
        assert_eq!(mh.fields.len(), 1);
        assert_eq!(mh.selected, 0);
        assert_eq!(mh.field().text, "!");
    }

    #[test]
    fn manual_keyboard_deletion_waits_until_click_or_deadline() {
        let mut mh = Manual::default();
        mh.act("mh:t=first", 1);
        mh.act("mh:enter", 2);
        mh.act("mh:t=second", 3);
        mh.act("mh:enter", 4);
        assert!(!manual_batch(&mut mh, 10, "".chars(), true));
        assert_eq!(mh.view(69, &Default::default()).selected, usize::MAX);
        assert_eq!(mh.view(70, &Default::default()).selected, 1);
        mh.act("mh:enter", 71);
        mh.act("mh:del", 72);
        mh.act("mh:sel:0", 73);
        assert!(manual_batch(&mut mh, 74, "!".chars(), false));
        assert_eq!(mh.view(132, &Default::default()).selected, 0);
        assert_eq!(mh.field().text, "first!");
    }

    impl PointerInput {
        fn take_press(&mut self) -> Option<Point> {
            self.consume(|p| p).press
        }
    }

    const AREA: SRect = SRect {
        x: 0.0,
        y: 0.0,
        w: 200.0,
        h: 200.0,
    };

    fn broadcast(input: &mut PointerInput, id: u32) {
        input.window(
            "Broadcast",
            AREA,
            &[
                scene::ActionHit {
                    action: "live:scroll".into(),
                    rect: AREA,
                },
                scene::ActionHit {
                    action: format!("comment:{id}"),
                    rect: SRect { h: 80., ..AREA },
                },
            ],
            None,
        );
    }

    #[test]
    fn wheel_only_reaches_the_topmost_visible_list() {
        let mut input = PointerInput::default();
        input.window("Jine", AREA, &[], None);
        input.window(
            "LoadData",
            AREA,
            &[scene::ActionHit {
                action: "ld:scroll:2".into(),
                rect: SRect { w: 60., ..AREA },
            }],
            None,
        );
        assert_eq!(input.wheel_target((50., 50.)).as_deref(), Some("ld:scroll:2"));
        assert_eq!(input.wheel_target((80., 50.)), None);
        input.window("Poketter", AREA, &[], None);
        assert_eq!(input.wheel_target((50., 50.)).as_deref(), Some("Poketter"));
        input.prepare_regions(true);
        assert_eq!(input.wheel_target((50., 50.)), None);
    }

    #[test]
    fn ideon_page_swipe_and_wheel_stop_at_the_front_window() {
        let mut input = PointerInput::default();
        input.window("Ideon_news", AREA, &[], None);
        input.window("Ideon_hutaba", AREA, &[], None);
        assert_eq!(input.wheel_target((50., 50.)).as_deref(), Some("Ideon_hutaba"));
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        input.touch_event(TouchPhase::Ended, 1, 50., 120.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, None);
        assert_eq!(frame.delta("Ideon_hutaba"), -70.);
        assert_eq!(frame.delta("Ideon_news"), 0.);
    }

    #[test]
    fn adapted_load_history_routes_each_drag_and_scrolled_day_one_click() {
        let prefabs = scene::prefabs();
        let app = &needy::windows::app_data()["LoadData"];
        let rect = SRect {
            x: 300.,
            y: 180.,
            w: app.w * 1.2,
            h: app.h * 1.2,
        };
        let load = scene::LoadView {
            slots: std::array::from_fn(|_| ((1..=7).rev().collect(), true)),
        };
        let view = super::super::viewport_for(1600., 720.);
        let mut input = PointerInput::default();
        let mut offsets = [0.; 3];
        let layout = |input: &mut PointerInput, offsets: &mut [f32; 3], frame: &Frame| {
            let (mut items, mut hits) = scene::window_layout_dyn(
                &prefabs,
                "LoadData",
                "",
                rect,
                &|_| None,
                &scene::Dyn {
                    load: Some(&load),
                    ..Default::default()
                },
            );
            load_history(&load, offsets, &mut items, &mut hits, |name, _| frame.delta(name));
            scene::clip_window_hits(&items, &mut hits);
            super::super::adapt_header(rect, &mut items, &mut hits);
            for h in hits.iter_mut().filter(|h| h.action.starts_with("win:")) {
                h.action.push_str(":LoadData");
            }
            input.window("LoadData", rect, &hits, Some(app.is2d));
            hits.retain(|h| !h.action.starts_with("ld:scroll:"));
            (items, hits)
        };
        let (mut items, mut hits) = layout(&mut input, &mut offsets, &Frame::default());
        for slot in [1, 0, 2] {
            let action = format!("ld:load:{}:1", slot + 1);
            let target = format!("ld:scroll:{slot}");
            let scroll = items
                .iter()
                .filter(|i| i.path.ends_with("/Scroll View"))
                .nth(slot)
                .unwrap();
            let icon_path = format!("{}/Viewport/load/day1", scroll.path);
            let row = scroll.rect;
            assert!(!hits.iter().any(|h| h.action == action));
            for _ in 0..4 {
                let start = (row.x + row.w * 0.85, row.y + row.h * 0.5);
                assert_eq!(input.wheel_target(start).as_ref(), Some(&target));
                let (x, y) = view.to_screen(start.0, start.1);
                let (end, _) = view.to_screen(row.x + row.w * 0.15, start.1);
                input.mouse_button_down_event(MouseButton::Left, x, y);
                input.mouse_button_up_event(MouseButton::Left, end, y);
                let frame = input.project(view, 1.);
                assert_eq!(frame.press, None);
                let before = offsets;
                (items, hits) = layout(&mut input, &mut offsets, &frame);
                assert!(offsets[slot] > before[slot]);
                for other in (0..3).filter(|&i| i != slot) {
                    assert_eq!(offsets[other], before[other]);
                }
                if hits.iter().any(|h| h.action == action) {
                    break;
                }
            }
            let icon = items.iter().find(|i| i.path == icon_path).unwrap().rect;
            let (x, y) = view.to_screen(icon.x + icon.w / 2., icon.y + icon.h / 2.);
            input.mouse_button_down_event(MouseButton::Left, x, y);
            input.mouse_button_up_event(MouseButton::Left, x, y);
            let click = input.project(view, 1.);
            (items, hits) = layout(&mut input, &mut offsets, &click);
            let point = click.press.unwrap();
            assert!(rect.contains(point));
            let hit = hits.iter().rfind(|h| h.rect.contains(point)).unwrap();
            assert_eq!(hit.action, action);
            assert!(click.accepts_hit(Some(&hit.action)));
        }
    }

    #[test]
    fn load_row_swipes_and_mouse_drags_do_not_trigger_a_save() {
        let name = "ld:scroll:1";
        for touch in [false, true] {
            let mut input = PointerInput::default();
            input.window(
                "LoadData",
                AREA,
                &[scene::ActionHit {
                    action: name.into(),
                    rect: AREA,
                }],
                None,
            );
            if touch {
                input.touch_event(TouchPhase::Started, 1, 80., 50.);
                input.touch_event(TouchPhase::Ended, 1, 20., 40.);
            } else {
                input.mouse_button_down_event(MouseButton::Left, 80., 50.);
                input.mouse_button_up_event(MouseButton::Left, 20., 40.);
            }
            let frame = input.consume(|p| p);
            assert_eq!(frame.press, None);
            assert_eq!(frame.delta(name), -60.);
            assert_eq!(frame.delta("ld:scroll:0"), 0.);
        }
    }

    #[test]
    fn manual_key_list_scroll_does_not_move_the_editor() {
        let mut input = PointerInput::default();
        let area = SRect {
            x: 0.,
            y: 0.,
            w: 200.,
            h: 100.,
        };
        input.window(
            "ManualHaishin",
            area,
            &[
                scene::ActionHit {
                    action: "mh:keyscroll".into(),
                    rect: SRect { w: 100., ..area },
                },
                scene::ActionHit {
                    action: "mh:scroll".into(),
                    rect: SRect {
                        x: 100.,
                        w: 100.,
                        ..area
                    },
                },
            ],
            None,
        );
        assert_eq!(input.wheel_target((50., 20.)).as_deref(), Some("mh:keyscroll"));
        input.touch_event(TouchPhase::Started, 1, 50., 20.);
        input.touch_event(TouchPhase::Ended, 1, 50., 80.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.delta("mh:keyscroll"), -60.);
        assert_eq!(frame.delta("ManualHaishin"), 0.);
        assert!(frame.press.is_none());
    }

    #[test]
    fn manual_swipe_is_limited_to_input_scroll() {
        for x in [50., 150.] {
            let mut input = PointerInput::default();
            let area = SRect {
                x: 0.,
                y: 0.,
                w: 100.,
                h: 100.,
            };
            input.window(
                "ManualHaishin",
                SRect { w: 200., ..area },
                &[
                    scene::ActionHit {
                        action: "mh:scroll".into(),
                        rect: area,
                    },
                    scene::ActionHit {
                        action: "mh:sel:1".into(),
                        rect: area,
                    },
                ],
                None,
            );
            input.touch_event(TouchPhase::Started, 1, x, 50.);
            input.touch_event(TouchPhase::Ended, 1, x, 20.);
            let frame = input.consume(|p| p);
            assert_eq!(frame.delta("ManualHaishin"), if x == 50. { 30. } else { 0. });
        }
    }

    #[test]
    fn broadcast_tap_rejects_replaced_comment_and_overlay() {
        let mut input = PointerInput::default();
        broadcast(&mut input, 7);
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        assert!(input.consume(|p| p).press.is_none());
        broadcast(&mut input, 8);
        input.prepare_regions(false);
        input.touch_event(TouchPhase::Ended, 1, 50., 51.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((50., 50.)));
        assert!(frame.accepts_hit(Some("comment:7")));
        assert!(!frame.accepts_hit(Some("comment:8")));
        assert!(!frame.accepts_hit(Some("win:close:Jine")));
        assert!(!frame.accepts_hit(None));
        assert!(Frame::default().accepts_hit(Some("comment:8")));
    }

    #[test]
    fn broadcast_comment_swipe_respects_foreground_window() {
        for covered in [false, true] {
            let mut input = PointerInput::default();
            broadcast(&mut input, 7);
            if covered {
                input.window("Jine", AREA, &[], None);
            }
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            input.touch_event(TouchPhase::Ended, 1, 50., 20.);
            let frame = input.consume(|p| p);
            assert!(frame.press.is_none());
            assert_eq!(frame.delta("Broadcast"), if covered { 0. } else { 30. });
            assert_eq!(frame.delta("Jine"), if covered { 30. } else { 0. });
        }
    }

    #[test]
    fn slider_short_touch_uses_release_without_losing_hit_or_repeating() {
        let view = super::super::viewport_for(2400., 1080.);
        for (end, expected) in [(50., 25), (160., 80), (260., 100)] {
            let mut input = PointerInput::default();
            let mut capture = None;
            let mut cp = super::super::Cp {
                bgm: 0,
                se: 17,
                lang: 0,
                res: 0,
            };
            input.window(
                "ControlPanel",
                AREA,
                &[scene::ActionHit {
                    rect: AREA,
                    action: "cp:bgm".into(),
                }],
                None,
            );
            let (x, y) = view.to_screen(50., 80.);
            input.mouse_button_down_event(MouseButton::Left, x * 2., y * 2.);
            input.touch_event(TouchPhase::Started, 0, x * 2., y * 2.);
            let (x, y) = view.to_screen(end, 80.);
            input.mouse_button_up_event(MouseButton::Left, x * 2., y * 2.);
            input.touch_event(TouchPhase::Ended, 0, x * 2., y * 2.);
            let f = input.project(view, 2.);
            let p = f.press.unwrap();
            assert!(AREA.contains(p));
            let value = f.slider_start(&mut capture, "cp:bgm", AREA, p.0);
            super::super::cp_action("cp:bgm", AREA, value, &mut cp);
            assert_eq!((cp.bgm, cp.se), (expected, 17));
            assert!(capture.is_none() && input.project(view, 2.).press.is_none());
        }
    }

    #[test]
    fn overlay_entry_stops_slider_but_allows_new_overlay_taps() {
        let mut input = PointerInput::default();
        let mut capture = None;
        let mut cp = super::super::Cp {
            bgm: 17,
            se: 25,
            lang: 0,
            res: 0,
        };
        input.window(
            "ControlPanel",
            AREA,
            &[scene::ActionHit {
                rect: AREA,
                action: "cp:se".into(),
            }],
            None,
        );
        input.touch_event(TouchPhase::Started, 0, 50., 80.);
        input.prepare_regions(false);
        let f = input.consume(|p| p);
        f.slider_start(&mut capture, "cp:se", AREA, f.press.unwrap().0);
        assert!(capture.is_some());
        input.touch_event(TouchPhase::Moved, 0, 180., 80.);
        input.prepare_regions(true);
        let f = input.consume(|p| p);
        assert_eq!(f.slider_update(&mut capture, f.drag, Some(&mut cp)), None);
        assert_eq!(cp.se, 25);
        assert!(capture.is_none());
        input.touch_event(TouchPhase::Ended, 0, 180., 80.);
        assert_eq!(input.take_press(), None);
        for blocked in [true, false, true] {
            input.touch_event(TouchPhase::Started, 0, 50., 80.);
            input.prepare_regions(blocked);
            assert_eq!(input.take_press(), None);
            input.touch_event(TouchPhase::Ended, 0, 50., 80.);
            input.prepare_regions(blocked);
            assert_eq!(input.take_press(), Some((50., 80.)));
        }
    }

    #[test]
    fn covered_slider_stays_interrupted_until_fresh_touch() {
        let mut input = PointerInput::default();
        let mut capture = None;
        let mut cp = super::super::Cp {
            bgm: 25,
            se: 17,
            lang: 0,
            res: 0,
        };
        let slider = scene::ActionHit {
            rect: AREA,
            action: "cp:bgm".into(),
        };
        input.window("ControlPanel", AREA, &[slider.clone()], None);
        input.touch_event(TouchPhase::Started, 0, 50., 80.);
        let frame = input.consume(|p| p);
        frame.slider_start(&mut capture, "cp:bgm", AREA, frame.press.unwrap().0);
        assert!(capture.is_some());
        input.window("ControlPanel", AREA, &[slider.clone()], None);
        input.window("Jine", AREA, &[], None);
        input.prepare_regions(false);
        input.touch_event(TouchPhase::Moved, 0, 150., 80.);
        let frame = input.consume(|p| p);
        frame.slider_update(&mut capture, frame.drag, Some(&mut cp));
        assert_eq!(cp.bgm, 25);
        assert!(capture.is_none());
        input.window("ControlPanel", AREA, &[slider], None);
        input.prepare_regions(false);
        input.touch_event(TouchPhase::Ended, 0, 160., 80.);
        input.touch_event(TouchPhase::Started, 0, 100., 80.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((100., 80.)));
        assert_eq!(frame.drag, frame.press);
    }

    #[test]
    fn slider_tracks_release_and_drops_cancelled_or_reused_contact() {
        for phase in [TouchPhase::Ended, TouchPhase::Cancelled, TouchPhase::Started] {
            let mut input = PointerInput::default();
            let mut capture = None;
            let mut cp = super::super::Cp {
                bgm: 17,
                se: 0,
                lang: 0,
                res: 0,
            };
            input.window(
                "ControlPanel",
                AREA,
                &[scene::ActionHit {
                    rect: AREA,
                    action: "cp:se".into(),
                }],
                None,
            );
            input.touch_event(TouchPhase::Started, 0, 50., 80.);
            let f = input.consume(|p| p);
            let x = f.slider_start(&mut capture, "cp:se", AREA, f.press.unwrap().0);
            super::super::cp_action("cp:se", AREA, x, &mut cp);
            assert_eq!(cp.se, 25);
            input.touch_event(TouchPhase::Moved, 0, 120., 220.);
            let f = input.consume(|p| p);
            assert_eq!(f.slider_update(&mut capture, f.drag, Some(&mut cp)), Some("cp:se"));
            assert_eq!(cp.se, 60);
            input.window(
                "ControlPanel",
                AREA,
                &[scene::ActionHit {
                    rect: AREA,
                    action: "cp:bgm".into(),
                }],
                None,
            );
            input.touch_event(phase, 0, 180., 80.);
            let f = input.consume(|p| p);
            f.slider_update(&mut capture, f.drag, Some(&mut cp));
            assert_eq!((cp.bgm, cp.se), (17, if phase == TouchPhase::Ended { 90 } else { 60 }));
            assert!(capture.is_none());
        }
    }

    #[test]
    fn picture_viewport_and_close_take_priority_over_background() {
        let p = scene::prefabs();
        let v = scene::PicView {
            folders: scene::picture_folders(&[]),
            ..Default::default()
        };
        let (items, hits) = scene::window_layout_dyn(
            &p,
            "MyPicture",
            "t",
            SRect {
                w: 1000.,
                h: 560.,
                ..AREA
            },
            &|_| None,
            &scene::Dyn {
                pics: Some(&v),
                ..Default::default()
            },
        );
        let area = picture_area(&items, &v, &mut 0.0).unwrap();
        let opened = scene::PicView {
            open: Some(("F".into(), vec![])),
            ..Default::default()
        };
        let (opened_items, _) = scene::window_layout_dyn(
            &p,
            "MyPicture",
            "t",
            SRect {
                w: 1000.,
                h: 560.,
                ..AREA
            },
            &|_| None,
            &scene::Dyn {
                pics: Some(&opened),
                ..Default::default()
            },
        );
        let mut scroll = 9999.;
        assert!(picture_area(&opened_items, &opened, &mut scroll).is_some());
        assert_eq!(scroll, 0.);
        let mut hits = hits;
        for h in &mut hits {
            if h.action.starts_with("win:") {
                h.action.push_str(":MyPicture");
            }
        }
        hits.reverse();
        let close = hits.iter().find(|h| h.action.starts_with("win:close:")).unwrap().rect;
        for (x, y, expected) in [(50., 100., -50.), (50., 15., 0.), (close.x + 10., close.y + 10., 0.)] {
            let mut input = PointerInput::default();
            let r = SRect {
                w: 1000.,
                h: 560.,
                ..AREA
            };
            input.list(r, "Jine");
            input.window_area("MyPicture", r, &hits, None, Some(area));
            input.touch_event(TouchPhase::Started, 1, x, y);
            input.touch_event(TouchPhase::Ended, 1, x, y + 50.);
            let frame = input.consume(|p| p);
            assert_eq!(frame.press, None);
            assert_eq!(frame.delta("MyPicture"), expected);
            assert_eq!(frame.delta("Jine"), 0.);
        }
    }

    #[test]
    fn background_release_cannot_activate_new_commands_lists_or_sliders() {
        for (app, action) in [
            ("Internet", "InternetYoutube"),
            ("Jine", ""),
            ("ControlPanel", "cp:bgm"),
        ] {
            let mut input = PointerInput::default();
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            assert_eq!(input.take_press(), None);
            let hit = scene::ActionHit {
                rect: AREA,
                action: action.into(),
            };
            input.window(app, AREA, &[hit], None);
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            assert_eq!(input.take_press(), None, "{app}");
        }
    }

    #[test]
    fn background_tap_cannot_close_a_window_that_appears_under_the_finger() {
        let mut input = PointerInput::default();
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        assert_eq!(input.take_press(), None);
        let close = scene::ActionHit {
            rect: AREA,
            action: "win:close:Jine".into(),
        };
        input.window("Jine", AREA, &[close], None);
        input.touch_event(TouchPhase::Ended, 1, 50., 50.);
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn transient_window_cover_cancels_held_background_tap() {
        for covered in [false, true] {
            let mut input = PointerInput::default();
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            assert_eq!(input.take_press(), None);
            if covered {
                input.window("Jine", AREA, &[], None);
            }
            input.prepare_regions(false);
            assert_eq!(input.take_press(), None);
            input.prepare_regions(false);
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            assert_eq!(input.take_press(), (!covered).then_some((50., 50.)));
        }
    }

    #[test]
    fn ordinary_window_tap_requires_the_original_window() {
        for current in [Some("Broadcast"), Some("ControlPanel"), None] {
            let mut input = PointerInput::default();
            input.window("Broadcast", AREA, &[], None);
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            assert_eq!(input.take_press(), None);
            if let Some(app) = current {
                input.window(app, AREA, &[], None);
            }
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            assert_eq!(input.take_press(), (current == Some("Broadcast")).then_some((50., 50.)));
        }
    }

    #[test]
    fn release_frame_rechecks_window_button_after_redraw() {
        for on_button in [true, false] {
            let mut input = PointerInput::default();
            let close = scene::ActionHit {
                rect: AREA,
                action: "win:close:Jine".into(),
            };
            let hits = if on_button { std::slice::from_ref(&close) } else { &[] };
            input.window("Jine", AREA, hits, None);
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            assert_eq!(input.take_press(), None);
            input.window("Jine", AREA, hits, None);
            input.prepare_regions(false);
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            let frame = input.consume(|p| p);
            assert_eq!(frame.press, Some((50., 50.)));
            assert_eq!(frame.accepts_hit(Some(&close.action)), on_button);
            assert!(!frame.accepts_hit(Some("win:min:Jine")));
            assert!(!frame.accepts_hit(Some("win:close:Poketter")));
            assert_eq!(frame.accepts_hit(None), !on_button);
        }
    }

    #[test]
    fn window_button_release_requires_the_original_action() {
        let close = scene::ActionHit {
            rect: AREA,
            action: "win:close:Jine".into(),
        };
        for action in ["win:close:Jine", "win:min:Jine", "win:close:Poketter"] {
            let mut input = PointerInput::default();
            input.window("Jine", AREA, std::slice::from_ref(&close), None);
            input.mouse_button_down_event(MouseButton::Left, 50., 50.);
            assert_eq!(input.take_press(), Some((50., 50.)));
            input.window("Jine", AREA, std::slice::from_ref(&close), None);
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            assert_eq!(input.take_press(), None);
            let button = scene::ActionHit {
                rect: AREA,
                action: action.into(),
            };
            input.window(action.rsplit(':').next().unwrap(), AREA, &[button], None);
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            assert_eq!(input.take_press(), (action == close.action).then_some((50., 50.)));
        }
    }

    #[test]
    fn list_release_cannot_click_a_new_foreground_window() {
        for covered in [true, false] {
            let mut input = PointerInput::default();
            input.window("Jine", AREA, &[], None);
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            assert_eq!(input.take_press(), None);
            input.window("Jine", AREA, &[], None);
            if covered {
                input.window("Poketter", AREA, &[], None);
            }
            input.prepare_regions(false);
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            assert_eq!(input.take_press(), (!covered).then_some((50., 50.)));
            input.window("Poketter", AREA, &[], None);
            input.touch_event(TouchPhase::Started, 1, 50., 50.);
            input.touch_event(TouchPhase::Ended, 1, 50., 50.);
            assert_eq!(input.take_press(), Some((50., 50.)));
        }
    }

    #[test]
    fn covered_list_cannot_start_a_swipe_behind_foreground_window() {
        let mut input = PointerInput::default();
        input.list(AREA, "Jine");
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        input.consume(|p| p);
        input.list(AREA, "Jine");
        input.window("Poketter", AREA, &[], None);
        input.prepare_regions(false);
        input.touch_event(TouchPhase::Moved, 1, 50., 20.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.delta("Jine"), 0.);
        assert_eq!(frame.delta("Poketter"), 0.);
    }

    #[test]
    fn closed_list_drops_pending_release() {
        let mut input = PointerInput::default();
        input.list(AREA, "Jine");
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        input.consume(|p| p);
        input.prepare_regions(false);
        input.touch_event(TouchPhase::Ended, 1, 50., 50.);
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn resume_preserves_gallery_scroll_but_cancels_pending_swipe() {
        let mut input = PointerInput::default();
        let area = SRect {
            x: 0.,
            y: 0.,
            w: 284.,
            h: 240.,
        };
        let pics = vec![(String::new(), String::new())];
        input.gallery(area, -120., &pics, &mut vec![], &mut vec![]);
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        input.consume(|p| p);
        input.window_minimized_event();
        input.touch_event(TouchPhase::Ended, 1, 50., 100.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.delta("Omake"), 0.);
        assert_eq!(frame.press, None);
        assert_eq!(input.gallery_scroll, 120.);
        input.reset_gallery();
        assert_eq!(input.gallery_scroll, 0.);
    }

    #[test]
    fn gallery_swipe_reaches_every_revealed_picture() {
        let p = scene::prefabs();
        for z in 1..=scene::ZIP_COUNT {
            let pics = scene::omake_pics(z);
            let (mut g, mut hits) = scene::omake_items(&p, Some(z), pics.len(), true, &[]);
            let area = g.iter().find(|i| i.path.ends_with("/Contents/Nakami")).unwrap().rect;
            let mut input = PointerInput::default();
            input.gallery(area, 0., &pics, &mut g, &mut hits);
            let first = hits.clone();
            input.touch_event(TouchPhase::Started, 1, area.x + 100., area.y + 100.);
            input.touch_event(TouchPhase::Ended, 1, area.x + 100., area.y + 900.);
            let frame = input.consume(|p| p);
            assert_eq!(frame.press, None);
            input.gallery(area, frame.delta("Omake"), &pics, &mut g, &mut hits);
            for (_, file) in &pics {
                assert!(
                    first
                        .iter()
                        .chain(&hits)
                        .any(|h| h.action == format!("omake:pic:{file}")),
                    "zip {z}: {file}"
                );
            }
            assert_eq!(first.last().unwrap().rect, hits.last().unwrap().rect);
        }
    }

    #[test]
    fn ignored_second_finger_release_preserves_fresh_mouse_press() {
        let mut input = PointerInput::default();
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        input.touch_event(TouchPhase::Started, 2, 70., 70.);
        input.touch_event(TouchPhase::Ended, 1, 50., 50.);
        assert_eq!(input.take_press(), Some((50., 50.)));
        input.touch_event(TouchPhase::Ended, 2, 70., 70.);
        input.mouse_button_down_event(MouseButton::Left, 120., 80.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((120., 80.)));
        assert!(!frame.touch);
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn cancelled_simulated_mouse_stays_blocked_until_fresh_mouse_down() {
        let mut input = PointerInput::default();
        let view = super::super::viewport_for(2400.0, 1080.0);
        let (x, y) = view.to_screen(60.0, 80.0);
        input
            .regions
            .push((AREA, Target::Drag(DragTarget::Header("Jine".into()))));
        input.mouse_button_down_event(MouseButton::Left, x, y);
        input.touch_event(TouchPhase::Started, 0, x, y);
        assert!(input.project(view, 1.0).drag.is_some());
        input.touch_event(TouchPhase::Cancelled, 0, x, y);
        for _ in 0..3 {
            let frame = input.project(view, 1.0);
            assert!(frame.touch);
            assert_eq!((frame.press, frame.drag), (None, None));
        }
        input.mouse_button_down_event(MouseButton::Left, x, y);
        let frame = input.project(view, 1.0);
        assert!(!frame.touch && frame.press.is_some());
    }

    #[test]
    fn shortcut_hint_expires_and_cancels_on_input_or_scene_changes() {
        let mut input = PointerInput::default();
        let point = (50., 50.);
        let view = super::super::viewport_for(2400., 1080.);
        input.project(view, 1.0);
        input.hold_shortcut(point, 0.0);
        assert_eq!(input.shortcut_point(2.49, true), Some(point));
        assert_eq!(input.shortcut_point(2.5, true), None);
        input.hold_shortcut(point, 3.0);
        input.project(view, 2.5);
        assert_eq!(input.shortcut_point(3.1, true), None);
        input.hold_shortcut(point, 4.0);
        input.window("Jine", AREA, &[], None);
        assert_eq!(input.shortcut_point(4.1, true), None);
        input.hold_shortcut(point, 5.0);
        input.touch_event(TouchPhase::Started, 1, 50., 50.);
        assert_eq!(input.take_press(), None);
        assert_eq!(input.shortcut_point(5.1, true), None);
        input.hold_shortcut(point, 6.0);
        input.reset_slot();
        assert_eq!(input.shortcut_point(6.1, true), None);
    }

    #[test]
    fn transform_change_discards_queued_presses_and_held_mouse_drag() {
        let old = super::super::viewport_for(2400., 1080.);
        let new = super::super::viewport_for(1080., 2400.);
        for (touch, held) in [(true, false), (false, false), (false, true)] {
            let mut input = PointerInput {
                gallery_scroll: 120.,
                ..PointerInput::default()
            };
            input.project(old, 1.);
            input.mouse_button_down_event(MouseButton::Left, 800., 1000.);
            if held {
                assert!(input.project(old, 1.).press.is_some());
                input.mouse_motion_event(810., 1010.);
            }
            if touch {
                input.touch_event(TouchPhase::Started, 0, 800., 1000.);
                input.touch_event(TouchPhase::Ended, 0, 800., 1000.);
            }
            let frame = input.project(new, 1.);
            assert_eq!(frame.press, None);
            assert!(frame.touch && input.project(new, 1.).touch);
            assert_eq!(input.gallery_scroll, 120.);
            input.mouse_button_up_event(MouseButton::Left, 810., 1010.);
            input.mouse_button_down_event(MouseButton::Left, 500., 1200.);
            let frame = input.project(new, 1.);
            assert!(!frame.touch);
            assert_eq!(frame.press, Some(new.to_canvas(500., 1200.)));
        }
    }

    #[test]
    fn transform_change_cancels_scroll_and_maps_next_tap() {
        let mut input = PointerInput::default();
        let mut previous = super::super::viewport_for(2400.0, 1080.0);
        for (w, h, dpi) in [(1080.0, 2400.0, 1.0), (2400.0, 1080.0, 1.0), (2400.0, 1080.0, 2.5)] {
            let (x, y) = previous.to_screen(60.0, 80.0);
            input.list(AREA, "Jine");
            input.touch_event(TouchPhase::Started, 0, x, y);
            input.project(previous, 1.0);
            let view = super::super::viewport_for(w, h);
            input.touch_event(TouchPhase::Ended, 0, x, y);
            let frame = input.project(view, dpi);
            assert_eq!(frame.delta("Jine"), 0.0);
            assert_eq!(frame.press, None);
            let (x, y) = view.to_screen(117.0, 345.0);
            for phase in [TouchPhase::Started, TouchPhase::Ended] {
                input.touch_event(phase, 0, x * dpi, y * dpi);
            }
            let (cx, cy) = input.project(view, dpi).press.unwrap();
            assert!((cx - 117.0).abs() < 0.001 && (cy - 345.0).abs() < 0.001);
            previous = view;
        }
    }

    #[test]
    fn command_fires_on_touch_down_once_even_with_finger_drift() {
        let mut input = PointerInput::default();
        let hit = scene::ActionHit {
            action: "InternetYoutube".into(),
            rect: AREA,
        };
        input.window("Internet", AREA, &[hit], None);
        input.touch_event(TouchPhase::Started, 1, 50.0, 60.0);
        assert_eq!(input.take_press(), Some((50.0, 60.0)));
        input.touch_event(TouchPhase::Moved, 1, 62.0, 60.0);
        input.touch_event(TouchPhase::Ended, 1, 62.0, 60.0);
        assert_eq!(input.take_press(), None);
        let hit = scene::ActionHit {
            action: "InternetYoutube".into(),
            rect: AREA,
        };
        input.window("Internet", AREA, &[hit], None);
        input.window("Jine", AREA, &[], None);
        input.touch_event(TouchPhase::Started, 2, 50.0, 60.0);
        assert_eq!(input.take_press(), None);
        input.touch_event(TouchPhase::Ended, 2, 50.0, 90.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, None);
        assert_eq!(frame.delta("Jine"), -30.0);
    }

    #[test]
    fn touch_waits_for_release_and_ignores_mouse_duplicate() {
        let mut input = PointerInput::default();
        input.list(AREA, "Dropdown");
        input.mouse_button_down_event(MouseButton::Left, 50.0, 50.0);
        input.touch_event(TouchPhase::Started, 1, 50.0, 50.0);
        assert_eq!(input.take_press(), None);
        input.list(AREA, "Dropdown");
        input.touch_event(TouchPhase::Moved, 1, 52.0, 53.0);
        input.touch_event(TouchPhase::Ended, 1, 51.0, 50.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((50.0, 50.0)));
        assert_eq!(frame.delta("Dropdown"), 0.0);
    }

    #[test]
    fn consecutive_list_swipes_share_a_frame_without_losing_motion() {
        let mut input = PointerInput::default();
        input.list(AREA, "Jine");
        input.touch_event(TouchPhase::Started, 1, 50.0, 50.0);
        input.consume(|p| p);
        input.list(AREA, "Poketter");
        input.touch_event(TouchPhase::Ended, 1, 50.0, 70.0);
        input.touch_event(TouchPhase::Started, 2, 50.0, 50.0);
        input.touch_event(TouchPhase::Moved, 2, 50.0, 41.0);
        input.touch_event(TouchPhase::Moved, 2, 50.0, 40.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.delta("Jine"), -20.0);
        assert_eq!(frame.delta("Poketter"), 10.0);
        assert_eq!(frame.press, None);
        input.touch_event(TouchPhase::Ended, 2, 50.0, 37.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.delta("Jine"), 0.0);
        assert_eq!(frame.delta("Poketter"), 3.0);
        assert_eq!(frame.press, None);
    }

    #[test]
    fn swipe_stays_with_top_list_and_includes_release_motion() {
        let mut input = PointerInput::default();
        input.window("Jine", AREA, &[], None);
        input.window("Poketter", SRect { h: 100.0, ..AREA }, &[], Some(false));
        input.touch_event(TouchPhase::Started, 1, 50.0, 50.0);
        input.touch_event(TouchPhase::Moved, 1, 50.0, 54.0);
        input.touch_event(TouchPhase::Moved, 1, 50.0, 120.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, None);
        assert_eq!(frame.delta("Poketter"), -70.0);
        assert_eq!(frame.delta("Jine"), 0.0);
        input.touch_event(TouchPhase::Ended, 1, 50.0, 110.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.delta("Poketter"), 10.0);
        assert_eq!(frame.press, None);
    }

    #[test]
    fn window_drag_tracks_moving_owner_and_cancels_when_replaced() {
        for x in [50., 199., 215.] {
            let mut input = PointerInput::default();
            let window = |input: &mut PointerInput, app: &str, rect| {
                let header = scene::ActionHit {
                    action: format!("win:grab:{app}"),
                    rect: SRect { w: 100., ..rect },
                };
                input.window(app, rect, &[header], Some(false));
            };
            window(&mut input, "Jine", AREA);
            input.touch_event(TouchPhase::Started, 1, x, 100.);
            input.touch_event(TouchPhase::Moved, 1, x + 300., 100.);
            assert_eq!(input.consume(|p| p).drag, Some((x + 300., 100.)));
            let moved = SRect { x: 300., ..AREA };
            window(&mut input, "Jine", moved);
            input.prepare_regions(false);
            input.touch_event(TouchPhase::Started, 2, 350., 100.);
            assert_eq!(input.consume(|p| p).drag, Some((x + 300., 100.)));
            window(&mut input, "Poketter", moved);
            input.prepare_regions(false);
            input.touch_event(TouchPhase::Ended, 2, 350., 100.);
            input.touch_event(TouchPhase::Ended, 1, x + 320., 100.);
            let frame = input.consume(|p| p);
            assert_eq!((frame.press, frame.drag), (None, None));
        }
    }

    #[test]
    fn drag_ignores_second_finger_and_stops_on_cancel() {
        let mut input = PointerInput::default();
        let header = scene::ActionHit {
            action: "win:grab:Jine".into(),
            rect: AREA,
        };
        input.window("Jine", AREA, &[header], Some(false));
        input.touch_event(TouchPhase::Started, 1, 50.0, 50.0);
        input.touch_event(TouchPhase::Started, 2, 80.0, 80.0);
        input.touch_event(TouchPhase::Moved, 1, 50.0, 90.0);
        input.touch_event(TouchPhase::Ended, 2, 90.0, 80.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((50.0, 50.0)));
        assert_eq!(frame.drag, Some((50.0, 90.0)));
        assert_eq!(frame.delta("Jine"), 0.0);
        input.touch_event(TouchPhase::Cancelled, 1, 50.0, 90.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.drag, None);
        assert_eq!(frame.press, None);
    }

    #[test]
    fn reused_touch_id_releases_stale_drag_before_new_tap() {
        let mut input = PointerInput::default();
        let header = scene::ActionHit {
            action: "win:grab:Jine".into(),
            rect: AREA,
        };
        input.window("Jine", AREA, &[header], None);
        input.touch_event(TouchPhase::Started, 0, 50.0, 50.0);
        assert_eq!(input.consume(|p| p).drag, Some((50.0, 50.0)));
        input.touch_event(TouchPhase::Started, 0, 300.0, 80.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.drag, None);
        assert_eq!(frame.press, None);
        input.touch_event(TouchPhase::Ended, 0, 300.0, 80.0);
        assert_eq!(input.take_press(), Some((300.0, 80.0)));
    }

    #[test]
    fn interrupted_window_button_hold_cannot_click_reopened_window() {
        let mut input = PointerInput::default();
        let close = scene::ActionHit {
            action: "win:close:Jine".into(),
            rect: AREA,
        };
        input.window("Jine", AREA, &[close.clone()], None);
        input.touch_event(TouchPhase::Started, 0, 50., 50.);
        input.consume(|p| p);
        input.prepare_regions(false);
        input.consume(|p| p);
        input.window("Jine", AREA, &[close], None);
        input.prepare_regions(false);
        input.touch_event(TouchPhase::Ended, 0, 50., 50.);
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn cancelled_followup_keeps_completed_tap_and_scroll() {
        let mut input = PointerInput::default();
        input.list(AREA, "Jine");
        for (phase, y) in [
            (TouchPhase::Started, 80.0),
            (TouchPhase::Ended, 60.0),
            (TouchPhase::Started, 50.0),
            (TouchPhase::Ended, 51.0),
            (TouchPhase::Started, 70.0),
            (TouchPhase::Moved, 90.0),
            (TouchPhase::Cancelled, 90.0),
        ] {
            input.touch_event(phase, 0, 50.0, y);
        }
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((50.0, 50.0)));
        assert_eq!(frame.delta("Jine"), 20.0);
    }

    #[test]
    fn release_then_short_tap_keeps_both_positions() {
        let mut input = PointerInput::default();
        let header = scene::ActionHit {
            action: "win:grab:Jine".into(),
            rect: AREA,
        };
        input.window("Jine", AREA, &[header], None);
        input.touch_event(TouchPhase::Started, 0, 50., 50.);
        assert_eq!(input.take_press(), Some((50., 50.)));
        input.touch_event(TouchPhase::Ended, 0, 90., 60.);
        input.mouse_button_down_event(MouseButton::Left, 300., 40.);
        input.touch_event(TouchPhase::Started, 0, 300., 40.);
        input.mouse_button_up_event(MouseButton::Left, 302., 40.);
        input.touch_event(TouchPhase::Ended, 0, 302., 40.);
        let frame = input.consume(|p| p);
        assert_eq!(frame.drag, Some((90., 60.)));
        assert!(frame.touch && frame.drag_ended);
        assert_eq!(frame.press, Some((300., 40.)));
        let mut capture = Some(("cp:se".into(), AREA));
        let mut cp = super::super::Cp {
            bgm: 17,
            se: 0,
            lang: 0,
            res: 0,
        };
        assert_eq!(
            frame.slider_update(&mut capture, frame.drag, Some(&mut cp)),
            Some("cp:se")
        );
        assert_eq!(cp.se, 45);
        assert!(capture.is_none());
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn next_header_cannot_move_previous_drag_in_release_frame() {
        let mut input = PointerInput::default();
        let header = scene::ActionHit {
            action: "win:grab:Jine".into(),
            rect: AREA,
        };
        input.window("Jine", AREA, &[header], None);
        input.touch_event(TouchPhase::Started, 0, 50.0, 50.0);
        input.touch_event(TouchPhase::Ended, 0, 60.0, 50.0);
        input.touch_event(TouchPhase::Started, 1, 150.0, 50.0);
        let frame = input.consume(|p| p);
        assert_eq!(frame.press, Some((50.0, 50.0)));
        assert_eq!(frame.drag, Some((60.0, 50.0)));
        assert_eq!(input.consume(|p| p).drag, None);
    }

    #[test]
    fn mouse_scroll_lists_distinguish_click_drag_and_cover() {
        for app in ["Jine", "Poketter"] {
            let mut input = PointerInput::default();
            input.list(AREA, app);
            input.mouse_button_down_event(MouseButton::Left, 50., 70.);
            assert_eq!(input.take_press(), None);
            input.list(AREA, app);
            input.mouse_motion_event(50., 40.);
            let f = input.consume(|p| p);
            assert!(!f.touch && f.press.is_none());
            assert_eq!(f.delta(app), 30.);
            input.list(AREA, app);
            input.mouse_button_up_event(MouseButton::Left, 50., 70.);
            let f = input.consume(|p| p);
            assert_eq!(f.delta(app), -30.);
            assert!(f.press.is_none());
            input.list(AREA, app);
            input.mouse_button_down_event(MouseButton::Left, 50., 70.);
            input.mouse_button_up_event(MouseButton::Left, 51., 71.);
            assert_eq!(input.take_press(), Some((50., 70.)));
            input.list(AREA, app);
            input.mouse_button_down_event(MouseButton::Left, 50., 70.);
            assert_eq!(input.take_press(), None);
            input.window("Webcam", AREA, &[], None);
            input.mouse_button_up_event(MouseButton::Left, 50., 70.);
            assert_eq!(input.take_press(), None);
        }
    }

    #[test]
    fn completed_tap_keeps_press_position() {
        let mut input = PointerInput::default();
        input.mouse_button_down_event(MouseButton::Left, 10.0, 20.0);
        input.mouse_motion_event(40.0, 50.0);
        input.mouse_button_up_event(MouseButton::Left, 40.0, 50.0);
        assert_eq!(input.take_press(), Some((10.0, 20.0)));
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn batch_keeps_first_press_without_carrying_taps_or_touch_duplicates() {
        let mut input = PointerInput::default();
        for (id, x) in [(1, 10.0), (2, 30.0)] {
            input.mouse_button_down_event(MouseButton::Left, x, 20.0);
            input.touch_event(TouchPhase::Started, id, x, 20.0);
            input.mouse_button_up_event(MouseButton::Left, x, 20.0);
            input.touch_event(TouchPhase::Ended, id, x, 20.0);
        }
        assert_eq!(input.take_press(), Some((10.0, 20.0)));
        assert_eq!(input.take_press(), None);
        input.mouse_button_down_event(MouseButton::Left, 50.0, 60.0);
        assert_eq!(input.take_press(), Some((50.0, 60.0)));
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn calendar_discards_held_taps_and_drag_release_before_unlock() {
        let mut input = PointerInput::default();
        for target in [Target::Tap, Target::Drag(DragTarget::Header("Jine".into()))] {
            input.regions.push((AREA, target));
            input.touch_event(TouchPhase::Started, 1, 50., 60.);
            input.consume(|p| p);
            let locked = input.block_calendar_input();
            assert!(locked.touch && locked.drag.is_none() && locked.press.is_none());
            input.touch_event(TouchPhase::Ended, 1, 50., 60.);
            let released = input.consume(|p| p);
            assert!(released.press.is_none() && released.drag.is_none());
        }
        input.touch_event(TouchPhase::Started, 2, 50., 60.);
        input.touch_event(TouchPhase::Ended, 2, 50., 60.);
        assert_eq!(input.take_press(), Some((50., 60.)));
    }

    #[test]
    fn slot_change_discards_old_window_contacts_and_gallery_offset() {
        let mut input = PointerInput::default();
        input.gallery_scroll = 120.0;
        input.touch_event(TouchPhase::Started, 3, 50., 60.);
        input.consume(|p| p);
        input.regions.push((AREA, Target::Command));
        input.reset_slot();
        input.touch_event(TouchPhase::Ended, 3, 50., 60.);
        assert!(input.regions.is_empty());
        assert_eq!(input.take_press(), None);
        assert_eq!(input.gallery_scroll, 0.);
    }

    #[test]
    fn resume_ignores_late_window_release_before_same_frame_regrab() {
        let mut input = PointerInput::default();
        let header = scene::ActionHit {
            action: "win:grab:Jine".into(),
            rect: AREA,
        };
        input.window("Jine", AREA, std::slice::from_ref(&header), None);
        input.touch_event(TouchPhase::Started, 1, 50., 60.);
        input.touch_event(TouchPhase::Moved, 1, 90., 60.);
        assert_eq!(input.consume(|p| p).drag, Some((90., 60.)));

        input.window_minimized_event();
        input.window("Jine", AREA, &[header], None);
        input.touch_event(TouchPhase::Ended, 1, 130., 60.);
        input.touch_event(TouchPhase::Started, 1, 40., 80.);
        input.prepare_regions(false);
        let frame = input.consume(|p| p);
        assert!(frame.touch && !frame.drag_ended);
        assert_eq!(frame.press, Some((40., 80.)));
        assert_eq!(frame.drag, frame.press);

        input.touch_event(TouchPhase::Ended, 1, 70., 80.);
        let frame = input.consume(|p| p);
        assert!(frame.drag_ended);
        assert_eq!((frame.press, frame.drag), (None, Some((70., 80.))));
    }

    #[test]
    fn backgrounding_discards_pending_presses() {
        let mut input = PointerInput::default();
        input.mouse_button_down_event(MouseButton::Left, 10.0, 20.0);
        input.touch_event(TouchPhase::Started, 0, 10.0, 20.0);
        input.window_minimized_event();
        let frame = input.consume(|p| p);
        assert!(frame.touch && input.contact.is_none());
        assert_eq!(frame.press, None);
        input.touch_event(TouchPhase::Ended, 0, 10.0, 20.0);
        assert_eq!(input.take_press(), None);
    }
}
