use needy::{actionfx::after_sine::Step, scene, windows::Windows};
use needy::{actionfx::Fx, runner::Active};
use needy::{
    endings::{DIE_COUNT, DIE_DELAY_MS},
    game::Game,
    live::MIDDLE,
    status::StatusType::{DayIndex, DayPart},
};

pub(super) const DAY25: &str = "Scenario_horror_day1_day";
pub(super) const DAY28: &str = "Scenario_horror_day4_day";
pub(super) const HAKKYO: &str = "Scenario_horror_day4_day_hakkyoed";
pub(super) const DAY29: &str = "Scenario_horror_day5_day";

pub(super) fn scripted(event: &str) -> bool {
    matches!(event, DAY25 | DAY28 | HAKKYO | DAY29)
}

pub(super) fn startup_bgm(a: &Active) -> Option<&String> {
    if scripted(&a.event) {
        None
    } else {
        a.bgm.first()
    }
}

pub(super) fn publish(
    event: &str,
    game: &mut Game,
    feed: &mut super::poketter_publication::Publication,
    now: u64,
) -> bool {
    if !matches!(event, DAY25 | HAKKYO) {
        return false;
    }
    if !game.tweet_queue.is_empty() && !feed.loading() {
        if !game.windows.is_app_open("Poketter") {
            game.windows.new_window("Poketter", false);
        }
        feed.start(game, now);
    }
    true
}

pub(super) fn first_frame(game: &Game, clips: &std::collections::HashMap<String, needy::anim::Clip>) -> Option<String> {
    let clip = needy::webcam::haishin_first_animation(
        game.status.get(DayIndex),
        game.flags.now_ending_name.as_deref(),
        game.flags.is_horror,
        game.flags.alpha.as_deref().unwrap_or_default(),
        game.flags.alpha_level,
    );
    Some(format!("../tex/{}", clips.get(clip)?.frame_at(0.0)))
}

const SHEET: &str = "PillPuron_Horror";

#[derive(Default)]
pub(super) struct Horror {
    pub black: bool,
    pub red: bool,
    pub hakkyo: bool,
    pub invert_obi: bool,
    pub tilt_at: Option<u64>,
    pub morning_fx: Vec<(u32, Fx)>,
    pub day25_fx: Vec<(u64, Fx)>,
    sheets: Vec<u64>,
    dose: i32,
    shake_start: u64,
    pub labels: Vec<(f32, f32)>,
    remaining: usize,
    next: u64,
    followup: Option<&'static str>,
}

impl Horror {
    pub fn day28_start(&mut self, now: u64, after: bool) -> u64 {
        self.black = true;
        self.invert_obi = true;
        self.tilt_at = None;
        self.morning_fx.clear();
        if after {
            self.hakkyo = false;
            let at = now + u64::from(needy::actionfx::HAKKYO_RAMP_MS);
            self.tilt_at = Some(at);
            at + 3000
        } else {
            self.start(now, None);
            now + u64::from(MIDDLE)
        }
    }

    pub fn angle(&self, now: u64) -> f32 {
        let Some(at) = self.tilt_at else { return 0.0 };
        let t = (now.saturating_sub(at) as f32 / 200.0).min(1.0);
        let (x, base) = if t < 1.0 / 2.75 {
            (t, 0.0)
        } else if t < 2.0 / 2.75 {
            (t - 1.5 / 2.75, 0.75)
        } else if t < 2.5 / 2.75 {
            (t - 2.25 / 2.75, 0.9375)
        } else {
            (t - 2.625 / 2.75, 0.984375)
        };
        (7.5625 * x * x + base) * 2.6_f32.to_radians()
    }

    pub fn apply(
        &mut self,
        step: Step,
        windows: &mut Windows,
        roll: &mut dyn FnMut(u32) -> u32,
        now: u64,
        sounds: &mut Vec<String>,
        marks: &mut Vec<f32>,
    ) {
        match step {
            Step::OpenSheet => {
                if let Some(window) = windows.new_window_nointeractive(SHEET) {
                    let id = window.id;
                    windows.randomize_instance(id, roll);
                    self.sheets.push(id);
                }
            }
            Step::UpdateSheet => {
                if self.dose == 0 {
                    self.shake_start = now;
                }
                self.dose += 1;
                sounds.push("SE_piporo".into());
                if self.dose == 4 {
                    if let Some(id) = self.sheets.pop() {
                        windows.close_instance(id);
                    }
                    self.dose = 0;
                }
            }
            Step::Mark => {
                self.red = true;
                marks.push(-100.0);
            }
        }
    }

