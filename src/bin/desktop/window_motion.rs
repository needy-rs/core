use needy::scene::{ActionHit, Item, Kind, Rect};
use needy::windows::{State, WinKind, Windows};
use std::collections::HashMap;

#[derive(Default)]
pub struct WindowMotion {
    now: f64,
    tracks: HashMap<u64, Track>,
}

struct Track {
    app: String,
    kind: WinKind,
    centered: bool,
    minimized: bool,
    maximized: bool,
    target: Rect,
    end_offset: f32,
    scale_from: f32,
    scale_started: f64,
    started: f64,
    tween: Tween,
}

#[derive(Clone, Copy)]
enum Tween {
    Idle,
    Slide { y: f32, delta: f32 },
    Maximize(Rect),
}

impl Track {
    const DURATION: f64 = 0.2;

    fn finished(&self, now: f64) -> bool {
        now >= self.started + Self::DURATION
    }

    fn progress(started: f64, now: f64) -> f32 {
        let t = ((now - started) / Self::DURATION).clamp(0.0, 1.0) as f32;
        t * (2.0 - t)
    }

    fn transform(&self, now: f64) -> (f32, f32) {
        let end_scale = if self.minimized { 0.1 } else { 1.0 };
        let scale = if now >= self.scale_started + Self::DURATION {
            end_scale
        } else {
            self.scale_from
                + (end_scale - self.scale_from) * Self::progress(self.scale_started, now)
        };
        let offset = match self.tween {
            Tween::Slide { y, delta } => {
                (y + delta * Self::progress(self.started, now)).round_ties_even() - self.target.y
            }
            _ => self.end_offset,
        };
        (scale, offset)
    }

    fn layout(&self, now: f64, mut rect: Rect) -> Rect {
        let Tween::Maximize(from) = self.tween else {
            return rect;
        };
        let t = Self::progress(self.started, now);
        if t == 1.0 {
            return rect;
        }
        let to = self.target;
        let delta = |a: f32, b: f32| (a + (b - a) * t).round_ties_even() - b;
        let dw = delta(from.w, to.w);
        let dh = delta(from.h, to.h);
        let dx = delta(from.x, to.x);
        let dy = delta(from.y, to.y);
        if self.centered {
            let sc = super::windows::window_scale(&self.app, true);
            rect.x += (dx - dw * 0.5) * sc;
            rect.y += (dy - dh * 0.5) * sc;
            rect.w += dw * sc;
            rect.h += dh * sc;
        } else {
            rect.x += dx;
            rect.y += dy - dh;
            rect.w += dw;
            rect.h += dh;
        }
        rect
    }
}

impl WindowMotion {
    pub fn sync(&mut self, windows: &Windows, now: f64) {
        self.now = now;
        self.tracks
            .retain(|id, _| windows.list().iter().any(|w| w.id == *id));
        for w in windows.list() {
            let minimized = w.state == State::Minimized;
            let maximized = windows.is_maximized(w.id);
            let target = Rect {
                x: w.x,
                y: w.y,
                w: w.w,
                h: w.h,
            };
            if let Some(track) = self
                .tracks
                .get_mut(&w.id)
                .filter(|tr| tr.app == w.app && tr.kind == w.kind)
            {
                if maximized && !track.maximized {
                    let mut from = track.target;
                    if w.kind == WinKind::NoInteractive {
                        let (scale, offset) = track.transform(now);
                        from.y += offset;
                        if track.minimized {
                            track.scale_from = scale;
                            track.scale_started = now;
                        }
                    } else {
                        from.y += track.end_offset;
                        if track.minimized {
                            from.y += 1500.0;
                        }
                        track.scale_from = 1.0;
                    }
                    track.end_offset = 0.0;
                    track.tween = Tween::Maximize(from);
                    track.started = now;
                } else if minimized != track.minimized {
                    let continue_slide = w.kind == WinKind::NoInteractive && !track.finished(now);
                    let (scale, offset) = if continue_slide {
                        track.transform(now)
                    } else {
                        (if minimized { 1.0 } else { 0.1 }, track.end_offset)
                    };
                    let y = if matches!(track.tween, Tween::Slide { .. }) && !track.finished(now) {
                        track.target.y + offset
                    } else {
                        target.y + offset
                    };
                    let delta = if minimized { -1500.0 } else { 1500.0 };
                    track.end_offset = (y + delta).round_ties_even() - target.y;
                    track.scale_from = scale;
                    track.scale_started = now;
                    track.tween = Tween::Slide { y, delta };
                    track.started = now;
                } else if !maximized && track.maximized || track.finished(now) {
                    track.tween = Tween::Idle;
                    if target.y != track.target.y && !minimized {
                        track.end_offset = 0.0;
                    }
                } else if let Tween::Slide { y, delta } = track.tween {
                    track.end_offset = (y + delta).round_ties_even() - target.y;
                }
                track.target = target;
                track.minimized = minimized;
                track.maximized = maximized;
                continue;
            }
            let data = windows.app_info(&w.app);
            let centered = w.kind == WinKind::Normal && data.is_some_and(|d| d.is2d);
            let tween = if !minimized
                && (maximized || w.app == "ManualHaishin" && w.kind == WinKind::Normal)
            {
                data.map_or(Tween::Idle, |d| {
                    Tween::Maximize(Rect {
                        x: d.x,
                        y: d.y,
                        w: d.w,
                        h: d.h,
                    })
                })
            } else {
                Tween::Idle
            };
            self.tracks.insert(
                w.id,
                Track {
                    app: w.app.clone(),
                    kind: w.kind,
                    centered,
                    minimized,
                    maximized,
                    target,
                    end_offset: if minimized { -1500.0 } else { 0.0 },
                    scale_from: if minimized { 0.1 } else { 1.0 },
                    scale_started: now,
                    started: now,
                    tween,
                },
            );
        }
    }

