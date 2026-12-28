{
    if let Some(act) = do_action.clone() {
        if act == "timepass:ok" {
            do_action = None;
            g.windows.close_app("TimePassDialog");
            if let Some(a) = pending_timepass.take() {
                do_action = Some(a);
                confirm_now = true;
                ui_click = true;
            }
        } else if act == "timepass:cancel" {
            do_action = None;
            g.windows.close_app("TimePassDialog");
            pending_timepass = None;
            ui_click = true;
        } else if act == "ame:nade" {
            do_action = None;
            let yami = g.status.get(StatusType::Yami);
            let love = g.status.get(StatusType::Love);
            let before = ame.current.clone();

            let n = needy::webcam::nade(g.flags.is_horror, &ame.current, false, yami, love);
            if n.sound {
                want_se.push("SE_nadenade_1".into());
            }
            if let Some(c) = n.clip {
                if let Some(clip) = needy::webcam::first_existing(
                    &[c, "stream_ame_smile", "stream_ame_idle_happy_a", "stream_ame_idle"],
                    |name| clips.contains_key(name),
                ) {
                    ame.play(&clips, clip, now_s);
                }
            }
            if std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                eprintln!(
                    "NADE hit clip {before} → {} horror={} yami={yami} love={love} {}",
                    ame.current,
                    g.flags.is_horror,
                    format_args!(
                        "sound={} want={:?} shader={shader_active:?} video={}",
                        n.sound,
                        n.clip,
                        video.is_some()
                    )
                );
            }

            if let Some(task) = nade_task.as_mut() {
                if task.nade() {
                    let id = task.id.clone();
                    nade_task = None;

                    tips.hide("nade done");
                    want_se.push("SE_nadenade_2".into());

                    let tid = g.command_tweet(&tweets_t, &id, &mut roll).unwrap_or_default();
                    if !tid.is_empty() {
                        g.add_tweet(&tweets_t, &tid);
                    }
                    if let Some(RestStage::Nade(body, act, _, _)) = pending_rest.take() {
                        pending_rest = Some(RestStage::Body(body, act));
                    }
                    g.windows.closeable("Webcam");
                    status_line = format!("{id}: поглажено 3 раза");
                    if std::env::var("NEEDY_CUE_LOG").is_ok() {
                        eprintln!("NADE third {id} at={now_ms}");
                    }
                } else {
                    status_line = format!("поглаживание {}/{}", task.seen, task.need);

                    if task.seen == 1 {
                        if let Some(t) = tips.nade.as_mut() {
                            t.more();
                        }
                    }
                }
            }
        } else if act == "ending:Lust" {
            do_action = None;
            if playback.is_none() {
                playback = needy::ending_script::Playback::lust_step(&g);
                if playback.is_some() {
                    tips.hide("lust action");
                }
                pb_wait = 0.0;
            }
        } else if act == "ending:Needy" {
            do_action = None;
            if g.windows.is_app_open("AsobuNeedy") && playback.is_none() {
                g.windows.close_app("AsobuNeedy");
                playback = Some(needy::ending_script::Playback::needy_finale(true));
                pb_wait = 0.0;
                for (ms, fx) in needy::actionfx::effects("Needy", &g.status, false, &mut roll)
                    .into_iter()
                    .chain(needy::actionfx::shader_ops("Action_Needy"))
                {
                    fx_queue.push((now_ms + u64::from(ms), fx));
                }
            }
        } else if act == "ideon:start" {
            do_action = None;
            g.windows.close_app("Ideon_taiki");
            enq(&mut runner, &mut ending_q, "HaishinStart_Ideon");
        } else if act == "live:speed" {
            do_action = None;
            if let Some(sess) = live_s.as_mut().filter(|s| !s.speed_locked) {
                sess.toggle_speed();
                settings.haishin_speed = sess.speed;
                let _ = settings.save(&settings_path);
                want_se.push("SE_piporo".into());
            }
        } else if act == "live:skip" {
            do_action = None;
            if let Some(sess) = live_s.as_mut().filter(|s| !s.speed_locked) {
                if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                    eprintln!(
                        "CUE skip {} f={frame} at={now_ms} remaining={}",
                        sess.name,
                        sess.remaining()
                    );
                }
                sess.skip();
            }
        } else if act == "chipget:next" {
            do_action = None;
            if let Some(c) = chip_get.as_mut() {
                c.begin_close(get_time() as f32);
            }
        } else if let Some(a) = act.strip_prefix("chip:") {
            let slots = neta::slots(&g.neta, neta_page);
            neta_chosen = slots.iter().find(|(al, _)| *al == a).copied();
            do_action = None;
        } else if let Some(p) = act.strip_prefix("neta:page:") {
            let pages = neta::page_count();
            neta_page = match p {
                "next" => (neta_page + 1).min(pages.saturating_sub(1)),
                "prev" => neta_page.saturating_sub(1),
                n => n.parse::<usize>().unwrap_or(neta_page).min(pages.saturating_sub(1)),
            };
            neta_chosen = None;
            do_action = None;
        } else if act == "neta:reselect" {
            do_action = None;
            if let Some((a, _)) = neta_chosen.take() {
                neta_page = neta::ALPHAS.iter().position(|x| *x == a).unwrap_or(0) / neta::PER_PAGE;
            }
        } else if act == "dinder:nope" || act == "dinder:like" {
            do_action = None;
            if act == "dinder:nope" {
                if deck.as_mut().is_some_and(|d| d.reject_at(now_ms)) {
                    fx_queue.push((now_ms + 10, needy::actionfx::Fx::Se("SE_kuraiSelect".into())));
                }
            } else {
                do_action = Some("InternetDeai".into());
            }
        } else if act == "input:focus" || act.starts_with("mh:") {
            do_action = None;
            if act.starts_with("mh:") {
                if mh.apply_input(&act, anim_tick) {
                    want_se.push("SE_endHaishin".into());
                }
                if mh.sync_settings(&mut settings) {
                    let _ = settings.save(&settings_path);
                }
            }
            input::focus_field(&act);
        } else if act == "login:go" {
            do_action = None;
            if g.windows.is_app_open("Login")
                && scene::login_password_ok(&login_text)
                && !runner
                    .current
                    .as_ref()
                    .is_some_and(|a| a.event == "Scenario_loop1_day0_night_AfterLogin")
            {
                tips.hide("login");
                intro_tip_pending = false;
                enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterLogin");
            }
        } else if act.starts_with("pic:") {
            do_action = None;
            if act.starts_with("pic:folder:") {
                want_se.push("SE_piporo".into());
            }
            if let Some(f) = pic_action(&act, &mut pic_open, &mut pic_scroll) {
                ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
                photos.open(&mut g.windows, f, false, get_time());
            }
        } else if let Some(f) = image_viewer_file(&act) {
            do_action = None;
            ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
            photos.open(&mut g.windows, f, true, get_time());
        } else if act == "poke:mv" {
            do_action = None;
            fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
            fx_queue.push((now_ms, needy::actionfx::Fx::Video("INTERNETOVERDOSE".into())));
        } else if let Some(p) = act.strip_prefix("pill:dose:") {
            do_action = None;
            *pill_dose.entry(p.to_string()).or_insert(0) += 1;
            pill_shake.insert(p.to_string(), get_time());
            want_se.push("SE_piporo".into());
        } else if act == "wrist:go" {
            do_action = None;
            if !scripted_wrist && wrist_remaining > 0 && wrist_finish_at.is_none() {
                wrist_scars.push(wrist_bar_y);
                wrist_remaining -= 1;
                wrist_label = Some(wrist_remaining.to_string());
                want_se.push("SE_zubasi".into());
                if wrist_remaining == 0 {
                    wrist_scars.push(wrist_bar_y);
                    want_se.push("SE_zubasi".into());
                    wrist_finish_at = Some(get_time() + 0.08);
                }
            }
        } else if let Some(r) = act.strip_prefix("ld:") {
            do_action = None;

            include!("load_data.rs");
        } else if let Some(i) = act.strip_prefix("jine:opt:").and_then(|i| i.parse::<usize>().ok()) {
            do_action = None;
            if let Some(t) = jine_opts.get(i).cloned() {
                let jine_day = g.status.get(StatusType::DayPart);
                push_jine_msg(
                    &mut g,
                    &mut jine_msgs,
                    &mut jine_births,
                    &mut jine_part,
                    jine_day,
                    false,
                    t,
                );
                want_se.push("SE_jine_send_stamp".into());
                forced_pick = Some(i);
            }
        } else if let Some(i) = act.strip_prefix("jine:stamp:").and_then(|i| i.parse::<usize>().ok()) {
            do_action = None;
            if !tutorial_hides_stamps
                && pinojien_reply.is_none()
                && !runner
                    .current
                    .as_ref()
                    .is_some_and(|a| horror::scripted(&a.event) || a.event == "Event_Sea")
            {
                if let Some(f) = scene::stamp_file(i, needy::settings::current_lang())
                    .filter(|_| tekitou.try_stamp(i, now_ms, get_time()))
                {
                    let jine_day = g.status.get(StatusType::DayPart);
                    push_jine_msg(
                        &mut g,
                        &mut jine_msgs,
                        &mut jine_births,
                        &mut jine_part,
                        jine_day,
                        false,
                        format!("\u{1}stamp:{f}"),
                    );
                    want_se.push("SE_jine_send_stamp".into());

                    if let Some(a) = runner.current.as_mut() {
                        a.player_sent_stamp();
                    }
                }
            }
        } else if act == "jine:bottom" {
            do_action = None;
            chat_history.to_latest(now_ms, jine_scroll);
        } else if act == "jine:send" {
            do_action = None;
            jine_send = true;
        } else if act.starts_with("cp:") {
            do_action = None;
            if let Some(c) = cp.as_mut() {
                let (r, cx) = do_rect.unwrap_or((
                    SRect {
                        x: 0.0,
                        y: 0.0,
                        w: 100.0,
                        h: 1.0,
                    },
                    0.0,
                ));
                let cx = if do_rect.is_some() {
                    pointer.slider_start(&mut cp_drag, &act, r, cx)
                } else {
                    cx
                };
                match cp_action(&act, r, cx, c) {
                    Some(true) => {
                        settings.bgm_volume = c.bgm;
                        settings.se_volume = c.se;
                        settings.set_lang(CP_LANGS[c.lang]);
                        settings.resolution = res_name(c.res).into();
                        apply_resolution(&settings.resolution);
                        needy::settings::select_lang(CP_LANGS[c.lang]);
                        apply_font(CP_LANGS[c.lang]).await;
                        let _ = settings.save(&settings_path);
                        audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));

                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        timeline.relocalize(&tweets_t, &krep_t, needy::settings::current_lang());
                        g.windows.close_app("ControlPanel");
                        cp = None;
                    }
                    Some(false) => {
                        audio.set_volumes(
                            needy::audio::channel_gain(settings.bgm_volume),
                            needy::audio::channel_gain(settings.se_volume),
                        );
                        g.windows.close_app("ControlPanel");
                        cp = None;
                    }
                    None => {
                        if act == "cp:bgm" || act == "cp:se" {
                            audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                            if act == "cp:se" && now_ms >= cp_se_preview {
                                want_se.push("SE_per".into());
                                cp_se_preview = now_ms + 1667;
                            }
                        }
                    }
                }
            }
        } else if let Some(app) = act.strip_prefix("win:grab:") {
            do_action = None;
            drag = click.map(|(cx, cy)| WindowDrag {
                app: app.to_string(),
                x: cx,
                y: cy,
                guiiin: false,
            });
        } else if let Some(app) = act.strip_prefix("win:close:") {
            do_action = None;

            g.windows.close_button(app);
            if app == "ManualHaishin" && !g.windows.is_app_open(app) {
                want_bgm = Some(("BGM_OP_PV".into(), false));
            }
            if app == "Webcam" && !completed_after_out && !g.windows.is_app_open(app) {
                webcam_angry = Some(get_time() + 0.3);
            }
        } else if let Some(app) = act.strip_prefix("win:max:") {
            do_action = None;
            if g.windows.get(app).is_some_and(|w| w.closeable) {
                g.windows.toggle_maximize(app);
            }
        } else if let Some(app) = act.strip_prefix("win:min:") {
            do_action = None;
            if g.windows.get(app).is_some_and(|w| w.closeable) {
                g.windows.minify_app(app);
            }
            if app == "Webcam" && !completed_after_out && !g.windows.is_app_open(app) {
                webcam_angry = Some(get_time() + 0.3);
            }
        } else if act == "uraura:tweets" {
            do_action = None;
            if g.windows.is_app_open("Uratter") {
                let now = get_time();
                uraura_view
                    .get_or_insert_with(|| needy::uraura::View::open(now))
                    .click_account(now);
            }
        } else if act == "uraura:follow" {
            do_action = None;
            if g.windows.is_app_open("Uratter") {
                let now = get_time();
                let first = uraura_view.as_ref().is_none_or(|v| v.follow_click.is_none());
                uraura_view
                    .get_or_insert_with(|| needy::uraura::View::open(now))
                    .click_follow(now);
                if first {
                    want_se.push("SE_piporo".into());
                }
            }
        } else if act == "poem:skip" {
            do_action = None;
            skip_poem_on_click(&mut poem_show, get_time(), &mut pb_wait);
        } else if act == "die:submit" {
            do_action = None;
            let next = "Scenario_horror_day3_day_AfterSine";
            let already =
                runner.current.as_ref().is_some_and(|a| a.event == next) || runner.queued().contains(&next);
            if !already {
                enq(&mut runner, &mut ending_q, next);
                status_line = "Die → AfterSine".into();
            }
        } else if act == "hakkyo:submit" {
            do_action = None;
            let next = "Scenario_horror_day4_day_hakkyoed";
            let already =
                runner.current.as_ref().is_some_and(|a| a.event == next) || runner.queued().contains(&next);
            if horror.hakkyo && g.windows.is_app_open("Hakkyo") && !already {
                enq(&mut runner, &mut ending_q, next);
                status_line = "Hakkyo → hakkyoed".into();
            }
        } else if act == "ending:submit" {
            do_action = None;
            if let Some(full) = submit_ending(&mut g, &mut settings) {
                let _ = settings.save(&settings_path);

                audio.enter_ending_screen().await;
                status_line = format!("экран концовки: {full}");
                ending_screen = Some(EndingScreenState {
                    id: full,
                    jisatu: false,
                    t0: get_time(),
                    clicked: None,
                });
            }
        } else if act == "reboot:cancel" {
            do_action = None;
            g.windows.close_app("RebootDialog");
        } else if act == "reboot:ok" {
            do_action = None;
            want_stop = true;
            include!("reset_bios.rs");
            status_line = "перезапуск: BiosToLoad".into();
        } else if act == "lastend:cancel" {
            do_action = None;
            g.windows.close_app("sayonalastDialog");
            g.windows.close_app("LastEnd");
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("LASTEND cancel");
            }
        } else if act == "lastend:ok" {
            do_action = None;
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("LASTEND ok → новая игра");
            }
            want_stop = true;
            include!("reset_slot.rs");
            g = completed_game();
            reset_wrist!(g);
            boot_slot = 0;
            runner = Runner::new();
            ending_q.push("Ending_Completed".into());
            last_day = -1;
            last_part = -1;
            last_saved_day = -1;
            boot_dm = None;
            boot_dd_open = false;

            basic_opened = false;
            load_entry = false;
            boot_stage = 3;
            boot_frames = 0;
            boot_sound_stage = u8::MAX;
            status_line = "LastEnd: новая игра (WindowUITestScene)".into();
        } else if act == "shutdown:cancel" {
            do_action = None;
            g.windows.close_app("ShutDownDialog");
        } else if act == "shutdown:ok" {
            break;
        } else if let Some(app) = act.strip_prefix("open:") {
            do_action = None;

            if app == "ManualHaishin" {
                want_stop = true;
            }
            if scene::shortcut_openable(app, g.flags.ending_completed || settings.all_endings_seen()) {
                g.windows.new_window(app, true);
            }
        } else if let Some(app) = act.strip_prefix("crash:") {
            do_action = None;
            if app == "CrashNakami" {
                crash_wallpaper = true;
            }
            if app == "CrashMail" {
                enq(&mut runner, &mut ending_q, needy::mail::crash_mail_submit());
            }
        } else if act == "haishin_start" {
            do_action = None;
            if let Some((alpha, level)) = neta_chosen
                .take()
                .filter(|_| !stamp_tutorial && !stream_exit.busy() && !g.awaiting_notification())
            {
                match g.start_haishin(alpha, level) {
                    Some(q) if q.iter().any(|n| n.starts_with("Ending_")) => {
                        for n in &q {
                            enq(&mut runner, &mut ending_q, n);
                        }
                        status_line = format!("стрим {alpha}_{level}: концовка");
                    }
                    Some(_) => {
                        runner.clear();
                        let al = g.flags.alpha.clone().unwrap_or_default();

                        let sctx = live::StreamCtx {
                            day: g.status.get(StatusType::DayIndex),
                            loop_count: g.loop_count,
                            now_ending: g.flags.now_ending_name.as_deref(),
                            is_gedatsu: g.is_gedatsu,
                            is_horror: g.flags.is_horror,
                            alpha: &al,
                            level: g.flags.alpha_level,
                        };
                        if let Some((name, mut sess)) = live::choose_scenario(&sctx, &live_all).and_then(|n| {
                            live::Session::new_lang(
                                &n,
                                &live_all,
                                &ten_t,
                                &al,
                                g.flags.alpha_level,
                                needy::settings::current_lang(),
                            )
                            .map(|s| (n, s))
                        }) {
                            live::bind_cast_ending(&mut g, &mut sess);
                            sess.start_with_speed(settings.haishin_speed);
                            sess.init_watcher(g.status.get(StatusType::Follower));
                            sess.update_detail(&mut roll);

                            sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
                            live_title = sess.title.clone();
                            live_deletions.clear();
                            live_jimaku.clear();
                            live_jimaku_shown = 0;
                            live_typing = None;
                            live_comments.clear();
                            live_scroll = 0.0;
                            live_end = None;
                            live_end_card = false;

                            ten_clip = needy::webcam::STREAM_DEFAULT_CLIP.into();
                            ten_t0 = now_s;
                            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                                eprintln!("TEN CLIP {ten_clip} (haishin {alpha}_{level})");
                            }
                            live_s = Some(sess);

                            tutorial_stream = name == "Haishin_Day0";

                            g.windows.close_app("NetaChoose");
                            broadcast_after_bank = true;
                            let preroll = if alpha == "Yamihaishin" {
                                g.windows.new_window("Webcam", false);
                                want_se.push("SE_takepill_lv1".into());
                                ame.play(&clips, "stream_ame_drag_b", now_s);
                                2.2
                            } else {
                                0.0
                            };
                            pill_preroll_until = Some(get_time() + preroll);

                            bank_short = g.flags.alpha.as_deref() == Some("Darkness")
                                && !g.flags.now_ending
                                && g.roll(300) == 0;

                            for (ms, fx) in needy::actionfx::shader_ops("Action_HaishinStart") {
                                fx_queue.push((now_ms + u64::from(ms), fx));
                            }
                            status_line = format!("стрим {alpha}_{level} идёт");
                        } else {
                            stream_exit.queue(&mut g, &mut runner, now_ms);
                            status_line = format!("стрим {alpha}_{level}: нет сценария, окончен");
                        }
                    }
                    None => {
                        let reason = if g.awaiting_notification() {
                            "Стрим: сначала нажмите уведомление «дальше»"
                        } else {
                            "Стрим: действие уже выполняется"
                        };
                        status_line = reason.into();
                        toast = Some((reason.into(), get_time()));
                    }
                }
                g.windows.close("NetaChoose");
                neta_page = 0;
            }
        }
    }
}
