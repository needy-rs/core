{
    if wrist_finish_at.is_some_and(|at| get_time() >= at) {
        wrist_finish_at = None;
        g.windows.close_app("Darkness");
        do_action = Some("Darkness".into());
    }
    if horror_locked {
        do_action = None;
    }
    let mut interrupt_dialogue = false;
    if let Some(act) = do_action.filter(|_| !stamp_tutorial) {
        if act != "timepass:ok" {
            tips.hide("action");
        }
        match choose_command(&act, &g.status, g.status.is_today_gangimari) {
            Some(id) if g.action_block(&act).is_some() => {
                let reason = action_block_text(g.action_block(&act).unwrap());
                toast = Some((reason.clone(), get_time()));
                status_line = format!("{act} → {id}: {reason}");
            }
            Some(id) if is_nade_action(&id) => {
                let from_dialog = std::mem::take(&mut confirm_now);
                if !from_dialog {
                    want_se.push("SE_command_execute".into());
                }
                let fits = if from_dialog { Some(true) } else { g.action_fits(&id) };
                match fits {
                    Some(true) => {
                        if let Some(body) = g.begin_staged_action(&id, from_dialog, false) {
                            interrupt_dialogue = true;
                            if id == "PlayIchatukuKizu" {
                                g.windows.new_window("Jine", false);
                            }

                            let c = needy::webcam::action_clip(
                                needy::webcam::Action::WatchSp,
                                g.status.get(StatusType::Yami),
                                g.status.get(StatusType::Love),
                                g.flags.is_horror,
                            );
                            ame.play(&clips, &c, now_s);
                            pending_rest = Some(RestStage::Nade(
                                body,
                                act.clone(),
                                id.clone(),
                                now_ms + u64::from(live::FAST),
                            ));
                            status_line = format!("{act} → {id}: погладьте Аме 3 раза");
                            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                                eprintln!("NADE start {id}");
                            }
                        } else {
                            status_line = format!("{act} → {id}: нельзя");
                        }
                    }
                    Some(false) => {
                        pending_timepass = Some(act.clone());
                        g.windows.new_window("TimePassDialog", true);
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!("TIMEPASS dialog for {act} → {id}");
                        }
                        status_line = format!("{act} → {id}: подтверждение времени");
                    }
                    None => status_line = format!("{act}: нет команды"),
                }
            }
            Some(id) => {
                let from_dialog = std::mem::take(&mut confirm_now);

                let stress_before = g.status.get(StatusType::Stress);
                let r = if stages_rewards(&id, g.status.get(StatusType::MadeLoveCounter)) {
                    if stream_exit.busy()
                        || pending_rest.is_some()
                        || g.moved
                        || g.awaiting_notification()
                        || !g.commands_enabled
                    {
                        None
                    } else if !from_dialog && g.action_fits(&id) == Some(false) {
                        Some(ActionResult::NeedsTimePassConfirm)
                    } else {
                        g.begin_staged_action(&id, from_dialog, false).map(|body| {
                            pending_rest = Some(RestStage::Body(body, act.clone()));
                            ActionResult::Done
                        })
                    }
                } else if from_dialog {
                    if g.confirm_action(&id) {
                        Some(ActionResult::Done)
                    } else {
                        None
                    }
                } else {
                    g.execute_action(&id)
                };
                if !from_dialog {
                    want_se.push("SE_command_execute".into());
                }

                apply_dinder_choice(&mut deck, &id, r.as_ref(), now_ms);
                if r == Some(ActionResult::NeedsTimePassConfirm) {
                    pending_timepass = Some(act.clone());
                    g.windows.new_window("TimePassDialog", true);
                    if std::env::var("NEEDY_CUE_LOG").is_ok() {
                        eprintln!("TIMEPASS dialog for {act} → {id}");
                    }
                }
                if r == Some(ActionResult::Done) {
                    interrupt_dialogue = true;
                    for (ms, fx) in needy::actionfx::effects(&id, &g.status, g.flags.is_horror, &mut roll)
                        .into_iter()
                        .chain(needy::actionfx::shader_ops(&format!("Action_{id}")))
                        .chain(needy::actionfx::video_ops(&format!("Action_{id}")))
                    {
                        fx_queue.push((now_ms + u64::from(ms), fx));
                    }

                    if is_badtrip_od(&id) && stress_before > 80 {
                        want_se.push("SE_jine_send_stamp".into());
                        let jine_day = g.status.get(StatusType::DayPart);
                        push_jine_msg(
                            &mut g,
                            &mut jine_msgs,
                            &mut jine_births,
                            &mut jine_part,
                            jine_day,
                            true,
                            jine_token(&line_t, "Event_Badtrip_Sihan_JINE001", ""),
                        );
                        if !g.windows.is_app_open("Jine") {
                            g.windows.new_window("Jine", false);
                        }
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!("JINE badtrip for {id} stress={stress_before}");
                        }
                    }
                }
                if r == Some(ActionResult::Done) && id == "InternetPoketterF0Y3" {
                    egosa_pr5 = g
                        .action_hints()
                        .into_iter()
                        .find(|(action, _, _)| action == "InternetPoketterEgosa")
                        .is_some_and(|(_, a, l)| a == "PR" && l == 5);
                }
                if r == Some(ActionResult::Done) && id.starts_with("Internet2ch") {
                    if let Some(thread) = kthread.as_mut().filter(|thread| !thread.read_only) {
                        thread.submit_jien(sys_text, &kitune_t, shell_lang, &mut roll);
                        want_se.push("SE_status_up".into());
                        let from = text_scroll.get("Keijiban").map_or(0.0, |e| e.0);
                        thread_start = Some(needy::keijiban::PostScroll::new(now_ms, from));
                    }
                }
                if r == Some(ActionResult::Done) {
                    begin_ginga(&mut g, &id);
                    if id.starts_with("Odekake") {
                        let trip = GoOutPost::new(&id, now_ms, g.status.get(StatusType::DayPart));
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!("GOOUT travel {id} train={} due={}", trip.train, trip.due);
                        }
                        pending_goout = Some(trip);
                    } else {
                        let body = needy::actionfx::duration_ms(&id, &g.status, g.flags.is_horror);
                        let mut post = ActionPost {
                            due: now_ms + u64::from(body),
                            wait: ActionWait::for_command(&id),
                            timepass: g.notifications.take_time_passing(),
                            ..Default::default()
                        };
                        if is_love_action(&id) {
                            g.windows.new_window("Webcam", false);
                            g.windows.uncloseable("Webcam");
                            let counter = g.status.get(StatusType::MadeLoveCounter);
                            if counter >= 6 {
                                post.ending = Some("Ending_Lust".into());
                                post.timepass = false;
                            } else {
                                post.tweet = g.love_tweet(&tweets_t, &id, &mut roll).unwrap_or_default();
                            }
                            post.love_step = true;
                        } else if !id.starts_with("SleepTo") {
                            post.tweet = g
                                .command_tweet(&tweets_t, &id, &mut roll)
                                .or_else(|| g.cmds.iter().find(|c| c.id == id).map(|c| c.tweet_id.clone()))
                                .unwrap_or_default();
                        }
                        if pending_rest.is_none() {
                            post.hinted = g.get_hinted_chip(&act);
                        }
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!(
                                "ACTION post {id} due={} tweet={:?} ending={:?}",
                                post.due, post.tweet, post.ending
                            );
                        }
                        pending_action_post = Some(post);
                    }
                }
                status_line = format!(
                    "{act} → {id}: {}",
                    match r {
                        Some(ActionResult::Done) => "выполнено",
                        Some(ActionResult::NeedsTimePassConfirm) => "подтверждение времени",
                        None => "нельзя",
                    }
                );
                if from_dialog && r == Some(ActionResult::Done) {
                    status_line.push_str(" (подтверждено)");
                }
            }
            None => status_line = format!("{act}: нет команды"),
        }
    }

    if interrupt_dialogue && runner.current.as_ref().is_some_and(|a| a.dialogue.is_some()) {
        runner.clear();
        event_hold_until = 0;
        fx_drain_gate = None;
        jine_opts.clear();
        jine_shown = None;
        jine_option_touched = false;
        pinojien_input.clear();
        pinojien_reply = None;
    }
    if pending_timepass.is_some() && !g.windows.is_app_open("TimePassDialog") {
        pending_timepass = None;
    }
}
