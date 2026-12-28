use needy::commands::choose_command;
use needy::ending_script::{Cue, Playback};
use needy::events::DayEvent;
use needy::game::{ActionResult, Game};
use needy::runner::Runner;
use needy::status::StatusType::*;

fn enq(r: &mut Runner, q: &mut Vec<String>, n: &str) {
    if n.starts_with("Ending_") && n != "Ending_Needy" && Playback::start(n).is_some() {
        q.push(n.to_string());
    } else {
        r.enqueue(n);
    }
}

fn action_post(g: &mut Game, tweets: &needy::master::Table, id: &str, roll: &mut dyn FnMut(u32) -> u32) -> bool {
    let love = matches!(id, "PlayMakeLove" | "PlayKimeLove");
    let ending = love && g.status.get(MadeLoveCounter) >= 6;
    let post = if love {
        let post = if ending { None } else { g.love_tweet(tweets, id, roll) };
        g.status.update(MadeLoveCounter, 1);
        post
    } else {
        g.command_tweet(tweets, id, roll)
    };
    if let Some(t) = post {
        g.add_tweet(tweets, &t);
    }
    ending
}

#[test]
fn autoplay_uses_six_counter_posts_before_lust() {
    let mut g = Game::new();
    let tweets = needy::master::tweet();
    for n in 151..=156 {
        assert!(!action_post(&mut g, &tweets, "PlayKimeLove", &mut |_| 0));
        assert_eq!(g.tweet_history.last().unwrap(), &format!("Tweet{n}"));
    }
    assert!(action_post(&mut g, &tweets, "PlayMakeLove", &mut |_| 0));
    assert_eq!(g.tweet_history.len(), 6);
}

fn load_history(path: &std::path::Path) -> usize {
    needy::settings::Settings::load(path).map_or(0, |settings| settings.distinct_seen())
}

#[test]
fn saved_history_unlocks_megaten_before_ntr() {
    let path = std::env::temp_dir().join(format!("needy-autoplay-{}.json", std::process::id()));
    let mut settings = needy::settings::Settings::default();
    for id in &needy::boot::ENDING_TYPES[..15] {
        settings.add_mita_end(id);
    }
    for (index, expected) in [(0, "Ending_Ntr"), (15, "Ending_Megaten")] {
        settings.add_mita_end(needy::boot::ENDING_TYPES[index]);
        settings.save(&path).unwrap();
        let mut g = Game::new();
        g.status.set(DayIndex, 10);
        g.status.set(Yami, g.status.get_max(Yami));
        g.status.set(Love, 0);
        let events = g.enter_night_with_history(load_history(&path), &mut |n| if n == 20 { 6 } else { 0 });
        assert_eq!(events, vec![expected]);
    }
    std::fs::remove_file(path).unwrap();
}

