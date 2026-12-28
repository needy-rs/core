use super::*;

#[test]
fn fresh_completed_to_gallery() {
    let routes: [fn(); 24] = [
        fresh_grand_to_gallery,
        fresh_happy_then_netshut_through_reload,
        fresh_meta_to_gallery,
        fresh_normal_to_gallery,
        || play_fresh_bad(0, &mut Settings::default()),
        fresh_work_to_gallery,
        fresh_needy_to_gallery,
        fresh_yami_to_gallery,
        fresh_av_to_gallery,
        fresh_healthy_to_gallery,
        fresh_lust_to_gallery,
        fresh_ntr_to_gallery,
        fresh_sukisuki_to_gallery,
        fresh_stressful_to_gallery,
        fresh_sucide_to_gallery,
        fresh_jine_to_gallery,
        fresh_kowai_internet_to_gallery,
        fresh_yarisute_to_gallery,
        fresh_kyouso_to_gallery,
        fresh_jisatu_to_gallery,
        fresh_jikka_to_gallery,
        fresh_ginga_to_gallery,
        fresh_dark_angel_to_gallery,
        fresh_ideon_to_gallery,
    ];
    let dir = std::env::temp_dir().join(format!("fresh-completed-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut settings = Settings::default();
    assert!(settings.mita_end.is_empty());
    settings.save(&path).unwrap();
    for (i, route) in routes.into_iter().enumerate() {
        assert!(!needy::boot::start(&settings, &dir).1.data0_visible);
        NEXT_GALLERY.set(Some(path.clone()));
        route();
        assert!(NEXT_GALLERY.take().is_none());
        let restored = Settings::load(&path).unwrap();
        assert_eq!(restored.mita_end[..i], settings.mita_end);
        assert_eq!(restored.mita_end.len(), i + 1);
        assert_eq!(restored.distinct_seen_without_netshut(), i + 1);
        assert!(!restored.has_seen("Ending_Completed") && !restored.adieu);
        settings = restored;
    }
    let gallery = needy::boot::ending_gallery(&settings, &needy::master::ending(), settings.lang());
    assert_eq!(gallery.len(), 24);
    assert!(gallery.iter().all(|entry| entry.achieved));
    assert!(needy::boot::start(&settings, &dir).1.data0_visible);
    std::fs::remove_dir_all(dir).unwrap();
    completed_route(settings);
}

#[test]
fn fresh_ideon_to_gallery() {
    for choice in 0..2 {
        let (mut r, mut g) = fresh_route::fresh(choice);
        let casts = [
            ("Otakutalk", 1),
            ("Gamejikkyou", 1),
            ("Imbouron", 1),
            ("Imbouron", 2),
            ("Gamejikkyou", 2),
            ("Angel", 1),
            ("Gamejikkyou", 3),
            ("Angel", 2),
            ("Gamejikkyou", 4),
            ("Angel", 3),
            ("Hnahaisin", 1),
            ("Angel", 4),
            ("Hnahaisin", 2),
            ("Angel", 5),
            ("Hnahaisin", 3),
            ("Hnahaisin", 4),
            ("PR", 1),
            ("Kaisetu", 1),
            ("PR", 2),
            ("PR", 3),
            ("Kaisetu", 2),
            ("PR", 4),
            ("Gamejikkyou", 5),
        ];
        for (day, (alpha, level)) in (3..).zip(casts) {
            ideon_day(&mut r, &mut g, day);
            if day == 25 {
                assert_eq!(g.status.get(Follower), 3_640_319);
                assert_eq!(g.status.get(RenzokuHaishinCount), 22);
                assert_eq!(g.status.get(GameCountBonus), 26);
                assert!(!g.flags.is_500mil);
            }
            stream(&mut r, &mut g, alpha, level);
            match day {
                16 => fresh_route::finish_night(&mut r, &mut g, day, &["Event_150mil"]),
                21 => fresh_route::finish_night(&mut r, &mut g, day, &["Event_300mil"]),
                25 => {
                    assert_eq!(g.status.get(Follower), 9_999_999);
                    fresh_route::finish_night(&mut r, &mut g, day, &["Event_500mil"]);
                }
                _ => next_day(&mut r, &mut g, day),
            }
        }
        assert!(g.flags.is_150mil && g.flags.is_300mil && g.flags.is_500mil);
        ideon_day(&mut r, &mut g, 26);
        fresh_route::command(&mut r, &mut g, "SleepToTomorrow");
        fresh_route::advance_slots(&mut r, &mut g, 1);
        assert_eq!(r.queued(), ["Ending_Ideon"]);
        let event = r.queued()[0].to_owned();
        r.remove_queued(&event);
        let mut d = Dispatch {
            runner: r,
            queue: vec![],
        };
        d.push(&event);
        finish_ideon(g, d);
    }
}

fn ideon_day(r: &mut Runner, g: &mut Game, day: i32) {
    fresh_route::morning(r, g, day);
    if day > 3 {
        day_event(r, g, day);
    }
    if day == 25 {
        assert_eq!(g.events_history.last().map(String::as_str), Some("Event_Gameholic"));
        fresh_route::advance_slots(r, g, 1);
    }
    while g.status.get(DayPart) < 2 {
        let part = g.status.get(DayPart);
        if part == 1 {
            let event = g.afternoon_dialog(&mut |_| 0).unwrap();
            play_events(r, g, vec![event]);
        }
        let (action, slots) = match (day, part) {
            (3 | 8 | 17 | 20, 0) | (21, 1) => ("InternetYoutube", 1),
            (4 | 8, 1) => ("InternetPoketter", 1),
            (7, 0) => ("OdekakeAkihabara", 2),
            (9 | 13, _) | (12 | 23 | 24, 1) => ("PlayIchatuku", 1),
            (11, 0) => ("OdekakeNakano", 2),
            (15, 0) => ("PlayMakeLove", 2),
            (18, 0) => ("OdekakeShibuya", 2),
            (19, 0) => ("InternetDeai", 2),
            _ => ("EntameGame", 1),
        };
        fresh_route::command(r, g, action);
        fresh_route::advance_slots(r, g, slots);
    }
    let night = g.enter_night(&mut |_| 0);
    play_events(r, g, night);
}

fn next_day(r: &mut Runner, g: &mut Game, day: i32) {
    let events: Vec<_> = r.queued().iter().map(|name| name.to_string()).collect();
    assert!(
        !events.iter().any(|name| name.starts_with("Ending_")),
        "day {day}: {events:?}"
    );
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
    assert!(
        g.neta.got_alpha.contains(&(alpha, level)),
        "day {}: {alpha} {level}",
        g.status.get(DayIndex)
    );
    assert!(!g.neta.used_alpha.contains(&(alpha, level)));
    assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
    g.stream_started();
    assert!(g.end_haishin(&needy::master::tweet(), &mut |_| 0).unwrap().is_empty());
    g.shoot_all_tweets();
    fresh_route::advance_slots(r, g, 1);
}

fn before_angel(choice: usize, grand: bool) -> (Runner, Game) {
    let (mut r, mut g) = fresh_route::fresh(choice);
    for day in 3..14 {
        if day > 3 {
            day_event(&mut r, &mut g, day);
        }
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
                let (alpha, level) = [
                    ("Gamejikkyou", 1),
                    ("Imbouron", 1),
                    ("Imbouron", 2),
                    ("Hnahaisin", 1),
                    ("ASMR", 1),
                ][(day - 6) as usize];
                stream(&mut r, &mut g, alpha, level);
            } else {
                let action = match (day, part) {
                    (3 | 8, 0) => "EntameGame",
                    (4, 0) => "InternetPoketter",
                    (5, 0) => "PlayIchatuku",
                    (11..=13, 0 | 1) if grand => "PlayIchatuku",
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
        if day == 19 && !grand {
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
            18 if grand => "OkusuriHiPuronOverdose",
            18 | 19 => "InternetPoketterEgosa",
            _ => "PlayMakeLove",
        };
        if action.starts_with("Okusuri") {
            assert!(needy::neta::shortcut_actions("okusuri", g.status.get(Yami)).contains(&action));
        }
        fresh_route::command(&mut r, &mut g, action);
        if day == 15 || action == "InternetPoketterEgosa" {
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
        if day == 20 {
            break;
        }
        let (alpha, level) = match day {
            16 => ("Yamihaishin", 1),
            18 if grand => ("Angel", 1),
            18 | 19 => ("Yamihaishin", 2),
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
        let (r, g) = angel_route(choice, false);
        finish_dark_angel(r, g, choice);
    }
}

#[test]
fn fresh_grand_to_gallery() {
    for choice in 0..2 {
        let (r, g) = million_route(choice, true);
        finish_grand(r, g);
    }
}

fn angel_route(choice: usize, grand: bool) -> (Runner, Game) {
    let (mut r, mut g) = before_angel(choice, grand);
    let last_day = if grand { 25 } else { 28 };
    for day in 20..=last_day {
        if day > 20 {
            day_event(&mut r, &mut g, day);
            if day == 27 {
                assert!(g.flags.is_shurokued);
                fresh_route::advance_slots(&mut r, &mut g, 2);
            } else if matches!(day, 23 | 24 | 26 | 28) || (grand && day == 21) {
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
    (r, g)
}

fn finish_dark_angel(r: Runner, mut g: Game, choice: usize) {
    assert_eq!(g.status.get(DayIndex), 29);
    assert!(g.neta.used_alpha.contains(&("Angel", 6)));
    assert!(!g.neta.used_alpha.contains(&("Angel", 5)));
    assert!(!g.flags.is_horror && !g.is_gedatsu);
    assert_eq!(g.day_event(), DayEvent::Event("Ending_DarkAngel".into()));
    let mut d = Dispatch {
        runner: r,
        queue: vec![],
    };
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
    register_route(&mut settings, |settings| {
        assert_eq!(
            record_ending(&mut g, settings, ending_full_id("DarkAngel")),
            "Ending_DarkAngel"
        );
    });
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::path::PathBuf::from(format!(
        "/tmp/opencode/dark-angel-{}-{choice}-{nonce}.json",
        std::process::id()
    ));
    settings.save(&path).unwrap();
    drop(settings);
    let settings = Settings::load(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(settings.mita_end, ["Ending_DarkAngel"]);
    assert!(
        needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang())
            .iter()
            .any(|entry| entry.id == "Ending_DarkAngel" && entry.achieved)
    );
}

fn million_route(choice: usize, angel_five: bool) -> (Runner, Game) {
    let (mut r, mut g) = angel_route(choice, true);
    assert_eq!(g.status.get(DayIndex), 26);
    assert!(!g.flags.is_hakkyo);
    assert!(g.status.get(Follower) >= 1_000_000);
    for day in 26..=28 {
        day_event(&mut r, &mut g, day);
        if day == 27 {
            assert!(g.flags.is_shurokued);
        } else {
            fresh_route::morning(&mut r, &mut g, day);
            fresh_route::command(&mut r, &mut g, "PlayMakeLove");
        }
        fresh_route::advance_slots(&mut r, &mut g, 2);
        let night = g.enter_night(&mut |_| 0);
        play_events(&mut r, &mut g, night);
        if day == 26 && angel_five {
            stream(&mut r, &mut g, "Angel", 5);
        } else {
            let action = if day == 26 { "SleepToTomorrow" } else { "PlayIchatuku" };
            fresh_route::command(&mut r, &mut g, action);
            fresh_route::advance_slots(&mut r, &mut g, 1);
        }
        next_day(&mut r, &mut g, day);
    }
    assert_eq!(g.neta.used_alpha.contains(&("Angel", 5)), angel_five);
    assert!(!g.neta.used_alpha.contains(&("Angel", 6)));
    assert_eq!(g.day_event(), DayEvent::Event("Event_MV_koukai".into()));
    play_events(&mut r, &mut g, vec!["Event_MV_koukai".into()]);
    fresh_route::command(&mut r, &mut g, "OdekakeUeno");
    fresh_route::advance_slots(&mut r, &mut g, 2);
    let night = g.enter_night(&mut |_| 0);
    play_events(&mut r, &mut g, night);
    fresh_route::command(&mut r, &mut g, "SleepToTomorrow");
    fresh_route::advance_slots(&mut r, &mut g, 1);
    next_day(&mut r, &mut g, 29);
    assert_eq!(g.day_event(), DayEvent::ChooseEnding);
    assert!(!g.is_gedatsu);
    assert!(g.status.get(Follower) >= 1_000_000);
    assert!(g.status.get(Love) >= 80);
    (r, g)
}

fn finish_grand(r: Runner, mut g: Game) {
    assert!(g.status.get(Yami) >= 80);
    let (ending, before) = g.choose_ending_queue();
    assert_eq!(ending, Ending::Grand);
    assert_eq!(before, ["EndingSeparator"]);
    let mut d = Dispatch {
        runner: r,
        queue: vec![],
    };
    d.push(&before[0]);
    d.push(needy::endings::class_id(ending));
    fresh_route::play(&mut d.runner, &mut g, "EndingSeparator", 0);
    assert_eq!(d.queue, ["Ending_Grand"]);
    let id = d.queue.remove(0);
    d.runner.apply_meta_flags(&mut g, &id);
    let mut pb = Playback::start(&id).unwrap();
    let mut lines = vec![];
    for _ in 0..100 {
        if pb.finished() {
            break;
        }
        match pb.next(&mut g, &mut |_| 0).unwrap() {
            Cue::Jine(line) => lines.push(line),
            Cue::WaitNight => click_note(&mut g, needy::notifications::Kind::Maturo),
            _ => {}
        }
        for event in pb.take_events() {
            d.push(&event);
        }
    }
    assert!(pb.finished());
    assert_eq!(lines, [0, 1, 2, 3].map(|i| format!("Jine_BeforeEnding_Grand00{i}")));
    assert_eq!(g.status.get(DayPart), 3);
    assert!(g.windows.is_app_open("App_Ending_Grand"));
    assert!(g.windows.is_app_open("LiveDark"));
    d.cast(&mut g, "Ending_Grand_haishin");
    assert!(d.queue.is_empty() && d.runner.queued().is_empty());
    check_gallery(&mut g, &mut Settings::default(), id, "Ending_Grand");
}

#[test]
fn fresh_happy_then_netshut_through_reload() {
    for choice in 0..2 {
        let mut settings = Settings::default();
        let path = std::env::temp_dir().join(format!(
            "fresh-happy-{}-{choice}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        for expected in ["Ending_Happy", "Ending_NetShut"] {
            let (mut r, mut g) = million_route(choice, false);
            let (ending, before) = g.choose_ending_queue();
            assert_eq!(ending, Ending::Happy);
            assert_eq!(before, ["EndingSeparator"]);
            let mut queue = vec![];
            enq(&mut r, &mut queue, &before[0]);
            enq(&mut r, &mut queue, needy::endings::class_id(ending));
            fresh_route::play(&mut r, &mut g, "EndingSeparator", 0);
            assert_eq!(queue, ["Ending_Happy"]);
            let mut pb = Playback::start_with(
                &queue.remove(0),
                needy::ending_script::PlayCtx {
                    happy_seen: settings.has_seen("Ending_Happy"),
                    ..Default::default()
                },
            )
            .unwrap();
            let mut lines = vec![];
            for _ in 0..64 {
                assert!(!pb.needs_happy_probe(&g));
                match pb.next(&mut g, &mut |_| 0).unwrap() {
                    Cue::WaitNight => {
                        click_note(&mut g, needy::notifications::Kind::Maturo);
                        break;
                    }
                    Cue::Jine(line) => lines.push(line),
                    _ => {}
                }
            }
            assert_eq!(
                lines,
                [0, 1, 2, 3, 4, 5].map(|i| format!("Jine_BeforeEnding_Happy00{i}"))
            );
            assert_eq!(g.status.get(DayPart), 3);
            assert_eq!(pb.needs_happy_probe(&g), expected == "Ending_NetShut");
            if pb.needs_happy_probe(&g) {
                let mut probe = HappyProbe::default();
                let now = std::time::Instant::now();
                let result = probe.poll(true, now, |tx| tx.send((now, false)).unwrap());
                assert_eq!(result, Some(false));
                pb.set_online(result.unwrap());
            }
            play(&mut g, &mut r, &mut queue, pb);
            assert!(submit_ending(&mut g, &mut settings).is_none());
            if expected == "Ending_Happy" {
                ending_cast(&mut g, &mut r, &mut queue, true);
                let after = Playback::start(&queue.remove(0)).unwrap();
                play(&mut g, &mut r, &mut queue, after);
                click_note(&mut g, needy::notifications::Kind::Uraura);
                let mut view = needy::uraura::View::open(0.0);
                view.click_account(1.0);
                view.click_follow(12.0);
                assert!(finish_uratter(&mut g, &view, 16.4));
            } else {
                assert_eq!(queue, ["Ending_NetShut"]);
                let offline = Playback::start(&queue.remove(0)).unwrap();
                let cues = play(&mut g, &mut r, &mut queue, offline);
                assert!(cues.contains(&Cue::Wait(120000)));
            }
            assert!(r.queued().is_empty() && queue.is_empty());
            assert!(g.achievements.iter().any(|id| id == expected));
            register_route(&mut settings, |settings| {
                assert_eq!(submit_ending(&mut g, settings).as_deref(), Some(expected));
            });
            settings.save(&path).unwrap();
            settings = Settings::load(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            assert_eq!(settings.mita_end.last().unwrap(), expected);
            let (_, blocks) = scene::ending_screen_items(&scene::prefabs(), expected, &settings.mita_end);
            assert!(blocks.iter().any(|b| b.id == "Ending_Happy"));
            assert!(!blocks.iter().any(|b| b.id == "Ending_NetShut"));
        }
        assert_eq!(settings.mita_end, ["Ending_Happy", "Ending_NetShut"]);
    }
}
