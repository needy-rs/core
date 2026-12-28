use super::*;

pub(super) fn graph_overrides(
    n: &Node,
    stat: &dyn Fn(i32) -> Option<(i32, i32, String)>,
    hist: Option<&GraphHistory>,
    parent_pivot_x: f32,
    out: &mut Over,
) {
    let pivot_x = n.xf.pivot.unwrap_or([0.5, 0.5])[0];
    if let Some(g) = &n.graph {
        let balloon = n.children.iter().find(|c| c.name == "balloon");
        let icon = n
            .children
            .iter()
            .find(|c| c.name == "Moji")
            .and_then(|m| m.children.iter().find(|c| c.name == "Image"));

        for id in [&g.label, &g.value, &g.max, &g.diff, &g.topic].into_iter().flatten() {
            out.raw_text.insert(id.clone());
        }

        if let (Some(ic), Some(f)) = (icon, status_icon(g.ty)) {
            out.img.insert(ic.id.clone(), f.to_string());
        }

        for c in n.children.iter().filter(|c| c.name == "graph") {
            out.solid.insert(c.id.clone());
        }
        for id in &g.bars {
            out.solid.insert(id.clone());
        }

        if let Some(gv) = hist.and_then(|h| h.get(&g.ty)) {
            if let Some(id) = &g.label {
                out.text.insert(id.clone(), gv.label.clone());
            }
            if let Some(id) = &g.value {
                out.text.insert(id.clone(), graph_value_text(gv));

                let red = gv.warning(g.ty);
                if red {
                    out.shift.insert(id.clone(), gv.warning_offset());
                }
                out.color.insert(
                    id.clone(),
                    if red {
                        [231.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0]
                    } else {
                        [77.0 / 255.0, 35.0 / 255.0, 207.0 / 255.0, 1.0]
                    },
                );
            }

            if let Some(id) = &g.max {
                out.text.insert(id.clone(), format!("/{}", gv.max));
            }

            if let Some(ic) = icon {
                out.on.insert(ic.id.clone());
            }

            let follower = g.ty == 2;
            let balloon_on = gv.delta != 0 && gv.since < GRAPH_BALLOON_SECS;
            let diff_on = balloon_on && (follower || gv.since < 1.8);
            let topic_on = !follower && gv.delta != 0 && gv.since >= 1.8 && gv.since < GRAPH_BALLOON_SECS;
            if let Some(b) = balloon {
                if balloon_on {
                    out.on.insert(b.id.clone());

                    out.local_x
                        .insert(b.id.clone(), (graph_balloon_x(gv.since), parent_pivot_x));
                } else {
                    out.off.insert(b.id.clone());
                }
            }
            if let Some(id) = &g.diff {
                let t = if diff_on {
                    graph_delta_text(gv.delta, gv.since)
                } else {
                    String::new()
                };
                out.text.insert(id.clone(), t);
            }
            if let Some(id) = &g.topic {
                if topic_on {
                    let text = status_topic(g.ty, gv.value).unwrap_or_default();

                    let chars = text.chars().count().max(1);
                    let fit = (230.0 / chars as f32).min(20.0);
                    out.text_size.insert(id.clone(), fit * 10.0);
                    out.text.insert(id.clone(), text);
                    out.on.insert(id.clone());
                } else {
                    out.off.insert(id.clone());
                }
            }

            for (i, id) in g.bars.iter().enumerate() {
                out.bar
                    .insert(id.clone(), gv.history.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0));
            }
        } else if let Some((v, m, label)) = stat(g.ty) {
            if let Some(id) = &g.label {
                out.text.insert(id.clone(), label);
            }
            if let Some(id) = &g.value {
                out.text.insert(id.clone(), v.to_string());
                let red = match g.ty {
                    3 => v >= 80,
                    4 => v == 0 || v == m,
                    5 => v == 0,
                    _ => false,
                };
                out.color.insert(
                    id.clone(),
                    if red {
                        [231.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0]
                    } else {
                        [77.0 / 255.0, 35.0 / 255.0, 207.0 / 255.0, 1.0]
                    },
                );
            }
            if let Some(id) = &g.max {
                out.text.insert(id.clone(), format!("/{m}"));
            }
            if let Some(id) = &g.diff {
                out.text.insert(id.clone(), String::new());
            }
            if let Some(b) = balloon {
                out.off.insert(b.id.clone());
            }
            let ratio = if m > 0 {
                (v as f32 / m as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            for id in &g.bars {
                out.bar.insert(id.clone(), ratio);
            }
        }
    }
    for c in &n.children {
        graph_overrides(c, stat, hist, pivot_x, out);
    }
}

pub fn status_icon(ty: i32) -> Option<&'static str> {
    Some(match ty {
        2 => "icon_status_follower.png",
        3 => "icon_status_stress.png",
        4 => "icon_status_love.png",
        5 => "icon_status_yami.png",
        _ => return None,
    })
}

