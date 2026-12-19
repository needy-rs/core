use super::{Game, Runner};
use crate::events::DayEvent;
use crate::game::ActionStatus::{Executable, Invisible, Yada};
use crate::status::StatusType::*;

fn play(r: &mut Runner, g: &mut Game, name: &str, choice: usize) {
    assert_eq!(r.start_next(g).unwrap().event, name);
    while !r.current.as_ref().unwrap().finished() {
        if !r.advance() {
            let dialogue = r.current.as_mut().unwrap().dialogue.as_mut().unwrap();
            if dialogue.awaiting_freeform() {
                dialogue.submit_freeform("OK").unwrap();
            } else {
                r.choose(g, choice).expect(name);
                if name == "Event_MV_shuroku" {
                    for (_, fx) in r.take_branch_fx() {
                        match fx {
                            super::Fx::BranchState(op) => r.apply_scheduled_state(g, &op),
                            super::Fx::NotifyTime(n) => g.notifications.add_time_passing(
                                n, g.status.get(DayPart), crate::master::system_text_cached(), true,
                            ),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    assert_eq!(r.finish(g).as_deref(), Some(name));
}

fn morning(r: &mut Runner, g: &mut Game, day: i32) {
    assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (day, 0));
    assert!(r.queued().is_empty());
    assert!(g.shortcuts_enabled && !g.neta_choose_enabled());
    assert_eq!(g.action_status("SleepToTwilight"), Executable, "day {day}");
    assert_eq!(g.action_status("SleepToNight"), Executable);
    assert!(!g.pending_day_notifier && g.notifications.is_empty());
}

fn overnight(r: &mut Runner, g: &mut Game, expected: &[&str]) {
    let day = g.status.get(DayIndex);
    for event in g.time_passing(3 - g.status.get(DayPart), &mut |_| 99) {
        r.enqueue(&event);
    }
    finish_night(r, g, day, expected);
}

fn finish_night(r: &mut Runner, g: &mut Game, day: i32, expected: &[&str]) {
    assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (day, 4));
    assert_eq!(g.pending_day_notifier, !expected.contains(&"DayPassing"));
    assert_eq!(r.queued(), expected);
    for event in expected {
        g.day_notifier_tick(r.queued().is_empty(), g.tweet_queue.is_empty());
        assert!(g.notifications.is_empty());
        play(r, g, event, 0);
    }
    if !expected.contains(&"DayPassing") {
        assert_eq!(g.status.get(DayIndex), day);
        for _ in 0..2 {
            g.day_notifier_tick(r.queued().is_empty(), g.tweet_queue.is_empty());
        }
        let mut notes = std::mem::take(&mut g.notifications);
        assert_eq!(notes.len(), 1);
        let id = notes.list()[0].id;
        for event in notes.click(id, g).unwrap().events {
            r.enqueue(&event);
        }
        assert!(notes.click(id, g).is_none());
        g.notifications = notes;
        assert_eq!(r.queued(), ["DayPassing"]);
        play(r, g, "DayPassing", 0);
    }
    morning(r, g, day + 1);
}

#[test]
fn tutorial_reply_waits_only_for_fast_before_day_passing() {
    let event = "Scenario_loop1_day0_night_AfterHaisin";
    for choice in 0..2 {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue(event);
        r.start_next(&mut g).unwrap();
        while !r.current.as_ref().unwrap().finished() && r.advance() {}
        let reply = r.choose(&mut g, choice).unwrap();
        assert_eq!(reply.id, format!("Day0_JINE023_Oprtion00{}", choice + 1));
        assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), super::wait_ms("Constants.FAST"));
        let mut lines = Vec::new();
        while let Some(step) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
            let crate::dialogue::Step::Say(line) = step else { panic!() };
            lines.push(line.id.clone());
            assert!(r.advance());
        }
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[5], "Day0_JINE030");
        assert_eq!(r.finish(&mut g).as_deref(), Some(event));
        assert_eq!(r.queued(), ["DayPassing"]);
        assert!(!g.pending_day_notifier);
    }
}

