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
            Self { subscriber: register_input_subscriber(), focus: Focus::default() }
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
    paused: Option<Instant>,
    excluded: Duration,
    generation: u64,
}

#[cfg(any(test, target_os = "android"))]
impl Clock {
    fn set(&mut self, paused: bool, now: Instant) -> bool {
        if self.paused.is_some() == paused { return false; }
        if paused {
            self.paused = Some(now);
            self.generation += 1;
        } else if let Some(start) = self.paused.take() {
            self.excluded += now.saturating_duration_since(start);
        }
        true
    }

    fn offset(&self, now: Instant) -> Duration {
        self.excluded + self.paused.map_or(Duration::ZERO, |start| now.saturating_duration_since(start))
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
            if let Some(control) = &state.audio { control(paused != 0); }
        }
    }

    pub fn register(ctx: &quad_snd::AudioContext) {
        let mut state = STATE.lock().unwrap();
        let control = ctx.pause_control();
        if state.clock.paused.is_some() { control(true); }
        state.audio = Some(Box::new(control));
    }

    pub fn status() -> (bool, u64) {
        let state = STATE.lock().unwrap();
        (state.clock.paused.is_some(), state.clock.generation)
    }

    pub fn get_time() -> f64 {
        static START: LazyLock<Instant> = LazyLock::new(Instant::now);
        let state = STATE.lock().unwrap();
        let start = *START;
        let now = Instant::now();
        now.saturating_duration_since(start).saturating_sub(state.clock.offset(now)).as_secs_f64()
    }
}

#[cfg(target_os = "android")]
pub use android::*;

#[test]
fn pause_excludes_only_background_time() {
    let mut clock = Clock::default();
    let start = Instant::now();
    let at = |s| start + Duration::from_secs(s);
    assert!(!clock.set(false, start));
    for t in [1, 90] {
        assert!(clock.set(true, at(t)));
        assert!(!clock.set(true, at(t + 1)));
        assert_eq!(clock.offset(at(t + 10)), clock.excluded + Duration::from_secs(10));
        assert!(clock.set(false, at(t + 60)));
        assert!(!clock.set(false, at(t + 61)));
    }
    assert_eq!(clock.offset(at(180)), Duration::from_secs(120));
    assert_eq!(clock.generation, 2);
}
