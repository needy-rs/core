use needy::scene::{Hit, Item, Kind, Rect};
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
    started: f64,
    tween: Tween,
}

#[derive(Clone, Copy)]
enum Tween {
    Idle,
    Born,
    Slide { scale: f32, offset: f32 },
    Maximize(Rect),
}

impl Track {
    fn progress(&self, now: f64) -> f32 {
        let duration = if matches!(self.tween, Tween::Born) {
            0.1
        } else {
            0.2
        };
        let t = ((now - self.started) / duration).clamp(0.0, 1.0) as f32;
        t * (2.0 - t)
    }

    fn transform(&self, now: f64) -> (f32, f32) {
        let t = self.progress(now);
        let (end_scale, end_offset) = if self.minimized {
            (0.1, -1500.0)
        } else {
            (1.0, 0.0)
        };
        match self.tween {
            Tween::Born => (t, 0.0),
            Tween::Slide { scale, offset } => (
                scale + (end_scale - scale) * t,
                (offset + (end_offset - offset) * t).round_ties_even(),
            ),
            _ => (end_scale, end_offset),
        }
    }

    fn layout(&self, now: f64, mut rect: Rect) -> Rect {
        let Tween::Maximize(from) = self.tween else {
            return rect;
        };
        let t = self.progress(now);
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
            rect.x += (dx - dw * 0.5) * 0.926;
            rect.y += (dy - dh * 0.5) * 0.926;
            rect.w += dw * 0.926;
            rect.h += dh * 0.926;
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
                    track.tween = Tween::Maximize(track.target);
                    track.started = now;
                } else if minimized != track.minimized {
                    let (scale, offset) = if w.kind == WinKind::NoInteractive {
                        track.transform(now)
                    } else if minimized {
                        (1.0, 0.0)
                    } else {
                        (0.1, -1500.0)
                    };
                    track.tween = Tween::Slide { scale, offset };
                    track.started = now;
                } else if !maximized && track.maximized || track.progress(now) >= 1.0 {
                    track.tween = Tween::Idle;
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
                    started: now,
                    tween,
                },
            );
        }
    }

    pub fn born(&mut self, id: u64) {
        if let Some(track) = self.tracks.get_mut(&id).filter(|tr| !tr.minimized) {
            track.started = self.now;
            track.tween = Tween::Born;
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
                layout.y + (layout.h - h) * 0.5 + offset * 0.926,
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

    pub fn apply(&self, items: &mut [Item], hits: &mut Vec<Hit>) {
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
    fn born_is_explicit_and_scoped_to_instance() {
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
        motion.born(id);
        assert!(!motion.pose(id, BASE).interactive);
        motion.sync(&windows, 0.05);
        assert_eq!(motion.pose(other, BASE).rect, BASE);
        let pose = motion.pose(id, BASE);
        assert_eq!(
            pose.rect,
            Rect {
                x: 20.0,
                y: 55.0,
                w: 150.0,
                h: 75.0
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
        let mut hits = vec![Hit {
            name: String::new(),
            app: String::new(),
            rect: child,
            on_taskbar: false,
        }];
        pose.apply(&mut items, &mut hits);
        assert_eq!(
            items[0].rect,
            Rect {
                x: 35.0,
                y: 70.0,
                w: 15.0,
                h: 12.0
            }
        );
        assert_eq!(hits[0].rect, items[0].rect);
        assert!(matches!(items[0].kind, Kind::Text { size: 15.0, .. }));
        motion.sync(&windows, 0.1);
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
        assert!((pose.rect.y + pose.rect.h * 0.5 - (80.0 - 1125.0 * 0.926)).abs() < 0.001);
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
