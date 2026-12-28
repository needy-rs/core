#[cfg(any(test, target_os = "android"))]
use std::time::{Duration, Instant};

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod desktop_focus {
    use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
    use macroquad::miniquad::EventHandler;

    #[derive(Default)]
    struct Focus {
        away: bool,
        returned: bool,
    }

    impl EventHandler for Focus {
        fn update(&mut self) {}
        fn draw(&mut self) {}

        fn window_minimized_event(&mut self) {
            self.away = true;
        }

        fn window_restored_event(&mut self) {
            self.returned |= std::mem::take(&mut self.away);
        }
    }

    impl Focus {
        fn interrupted(&mut self, question_pending: bool) -> bool {
            std::mem::take(&mut self.returned) && question_pending
        }
    }

    pub struct DesktopFocus {
        subscriber: usize,
        focus: Focus,
    }

    impl DesktopFocus {
        pub fn new() -> Self {
            Self {
                subscriber: register_input_subscriber(),
                focus: Focus::default(),
            }
        }

        pub fn interrupted(&mut self, question_pending: bool) -> bool {
            repeat_all_miniquad_input(&mut self.focus, self.subscriber);
            self.focus.interrupted(question_pending)
        }
    }

    #[test]
    fn return_during_question_interrupts_once() {
        let mut focus = Focus::default();
        focus.window_restored_event();
        assert!(!focus.interrupted(true));
        for _ in 0..2 {
            focus.window_minimized_event();
            assert!(!focus.interrupted(true));
            focus.window_restored_event();
            focus.window_restored_event();
            assert!(focus.interrupted(true));
            assert!(!focus.interrupted(true));
        }
    }

    #[test]
    fn opening_text_field_cancels_pending_return() {
        let mut focus = Focus::default();
        focus.window_minimized_event();
        assert!(!focus.interrupted(true));
        focus.window_restored_event();
        assert!(!focus.interrupted(false));
        assert!(!focus.interrupted(true));
        focus.window_minimized_event();
        focus.window_restored_event();
        assert!(!focus.interrupted(false));
        assert!(!focus.interrupted(true));
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use desktop_focus::DesktopFocus;

#[cfg(any(test, target_os = "android"))]
#[derive(Default)]
struct Clock {
    start: Option<Instant>,
    paused: Option<Instant>,
    excluded: Duration,
    generation: u64,
    keyboard_generation: u64,
}

#[cfg(any(test, target_os = "android"))]
impl Clock {
    fn status(&self) -> (bool, u64) {
        let paused = self.paused.is_some();
        (paused, self.generation * 2 - u64::from(paused))
    }

    fn take_keyboard_reset(&mut self, requested: bool) -> bool {
        if self.keyboard_generation == self.generation {
            return false;
        }
        self.keyboard_generation = self.generation;
        requested
    }

    fn set(&mut self, paused: bool, now: Instant) -> bool {
        if self.paused.is_some() == paused {
            return false;
        }
        if paused {
            self.paused = Some(now);
            self.generation += 1;
        } else if let Some(start) = self.paused.take() {
            if let Some(origin) = self.start {
                self.excluded += now.saturating_duration_since(start.max(origin));
            }
        }
        true
    }

    fn elapsed(&mut self, now: Instant) -> Duration {
        let start = *self.start.get_or_insert(now);
        self.paused
            .unwrap_or(now)
            .saturating_duration_since(start)
            .saturating_sub(self.excluded)
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use std::sync::{LazyLock, Mutex};

    #[derive(Default)]
    struct State {
        clock: Clock,
        audio: Option<Box<dyn Fn(bool) + Send>>,
    }

    static STATE: LazyLock<Mutex<State>> = LazyLock::new(Default::default);

    #[no_mangle]
    pub extern "system" fn Java_com_needy_desktop_MainActivity_gamePaused(_: *mut (), _: *mut (), paused: u8) {
        let mut state = STATE.lock().unwrap();
        if state.clock.set(paused != 0, Instant::now()) {
            if let Some(control) = &state.audio {
                control(paused != 0);
            }
        }
    }

    pub fn register(ctx: &quad_snd::AudioContext) {
        let mut state = STATE.lock().unwrap();
        let control = ctx.pause_control();
        if state.clock.paused.is_some() {
            control(true);
        }
        state.audio = Some(Box::new(control));
    }

    pub fn status() -> (bool, u64) {
        let mut state = STATE.lock().unwrap();
        let status = state.clock.status();
        let requested = super::super::SOFT_KB.load(std::sync::atomic::Ordering::Relaxed);
        let dismiss = state.clock.take_keyboard_reset(requested);
        drop(state);
        if dismiss {
            macroquad::miniquad::window::show_keyboard(false);
        }
        status
    }

    pub fn get_time() -> f64 {
        let mut state = STATE.lock().unwrap();
        state.clock.elapsed(Instant::now()).as_secs_f64()
    }
}

#[cfg(target_os = "android")]
pub use android::*;

#[test]
fn resume_discards_pending_input_even_after_a_paused_frame() {
    let mut clock = Clock::default();
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    assert_eq!(clock.elapsed(start), Duration::ZERO);
    let (paused, mut epoch) = clock.status();
    assert!(!paused);
    for t in [10, 110] {
        assert!(clock.set(true, at(t)));
        let (paused, background) = clock.status();
        assert!(paused);
        assert_ne!(background, epoch);
        assert!(clock.take_keyboard_reset(true));
        assert!(!clock.set(true, at(t + 20)));
        assert_eq!(clock.status(), (true, background));
        let frozen = clock.elapsed(at(t + 40));
        assert!(clock.set(false, at(t + 80)));
        let (paused, resumed) = clock.status();
        assert!(!paused);
        assert_ne!(resumed, background);
        assert_ne!(resumed, epoch);
        assert!(!clock.take_keyboard_reset(true));
        assert!(!clock.set(false, at(t + 90)));
        assert_eq!(clock.status(), (false, resumed));
        assert_eq!(clock.elapsed(at(t + 90)), frozen + Duration::from_millis(10));
        epoch = resumed;
    }
    assert_eq!(clock.elapsed(at(210)), Duration::from_millis(50));
}

#[test]
fn keyboard_reset_runs_once_even_when_pause_skips_rendering() {
    for frame_during_pause in [true, false] {
        let mut clock = Clock::default();
        let now = Instant::now();
        assert!(!clock.take_keyboard_reset(true));
        for requested in [true, false, true] {
            clock.set(true, now);
            if frame_during_pause {
                assert_eq!(clock.take_keyboard_reset(requested), requested);
            }
            clock.set(false, now);
            assert_eq!(clock.take_keyboard_reset(requested), requested && !frame_during_pause);
            assert!(!clock.take_keyboard_reset(true));
        }
    }
}

#[test]
fn pause_excludes_only_background_time() {
    let mut clock = Clock::default();
    let start = Instant::now();
    let at = |s| start + Duration::from_secs(s);
    assert_eq!(clock.elapsed(start), Duration::ZERO);
    assert!(!clock.set(false, start));
    for t in [1, 90] {
        assert!(clock.set(true, at(t)));
        let frozen = clock.elapsed(at(t));
        assert!(!clock.set(true, at(t + 1)));
        assert_eq!(clock.elapsed(at(t + 10)), frozen);
        assert!(clock.set(false, at(t + 60)));
        assert_eq!(clock.elapsed(at(t + 60)), frozen);
        assert!(!clock.set(false, at(t + 61)));
    }
    assert_eq!(clock.elapsed(at(180)), Duration::from_secs(60));
    assert_eq!(clock.generation, 2);
}

#[test]
fn startup_pause_does_not_delay_first_foreground_tick() {
    let start = Instant::now();
    let at = |s| start + Duration::from_secs(s);
    for first_read in [30, 75] {
        let mut clock = Clock::default();
        assert!(clock.set(true, start));
        if first_read < 60 {
            assert_eq!(clock.elapsed(at(first_read)), Duration::ZERO);
        }
        assert!(clock.set(false, at(60)));
        let origin = first_read.max(60);
        assert_eq!(clock.elapsed(at(origin)), Duration::ZERO);
        assert_eq!(clock.elapsed(at(origin + 1)), Duration::from_secs(1));
        assert_eq!(clock.generation, 1);
    }
}
