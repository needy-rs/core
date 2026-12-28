use crate as api;
#[path = "fresh_route.rs"]
mod fresh_route;
use super::{Game, Runner};
use crate::events::DayEvent;
use crate::status::StatusType::*;
use fresh_route::*;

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
        assert!(
            matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(crate::dialogue::Step::Say(line)) if line.id == "Event_Wishlist_JINE003")
        );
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
        assert_eq!(
            g.day_event(),
            DayEvent::Event(format!("Event_Wishlist_day2_{}", choice + 1))
        );
    }
}

#[test]
fn hairstyle_waits_for_the_reply_on_all_four_branches() {
    for choice in 0..4 {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Hairstyle");
        r.start_next(&mut g).unwrap();
        while matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(crate::dialogue::Step::Say(_))
        ) {
            assert!(r.advance());
        }
        r.choose(&mut g, choice).unwrap();
        assert!(matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(crate::dialogue::Step::Say(line)) if line.id == "Event_Hairstyle_JINE002"
        ));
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
    while let Some(crate::dialogue::Step::Say(line)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current()
    {
        if line.id.starts_with(event) {
            messages.push(line.id.clone());
        }
        assert!(!g.in_night_bonus && !g.shortcuts_enabled);
        assert!(r.finish(&mut g).is_none());
        assert!(r.advance());
    }
    assert_eq!(messages, ["Event_Nerarenai_Night001", "Event_Nerarenai_Night002"]);
    assert_eq!(r.finish(&mut g).as_deref(), Some(event));
    assert!(g.in_night_bonus && g.shortcuts_enabled);
}

#[test]
fn tutorial_pc_defers_rewards_and_dialogue_until_result() {
    use crate::actionfx::Fx;
    let mut g = Game::new();
    let mut r = Runner::new();
    let event = "Scenario_loop1_day0_night_AfterHaisin";
    g.executing_action = Some("Haishin".into());
    r.enqueue(event);
    r.start_next_pc(&mut g).unwrap();
    assert_eq!((g.status.get(Follower), g.status.get(Stress)), (1, 5));
    assert!(g.executing_action.is_none());
    assert!(!r.advance());
    assert!(r.finish(&mut g).is_none());
    let mut fx = Vec::new();
    assert!(r.wait_for_tutorial_result(&mut g, 0, false, &mut fx));
    g.add_tweet(&crate::master::tweet(), "Day0_Poketter_001");
    g.windows.new_window("Result", false);
    assert_eq!(g.queued_tweet_followers(0), Some(1));
    assert_eq!(g.queued_tweet_action(0), Some("None"));
    assert!(r.wait_for_tutorial_result(&mut g, 2199, false, &mut fx));
    assert!(r.current.as_ref().unwrap().tutorial_result_opening());
    assert!(r.wait_for_tutorial_result(&mut g, 2200, false, &mut fx));
    assert!(!r.current.as_ref().unwrap().tutorial_result_opening());
    let posts = g.shoot_all_tweets();
    assert_eq!(posts.iter().map(|p| p.1).collect::<Vec<_>>(), [true, false]);
    assert_eq!(g.tweet_history, ["Day0_Poketter_001"]);
    for now in [4400, 6599] {
        assert!(r.wait_for_tutorial_result(&mut g, now, false, &mut fx));
        assert_eq!((g.status.get(Follower), g.status.get(Stress)), (1, 5));
        assert!(!r.advance());
    }
    assert!(r.wait_for_tutorial_result(&mut g, 6600, false, &mut fx));
    assert!(g.windows.is_app_active("TaskManager"));
    assert_eq!((g.status.get(Follower), g.status.get(Stress)), (1001, 15));
    assert!(r.wait_for_tutorial_result(&mut g, 7849, true, &mut fx));
    assert!(fx.iter().all(|(_, f)| matches!(f, Fx::Se(_))));
    assert!(r.wait_for_tutorial_result(&mut g, 7850, false, &mut fx));
    fx.retain(|(_, f)| !matches!(f, Fx::Se(_)));
    assert_eq!(
        fx,
        [
            (7850, Fx::Clean { all: false }),
            (7850, Fx::Window("Webcam".into())),
            (7850, Fx::AnimBase("stream_ame_egosearching".into())),
        ]
    );
    for now in [10050, 12249] {
        assert!(r.wait_for_tutorial_result(&mut g, now, false, &mut fx));
        assert!(!r.advance());
    }
    assert!(!r.wait_for_tutorial_result(&mut g, 12250, false, &mut fx));
    assert!(
        matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
        Some(crate::dialogue::Step::Say(line)) if line.id == "Day0_JINE017")
    );
    assert!(r.advance());
}

