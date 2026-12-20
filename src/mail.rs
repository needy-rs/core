use crate::game::Game;
use crate::master::Table;
use crate::stream::{body, Lang};

#[derive(Default)]
pub(crate) struct RentIntro {
    deadline: Option<u64>,
    letter_opened: bool,
}

impl RentIntro {
    pub(crate) fn tick(&mut self, g: &mut Game, now: u64, skip: bool) -> bool {
        let wait = u64::from(crate::live::SLOW);
        let Some(deadline) = self.deadline else {
            g.windows.sounds.push("SE_Mail");
            g.windows.new_window("Mail", true);
            self.deadline = Some(now + wait);
            return false;
        };
        if !skip && now < deadline { return false; }
        if self.letter_opened { return true; }
        self.letter_opened = true;
        g.windows.new_window("YachinMail", true);
        self.deadline = Some(now + wait);
        false
    }
}

pub(crate) struct PopupBurst {
    rng: u32,
    remaining: u8,
    next: u64,
}

impl PopupBurst {
    pub(crate) fn new(g: &mut Game) -> Self {
        Self { rng: g.roll(u32::MAX), remaining: 30, next: 0 }
    }

    pub(crate) fn tick(&mut self, g: &mut Game, now: u64) -> bool {
        if now < self.next { return false; }
        if self.remaining == 0 { return true; }
        if g.windows.new_window_random("CrashNakami", &mut |n| {
            self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.rng >> 8) % n.max(1)
        }) {
            g.windows.sounds.push("SE_kari");
        }
        self.remaining -= 1;
        self.next = now + 4;
        false
    }
}


pub fn rent_mail(sys: &Table, lang: Lang) -> String {
    sys.find("Event_Aim_Rent_Mail001").map(|r| body(r, lang).to_string()).unwrap_or_default()
}



pub fn window_event(g: &mut Game, name: &str) -> bool {
    match name {
        
        "Scenario_Yachin" => {
            let mut intro = RentIntro::default();
            intro.tick(g, 0, false);
            intro.tick(g, 0, true);
            true
        }
        
        "Event_AyasiiSystem_GotMail" => {
            g.windows.new_window("CrashMail", true);
            true
        }
        
        "Event_AyasiiSystem_Crasher" => {
            let mut burst = PopupBurst::new(g);
            while !burst.tick(g, burst.next) {}
            true
        }
        _ => false,
    }
}


pub fn crash_mail_submit() -> &'static str {
    "Event_AyasiiSystem_Crasher"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn rent_letter_waits_twice_before_jine_and_skips_one_stage_per_click() {
        for skip in [false, true] {
            let mut g = Game::new();
            let mut runner = crate::runner::Runner::new();
            runner.enqueue("Scenario_Yachin");
            runner.start_next_pc(&mut g).unwrap();
            assert!(crate::actionfx::event_effects("Scenario_Yachin", &g.status, false).is_empty());
            assert!(runner.wait_for_rent(&mut g, 100, true));
            assert!(g.windows.is_app_open("Mail"));
            assert!(runner.wait_for_rent(&mut g, 4499, false));
            assert!(!g.windows.is_app_open("YachinMail"));
            assert!(!runner.advance());
            let opened = if skip { 4499 } else { 4600 };
            assert!(runner.wait_for_rent(&mut g, opened, skip));
            assert!(g.windows.is_app_open("YachinMail"));
            assert!(runner.finish(&mut g).is_none());
            assert!(runner.wait_for_rent(&mut g, opened + 4399, false));
            assert_eq!(runner.wait_for_rent(&mut g, opened + if skip { 4399 } else { 4400 }, skip), skip);
            assert!(!runner.wait_for_rent(&mut g, opened + 4401, false));
            assert_eq!(g.windows.take_sounds().iter().filter(|s| **s == "SE_Mail").count(), 1);
            assert!(runner.advance());
        }
    }

    #[test]
    fn rent_letter_text_from_table() {
        let t = master::system_text();
        let en = rent_mail(&t, Lang::En);
        assert!(en.starts_with("Dear P,") && en.contains("Saito from XY Creations") && en.contains("Account 123-45678"));
        assert!(rent_mail(&t, Lang::Jp).len() > 20);
        
        let ru = rent_mail(&t, Lang::Ru);
        assert!(ru.contains("Сайто") && ru.contains("123-45678"));
        assert!(!ru.chars().any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff)), "{ru}");
        assert_eq!(ru, t.find("Event_Aim_Rent_Mail001").map(|r| body(r, Lang::Ru).to_string()).unwrap());
    }

    #[test]
    fn yachin_opens_mail_windows_with_sound() {
        let mut g = Game::new();
        assert!(window_event(&mut g, "Scenario_Yachin"));
        assert!(g.windows.is_app_open("Mail") && g.windows.is_app_open("YachinMail"));
        assert!(g.windows.take_sounds().contains(&"SE_Mail"));
        assert!(!window_event(&mut g, "Event_Sea"));
    }

    #[test]
    fn desktop_crash_popups_wait_four_ms_between_frames_and_after_last() {
        let mut g = Game::new();
        let mut r = crate::runner::Runner::new();
        r.enqueue(crash_mail_submit());
        r.start_next_pc(&mut g).unwrap();
        assert!(crate::actionfx::event_effects(crash_mail_submit(), &g.status, false).is_empty());
        let mut now = 100;
        for count in 1..=30 {
            r.tick_mail(&mut g, now);
            r.tick_mail(&mut g, now + 3);
            assert_eq!(g.windows.list().iter().filter(|w| w.app == "CrashNakami").count(), count);
            assert_eq!(g.windows.take_sounds(), ["SE_kari"]);
            assert!(r.finish(&mut g).is_none());
            now += if count == 2 { 80 } else { 4 };
        }
        r.tick_mail(&mut g, now);
        assert_eq!(r.finish(&mut g).as_deref(), Some(crash_mail_submit()));
    }

    #[test]
    fn spam_mail_then_crasher_floods_screen() {
        let mut g = Game::new();
        assert!(window_event(&mut g, "Event_AyasiiSystem_GotMail"));
        assert!(g.windows.is_app_open("CrashMail"));
        assert_eq!(crash_mail_submit(), "Event_AyasiiSystem_Crasher");
        assert!(window_event(&mut g, crash_mail_submit()));
        assert_eq!(g.windows.list().iter().filter(|w| w.app == "CrashNakami").count(), 30);
    }

    #[test]
    fn crash_mail_reentry_reuses_letter_but_sounds_each_popup() {
        let mut g = Game::new();
        g.windows.take_sounds();
        for _ in 0..2 {
            assert!(window_event(&mut g, "Event_AyasiiSystem_GotMail"));
        }
        assert_eq!(g.windows.take_sounds(), ["SE_kari"]);
        for expected in [30, 60] {
            assert!(window_event(&mut g, crash_mail_submit()));
            assert_eq!(g.windows.take_sounds(), ["SE_kari"; 30]);
            assert_eq!(g.windows.list().iter().filter(|w| w.app == "CrashNakami").count(), expected);
        }
    }

    #[test]
    fn runner_hooks_window_events() {
        let mut g = Game::new();
        let mut r = crate::runner::Runner::new();
        r.enqueue("Event_AyasiiSystem_GotMail");
        r.start_next(&mut g);
        assert!(g.windows.is_app_open("CrashMail"));
    }
}
