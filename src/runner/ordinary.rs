use crate as api;
#[path = "fresh_route.rs"]
mod fresh_route;
use fresh_route::*;
use super::{Game, Runner};
use crate::events::DayEvent;
use crate::status::StatusType::*;

#[test]
fn wishlist_commits_each_gift_only_after_the_shared_reply() {
    for choice in 0..4 {
        let mut g = Game::new();
        let mut r = Runner::new();
        g.status.set(DayIndex, 5);
        r.enqueue("Event_Wishlist_day1");
        r.start_next(&mut g).unwrap();
        while r.advance() {}
        r.choose(&mut g, choice).unwrap();
        assert!(matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(crate::dialogue::Step::Say(line)) if line.id == "Event_Wishlist_JINE003"));
        for (_, fx) in r.take_branch_fx() {
            if let crate::actionfx::Fx::BranchState(op) = fx {
                r.apply_scheduled_state(&mut g, &op);
            }
        }
        assert_eq!(g.flags.wishlist, 0);
        assert!(r.finish(&mut g).is_none());
        assert!(r.advance());
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Wishlist_day1"));
        assert!(r.finish(&mut g).is_none());
        g.status.set(DayIndex, 6);
        assert_eq!(g.day_event(), DayEvent::Event(format!("Event_Wishlist_day2_{}", choice + 1)));
    }
}

#[test]
fn hairstyle_waits_for_the_reply_on_all_four_branches() {
    for choice in 0..4 {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Hairstyle");
        r.start_next(&mut g).unwrap();
        while matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(crate::dialogue::Step::Say(_))) {
            assert!(r.advance());
        }
        r.choose(&mut g, choice).unwrap();
        assert!(matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(crate::dialogue::Step::Say(line)) if line.id == "Event_Hairstyle_JINE002"));
        assert!(r.finish(&mut g).is_none());
        assert!(r.advance());
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Hairstyle"));
    }
}

#[test]
fn sleepless_night_unlocks_bonus_only_after_both_messages() {
    let mut g = Game::new();
    let mut r = Runner::new();
    let event = "Event_Nerarenai_Night";
    g.shortcuts_enabled = false;
    r.enqueue(event);
    r.start_next(&mut g).unwrap();
    let mut messages = Vec::new();
    while let Some(crate::dialogue::Step::Say(line)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
        if line.id.starts_with(event) { messages.push(line.id.clone()); }
        assert!(!g.in_night_bonus && !g.shortcuts_enabled);
        assert!(r.finish(&mut g).is_none());
        assert!(r.advance());
    }
    assert_eq!(messages, ["Event_Nerarenai_Night001", "Event_Nerarenai_Night002"]);
    assert_eq!(r.finish(&mut g).as_deref(), Some(event));
    assert!(g.in_night_bonus && g.shortcuts_enabled);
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
        let (mut r, mut g) = fresh(choice);
        if choice == 0 {
            through_day_30(&mut r, &mut g);
            let (ending, queue) = g.choose_ending_queue();
            assert_eq!(ending, crate::game::Ending::Bad);
            assert_eq!(queue, ["EndingSeparator"]);
            assert!(!g.shortcuts_enabled);
        }
    }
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
