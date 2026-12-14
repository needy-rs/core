use std::time::{Duration, Instant};

#[derive(Default)]
struct Clock {
    paused: Option<Instant>,
    excluded: Duration,
    generation: u64,
}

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
