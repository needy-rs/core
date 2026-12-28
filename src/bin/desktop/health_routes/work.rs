use super::*;
use needy::game::Ending;

#[path = "dark_angel.rs"]
mod dark_angel;

#[test]
fn fresh_ginga_to_gallery() {
    for choice in 0..2 {
        let (mut r, mut g) = before_av(choice);
        let tweets = needy::master::tweet();
        for day in 20..=29 {
            assert!(!g.flags.is_horror);
            if (21..=23).contains(&day) {
                let event = match g.day_event() {
                    DayEvent::Event(name) => name,
                    DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                    other => panic!("{other:?}"),
                };
                play_events(&mut r, &mut g, vec![event]);
                assert_eq!(
                    g.try_action("SleepToTomorrow"),
                    Ok(needy::game::ActionResult::NeedsTimePassConfirm)
                );
                assert!(g.confirm_action("SleepToTomorrow3"));
                fresh_route::advance_slots(&mut r, &mut g, 3);
                fresh_route::finish_night(
                    &mut r,
                    &mut g,
                    day,
                    if day == 22 {
                        &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjoikeike"]
                    } else {
                        &["DayPassing"]
                    },
                );
                continue;
            }
            if day > 20 {
                let event = match g.day_event() {
                    DayEvent::Event(name) => name,
                    DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                    other => panic!("day {day}: {other:?}"),
                };
                play_events(&mut r, &mut g, vec![event]);
                fresh_route::morning(&mut r, &mut g, day);
                let action = match day {
                    26 => "OdekakeIchigaya",
                    27 => "InternetPoketter",
                    29 => "OkusuriDaypassOverdose",
                    _ => "Internet2ch",
                };
                if day == 29 {
                    assert!(g.neta.used_alpha.contains(&("Kaidan", 5)));
                    assert!(!needy::goout::ginga_visible(g.status.is_today_gangimari, true));
                    assert!(needy::neta::shortcut_actions("okusuri", g.status.get(Yami)).contains(&action));
                }
                fresh_route::command(&mut r, &mut g, action);
                if action.starts_with("Internet") {
                    fresh_route::advance_slots(&mut r, &mut g, 1);
                    let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                    play_events(&mut r, &mut g, vec![event]);
                    fresh_route::command(&mut r, &mut g, "PlayIchatuku");
                    fresh_route::advance_slots(&mut r, &mut g, 1);
                } else {
                    fresh_route::advance_slots(&mut r, &mut g, 2);
                }
                let night = g.enter_night(&mut |_| 0);
                play_events(&mut r, &mut g, night);
            }
            if day == 29 {
                assert!(needy::goout::ginga_visible(
                    g.status.is_today_gangimari,
                    g.neta.used_alpha.contains(&("Kaidan", 5))
                ));
                assert_eq!(g.status.get(Follower), 464_680);
                fresh_route::command(&mut r, &mut g, "OdekakeGinga");
                assert_eq!(g.day_action_history.last().map(String::as_str), Some("OdekakeGinga"));
                finish_ginga(g, r);
                break;
            }
            let (alpha, level) = if day == 20 { ("Angel", 1) } else { ("Kaidan", day - 23) };
            assert!(g.neta_choose_enabled());
            assert!(
                g.neta.got_alpha.contains(&(alpha, level)),
                "day {day} {}",
                g.status.get(Follower)
            );
            assert!(!g.neta.used_alpha.contains(&(alpha, level)));
            assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
            g.stream_started();
            assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
            g.shoot_all_tweets();
            fresh_route::advance_slots(&mut r, &mut g, 1);
            let expected = match day {
                27 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjo"][..],
                28 => &["NightKaiwaSeparator", "Event_OpenGinga"],
                _ => &["DayPassing"],
            };
            fresh_route::finish_night(&mut r, &mut g, day, expected);
        }
    }
}

fn play_events(r: &mut Runner, g: &mut Game, events: Vec<String>) {
    for event in events {
        r.enqueue(&event);
    }
    for _ in 0..16 {
        let Some(event) = r.queued().first().map(|name| name.to_string()) else {
            return;
        };
        assert!(!event.starts_with("Ending_"), "{event}");
        fresh_route::play(r, g, &event, 0);
    }
    panic!("event queue did not drain");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Stress,
    Day14Cast,
    LoveJine,
    HighYami,
    Day30(Ending),
}

