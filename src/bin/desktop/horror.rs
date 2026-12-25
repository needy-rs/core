use needy::{endings::{DIE_COUNT, DIE_DELAY_MS}, game::Game, live::MIDDLE, status::StatusType::{DayIndex, DayPart}};
use needy::{actionfx::after_sine::Step, scene, windows::Windows};

const SHEET: &str = "PillPuron_Horror";

#[derive(Default)]
pub(super) struct Horror {
    pub black: bool,
    pub red: bool,
    pub hakkyo: bool,
    sheets: Vec<u64>,
    dose: i32,
    shake_start: u64,
    pub labels: Vec<(f32, f32)>,
    remaining: usize,
    next: u64,
    followup: Option<&'static str>,
}

impl Horror {
    pub fn apply(&mut self, step: Step, windows: &mut Windows, roll: &mut dyn FnMut(u32) -> u32,
                 now: u64, sounds: &mut Vec<String>, marks: &mut Vec<f32>) {
        match step {
            Step::OpenSheet => {
                if let Some(window) = windows.new_window_nointeractive(SHEET) {
                    let id = window.id;
                    windows.randomize_instance(id, roll);
                    self.sheets.push(id);
                }
            }
            Step::UpdateSheet => {
                if self.dose == 0 { self.shake_start = now; }
                self.dose += 1;
                sounds.push("SE_piporo".into());
                if self.dose == 4 {
                    if let Some(id) = self.sheets.pop() { windows.close_instance(id); }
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
        if !self.sheets.contains(&id) { return None; }
        let dose = if self.sheets.last() == Some(&id) { self.dose } else { 0 };
        let elapsed = now.saturating_sub(self.shake_start) as f32 / 1000.0;
        let shake = if dose > 0 { super::pill_shake_offset(elapsed) } else { 0.0 };
        Some(scene::PillSheetView { app: SHEET, dose, tekiryou: 1, shake })
    }

    pub fn start(&mut self, now: u64, followup: Option<&'static str>) {
        self.remaining = DIE_COUNT;
        self.next = now;
        self.followup = followup;
    }

    pub fn tick(&mut self, now: u64, random: impl FnOnce() -> (f32, f32)) -> Option<&'static str> {
        if now < self.next { return None; }
        if self.remaining == 0 { return self.followup.take(); }
        let (x, y) = random();
        self.labels.push(needy::endings::die_position((1436.0, 1080.0), (200.0, 100.0), x, y));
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
        if !waiting_morning(game) { return; }
        let die = game.status.get(DayIndex) == 27;
        let (before, after) = if die {
            ("Scenario_horror_day3_day", "Scenario_horror_day3_day_AfterSine")
        } else {
            ("Scenario_horror_day4_day", "Scenario_horror_day4_day_hakkyoed")
        };
        let seen = |event: &str| game.events_history.iter().any(|e| e == event);
        if !seen(before) || seen(after) { return; }
        game.shortcuts_enabled = false;
        if die {
            game.windows.new_window("Die", false);
            game.windows.uncloseable("Die");
        } else {
            self.black = true;
            self.hakkyo = true;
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
        let needy::actionfx::Fx::AfterSine(step) = cue else { continue };
        h.apply(step, &mut game.windows, &mut |_| 4, u64::from(at), &mut sounds, &mut marks);
        if step == Step::OpenSheet {
            let w = game.windows.list().last().unwrap();
            assert_eq!((w.x, w.y), (4.0, w.h + 4.0));
            assert!(!w.closeable && !w.movable);
            opened.push(w.id);
        } else if step == Step::UpdateSheet {
            updates += 1;
            if updates % 4 == 0 { opened.pop().unwrap(); }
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
    for i in 0..40 { assert_eq!(h.tick(6000 + i * 50, || (0.0, 1.0)), None); }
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
        game.events_history.push(if day == 27 { "Scenario_horror_day3_day_AfterSine" } else { "Scenario_horror_day4_day_hakkyoed" }.into());
        h = Horror::default();
        h.restore_prompt(&mut game);
        assert!(!h.hakkyo && !game.windows.is_app_open("Die"));
        game.status.set(DayPart, 2);
        assert!(!waiting_morning(&game));
    }
}
