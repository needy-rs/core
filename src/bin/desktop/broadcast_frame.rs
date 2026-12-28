{
    if let Some(id) = do_action
        .as_deref()
        .and_then(|a| a.strip_prefix("comment:"))
        .and_then(|i| i.parse::<u32>().ok())
    {
        do_action = None;
        if let Some(sess) = live_s.as_mut() {
            if sess.delete_comment(id, &mut g.status) {
                want_se.push("SE_pien".into());
                live_deletions.insert(id, now_s);
                if let Some(c) = live_comments.iter_mut().find(|c| c.id == id) {
                    c.clickable = false;
                    c.deleted = true;
                }
            } else if sess.pick_comment(id) {
                if sess.remaining() > 0 {
                    want_se.push("SE_kirarin".into());
                }
                if let Some(c) = live_comments.iter_mut().find(|c| c.id == id) {
                    c.clickable = false;
                }
            }
        }
    }

    {
        let (cx, cy) = hover_point;
        live_hover = None;

        let reaction = live_s
            .as_ref()
            .is_some_and(|s| !s.is_start_read && !s.uncontrollable && !s.is_oiwai);
        if reaction
            && live_end.is_none()
            && (horror_cast || g.windows.is_app_open("Broadcast"))
            && !shell_overlay((cx, cy))
            && !taskbar_hit_at(&hits, (cx, cy))
        {
            live_hover = hovered_comment(&win_hits, (cx, cy));
        }
        let horror_hover = live_s.as_ref().is_some_and(|s| s.delete_blocked);
        if horror_hover {
            if let Some(id) = live_hover {
                if let (Some(original), Some(shown)) = (
                    live_s.as_ref().and_then(|s| s.comments.iter().find(|c| c.id == id)),
                    live_comments.iter_mut().find(|c| c.id == id),
                ) {
                    shown.text = live::horror_comment_text(&original.text, needy::settings::current_lang());
                }
            }
            live_hover = None;
        }
    }
    let now = now_s;
    live_deletions.retain(|_, at| now - *at < 0.4);

    if let Some((t0, duration)) = live_typing {
        let len = live_jimaku.chars().count();
        let elapsed = now_ms.saturating_sub(t0);
        live_jimaku_shown = if elapsed >= u64::from(duration) {
            len
        } else {
            (elapsed * len as u64 / u64::from(duration)) as usize
        };
        if live_jimaku_shown >= len {
            live_jimaku_shown = len;
            live_typing = None;
        }
    }
    let mut stream_finish = false;

    let horror_playing = horror_cast && !g.windows.is_app_open("EndingDialog");
    let dark_playing = live::dark_cast_active(g.flags.now_ending_name.as_deref(), &g.windows);
    if live_s.is_none()
        && !bank_ad
        && !broadcast_after_bank
        && !tutorial_after_bank
        && (dark_playing || g.windows.is_app_open("Broadcast"))
    {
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
            ten_clip = live::bind_cast_ending(&mut g, &mut sess).into();
            if horror_playing || grand {
                settings.haishin_speed = 0;
            }
            if grand {
                want_bgm = Some(("BGM_event_emo".into(), true));
                needy::postfx::switch_enable(&mut shader_active, "BloomLight");
                shader_tween = None;
                shader_w = 0.17;
            }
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

            if !dark_playing {
                g.windows.uncloseable("Broadcast");
                g.windows.unmovable("Broadcast");
            }

            ten_t0 = now;
            if !dark_playing {
                g.stream_started();
            }
            tutorial_stream = name == "Haishin_Day0";
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("TEN CLIP {ten_clip} (event haishin {name})");
            }
            live_s = Some(sess);
        }
    }

    let scenario_ready = live::scenario_tick_ready(dark_playing || g.windows.is_app_open("Broadcast"), bank_ad);
    if !scenario_ready || live_s.is_none() {
        live_tutorial_tip = None;
        live_speed_flash = None;
        live_anti_at = None;
    }
    if let Some(sess) = live_s.as_mut().filter(|_| scenario_ready) {
        if let Some((at, _)) = &live_anti_at {
            if now >= *at {
                sess.anti = live_anti_at.take().and_then(|(_, anti)| anti);
                if sess.anti.is_some() {
                    want_se.push("SE_tweet_kusorep".into());
                }
            }
        }
        if live_tutorial_tip
            .as_ref()
            .is_some_and(|(_, until, shown)| now >= *until || (any_click && now > *shown))
        {
            live_tutorial_tip = None;
        }

        if sess.name == "Ending_Sucide_haishin" {
            g.windows.close_app("sayonalastDialog");
            scene::set_active(&mut roots, "liveend", false);
        }
        if let Some(end) = &live_end {
            match end {
                LiveEnd::Card { .. } if horror_playing => {
                    stream_finish = live::horror_dialog_due(horror_caption_ms, now_ms)
                }
                LiveEnd::Card { since } if sess.name == "Ending_kyouso_haishin" => {
                    if now - since >= live::MIDDLE as f32 / 1000.0 {
                        shader_active.clear();
                        shader_tween = None;
                        shader_fade_out = false;
                        live_end = Some(LiveEnd::Kyouso { since: now });
                    }
                }
                LiveEnd::Kyouso { since } => {
                    stream_finish = now - since >= (cast_tail_ms(&sess.name) - live::MIDDLE) as f32 / 1000.0;
                }
                LiveEnd::Card { since } if now - since >= cast_tail_ms(&sess.name) as f32 / 1000.0 => {
                    if sess.name == "Haishin_Day0" {
                        live_end = Some(LiveEnd::Tutorial);
                        live_tutorial_tip = scene::tutorial_by_id("tutorial_afterHaishin")
                            .map(|tip| (tip, now + 2.0 * live::SLOW as f32 / 1000.0, now));
                    }
                    stream_finish = live_tutorial_tip.is_none();
                }
                LiveEnd::Tutorial => stream_finish = live_tutorial_tip.is_none(),
                LiveEnd::Card { .. } => {}
            }
        } else if !bank_ad && sess.cue_ready(now_ms, live_hover.is_some(), false) {
            if !sess.bgm_started {
                sess.bgm_started = true;

                if scenario_starts_with_stop_all(&sess.name) {
                    want_stop_all = true;
                }
                if matches!(sess.name.as_str(), "haishin_horror_day3" | "haishin_horror_day4") {
                    let third = sess.name == "haishin_horror_day3";
                    horror.black = true;
                    needy::postfx::switch_enable(&mut shader_active, if third { "horror" } else { "Yugami" });
                    shader_w = if third { 0.13 } else { 0.3 };
                    shader_fade_out = false;
                    shader_tween = None;
                    panel_fades = PanelFades::default();
                    anmaku.reset();
                }
                if sess.name == "Ending_kyouso_haishin" {
                    needy::postfx::switch_enable(&mut shader_active, "Kakusei");
                    shader_tween = None;
                    shader_fade_out = false;
                    shader_w = 1.0;
                    panel_fades = PanelFades::default();
                    anmaku.reset();
                }
                if let Some(b) = sess.bgm {
                    want_bgm = Some((b.to_string(), sess.bgm_looped));
                }
                let start_tip = if sess.name == "Haishin_Day0" {
                    Some(("turorial_beforeHaishin2", 3))
                } else if g.status.get(StatusType::DayIndex) == 2 {
                    live_speed_flash = Some(now);
                    Some(("tooltip_secondHaishin", 1))
                } else {
                    None
                };
                live_tutorial_tip = start_tip.and_then(|(id, count)| {
                    scene::tutorial_by_id(id).map(|tip| (tip, now + (count * live::SLOW) as f32 / 1000.0, now))
                });
            }
            let followers = g.status.get(StatusType::Follower);
            let step = if live_tutorial_tip.is_none() {
                sess.play_one(followers, &ten_t, &kuso_t, &mobs_t, &mut roll)
            } else {
                None
            };
            if let Some(step) = step {
                sess.schedule_cue(now_ms, &step);
                if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                    eprintln!(
                        "LIVE {} speed={} at={now_ms} typing={} delay={}",
                        sess.name,
                        sess.speed,
                        step.typing.map_or(0, |t| t.duration_ms()),
                        step.delay_ms
                    );
                }
                if let Some(t) = step.typing {
                    live_typing = Some((now_ms, t.duration_ms()));
                    live_jimaku_shown = 0;
                }
                for o in step.outs {
                    match o {
                        live::Out::Jimaku { text, anim, anti } => {
                            live_jimaku = text;
                            let typing_ms = step.typing.map_or(0, |typing| typing.duration_ms());
                            live_anti_at = Some((now + (typing_ms + live::FAST / 8) as f32 / 1000.0, anti));

                            if !anim.is_empty()
                                && clips
                                    .get(&anim)
                                    .is_some_and(|clip| restart_live_clip(&ten_clip, &anim, clip.looped))
                            {
                                ten_clip = anim;
                                ten_t0 = now;
                                if std::env::var("NEEDY_CUE_LOG").is_ok() {
                                    eprintln!("TEN CLIP → {ten_clip}");
                                }
                            }
                        }
                        live::Out::Comment(c) => {
                            let sup = c.kind() == live::CommentKind::Super;

                            live_scroll = 0.0;

                            if c.color.is_some() {
                                let icon = live::SUPERCHAT_ICONS[roll(live::SUPERCHAT_ICONS.len() as u32) as usize];
                                want_se.push("SE_haisin_superchat".into());
                                live_superchats.push((
                                    now,
                                    icon,
                                    roll(1000) as f32 / 1000.0 - 0.5,
                                    roll(1000) as f32 / 1000.0 - 0.5,
                                ));
                            }

                            let slot_h = FONT.with(|f| {
                                let m = |s: &str, size: f32| measure_advance(s, f.borrow().as_ref(), size * k) / k;
                                live::slot_height_measured(&c.text, sup, &m)
                            });
                            live_comments.push(scene::StreamComment {
                                id: c.id,
                                text: c.text.clone(),
                                clickable: !sup,
                                pickable: c.kind() == live::CommentKind::Pickable,
                                bg: c.color.as_deref().map(live::superchat_color),
                                height: slot_h,
                                deleted: c.deleted,
                            });
                        }

                        live::Out::Sound { id, looped } => {
                            if looped {
                                want_se_looped.push(id);
                            } else {
                                want_se.push(id);
                            }
                        }
                        live::Out::Effect { id, inout } => effect = Some((id, inout, now)),
                    }
                }
            }
            if sess.finished() && (live_anti_at.is_none() || horror_playing) {
                if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                    eprintln!(
                        "CUE cast finished {} at={now_ms} weight={shader_w} black={}",
                        sess.name, horror.black
                    );
                }

                let ending = g.flags.now_ending_name.as_deref();
                if matches!(ending, Some("Grand") | Some("Ideon") | Some("Ginga")) {
                    stream_finish = true;
                } else {
                    if horror_playing {
                        horror_caption_ms = now_ms;
                    }
                    live_end = Some(LiveEnd::Card { since: now });
                    live_end_card = !matches!(
                        ending,
                        Some("Meta")
                            | Some("KowaiInternet")
                            | Some("Kyouso")
                            | Some("Grand")
                            | Some("Sucide")
                            | Some("Ginga")
                    );

                    if live::stream_end_se(ending, needy::settings::current_lang()) {
                        want_se.push("SE_endHaishin".into());
                    }
                }
            }
        }
    }
    if stream_finish && dark_playing {
        effect = None;
        shader_active.clear();
        shader_tween = None;
        live::finish_dark_cast(&mut g);
        include!("reset_broadcast.rs");
        tutorial_stream = false;
    } else if stream_finish {
        effect = None;

        let scenario_followup = live_s.as_ref().and_then(|s| live::scenario_next(&s.name));
        let ended_scenario = live_s.as_ref().map(|s| s.name.clone());
        include!("reset_broadcast.rs");

        if ended_scenario.as_deref() != Some("Ending_Ideon_haishin") {
            shader_active.clear();
            shader_tween = None;
            shader_fade_out = false;
            panel_fades = PanelFades::default();
            anmaku.reset();
        }
        if ended_scenario.as_deref() == Some("haishin_horror_day4") {
            shader_w = 1.0;
        }
        let exit = finish_broadcast(&mut g, ended_scenario.as_deref());
        let cleanup_only = tutorial_stream
            || matches!(
                ended_scenario.as_deref(),
                Some(
                    "Haishin_Day0"
                        | "Haishin_Happyend"
                        | "Ending_Ginga_haishin"
                        | "haishin_horror_day1"
                        | "haishin_horror_day2"
                        | "haishin_horror_day3"
                        | "haishin_horror_day4"
                )
            );
        if cleanup_only {
            stream_exit.clean(&mut g, now_ms);
        }
        if ended_scenario.as_deref() == Some("haishin_horror_day3") {
            needy::postfx::switch_enable(&mut shader_active, "horror");
            shader_w = 0.13;
            horror.start(now_ms, scenario_followup);
        } else if let CastExit::Picture(file) = exit {
            ensure_tex(&mut tex, &format!("pics/{file}.png")).await;
            img_new.push(file.into());
            let started = get_time();
            photos.open_kyouso(&mut g.windows, file, started);
            kyouso_picture_since = Some((started * 1000.0) as u64);
        } else if matches!(exit, CastExit::Finished) {
            status_line = format!("финальный эфир: {}", ended_scenario.as_deref().unwrap_or_default());
        } else if let Some(ev) = scenario_followup {
            enq(&mut runner, &mut ending_q, ev);
            status_line = format!("стрим окончен: {ev}");
        } else if tutorial_stream || ended_scenario.as_deref() == Some("Haishin_Day0") {
            tutorial_stream = false;
            enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterHaisin");
        } else if cleanup_only {
            live::finish_dark_cast(&mut g);
        } else {
            stream_exit.queue(&mut g, &mut runner, now_ms);
            status_line = "стрим окончен".into();
        }
        if std::env::var_os("NEEDY_CUE_LOG").is_some() {
            eprintln!("CUE cast exit at={now_ms} shader={shader_active:?} weight={shader_w}");
        }
    }
}