#[test]
fn fresh_tutorial_through_rent_and_day_30() {
    for choice in 0..2 {
        let mut g = Game::new();
        let mut r = Runner::new();
        assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (1, 2));
        assert_eq!(g.day_event(), DayEvent::None);
        for event in g.enter_night(&mut |_| 99) {
            r.enqueue(&event);
        }
        play(&mut r, &mut g, "Scenario_loop1_day0_night", 0);
        assert!(r.queued().is_empty());
        r.enqueue("Scenario_loop1_day0_night_AfterLogin");
        play(&mut r, &mut g, "Scenario_loop1_day0_night_AfterLogin", choice);
        assert_eq!(r.queued(), ["Action_HaishinStart"]);
        r.remove_queued("Action_HaishinStart");
        r.enqueue("Scenario_loop1_day0_night_AfterHaisin");
        let followers = g.status.get(Follower);
        let stress = g.status.get(Stress);
        for (_, fx) in crate::actionfx::event_effects("Scenario_loop1_day0_night_AfterHaisin", &g.status, false) {
            if let super::Fx::Tweet(id) = fx {
                g.add_tweet(&crate::master::tweet(), &id);
            }
        }
        g.shoot_all_tweets();
        assert_eq!(g.tweet_history, ["Day0_Poketter_001"]);
        play(&mut r, &mut g, "Scenario_loop1_day0_night_AfterHaisin", choice);
        assert_eq!(g.status.get(Follower), followers + 1000);
        assert_eq!(g.status.get(Stress), stress + 10);
        assert_eq!(r.queued(), ["DayPassing"]);
        assert_eq!(g.status.get(DayIndex), 1);
        play(&mut r, &mut g, "DayPassing", 0);
        morning(&mut r, &mut g, 2);
        let DayEvent::Event(name) = g.day_event() else { panic!() };
        r.enqueue(&name);
        play(&mut r, &mut g, "Scenario_loop1_day1_day", 0);
        assert!(g.time_passing(2, &mut |_| 99).is_empty());
        assert!(g.neta_choose_enabled());
        for event in g.enter_night(&mut |_| 99) {
            r.enqueue(&event);
        }
        assert_eq!(r.queued().last(), Some(&"Scenario_loop1_day1_night"));
        while let Some(name) = r.queued().first().map(|n| n.to_string()) {
            play(&mut r, &mut g, &name, 0);
        }
        overnight(&mut r, &mut g, &["DayPassing"]);
        let DayEvent::Event(name) = g.day_event() else { panic!() };
        r.enqueue(&name);
        play(&mut r, &mut g, "Scenario_Yachin", 0);
        assert!(g.windows.is_app_open("YachinMail"));
        morning(&mut r, &mut g, 3);
        if choice == 0 {
            through_day_30(&mut r, &mut g);
        }
    }
}

fn command(r: &mut Runner, g: &mut Game, action: &str) {
    use crate::game::ActionResult;
    assert!(g.commands_enabled && g.shortcuts_enabled && !g.moved);
    assert!(r.queued().is_empty() && g.notifications.is_empty());
    assert_eq!(g.action_status(action), Executable);
    if g.status.get(DayPart) == 2 {
        assert_eq!(g.try_action(action), Ok(ActionResult::NeedsTimePassConfirm));
        let id = crate::commands::choose_command(action, &g.status, g.status.is_today_gangimari).unwrap();
        assert!(g.confirm_action(&id));
    } else {
        assert_eq!(g.try_action(action), Ok(ActionResult::Done));
    }
    for event in g.get_hinted_chip(action) {
        r.enqueue(&event);
        play(r, g, &event, 0);
    }
}

fn advance_slots(r: &mut Runner, g: &mut Game, slots: i32) {
    assert_eq!(g.action_status("InternetYoutube"), Yada);
    assert!(r.queued().is_empty());
    let mut notes = std::mem::take(&mut g.notifications);
    assert_eq!(notes.len(), 1);
    let id = notes.list()[0].id;
    let click = notes.click(id, g).unwrap();
    let event = format!("TimePassing{slots}");
    assert_eq!(click.events, [event.as_str()]);
    assert!(notes.click(id, g).is_none());
    g.notifications = notes;
    r.enqueue(&click.events[0]);
    play(r, g, &event, 0);
}