fn play_until_morning(choice: usize, route: Route) -> (Runner, Game) {
    let stop_day = match route {
        Route::Stress => 11,
        Route::Day14Cast => 14,
        Route::LoveJine => 24,
        Route::HighYami => 23,
        Route::Day30(_) => 30,
    };
    let (mut r, mut g) = fresh_route::fresh(choice);
    let tweets = needy::master::tweet();
    for day in 3..stop_day {
        if day > 3 {
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("day {day}: {other:?}"),
            };
            play_events(&mut r, &mut g, vec![event]);
        }
        let first = if g.executing_action.as_deref() == Some("EntameGame") {
            assert_eq!(g.events_history.last().unwrap(), "Event_Gameholic");
            g.shoot_all_tweets();
            fresh_route::advance_slots(&mut r, &mut g, 1);
            1
        } else {
            fresh_route::morning(&mut r, &mut g, day);
            0
        };
        for part in first..3 {
            assert_eq!(g.status.get(DayPart), part);
            if part == 1 {
                let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                play_events(&mut r, &mut g, vec![event]);
            } else if part == 2 {
                let night = g.enter_night(&mut |_| 0);
                play_events(&mut r, &mut g, night);
            }
            if part == 2 && (6..=10).contains(&day) {
                let (alpha, level) = [
                    ("Gamejikkyou", 1),
                    ("Imbouron", 1),
                    ("Imbouron", 2),
                    ("Hnahaisin", 1),
                    ("ASMR", 1),
                ][(day - 6) as usize];
                assert!(g.neta.got_alpha.contains(&(alpha, level)));
                assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
                g.stream_started();
                assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
                g.shoot_all_tweets();
            } else {
                let action = match (day, part) {
                    (3 | 8, 0) => "EntameGame",
                    (4, 0) => "InternetPoketter",
                    (5, 0) => "PlayIchatuku",
                    (3..=5, 2) => "SleepToTomorrow",
                    (11..=13, 2) if route == Route::Day14Cast => "SleepToTomorrow",
                    (18..=22, _) if route == Route::HighYami && g.status.get(Yami) < 80 => "Internet2ch",
                    (18..=23, _) if route == Route::LoveJine && g.status.get(Love) < 60 => "PlayIchatuku",
                    (18..=19, _) if route == Route::Day30(Ending::Needy) => "PlayIchatuku",
                    (20..=24, _) if route == Route::Day30(Ending::Needy) && g.status.get(Yami) < 60 => "Internet2ch",
                    (25..=29, _) if route == Route::Day30(Ending::Sucide) && g.status.get(Yami) < 60 => "Internet2ch",
                    (25..=29, _)
                        if matches!(route, Route::Day30(Ending::Needy | Ending::Work)) && g.status.get(Love) < 60 =>
                    {
                        "PlayIchatuku"
                    }
                    _ => "InternetYoutube",
                };
                let yami = g.status.get(Yami);
                fresh_route::command(&mut r, &mut g, action);
                if action == "Internet2ch" {
                    let (cmd, delta) = match yami {
                        ..=39 => ("Internet2chY12", 2),
                        40..=59 => ("Internet2chY3", 4),
                        _ => ("Internet2chY45", 6),
                    };
                    assert_eq!(g.day_action_history.last().map(String::as_str), Some(cmd));
                    assert_eq!(g.status.get(Yami), yami + delta);
                }
            }
            fresh_route::advance_slots(&mut r, &mut g, 1);
        }
        let expected = match day {
            8 => &["Scenario_Yachin_Aseri"][..],
            10 => &["NightKaiwaSeparator", "Scenario_Achieved_Aim"],
            11 => &["Event_jinsei2"],
            14 => &["Scenario_start_follower_low", "DayPassing"],
            15 => &["Event_Dialog", "DayPassing"],
            17 => &["NightKaiwaSeparator", "Scenario_happa_kenhate"],
            22 if route == Route::HighYami => &["NightKaiwaSeparator", "Scenario_topstreamer_trahappa"],
            22 => &["NightKaiwaSeparator", "Scenario_topstreamer_trakenjo"],
            27 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjo"],
            _ => &["DayPassing"],
        };
        fresh_route::finish_night(&mut r, &mut g, day, expected);
    }
    (r, g)
}

fn day30(choice: usize, route: Ending) -> (Runner, Game, Vec<String>) {
    let (mut r, mut g) = play_until_morning(choice, Route::Day30(route));
    assert_eq!(g.day_event(), DayEvent::ChooseEnding);
    assert!(!g.is_gedatsu);
    let (ending, before) = g.choose_ending_queue();
    assert_eq!(ending, route);
    assert_eq!(before, ["EndingSeparator"]);
    let mut queue = vec![];
    for event in before {
        enq(&mut r, &mut queue, &event);
    }
    enq(&mut r, &mut queue, needy::endings::class_id(ending));
    fresh_route::play(&mut r, &mut g, "EndingSeparator", 0);
    (r, g, queue)
}

#[test]
fn fresh_stressful_to_gallery() {
    stress_routes(false);
}

#[test]
fn fresh_kowai_internet_to_gallery() {
    stress_routes(true);
}

