use crate::game::Game;
use crate::master::Table;
use crate::stream::{body, Lang};

/// Текст письма о квартплате (`Event_Aim_Rent_Mail001`, окно `YachinMail`).
pub fn rent_mail(sys: &Table, lang: Lang) -> String {
    sys.find("Event_Aim_Rent_Mail001").map(|r| body(r, lang).to_string()).unwrap_or_default()
}

/// События оригинала, которые только открывают/раскладывают окна почты.
/// Возвращает `true`, если событие обработано.
pub fn window_event(g: &mut Game, name: &str) -> bool {
    match name {
        // `Scenario_Yachin`: звук письма, окна `Mail` и `YachinMail`
        "Scenario_Yachin" => {
            g.windows.sounds.push("SE_Mail");
            g.windows.new_window("Mail", true);
            g.windows.new_window("YachinMail", true);
            true
        }
        // `Event_AyasiiSystem_GotMail`: приходит подозрительное письмо
        "Event_AyasiiSystem_GotMail" => {
            g.windows.new_window("CrashMail", true);
            true
        }
        // `Event_AyasiiSystem_Crasher` (кнопка в `MeiwakuMail`): 30 случайных окон
        "Event_AyasiiSystem_Crasher" => {
            let mut rng = g.roll(u32::MAX);
            g.windows.crash_burst(30, &mut |n| {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                (rng >> 8) % n.max(1)
            });
            true
        }
        _ => false,
    }
}

/// Кнопка «открыть» в `MeiwakuMail.OnSubmit`: ставит событие краша.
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
        // Ru-письмо — та же строка `Event_Aim_Rent_Mail001` из таблицы, без японского текста префаба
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
    fn runner_hooks_window_events() {
        let mut g = Game::new();
        let mut r = crate::runner::Runner::new();
        r.enqueue("Event_AyasiiSystem_GotMail");
        r.start_next(&mut g);
        assert!(g.windows.is_app_open("CrashMail"));
    }
}