pub const GRAPH_BARS: usize = 30;
pub const GRAPH_INTERVAL: f32 = 2.0;

pub fn graph_sample_due(timer: &mut f32, elapsed: f32, ending: Option<&str>) -> bool {
    if ending == Some("Ideon") {
        return true;
    }
    *timer += elapsed;
    if *timer < GRAPH_INTERVAL {
        return false;
    }
    *timer = 0.0;
    true
}

pub(super) const GRAPH_BALLOON_SECS: f32 = 5.8;

impl GraphValue {
    pub fn new(value: i32, max: i32, label: String) -> Self {
        Self {
            value,
            max,
            label,
            history: vec![0.0; GRAPH_BARS],
            delta: 0,
            since: GRAPH_BALLOON_SECS,
            warning_phase: 0.0,
        }
    }

    pub(super) fn warning(&self, ty: i32) -> bool {
        match ty {
            3 => self.value >= 80,
            4 => self.value == 0 || self.value == self.max,
            5 => self.value == 0,
            _ => false,
        }
    }

    pub(super) fn warning_offset(&self) -> (f32, f32) {
        let t = self.warning_phase / 0.2;
        let amplitude = 5.0 * (1.0 - t) * (t * 20.0).min(1.0);
        let angle = t * 10.0 * std::f32::consts::PI;
        ((angle.sin() * amplitude).round(), (angle.cos() * amplitude).round())
    }
}

pub(super) fn graph_balloon_x(since: f32) -> f32 {
    let progress = ((since - 0.8) / 0.2).clamp(0.0, 1.0);
    (-140.0 + 102.0 * crate::postfx::Ease::OutQuad.eval(progress)).round_ties_even()
}

pub(super) fn graph_delta_text(delta: i32, since: f32) -> String {
    if since <= 0.0 {
        return String::new();
    }
    let target = format!("{delta:+}");
    if since >= 0.2 {
        return target;
    }
    graph_digits(&target, since / 0.2, since)
}

pub fn graph_value_text(gv: &GraphValue) -> String {
    if gv.delta == 0 || gv.since >= 0.8 {
        return gv.value.to_string();
    }
    if gv.since < 0.2 {
        return (gv.value - gv.delta).to_string();
    }
    graph_digits(&gv.value.to_string(), (gv.since - 0.2) / 0.6, gv.since)
}

fn graph_digits(target: &str, progress: f32, since: f32) -> String {
    let shown = (progress * target.len() as f32).floor() as usize;
    let tick = (since * 60.0) as usize;
    target
        .chars()
        .enumerate()
        .map(|(i, c)| {
            if i < shown || !c.is_ascii_digit() {
                c
            } else {
                (b'0' + ((tick + i * 3) % 10) as u8) as char
            }
        })
        .collect()
}

pub fn update_graphs(
    hist: &mut GraphHistory,
    get: impl Fn(i32) -> (i32, i32),
    label: impl Fn(i32) -> String,
    dt: f32,
    sample: bool,
) {
    for ty in [2, 3, 4, 5] {
        let (v, m) = get(ty);
        let label = label(ty);
        let e = hist.entry(ty).or_insert_with(|| GraphValue::new(v, m, label.clone()));
        e.label = label;
        e.max = m;
        if ty == 2 {
            if v != e.value {
                e.delta = v - e.value;
                e.since = 0.0;
                e.value = v;
            } else if e.delta != 0 {
                e.since += dt;
                if e.since >= GRAPH_BALLOON_SECS {
                    e.delta = 0;
                }
            }
            continue;
        }
        if v != e.value {
            e.delta = v - e.value;
            e.since = 0.0;
            e.value = v;
        } else if e.delta != 0 {
            e.since += dt;
            if e.since >= GRAPH_BALLOON_SECS {
                e.delta = 0;
            }
        }
        if e.warning(ty) {
            e.warning_phase = (e.warning_phase + dt).rem_euclid(0.2);
        }
        if sample {
            let ratio = if m > 0 {
                (v as f32 / m as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            e.history.push(ratio);
            if e.history.len() > GRAPH_BARS {
                e.history.remove(0);
            }
        }
    }
}