fn stress_routes(horror: bool) {
    for choice in 0..2 {
        let (mut r, mut g) = play_until_morning(choice, Route::Stress);
        let tweets = needy::master::tweet();
        for (day, stress) in [
            (11, 79),
            (12, 95),
            (13, 100),
            (14, 85),
            (15, 100),
            (16, 92),
            (17, 106),
            (18, 120),
        ] {
            assert_eq!((g.status.get(DayIndex), g.status.get(Stress)), (day, stress));
            if horror && day == 16 {
                break;
            }
            assert_eq!(g.status.get_max(Stress), if day <= 15 { 100 } else { 120 });
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("{other:?}"),
            };
            match day {
                12 => assert!(g.flags.before_wrist_cut && !g.flags.is_wrist_cut),
                13 => assert_eq!(event, "Status_Stress1_Day"),
                15 => assert_eq!(event, "Status_Stress2_Day"),
                _ => {}
            }
            play_events(&mut r, &mut g, vec![event]);
            match day {
                13 => {
                    fresh_route::command(&mut r, &mut g, "Darkness");
                    fresh_route::advance_slots(&mut r, &mut g, 2);
                }
                15 => assert!(g.flags.is_hakkyo),
                _ => {
                    let action = match day {
                        14 => "Internet2ch",
                        16.. => "InternetPoketterEgosa",
                        _ => "InternetPoketter",
                    };
                    for part in 0..2 {
                        if part == 1 {
                            let name = g.afternoon_dialog(&mut |_| 0).unwrap();
                            play_events(&mut r, &mut g, vec![name]);
                        }
                        fresh_route::command(&mut r, &mut g, action);
                        fresh_route::advance_slots(&mut r, &mut g, 1);
                    }
                }
            }
            assert_eq!(g.status.get(DayPart), 2);
            let night = g.enter_night(&mut |_| 0);
            if day == 18 {
                assert_eq!(g.status.get(Stress), 120);
                assert_eq!(night, ["Ending_Stressful"]);
                let cues = through_gallery(&mut g, night, "Stressful", "Ending_Stressful");
                let posts: Vec<_> = cues
                    .iter()
                    .filter_map(|cue| match cue {
                        Cue::Tweet { id, .. } => Some(id.as_str()),
                        _ => None,
                    })
                    .collect();
                assert_eq!(
                    posts,
                    [
                        "Ending_Stressful_Tweet001",
                        "Ending_Stressful_Tweet002",
                        "Ending_Stressful_Tweet003"
                    ]
                );
                break;
            }
            if matches!(day, 13 | 15) {
                let level = if day == 13 { 1 } else { 2 };
                assert_eq!(night, [format!("Status_Stress{level}_Night")]);
                assert_eq!(g.status.get_max(Stress), if level == 1 { 100 } else { 120 });
                r.enqueue(&night[0]);
                fresh_route::play(&mut r, &mut g, &night[0], 0);
                assert_eq!(r.queued(), ["Action_HaishinStart"]);
                r.remove_queued("Action_HaishinStart");
                assert_eq!(g.flags.alpha.as_deref(), Some("Darkness"));
                assert_eq!(g.flags.alpha_level, level);
            } else {
                play_events(&mut r, &mut g, night);
                if day >= 14 {
                    let alpha = match day {
                        14 => "Zatudan",
                        16 => "Otakutalk",
                        17 => "Kaisetu",
                        _ => unreachable!(),
                    };
                    assert!(g.neta.got_alpha.contains(&(alpha, 1)));
                    assert_eq!(g.start_haishin(alpha, 1).unwrap(), ["Action_HaishinStart"]);
                }
            }
            if day >= 13 {
                g.stream_started();
                assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
                g.shoot_all_tweets();
            } else {
                fresh_route::command(&mut r, &mut g, "InternetPoketter");
            }
            fresh_route::advance_slots(&mut r, &mut g, 1);
            let expected = match day {
                11 => &["Event_jinsei2"][..],
                14 => &["Scenario_start_follower_low", "DayPassing"],
                15 => &["Event_Dialog", "DayPassing"],
                17 => &["NightKaiwaSeparator", "Scenario_happa_yamihate"],
                _ => &["DayPassing"],
            };
            fresh_route::finish_night(&mut r, &mut g, day, expected);
        }
        if horror {
            play_horror(r, g);
        } else {
            assert!(g.achievements.iter().any(|id| id == "Ending_Stressful"));
        }
    }
}

fn play_horror(mut r: Runner, mut g: Game) {
    for day in 16..=24 {
        let event = match g.day_event() {
            DayEvent::Event(name) => name,
            DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
            other => panic!("day {day}: {other:?}"),
        };
        play_events(&mut r, &mut g, vec![event]);
        fresh_route::morning(&mut r, &mut g, day);
        for part in 0..3 {
            if part == 1 {
                let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                play_events(&mut r, &mut g, vec![event]);
            } else if part == 2 {
                let night = g.enter_night(&mut |_| 0);
                play_events(&mut r, &mut g, night);
            }
            if part == 2 && matches!(day, 19 | 23) {
                let alpha = if day == 19 { "Otakutalk" } else { "Kaisetu" };
                assert!(g.neta.got_alpha.contains(&(alpha, 1)));
                assert_eq!(g.start_haishin(alpha, 1).unwrap(), ["Action_HaishinStart"]);
                g.stream_started();
                assert!(g.end_haishin(&needy::master::tweet(), &mut |_| 0).unwrap().is_empty());
                g.shoot_all_tweets();
                fresh_route::advance_slots(&mut r, &mut g, 1);
                continue;
            }
            let action = if g.status.get(Love) < 10 {
                "PlayIchatuku"
            } else {
                "InternetPoketterEgosa"
            };
            fresh_route::command(&mut r, &mut g, action);
            fresh_route::advance_slots(&mut r, &mut g, 1);
        }
        let expected = match day {
            17 => &["NightKaiwaSeparator", "Scenario_happa_yamihate"][..],
            22 => &["NightKaiwaSeparator", "Scenario_topstreamer_trahappa"],
            _ => &["DayPassing"],
        };
        fresh_route::finish_night(&mut r, &mut g, day, expected);
    }
    assert!(g.flags.is_hakkyo && g.flags.is_wrist_cut);
    assert!(g.status.get(Stress) >= 80, "{}", g.status.get(Stress));
    let mut d = Dispatch {
        runner: r,
        queue: vec![],
    };
    for day in 25..=29 {
        assert_eq!(g.status.get(DayIndex), day);
        d.day(&mut g);
        let name = format!("Scenario_horror_day{}_day", day - 24);
        assert_eq!(d.runner.queued(), [name.as_str()]);
        if day == 29 {
            assert_eq!(d.runner.start_next(&mut g).unwrap().event, name);
            break;
        }
        fresh_route::play(&mut d.runner, &mut g, &name, 0);
        if day == 27 || day == 28 {
            let next = if day == 27 {
                "Scenario_horror_day3_day_AfterSine"
            } else {
                "Scenario_horror_day4_day_hakkyoed"
            };
            d.runner.enqueue(next);
            if day == 27 {
                fresh_route::play(&mut d.runner, &mut g, next, 0);
            } else {
                let r = &mut d.runner;
                assert_eq!(r.start_next(&mut g).unwrap().event, next);
                while !r.current.as_ref().unwrap().finished() {
                    if let Some(needy::dialogue::Step::Say(line)) = r
                        .current
                        .as_ref()
                        .unwrap()
                        .dialogue
                        .as_ref()
                        .unwrap()
                        .current()
                        .cloned()
                    {
                        r.fire_line_branch(&mut g, &line.id);
                    }
                    if !r.advance() {
                        r.choose(&mut g, 0).unwrap();
                    }
                }
                for (_, fx) in r.take_branch_fx() {
                    match fx {
                        needy::actionfx::Fx::BranchState(op) => r.apply_scheduled_state(&mut g, &op),
                        needy::actionfx::Fx::Window(app) if app == "Broadcast" => open_broadcast(&mut g),
                        _ => {}
                    }
                }
                assert_eq!(r.finish(&mut g).as_deref(), Some(next));
            }
        }
        if day < 28 {
            assert_eq!(d.runner.queued(), ["Action_HaishinStart"]);
            assert!(g.enter_night(&mut |_| 0).is_empty());
            assert!(d.runner.start_ending_bank(&mut g));
            assert!(g.windows.is_app_open("Bank"));
            assert!(!d.runner.start_ending_bank(&mut g));
            g.windows.close_app("Bank");
            open_broadcast(&mut g);
        }
        assert_eq!(g.status.get(DayPart), 2);
        g.stream_started();
        d.cast(&mut g, &format!("haishin_horror_day{}", day - 24));
        assert!(!g.flags.now_ending);
        assert_eq!(
            g.flags.now_ending_name.as_deref(),
            (day >= 26).then_some("KowaiInternet")
        );
        g.haishin_clean();
        if day == 26 || day == 28 {
            let after = format!("Scenario_horror_day{}_Afterhaisin", day - 24);
            fresh_route::play(&mut d.runner, &mut g, &after, 0);
            let effects = needy::actionfx::event_effects(&after, &g.status, true);
            assert!(effects.iter().any(|(_, fx)| matches!(fx, needy::actionfx::Fx::Morning)));
            for event in g.next_morning(&mut |_| 0) {
                d.push(&event);
            }
        }
        play_events(&mut d.runner, &mut g, vec![]);
    }
    finish_horror_route(g, d);
}

