use super::*;
use needy::ending_script::{Cue, Playback};
use StatusType::*;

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

fn ntr_cast(g: &mut Game, runner: &mut Runner, queue: &mut Vec<String>) {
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
        day: g.status.get(StatusType::DayIndex), loop_count: 1,
        now_ending: g.flags.now_ending_name.as_deref(), is_gedatsu: g.is_gedatsu,
        is_horror: false, alpha: g.flags.alpha.as_deref().unwrap_or_default(), level: g.flags.alpha_level,
    };
    let name = live::choose_scenario(&ctx, &all).unwrap();
    assert_eq!(name, "Ending_Ntr_Haishin");
    assert!(live::scenario_uncontrollable(&name));
    assert_eq!(live::scenario_bgm(&name), Some("BGM_ending_kenjo"));
    assert!(!live::scenario_bgm_looped(&name));
    let mut cast = live::Session::new_lang(&name, &all, &ten, ctx.alpha, ctx.level, needy::stream::Lang::Ru).unwrap();
    live::bind_cast_ending(g, &mut cast);
    assert_eq!(cast.ending.as_deref(), Some("Ntr"));
    assert_eq!(cast.remaining(), 36);
    let mut subtitles = 0;
    for _ in 0..1000 {
        if cast.finished() { break; }
        let step = cast.play_one(g.status.get(Follower), &ten, &comments, &mobs, &mut |_| 0).unwrap();
        subtitles += step.outs.iter().filter(|out| matches!(out, live::Out::Jimaku { .. })).count();
    }
    assert_eq!(subtitles, 6);
    assert!(cast.comments.len() >= 29);
    assert!(cast.finished());
    assert!(matches!(finish_broadcast(g, Some(&name)), CastExit::Continue));
    assert!(!g.windows.is_app_open("EndingDialog"));
    enq(runner, queue, live::scenario_next(&name).unwrap());
    assert_eq!(queue.as_slice(), ["Ending_Ntr_AfterHaishin"]);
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
        ntr_cast(g, &mut runner, &mut queue);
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

fn check_gallery(g: &mut Game, settings: &mut needy::settings::Settings, id: String, award: &str) {
    assert!(g.windows.is_app_active("EndingDialog"));
    assert!(!g.windows.get("EndingDialog").unwrap().closeable);
    assert!(g.achievements.iter().any(|a| a == award));
    assert!(!can_start_event(g, false, false));
    assert_eq!(submit_ending(g, settings), Some(id.clone()));
    assert!(submit_ending(g, settings).is_none());
    assert_eq!(settings.mita_end, [id.clone()]);
    let (items, blocks) = scene::ending_screen_items(&scene::prefabs(), &id, &settings.mita_end);
    assert!(blocks.iter().any(|b| b.id == id));
    let title = needy::endings::title(&needy::master::ending(), &id, needy::settings::current_lang()).unwrap();
    assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &title)));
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
    for count in 4..=5 {
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "непрочитанное");
        g.notifications = notes;
        assert!(g.execute_action("Zatudan_1").is_some());
        assert_eq!(g.midokumushi, count);
        assert!(std::mem::take(&mut g.notifications.clear_event_queue));
        assert_eq!(g.awaiting_notification(), count == 4);
        if count == 4 {
            g.notifications.clean();
            g.moved = false;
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
    let tweets: Vec<_> = cues.iter().filter_map(|cue| match cue {
        Cue::Tweet { id, .. } => Some(id.as_str()),
        _ => None,
    }).collect();
    assert_eq!(tweets, posts);
    cues
}

#[test]
fn healthy_precedes_ntr_to_gallery() {
    night("Healthy", 0, 119, &["Ending_Kenjou_Tweet001", "Ending_Kenjou_Tweet002", "Ending_Kenjou_Tweet003"]);
}

#[test]
fn ntr_through_broadcast_to_gallery() {
    night("Ntr", 1, 0, &["Ending_NTR_Haisin_Tweet001"]);
}

#[test]
fn stressful_precedes_healthy_to_gallery() {
    let cues = night("Stressful", 0, 120, &["Ending_Stressful_Tweet001", "Ending_Stressful_Tweet002", "Ending_Stressful_Tweet003"]);
    assert!(cues.windows(3).any(|w| w == [Cue::Shader("Noisy".into()), Cue::DeletePoketter, Cue::Shader("None".into())]));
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
    assert_eq!(g.next_morning(&mut |_| 99), ["NightKaiwaSeparator", "Scenario_Achieved_Aim"]);
    let mut g = Game::new();
    g.status.set(DayIndex, 10);
    g.status.set(Follower, 9_999);
    let events = g.next_morning(&mut |_| 99);
    assert!(g.pending_day_notifier);
    let cues = through_gallery(&mut g, events, "Jikka", "Ending_Common");
    let lines: Vec<_> = cues.iter().filter_map(|cue| match cue {
        Cue::Jine(id) => Some(id.as_str()),
        _ => None,
    }).collect();
    assert_eq!(lines, ["Event_Aim_NotAchieved_Day14_LINE001", "Event_Aim_NotAchieved_Day14_LINE002"]);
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
    let tweets: Vec<_> = cues.iter().filter_map(|cue| match cue {
        Cue::Tweet { id, .. } => Some(id.as_str()),
        _ => None,
    }).collect();
    assert_eq!(tweets, ["Ending_AV_Tweet001"]);
    assert_eq!(g.status.get(Follower), 62_345);
}
