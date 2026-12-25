







pub const FADE_IN_S: f32 = 0.4;

pub const FADE_OUT_S: f32 = 0.2;

pub const SE_FADE_IN: &str = "SE_Tetehen";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    
    FadingIn,
    
    Shown,
    
    FadingOut,
    
    Done,
}


#[derive(Debug, Clone)]
pub struct ChipGet {
    
    pub alpha: String,
    pub level: i32,
    pub phase: Phase,
    
    t0: f32,
    
    from: f32,
    
    sound_at: Option<f32>,
}

impl ChipGet {
    pub fn start(alpha: impl Into<String>, level: i32, now: f32) -> Self {
        Self {
            alpha: alpha.into(),
            level,
            phase: Phase::FadingIn,
            t0: now,
            from: 0.0,
            sound_at: Some(now + FADE_IN_S),
        }
    }

    
    pub fn cover_alpha(&self, now: f32) -> f32 {
        let t = (now - self.t0).max(0.0);
        match self.phase {
            Phase::FadingIn => 1.0 - (1.0 - t / FADE_IN_S).max(0.0).powi(2),
            Phase::Shown => 1.0,
            Phase::FadingOut => self.from * (1.0 - t / FADE_OUT_S).max(0.0).powi(2),
            Phase::Done => 0.0,
        }
    }

    
    pub fn is_getting(&self) -> bool {
        self.phase != Phase::Done
    }

    
    pub fn blocks_clicks(&self) -> bool {
        self.phase != Phase::Done
    }

    
    
    pub fn update(&mut self, now: f32) -> Option<&'static str> {
        if self.phase == Phase::FadingOut && now >= self.t0 + FADE_OUT_S {
            self.phase = Phase::Done;
        }
        if self.sound_at.is_some_and(|at| now >= at) {
            self.sound_at = None;
            if self.phase == Phase::FadingIn {
                self.phase = Phase::Shown;
            }
            return Some(SE_FADE_IN);
        }
        None
    }

    
    pub fn begin_close(&mut self, now: f32) {
        if matches!(self.phase, Phase::FadingOut | Phase::Done) {
            return;
        }
        self.from = self.cover_alpha(now);
        self.phase = Phase::FadingOut;
        self.t0 = now;
    }

    pub fn finished(&self) -> bool {
        self.phase == Phase::Done
    }

    pub fn pending_sound_at(&self) -> Option<f32> {
        self.sound_at
    }
}



pub fn parse_chip_event(name: &str) -> Option<(String, i32)> {
    let rest = name.strip_prefix("ChipGet_")?;
    let (alpha, level) = rest.rsplit_once('_')?;
    let level = level.parse::<i32>().ok()?;
    if alpha.is_empty() || level <= 0 {
        return None;
    }
    Some((alpha.to_string(), level))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_only_chip_events_with_level() {
        assert_eq!(parse_chip_event("ChipGet_Zatudan_2"), Some(("Zatudan".into(), 2)));
        assert_eq!(parse_chip_event("ChipGet_Darkness_2"), Some(("Darkness".into(), 2)));
        assert_eq!(parse_chip_event("ChipGet_Show"), None);
        assert_eq!(parse_chip_event("ChipGet_Zatudan_x"), None);
        assert_eq!(parse_chip_event("SetJineSeparator"), None);
    }

    #[test]
    fn fade_in_then_sound_then_close() {
        let mut c = ChipGet::start("Imbouron", 1, 10.0);
        assert!(c.is_getting() && c.blocks_clicks());
        assert_eq!(c.cover_alpha(10.0), 0.0);
        assert_eq!(c.update(10.2), None, "звук ещё рано");
        assert!((c.cover_alpha(10.2) - 0.75).abs() < 1e-5);
        assert_eq!(c.update(10.4), Some(SE_FADE_IN), "SE_Tetehen в конце проявления");
        assert_eq!(c.phase, Phase::Shown);
        assert_eq!(c.cover_alpha(11.0), 1.0);
        assert_eq!(c.update(11.0), None, "звук не повторяется");
        c.begin_close(11.0);
        assert!(c.is_getting() && c.blocks_clicks(), "пока гаснет, клики ещё блокируются");
        assert!((c.cover_alpha(11.1) - 0.25).abs() < 1e-5);
        assert_eq!(c.update(11.2), None);
        assert!(c.finished());
        assert!(!c.is_getting() && !c.blocks_clicks());
        assert_eq!(c.cover_alpha(11.2), 0.0);
    }

    #[test]
    fn closing_before_fade_in_finishes_still_works() {
        let mut c = ChipGet::start("Zatudan", 3, 0.0);
        c.update(0.1);
        c.begin_close(0.1);
        assert_eq!(c.phase, Phase::FadingOut);
        assert!((c.cover_alpha(0.1) - 0.4375).abs() < 1e-5);
        assert!((c.cover_alpha(0.2) - 0.109375).abs() < 1e-5);
        assert_eq!(c.update(0.3), None);
        assert!(c.finished());
        assert_eq!(c.pending_sound_at(), Some(FADE_IN_S));
        assert_eq!(c.update(0.4), Some(SE_FADE_IN));
        assert_eq!(c.pending_sound_at(), None);
        assert!(c.finished());
    }

    #[test]
    fn close_releases_input_at_the_deadline_after_a_long_session() {
        let mut c = ChipGet::start("Zatudan", 3, 1023.0);
        assert_eq!(c.update(1024.0), Some(SE_FADE_IN));
        c.begin_close(1024.0);
        assert_eq!(c.update(1024.199), None);
        assert!(c.blocks_clicks());
        assert_eq!(c.update(1024.2), None);
        assert!(!c.blocks_clicks());
        assert!(!c.is_getting());
        assert_eq!(c.cover_alpha(1024.2), 0.0);
    }

    #[test]
    fn reveal_and_close_wait_until_their_deadlines() {
        let mut c = ChipGet::start("Zatudan", 3, 0.0);
        assert_eq!(c.update(0.399995), None);
        assert_eq!(c.phase, Phase::FadingIn);
        assert_eq!(c.update(0.4), Some(SE_FADE_IN));
        c.begin_close(0.4);
        assert_eq!(c.update(0.599995), None);
        assert!(c.blocks_clicks());
        assert_eq!(c.update(0.6), None);
        assert!(c.finished());
    }

    #[test]
    fn repeated_click_keeps_first_close_deadline_and_intro_sound() {
        let mut c = ChipGet::start("Zatudan", 3, 0.0);
        c.begin_close(0.3);
        c.begin_close(0.35);
        assert_eq!(c.update(0.4), Some(SE_FADE_IN));
        assert_eq!(c.phase, Phase::FadingOut);
        assert!(c.blocks_clicks());
        assert_eq!(c.update(0.5), None);
        assert!(c.finished());
        assert_eq!(c.cover_alpha(0.9), 0.0);
    }
}
