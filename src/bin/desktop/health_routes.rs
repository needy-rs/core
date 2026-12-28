use super::*;
use needy::ending_script::{Cue, Playback};
use StatusType::*;

#[path = "health_routes/special.rs"]
mod special;

fn click_note(g: &mut Game, kind: needy::notifications::Kind) {
    let mut notes = std::mem::take(&mut g.notifications);
    let id = notes.list().iter().find(|n| n.kind == kind).unwrap().id;
    notes.click(id, g);
    g.notifications = notes;
}

#[test]
fn happy_day30_through_reload() {
    use needy::notifications::Kind as Note;
    use needy::settings::Settings;
    use std::time::{Duration, Instant};
    let path = std::env::temp_dir().join(format!("happy-settings-{}.json", std::process::id()));
    let mut settings = Settings::default();
    let mut probe = HappyProbe::default();
    for (visit, response) in [None, Some(true), Some(false), None, Some(true)]
        .into_iter()
        .enumerate()
    {
        let mut g = Game::new();
        let mut runner = Runner::new();
        let mut queue = vec![];
        for (stat, value) in [(DayIndex, 29), (Follower, 1_000_000), (Love, 80), (Yami, 10)] {
            g.status.set(stat, value);
        }
        g.day_passing();
        assert_eq!(g.status.get(DayIndex), 30);
        assert!(matches!(g.day_event(), needy::events::DayEvent::ChooseEnding));
        let (ending, before) = g.choose_ending_queue();
        for name in before {
            enq(&mut runner, &mut queue, &name);
        }
        enq(&mut runner, &mut queue, needy::endings::class_id(ending));
        assert_eq!(runner.start_next(&mut g).unwrap().event, "EndingSeparator");
        for _ in 0..5 {
            if runner.current.as_ref().unwrap().finished() {
                break;
            }
            runner.advance();
        }
        assert!(runner.current.as_ref().unwrap().finished());
        runner.finish(&mut g);
        assert_eq!(queue, ["Ending_Happy"]);
        let mut pb = Playback::start_with(
            &queue.remove(0),
            needy::ending_script::PlayCtx {
                happy_seen: settings.has_seen("Ending_Happy"),
                internet_ok: false,
            },
        )
        .unwrap();
        let now = Instant::now();
        let mut lines = 0;
        loop {
            assert_eq!(probe.poll(pb.needs_happy_probe(&g), now, |_| panic!()), Some(true));
            match pb.next(&mut g, &mut |_| 0).unwrap() {
                Cue::WaitNight => break,
                Cue::Jine(_) => lines += 1,
                _ => {}
            }
        }
        assert_eq!(lines, 6);
        click_note(&mut g, Note::Maturo);
        assert_eq!(g.status.get(DayPart), 3);
        assert_eq!(pb.needs_happy_probe(&g), visit != 0);
        if visit != 0 {
            let mut sender = None;
            assert_eq!(probe.poll(true, now, |tx| sender = Some(tx)), None);
            assert!(queue.is_empty() && runner.queued().is_empty());
            assert_eq!(probe.poll(true, now + Duration::from_millis(3999), |_| panic!()), None);
            let deadline = now + Duration::from_secs(4);
            if let Some(ok) = response {
                let at = if visit == 4 {
                    deadline
                } else {
                    deadline - Duration::from_micros(1)
                };
                sender.as_ref().unwrap().send((at, ok)).unwrap();
            }
            let online = probe.poll(true, deadline, |_| panic!()).unwrap();
            assert_eq!(online, visit == 1);
            assert_eq!(probe.poll(true, deadline, |_| panic!()), Some(online));
            pb.set_online(online);
        }
        play(&mut g, &mut runner, &mut queue, pb);
        assert!(submit_ending(&mut g, &mut settings).is_none());
        let id = if visit < 2 {
            ending_cast(&mut g, &mut runner, &mut queue, true);
            let after = Playback::start(&queue.remove(0)).unwrap();
            let cues = play(&mut g, &mut runner, &mut queue, after);
            assert!(cues
                .iter()
                .any(|c| matches!(c, Cue::Tweet { id, .. } if id == "Ending_Happy_Tweet001")));
            assert!(cues.contains(&Cue::Jine("Ending_Happy_JINE001".into())));
            assert!(!g.windows.is_app_open("Broadcast"));
            assert!(g.windows.get("Poketter").unwrap().w >= 1436.0);
            click_note(&mut g, Note::Uraura);
            assert!(!g.windows.get("Uratter").unwrap().closeable);
            let mut view = needy::uraura::View::open(0.0);
            view.click_account(1.0);
            assert_eq!(view.frame(12.0).tweet, [1.0; 5]);
            view.click_follow(12.0);
            assert!(!view.blocked_visible(14.199));
            assert!(view.blocked_visible(14.2));
            assert!(!finish_uratter(&mut g, &view, 16.399));
            assert!(submit_ending(&mut g, &mut settings).is_none());
            assert!(finish_uratter(&mut g, &view, 16.4));
            "Ending_Happy"
        } else {
            assert_eq!(queue, ["Ending_NetShut"]);
            let offline = Playback::start(&queue.remove(0)).unwrap();
            let cues = play(&mut g, &mut runner, &mut queue, offline);
            assert!(cues.contains(&Cue::Wait(120000)));
            let w = g.windows.get("App_Ending_Netshut").unwrap();
            assert!(!w.closeable && !w.movable);
            "Ending_NetShut"
        };
        assert!(runner.queued().is_empty() && queue.is_empty());
        assert!(g.achievements.iter().any(|a| a == id));
        assert_eq!(submit_ending(&mut g, &mut settings).as_deref(), Some(id));
        assert!(submit_ending(&mut g, &mut settings).is_none());
        settings.save(&path).unwrap();
        settings = Settings::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(settings.mita_end.len(), visit + 1);
        assert_eq!(settings.mita_end.last().unwrap(), id);
        assert_eq!(settings.distinct_seen_without_netshut(), 1);
        let (_, blocks) = scene::ending_screen_items(&scene::prefabs(), id, &settings.mita_end);
        assert!(blocks.iter().any(|b| b.id == "Ending_Happy"));
        assert!(!blocks.iter().any(|b| b.id == "Ending_NetShut"));
    }
}

