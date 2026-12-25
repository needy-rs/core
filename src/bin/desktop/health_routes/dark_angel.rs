use super::*;

fn next_day(r: &mut Runner, g: &mut Game, day: i32) {
    let events: Vec<_> = r.queued().iter().map(|name| name.to_string()).collect();
    assert!(!events.iter().any(|name| name.starts_with("Ending_")), "day {day}: {events:?}");
    if events == ["Event_Nerarenai_Night"] {
        fresh_route::play(r, g, &events[0], 0);
        assert!(g.in_night_bonus);
        fresh_route::command(r, g, "InternetYoutube");
        fresh_route::advance_slots(r, g, 1);
        assert_eq!(r.queued(), ["DayPassing"]);
        fresh_route::play(r, g, "DayPassing", 0);
        fresh_route::morning(r, g, day + 1);
        return;
    }
    let expected: Vec<_> = events.iter().map(String::as_str).collect();
    fresh_route::finish_night(r, g, day, &expected);
}

fn day_event(r: &mut Runner, g: &mut Game, day: i32) {
    let event = match g.day_event() {
        DayEvent::Event(name) => name,
        DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
        other => panic!("day {day}: {other:?}"),
    };
    play_events(r, g, vec![event]);
}

fn stream(r: &mut Runner, g: &mut Game, alpha: &'static str, level: i32) {
    assert!(g.neta_choose_enabled());
    assert!(g.neta.got_alpha.contains(&(alpha, level)), "day {}: {alpha} {level}", g.status.get(DayIndex));
    assert!(!g.neta.used_alpha.contains(&(alpha, level)));
    assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
    g.stream_started();
    assert!(g.end_haishin(&needy::master::tweet(), &mut |_| 0).unwrap().is_empty());
    g.shoot_all_tweets();
    fresh_route::advance_slots(r, g, 1);
}