    pub fn sheet(&self, id: u64, now: u64) -> Option<scene::PillSheetView<'static>> {
        if !self.sheets.contains(&id) {
            return None;
        }
        let dose = if self.sheets.last() == Some(&id) { self.dose } else { 0 };
        let elapsed = now.saturating_sub(self.shake_start) as f32 / 1000.0;
        let shake = if dose > 0 {
            super::pill_shake_offset(elapsed)
        } else {
            0.0
        };
        Some(scene::PillSheetView {
            app: SHEET,
            dose,
            tekiryou: 1,
            shake,
        })
    }

    pub fn start(&mut self, now: u64, followup: Option<&'static str>) {
        self.remaining = DIE_COUNT;
        self.next = now;
        self.followup = followup;
    }

    pub fn tick(&mut self, now: u64, random: impl FnOnce() -> (f32, f32)) -> Option<&'static str> {
        if now < self.next {
            return None;
        }
        if self.remaining == 0 {
            return self.followup.take();
        }
        let (x, y) = random();
        self.labels
            .push(needy::endings::die_position((1436.0, 1080.0), (200.0, 100.0), x, y));
        self.remaining -= 1;
        self.next = now + u64::from(DIE_DELAY_MS);
        if self.remaining == 0 && self.followup.is_some() {
            self.next += u64::from(MIDDLE);
        }
        None
    }

    pub fn pending(&self) -> bool {
        self.followup.is_some() || self.hakkyo
    }

    pub fn restore_prompt(&mut self, game: &mut Game) {
        if !waiting_morning(game) {
            return;
        }
        let die = game.status.get(DayIndex) == 27;
        let (before, after) = if die {
            ("Scenario_horror_day3_day", "Scenario_horror_day3_day_AfterSine")
        } else {
            ("Scenario_horror_day4_day", "Scenario_horror_day4_day_hakkyoed")
        };
        let seen = |event: &str| game.events_history.iter().any(|e| e == event);
        if !seen(before) || seen(after) {
            return;
        }
        game.shortcuts_enabled = false;
        if die {
            game.windows.new_window("Die", false);
            game.windows.uncloseable("Die");
        } else {
            self.black = true;
            self.invert_obi = true;
            self.hakkyo = true;
        }
    }
}

pub(super) fn untilted((x, y): (f32, f32), angle: f32) -> (f32, f32) {
    if angle == 0.0 {
        return (x, y);
    }
    let (cx, cy) = (scene::CANVAS_W * 0.5, scene::CANVAS_H * 0.5);
    let (s, c) = angle.sin_cos();
    (cx + (x - cx) * c + (y - cy) * s, cy + (y - cy) * c - (x - cx) * s)
}

#[test]
fn horror_publication_drains_one_post_at_a_time_and_recovers_a_closed_window() {
    use needy::{master, poketter, stream::Lang};
    let tweets = master::tweet();
    let replies = master::krep();
    let pools = poketter::pools();
    for (event, day, number) in [(DAY25, 25, 1), (HAKKYO, 28, 4)] {
        let mut game = Game::new();
        game.flags.is_horror = true;
        game.status.set(DayIndex, day);
        let mut runner = needy::runner::Runner::new();
        runner.enqueue(event);
        runner.start_next_pc(&mut game).unwrap();
        let mut feed = super::PokeFeed::default();
        let mut timeline = poketter::Timeline::default();
        let mut state = super::poketter_publication::Publication::default();
        for i in 1..=5 {
            game.add_tweet(&tweets, &format!("Ending_KowaiInternet_Day{number}_Tweet{i:03}"));
        }
        let count = game.tweet_queue.len();
        assert!(count >= 5);
        assert!(!publish("Event_Dialog", &mut game, &mut state, 0));
        assert!(publish(event, &mut game, &mut state, 100));
        runner.begin_drain(needy::actionfx::DrainKind::Tweets);
        let mut step = |game: &mut Game, state: &mut super::poketter_publication::Publication, ms| {
            state.advance(
                game,
                &mut feed,
                false,
                ms,
                false,
                &mut timeline,
                &Default::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Ru,
                &mut |_| 0,
            )
        };
        assert!(!step(&mut game, &mut state, 1199));
        assert!(step(&mut game, &mut state, 1200));
        assert_eq!(game.tweet_queue.len(), count - 1);
        game.windows.close_app("Poketter");
        assert!(!step(&mut game, &mut state, 1300));
        assert!(publish(event, &mut game, &mut state, 1300));
        for i in 1..count {
            assert!(!runner.poll_drain(true, game.tweet_queue.is_empty()));
            assert!(step(&mut game, &mut state, i as u64 * 60000));
            assert_eq!(game.tweet_queue.len(), count - i - 1);
        }
        assert!(runner.poll_drain(true, game.tweet_queue.is_empty()));
        assert_eq!(timeline.tweets.len(), count);
    }
}