fn play(g: &mut Game, runner: &mut Runner, queue: &mut Vec<String>, mut playback: Playback) -> Vec<Cue> {
    let mut cues = vec![];
    while !playback.finished() && !g.windows.is_app_open("EndingDialog") {
        assert!(cues.len() < 64);
        cues.push(playback.next(g, &mut |_| 0).unwrap());
        for event in playback.take_events() {
            enq(runner, queue, &event);
        }
    }
    assert!(!g.shortcuts_enabled);
    cues
}

fn ending_cast(g: &mut Game, runner: &mut Runner, queue: &mut Vec<String>, happy: bool) {
    assert_eq!(runner.queued(), ["Action_HaishinStart"]);
    assert!(can_start_event(g, false, false));
    assert!(runner.start_ending_bank(g));
    assert!(g.windows.is_app_open("Bank"));
    g.windows.close_app("Bank");
    open_broadcast(g);
    g.stream_started();
    let all = live::scenarios();
    let ten = needy::master::ten_comment();
    let comments = needy::master::kuso_comment();
    let mobs = needy::master::mob_comment();
    let ctx = live::StreamCtx {
        day: g.status.get(StatusType::DayIndex),
        loop_count: 1,
        now_ending: g.flags.now_ending_name.as_deref(),
        is_gedatsu: g.is_gedatsu,
        is_horror: false,
        alpha: g.flags.alpha.as_deref().unwrap_or_default(),
        level: g.flags.alpha_level,
    };
    let name = live::choose_scenario(&ctx, &all).unwrap();
    assert_eq!(
        name,
        if happy {
            "Haishin_Happyend"
        } else {
            "Ending_Ntr_Haishin"
        }
    );
    if !happy {
        assert!(live::scenario_uncontrollable(&name));
    }
    assert_eq!(
        live::scenario_bgm(&name),
        Some(if happy { "BGM_event_happy" } else { "BGM_ending_kenjo" })
    );
    assert_eq!(live::scenario_bgm_looped(&name), happy);
    let mut cast = live::Session::new_lang(&name, &all, &ten, ctx.alpha, ctx.level, needy::stream::Lang::Ru).unwrap();
    live::bind_cast_ending(g, &mut cast);
    assert_eq!(cast.ending.as_deref(), Some(if happy { "Happy" } else { "Ntr" }));
    if !happy {
        assert_eq!(cast.remaining(), 36);
    }
    let mut subtitles = 0;
    for _ in 0..1000 {
        if cast.finished() {
            break;
        }
        let step = cast
            .play_one(g.status.get(Follower), &ten, &comments, &mobs, &mut |_| 0)
            .unwrap();
        subtitles += step
            .outs
            .iter()
            .filter(|out| matches!(out, live::Out::Jimaku { .. }))
            .count();
    }
    if happy {
        assert_eq!(subtitles, 10);
    } else {
        assert_eq!(subtitles, 6);
        assert!(cast.comments.len() >= 29);
    }
    assert!(cast.finished());
    assert!(matches!(finish_broadcast(g, Some(&name)), CastExit::Continue));
    assert!(!g.windows.is_app_open("EndingDialog"));
    enq(runner, queue, live::scenario_next(&name).unwrap());
    assert_eq!(
        queue.as_slice(),
        [if happy {
            "Ending_Happy_AfterHaishin"
        } else {
            "Ending_Ntr_AfterHaishin"
        }]
    );
}

