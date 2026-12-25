use needy::actionfx::Fx;

pub(super) fn skip_reply_wait(runner: &needy::runner::Runner, queue: &mut [(u64, Fx)], hold: &mut u64, now: u64) {
    if runner.current.as_ref().is_some_and(|a| a.event == "Scenario_jikka") {
        if let Some((at, _)) = queue.iter_mut().find(|(at, fx)| *at > now && *at <= *hold && matches!(fx, Fx::Anim(name) if name == "positive")) {
            *hold -= *at - now;
            *at = now;
            return;
        }
    }
    *hold = now;
}

pub(super) fn skip_day25(active: &needy::runner::Active, queue: &mut [(u64, Fx)], hold: &mut u64, now: u64) {
    if active.event != "Scenario_horror_day1_day" || *hold <= now { return; }
    let remaining = *hold - now;
    let boundaries: &[u64] = match active.dialogue.as_ref().and_then(|d| d.current()) {
        Some(needy::dialogue::Step::Say(line)) if line.id.ends_with("_LINE004") => {
            if (50601..=59400).contains(&remaining) { return; }
            &[59400, 41800, 39600, 37400, 35200, 17600, 0]
        }
        Some(needy::dialogue::Step::Say(line)) if line.id.ends_with("_LINE010") => &[0],
        None if active.finished() => {
            if (2201..=3400).contains(&remaining) { return; }
            &[7800, 3400, 0]
        }
        _ => return,
    };
    let Some(&next) = boundaries.iter().find(|&&n| n < remaining) else { return };
    let skipped = remaining - next;
    for (at, _) in queue.iter_mut().filter(|(at, _)| *at > now && *at <= *hold) {
        *at = at.saturating_sub(skipped).max(now);
    }
    *hold -= skipped;
}

pub(super) fn horror_day25(line: &str, now: u64, queue: &mut Vec<(u64, Fx)>) -> u64 {
    let mut push = |delay, fx| queue.push((now + delay, fx));
    match line {
        "Ending_KowaiInternet_Day1_LINE003" => {
            push(2200, Fx::Anim("stream_ame_talk_c".into()));
            push(2200, Fx::Window("EgosaResult".into()));
            for n in 1..=5 {
                push(19800, Fx::Tweet(format!("Ending_KowaiInternet_Day1_Tweet{n:03}")));
            }
            push(19800, Fx::Window("Poketter".into()));
            push(19800, Fx::ShootTweets);
            push(19800, Fx::Drain(needy::actionfx::DrainKind::Tweets));
            push(24200, Fx::Window("Webcam".into()));
            push(24200, Fx::Anim("stream_ame_drag_b".into()));
            push(24200, Fx::Se("SE_takepill_lv1".into()));
            push(26400, Fx::Anim("stream_ame_talk_c".into()));
            push(26400, Fx::Tweet("Ending_KowaiInternet_Day1_Tweet006".into()));
            push(26400, Fx::ShootTweets);
            now + 61600
        }
        "Ending_KowaiInternet_Day1_LINE011" => {
            push(2000, Fx::Window("Webcam".into()));
            push(2000, Fx::Anim("stream_ame_drag_c".into()));
            push(2000, Fx::Se("SE_takepill_lv3".into()));
            let ops = needy::actionfx::shader_ops("Scenario_horror_day1_day");
            let first = ops.first().map_or(0, |(t, _)| *t);
            for (at, fx) in ops { push(6400 + u64::from(at - first), fx); }
            now + 9800
        }
        _ => now,
    }
}

pub(super) fn call_pending(queue: &mut [(u64, Fx)], skip: bool, now: u64) -> bool {
    let Some((at, _)) = queue.iter_mut().find(|(_, fx)| matches!(fx, Fx::Close(app) if app == "Calling")) else { return false };
    if skip { *at = (*at).min(now); }
    true
}

pub(super) fn skip_train(queue: &mut [(u64, Fx)], train: &str, due: &mut u64, now: u64) -> bool {
    if train == "Train_Ginga" || now >= *due { return false; }
    let Some(start) = queue.windows(4).position(|group| {
        group.iter().all(|(at, _)| *at == *due)
            && matches!(&group[0].1, Fx::Stop(id) if id == "BGM_Train")
            && matches!(&group[1].1, Fx::Close(id) if id == train)
            && matches!(&group[2].1, Fx::Bgm(_))
            && matches!(&group[3].1, Fx::Window(id) if id == "Webcam")
    }) else { return false };
    for (at, _) in &mut queue[start..start + 4] { *at = now; }
    *due = now;
    true
}