#[test]
fn horror_day28_ramp_precedes_tilt_and_the_three_second_wait() {
    let mut h = Horror::default();
    assert_eq!(h.day28_start(0, false), 2200);
    assert!(h.invert_obi && h.black);
    h.hakkyo = true;
    assert_eq!(h.day28_start(100, true), 4300);
    assert!(!h.hakkyo && h.invert_obi);
    assert_eq!(h.angle(1300), 0.0);
    let angle = h.angle(1500);
    assert!((angle.to_degrees() - 2.6).abs() < 0.001);
    assert_eq!(angle, h.angle(8400));
    assert!(h.angle(1400) < h.angle(1373));
    let point = (1277.0, 167.0);
    let (x, y) = untilted(untilted(point, -angle), angle);
    assert!((point.0 - x).abs() < 0.001 && (point.1 - y).abs() < 0.001);
}

#[test]
fn horror_startup_uses_only_timed_music_and_preloads_the_cast_frame() {
    let clips = needy::anim::load();
    for event in [DAY25, DAY28, HAKKYO, DAY29] {
        let mut g = Game::new();
        g.flags.is_horror = true;
        g.status.set(DayIndex, if event == DAY29 { 29 } else { 28 });
        let mut runner = needy::runner::Runner::new();
        runner.enqueue(event);
        let a = runner.start_next_pc(&mut g).unwrap();
        assert!(!g.shortcuts_enabled && startup_bgm(a).is_none());
        let cues = needy::actionfx::event_effects(event, &g.status, true);
        let bgm: Vec<_> = cues
            .iter()
            .filter_map(|(ms, fx)| matches!(fx, Fx::Bgm(_)).then_some(*ms))
            .collect();
        assert_eq!(
            bgm,
            match event {
                HAKKYO => vec![1200],
                DAY29 => vec![0],
                _ => vec![],
            }
        );
        if matches!(event, HAKKYO | DAY29) {
            let frame = first_frame(&g, &clips).unwrap();
            assert_eq!(
                frame,
                format!(
                    "../tex/{}",
                    clips[if event == HAKKYO {
                        "stream_cho_horror_kashikoma"
                    } else {
                        "stream_cho_horror_iei"
                    }]
                    .frame_at(0.0)
                )
            );
            g.flags.now_ending_name = Some("KowaiInternet".into());
            assert_eq!(
                first_frame(&g, &clips).unwrap(),
                format!("../tex/{}", clips["stream_cho_horror_iei"].frame_at(0.0))
            );
        }
    }
}

pub(super) fn waiting_morning(game: &Game) -> bool {
    game.flags.is_horror && matches!(game.status.get(DayIndex), 27 | 28) && game.status.get(DayPart) == 0
}

