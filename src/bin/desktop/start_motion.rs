#[derive(Default)]
pub struct StartMotion {
    opening: bool,
    since_ms: Option<u64>,
    from: f32,
}

impl StartMotion {
    const DURATION_MS: u64 = 100;

    fn elapsed(&self, now_ms: u64) -> u64 {
        self.since_ms
            .map_or(Self::DURATION_MS, |since| now_ms.saturating_sub(since))
    }

    fn finished(&self, now_ms: u64) -> bool {
        self.elapsed(now_ms) >= Self::DURATION_MS
    }

    fn fraction(&self, now_ms: u64) -> f32 {
        let target = if self.opening { 1.0 } else { 0.0 };
        if self.finished(now_ms) {
            return target;
        }
        let t = self.elapsed(now_ms) as f32 / Self::DURATION_MS as f32;
        self.from + (target - self.from) * (t * std::f32::consts::FRAC_PI_2).sin()
    }

    pub fn update(&mut self, open: bool, now_ms: u64) {
        if open != self.opening {
            self.from = if open { 0.0 } else { self.fraction(now_ms) };
            self.opening = open;
            self.since_ms = Some(now_ms);
        }
    }

    pub fn visible(&self, now_ms: u64) -> bool {
        self.opening || !self.finished(now_ms)
    }

    pub fn accepts_outside_click(&self, now_ms: u64) -> bool {
        self.opening && self.finished(now_ms)
    }

    pub fn offset_y(&self, height: f32, now_ms: u64) -> f32 {
        (self.fraction(now_ms) - 1.0) * (height + 48.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_opens_with_out_sine_before_enabling_outside_clicks() {
        let mut motion = StartMotion::default();
        assert!(!motion.visible(0));
        motion.update(true, 10);
        assert!(motion.visible(10));
        assert_eq!(motion.offset_y(152.0, 10), -200.0);
        motion.update(true, 60);
        assert!((motion.offset_y(152.0, 60) + 58.57864).abs() < 0.001);
        assert!(!motion.accepts_outside_click(109));
        assert!(motion.accepts_outside_click(110));
        assert_eq!(motion.offset_y(152.0, 110), 0.0);
    }

    #[test]
    fn start_closes_from_current_position_for_a_full_duration() {
        let mut motion = StartMotion::default();
        motion.update(true, 0);
        let interrupted = motion.offset_y(152.0, 50);
        motion.update(false, 50);
        assert_eq!(motion.offset_y(152.0, 50), interrupted);
        assert!(!motion.accepts_outside_click(50));
        motion.update(false, 100);
        assert!((motion.offset_y(152.0, 100) + 158.57864).abs() < 0.001);
        assert!(motion.visible(149));
        assert!(!motion.visible(150));
        assert_eq!(motion.offset_y(152.0, 150), -200.0);
    }

    #[test]
    fn immediate_hide_keeps_showing_flag_until_the_hide_deadline() {
        let mut motion = StartMotion::default();
        motion.update(true, 10);
        motion.update(false, 10);
        assert_eq!(motion.offset_y(152.0, 109), -200.0);
        assert!(!motion.accepts_outside_click(109));
        assert!(motion.visible(109));
        assert!(!motion.visible(110));
    }

    #[test]
    fn start_show_resets_position_after_hide() {
        let mut motion = StartMotion::default();
        motion.update(true, 0);
        motion.update(false, 200);
        assert!(!motion.accepts_outside_click(200));
        assert_eq!(motion.offset_y(252.0, 200), 0.0);
        motion.update(true, 300);
        assert_eq!(motion.offset_y(252.0, 300), -300.0);
    }
}
