use crate::actionfx::{DrainKind, Fx};
use crate::dialogue::Step;
use crate::game::Game;
use crate::runner::Runner;
use crate::status::StatusType::{DayIndex, Stress};

fn say(r: &mut Runner, g: &mut Game, expected: &str) -> u32 {
    r.begin_pc_line(g);
    let d = r.current.as_ref().unwrap().dialogue.as_ref().unwrap();
    let Some(Step::Say(line)) = d.current() else {
        panic!("expected {expected}")
    };
    assert_eq!(line.id, expected);
    r.advance_with_reply(g)
}

#[test]
fn dokuhaku_last_unseen_line_then_single_teki_talk_without_a_draw() {
    let mut g = Game::new();
    g.events_history = (3..=152)
        .filter(|i| *i != 91)
        .map(|i| format!("LineWeekDay{i:03}"))
        .collect();
    let mut r = Runner::new();
    for (expected, sizes) in [("LineWeekDay091", &[1][..]), ("Event_tekiTalk", &[][..])] {
        let before = g.events_history.len();
        let mut draws = vec![];
        let event = g
            .afternoon_dialog(&mut |n| {
                draws.push(n);
                0
            })
            .unwrap();
        assert_eq!(event, expected);
        assert_eq!(draws, sizes);
        assert_eq!(&g.events_history[before..], [expected]);
        r.enqueue(&event);
        r.start_next_pc(&mut g).unwrap();
        if expected.starts_with("LineWeekDay") {
            assert_eq!(say(&mut r, &mut g, "Jine_Label_days"), 0);
            assert_eq!(say(&mut r, &mut g, expected), crate::live::MIDDLE);
            assert_eq!(r.advance_with_reply(&mut g), 0);
        } else {
            say(&mut r, &mut g, expected);
        }
        assert!(r.current.as_ref().unwrap().finished());
        assert_eq!(r.finish(&mut g).as_deref(), Some(expected));
        assert_eq!(&g.events_history[before..], [expected]);
        assert!(r.queued().is_empty());
    }
}

#[test]
fn dateholic_with_no_notifications_opens_goout_once_after_second_message() {
    let mut g = Game::new();
    let mut r = Runner::new();
    r.enqueue("Event_DateHolic");
    r.start_next_pc(&mut g).unwrap();
    for id in ["Jine_Label_days", "Event_DateHolic001", "Event_DateHolic002"] {
        assert!(!g.shortcuts_enabled);
        assert!(g.notifications.is_empty());
        assert!(r.finish(&mut g).is_none());
        assert!(!g.windows.is_app_open("GoOut"));
        say(&mut r, &mut g, id);
    }
    g.windows.take_sounds();
    assert_eq!(r.finish(&mut g).as_deref(), Some("Event_DateHolic"));
    assert_eq!(g.windows.take_sounds(), ["SE_kari"]);
    assert!(!g.windows.get("GoOut").unwrap().closeable);
    assert!(r.finish(&mut g).is_none());
    assert_eq!(g.windows.list().iter().filter(|w| w.app == "GoOut").count(), 1);
}

#[test]
fn dialog_all_replies_apply_stress_and_publish_once_before_tweet_drain() {
    let tweets = crate::master::tweet();
    for (choices, result) in [
        ([0; 8], "Good"),
        ([1; 8], "Bad"),
        ([2; 8], "Bad"),
        ([0, 2, 1, 0, 2, 1, 2, 0], "Normal"),
    ] {
        let mut g = Game::new();
        g.status.set(DayIndex, 15);
        g.status.set(Stress, 40);
        let mut r = Runner::new();
        r.enqueue("Event_Dialog");
        r.start_next_pc(&mut g).unwrap();
        let mut stress = 40;
        for (n, choice) in (1..=8).zip(choices) {
            let prefix = format!("Event_Dialog_JINE{n:03}");
            say(&mut r, &mut g, &prefix);
            let picked = r.choose(&mut g, choice).unwrap();
            assert_eq!(picked.id, format!("{prefix}_Option00{}", choice + 1));
            let delta = match choice {
                0 => -1,
                1 if n != 2 => 1,
                _ => 0,
            };
            let delayed = choice == 1 && matches!(n, 3 | 5 | 8);
            assert_eq!(g.status.get(Stress), if delayed { stress } else { stress + delta });
            assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), crate::live::FAST);
            assert!(r.take_branch_fx().is_empty());
            assert!(r.finish(&mut g).is_none());
            r.begin_pc_line(&mut g);
            assert_eq!(
                g.status.get(Stress),
                if delayed && n == 8 { stress } else { stress + delta }
            );
            let pause = say(&mut r, &mut g, &format!("{prefix}_Reply00{}", choice + 1));
            assert_eq!(
                pause,
                match n {
                    3 => 0,
                    4 | 5 => 2200,
                    8 => 13200,
                    _ => 1100,
                }
            );
            stress += delta;
            assert_eq!(g.status.get(Stress), stress, "{}", picked.id);
            let fx = r.take_branch_fx();
            if n < 8 {
                assert!(fx.is_empty(), "{fx:?}");
                continue;
            }
            use DrainKind::Tweets;
            let [(at, Fx::Tweet(id)), (open, Fx::Window(app)), (shoot, Fx::ShootTweets), (drain, Fx::Drain(Tweets))] =
                fx.as_slice()
            else {
                panic!("unexpected final effects: {fx:?}")
            };
            assert_eq!(id, &format!("Event_Dialog_Tweet_{result}"));
            assert_eq!(app, "Poketter");
            assert_eq!(*at, 0);
            assert_eq!((*open, *shoot, *drain), (*at, *at, at + 8800));
            assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), drain + 4400);
            g.add_tweet(&tweets, id);
            assert_eq!(g.shoot_all_tweets(), [(id.clone(), false, 15)]);
            assert!(g.tweet_queue.is_empty());
            assert!(r.take_branch_fx().is_empty());
        }
        assert!(r.current.as_ref().unwrap().finished());
        r.begin_drain(DrainKind::Tweets);
        assert!(!r.poll_drain(true, false));
        assert!(r.finish(&mut g).is_none());
        assert!(r.poll_drain(false, true));
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Dialog"));
    }
}
