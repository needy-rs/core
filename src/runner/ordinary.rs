use super::{Game, Runner};
use crate::events::DayEvent;
use crate::status::StatusType::*;

fn play(r: &mut Runner, g: &mut Game, name: &str, choice: usize) {
    assert_eq!(r.start_next(g).unwrap().event, name);
    while !r.current.as_ref().unwrap().finished() {
        if !r.advance() {
            r.choose(g, choice).unwrap();
        }
    }
    assert_eq!(r.finish(g).as_deref(), Some(name));
}

fn morning(r: &mut Runner, g: &mut Game, day: i32) {
    assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (day, 0));
    assert!(r.queued().is_empty());
    assert!(g.shortcuts_enabled && !g.neta_choose_enabled());
    assert!(!g.pending_day_notifier && g.notifications.is_empty());
}

fn overnight(r: &mut Runner, g: &mut Game, expected: &[&str]) {
    let day = g.status.get(DayIndex);
    for event in g.time_passing(3 - g.status.get(DayPart), &mut |_| 99) {
        r.enqueue(&event);
    }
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
fn fresh_tutorial_through_rent() {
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
    }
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
            assert_eq!(g.day_event(), DayEvent::Event("Event_MV_shuroku".into()));
            r.enqueue("Event_MV_shuroku");
            play(&mut r, &mut g, "Event_MV_shuroku", 0);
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
