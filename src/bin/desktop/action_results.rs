{
    if let Some(p) = outing::arrive(&mut pending_goout, now_ms, any_click || forced_adv) {
        let tweet_of = |g: &Game, id: &str| {
            g.cmds
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.tweet_id.clone())
                .unwrap_or_default()
        };
        if p.id != "OdekakeGinga" {
            let mut tid = String::new();
            if p.id == "OdekakeZikka" {
                want_se.push("SE_jine_send_stamp".into());
                let jine_day = g.status.get(StatusType::DayPart);
                push_jine_msg(
                    &mut g,
                    &mut jine_msgs,
                    &mut jine_births,
                    &mut jine_part,
                    jine_day,
                    true,
                    jine_token(&line_t, "Event_Hometown_JINE001", ""),
                );
                g.add_tweet(&tweets_t, "Event_Hometown_Tweet001");
            } else {
                tid = g
                    .command_tweet(&tweets_t, &p.id, &mut roll)
                    .or_else(|| Some(tweet_of(&g, &p.id)))
                    .unwrap_or_default();
                if !tid.is_empty() {
                    g.add_tweet(&tweets_t, &tid);
                }

                if p.id != "OdekakeHospital" {
                    let line = needy::goout::back_jine(roll(5));
                    want_se.push("SE_jine_send_stamp".into());
                    let jine_day = g.status.get(StatusType::DayPart);
                    push_jine_msg(
                        &mut g,
                        &mut jine_msgs,
                        &mut jine_births,
                        &mut jine_part,
                        jine_day,
                        true,
                        jine_token(&line_t, line, ""),
                    );
                    if std::env::var("NEEDY_CUE_LOG").is_ok() {
                        eprintln!("GOOUT jine {line} total {}", jine_msgs.len());
                    }
                }
            }
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("GOOUT back {} tweet {tid:?} queue {}", p.id, g.tweet_queue.len());
            }
        }
    }

    if pending_action_post.as_ref().is_some_and(|p| now_ms >= p.due) {
        let p = pending_action_post.take().expect("pending_action_post");
        for e in &p.hinted {
            enq(&mut runner, &mut ending_q, e);
        }
        if let Some(ending) = p.ending {
            enq(&mut runner, &mut ending_q, &ending);
        }
        if !p.tweet.is_empty() {
            g.add_tweet(&tweets_t, &p.tweet);
        }
        if pending_rest.is_none() && !g.tweet_queue.is_empty() {
            g.windows.new_window("Result", true);
        }
        if p.timepass {
            g.time_pass();
        }
        if p.love_step {
            g.windows.closeable("Webcam");
            g.status.update(StatusType::MadeLoveCounter, 1);
        }
        if std::env::var("NEEDY_CUE_LOG").is_ok() {
            eprintln!(
                "ACTION done tweet={:?} queue {} love={} notes {:?}",
                p.tweet,
                g.tweet_queue.len(),
                g.status.get(StatusType::MadeLoveCounter),
                g.notifications
                    .list()
                    .iter()
                    .map(|n| n.text.clone())
                    .collect::<Vec<_>>()
            );
        }
    }

    pending_rest = match pending_rest.take() {
        Some(RestStage::Body(body, act)) if pending_goout.is_none() && pending_action_post.is_none() => g
            .finish_rest_body(body)
            .map(|rewards| RestStage::Rewards(rewards, act, ResultWait::new(now_ms, !g.tweet_queue.is_empty()))),
        Some(RestStage::Rewards(rewards, act, mut wait)) => {
            if !wait.ready(now_ms, any_click, g.tweet_queue.len()) {
                Some(RestStage::Rewards(rewards, act, wait))
            } else if let Some(due) = status_reveal::stats_tutorial(&mut g, &mut tips, now_ms) {
                Some(RestStage::StatsTip(rewards, act, due))
            } else {
                Some(RestStage::Reveal(
                    status_reveal::Reveal::start(&mut g, rewards, now_ms, &mut want_se),
                    act,
                ))
            }
        }
        Some(RestStage::StatsTip(rewards, act, due)) if any_click || now_ms >= due => {
            tutorial_at_start = false;
            Some(RestStage::Reveal(
                status_reveal::Reveal::start(&mut g, rewards, now_ms, &mut want_se),
                act,
            ))
        }
        Some(RestStage::Reveal(mut reveal, act)) => {
            if !reveal.tick(&mut g, now_ms, &mut want_se) {
                Some(RestStage::Reveal(reveal, act))
            } else {
                tips.hide("status reveal complete");
                if !g.apply_staged_rewards(reveal.rewards) {
                    None
                } else {
                    if let Some(id) = g.executing_action.as_deref().filter(|id| is_nade_action(id)) {
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!(
                                "NADE done {id} queue {} love={} stress={}",
                                g.tweet_queue.len(),
                                g.status.get(StatusType::Love),
                                g.status.get(StatusType::Stress)
                            );
                        }
                    }
                    if g.this_turn_midoku {
                        Some(RestStage::Penalty(now_ms + u64::from(live::FAST), act))
                    } else {
                        Some(RestStage::FindIdea(0, act))
                    }
                }
            }
        }
        Some(RestStage::Nade(body, act, id, due)) if nade_task.is_none() => {
            nade_task = NadeTask::ready(&id, due, now_ms, any_click, &mut g);
            if nade_task.is_some() {
                tips.nade = NadeTip::new(clock);
                if let Some(tip) = &mut tips.nade {
                    tip.show_at = clock;
                }
                if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                    eprintln!("NADE ready {id} at={now_ms} due={due}");
                }
            }
            Some(RestStage::Nade(body, act, id, due))
        }
        Some(RestStage::Penalty(due, act)) if now_ms >= due || any_click => {
            if g.this_turn_midoku {
                stream_exit.unread_sounds.begin(&mut g, now_ms, &mut want_se);
            }
            let proceed = g.finish_unread_penalty();
            if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                eprintln!(
                    "UNREAD count={} at={now_ms} due={due} skipped={}",
                    g.midokumushi,
                    now_ms < due
                );
            }
            if proceed {
                Some(RestStage::FindIdea(0, act))
            } else {
                None
            }
        }
        Some(RestStage::FindIdea(0, act)) if g.prepare_hinted_chip(&act) => {
            want_se.push("SE_tweet_change_top".into());
            Some(RestStage::FindIdea(now_ms + u64::from(live::FAST), act))
        }
        Some(RestStage::FindIdea(due, act)) if now_ms >= due => {
            for e in g.get_hinted_chip(&act) {
                enq(&mut runner, &mut ending_q, &e);
            }
            Some(RestStage::Chips)
        }
        Some(RestStage::Chips)
            if chip_get.is_none()
                && runner.current.is_none()
                && runner.queued().is_empty()
                && g.tweet_queue.is_empty() =>
        {
            Some(RestStage::Time(now_ms + u64::from(live::FAST)))
        }
        Some(RestStage::Time(due)) if any_click || now_ms >= due => {
            g.finish_action_turn();
            if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                eprintln!("ACTION time at={now_ms} due={due} skipped={}", now_ms < due);
            }
            None
        }
        stage => stage,
    };
}