#[test]
fn fresh_jisatu_to_gallery() {
    for choice in 0..2 {
        let (mut r, mut g) = play_until_morning(choice, Route::HighYami);
        fresh_route::morning(&mut r, &mut g, 23);
        assert_eq!(g.status.get(Yami), 84);
        assert_eq!(g.day_event(), DayEvent::Dialog);
        assert!(!g.events_history.iter().any(|id| id == "Event_Jisatumisui"));
        let event = g
            .morning_dialog(&mut |count| {
                assert_eq!(count, 9);
                6
            })
            .unwrap();
        assert_eq!(event, "Event_Jisatumisui");
        r.enqueue(&event);
        finish_jisatu_route(g, r);
    }
}

#[test]
fn fresh_av_to_gallery() {
    for choice in 0..2 {
        let (_, mut g) = before_av(choice);
        let followers = g.status.get(Follower);
        let events = g.start_haishin("Hnahaisin", 5).unwrap();
        let cues = through_gallery(&mut g, events, "Av", "Ending_Av");
        assert!(cues
            .iter()
            .any(|cue| matches!(cue, Cue::Tweet { id, .. } if id == "Ending_AV_Tweet001")));
        assert_eq!(g.status.get(Follower), followers + 50_000);
    }
}

fn before_av(choice: usize) -> (Runner, Game) {
    let (mut runner, mut g) = play_until_morning(choice, Route::Day14Cast);
    let tweets = needy::master::tweet();
    for day in 14..=20 {
        let event = match g.day_event() {
            DayEvent::Event(name) => name,
            DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
            other => panic!("day {day}: {other:?}"),
        };
        if day == 19 {
            assert_eq!(event, "Status_Stress2_Day");
            play_events(&mut runner, &mut g, vec![event]);
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut runner, &mut g, night);
            fresh_route::command(&mut runner, &mut g, "SleepToTomorrow");
            fresh_route::advance_slots(&mut runner, &mut g, 1);
            fresh_route::finish_night(&mut runner, &mut g, day, &["DayPassing"]);
            continue;
        }
        play_events(&mut runner, &mut g, vec![event]);
        fresh_route::morning(&mut runner, &mut g, day);
        let action = match day {
            15 => "InternetYoutube",
            16 => "OkusuriDaypassOverdose",
            17 => "OdekakeShibuya",
            18 => "InternetPoketterEgosa",
            _ => "PlayMakeLove",
        };
        fresh_route::command(&mut runner, &mut g, action);
        if day == 15 || day == 18 {
            fresh_route::advance_slots(&mut runner, &mut g, 1);
            let event = g.afternoon_dialog(&mut |_| 0).unwrap();
            play_events(&mut runner, &mut g, vec![event]);
            fresh_route::command(&mut runner, &mut g, "PlayIchatuku");
            fresh_route::advance_slots(&mut runner, &mut g, 1);
        } else {
            fresh_route::advance_slots(&mut runner, &mut g, 2);
        }
        let night = g.enter_night(&mut |_| 0);
        play_events(&mut runner, &mut g, night);
        let (alpha, level) = match day {
            16 => ("Yamihaishin", 1),
            18 => ("Yamihaishin", 2),
            14 | 15 => ("Hnahaisin", day - 12),
            17 => ("Hnahaisin", 4),
            _ => ("Hnahaisin", 5),
        };
        assert!(g.neta_choose_enabled() && runner.queued().is_empty());
        if level > 1 {
            assert!(g.neta.used_alpha.contains(&(alpha, level - 1)));
        }
        assert!(
            g.neta.got_alpha.contains(&(alpha, level)),
            "day {day}: {}",
            g.status.get(Follower)
        );
        assert!(!g.neta.used_alpha.contains(&(alpha, level)));
        if level == 5 {
            break;
        }
        assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
        g.stream_started();
        assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
        g.shoot_all_tweets();
        fresh_route::advance_slots(&mut runner, &mut g, 1);
        let expected = match day {
            14 => &["Scenario_start_follower_low", "DayPassing"][..],
            15 => &["Event_Dialog", "DayPassing"],
            17 => &["NightKaiwaSeparator", "Scenario_happa_kenhate"],
            _ => &["DayPassing"],
        };
        fresh_route::finish_night(&mut runner, &mut g, day, expected);
    }
    assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (20, 2));
    (runner, g)
}

