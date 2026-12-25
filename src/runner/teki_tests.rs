use super::{all_candidate_ids, FOLLOWER_LOW, HEIJOU};
use crate as api;
use crate::status::StatusType::Follower;
use std::collections::HashSet;

mod fresh_route;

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
