use needy::{events::DayEvent, game::Game, status::StatusType::*};

#[test]
fn unity_day7_to_day10_sleep_event_order() {
    let mut game = Game::new();
    for (stat, value) in [
        (DayIndex, 7),
        (DayPart, 0),
        (Tension, 20),
        (Follower, 1001),
        (Stress, 15),
        (Love, 40),
        (Yami, 15),
        (RenzokuHaishinCount, 1),
    ] {
        game.status.set(stat, value);
    }

    let dialogs = ["Event_Approval", "Kenjo_2", "Event_Amecalling_Kawaii", "Event_Flower"];
    let transitions = ["DayPassing", "Scenario_Yachin_Aseri", "DayPassing"];
    let mut draws = [(13, 2), (100, 28), (13, 1), (13, 7), (100, 85), (13, 9)].into_iter();
    let mut roll = |bound| {
        let (expected, result) = draws.next().expect("unexpected RNG call");
        assert_eq!(bound, expected);
        assert!(result < bound);
        result
    };

    for (i, yami) in [15, 11, 5, 1].into_iter().enumerate() {
        let day = 7 + i as i32;
        assert_eq!(game.status.get(DayIndex), day);
        assert_eq!(game.status.get(DayPart), 0);
        assert_eq!(game.status.get(Follower), 1001);
        assert_eq!(game.status.get(Stress), if i == 0 { 15 } else { 0 });
        assert_eq!(game.status.get(Love), 40);
        assert_eq!(game.status.get(Yami), yami);
        assert_eq!(game.events_history, dialogs[..i]);
        assert_eq!(game.day_action_history, vec!["SleepToTomorrow3"; i]);
        assert_eq!(game.day_event(), DayEvent::Dialog);
        assert_eq!(game.morning_dialog(&mut roll).as_deref(), Some(dialogs[i]));
        assert_eq!(game.events_history, dialogs[..=i]);

        let Some(&transition) = transitions.get(i) else { break };
        game.day_action_history.push("SleepToTomorrow3".into());
        game.neta.got_alpha.insert(("ASMR", 1));
        game.status.set(Stress, 0);
        game.status.set(Yami, [11, 5, 1][i]);
        let queue = if day == 8 {
            game.time_passing(3, &mut |_| panic!("unexpected day 8 scenario roll"))
        } else {
            game.time_passing(3, &mut roll)
        };
        assert_eq!(queue, [transition]);
        assert_eq!(game.pending_day_notifier, day == 8);
        game.day_notifier_tick(true, true);
        game.day_passing();
    }
    assert_eq!(draws.next(), None);
}