#[test]
fn ignored_jine_otakutalk_card_then_next_action() {
    let mut g = Game::new();
    let mut r = Runner::new();
    g.status.set(DayIndex, 4);
    g.status.set(DayPart, 0);
    let mut notes = std::mem::take(&mut g.notifications);
    notes.on_jine_message(&mut g, false, "Event_Hairstyle_JINE001");
    g.notifications = notes;
    let action = "InternetYoutube";
    let body = g.begin_staged_action(action, false, false).unwrap();
    let rewards = g.finish_rest_body(body).unwrap();
    assert!(g.apply_staged_rewards(rewards));
    assert!(g.finish_unread_penalty());
    assert_eq!(g.midokumushi, 1);
    assert_eq!(g.shoot_all_tweets().len(), 1);
    assert!(!g.windows.is_app_open("Jine"));
    assert!(g.prepare_hinted_chip(action));
    assert!(g.windows.is_app_open("Jine"));
    assert!(!g.neta.got_alpha.contains(&("Otakutalk", 1)));
    let events = g.get_hinted_chip(action);
    assert_eq!(events, ["SetJineSeparator", "ChipGet_Otakutalk_1", "ChipGet_Show"]);
    for event in &events { r.enqueue(event); }
    for event in &events {
        assert!(g.moved && !g.awaiting_notification());
        play(&mut r, &mut g, event, 0);
    }
    assert!(g.neta.got_alpha.contains(&("Otakutalk", 1)));
    g.finish_action_turn();
    assert!(!g.moved && g.awaiting_notification());
    advance_slots(&mut r, &mut g, 1);
    assert_eq!(g.status.get(DayPart), 1);
    assert_eq!(g.action_block("EntameGame"), None);
    assert_eq!(g.try_action("EntameGame"), Ok(crate::game::ActionResult::Done));
    assert_eq!(g.midokumushi, 1);
}

fn through_day_30(r: &mut Runner, g: &mut Game) {
    let tweets = crate::master::tweet();
    for day in 3..30 {
        if day != 3 {
            let fixed = match day {
                5 => Some("Event_Wishlist_day1"),
                6 => Some("Event_Wishlist_day2_1"),
                10 => Some("Scenario_Angel1"),
                20 => Some("Event_Day20"),
                _ => None,
            };
            let name = if let Some(name) = fixed {
                assert_eq!(g.day_event(), DayEvent::Event(name.into()));
                name.to_owned()
            } else {
                assert_eq!(g.day_event(), DayEvent::Dialog, "day {day}");
                g.morning_dialog(&mut |_| 0).unwrap()
            };
            r.enqueue(&name);
            play(r, g, &name, 0);
            if day == 10 {
                let expected = ["SetJineSeparator", "ChipGet_Angel_1", "ChipGet_Show", "BlurWatchingSp"];
                assert_eq!(r.queued(), expected);
                for next in expected {
                    play(r, g, next, 0);
                }
            }
        }
        morning(r, g, day);
        for part in 0..2 {
            let action = match (day, part) {
                (3, 0) | (8, 0) => "EntameGame",
                (4, 0) => "InternetPoketter",
                (5, 0) => "PlayIchatuku",
                _ => "InternetYoutube",
            };
            command(r, g, action);
            advance_slots(r, g, 1);
            assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (day, part + 1));
            assert_eq!(g.neta_choose_enabled(), part == 1);
            assert_eq!(g.action_status("SleepToTwilight"), Invisible);
            assert_eq!(g.action_status("SleepToNight"), if part == 0 { Executable } else { Invisible });
            if part == 0 {
                let name = g.afternoon_dialog(&mut |_| 0).unwrap();
                r.enqueue(&name);
                play(r, g, &name, 0);
            }
        }
        let night = g.enter_night(&mut |_| 0);
        assert_eq!(night.len(), 1, "day {day}");
        for name in night {
            r.enqueue(&name);
            play(r, g, &name, 0);
        }
        let stream = match day {
            6 => Some(("Gamejikkyou", 1)),
            7 => Some(("Imbouron", 1)),
            8 => Some(("Imbouron", 2)),
            9 => Some(("Hnahaisin", 1)),
            10 => Some(("ASMR", 1)),
            _ => None,
        };
        if let Some((alpha, level)) = stream {
            assert!(g.neta.got_alpha.contains(&(alpha, level)));
            assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
            g.stream_started();
            assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
            g.shoot_all_tweets();
        } else {
            command(r, g, if day <= 5 { "SleepToTomorrow" } else { "InternetYoutube" });
        }
        advance_slots(r, g, 1);
        let expected = match day {
            8 => &["Scenario_Yachin_Aseri"][..],
            10 => &["NightKaiwaSeparator", "Scenario_Achieved_Aim"],
            11 => &["Event_jinsei2"],
            14 => &["Scenario_start_follower_low", "DayPassing"],
            15 => &["Event_Dialog", "DayPassing"],
            17 => &["NightKaiwaSeparator", "Scenario_happa_kenhate"],
            22 => &["NightKaiwaSeparator", "Scenario_topstreamer_trakenjo"],
            27 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjo"],
            _ => &["DayPassing"],
        };
        finish_night(r, g, day, expected);
    }
    assert_eq!(g.day_event(), DayEvent::ChooseEnding);
    let (ending, queue) = g.choose_ending_queue();
    assert_eq!(ending, crate::game::Ending::Bad);
    assert_eq!(queue, ["EndingSeparator"]);
    assert!(!g.shortcuts_enabled);
}