#[test]
fn fresh_kyouso_to_gallery() {
    for choice in 0..2 {
        let (mut r, mut g) = before_av(choice);
        let tweets = needy::master::tweet();
        for day in 20..30 {
            assert!(!g.flags.is_horror);
            if day > 26 {
                assert_eq!(g.day_event(), DayEvent::None);
                assert_eq!(
                    g.try_action("SleepToTomorrow"),
                    Ok(needy::game::ActionResult::NeedsTimePassConfirm)
                );
                let id =
                    needy::commands::choose_command("SleepToTomorrow", &g.status, g.status.is_today_gangimari).unwrap();
                assert!(g.confirm_action(&id));
                fresh_route::advance_slots(&mut r, &mut g, 3);
                fresh_route::finish_night(
                    &mut r,
                    &mut g,
                    day,
                    if day == 27 {
                        &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjo"]
                    } else {
                        &["DayPassing"]
                    },
                );
                continue;
            }
            if day > 20 {
                let event = match g.day_event() {
                    DayEvent::Event(name) => name,
                    DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                    other => panic!("day {day}: {other:?}"),
                };
                play_events(&mut r, &mut g, vec![event]);
                fresh_route::morning(&mut r, &mut g, day);
                let action = match day {
                    21 => "OkusuriHiPuronOverdose",
                    22 => "OkusuriHappa",
                    23 => "OkusuriDaypassOverdose",
                    _ => "OkusuriPsyche",
                };
                assert!(needy::neta::shortcut_actions("okusuri", g.status.get(Yami)).contains(&action));
                if day >= 24 {
                    assert!(g.status.get(Follower) >= if day == 24 { 100_000 } else { 250_000 });
                    assert!(g.neta.used_alpha.contains(&("Imbouron", day - 21)));
                }
                assert!(!g.is_gedatsu);
                fresh_route::command(&mut r, &mut g, action);
                assert_eq!(g.is_gedatsu, day == 26, "day {day}");
                fresh_route::advance_slots(&mut r, &mut g, 2);
                let night = g.enter_night(&mut |_| 0);
                play_events(&mut r, &mut g, night);
            }
            if matches!(day, 23 | 26) {
                fresh_route::command(&mut r, &mut g, "SleepToTomorrow");
            } else {
                let (alpha, level) = if day <= 21 {
                    ("Angel", day - 19)
                } else if day == 22 {
                    ("Imbouron", 3)
                } else {
                    ("Imbouron", day - 20)
                };
                assert!(g.neta_choose_enabled());
                assert!(g.neta.got_alpha.contains(&(alpha, level)));
                assert!(!g.neta.used_alpha.contains(&(alpha, level)));
                assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
                g.stream_started();
                assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
                g.shoot_all_tweets();
            }
            fresh_route::advance_slots(&mut r, &mut g, 1);
            let expected = match day {
                22 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjoikeike"][..],
                _ => &["DayPassing"],
            };
            fresh_route::finish_night(&mut r, &mut g, day, expected);
        }
        assert_eq!(g.day_event(), DayEvent::ChooseEnding);
        let (selected, before) = g.choose_ending_queue();
        assert_eq!(selected, Ending::Kyouso);
        assert_eq!(g.status.get(DayPart), 3);
        assert_eq!(before, ["EndingSeparator"]);
        let mut d = Dispatch {
            runner: r,
            queue: vec![],
        };
        d.push(&before[0]);
        d.push(needy::endings::class_id(selected));
        fresh_route::play(&mut d.runner, &mut g, "EndingSeparator", 0);
        d.script(&mut g, "Ending_Kyouso");
        assert_eq!(d.runner.queued(), ["Action_HaishinStart"]);
        assert!(d.runner.start_ending_bank(&mut g));
        assert!(g.windows.is_app_open("Bank"));
        g.windows.close_app("Bank");
        open_broadcast(&mut g);
        g.stream_started();
        d.cast(&mut g, "Ending_kyouso_haishin");
        assert!(d.queue.is_empty() && d.runner.queued().is_empty());
        check_gallery(
            &mut g,
            &mut Settings::default(),
            "Ending_Kyouso".into(),
            "Ending_Kyouso",
        );
    }
}