#[test]
fn after_sine_updates_and_closes_only_the_latest_sheet() {
    let mut h = Horror::default();
    let mut game = Game::new();
    let mut sounds = vec![];
    let mut marks = vec![];
    let mut opened = vec![];
    let mut updates = 0;
    for (at, cue) in needy::actionfx::event_effects(needy::actionfx::after_sine::EVENT, &game.status, true) {
        let needy::actionfx::Fx::AfterSine(step) = cue else {
            continue;
        };
        h.apply(
            step,
            &mut game.windows,
            &mut |_| 4,
            u64::from(at),
            &mut sounds,
            &mut marks,
        );
        if step == Step::OpenSheet {
            let w = game.windows.list().last().unwrap();
            assert_eq!((w.x, w.y), (4.0, w.h + 4.0));
            assert!(!w.closeable && !w.movable);
            opened.push(w.id);
        } else if step == Step::UpdateSheet {
            updates += 1;
            if updates % 4 == 0 {
                opened.pop().unwrap();
            }
            assert_eq!(game.windows.list().iter().map(|w| w.id).collect::<Vec<_>>(), opened);
            for &id in &opened {
                let expected = if Some(&id) == opened.last() { updates % 4 } else { 0 };
                assert_eq!(h.sheet(id, at.into()).unwrap().dose, expected);
            }
        }
    }
    assert!(h.red && h.sheets.is_empty() && game.windows.count() == 0);
    assert_eq!(marks, [-100.0; 5]);
    assert_eq!(sounds, ["SE_piporo"; 80]);
}

#[test]
fn horror_exit_waits_after_every_label_and_dispatches_once() {
    let mut h = Horror::default();
    h.start(100, Some("TimePassing1"));
    for i in 0..40 {
        let at = 100 + 20 * i;
        assert_eq!(h.tick(at, || (1.0, 0.0)), None);
        assert_eq!(h.labels.len(), i as usize + 1);
        assert_eq!(h.labels.last(), Some(&(1236.0, 100.0)));
        assert_eq!(h.tick(at + 19, || panic!()), None);
    }
    assert!(h.pending());
    assert_eq!(h.tick(3099, || panic!()), None);
    assert_eq!(h.tick(3100, || panic!()), Some("TimePassing1"));
    assert!(!h.pending());
    assert_eq!(h.tick(6000, || panic!()), None);
    h.start(6000, None);
    for i in 0..40 {
        assert_eq!(h.tick(6000 + i * 50, || (0.0, 1.0)), None);
    }
    assert_eq!(h.labels.len(), 80);
    assert_eq!(h.tick(20000, || panic!()), None);
    assert_eq!(h.labels.last(), Some(&(0.0, 1080.0)));
}

#[test]
fn horror_exit_slow_frame_and_reset_do_not_skip_or_leak_the_wait() {
    let mut h = Horror::default();
    h.start(0, Some("TimePassing1"));
    h.tick(0, || (0.0, 0.0));
    h.tick(9000, || (0.0, 0.0));
    assert_eq!(h.labels.len(), 2);
    assert!(h.pending());
    h = Horror::default();
    assert_eq!(h.tick(20000, || panic!()), None);
    assert!(!h.pending() && h.labels.is_empty());
}

#[test]
fn horror_quickload_recovers_only_unanswered_morning_prompts() {
    for day in [27, 28] {
        let mut game = Game::new();
        game.status.set(DayIndex, day);
        game.status.set(DayPart, 0);
        assert!(!waiting_morning(&game));
        game.flags.is_horror = true;
        assert!(waiting_morning(&game));
        let mut h = Horror::default();
        game.events_history.push(format!("Scenario_horror_day{}_day", day - 24));
        let mut game = needy::save::SaveData::capture(&game).restore().unwrap();
        super::restore_scene_windows(&mut game);
        h.restore_prompt(&mut game);
        assert!(game.windows.is_app_open("Webcam"));
        assert_eq!(game.windows.is_app_open("Die"), day == 27);
        assert_eq!(h.hakkyo, day == 28);
        assert!(!game.shortcuts_enabled);
        game.windows.clean_all();
        game.events_history.push(
            if day == 27 {
                "Scenario_horror_day3_day_AfterSine"
            } else {
                "Scenario_horror_day4_day_hakkyoed"
            }
            .into(),
        );
        h = Horror::default();
        h.restore_prompt(&mut game);
        assert!(!h.hakkyo && !game.windows.is_app_open("Die"));
        game.status.set(DayPart, 2);
        assert!(!waiting_morning(&game));
    }
}
