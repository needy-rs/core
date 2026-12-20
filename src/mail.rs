use crate::game::Game;
use crate::master::Table;
use crate::stream::{body, Lang};


pub fn rent_mail(sys: &Table, lang: Lang) -> String {
    sys.find("Event_Aim_Rent_Mail001").map(|r| body(r, lang).to_string()).unwrap_or_default()
}



pub fn window_event(g: &mut Game, name: &str) -> bool {
    match name {
        
        "Scenario_Yachin" => {
            g.windows.sounds.push("SE_Mail");
            g.windows.new_window("Mail", true);
            g.windows.new_window("YachinMail", true);
            true
        }
        
        "Event_AyasiiSystem_GotMail" => {
            g.windows.new_window("CrashMail", true);
            true
        }
        
        "Event_AyasiiSystem_Crasher" => {
            let mut rng = g.roll(u32::MAX);
            let opened = g.windows.crash_burst(30, &mut |n| {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                (rng >> 8) % n.max(1)
            });
            g.windows.sounds.extend(std::iter::repeat("SE_kari").take(opened));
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