fn popular(choice: usize, ending: Ending) {
    let (mut r, mut g) = before_av(choice);
    let tweets = needy::master::tweet();
    for day in 20..30 {
        if day > 20 {
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("day {day}: {other:?}"),
            };
            play_events(&mut r, &mut g, vec![event]);
            fresh_route::morning(&mut r, &mut g, day);
            for part in 0..2 {
                if part == 1 {
                    let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                    play_events(&mut r, &mut g, vec![event]);
                }
                let action = if day == 29 && ending == Ending::Yarisute {
                    "InternetYoutube"
                } else {
                    "PlayIchatuku"
                };
                fresh_route::command(&mut r, &mut g, action);
                fresh_route::advance_slots(&mut r, &mut g, 1);
            }
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut r, &mut g, night);
        }
        let stream = match day {
            20 => Some(("Angel", 1)),
            21 => Some(("Angel", 2)),
            22 => Some(("Imbouron", 3)),
            25 => Some(("ASMR", 2)),
            26 => Some(("PR", 1)),
            27 => Some(("Angel", 3)),
            28 => Some(("Yamihaishin", 3)),
            _ => None,
        };
        if let Some((alpha, level)) = stream {
            assert!(g.neta_choose_enabled());
            assert!(g.neta.got_alpha.contains(&(alpha, level)));
            assert!(!g.neta.used_alpha.contains(&(alpha, level)));
            assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
            g.stream_started();
            assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
            g.shoot_all_tweets();
        } else {
            fresh_route::command(&mut r, &mut g, "SleepToTomorrow");
        }
        fresh_route::advance_slots(&mut r, &mut g, 1);
        let expected = match day {
            22 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjoikeike"][..],
            27 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjo"],
            _ => &["DayPassing"],
        };
        fresh_route::finish_night(&mut r, &mut g, day, expected);
    }
    assert_eq!(g.day_event(), DayEvent::ChooseEnding);
    assert_eq!(g.status.get(Follower), 672_958);
    assert_eq!(g.status.get(Love) >= 80, ending == Ending::Normal);
    let (selected, before) = g.choose_ending_queue();
    assert_eq!(selected, ending);
    assert_eq!(before, ["EndingSeparator"]);
    let mut queue = vec![];
    enq(&mut r, &mut queue, &before[0]);
    enq(&mut r, &mut queue, needy::endings::class_id(selected));
    fresh_route::play(&mut r, &mut g, "EndingSeparator", 0);
    let expected = if ending == Ending::Normal {
        "Ending_Normal"
    } else {
        "Ending_Yarisute"
    };
    assert_eq!(queue, [expected]);
    let mut pb = Playback::start(expected).unwrap();
    let mut prompts = 0;
    for _ in 0..200 {
        if g.windows.is_app_open("EndingDialog") {
            break;
        }
        match pb.next(&mut g, &mut |_| 0).unwrap() {
            Cue::WaitNight => click_note(&mut g, needy::notifications::Kind::Maturo),
            Cue::Prompt(_) => {
                prompts += 1;
                assert!(pb.choose(&g, 0));
            }
            _ => {}
        }
        for event in pb.take_events() {
            enq(&mut r, &mut queue, &event);
        }
    }
    if ending == Ending::Normal {
        assert!(g.trauma.is_none());
        assert_eq!(prompts, 0);
        assert!(r.queued().is_empty());
    } else {
        assert_eq!(prompts, 2);
        assert_eq!(r.queued(), ["Event_jinsei0"]);
    }
    check_gallery(&mut g, &mut Settings::default(), queue.remove(0), expected);
}

#[test]
fn fresh_normal_to_gallery() {
    for choice in 0..2 {
        popular(choice, Ending::Normal);
    }
}

#[test]
fn fresh_yarisute_to_gallery() {
    for choice in 0..2 {
        popular(choice, Ending::Yarisute);
    }
}

#[test]
fn fresh_yami_to_gallery() {
    for choice in 0..2 {
        let (mut runner, mut g) = play_until_morning(choice, Route::Day14Cast);
        let tweets = needy::master::tweet();
        for day in 14..=18 {
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("day {day}: {other:?}"),
            };
            play_events(&mut runner, &mut g, vec![event]);
            fresh_route::morning(&mut runner, &mut g, day);
            let action = match day {
                14 => "OkusuriDaypassOverdose",
                15 => "InternetPoketterEgosa",
                16 => "PlayIchatuku",
                17 => "OkusuriHiPuronOverdose",
                _ => "OkusuriHappa",
            };
            if action.starts_with("Okusuri") {
                assert!(needy::neta::shortcut_actions("okusuri", g.status.get(Yami)).contains(&action));
            }
            fresh_route::command(&mut runner, &mut g, action);
            if day == 15 || day == 16 {
                fresh_route::advance_slots(&mut runner, &mut g, 1);
                let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                play_events(&mut runner, &mut g, vec![event]);
                fresh_route::command(
                    &mut runner,
                    &mut g,
                    if day == 16 { "PlayIchatuku" } else { "Internet2ch" },
                );
                fresh_route::advance_slots(&mut runner, &mut g, 1);
            } else {
                fresh_route::advance_slots(&mut runner, &mut g, 2);
            }
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut runner, &mut g, night);
            let (alpha, level) = ("Yamihaishin", day - 13);
            assert!(g.neta.got_alpha.contains(&(alpha, level)) && !g.neta.used_alpha.contains(&(alpha, level)));
            if level == 5 {
                break;
            }
            assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
            g.stream_started();
            assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
            g.shoot_all_tweets();
            fresh_route::advance_slots(&mut runner, &mut g, 1);
            let expected = match day {
                14 => &["Scenario_start_follower_low", "DayPassing"][..],
                15 => &["Event_Dialog", "DayPassing"],
                16 => &["DayPassing"],
                17 => &["NightKaiwaSeparator", "Scenario_happa_yamihateikeike"],
                _ => unreachable!(),
            };
            fresh_route::finish_night(&mut runner, &mut g, day, expected);
        }
        assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (18, 2));
        assert_eq!(g.status.get(Follower), 280625);
        assert!(runner.queued().is_empty() && g.neta_choose_enabled());
        finish_yami_route(g, runner);
    }
}

#[test]
fn fresh_meta_to_gallery() {
    psyche_route(false);
}

#[test]
fn fresh_megaten_to_achievement() {
    psyche_route(true);
}