fn before_dark_angel(choice: usize) -> (Runner, Game) {
    let (mut r, mut g) = fresh_route::fresh(choice);
    for day in 3..14 {
        if day > 3 { day_event(&mut r, &mut g, day); }
        fresh_route::morning(&mut r, &mut g, day);
        for part in 0..3 {
            if part == 1 {
                let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                play_events(&mut r, &mut g, vec![event]);
            } else if part == 2 {
                let night = g.enter_night(&mut |_| 0);
                play_events(&mut r, &mut g, night);
            }
            if part == 2 && (6..=10).contains(&day) {
                let (alpha, level) = [("Gamejikkyou", 1), ("Imbouron", 1), ("Imbouron", 2),
                    ("Hnahaisin", 1), ("ASMR", 1)][(day - 6) as usize];
                stream(&mut r, &mut g, alpha, level);
            } else {
                let action = match (day, part) {
                    (3 | 8, 0) => "EntameGame",
                    (4, 0) => "InternetPoketter",
                    (5, 0) => "PlayIchatuku",
                    (_, 2) => "SleepToTomorrow",
                    _ => "InternetYoutube",
                };
                fresh_route::command(&mut r, &mut g, action);
                fresh_route::advance_slots(&mut r, &mut g, 1);
            }
        }
        next_day(&mut r, &mut g, day);
    }
    for day in 14..=20 {
        day_event(&mut r, &mut g, day);
        if day == 19 {
            let night = g.enter_night(&mut |_| 0);
            play_events(&mut r, &mut g, night);
            stream(&mut r, &mut g, "Angel", 1);
            next_day(&mut r, &mut g, day);
            continue;
        }
        fresh_route::morning(&mut r, &mut g, day);
        let action = match day {
            15 => "InternetYoutube",
            16 => "OkusuriDaypassOverdose",
            17 => "OdekakeShibuya",
            18 => "InternetPoketterEgosa",
            _ => "PlayMakeLove",
        };
        fresh_route::command(&mut r, &mut g, action);
        if day == 15 || day == 18 {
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
        if day == 20 { break; }
        let (alpha, level) = match day {
            16 => ("Yamihaishin", 1),
            18 => ("Yamihaishin", 2),
            14 | 15 => ("Hnahaisin", day - 12),
            17 => ("Hnahaisin", 4),
            _ => unreachable!(),
        };
        stream(&mut r, &mut g, alpha, level);
        next_day(&mut r, &mut g, day);
    }
    (r, g)
}

#[test]
fn fresh_dark_angel_to_gallery() {
    for choice in 0..2 {
        let (mut r, mut g) = before_dark_angel(choice);
        for day in 20..=28 {
            if day > 20 {
                day_event(&mut r, &mut g, day);
                if day == 27 {
                    assert!(g.flags.is_shurokued);
                    fresh_route::advance_slots(&mut r, &mut g, 2);
                } else if matches!(day, 23 | 24 | 26 | 28) {
                    let action = if day <= 24 { "OkusuriHappa" } else { "OkusuriPsyche" };
                    assert!(needy::neta::shortcut_actions("okusuri", g.status.get(Yami)).contains(&action));
                    fresh_route::command(&mut r, &mut g, action);
                    fresh_route::advance_slots(&mut r, &mut g, 2);
                } else {
                    fresh_route::morning(&mut r, &mut g, day);
                    for part in 0..2 {
                        if part == 1 {
                            let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                            play_events(&mut r, &mut g, vec![event]);
                        }
                        let action = match (day, part) {
                            (22 | 25, 0) => "InternetYoutube",
                            _ => "PlayIchatuku",
                        };
                        fresh_route::command(&mut r, &mut g, action);
                        fresh_route::advance_slots(&mut r, &mut g, 1);
                    }
                }
                let night = g.enter_night(&mut |_| 0);
                play_events(&mut r, &mut g, night);
            }
            if day == 28 {
                assert_eq!(g.status.get(Follower), 1_126_509);
                assert!(g.flags.is_hakkyo);
                assert!(g.neta.got_alpha.contains(&("Angel", 6)));
            }
            let (alpha, level) = match day {
                20 => ("Angel", 2),
                21 => ("Imbouron", 3),
                22 => ("PR", 1),
                23 => ("Angel", 3),
                24 => ("Angel", 4),
                25 => ("PR", 2),
                26 => ("Imbouron", 4),
                27 => ("ASMR", 2),
                28 => ("Angel", 6),
                _ => unreachable!(),
            };
            stream(&mut r, &mut g, alpha, level);
            next_day(&mut r, &mut g, day);
        }
        assert_eq!(g.status.get(DayIndex), 29);
        assert!(g.neta.used_alpha.contains(&("Angel", 6)));
        assert!(!g.neta.used_alpha.contains(&("Angel", 5)));
        assert!(!g.flags.is_horror && !g.is_gedatsu);
        assert_eq!(g.day_event(), DayEvent::Event("Ending_DarkAngel".into()));
        let mut d = Dispatch { runner: r, queue: vec![] };
        d.push("Ending_DarkAngel");
        d.script(&mut g, "Ending_DarkAngel");
        assert!(d.runner.start_ending_bank(&mut g));
        assert!(g.windows.is_app_open("Bank"));
        g.windows.close_app("Bank");
        open_broadcast(&mut g);
        g.stream_started();
        d.cast(&mut g, "Ending_DarkAngel_haishin");
        assert!(d.queue.is_empty() && d.runner.queued().is_empty());
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("DarkAngel"));
        assert!(ending_is_direct("DarkAngel"));
        assert!(g.achievements.iter().any(|id| id == "Ending_DarkAngel"));
        assert!(!g.windows.is_app_open("EndingDialog"));
        let mut settings = Settings::default();
        assert_eq!(record_ending(&mut g, &mut settings, "Ending_DarkAngel".into()), "Ending_DarkAngel");
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::path::PathBuf::from(format!("/tmp/opencode/dark-angel-{}-{choice}-{nonce}.json", std::process::id()));
        settings.save(&path).unwrap();
        drop(settings);
        let settings = Settings::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(settings.mita_end, ["Ending_DarkAngel"]);
        assert!(needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang())
            .iter().any(|entry| entry.id == "Ending_DarkAngel" && entry.achieved));
    }
}