fn through_gallery(g: &mut Game, events: Vec<String>, name: &str, award: &str) -> Vec<Cue> {
    let mut runner = Runner::new();
    let mut queue = vec![];
    let mut settings = needy::settings::Settings::default();
    for event in events {
        enq(&mut runner, &mut queue, &event);
    }
    let id = format!("Ending_{name}");
    assert_eq!(queue, [id.clone()]);
    assert!(runner.queued().is_empty());
    let pb = Playback::start(&queue.remove(0)).unwrap();
    let mut cues = play(g, &mut runner, &mut queue, pb);
    assert_eq!(g.flags.now_ending_name.as_deref(), Some(name));
    if name == "Ntr" {
        assert!(submit_ending(g, &mut settings).is_none());
        ending_cast(g, &mut runner, &mut queue, false);
        let pb = Playback::start(&queue.remove(0)).unwrap();
        cues.extend(play(g, &mut runner, &mut queue, pb));
    } else if name == "Lust" {
        assert!(!g.windows.get("AsobuLust").unwrap().closeable);
        for count in 7..=9 {
            assert_eq!(g.status.get(MadeLoveCounter), count);
            assert!(g.achievements.is_empty());
            assert!(submit_ending(g, &mut settings).is_none());
            let pb = Playback::lust_step(g).unwrap();
            cues.extend(play(g, &mut runner, &mut queue, pb));
        }
        assert!(Playback::lust_step(g).is_none());
    }
    assert!(queue.is_empty() && runner.queued().is_empty());
    if matches!(name, "Healthy" | "Ntr" | "Stressful") {
        assert!(!g.windows.get("Poketter").unwrap().closeable);
    }
    check_gallery(g, &mut settings, id, award);
    cues
}

thread_local! {
    static NEXT_GALLERY: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
}

fn register_route(settings: &mut needy::settings::Settings, register: impl FnOnce(&mut needy::settings::Settings)) {
    let Some(path) = NEXT_GALLERY.take() else {
        return register(settings);
    };
    let mut history = needy::settings::Settings::load(&path).unwrap();
    let before = history.mita_end.len();
    assert!(settings.mita_end.is_empty());
    for image in &settings.image_history {
        history.add_image(image);
    }
    register(&mut history);
    assert_eq!(history.mita_end.len(), before + 1);
    history.save(&path).unwrap();
    settings.mita_end = history.mita_end.split_off(before);
}

