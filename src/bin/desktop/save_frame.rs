{
    if settings.record_commands(&g.command_achievements) {
        if let Err(e) = settings.save(&settings_path) {
            eprintln!("command achievements: {e}");
        }
    }
    let day_now = g.status.get(StatusType::DayIndex);
    let quickload = boot_stage == 3 && (forced_load || is_key_pressed(KeyCode::F9));
    let quicksave = boot_stage == 3 && !quickload && (forced_save || is_key_pressed(KeyCode::F5));
    let busy = quicksave
        && (quicksave_dispatch_pending(&g, last_day, last_part)
            || horror.pending()
            || horror::waiting_morning(&g)
            || broadcast_after_bank
            || runner.current.is_some()
            || !runner.queued().is_empty()
            || pending_goout.is_some()
            || pending_action_post.is_some()
            || pending_rest.is_some()
            || pending_timepass.is_some()
            || stream_exit.busy()
            || pending_haishin.is_some()
            || pending_chip.is_some()
            || chip_get.is_some()
            || nade_task.is_some()
            || !fx_queue.is_empty()
            || fx_drain_gate.is_some()
            || event_hold_until > now_ms
            || daypass.is_some()
            || yearspass.is_some()
            || live_s.is_some()
            || bank_t0.is_some()
            || pill_preroll_until.is_some()
            || g.flags.now_ending
            || !ending_q.is_empty()
            || playback.is_some()
            || poem_show.is_some()
            || video.is_some());
    let autosave = (day_now != 1 || boot_slot == 0) && desktop_autosave(boot_stage, day_now, last_saved_day);
    if autosave || quicksave && !busy {
        g.desktop_history.jine.clone_from(&jine_msgs);
        g.desktop_history.tweets.clone_from(&timeline.tweets);
    }
    if autosave {
        match boot_slots.save_day(&g, boot_slot, day_now as u32) {
            Ok(()) => last_saved_day = day_now,
            Err(e) => status_line = format!("ошибка автосохранения Data{boot_slot}_Day{day_now}: {e}"),
        }
    }
    if busy {
        if std::env::var_os("NEEDY_CUE_LOG").is_some() {
            eprintln!(
                "CUE quicksave blocked f={frame} at={now_ms} horror_pending={}",
                horror.pending()
            );
        }
        status_line = "Сохранение недоступно до завершения действия".into();
        want_se.push("SE_Error".into());
    } else if quicksave {
        status_line = match needy::save::save_quick(&g, boot_slot, &quick_path) {
            Ok(_) => "сохранено (save.json)".into(),
            Err(e) => format!("ошибка: {e}"),
        };
    }
    if quickload {
        status_line = match needy::save::load_quick(&quick_path) {
            Ok((n, source)) => {
                include!("reset_slot.rs");
                click = None;
                click_se = false;
                want_stop_all = true;
                want_stop = true;
                opts_now.clear();
                input_now = None;
                if let Some(slot) = source {
                    boot_slot = slot;
                }
                g = n;
                runner = Runner::new();
                basic_opened = false;
                load_entry = true;
                reset_wrist!(g);
                last_saved_day = g.status.get(StatusType::DayIndex);
                restore_history(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, &mut timeline);
                timeline.restore_localized(
                    g.status.get(StatusType::DayIndex),
                    &tweets_t,
                    &krep_t,
                    needy::settings::current_lang(),
                    &mut roll,
                );
                if resume_quick_turn(&g, source) {
                    last_day = last_saved_day;
                    last_part = g.status.get(StatusType::DayPart);
                    want_bgm =
                        needy::audio::mainloop_bgm(last_day, g.status.get(StatusType::Follower), g.flags.is_horror)
                            .map(|id| (id.to_owned(), true));
                    scene::sync_diaries(&mut roots, g.flags.psyche_count, g.flags.love_diary);
                    list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    hits = scene::shortcuts_ex(&roots, start_open);
                } else {
                    last_day = -1;
                    last_part = -1;
                }
                just_loaded = true;
                "загружено".into()
            }
            Err(e) => format!("ошибка: {e}"),
        }
    }
}
