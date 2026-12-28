use super::*;
use needy as api;
use needy::events::DayEvent;
use needy::settings::Settings;
#[path = "../../../runner/fresh_route.rs"]
mod fresh_route;

#[path = "work.rs"]
mod work;

#[test]
fn fresh_ntr_to_gallery() {
    let tweets = needy::master::tweet();
    for choice in 0..2 {
        let (mut runner, mut g) = fresh_route::fresh(choice);
        for (day, love) in [(3, 30), (4, 20), (5, 10), (6, 0)] {
            if day > 3 {
                let event = match g.day_event() {
                    DayEvent::Event(name) => name,
                    DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                    other => panic!("{other:?}"),
                };
                runner.enqueue(&event);
                fresh_route::play(&mut runner, &mut g, &event, 0);
            }
            fresh_route::morning(&mut runner, &mut g, day);
            assert_eq!(g.status.get(Love), love + 10);
            fresh_route::command(&mut runner, &mut g, "InternetDeai");
            assert_eq!(g.day_action_history.last().map(String::as_str), Some("InternetDeai2"));
            let post = g.command_tweet(&tweets, "InternetDeai2", &mut |_| 0).unwrap();
            g.add_tweet(&tweets, &post);
            assert_eq!(g.shoot_all_tweets()[0].0, post);
            fresh_route::advance_slots(&mut runner, &mut g, 2);
            assert_eq!((g.status.get(DayPart), g.status.get(Love)), (2, love));
            if day == 6 {
                break;
            }
            let night = g.enter_night(&mut |_| 0);
            assert!(!night.iter().any(|name| name.starts_with("Ending_")));
            for event in night {
                runner.enqueue(&event);
                fresh_route::play(&mut runner, &mut g, &event, 0);
            }
            fresh_route::command(&mut runner, &mut g, "SleepToTomorrow");
            fresh_route::advance_slots(&mut runner, &mut g, 1);
            fresh_route::finish_night(&mut runner, &mut g, day, &["DayPassing"]);
        }
        assert!(runner.queued().is_empty() && g.status.get(Yami) > 0);
        let night = g.enter_night(&mut |_| 0);
        assert_eq!(night, ["Ending_Ntr"]);
        let cues = through_gallery(&mut g, night, "Ntr", "Ending_Ntr");
        let posts: Vec<_> = cues
            .iter()
            .filter_map(|cue| match cue {
                Cue::Tweet { id, .. } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(posts, ["Ending_NTR_Haisin_Tweet001"]);
    }
}

#[test]
fn fresh_sukisuki_to_gallery() {
    for choice in 0..2 {
        let (mut runner, mut g) = fresh_route::fresh(choice);
        assert_eq!(g.status.get(Love), 40);
        for (day, night_love) in [(3, 48), (4, 60), (5, 72), (6, 86), (7, 100)] {
            if day > 3 {
                let event = match g.day_event() {
                    DayEvent::Event(name) => name,
                    DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                    other => panic!("{other:?}"),
                };
                runner.enqueue(&event);
                fresh_route::play(&mut runner, &mut g, &event, 0);
            }
            fresh_route::morning(&mut runner, &mut g, day);
            for part in 0..2 {
                play_ichatuku(&mut runner, &mut g);
                assert_eq!(g.status.get(DayPart), part + 1);
                if part == 0 {
                    let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                    runner.enqueue(&event);
                    fresh_route::play(&mut runner, &mut g, &event, 0);
                }
            }
            assert_eq!(g.status.get(Love), night_love);
            if day == 7 {
                break;
            }
            let night = g.enter_night(&mut |_| 0);
            assert!(!night.iter().any(|name| name.starts_with("Ending_")));
            for event in night {
                runner.enqueue(&event);
                fresh_route::play(&mut runner, &mut g, &event, 0);
            }
            play_ichatuku(&mut runner, &mut g);
            fresh_route::finish_night(&mut runner, &mut g, day, &["DayPassing"]);
        }
        assert_eq!(g.status.get(Love), g.status.get_max(Love));
        assert!(runner.queued().is_empty() && g.status.get(Yami) > 0);
        let night = g.enter_night(&mut |_| 0);
        assert_eq!(night, ["Ending_Sukisuki"]);
        let cues = through_gallery(&mut g, night, "Sukisuki", "Ending_Sukisuki");
        let repeat = Cue::Jine("JINE_Ending_Sukisuki002".into());
        let mut expected = vec![Cue::Jine("JINE_Ending_Sukisuki001".into())];
        expected.extend(vec![repeat.clone(); 3]);
        expected.push(Cue::LoveOut);
        expected.extend(vec![repeat; 6]);
        expected.extend([Cue::Achievement("Ending_Sukisuki".into()), Cue::Osimai]);
        assert!(cues.ends_with(&expected));
    }
}

fn play_ichatuku(runner: &mut Runner, g: &mut Game) {
    let (id, delta) = if g.status.get(Love) < 80 {
        ("PlayIchatukuIchatuku", 4)
    } else {
        ("PlayIchatukuKizu", 6)
    };
    let expected = (g.status.get(Love) + delta).min(g.status.get_max(Love));
    fresh_route::command(runner, g, "PlayIchatuku");
    assert_eq!(g.day_action_history.last().map(String::as_str), Some(id));
    assert_eq!(g.status.get(Love), expected);
    fresh_route::advance_slots(runner, g, 1);
}

#[test]
fn fresh_healthy_to_gallery() {
    for choice in 0..2 {
        let (mut runner, mut g) = fresh_route::fresh(choice);
        let tweets = needy::master::tweet();
        for (day, before, after) in [(3, 15, 5), (4, 1, 0)] {
            if day == 4 {
                assert_eq!(g.day_event(), DayEvent::Dialog);
                let event = g.morning_dialog(&mut |_| 0).unwrap();
                runner.enqueue(&event);
                fresh_route::play(&mut runner, &mut g, &event, 0);
            }
            fresh_route::morning(&mut runner, &mut g, day);
            assert_eq!(g.status.get(Yami), before);
            fresh_route::command(&mut runner, &mut g, "OdekakeHospital");
            let post = g.command_tweet(&tweets, "OdekakeHospital", &mut |_| 0).unwrap();
            g.add_tweet(&tweets, &post);
            assert_eq!(g.shoot_all_tweets()[0].0, post);
            fresh_route::advance_slots(&mut runner, &mut g, 2);
            assert_eq!(g.status.get(DayPart), 2);
            assert_eq!(g.status.get(Yami), after);
            if day == 3 {
                let night = g.enter_night(&mut |_| 0);
                assert_eq!(night, ["LineWeekDay003"]);
                runner.enqueue(&night[0]);
                fresh_route::play(&mut runner, &mut g, &night[0], 0);
                fresh_route::command(&mut runner, &mut g, "SleepToTomorrow");
                fresh_route::advance_slots(&mut runner, &mut g, 1);
                fresh_route::finish_night(&mut runner, &mut g, day, &["DayPassing"]);
            }
        }
        assert!(runner.queued().is_empty() && g.tweet_queue.is_empty());
        let night = g.enter_night(&mut |_| 0);
        assert_eq!(night, ["Ending_Healthy"]);
        let cues = through_gallery(&mut g, night, "Healthy", "Ending_Healthy");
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
                "Ending_Kenjou_Tweet001",
                "Ending_Kenjou_Tweet002",
                "Ending_Kenjou_Tweet003"
            ]
        );
        assert!(cues
            .iter()
            .any(|cue| matches!(cue, Cue::Bgm { id, .. } if id == "BGM_ending_kenjo")));
    }
}