    pub fn visible(&self, id: u64) -> bool {
        self.tracks
            .get(&id)
            .is_some_and(|tr| !tr.minimized || matches!(tr.tween, Tween::Slide { .. }))
    }

    pub fn pose(&self, id: u64, rect: Rect) -> Pose {
        let Some(track) = self.tracks.get(&id) else {
            return Pose {
                rect,
                layout: rect,
                interactive: false,
                scale: 1.0,
            };
        };
        let layout = track.layout(self.now, rect);
        let (scale, offset) = track.transform(self.now);
        let w = layout.w * scale;
        let h = layout.h * scale;
        let (x, y) = if track.centered {
            (
                layout.x + (layout.w - w) * 0.5,
                layout.y + (layout.h - h) * 0.5 + offset * super::windows::window_scale(&track.app, true),
            )
        } else {
            (layout.x, layout.y + (layout.h - h) + offset)
        };
        Pose {
            layout,
            rect: Rect { x, y, w, h },
            scale,
            interactive: !track.minimized && scale > 0.0 && track.kind != WinKind::NoInteractive,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Pose {
    pub layout: Rect,
    pub rect: Rect,
    pub interactive: bool,
    scale: f32,
}

impl Pose {
    pub fn map(&self, r: Rect) -> Rect {
        if self.layout == self.rect {
            return r;
        }
        Rect {
            x: self.rect.x + (r.x - self.layout.x) * self.scale,
            y: self.rect.y + (r.y - self.layout.y) * self.scale,
            w: r.w * self.scale,
            h: r.h * self.scale,
        }
    }

    pub fn apply(&self, items: &mut [Item], hits: &mut Vec<ActionHit>) {
        if !self.interactive {
            hits.clear();
        }
        if self.layout == self.rect {
            return;
        }
        for item in items {
            item.rect = self.map(item.rect);
            if let Kind::Text { size, .. } = &mut item.kind {
                *size *= self.scale;
            }
        }
        for hit in hits {
            hit.rect = self.map(hit.rect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Rect = Rect {
        x: 20.0,
        y: 30.0,
        w: 200.0,
        h: 100.0,
    };

    #[test]
    fn restored_window_scales_its_own_items_and_hit_targets() {
        let mut windows = Windows::new();
        let id = windows
            .new_window_compact("CrashNakami", false, false)
            .unwrap()
            .id;
        let other = windows
            .new_window_compact("CrashNakami", false, false)
            .unwrap()
            .id;
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        assert_eq!(motion.pose(id, BASE).rect, BASE);
        windows.minimize("CrashNakami");
        motion.sync(&windows, 0.0);
        assert!(!motion.pose(id, BASE).interactive);
        windows.touched("CrashNakami");
        motion.sync(&windows, 0.2);
        motion.sync(&windows, 0.3);
        assert_eq!(motion.pose(other, BASE).rect, BASE);
        let pose = motion.pose(id, BASE);
        assert_eq!(
            pose.rect,
            Rect {
                x: 20.0,
                y: -322.5,
                w: 155.0,
                h: 77.5
            }
        );
        let child = Rect {
            x: 40.0,
            y: 50.0,
            w: 20.0,
            h: 16.0,
        };
        let mut items = [Item {
            path: String::new(),
            rect: child,
            alpha: 1.0,
            kind: Kind::Text {
                text: String::new(),
                size: 20.0,
                color: [1.0; 4],
                align: 0,
            },
        }];
        let mut hits = vec![ActionHit {
            action: String::new(),
            rect: child,
        }];
        pose.apply(&mut items, &mut hits);
        assert_eq!(
            items[0].rect,
            Rect {
                x: 35.5,
                y: -307.0,
                w: 15.5,
                h: 12.4
            }
        );
        assert_eq!(hits[0].rect, items[0].rect);
        assert!(matches!(items[0].kind, Kind::Text { size: 15.5, .. }));
        motion.sync(&windows, 0.4);
        assert_eq!(motion.pose(id, BASE).rect, BASE);
    }

    #[test]
    fn minimize_draws_until_complete_and_pop_interrupts_from_endpoint() {
        let mut windows = Windows::new();
        let id = windows.new_window("Poketter", false).unwrap().id;
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        windows.minimize("Poketter");
        motion.sync(&windows, 1.0);
        motion.sync(&windows, 1.1);
        let pose = motion.pose(id, BASE);
        assert!(motion.visible(id) && !pose.interactive);
        assert!((pose.rect.x + pose.rect.w * 0.5 - 120.0).abs() < 0.001);
        assert!((pose.rect.y + pose.rect.h * 0.5 - (80.0 - 1125.0)).abs() < 0.001);
        windows.touched("Poketter");
        motion.sync(&windows, 1.1);
        assert_eq!(motion.pose(id, BASE).rect.w, 20.0);
        motion.sync(&windows, 1.3);
        assert_eq!(motion.pose(id, BASE).rect, BASE);
        windows.minimize("Poketter");
        motion.sync(&windows, 2.0);
        motion.sync(&windows, 2.2);
        assert!(!motion.visible(id));
        windows.close("Poketter");
        motion.sync(&windows, 3.0);
        assert!(motion.tracks.is_empty());
    }

    #[test]
    fn minimize_visibility_uses_elapsed_time_even_when_easing_rounds_to_one() {
        let mut windows = Windows::new();
        let id = windows.new_window("Asobu", false).unwrap().id;
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        windows.minimize("Asobu");
        motion.sync(&windows, 1.0);
        motion.sync(&windows, 1.199999);
        assert!(motion.visible(id));
        motion.sync(&windows, 1.2);
        assert!(!motion.visible(id));
    }

    #[test]
    fn ordinary_open_is_immediate_and_minimize_completes_an_interrupted_pop() {
        let mut windows = Windows::new();
        let id = windows.new_window("Asobu", false).unwrap().id;
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        assert_eq!(motion.pose(id, BASE).rect, BASE);
        windows.minimize("Asobu");
        motion.sync(&windows, 0.0);
        windows.touched("Asobu");
        motion.sync(&windows, 0.2);
        motion.sync(&windows, 0.3);
        assert_eq!(motion.pose(id, BASE).rect.w, 155.0);
        windows.minimize("Asobu");
        motion.sync(&windows, 0.3);
        assert_eq!(motion.pose(id, BASE).rect, BASE);
        motion.sync(&windows, 0.499999);
        assert!(motion.visible(id));
        motion.sync(&windows, 0.5);
        assert!(!motion.visible(id));
    }

    #[test]
    fn slides_snap_local_y_and_restore_to_the_snapped_origin() {
        let mut windows = Windows::new();
        let id = windows.new_window("Asobu", false).unwrap().id;
        windows.place_window("Asobu", 20.0, 130.75);
        let mut motion = WindowMotion::default();
        let rect = Rect { y: 30.75, ..BASE };
        motion.sync(&windows, 0.0);
        windows.minimize("Asobu");
        motion.sync(&windows, 0.0);
        motion.sync(&windows, 0.05);
        let mid = motion.pose(id, rect).rect;
        assert_eq!(mid.y + mid.h, -526.0);
        windows.touched("Asobu");
        motion.sync(&windows, 0.05);
        motion.sync(&windows, 0.15);
        let mid = motion.pose(id, rect).rect;
        assert_eq!(mid.y + mid.h, -244.0);
        motion.sync(&windows, 0.25);
        assert_eq!(motion.pose(id, rect).rect.y, 31.0);
        windows.place_window("Asobu", 20.0, 130.0);
        motion.sync(&windows, 0.26);
        assert_eq!(motion.pose(id, BASE).rect, BASE);
    }

    #[test]
    fn nointeractive_reversal_starts_at_current_scale() {
        let mut windows = Windows::new();
        let id = windows.new_window_nointeractive("Asobu").unwrap().id;
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        windows.minimize("Asobu");
        motion.sync(&windows, 0.0);
        motion.sync(&windows, 0.1);
        let before = motion.pose(id, BASE);
        windows.touched("Asobu");
        motion.sync(&windows, 0.1);
        assert_eq!(motion.pose(id, BASE).rect, before.rect);
        assert!(!motion.pose(id, BASE).interactive);
        motion.sync(&windows, 0.2);
        let mid = motion.pose(id, BASE);
        assert!((mid.scale - 0.83125).abs() < 0.00001);
        assert!((mid.rect.y + mid.rect.h - 130.0).abs() < 0.001);
        motion.sync(&windows, 0.31);
        assert_eq!(motion.pose(id, BASE).rect, Rect { y: 405.0, ..BASE });
        motion.sync(&windows, 1.0);
        assert_eq!(motion.pose(id, BASE).rect.y, 405.0);
    }

    #[test]
    fn moving_during_restore_keeps_the_slide_endpoint_after_completion() {
        let mut windows = Windows::new();
        let id = windows.new_window("Asobu", false).unwrap().id;
        windows.place_window("Asobu", 20.0, 130.75);
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        windows.minimize("Asobu");
        motion.sync(&windows, 0.0);
        windows.touched("Asobu");
        motion.sync(&windows, 0.2);
        windows.place_window("Asobu", 20.0, 180.0);
        let moved = Rect { y: 80.0, ..BASE };
        motion.sync(&windows, 0.3);
        let mid = motion.pose(id, moved).rect;
        assert_eq!(mid.y + mid.h, -244.0);
        motion.sync(&windows, 0.4);
        assert_eq!(motion.pose(id, moved).rect.y, 31.0);
        windows.minimize("Asobu");
        motion.sync(&windows, 0.5);
        assert_eq!(motion.pose(id, moved).rect.y, 31.0);
    }

    #[test]
    fn maximize_during_pop_preserves_only_nointeractive_scale_timing() {
        for independent in [false, true] {
            let mut windows = Windows::new();
            let id = if independent {
                windows.new_window_nointeractive("Asobu").unwrap().id
            } else {
                windows.new_window("Asobu", false).unwrap().id
            };
            let mut motion = WindowMotion::default();
            motion.sync(&windows, 0.0);
            windows.minimize("Asobu");
            motion.sync(&windows, 0.0);
            windows.touched("Asobu");
            motion.sync(&windows, 0.2);
            motion.sync(&windows, 0.3);
            let before = motion.pose(id, BASE);
            windows.toggle_maximize("Asobu");
            motion.sync(&windows, 0.3);
            let pose = motion.pose(id, BASE);
            assert_eq!(pose.scale, if independent { before.scale } else { 1.0 });
            assert_eq!(pose.interactive, !independent);
            motion.sync(&windows, 0.35);
            let expected = if independent { 0.94375 } else { 1.0 };
            assert!((motion.pose(id, BASE).scale - expected).abs() < 0.00001);
            motion.sync(&windows, 0.4);
            assert_eq!(motion.pose(id, BASE).scale, 1.0);
            assert_ne!(motion.pose(id, BASE).layout, BASE);
        }
    }

    #[test]
    fn maximize_reflows_and_restore_is_immediate() {
        let mut windows = Windows::new();
        let id = windows.new_window("Asobu", false).unwrap().id;
        let mut motion = WindowMotion::default();
        motion.sync(&windows, 0.0);
        windows.toggle_maximize("Asobu");
        motion.sync(&windows, 1.0);
        let full = Rect {
            x: 242.0,
            y: 50.0,
            w: 1440.0,
            h: 1030.0,
        };
        assert_eq!(motion.pose(id, full).layout.w, 578.0);
        motion.sync(&windows, 1.1);
        let pose = motion.pose(id, full);
        assert_eq!(pose.layout, pose.rect);
        assert_eq!(pose.layout.w, 1224.0);
        windows.toggle_maximize("Asobu");
        motion.sync(&windows, 1.11);
        assert_eq!(motion.pose(id, BASE).layout, BASE);
        let live = windows.new_window("ManualHaishin", false).unwrap().id;
        motion.sync(&windows, 2.0);
        let large = Rect {
            y: -50.0,
            h: 1130.0,
            ..full
        };
        assert_eq!(motion.pose(live, large).layout.h, 952.0);
        motion.sync(&windows, 2.2);
        assert_eq!(motion.pose(live, large).layout, large);
    }
}