fn check_gallery(g: &mut Game, settings: &mut needy::settings::Settings, id: String, award: &str) {
    assert!(g.windows.is_app_active("EndingDialog"));
    assert!(!g.windows.get("EndingDialog").unwrap().closeable);
    assert!(g.achievements.iter().any(|a| a == award));
    assert!(!can_start_event(g, false, false));
    register_route(settings, |settings| {
        assert_eq!(submit_ending(g, settings), Some(id.clone()));
        assert!(submit_ending(g, settings).is_none());
    });
    assert_eq!(settings.mita_end, [id.clone()]);
    let (items, blocks) = scene::ending_screen_items(&scene::prefabs(), &id, &settings.mita_end);
    assert!(blocks.iter().any(|b| b.id == id));
    let title = needy::endings::title(&needy::master::ending(), &id, needy::settings::current_lang()).unwrap();
    assert!(items
        .iter()
        .any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &title)));
}

#[test]
fn sukisuki_precedes_megaten_to_gallery() {
    let mut g = Game::new();
    g.status.set(DayIndex, 24);
    g.status.set(DayPart, 2);
    g.status.set(Love, g.status.get_max(Love));
    g.status.set(Yami, g.status.get_max(Yami));
    let events = g.enter_night_with_history(16, &mut |n| if n == 20 { 6 } else { 66 });
    let cues = through_gallery(&mut g, events, "Sukisuki", "Ending_Sukisuki");
    let mut expected = vec![Cue::Jine("JINE_Ending_Sukisuki001".into())];
    let repeat = Cue::Jine("JINE_Ending_Sukisuki002".into());
    expected.extend(vec![repeat.clone(); 3]);
    expected.push(Cue::LoveOut);
    expected.extend(vec![repeat; 6]);
    expected.extend([Cue::Achievement("Ending_Sukisuki".into()), Cue::Osimai]);
    assert!(cues.ends_with(&expected), "{cues:?}");
}

#[test]
fn fifth_unread_jine_waits_for_last_tweet_to_gallery() {
    let mut g = Game::new();
    let mut settings = needy::settings::Settings::default();
    g.status.set(DayIndex, 4);
    g.midokumushi = 3;
    g.status.set(needy::status::StatusType::DayPart, 0);
    for count in 4..=5 {
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "непрочитанное");
        g.notifications = notes;
        assert!(g.execute_action("Zatudan_1").is_some());
        assert_eq!(g.midokumushi, count);
        assert!(std::mem::take(&mut g.notifications.clear_event_queue));
        assert_eq!(g.awaiting_notification(), count == 4);
        if count == 4 {
            let mut notes = std::mem::take(&mut g.notifications);
            let id = notes.list()[0].id;
            let click = notes.click(id, &mut g).unwrap();
            g.notifications = notes;
            assert_eq!(click.events, ["TimePassing1"]);
            assert!(g.run_time_passing_event(1).is_empty());
            assert!(g.commands_enabled && !g.moved);
        }
    }
    assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jine"));
    assert!(g.windows.is_app_open("Result"));
    assert_eq!(g.tweet_queue.len(), 2);
    assert_eq!(g.tweet_queue.remove(0).0, "Tweet_Midokumushi004");
    g.notifications.on_tweet_queue_removed();
    let mut finale = JineFinale::default();
    let mut runner = Runner::new();
    runner.enqueue("DayPassing");
    let mut fx = vec![];
    finale.tick(0, &mut g, &mut runner, &mut fx);
    assert!(runner.queued().is_empty());
    finale.tick(2199, &mut g, &mut runner, &mut fx);
    assert!(fx.is_empty());
    finale.tick(2200, &mut g, &mut runner, &mut fx);
    assert!(matches!(fx.pop(), Some((2200, needy::actionfx::Fx::ShootTweets))));
    assert!(g.achievements.is_empty());
    assert!(submit_ending(&mut g, &mut settings).is_none());
    assert_eq!(g.shoot_all_tweets()[0].0, "Tweet_Midokumushi005");
    finale.tick(2201, &mut g, &mut runner, &mut fx);
    finale.tick(6601, &mut g, &mut runner, &mut fx);
    assert!(matches!(fx.pop(), Some((6601, needy::actionfx::Fx::Anim(_)))));
    assert!(!g.windows.is_app_open("EndingDialog"));
    finale.tick(8801, &mut g, &mut runner, &mut fx);
    assert!(g.windows.is_app_open("Webcam"));
    check_gallery(&mut g, &mut settings, "Ending_Jine".into(), "Ending_Jine");
    g.day_notifier_tick(true, true);
    assert!(!g.windows.is_app_open("EndingDialog"));
}

