use super::{all_candidate_ids, FOLLOWER_LOW, HEIJOU};
use crate as api;
use crate::events::DayEvent;
use crate::status::StatusType::Follower;
use std::collections::HashSet;

mod fresh_route;

#[test]
fn every_wishlist_reply_reserves_day_six_after_ordinary_sleep_commands() {
    use crate::game::ActionResult;
    use fresh_route::{advance_slots, finish_night, fresh, play};
    for choice in 0..4 {
        let (mut r, mut g) = fresh(0);
        for day in 3..=5 {
            if day == 4 {
                assert_eq!(g.day_event(), DayEvent::Dialog);
                let name = g.morning_dialog(&mut |_| 0).unwrap();
                assert!(!HEIJOU.contains(&name.as_str()));
                r.enqueue(&name);
                play(&mut r, &mut g, &name, 0);
            } else if day == 5 {
                let DayEvent::Event(name) = g.day_event() else { panic!() };
                assert_eq!(name, "Event_Wishlist_day1");
                r.enqueue(&name);
                play(&mut r, &mut g, &name, choice);
                assert_eq!(g.flags.wishlist, choice as i32 + 1);
            }
            assert_eq!(g.try_action("SleepToTomorrow"), Ok(ActionResult::NeedsTimePassConfirm));
            assert!(g.confirm_action("SleepToTomorrow3"));
            advance_slots(&mut r, &mut g, 3);
            finish_night(&mut r, &mut g, day, &["DayPassing"]);
        }
        assert_eq!(g.day_event(), DayEvent::Event(format!("Event_Wishlist_day2_{}", choice + 1)));
    }
}

#[test]
fn mandatory_chips_have_no_command_unlock_before_their_morning_scenarios() {
    let rows = crate::neta::rows();
    let initial = crate::events::Neta::default();
    for (alpha, level) in [("Angel", 1), ("PR", 1), ("Angel", 2)] {
        assert!(!initial.got_alpha.contains(&(alpha, level)));
        let row = rows.iter().find(|r| r.alpha == alpha && r.level == level).unwrap();
        assert_eq!(row.jouken, "None");
        let path = format!("decomp/ngov3/Scenario_{alpha}{level}.cs");
        let scenario = std::fs::read_to_string(path).unwrap();
        assert!(scenario.contains(&format!("getChip(AlphaType.{alpha}, {level});")));
    }
}

#[test]
fn two_weekday_draws_per_day_cannot_exhaust_dokuhaku_by_day_30() {
    let source = std::fs::read_to_string("decomp/ngov3/Event_Uzagarami_Dokuhaku.cs").unwrap();
    assert!(source.contains("for (int i = 3; i <= 152; i++)"));
    let mut history = Vec::new();
    for draw in 0..(30 * 2) {
        let id = super::pick_dokuhaku(&history, &mut |n| {
            assert_eq!(n, 150 - draw);
            n - 1
        });
        assert_ne!(id, "Event_tekiTalk");
        history.push(id);
    }
    assert_eq!(super::pick_dokuhaku(&history, &mut |n| {
        assert_eq!(n, 90);
        n - 1
    }), "LineWeekDay092");
}

#[test]
fn fresh_commands_reach_day_30_before_teki_talk() {
    for choice in 0..2 {
        let (mut r, mut g) = fresh_route::fresh(choice);
        fresh_route::through_day_30(&mut r, &mut g);
        let seen: HashSet<_> = g.events_history.iter().map(String::as_str).collect();
        let topics = all_candidate_ids().into_iter().filter(|id| seen.contains(id)).count();
        let weekday = (3..=152)
            .filter(|i| seen.contains(format!("LineWeekDay{i:03}").as_str()))
            .count();
        assert_eq!((topics, weekday), (22, 55));
        assert!((10_000..30_000).contains(&g.status.get(Follower)));
        assert!(!seen.contains("Event_tekiTalk"));
        assert_eq!(HEIJOU.iter().filter(|id| !seen.contains(**id)).count(), 13);
        assert!(FOLLOWER_LOW.iter().all(|id| seen.contains(id)));
    }
}

#[test]
fn completed_wishlist_leaves_too_few_mornings_for_teki_talk() {
    let source = std::fs::read_to_string("decomp/ngov3/Event_Uzagarami_Kaiwa.cs").unwrap();
    for (name, pool) in [("heijouEvents", HEIJOU), ("FollowerLow", FOLLOWER_LOW)] {
        let declaration = format!("List<string> {name} =");
        let list = source.split_once(&declaration).unwrap().1.split_once(';').unwrap().0;
        assert_eq!(list.split('"').skip(1).step_by(2).collect::<Vec<_>>(), pool);
    }
    let mornings = (4..=29).filter(|day| ![5, 6, 20].contains(day)).count();
    let below_100k = HEIJOU.len() + FOLLOWER_LOW.len() + 1;
    assert!(mornings < below_100k);

    let manager = std::fs::read_to_string("decomp/ngov3/EventManager.cs").unwrap();
    let day_events = manager.split_once("UniTask FetchDayEvent()").unwrap().1;
    let before_dialog = day_events.split_once("FetchDialog();").unwrap().0;
    let milestones = ["Scenario_Angel1", "Scenario_PR1", "Scenario_Angel2"];
    for event in milestones {
        assert!(before_dialog.contains(&format!("AddEvent<{event}>();")));
    }
    let at_least_100k = HEIJOU.len() + 1;
    assert!(mornings - milestones.len() < at_least_100k);
}