fn main() {
    let max: u64 = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(40_000);
    let mut seed: u32 = std::env::var("SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(12345);
    let mut roll = move |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n.max(1)
    };
    let tweets = needy::master::tweet();
    let distinct_seen = load_history(std::path::Path::new("settings.json"));
    let mut g = Game::new();
    let mut runner = Runner::new();
    let mut ending_q: Vec<String> = vec![];
    let mut playback: Option<Playback> = None;
    let mut pb_name = String::new();
    let (mut last_day, mut last_part) = (-1, -1);
    let mut stall = 0u32;
    let mut last_sig = String::new();
    let mut log_day = -1;
    let mut result = String::from("не дошла до концовки");
    let mut seen_events: Vec<String> = vec![];
    let live_all = needy::live::scenarios();
    let ten_t = needy::master::ten_comment();
    let kuso_t = needy::master::kuso_comment();
    let mobs_t = needy::master::mob_comment();
    let mut streams = 0;

    'outer: for step in 0..max {
        let (day, part) = (g.status.get(DayIndex), g.status.get(DayPart));
        if day != log_day {
            log_day = day;
            println!(
                "день {day}: подписчики {} стресс {} любовь {} ями {}",
                g.status.get(Follower),
                g.status.get(Stress),
                g.status.get(Love),
                g.status.get(Yami)
            );
        }

        if day != last_day && day < 31 {
            last_day = day;
            match g.day_event() {
                DayEvent::Event(n) => enq(&mut runner, &mut ending_q, &n),
                DayEvent::ChooseEnding => {
                    let (ending, pre) = g.choose_ending_queue();
                    for n in pre {
                        enq(&mut runner, &mut ending_q, &n);
                    }
                    enq(&mut runner, &mut ending_q, needy::endings::class_id(ending));
                }
                _ => {}
            }
        }
        if part != last_part {
            last_part = part;
            if part == 2 {
                for n in g.enter_night_with_history(distinct_seen, &mut roll) {
                    enq(&mut runner, &mut ending_q, &n);
                }
            }
        }
        while let Some(e) = runner.take_scripted_ending() {
            ending_q.push(e);
        }

        if runner.current.is_none() && !runner.queued().is_empty() && playback.is_none() {
            runner.start_next(&mut g);
        }
        if let Some(act) = runner.current.as_ref() {
            let name = act.event.clone();
            if !seen_events.contains(&name) {
                seen_events.push(name);
            }
            match act.dialogue.as_ref().and_then(|d| d.current().cloned()) {
                Some(needy::dialogue::Step::Say(_)) => {
                    runner.advance();
                }
                Some(needy::dialogue::Step::Choice(_)) => {
                    runner.choose(&mut g, 0);
                }
                None => {}
            }
            if runner.current.as_ref().is_some_and(|a| a.finished()) {
                if let Some(done) = runner.finish(&mut g) {
                    if done == "Scenario_loop1_day0_night" {
                        if let Some(mut sess) =
                            needy::live::Session::new("Haishin_Day0", &live_all, &ten_t, "", 0, true)
                        {
                            while !sess.finished() {
                                sess.play_to_next_serihu(g.status.get(Follower), &ten_t, &kuso_t, &mobs_t, &mut roll);
                            }
                        }
                        enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterHaisin");
                        println!("  обучающий стрим Haishin_Day0 проигран");
                    }
                }
            }
            continue;
        }

        if playback.is_none() && !ending_q.is_empty() {
            let id = ending_q.remove(0);
            println!("  → концовка {id} (день {day})");
            pb_name = id.clone();
            playback = Playback::start(&id);
        }
        if let Some(pb) = playback.as_mut() {
            if pb.awaiting_choice().is_some() {
                pb.choose(&g, 0);
            }
            let cue = pb.next(&mut g, &mut roll);
            if let Some(Cue::Achievement(a)) = &cue {
                println!("  достижение {a}");
            }
            for e in pb.take_events() {
                enq(&mut runner, &mut ending_q, &e);
            }
            if matches!(cue, Some(Cue::End)) || pb.finished() {
                println!("  концовка {pb_name} доиграна");
                if result.starts_with("не дошла") {
                    result = format!("концовка {pb_name} на дне {day}");
                }
                playback = None;
                if ending_q.is_empty() && runner.queued().is_empty() {
                    break 'outer;
                }
            }

            if cue.is_some() {
                continue;
            }
        }

        if g.executing_action.is_none()
            && !g.tweet_queue.is_empty()
            && !g.notifications.list().iter().any(|n| n.app == "Poketter")
        {
            let len = g.tweet_queue.len();
            let mut notes = std::mem::take(&mut g.notifications);
            notes.on_tweet_queued(&mut g, len, needy::master::system_text_cached(), true);
            g.notifications = notes;
        }
        g.day_notifier_tick(runner.queued().is_empty(), true);

        if let Some(id) = g.notifications.list().first().map(|n| n.id) {
            let mut notes = std::mem::take(&mut g.notifications);
            let c = notes.click(id, &mut g);
            g.notifications = notes;
            if let Some(c) = c {
                for e in &c.events {
                    enq(&mut runner, &mut ending_q, e);
                }
                if c.shoot_tweets {
                    g.shoot_all_tweets();
                }
            }
            continue;
        }

        if std::env::var("STRAT").as_deref() == Ok("stream")
            && g.status.get(DayPart) == 2
            && !g.moved
            && !g.awaiting_notification()
            && g.status.get(Stress) < 60
        {
            let mut chips: Vec<(&'static str, i32)> = needy::neta::ALPHAS
                .iter()
                .map(|a| (*a, needy::neta::chip_level(&g.neta, a)))
                .filter(|(a, l)| *l > 0 && !g.neta.used_alpha.contains(&(*a, *l)))
                .collect();
            chips.sort_by_key(|(_, l)| -*l);
            if let Some((alpha, level)) = chips.first().copied() {
                if let Some(q) = g.start_haishin(alpha, level) {
                    if q.iter().any(|n| n.starts_with("Ending_")) {
                        for n in &q {
                            enq(&mut runner, &mut ending_q, n);
                        }
                        continue;
                    }
                    let al = g.flags.alpha.clone().unwrap_or_default();
                    let ctx = needy::live::StreamCtx {
                        day: g.status.get(DayIndex),
                        loop_count: 1,
                        now_ending: g.flags.now_ending_name.as_deref(),
                        is_gedatsu: g.is_gedatsu,
                        is_horror: g.flags.is_horror,
                        alpha: &al,
                        level: g.flags.alpha_level,
                    };
                    if let Some(mut sess) = needy::live::choose_scenario(&ctx, &live_all)
                        .and_then(|n| needy::live::Session::new(&n, &live_all, &ten_t, &al, g.flags.alpha_level, true))
                    {
                        g.stream_started();
                        while !sess.finished() {
                            sess.play_to_next_serihu(g.status.get(Follower), &ten_t, &kuso_t, &mobs_t, &mut roll);
                        }
                    }
                    if let Ok(q2) = g.end_haishin(&tweets, &mut roll) {
                        for n in &q2 {
                            enq(&mut runner, &mut ending_q, n);
                        }
                    }
                    streams += 1;
                    println!("  стрим {alpha}_{level}: подписчики {}", g.status.get(Follower));
                    continue;
                }
            }
        }

        let part = g.status.get(DayPart);
        let hint_actions: Vec<String> = needy::neta::next_hints(&g.neta, g.status.get(Follower))
            .into_iter()
            .map(|(a, _, _)| a)
            .filter(|a| a != "None")
            .collect();
        let hint_refs: Vec<&str> = hint_actions.iter().map(String::as_str).collect();
        let relief = std::env::var("STRAT").as_deref() == Ok("stream") && part < 2 && g.status.get(Stress) >= 50;
        let wish: &[&str] = if part < 2 && g.status.get(Yami) <= 6 && std::env::var("STRAT").as_deref() == Ok("stream")
        {
            &["OkusuriDaypassOverdose", "SleepToNight"]
        } else if relief && g.status.get(Love) >= 75 {
            &["SleepToNight", "InternetYoutube"]
        } else if relief {
            &["OdekakeShibuya", "PlayMakeLove", "SleepToNight"]
        } else if std::env::var("STRAT").as_deref() == Ok("stream") && part < 2 && !hint_refs.is_empty() {
            &hint_refs
        } else if part >= 2 {
            &["SleepToTomorrow"]
        } else if part == 1 {
            &["SleepToNight", "SleepToTomorrow"]
        } else if std::env::var("STRAT").as_deref() == Ok("stream") {
            &["PlayIchatuku", "SleepToNight"]
        } else if std::env::var("STRAT").as_deref() == Ok("pills") {
            &["OkusuriDaypassOverdose", "InternetPoketter", "SleepToNight"]
        } else {
            &["PlayIchatuku", "InternetPoketter", "SleepToNight"]
        };
        let mut acted = false;
        for a in wish {
            if let Some(id) = choose_command(a, &g.status, g.status.is_today_gangimari) {
                acted = match g.execute_action(&id) {
                    Some(ActionResult::Done) => true,
                    Some(ActionResult::NeedsTimePassConfirm) => g.confirm_action(&id),
                    None => false,
                };
                if acted {
                    if action_post(&mut g, &tweets, &id, &mut roll) {
                        enq(&mut runner, &mut ending_q, "Ending_Lust");
                    } else {
                        for e in g.get_hinted_chip(a) {
                            println!("  плашка открыта через {a}: {e}");
                            enq(&mut runner, &mut ending_q, &e);
                        }
                    }
                }
                if acted {
                    break;
                }
            }
        }

        let sig = format!(
            "{} {} {} {:?} {} {}",
            g.status.get(DayIndex),
            g.status.get(DayPart),
            g.notifications.list().len(),
            runner.current.as_ref().map(|a| &a.event),
            runner.queued().len(),
            acted
        );
        if sig == last_sig && !acted {
            stall += 1;
        } else {
            stall = 0;
            last_sig = sig.clone();
        }
        if stall > 200 {
            println!(
                "ЗАВИСЛА на шаге {step}: день {} часть {} уведомления {:?} событие {:?} \
                 очередь {:?} окна {:?} moved {} executing {:?}",
                g.status.get(DayIndex),
                g.status.get(DayPart),
                g.notifications
                    .list()
                    .iter()
                    .map(|n| n.text.clone())
                    .collect::<Vec<_>>(),
                runner.current.as_ref().map(|a| &a.event),
                runner.queued(),
                g.windows.list().iter().map(|w| w.app.clone()).collect::<Vec<_>>(),
                g.moved,
                g.executing_action
            );
            println!(
                "  флаги: now_ending {} name {:?} pending_day_notifier {} in_night_bonus {} события {:?}",
                g.flags.now_ending,
                g.flags.now_ending_name,
                g.pending_day_notifier,
                g.in_night_bonus,
                seen_events.iter().rev().take(6).collect::<Vec<_>>()
            );
            result = "зависла".into();
            break;
        }
    }
    println!("стримов: {streams}, плашек получено: {}", g.neta.got_alpha.len());
    println!("событий пройдено: {}", seen_events.len());
    println!("ИТОГ: {result}");
}