pub(super) fn resume<T>(queue: &mut [(u64, T)], hold: &mut u64, gate: u64, release: u64) {
    let elapsed = release.saturating_sub(gate);
    for (at, _) in queue { *at = at.saturating_add(elapsed); }
    *hold = hold.saturating_add(elapsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day26_tweet_gate_follows_six_waits_and_aftercast_reaches_morning() {
        let game = needy::game::Game::new();
        let mut queue: Vec<_> = needy::actionfx::event_effects("Scenario_horror_day2_day", &game.status, false)
            .into_iter().map(|(ms, fx)| (u64::from(ms), fx)).collect();
        for (at, app) in [(2200, "EgosaResult"), (15400, "Webcam"), (17600, "Keijiban"), (30800, "Webcam"), (35200, "Poketter")] {
            assert!(queue.contains(&(at, Fx::Window(app.into()))));
        }
        let (gate, fx) = queue.pop().unwrap();
        assert_eq!(fx, Fx::Drain(needy::actionfx::DrainKind::Tweets));
        assert_eq!(gate, 35200 + 6 * 4400);

        let after = needy::actionfx::event_effects("Scenario_horror_day2_Afterhaisin", &game.status, false);
        assert!(after.contains(&(1100, Fx::Window("EgosaResult".into()))));
        assert!(after.contains(&(18700, Fx::Window("Keijiban".into()))));
        assert!(after.contains(&(36300, Fx::Anim("stream_ame_vomiting2".into()))));
        assert_eq!(after.last(), Some(&(41800, Fx::Morning)));
    }

    #[test]
    fn day25_clicks_after_tweet_stall_keep_each_pill_and_chat_wait_separate() {
        let mut game = needy::game::Game::new();
        let mut runner = needy::runner::Runner::new();
        runner.enqueue("Scenario_horror_day1_day");
        runner.start_next_pc(&mut game).unwrap();
        for _ in 0..3 { assert!(runner.advance()); }
        let active = runner.current.as_ref().unwrap();
        let mut queue = vec![];
        let mut hold = horror_day25("Ending_KowaiInternet_Day1_LINE003", 0, &mut queue);
        queue.retain(|(at, _)| *at > 19800);
        resume(&mut queue, &mut hold, 19800, 30000);
        for (now, remaining) in [(30000, 39600), (30100, 37400), (30200, 35200), (30300, 17600), (30400, 0)] {
            skip_day25(active, &mut queue, &mut hold, now);
            assert_eq!(hold - now, remaining);
        }
        assert!(queue.contains(&(30100, Fx::Se("SE_takepill_lv1".into()))));
        assert!(queue.contains(&(30200, Fx::ShootTweets)));
    }

    #[test]
    fn jikka_skip_keeps_the_pause_after_the_animation() {
        let mut game = needy::game::Game::new();
        let mut runner = needy::runner::Runner::new();
        runner.enqueue("Scenario_jikka");
        runner.start_next_pc(&mut game).unwrap();
        for _ in 0..4 { assert!(runner.advance()); }
        runner.choose(&mut game, 0).unwrap();
        let mut queue: Vec<_> = runner.take_branch_fx().into_iter().map(|(ms, fx)| (u64::from(ms), fx)).collect();
        let mut hold = u64::from(runner.current.as_ref().unwrap().branch_duration_ms());
        skip_reply_wait(&runner, &mut queue, &mut hold, 100);
        assert_eq!(queue, [(100, Fx::Anim("positive".into()))]);
        assert_eq!(hold, 2600);
        skip_reply_wait(&runner, &mut queue, &mut hold, 300);
        assert_eq!(hold, 300);
    }

    #[test]
    fn day25_click_skips_one_delay_but_keeps_egosa_and_shader_tween() {
        let mut game = needy::game::Game::new();
        let mut runner = needy::runner::Runner::new();
        runner.enqueue("Scenario_horror_day1_day");
        runner.start_next_pc(&mut game).unwrap();
        for _ in 0..3 { assert!(runner.advance()); }
        let mut queue = vec![];
        let mut end = horror_day25("Ending_KowaiInternet_Day1_LINE003", 0, &mut queue);
        let active = runner.current.as_ref().unwrap();
        for (now, expected) in [(100,59500), (8899,59500), (8900,50700), (9000,48600)] {
            skip_day25(active, &mut queue, &mut end, now);
            assert_eq!(end, expected);
        }
        assert_eq!(queue.iter().find(|(_, fx)| matches!(fx, Fx::ShootTweets)).unwrap().0, 8900);
        while !runner.current.as_ref().unwrap().finished() {
            if !runner.advance() { runner.choose(&mut game, 0).unwrap(); }
        }
        queue.clear();
        let mut end = horror_day25("Ending_KowaiInternet_Day1_LINE011", 0, &mut queue);
        for (now, expected) in [(100,7900), (200,3600), (1399,3600), (1400,1400)] {
            skip_day25(runner.current.as_ref().unwrap(), &mut queue, &mut end, now);
            assert_eq!(end, expected);
        }
    }

    #[test]
    fn horror_day25_posts_six_tweets_before_resuming_chat() {
        let mut queue = vec![];
        assert_eq!(horror_day25("Ending_KowaiInternet_Day1_LINE003", 100, &mut queue), 61700);
        let mut game = needy::game::Game::new();
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let mut batches = vec![];
        for (at, fx) in queue.drain(..) {
            match fx {
                Fx::Tweet(id) => game.add_tweet(&tweets, &id),
                Fx::ShootTweets => batches.push((at, game.shoot_all_tweets())),
                _ => {}
            }
        }
        assert_eq!(batches[0].0, 19900);
        assert_eq!(batches[1].0, 26500);
        assert_eq!(game.tweet_history.len(), 6);
        let (id, _, _) = batches[1].1.iter().find(|q| q.1).unwrap();
        let ids = needy::poketter::pools().for_tweet(id, 1, true, &mut |_| panic!());
        let mut timeline = needy::poketter::Timeline::default();
        assert!(timeline.post_on(25, &tweets, &replies, id, &ids, true, needy::stream::Lang::Ru, 1, &mut |_| 0));
        assert_eq!(timeline.tweets[0].replies.len(), 4);
        assert_eq!(horror_day25("Ending_KowaiInternet_Day1_LINE011", 90000, &mut queue), 99800);
        assert!(queue.iter().any(|(t, fx)| *t == 96400 && matches!(fx, Fx::Shader { kind, .. } if kind == "OD3")));
        assert!(matches!(queue.last(), Some((99800, Fx::Shader { op, .. })) if op == "calm"));
    }

    #[test]
    fn phone_call_closes_before_reply_and_applies_stress_once() {
        use needy::status::StatusType::Stress;
        for (event, after) in [("Event_Amecalling_Kawaii", 49), ("Event_Amecalling_Kowai", 52)] {
            for skip in [false, true] {
                let mut g = needy::game::Game::new();
                g.status.set(Stress, 50);
                let mut r = needy::runner::Runner::new();
                r.enqueue(event);
                assert!(r.start_next_pc(&mut g).unwrap().is_phone_call());
                let mut queue: Vec<_> = needy::actionfx::event_effects(event, &g.status, false).into_iter()
                    .map(|(ms, fx)| (u64::from(ms), fx)).collect();
                assert_eq!(queue, [(0, Fx::Window("Calling".into())), (0, Fx::Se("SE_LINE_Call".into())), (1100, Fx::Close("Calling".into()))]);
                r.advance();
                assert!(call_pending(&mut queue, skip, 400));
                assert_eq!(queue[2].0, if skip { 400 } else { 1100 });
                assert!(r.finish(&mut g).is_none());
                queue.pop();
                assert!(!call_pending(&mut queue, false, 1100));
                assert_eq!(g.status.get(Stress), 50);
                r.advance();
                assert_eq!(r.finish(&mut g).as_deref(), Some(event));
                assert!(r.finish(&mut g).is_none());
                assert_eq!(g.status.get(Stress), after);
            }
        }
    }

    #[test]
    fn train_skip_preserves_other_cues_and_galaxy_deadline() {
        for id in ["OdekakeAkihabara", "OdekakeGinga"] {
            let st = needy::status::StatusManager::new();
            let train = needy::goout::train_app(id, st.get(needy::status::StatusType::DayPart));
            let mut queue: Vec<_> = needy::actionfx::effects(id, &st, false, &mut |_| 0)
                .into_iter().map(|(at, fx)| (u64::from(at), fx)).collect();
            queue.push((9000, Fx::Se("other".into())));
            queue.push((15000, Fx::Se("simultaneous".into())));
            queue.sort_by_key(|e| e.0);
            let mut due = 15000;
            let ordinary = id == "OdekakeAkihabara";
            assert_eq!(skip_train(&mut queue, train, &mut due, 3000), ordinary);
            assert_eq!(due, if ordinary { 3000 } else { 15000 });
            assert!(!skip_train(&mut queue, train, &mut due, 3001));
            assert_eq!(queue.iter().filter(|e| e.0 == 3000).count(), if ordinary { 4 } else { 0 });
            assert!(queue.contains(&(9000, Fx::Se("other".into()))));
            assert!(queue.contains(&(15000, Fx::Se("simultaneous".into()))));
        }
    }

    #[test]
    fn resume_preserves_spacing_order_and_long_frame_delay() {
        let mut queue = vec![(12, "a"), (12, "b"), (18, "c")];
        let mut hold = 24;
        resume(&mut queue, &mut hold, 10, 47);
        assert_eq!(queue, vec![(49, "a"), (49, "b"), (55, "c")]);
        assert_eq!(hold, 61);
    }

    #[test]
    fn empty_gate_has_no_delay_and_unbounded_hold_stays_unbounded() {
        let mut queue = vec![(10, ())];
        let mut hold = u64::MAX;
        resume(&mut queue, &mut hold, 10, 10);
        assert_eq!(queue[0].0, 10);
        resume(&mut queue, &mut hold, 10, 20);
        assert_eq!(hold, u64::MAX);
    }
}