#[test]
fn tutorial_pc_closed_result_still_publishes_once_before_both_replies() {
    use crate::actionfx::Fx;
    for choice in 0..2 {
        let mut g = Game::new();
        let mut r = Runner::new();
        let event = "Scenario_loop1_day0_night_AfterHaisin";
        r.enqueue(event);
        r.start_next_pc(&mut g).unwrap();
        let mut fx = Vec::new();
        assert!(r.wait_for_tutorial_result(&mut g, 0, false, &mut fx));
        g.add_tweet(&crate::master::tweet(), "Day0_Poketter_001");
        g.windows.new_window("Result", false);
        g.windows.close_button("Result");
        for now in [1, 2200, 2201] {
            assert!(r.wait_for_tutorial_result(&mut g, now, true, &mut fx));
            assert!(!r.advance() && r.queued().is_empty());
            assert!(fx.is_empty());
        }
        let at = if choice == 0 {
            2202
        } else {
            4401 + 4400 * g.tweet_queue.len() as u64
        };
        if choice == 1 {
            assert!(r.wait_for_tutorial_result(&mut g, at - 1, false, &mut fx));
            assert!(fx.is_empty());
        }
        assert!(r.wait_for_tutorial_result(&mut g, at, choice == 0, &mut fx));
        assert_eq!(fx, [(at, Fx::ShootTweets)]);
        assert_eq!(g.status.get(Follower), 1);
        g.shoot_all_tweets();
        for now in [at + 1, at + 1251, at + 1252, at + 1253] {
            assert!(r.wait_for_tutorial_result(&mut g, now, true, &mut fx));
        }
        assert!(!r.wait_for_tutorial_result(&mut g, at + 1254, false, &mut fx));
        assert_eq!(fx.iter().filter(|(_, f)| matches!(f, Fx::ShootTweets)).count(), 1);
        while r.advance() {}
        r.choose(&mut g, choice).unwrap();
        assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), crate::live::FAST);
        for _ in 0..6 {
            assert!(r.finish(&mut g).is_none());
            assert!(r.advance());
        }
        assert!(!r.advance());
        assert_eq!(r.finish(&mut g).as_deref(), Some(event));
        assert_eq!(r.queued(), ["DayPassing"]);
        assert_eq!(g.tweet_history, ["Day0_Poketter_001"]);
        assert_eq!((g.status.get(Follower), g.status.get(Stress)), (1001, 15));
    }
}

#[test]
fn tutorial_reply_waits_only_for_fast_before_day_passing() {
    let event = "Scenario_loop1_day0_night_AfterHaisin";
    for choice in 0..2 {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue(event);
        r.start_next(&mut g).unwrap();
        for i in 17..=23 {
            assert!(
                matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
                Some(crate::dialogue::Step::Say(line)) if line.id == format!("Day0_JINE{i:03}"))
            );
            assert!(r.finish(&mut g).is_none());
            assert!(r.advance());
        }
        assert!(!r.advance());
        assert!(r.finish(&mut g).is_none());
        assert!(r.choose(&mut g, 2).is_none());
        let reply = r.choose(&mut g, choice).unwrap();
        assert!(r.choose(&mut g, choice).is_none());
        assert_eq!(reply.id, format!("Day0_JINE023_Oprtion00{}", choice + 1));
        assert_eq!(
            r.current.as_ref().unwrap().branch_duration_ms(),
            super::wait_ms("Constants.FAST")
        );
        let mut lines = Vec::new();
        while let Some(step) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
            let crate::dialogue::Step::Say(line) = step else {
                panic!()
            };
            assert!(r.queued().is_empty());
            lines.push(line.id.clone());
            assert!(r.finish(&mut g).is_none());
            assert!(r.advance());
        }
        assert_eq!(
            lines,
            [
                if choice == 0 { "Day0_JINE024" } else { "Day0_JINE025" },
                "Day0_JINE026",
                "Day0_JINE027",
                "Day0_JINE028",
                "Day0_JINE029",
                "Day0_JINE030"
            ]
        );
        assert_eq!(r.finish(&mut g).as_deref(), Some(event));
        assert!(r.finish(&mut g).is_none());
        assert_eq!(r.queued(), ["DayPassing"]);
        assert!(!g.pending_day_notifier);
    }
}

#[test]
fn tutorial_day1_separates_fast_reply_from_middle() {
    let mut g = Game::new();
    let mut r = Runner::new();
    let event = "Scenario_loop1_day1_day";
    r.enqueue(event);
    r.start_next(&mut g).unwrap();
    assert!(r.finish(&mut g).is_none());
    while r.advance() {}
    assert!(r.finish(&mut g).is_none());
    assert_eq!(r.choose(&mut g, 0).unwrap().id, "Day1_JINE008_Option001");
    assert!(r.finish(&mut g).is_none());
    assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), crate::live::FAST);
    assert!(r.take_branch_fx().is_empty());
    assert!(
        matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
        Some(crate::dialogue::Step::Say(line)) if line.id == "Day1_JINE009")
    );
    assert_eq!(r.advance_with_reply(&mut g), crate::live::MIDDLE);
    assert_eq!(r.advance_with_reply(&mut g), 0);
    assert!(!r.current.as_mut().unwrap().prompt_first_stamp(&mut g));
    assert_eq!(r.finish(&mut g).as_deref(), Some(event));
}