fn psyche_route(megaten: bool) {
    for choice in 0..2 {
        let (mut runner, mut g) = play_until_morning(choice, Route::HighYami);
        assert_eq!(g.flags.psyche_count, 0);
        for (day, yami) in [(23, 84), (24, 90), (25, 96), (26, 98), (27, 98)] {
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("day {day}: {other:?}"),
            };
            play_events(&mut runner, &mut g, vec![event]);
            fresh_route::morning(&mut runner, &mut g, day);
            assert_eq!(g.status.get(Yami), yami);
            assert!(needy::neta::shortcut_actions("okusuri", yami).contains(&"OkusuriPsyche"));
            fresh_route::command(&mut runner, &mut g, "OkusuriPsyche");
            assert_eq!(g.flags.psyche_count, day - 22);
            fresh_route::advance_slots(&mut runner, &mut g, 2);
            assert_eq!(g.status.get(DayPart), 2);
            if megaten && day == 25 {
                assert_eq!(g.status.get(Yami), g.status.get_max(Yami));
                let night = g.enter_night(&mut |range| {
                    assert_eq!(range, 100);
                    66
                });
                assert_eq!(night, ["Ending_Megaten"]);
                let mut d = Dispatch::default();
                d.push(&night[0]);
                let cues = d.script(&mut g, "Ending_Megaten");
                assert_eq!(
                    cues.iter()
                        .filter(|cue| matches!(cue,
                            Cue::JineRaw { id, count: 1 } if id == "Ending_Megaten_JINE001"
                        ))
                        .count(),
                    30
                );
                assert!(g.achievements.iter().any(|id| id == "Ending_Megaten"));
                assert!(cues.contains(&Cue::ReturnToBios));
                assert!(!g.windows.is_app_open("EndingDialog"));
                break;
            }
            if day == 27 {
                break;
            }
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut runner, &mut g, night);
            fresh_route::command(&mut runner, &mut g, "SleepToTomorrow");
            fresh_route::advance_slots(&mut runner, &mut g, 1);
            fresh_route::finish_night(&mut runner, &mut g, day, &["DayPassing"]);
        }
        if megaten {
            continue;
        }
        assert!(!g.is_gedatsu && !g.flags.now_ending);
        assert_eq!(g.status.get(Yami), g.status.get_max(Yami));
        assert!(g.status.get(Love) > 0);
        let night = g.enter_night(&mut |_| 0);
        assert_eq!(night, ["Ending_Meta"]);
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Meta"));
        let mut d = Dispatch { runner, queue: vec![] };
        d.push(&night[0]);
        finish_meta_route(g, d);
    }
}

#[test]
fn day24_love_jine_restores_shortcuts_after_the_selected_action() {
    for reply in 0..3 {
        let (mut r, mut g) = play_until_morning(0, Route::LoveJine);
        fresh_route::morning(&mut r, &mut g, 24);
        assert_eq!(g.status.get(Love), 63);
        assert_eq!(g.day_event(), DayEvent::Dialog);
        let event = g.morning_dialog(&mut |_| 0).unwrap();
        assert_eq!(event, "Event_LoveJINE");
        r.enqueue(&event);
        fresh_route::play(&mut r, &mut g, &event, reply);
        if reply == 0 {
            assert_eq!(g.executing_action.as_deref(), Some("PlayMakeLove"));
            assert!(!g.shortcuts_enabled && !g.commands_enabled && g.moved);
            assert_eq!(g.status.get(MadeLoveCounter), 1);
            let posts = g.shoot_all_tweets();
            assert_eq!(posts, [("Tweet158".into(), true, 24), ("Tweet158".into(), false, 24)]);
            fresh_route::advance_slots(&mut r, &mut g, 2);
            assert_eq!(g.status.get(DayPart), 2);
            assert!(g.neta_choose_enabled());
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut r, &mut g, night);
        } else {
            assert_eq!(g.status.get(MadeLoveCounter), 0);
            fresh_route::morning(&mut r, &mut g, 24);
        }
        assert!(g.executing_action.is_none());
        fresh_route::command(&mut r, &mut g, "InternetYoutube");
        fresh_route::advance_slots(&mut r, &mut g, 1);
        if reply == 0 {
            fresh_route::finish_night(&mut r, &mut g, 24, &["DayPassing"]);
        } else {
            assert_eq!(g.status.get(DayPart), 1);
        }
    }
}

#[test]
fn fresh_needy_to_gallery() {
    use needy::needy_end::{NeedyEnding, Outcome, Phase};
    for choice in 0..2 {
        let (runner, mut g, queue) = day30(choice, Ending::Needy);
        assert_eq!(queue, ["Ending_Needy"]);
        assert_eq!(
            (g.status.get(Follower), g.status.get(Love), g.status.get(Yami)),
            (28_942, 61, 60)
        );
        assert!(g.first_date.is_none());
        assert_eq!(g.status.get(MadeLoveCounter), 0);
        let mut d = Dispatch { runner, queue };
        let id = d.queue.remove(0);
        let (mut ending, first) = NeedyEnding::start(&mut g);
        let intro: Vec<_> = (0..5).map(|i| format!("Jine_BeforeEnding_Needy{i:03}")).collect();
        assert_eq!(first.lines, intro);
        click_note(&mut g, needy::notifications::Kind::Maturo);
        ending.on_day_part(&g).unwrap();
        ending.choose(&g, 1, &mut |_| 0).unwrap();
        assert_eq!(ending.phase, Phase::SexCount);
        let result = ending.choose(&g, 0, &mut |_| 0).unwrap();
        assert!(result
            .lines
            .starts_with(&["Ending_Kyouizon_JINE009".into(), "Ending_Kyouizon_JINE013".into()]));
        assert_eq!(result.outcome, Some(Outcome::Dead { focused: true }));
        assert!(g.achievements.is_empty());
        d.drain(&mut g, Playback::needy_finale(false));
        assert!(d.queue.is_empty() && d.runner.queued().is_empty());
        direct(&mut g, &id, "Ending_Needy");
    }
}