#[test]
fn fresh_jikka_to_gallery() {
    for choice in 0..2 {
        let (mut runner, mut g) = fresh_route::fresh(choice);
        fresh_route::play_days(&mut runner, &mut g, 8);
        assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (10, 4));
        assert!(g.status.get(Follower) < 10_000);
        assert!(!g.neta.got_alpha.contains(&("Angel", 1)));
        assert!(g.pending_day_notifier);
        eprintln!(
            "Jikka: tutorial choice {choice}, day 10 followers {}",
            g.status.get(Follower)
        );
        let id = runner.take_scripted_ending().unwrap();
        assert_eq!(id, "Ending_Jikka");
        assert!(runner.queued().is_empty());
        let mut queue = vec![];
        let cues = play(&mut g, &mut runner, &mut queue, Playback::start(&id).unwrap());
        let lines: Vec<_> = cues
            .iter()
            .filter_map(|cue| match cue {
                Cue::Jine(line) => Some(line.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            lines,
            [
                "Event_Aim_NotAchieved_Day14_LINE001",
                "Event_Aim_NotAchieved_Day14_LINE002"
            ]
        );
        assert!(cues.contains(&Cue::Anim("stream_ame_out_a".into())));
        assert!(queue.is_empty() && runner.queued().is_empty());
        let mut settings = Settings::default();
        check_gallery(&mut g, &mut settings, id, "Ending_Common");
        let path = std::env::temp_dir().join(format!(
            "fresh-jikka-{}-{choice}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        settings.save(&path).unwrap();
        let restored = Settings::load(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(restored.mita_end, ["Ending_Jikka"]);
        let (_, blocks) = scene::ending_screen_items(&scene::prefabs(), "Ending_None", &restored.mita_end);
        assert_eq!(blocks.iter().filter(|b| b.id == "Ending_Jikka").count(), 1);
    }
}

#[test]
fn fresh_bad_to_gallery() {
    struct TempDir(std::path::PathBuf);
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("needy-bad-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let dir = TempDir(dir);
    let path = dir.0.join("settings.json");
    let mut settings = Settings::default();
    assert!(!path.exists());
    for choice in 0..2 {
        assert_eq!(settings.has_seen("Ending_Bad"), choice == 1);
        play_fresh_bad(choice, &mut settings);
        settings.save(&path).unwrap();
        drop(settings);
        settings = Settings::load(&path).unwrap();
        assert_eq!(settings.mita_end, vec!["Ending_Bad"; choice + 1]);
        assert_eq!(settings.distinct_seen(), 1);
        let prefabs = scene::prefabs();
        let (items, blocks) = scene::ending_screen_items(&prefabs, "Ending_None", &settings.mita_end);
        assert_eq!(blocks.iter().filter(|b| b.id == "Ending_Bad").count(), 1);
        let color = |id: &str| {
            let path = format!("ending/block/{id}");
            let mut matching = items.iter().filter(|item| item.path == path);
            let Kind::Image { color, .. } = &matching.next().unwrap().kind else {
                panic!()
            };
            assert!(matching.next().is_none());
            *color
        };
        assert_ne!(color("Ending_Bad"), color("Ending_Work"));
    }
}

fn play_fresh_bad(choice: usize, settings: &mut Settings) {
    let (mut runner, mut g) = fresh_route::fresh(choice);
    fresh_route::through_day_30(&mut runner, &mut g);
    assert!(!g.is_gedatsu && g.status.get(Follower) < 500_000);
    assert!(g.status.get(Love) < 60 && g.status.get(Yami) < 60);
    let (ending, before) = g.choose_ending_queue();
    let mut queue = vec![];
    for event in before {
        enq(&mut runner, &mut queue, &event);
    }
    enq(&mut runner, &mut queue, needy::endings::class_id(ending));
    fresh_route::play(&mut runner, &mut g, "EndingSeparator", 0);
    assert_eq!(queue, ["Ending_Bad"]);
    let id = queue.remove(0);
    let mut pb = Playback::start(&id).unwrap();
    let mut lines = vec![];
    let mut posts = vec![];
    let mut night = false;
    for _ in 0..100 {
        if g.windows.is_app_open("EndingDialog") {
            break;
        }
        match pb.next(&mut g, &mut |_| 0).unwrap() {
            Cue::WaitNight => {
                assert!(!night && lines.len() == 7);
                assert!(submit_ending(&mut g, settings).is_none());
                click_note(&mut g, needy::notifications::Kind::Maturo);
                assert_eq!(g.status.get(DayPart), 3);
                night = true;
            }
            Cue::Jine(line) => lines.push(line),
            Cue::Tweet { id, .. } => {
                assert!(night && lines.len() == 10);
                posts.push(id);
            }
            _ => {}
        }
        assert!(pb.take_events().is_empty());
    }
    let mut expected: Vec<_> = (0..7).map(|i| format!("Jine_BeforeEnding_Bad{i:03}")).collect();
    expected.extend((0..3).map(|i| format!("Jine_Ending_bad{i:03}")));
    expected.push("Ending_Work_Last".into());
    assert_eq!(lines, expected);
    assert_eq!(posts, ["Ending_bad_ura", "Ending_bad_omote"]);
    assert!(runner.queued().is_empty());
    if choice == 0 {
        check_gallery(&mut g, settings, id, "Ending_Bad");
    } else {
        assert_eq!(submit_ending(&mut g, settings), Some(id));
        assert!(submit_ending(&mut g, settings).is_none());
    }
}

#[test]
fn fresh_jine_to_gallery() {
    for choice in 0..2 {
        play_fresh_jine(choice);
    }
}

fn play_fresh_jine(choice: usize) {
    use needy::notifications::Kind as Note;
    let lines = needy::master::line();
    let (mut runner, mut g) = fresh_route::fresh(choice);
    let (mut msgs, mut births, mut tag) = (vec![], vec![], None);
    assert_eq!(g.midokumushi, 0);
    for day in 3..=7 {
        if day > 3 {
            let event = match g.day_event() {
                DayEvent::Event(name) => name,
                DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                other => panic!("{other:?}"),
            };
            runner.enqueue(&event);
            fresh_route::play(&mut runner, &mut g, &event, 0);
        }
        fresh_route::morning(&mut runner, &mut g, day);
        fresh_route::command(&mut runner, &mut g, "EntameGame");
        fresh_route::advance_slots(&mut runner, &mut g, 1);
        g.windows.close_button("Jine");
        assert!(!g.windows.is_app_open("Jine"));
        let part = g.status.get(DayPart);
        assert_eq!(part, 1);
        assert!(g.status.get(Stress) < 60);
        let expected = (3..=152)
            .map(|i| format!("LineWeekDay{i:03}"))
            .find(|id| !g.events_history.contains(id))
            .unwrap();
        let event = g.afternoon_dialog(&mut |_| 0).unwrap();
        assert_eq!(event, expected);
        assert!(g.notifications.is_empty());
        runner.enqueue(&event);
        assert_eq!(runner.start_next(&mut g).unwrap().event, event);
        while !runner.current.as_ref().unwrap().finished() {
            let dialogue = runner.current.as_ref().unwrap().dialogue.as_ref().unwrap();
            let Some(needy::dialogue::Step::Say(line)) = dialogue.current() else {
                panic!("{event}")
            };
            assert!(line.speaker.to_lowercase().contains("ame"));
            assert_eq!(line.id, event);
            let token = jine_token(&lines, &line.id, &line.text);
            let now = msgs.len() as f64;
            jine::push_jine_msg_at(&mut g, &mut msgs, &mut births, &mut tag, part, true, token, now);
            assert!(runner.advance());
        }
        assert_eq!(runner.finish(&mut g), Some(event.clone()));
        assert!(!g.notifications.is_empty(), "{event}");
        assert!(g
            .notifications
            .list()
            .iter()
            .all(|n| n.kind == Note::App("Jine".into()) && !n.text.is_empty()));
        assert_eq!(g.midokumushi, day - 3);
        assert_eq!(g.action_block("InternetYoutube"), None);
        let body = g.begin_staged_action("InternetYoutube", false, false).unwrap();
        assert!(g.notifications.is_empty());
        let rewards = g.finish_rest_body(body).unwrap();
        assert!(g.apply_staged_rewards(rewards));
        let (stress, love) = (g.status.get(Stress), g.status.get(Love));
        assert_eq!(g.finish_unread_penalty(), day < 7);
        assert_eq!(g.status.get(Stress), stress + 4);
        assert_eq!(g.status.get(Love), (love - 5).max(0));
        assert_eq!(g.midokumushi, day - 2);
        assert!(g.windows.is_app_open("Result"));
        if day == 7 {
            break;
        }
        assert_eq!(g.shoot_all_tweets()[0].0, format!("Tweet_Midokumushi{:03}", day - 2));
        g.prepare_hinted_chip("InternetYoutube");
        for event in g.get_hinted_chip("InternetYoutube") {
            runner.enqueue(&event);
            fresh_route::play(&mut runner, &mut g, &event, 0);
        }
        g.finish_action_turn();
        fresh_route::advance_slots(&mut runner, &mut g, 1);
        for event in g.enter_night(&mut |_| 0) {
            runner.enqueue(&event);
            fresh_route::play(&mut runner, &mut g, &event, 0);
        }
        fresh_route::command(&mut runner, &mut g, "SleepToTomorrow");
        fresh_route::advance_slots(&mut runner, &mut g, 1);
        fresh_route::finish_night(&mut runner, &mut g, day, &["DayPassing"]);
    }
    assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jine"));
    assert!(g.notifications.clear_event_queue);
    assert!(!g.awaiting_notification());
    finish_jine_result(g, runner, choice == 1);
}

#[test]
fn prepared_jine_early_result_to_gallery() {
    jine_result_to_gallery(true);
}

#[test]
fn prepared_jine_pending_result_to_gallery() {
    jine_result_to_gallery(false);
}

fn jine_result_to_gallery(early: bool) {
    use needy::notifications::Kind as Note;
    let mut g = Game::new();
    g.status.set(DayIndex, 4);
    g.midokumushi = 3;
    for count in 4..=5 {
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "unread");
        g.notifications = notes;
        assert!(g.execute_action("Zatudan_1").is_some());
        assert_eq!(g.midokumushi, count);
        assert!(g.windows.is_app_open("Result"));
        if count == 4 {
            assert_eq!(g.shoot_all_tweets()[0].0, "Tweet_Midokumushi004");
            assert!(g.execute_action("Zatudan_1").is_none());
            let mut notes = std::mem::take(&mut g.notifications);
            let note = notes
                .list()
                .iter()
                .find(|n| matches!(n.kind, Note::TimePassing(_)))
                .unwrap();
            let Note::TimePassing(pass) = note.kind else {
                unreachable!()
            };
            let click = notes.click(note.id, &mut g).unwrap();
            assert_eq!(click.events, [format!("TimePassing{pass}")]);
            g.notifications = notes;
            g.run_time_passing_event(pass);
            assert!(g.commands_enabled && !g.moved);
        }
    }
    finish_jine_result(g, Runner::new(), early);
}

fn finish_jine_result(mut g: Game, mut runner: Runner, early: bool) {
    use needy::actionfx::Fx;
    let mut finale = JineFinale::default();
    let mut fx = vec![];
    finale.tick(0, &mut g, &mut runner, &mut fx);
    finale.tick(2199, &mut g, &mut runner, &mut fx);
    assert!(fx.is_empty());
    if early {
        assert_eq!(g.shoot_all_tweets()[0].0, "Tweet_Midokumushi005");
    }
    finale.tick(2200, &mut g, &mut runner, &mut fx);
    let departure = if early {
        6600
    } else {
        assert!(matches!(fx.pop(), Some((2200, Fx::ShootTweets))));
        finale.tick(2300, &mut g, &mut runner, &mut fx);
        assert_eq!(g.shoot_all_tweets()[0].0, "Tweet_Midokumushi005");
        finale.tick(2400, &mut g, &mut runner, &mut fx);
        6800
    };
    finale.tick(departure - 1, &mut g, &mut runner, &mut fx);
    assert!(fx.is_empty());
    finale.tick(departure, &mut g, &mut runner, &mut fx);
    assert!(matches!(fx.pop(), Some((at, Fx::Anim(_))) if at == departure));
    finale.tick(departure + 2199, &mut g, &mut runner, &mut fx);
    assert!(g.achievements.is_empty());
    finale.tick(departure + 2200, &mut g, &mut runner, &mut fx);
    check_gallery(&mut g, &mut Settings::default(), "Ending_Jine".into(), "Ending_Jine");
    finale.tick(departure + 2300, &mut g, &mut runner, &mut fx);
    assert!(!g.windows.is_app_open("EndingDialog"));
    assert!(fx.is_empty());
}

#[derive(Default)]
struct Dispatch {
    runner: Runner,
    queue: Vec<String>,
}

impl Dispatch {
    fn push(&mut self, event: &str) {
        enq(&mut self.runner, &mut self.queue, event);
    }

    fn script(&mut self, g: &mut Game, expected: &str) -> Vec<Cue> {
        assert_eq!(self.queue, [expected]);
        let id = self.queue.remove(0);
        self.runner.apply_meta_flags(g, &id);
        self.drain(g, Playback::start(&id).unwrap())
    }

    fn drain(&mut self, g: &mut Game, mut pb: Playback) -> Vec<Cue> {
        let mut cues = vec![];
        while !pb.finished() {
            assert!(cues.len() < 500, "{}", pb.class());
            cues.push(pb.next(g, &mut |_| 0).unwrap());
            for event in pb.take_events() {
                self.push(&event);
            }
        }
        cues
    }

    fn day(&mut self, g: &mut Game) {
        let DayEvent::Event(id) = g.day_event() else { panic!() };
        self.push(&id);
    }

    fn cast(&mut self, g: &mut Game, expected: &str) {
        let dark = live::dark_cast_active(g.flags.now_ending_name.as_deref(), &g.windows);
        assert!(dark || g.windows.is_app_open("Broadcast"));
        let all = live::scenarios();
        let ctx = live::StreamCtx {
            day: g.status.get(DayIndex),
            loop_count: 1,
            now_ending: g.flags.now_ending_name.as_deref(),
            is_gedatsu: g.is_gedatsu,
            is_horror: g.flags.is_horror,
            alpha: g.flags.alpha.as_deref().unwrap_or_default(),
            level: g.flags.alpha_level,
        };
        let name = live::choose_scenario(&ctx, &all).unwrap();
        assert_eq!(name, expected);
        let ten = needy::master::ten_comment();
        let comments = needy::master::kuso_comment();
        let mobs = needy::master::mob_comment();
        let mut cast =
            live::Session::new_lang(&name, &all, &ten, ctx.alpha, ctx.level, needy::stream::Lang::Ru).unwrap();
        live::bind_cast_ending(g, &mut cast);
        assert!(!cast.finished());
        for _ in 0..2000 {
            if cast.finished() {
                break;
            }
            cast.play_one(g.status.get(Follower), &ten, &comments, &mobs, &mut |_| 0)
                .unwrap();
        }
        assert!(cast.finished());
        assert!(!g.windows.is_app_open("EndingDialog"));
        if dark {
            live::finish_dark_cast(g);
        } else if name == "Ending_kyouso_haishin" {
            let CastExit::Picture(file) = finish_broadcast(g, Some(&name)) else {
                panic!("{name}")
            };
            assert_eq!(file, "kyouso_ending");
            assert_eq!(cast_tail_ms(&name), 4400);
            assert!(kyouso_picture_done(26400, false));
            finish_cast_dialog(g, "Ending_Kyouso");
        } else if name == "Ending_DarkAngel_haishin" {
            assert!(matches!(finish_broadcast(g, Some(&name)), CastExit::Finished));
        } else if name == "Ending_Sucide_haishin" {
            assert!(matches!(finish_broadcast(g, Some(&name)), CastExit::Finished));
            assert_eq!(cast_tail_ms(&name), 2200);
        } else {
            assert!(matches!(finish_broadcast(g, Some(&name)), CastExit::Continue));
            self.push(live::scenario_next(&name).unwrap());
        }
    }
}

#[test]
fn yami_command_to_gallery() {
    let mut g = Game::new();
    g.status.set(DayIndex, 12);
    finish_yami_route(g, Runner::new());
}

fn finish_yami_route(mut g: Game, runner: Runner) {
    let mut d = Dispatch { runner, queue: vec![] };
    for event in g.start_haishin("Yamihaishin", 5).unwrap() {
        d.push(&event);
    }
    let cues = d.script(&mut g, "Ending_Yami");
    assert_eq!(cues.iter().filter(|c| matches!(c, Cue::Tweet { .. })).count(), 6);
    g.stream_started();
    d.cast(&mut g, "Netatip_Yamihaishin_Level5");
    let cues = d.script(&mut g, "Ending_Yami_AfterHaishin");
    assert!(cues.contains(&Cue::YearsPass { back: false }));
    let forum = g.windows.get("Keijiban").unwrap();
    assert!(!forum.closeable);
    assert_eq!((forum.w, forum.h), (1440.0, 1030.0));
    check_gallery(&mut g, &mut Settings::default(), "Ending_Yami".into(), "Ending_Yami");
}

#[test]
fn ginga_train_to_gallery() {
    let mut g = Game::new();
    g.status.set(DayIndex, 20);
    g.status.is_today_gangimari = true;
    g.neta.used_alpha.insert(("Kaidan", 5));
    assert!(needy::goout::ginga_visible(
        g.status.is_today_gangimari,
        g.neta.used_alpha.contains(&("Kaidan", 5))
    ));
    assert!(g.execute_event_command("OdekakeGinga"));
    finish_ginga(g, Runner::new());
}

fn finish_ginga(mut g: Game, runner: Runner) {
    use needy::actionfx::Fx;
    let command = g.day_action_history.last().unwrap().clone();
    begin_ginga(&mut g, &command);
    assert!(g.flags.now_ending && !g.shortcuts_enabled);
    assert_eq!(g.flags.now_ending_name.as_deref(), Some("Ginga"));
    let mut train = false;
    for (_, fx) in needy::actionfx::effects("OdekakeGinga", &g.status, false, &mut |_| 0) {
        match fx {
            Fx::Window(app) => {
                g.windows.new_window(&app, false);
                train |= app == "Train_Ginga";
                if app == "LiveDark" {
                    assert!(train);
                }
            }
            Fx::Close(app) => g.windows.close_app(&app),
            _ => {}
        }
    }
    assert!(train && g.windows.is_app_open("LiveDark"));
    Dispatch { runner, queue: vec![] }.cast(&mut g, "Ending_Ginga_haishin");
    assert!(!g.windows.is_app_open("LiveDark"));
    check_gallery(&mut g, &mut Settings::default(), "Ending_Ginga".into(), "Ending_Ginga");
}

#[test]
fn horror_prepared_mornings_and_day29_to_gallery() {
    let mut g = Game::new();
    g.flags.is_hakkyo = true;
    g.flags.is_wrist_cut = true;
    g.status.set(Stress, 90);
    let mut d = Dispatch::default();
    for day in 25..=29 {
        g.status.set(DayIndex, day);
        g.status.set(DayPart, 0);
        d.day(&mut g);
        let event = &d.runner.start_next(&mut g).unwrap().event;
        assert_eq!(event, &format!("Scenario_horror_day{}_day", day - 24));
        if day < 29 {
            d.runner.clear();
        }
    }
    finish_horror_route(g, d);
}

fn finish_horror_route(mut g: Game, mut d: Dispatch) {
    let r = &mut d.runner;
    while let Some(needy::dialogue::Step::Say(line)) = r
        .current
        .as_ref()
        .unwrap()
        .dialogue
        .as_ref()
        .unwrap()
        .current()
        .cloned()
    {
        if line.id == "Ending_KowaiInternet_Day5_LINE026" {
            assert!(r.horror_finale(&mut g));
        } else if line.id != "Ending_KowaiInternet_Day5_LINE023_pi" {
            r.fire_line_branch(&mut g, &line.id);
        }
        r.advance();
    }
    for (_, fx) in r.take_branch_fx() {
        if let needy::actionfx::Fx::BranchState(op) = fx {
            r.apply_scheduled_state(&mut g, &op);
        }
    }
    r.finish(&mut g).unwrap();
    assert_eq!(r.start_next(&mut g).unwrap().event, "Action_HaishinDark");
    assert!(!g.windows.get("LiveDark").unwrap().closeable);
    d.cast(&mut g, "haishin_horror_day5");
    check_gallery(
        &mut g,
        &mut Settings::default(),
        "Ending_KowaiInternet".into(),
        "Ending_KowaiInternet",
    );
}

fn direct(g: &mut Game, expected: &str, award: &str) {
    let name = g.flags.now_ending_name.as_deref().unwrap();
    assert!(ending_is_direct(name));
    assert!(!g.windows.is_app_open("EndingDialog"));
    assert!(g.achievements.iter().any(|a| a == award));
    let mut settings = Settings::default();
    let id = ending_full_id(name);
    assert_eq!(id, expected);
    register_route(&mut settings, |settings| {
        assert_eq!(record_ending(g, settings, id.clone()), id)
    });
    assert!(
        needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang())
            .iter()
            .any(|entry| entry.id == id && entry.achieved)
    );
    assert!(!can_start_event(g, false, true));
    assert!(can_start_event(g, false, false));
}

#[test]
fn jisatu_third_reply_to_gallery() {
    let g = Game::new();
    let mut r = Runner::new();
    r.enqueue("Event_Jisatumisui");
    finish_jisatu_route(g, r);
}

fn finish_jisatu_route(mut g: Game, mut r: Runner) {
    assert_eq!(r.start_next(&mut g).unwrap().event, "Event_Jisatumisui");
    let mut replies = Vec::new();
    let mut chosen = false;
    for _ in 0..50 {
        let a = r.current.as_ref().unwrap();
        if a.finished() {
            break;
        }
        if matches!(
            a.dialogue.as_ref().unwrap().current(),
            Some(needy::dialogue::Step::Choice(_))
        ) {
            assert_eq!(r.choose(&mut g, 2).unwrap().id, "Event_Jisatumisui002_Option003");
            chosen = true;
        } else {
            if chosen {
                if let Some(needy::dialogue::Step::Say(line)) = a.dialogue.as_ref().unwrap().current() {
                    replies.push(line.id.clone());
                }
            }
            assert!(r.advance());
        }
    }
    assert_eq!(
        replies,
        ["Event_Jisatumisui006", "Event_Jisatumisui007", "Event_Jisatumisui008"]
    );
    assert!(r.current.as_ref().unwrap().finished());
    assert!(g.achievements.is_empty());
    r.finish(&mut g).unwrap();
    assert_eq!(r.take_last_ending().as_deref(), Some("Jisatu"));
    direct(&mut g, "Ending_Jisatu", "Ending_Jisatuhoujo");
    r.enqueue("Event_Rentan_Comeback");
    r.start_next(&mut g).unwrap();
    for _ in 0..30 {
        if r.current.as_ref().unwrap().finished() {
            break;
        }
        assert!(r.advance());
    }
    assert!(r.current.as_ref().unwrap().finished());
    r.finish(&mut g).unwrap();
    assert!(!g.flags.now_ending);
    assert!(r.take_last_ending().is_none());
}

#[test]
fn meta_fifth_psyche_to_gallery() {
    let mut g = Game::new();
    let mut d = Dispatch::default();
    for day in 2..=6 {
        g.status.set(DayIndex, day);
        assert!(g.execute_event_command("OkusuriPsyche"));
        for event in g.enter_night(&mut |_| 0) {
            d.push(&event);
        }
        if day < 6 {
            assert!(d.queue.is_empty());
            d.runner.clear();
            g = needy::save::SaveData::capture(&g).restore().unwrap();
        }
    }
    finish_meta_route(g, d);
}

fn finish_meta_route(mut g: Game, mut d: Dispatch) {
    let cues = d.script(&mut g, "Ending_Meta");
    assert_eq!(cues.last(), Some(&Cue::Call("startCast".into())));
    assert!(g.windows.is_app_open("Bank") && g.achievements.is_empty());
    g.windows.close_app("Bank");
    let mut m = needy::ending_script::MetaScene::new();
    assert!(!finish_meta(&mut g, &m));
    let mut clicks = 0;
    for _ in 0..100_000 {
        m.tick(0.05);
        if m.waiting_click {
            assert!(m.click(1));
            clicks += 1;
        }
        if m.finished {
            break;
        }
    }
    assert!(m.finished && m.ending && m.hand);
    assert_eq!(clicks, 3);
    assert!(finish_meta(&mut g, &m));
    direct(&mut g, "Ending_Meta", "Ending_Meta");
}

#[test]
fn needy_questions_to_gallery() {
    use needy::needy_end::{odekake_label, NeedyEnding, Outcome, Prompt};
    for route in ["alive", "wrong", "focus", "short"] {
        let mut g = Game::new();
        let mut d = Dispatch::default();
        for (stat, value) in [
            (DayIndex, 29),
            (Follower, 100000),
            (Love, 70),
            (Yami, 70),
            (MadeLoveCounter, 4),
        ] {
            g.status.set(stat, value);
        }
        g.trauma = Some(3);
        g.first_date = Some("OdekakeShibuya".into());
        g.day_passing();
        assert!(matches!(g.day_event(), DayEvent::ChooseEnding));
        let (ending, before) = g.choose_ending_queue();
        for event in before {
            d.push(&event);
        }
        d.push(needy::endings::class_id(ending));
        assert_eq!(d.runner.start_next(&mut g).unwrap().event, "EndingSeparator");
        while !d.runner.current.as_ref().unwrap().finished() {
            assert!(d.runner.advance());
        }
        d.runner.finish(&mut g).unwrap();
        assert_eq!(d.queue.remove(0), "Ending_Needy");
        let (mut e, _) = NeedyEnding::start(&mut g);
        click_note(&mut g, needy::notifications::Kind::Maturo);
        e.on_day_part(&g).unwrap();
        let Some(Prompt::Options(places)) = e.choose(&g, 1, &mut |_| 0).unwrap().prompt else {
            panic!()
        };
        let place = odekake_label("OdekakeShibuya", needy::settings::current_lang());
        let idx = places.iter().position(|p| (*p == place) != (route == "wrong")).unwrap();
        let answer = e.choose(&g, idx, &mut |_| 0).unwrap();
        let result = if route == "wrong" {
            answer
        } else {
            e.choose(&g, 3, &mut |_| 0).unwrap();
            assert_eq!(e.choose(&g, 2, &mut |_| 0).unwrap().prompt, Some(Prompt::Text));
            match route {
                "focus" => e.focus_returned(true).unwrap(),
                "short" => e.text(&g, "Ame").unwrap(),
                _ => e.text(&g, &format!("Ame {}", "x".repeat(100))).unwrap(),
            }
        };
        let alive = result.outcome.unwrap() == Outcome::Alive;
        assert_eq!(alive, route == "alive");
        d.drain(&mut g, Playback::needy_finale(alive));
        if alive {
            check_gallery(&mut g, &mut Settings::default(), "Ending_Needy".into(), "Ending_Needy");
        } else {
            direct(&mut g, "Ending_Needy", "Ending_Needy");
        }
    }
}

#[test]
fn ideon_milestone_and_broadcast_to_gallery() {
    if let Some(path) = std::env::var_os("NEEDY_TEST_IDEON_RELOAD") {
        let restored = Settings::load(std::path::Path::new(&path)).unwrap();
        assert_eq!(restored.mita_end, ["Ending_Ideon"]);
        let gallery = needy::boot::ending_gallery(&restored, &needy::master::ending(), restored.lang());
        let unlocked: Vec<_> = gallery.iter().filter(|e| e.achieved).map(|e| e.id.as_str()).collect();
        assert_eq!(unlocked, ["Ending_Ideon"]);
        let pictures = scene::picture_list();
        assert_eq!(restored.image_history.len(), 6);
        for image in ["wikipedia", "seinarukana", "news", "futaba2", "futaba", "insta"] {
            assert!(restored.has_image(image));
            assert!(pictures.iter().any(|(_, file)| *file == image));
        }
        return;
    }
    let mut g = Game::new();
    g.status.set(DayIndex, 12);
    g.status.set(Follower, 9_999_999);
    g.flags.is_150mil = true;
    g.flags.is_300mil = true;
    g.flags.is_500mil = true;
    let mut d = Dispatch::default();
    for event in needy::scenario::fetch_scenario_event(&mut g.flags, &g.status, &g.neta, &mut |_| 0).1 {
        d.push(&event);
    }
    finish_ideon(g, d);
}

fn finish_ideon(mut g: Game, mut d: Dispatch) {
    let intro = d.script(&mut g, "Ending_Ideon");
    assert!(intro.contains(&Cue::Call("PopWindows".into())));
    assert!(!needs_fallback_dialog(g.flags.now_ending_name.as_deref().unwrap()));
    assert!(!g.windows.is_app_open("EndingDialog"));
    g.windows.close_button("Ideon_taiki");
    assert!(g.windows.is_app_open("Ideon_taiki"));
    assert!(!g.shortcuts_enabled);
    let mut settings = Settings::default();
    assert!(submit_ending(&mut g, &mut settings).is_none());
    reveal_ideon_images(&mut settings);
    assert_eq!(settings.image_history.len(), 6);
    for app in [
        "Ideon_taiki",
        "KeijibanMini",
        "Ideon_hutaba",
        "Ideon_nico",
        "Ideon_news",
        "Ideon_Insta",
        "Ideon_wiki",
    ] {
        assert!(g.windows.list().iter().any(|w| w.app == app && w.x < 1500.0));
    }
    g.windows.close_app("Ideon_taiki");
    assert!(!g.windows.is_app_open("Ideon_taiki"));
    d.push("HaishinStart_Ideon");
    assert_eq!(d.runner.start_next(&mut g).unwrap().event, "HaishinStart_Ideon");
    d.runner.finish(&mut g).unwrap();
    assert!(g.windows.is_app_open("Broadcast"));
    assert!(!g.windows.is_app_open("Webcam"));
    d.cast(&mut g, "Ending_Ideon_haishin");
    assert!(!g.windows.is_app_open("Broadcast"));
    assert_eq!(d.queue, ["Ending_Ideon_afterHaishin"]);
    let id = d.queue.remove(0);
    d.runner.apply_meta_flags(&mut g, &id);
    let mut pb = Playback::start(&id).unwrap();
    for cue in [Cue::CloseAll, Cue::Shader("None".into()), Cue::Wait(4000)] {
        assert_eq!(pb.next(&mut g, &mut |_| 0), Some(cue));
        assert!(g.windows.list().is_empty());
    }
    for cue in [Cue::Window("Ideon_webcam".into()), Cue::Wait(4000), Cue::Wait(4000)] {
        assert_eq!(pb.next(&mut g, &mut |_| 0), Some(cue));
        assert!(g.windows.is_app_active("Ideon_webcam"));
        assert!(!g.achievements.iter().any(|a| a == "Ending_Ideon"));
        assert!(submit_ending(&mut g, &mut settings).is_none());
    }
    assert_eq!(
        pb.next(&mut g, &mut |_| 0),
        Some(Cue::Achievement("Ending_Ideon".into()))
    );
    assert!(submit_ending(&mut g, &mut settings).is_none());
    assert_eq!(d.drain(&mut g, pb), [Cue::Osimai, Cue::End]);
    assert!(g.windows.is_app_active("EndingDialog"));
    assert!(g.windows.is_app_open("Ideon_webcam"));
    assert!(settings.mita_end.is_empty());
    check_gallery(&mut g, &mut settings, "Ending_Ideon".into(), "Ending_Ideon");
    let path = std::env::temp_dir().join(format!(
        "ideon-{}-{}-{:?}.json",
        std::process::id(),
        g.status.get(DayIndex),
        std::thread::current().id()
    ));
    settings.save(&path).unwrap();
    let restart = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "health_routes::special::ideon_milestone_and_broadcast_to_gallery",
        ])
        .env("NEEDY_TEST_IDEON_RELOAD", &path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(restart.status.success(), "{restart:?}");
    assert!(
        String::from_utf8_lossy(&restart.stdout).contains("1 passed"),
        "{restart:?}"
    );
}

#[test]
fn completed_data0_to_secret_file() {
    let mut settings = Settings::default();
    for id in needy::boot::ENDING_TYPES {
        if !matches!(id, "Ending_Completed" | "Ending_NetShut") {
            settings.add_mita_end(id);
        }
    }
    completed_route(settings);
}

fn completed_route(mut settings: Settings) {
    let path = std::env::temp_dir().join(format!(
        "completed-route-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir(&path).unwrap();
    assert!(needy::boot::start(&settings, &path).1.data0_visible);
    let mut g = completed_game();
    let mut d = Dispatch::default();
    d.push("Ending_Completed");
    d.script(&mut g, "Ending_Completed");
    for day in 2..=22 {
        assert_eq!(d.runner.queued(), ["DayPassing"], "day {day}");
        d.runner.start_next(&mut g).unwrap();
        d.runner.finish(&mut g).unwrap();
        assert_eq!(g.status.get(DayIndex), day);
        d.push(&completed_day_event(&mut g, day - 1, day, false).unwrap());
        assert!(completed_day_event(&mut g, day, day, false).is_none());
        d.script(&mut g, &format!("Ending_Completed_Day{day}"));
    }
    assert_eq!(g.status.get(DayIndex), 30);
    assert!(d.runner.queued().is_empty());
    d.push(&completed_day_event(&mut g, 22, 30, false).unwrap());
    d.script(&mut g, "Ending_Completed_Day30");
    assert!(g.achievements.iter().any(|a| a == "Ending_Completed"));
    let slots = needy::boot::Slots::new(&path);
    slots.save_day(&g, 0, 30).unwrap();
    assert!(!settings.adieu);
    settings.adieu = true;
    let file = path.join("settings.json");
    settings.save(&file).unwrap();
    drop(settings);
    let settings = Settings::load(&file).unwrap();
    assert!(settings.all_endings_seen());
    let Some(needy::boot::Action::Resume { slot: 0, file }) = needy::boot::start(&settings, &path).1.auto_resume else {
        panic!()
    };
    let mut g = slots.load_file(&file).unwrap();
    assert_eq!(g.status.get(DayIndex), 30);
    assert!(completed_day_event(&mut g, -1, 30, true).is_none());
    std::fs::remove_dir_all(&path).unwrap();
    d.script(&mut g, "Ending_Completed_Day30_afterOut");
    assert!(!g.windows.is_app_open("EndingDialog"));
    let hits = scene::shortcuts(&scene::main_scene());
    let secret = hits.iter().find(|h| h.name == "himitu").unwrap();
    assert!(scene::shortcut_openable(&secret.app, g.flags.ending_completed));
    g.windows.new_window(&secret.app, true);
    assert!(g.windows.is_app_active("TextEditor"));
    assert!(
        !needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang())
            .iter()
            .any(|e| e.id == "Ending_Completed")
    );
}