fn night(name: &str, yami: i32, stress: i32, posts: &[&str]) -> Vec<Cue> {
    let mut g = Game::new();
    g.status.set(DayIndex, 10);
    g.status.set(Love, 0);
    g.status.set(Yami, yami);
    g.status.set_max(Stress, 120);
    g.status.set(Stress, stress);
    let events = g.enter_night(&mut |_| 0);
    let cues = through_gallery(&mut g, events, name, &format!("Ending_{name}"));
    let tweets: Vec<_> = cues
        .iter()
        .filter_map(|cue| match cue {
            Cue::Tweet { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(tweets, posts);
    cues
}

#[test]
fn healthy_precedes_ntr_to_gallery() {
    night(
        "Healthy",
        0,
        119,
        &[
            "Ending_Kenjou_Tweet001",
            "Ending_Kenjou_Tweet002",
            "Ending_Kenjou_Tweet003",
        ],
    );
}

#[test]
fn ntr_through_broadcast_to_gallery() {
    night("Ntr", 1, 0, &["Ending_NTR_Haisin_Tweet001"]);
}

#[test]
fn stressful_precedes_healthy_to_gallery() {
    let cues = night(
        "Stressful",
        0,
        120,
        &[
            "Ending_Stressful_Tweet001",
            "Ending_Stressful_Tweet002",
            "Ending_Stressful_Tweet003",
        ],
    );
    assert!(cues.windows(3).any(|w| w
        == [
            Cue::Shader("Noisy".into()),
            Cue::DeletePoketter,
            Cue::Shader("None".into())
        ]));
    assert!(!cues.contains(&Cue::BlockPoketter));
}

#[test]
fn lust_third_action_to_gallery() {
    let mut g = Game::new();
    g.status.set(MadeLoveCounter, 7);
    through_gallery(&mut g, vec!["Ending_Lust".into()], "Lust", "Ending_Lust");
}

#[test]
fn jikka_day_ten_to_gallery() {
    let mut g = Game::new();
    g.status.set(DayIndex, 10);
    g.status.set(Follower, 10_000);
    assert_eq!(
        g.next_morning(&mut |_| 99),
        ["NightKaiwaSeparator", "Scenario_Achieved_Aim"]
    );
    let mut g = Game::new();
    g.status.set(DayIndex, 10);
    g.status.set(Follower, 9_999);
    let events = g.next_morning(&mut |_| 99);
    assert!(g.pending_day_notifier);
    let cues = through_gallery(&mut g, events, "Jikka", "Ending_Common");
    let lines: Vec<_> = cues
        .iter()
        .filter_map(|cue| match cue {
            Cue::Jine(id) => Some(id.as_str()),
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
}

#[test]
fn av_level_five_to_gallery() {
    let mut g = Game::new();
    g.status.set(DayPart, 2);
    assert_eq!(g.start_haishin("Hnahaisin", 4).unwrap(), ["Action_HaishinStart"]);
    assert!(g.start_haishin("Hnahaisin", 5).is_none());
    let mut g = Game::new();
    g.status.set(DayPart, 2);
    g.status.set(Follower, 12_345);
    let events = g.start_haishin("Hnahaisin", 5).unwrap();
    assert!(g.moved && g.neta.used_alpha.contains(&("Hnahaisin", 5)));
    assert!(!g.status.is_today_haishined);
    let cues = through_gallery(&mut g, events, "Av", "Ending_Av");
    let tweets: Vec<_> = cues
        .iter()
        .filter_map(|cue| match cue {
            Cue::Tweet { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(tweets, ["Ending_AV_Tweet001"]);
    assert_eq!(g.status.get(Follower), 62_345);
}