#[test]
fn fresh_sucide_to_gallery() {
    for choice in 0..2 {
        let (runner, mut g, queue) = day30(choice, Ending::Sucide);
        assert_eq!(
            (g.status.get(Follower), g.status.get(Love), g.status.get(Yami)),
            (28_942, 13, 60)
        );
        let mut d = Dispatch { runner, queue };
        assert_eq!(d.queue, ["Ending_Sucide"]);
        let id = d.queue.remove(0);
        let mut pb = Playback::start(&id).unwrap();
        let mut lines = vec![];
        let mut settings = Settings::default();
        for _ in 0..64 {
            if pb.finished() {
                break;
            }
            match pb.next(&mut g, &mut |_| 0).unwrap() {
                Cue::Jine(line) => lines.push(line),
                Cue::WaitNight => {
                    assert_eq!(lines.len(), 6);
                    click_note(&mut g, needy::notifications::Kind::Maturo);
                    assert_eq!(g.status.get(DayPart), 3);
                }
                _ => {}
            }
            assert!(pb.take_events().is_empty());
        }
        let mut expected: Vec<_> = (0..6).map(|i| format!("Jine_BeforeEnding_Suicide{i:03}")).collect();
        expected.extend((1..=4).map(|i| format!("Jine_Ending_Suicide{i:03}")));
        assert_eq!(lines, expected);
        assert_eq!(g.status.get(DayPart), 3);
        assert!(pb.finished() && g.achievements.is_empty());
        assert!(submit_ending(&mut g, &mut settings).is_none());
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Sucide"));
        let mut roots = scene::main_scene();
        scene::set_active(&mut roots, "liveend", true);
        let hits = scene::shortcuts_ex(&roots, false);
        let rect = hits.iter().find(|h| h.name == "liveend").unwrap().rect;
        let center = (rect.x + rect.w / 2., rect.y + rect.h / 2.);
        assert!(start_sucide_cast(&mut d.runner, &hits, center));
        assert!(d.runner.start_ending_bank(&mut g));
        assert!(g.windows.is_app_open("Bank"));
        g.windows.close_app("Bank");
        open_broadcast(&mut g);
        g.stream_started();
        d.cast(&mut g, "Ending_Sucide_haishin");
        assert!(d.queue.is_empty() && d.runner.queued().is_empty());
        check_gallery(&mut g, &mut settings, id, "Ending_Sucide");
    }
}

#[test]
fn fresh_work_to_gallery() {
    for choice in 0..2 {
        let (_, mut g, mut queue) = day30(choice, Ending::Work);
        assert_eq!(
            (g.status.get(Follower), g.status.get(Love), g.status.get(Yami)),
            (28_942, 63, 30)
        );
        assert_eq!(queue, ["Ending_Work"]);
        let id = queue.remove(0);
        let mut pb = Playback::start(&id).unwrap();
        let mut replies = [0, 1, 0, 2].into_iter();
        for _ in 0..100 {
            if g.windows.is_app_open("EndingDialog") {
                break;
            }
            if let Cue::Prompt(options) = pb.next(&mut g, &mut |_| 0).unwrap() {
                assert_eq!(options.len(), 3);
                assert!(pb.choose(&g, replies.next().unwrap()));
            }
            assert!(pb.take_events().is_empty());
        }
        assert!(replies.next().is_none());
        check_gallery(&mut g, &mut Settings::default(), id, "Ending_Work");
    }
}

#[test]
fn fresh_lust_to_gallery() {
    let tweets = needy::master::tweet();
    for choice in 0..2 {
        let (mut r, mut g) = play_until_morning(choice, Route::Stress);
        for day in 11..=23 {
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("day {day}: {other:?}"),
            };
            play_events(&mut r, &mut g, vec![event]);
            fresh_route::morning(&mut r, &mut g, day);
            if day % 2 == 1 {
                let count = (day - 11) / 2;
                assert_eq!(g.status.get(MadeLoveCounter), count);
                fresh_route::command(&mut r, &mut g, "PlayMakeLove");
                assert_eq!(g.executing_action.as_deref(), Some("PlayMakeLove"));
                let post = g.love_tweet(&tweets, "PlayMakeLove", &mut |_| 0);
                r.enqueue("Action_PlayMakeLove");
                fresh_route::play(&mut r, &mut g, "Action_PlayMakeLove", 0);
                if count == 6 {
                    assert!(post.is_none());
                    assert_eq!(g.status.get(MadeLoveCounter), 7);
                    assert_eq!(r.queued(), ["Ending_Lust"]);
                    let events = r.queued().iter().map(|id| id.to_string()).collect();
                    through_gallery(&mut g, events, "Lust", "Ending_Lust");
                    break;
                }
                assert!(r.queued().is_empty() && !g.flags.now_ending);
                let post = post.unwrap();
                assert_eq!(post, format!("Tweet{}", 158 + count));
                g.add_tweet(&tweets, &post);
            } else {
                fresh_route::command(&mut r, &mut g, "InternetDeai");
            }
            g.shoot_all_tweets();
            fresh_route::advance_slots(&mut r, &mut g, 2);
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut r, &mut g, night);
            fresh_route::command(&mut r, &mut g, "Internet2ch");
            fresh_route::advance_slots(&mut r, &mut g, 1);
            let expected = match day {
                11 => &["Event_jinsei2"][..],
                14 => &["Scenario_start_follower_low", "DayPassing"],
                15 => &["Event_Dialog", "DayPassing"],
                17 => &["NightKaiwaSeparator", "Scenario_happa_kenhate"],
                22 => &["NightKaiwaSeparator", "Scenario_topstreamer_trakenjo"],
                _ => &["DayPassing"],
            };
            fresh_route::finish_night(&mut r, &mut g, day, expected);
        }
    }
}
