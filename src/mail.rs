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
        if !skip && now < deadline {
            return false;
        }
        if self.letter_opened {
            return true;
        }
        self.letter_opened = true;
        g.windows.new_window("YachinMail", true);
        self.deadline = Some(now + wait);
        false
    }
}

pub(crate) struct PopupBurst {
    rng: u32,
    remaining: u8,
    next: Option<u64>,
}

impl PopupBurst {
    pub(crate) fn new(g: &mut Game) -> Self {
        let mut burst = Self {
            rng: g.roll(u32::MAX),
            remaining: 30,
            next: None,
        };
        burst.open(g);
        burst
    }

    fn open(&mut self, g: &mut Game) {
        if g.windows.new_window_random("CrashNakami", &mut |n| {
            self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.rng >> 8) % n.max(1)
        }) {
            g.windows.sounds.push("SE_kari");
        }
        self.remaining -= 1;
    }

    pub(crate) fn tick(&mut self, g: &mut Game, now: u64) -> bool {
        if let Some(next) = self.next {
            if now < next {
                return false;
            }
            if self.remaining == 0 {
                return true;
            }
            self.open(g);
        }
        self.next = Some(now + 4);
        false
    }
}

pub fn rent_mail(sys: &Table, lang: Lang) -> String {
    sys.find("Event_Aim_Rent_Mail001")
        .map(|r| body(r, lang).to_string())
        .unwrap_or_default()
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
            while burst.remaining > 0 {
                burst.open(g);
            }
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
    fn interview_requires_over_half_a_million_followers_and_unused_event() {
        use crate::status::StatusType::{Follower, Love, Stress, Yami};
        let mut g = Game::new();
        for stat in [Love, Stress, Yami] {
            g.status.set(stat, 40);
        }
        let event = "Event_MailInterview";
        for (followers, done, eligible) in [(500_000, false, false), (500_001, false, true), (500_001, true, false)] {
            g.status.set(Follower, followers);
            let history = if done { vec![event.to_owned()] } else { vec![] };
            let mut size = 0;
            let pick = |roll: &mut dyn FnMut(u32) -> u32| crate::uzagarami::pick(&g.status, &[], &history, roll);
            pick(&mut |n| {
                size = n;
                0
            });
            assert_eq!(
                (0..size).any(|i| pick(&mut |_| i) == event),
                eligible,
                "{followers}, {done}"
            );
        }
    }

    #[test]
    fn interview_rejects_invalid_choices_and_shows_only_selected_articles() {
        use crate::dialogue::Step;
        let mut g = Game::new();
        let mut r = crate::runner::Runner::new();
        r.enqueue("Event_MailInterview");
        r.start_next_pc(&mut g).unwrap();
        let mut articles = Vec::new();
        let mut choices = [2, 0, 1, 2].into_iter();
        while let Some(step) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
            match step {
                Step::Say(line) => {
                    if line.id.contains("_Kiji") {
                        articles.push(line.id.clone());
                    }
                    assert!(r.advance());
                }
                Step::Choice(_) => {
                    assert!(r.choose(&mut g, 3).is_none());
                    r.choose(&mut g, choices.next().unwrap()).unwrap();
                }
            }
        }
        assert_eq!(
            articles,
            [3, 4, 8, 12].map(|n| format!("Event_MailInterbiew_Kiji{n:03}"))
        );
    }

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
            assert_eq!(
                runner.wait_for_rent(&mut g, opened + if skip { 4399 } else { 4400 }, skip),
                skip
            );
            assert!(!runner.wait_for_rent(&mut g, opened + 4401, false));
            assert_eq!(g.windows.take_sounds().iter().filter(|s| **s == "SE_Mail").count(), 1);
            assert!(runner.advance());
        }
    }

    #[test]
    fn rent_letter_text_from_table() {
        let t = master::system_text();
        let en = rent_mail(&t, Lang::En);
        assert!(
            en.starts_with("Dear P,") && en.contains("Saito from XY Creations") && en.contains("Account 123-45678")
        );
        assert!(rent_mail(&t, Lang::Jp).len() > 20);

        let ru = rent_mail(&t, Lang::Ru);
        assert!(ru.contains("Сайто") && ru.contains("123-45678"));
        assert!(
            !ru.chars()
                .any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff)),
            "{ru}"
        );
        assert_eq!(
            ru,
            t.find("Event_Aim_Rent_Mail001")
                .map(|r| body(r, Lang::Ru).to_string())
                .unwrap()
        );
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
        assert_eq!(g.windows.list().iter().filter(|w| w.app == "CrashNakami").count(), 1);
        assert!(crate::actionfx::event_effects(crash_mail_submit(), &g.status, false).is_empty());
        let mut now = 100;
        for count in 1..=30 {
            r.tick_mail(&mut g, now);
            r.tick_mail(&mut g, now + 3);
            assert_eq!(
                g.windows.list().iter().filter(|w| w.app == "CrashNakami").count(),
                count
            );
            assert_eq!(g.windows.take_sounds(), ["SE_kari"]);
            assert!(r.finish(&mut g).is_none());
            now += if count == 2 { 80 } else { 4 };
        }
        r.tick_mail(&mut g, now);
        assert_eq!(r.finish(&mut g).as_deref(), Some(crash_mail_submit()));
    }

    #[test]
    fn crasher_randomizes_each_new_popup_inside_the_window_parent() {
        let mut g = Game::new();
        g.rng = 12345;
        let mut burst = PopupBurst::new(&mut g);
        let mut previous = Vec::new();
        for i in 0..30 {
            assert!(!burst.tick(&mut g, i * 4));
            let windows: Vec<_> = g.windows.list().iter().filter(|w| w.app == "CrashNakami").collect();
            assert_eq!(windows.len(), i as usize + 1);
            for &(id, x, y) in &previous {
                assert!(windows.iter().any(|w| (w.id, w.x, w.y) == (id, x, y)));
            }
            let w = windows
                .iter()
                .find(|w| !previous.iter().any(|&(id, _, _)| id == w.id))
                .unwrap();
            assert!(w.x >= 0.0 && w.x + w.w <= crate::windows::CANVAS.0 - 2.0 * crate::scene::SIDE_BAR_W);
            assert!((w.h..=crate::windows::CANVAS.1).contains(&w.y));
            previous.push((w.id, w.x, w.y));
        }
        assert!(previous.iter().any(|&(_, x, _)| x != previous[0].1));
        assert!(previous.iter().any(|&(_, _, y)| y != previous[0].2));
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
            assert_eq!(
                g.windows.list().iter().filter(|w| w.app == "CrashNakami").count(),
                expected
            );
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