#[test]
fn rent_warning_to_goal() {
    for followers in [9999, 10000] {
        let mut g = Game::new();
        let mut r = Runner::new();
        g.status.set(DayIndex, 8);
        g.status.set(Follower, followers);
        let warning = if followers < 10000 { "Scenario_Yachin_Aseri" } else { "DayPassing" };
        overnight(&mut r, &mut g, &[warning]);
        overnight(&mut r, &mut g, &["DayPassing"]);
        g.status.set(Follower, 10000);
        overnight(&mut r, &mut g, &["NightKaiwaSeparator", "Scenario_Achieved_Aim"]);
    }
}

#[test]
fn ordinary_milestone_days_arrive_through_event_queue() {
    let cases = [
        (14, 200_000, 0, 0, false, &["Scenario_start_follower_high", "DayPassing"][..]),
        (15, 0, 70, 70, false, &["Event_LongLine", "Scenario_trauma_bimyou", "DayPassing"][..]),
        (17, 300_001, 70, 70, false, &["NightKaiwaSeparator", "Scenario_happa_yamitoraikeike"][..]),
        (22, 250_000, 0, 0, false, &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjoikeike"][..]),
        (27, 600_000, 0, 0, false, &["NightKaiwaSeparator", "Scenario_topstreamer_yadahappa"][..]),
        (29, 0, 0, 0, true, &["DayPassing"][..]),
    ];

    for (day, followers, love, yami, song_released, expected) in cases {
        let mut g = Game::new();
        let mut r = Runner::new();
        g.status.set(DayIndex, day);
        g.status.set(DayPart, 2);
        g.status.set(Follower, followers);
        g.status.set(Love, love);
        g.status.set(Yami, yami);
        g.flags.is_shurokued = song_released;
        if day == 27 {
            g.status.set(DayPart, 0);
            assert_eq!(g.day_event(), DayEvent::Event("Event_MV_shuroku".into()));
            r.enqueue("Event_MV_shuroku");
            play(&mut r, &mut g, "Event_MV_shuroku", 0);
            assert!(!g.commands_enabled && !g.shortcuts_enabled);
            advance_slots(&mut r, &mut g, 2);
            assert_eq!(g.status.get(DayPart), 2);
            assert!(g.commands_enabled && g.neta_choose_enabled());
        }
        if day == 29 {
            assert_eq!(g.day_event(), DayEvent::Event("Event_MV_koukai".into()));
            r.enqueue("Event_MV_koukai");
            play(&mut r, &mut g, "Event_MV_koukai", 0);
        }
        overnight(&mut r, &mut g, expected);
        assert_eq!(g.status.get(DayIndex), day + 1);
        assert!(r.queued().is_empty());
        assert!(!g.pending_day_notifier);
        match day {
            14 => assert!(g.flags.is_juncho),
            15 => assert!(g.flags.is_hear_trauma),
            _ => {}
        }
    }
}

#[test]
fn ordinary_day_9_10_24_and_30_transitions() {
    for (day, followers, expected) in [
        (9, 10_000, &["DayPassing"][..]),
        (10, 10_000, &["NightKaiwaSeparator", "Scenario_Achieved_Aim"][..]),
    ] {
        let mut g = Game::new();
        let mut r = Runner::new();
        g.status.set(DayIndex, day);
        g.status.set(DayPart, 2);
        g.status.set(Follower, followers);
        overnight(&mut r, &mut g, expected);
        assert_eq!(g.status.get(DayIndex), day + 1);
        assert!(r.queued().is_empty());
    }

    let mut g = Game::new();
    g.status.set(DayIndex, 24);
    g.status.set(Love, 80);
    assert_eq!(g.day_event(), DayEvent::ForceOdekakeZikka);
    g.status.set(Love, 79);
    assert_eq!(g.day_event(), DayEvent::Dialog);

    let mut g = Game::new();
    g.status.set(DayIndex, 30);
    assert_eq!(g.day_event(), DayEvent::ChooseEnding);
}