#[test]
fn tutorial_day1_blocks_early_stamps_only_until_the_prompt_or_reset() {
    let mut g = Game::new();
    let mut r = Runner::new();
    g.day_passing();
    assert!(r.stamp_tutorial_pending(&g, 1));
    assert!(r.stamp_tutorial_pending(&g, -1));
    assert!(!r.stamp_tutorial_pending(&g, 2));
    g.status.set(Follower, 10_000);
    assert!(!r.stamp_tutorial_pending(&g, 1));
    g.status.set(Follower, 1001);
    let DayEvent::Event(event) = g.day_event() else {
        panic!()
    };
    r.enqueue(&event);
    assert!(r.stamp_tutorial_pending(&g, 2));
    r.start_next_pc(&mut g).unwrap();
    assert!(r.stamp_tutorial_pending(&g, 2));
    while r.advance() {}
    r.choose(&mut g, 0).unwrap();
    assert_eq!(r.advance_with_reply(&mut g), crate::live::MIDDLE);
    assert!(r.stamp_tutorial_pending(&g, 2));
    assert!(r.current.as_mut().unwrap().prompt_first_stamp(&mut g));
    assert!(!r.stamp_tutorial_pending(&g, 2));
    r.clear();
    assert!(!r.stamp_tutorial_pending(&g, 2));
    r.enqueue(&event);
    assert!(r.start_next_pc(&mut g).unwrap().stamps_locked());
}

#[test]
fn tutorial_day1_pc_requires_a_player_stamp_after_the_last_line() {
    let mut g = Game::new();
    g.day_passing();
    g.moved = true;
    g.shortcuts_enabled = false;
    let mut r = Runner::new();
    let event = "Scenario_loop1_day1_day";
    r.enqueue(event);
    r.start_next_pc(&mut g).unwrap();
    for i in 1..=8 {
        let a = r.current.as_mut().unwrap();
        a.player_sent_stamp();
        assert!(a.stamps_locked() && !a.prompt_first_stamp(&mut g));
        assert!(matches!(a.dialogue.as_ref().unwrap().current(),
            Some(crate::dialogue::Step::Say(line)) if line.id == format!("Day1_JINE{i:03}")));
        assert!(r.advance());
    }
    assert!(!r.advance());
    let a = r.current.as_ref().unwrap();
    g.windows.new_window("Jine", false);
    g.windows.close_button("Jine");
    a.restore_tutorial_choice(&mut g);
    assert!(g.windows.is_app_active("Jine"));
    g.windows.minimize("Jine");
    a.restore_tutorial_choice(&mut g);
    assert!(g.windows.is_app_active("Jine"));
    assert!(r.choose(&mut g, 1).is_none());
    assert_eq!(r.choose(&mut g, 0).unwrap().id, "Day1_JINE008_Option001");
    assert!(r.choose(&mut g, 0).is_none());
    assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), crate::live::FAST);
    assert!(!r.current.as_mut().unwrap().prompt_first_stamp(&mut g));
    assert_eq!(r.advance_with_reply(&mut g), crate::live::MIDDLE);
    assert!(r.finish(&mut g).is_none());
    let a = r.current.as_mut().unwrap();
    a.player_sent_stamp();
    assert!(a.stamps_locked() && g.moved && !g.shortcuts_enabled);
    g.windows.close_button("Jine");
    assert!(a.prompt_first_stamp(&mut g));
    assert!(g.windows.is_app_active("Jine"));
    assert!(!a.prompt_first_stamp(&mut g));
    assert!(a.waiting_for_first_stamp() && !a.finished());
    assert!(!g.moved && g.shortcuts_enabled);
    assert!(!r.advance());
    assert!(r.finish(&mut g).is_none());
    let a = r.current.as_mut().unwrap();
    a.player_sent_stamp();
    a.player_sent_stamp();
    assert!(a.finished() && !a.waiting_for_first_stamp());
    assert_eq!(r.finish(&mut g).as_deref(), Some(event));
    assert!(r.finish(&mut g).is_none());
    assert!(r.queued().is_empty());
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
    for event in &events {
        r.enqueue(event);
    }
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
        let warning = if followers < 10000 {
            "Scenario_Yachin_Aseri"
        } else {
            "DayPassing"
        };
        overnight(&mut r, &mut g, &[warning]);
        overnight(&mut r, &mut g, &["DayPassing"]);
        g.status.set(Follower, 10000);
        overnight(&mut r, &mut g, &["NightKaiwaSeparator", "Scenario_Achieved_Aim"]);
    }
}

#[test]
fn ordinary_milestone_days_arrive_through_event_queue() {
    let cases = [
        (
            14,
            200_000,
            0,
            0,
            false,
            &["Scenario_start_follower_high", "DayPassing"][..],
        ),
        (
            15,
            0,
            70,
            70,
            false,
            &["Event_LongLine", "Scenario_trauma_bimyou", "DayPassing"][..],
        ),
        (
            17,
            300_001,
            70,
            70,
            false,
            &["NightKaiwaSeparator", "Scenario_happa_yamitoraikeike"][..],
        ),
        (
            22,
            250_000,
            0,
            0,
            false,
            &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjoikeike"][..],
        ),
        (
            27,
            600_000,
            0,
            0,
            false,
            &["NightKaiwaSeparator", "Scenario_topstreamer_yadahappa"][..],
        ),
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
