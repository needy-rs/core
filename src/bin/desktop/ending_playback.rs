{
    let mut pb_pick: Option<usize> = None;
    let mut started_meta = false;
    if let Some(pb) = playback.as_mut() {
        if forced_adv {
            pb_wait = 0.0;
        }
        if let Some(intensity) = pb.ideon_flash(&mut g, get_time(), &mut roll) {
            shader_w = 0.2 * intensity / 400.0;
        }
        if pb.awaiting_choice().is_none() && get_time() >= pb_wait && happy_online.is_some() {
            if pb.needs_happy_probe(&g) {
                pb.set_online(happy_online.unwrap_or(false));
            }
            let cue = pb.next(&mut g, &mut roll);
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                if let Some(c) = &cue {
                    eprintln!("CUE frame {frame}: {c:?}");
                }
            }
            match cue {
                Some(needy::ending_script::Cue::ReturnToBios) => {
                    return_to_bios = true;
                }
                Some(needy::ending_script::Cue::Achievement(id)) if id == "Ending_Megaten" => {
                    settings.megaten_achieved = true;
                    if let Err(err) = settings.save(&settings_path) {
                        eprintln!("Megaten achievement save failed: {err}");
                    }
                }
                Some(needy::ending_script::Cue::HomingTip(id)) => {
                    tips.show_homing(id);
                }
                Some(needy::ending_script::Cue::Panel(id, phase)) => {
                    effect = Some((id.into(), phase.into(), now_s));
                }
                Some(needy::ending_script::Cue::Anim(clip)) if clips.contains_key(&clip) => {
                    if matches!(pb.class(), "Ending_Jikka" | "Ending_Megaten") {
                        ame.set_base(&clips, clip, now_s);
                    } else {
                        ame.play(&clips, &clip, now_s);
                    }
                }
                Some(needy::ending_script::Cue::Window(app)) if pb.class() == "Ending_Av" && app == "Webcam" => {
                    let clip = needy::webcam::action_clip(
                        needy::webcam::Action::GoOut,
                        g.status.get(StatusType::Yami),
                        g.status.get(StatusType::Love),
                        g.flags.is_horror,
                    );
                    ame.play(&clips, &clip, now_s);
                }
                Some(needy::ending_script::Cue::HideGirl) => hide_ending_girl = true,
                Some(needy::ending_script::Cue::BlockPoketter) => blocked_poketter = true,
                Some(needy::ending_script::Cue::DeletePoketter) => deleted_poketter = true,
                Some(needy::ending_script::Cue::AnmakuWeight(w)) => {
                    if shader_fade_out {
                        shader_tween = None;
                    }
                    anmaku.start(&mut shader_active, w, get_time());
                    shader_fade_out = false;
                }
                Some(needy::ending_script::Cue::ShaderWeight(w)) => {
                    panel_fades = PanelFades::default();
                    anmaku.reset();
                    shader_w = w;
                    shader_tween = None;
                }
                Some(needy::ending_script::Cue::Shader(kind))
                    if matches!(
                        pb.class(),
                        "Ending_Normal"
                            | "Ending_Bad"
                            | "Ending_Yarisute"
                            | "Ending_Ideon"
                            | "Ending_Megaten"
                            | "Ending_Needy"
                            | "Ending_Lust"
                            | "Ending_Stressful"
                    ) =>
                {
                    if kind == "None" && matches!(pb.class(), "Ending_Stressful" | "Ending_Yarisute") {
                        shader_fade_out = true;
                        shader_tween = Some(needy::postfx::Tween::new(
                            shader_w,
                            0.0,
                            16.0,
                            needy::postfx::Ease::Linear,
                            get_time(),
                        ));
                    } else if kind == "None" {
                        shader_active.clear();
                        shader_w = 0.0;
                        shader_tween = None;
                        shader_fade_out = false;
                    } else {
                        needy::postfx::switch_enable(&mut shader_active, &kind);
                        if kind == "Noisy" && matches!(pb.class(), "Ending_Bad" | "Ending_Stressful") {
                            panel_fades = PanelFades::default();
                            shader_w = 1.0;
                        } else if !panel_fades.start(&kind, get_time()) {
                            shader_w = needy::postfx::default_weight(&kind);
                        }
                        shader_tween = None;
                        shader_fade_out = false;
                        if pb.class() == "Ending_Ideon" && kind == "BloomLight" {
                            let start = get_time();
                            pb.start_ideon_flash(start);
                            pb_wait = start + 9.0;
                            shader_w = 0.0;
                        }
                    }
                }
                Some(needy::ending_script::Cue::Jine(j)) => {
                    let who = line_t
                        .find(&j)
                        .map_or(String::new(), |r| r.str("Speaker").to_lowercase());
                    let t = needy::needy_end::line_text(&line_t, &j, needy::settings::current_lang());
                    if who == "separator" {
                        jine_msgs.push((true, format!("\u{1}sepline:{j}")));
                        jine_births.push(get_time());
                    } else if !t.is_empty() {
                        push_jine_msg(
                            &mut g,
                            &mut jine_msgs,
                            &mut jine_births,
                            &mut jine_part,
                            part,
                            who.contains("ame"),
                            jine_token(&line_t, &j, &t),
                        );
                        want_se.push("SE_jine_send_stamp".into());
                    }
                    if let Some(i) = line_image(&line_t, &j) {
                        img_new.push(i);
                    }
                    if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") {
                        g.windows.new_window("Jine", false);
                    }
                    if pb.class() != "Ending_Sukisuki" || !g.windows.is_app_open("EndingDialog") {
                        pb_wait = get_time() + 40.0 / 60.0;
                    }
                }
                Some(needy::ending_script::Cue::Tweet { id, kuso }) => {
                    for public in needy::tweetfetch::valid_variants(&tweets_t, &id) {
                        timeline.post_on(
                            g.status.get(StatusType::DayIndex),
                            &tweets_t,
                            &krep_t,
                            &id,
                            &kuso,
                            public,
                            needy::settings::current_lang(),
                            g.status.get(StatusType::Follower),
                            &mut roll,
                        );
                    }
                }
                Some(needy::ending_script::Cue::Wait(ms)) => pb_wait = get_time() + f64::from(ms) / 1000.0,
                Some(needy::ending_script::Cue::Window(w))
                    if pb.class() == "Ending_Ideon" && w == "TaskManager" =>
                {
                    g.windows.maximize(&w);
                    g.windows.uncloseable(&w);
                }
                Some(needy::ending_script::Cue::Call(method))
                    if pb.class() == "Ending_Ideon" && method == "PopWindows" =>
                {
                    reveal_ideon_images(&mut settings);
                }
                Some(needy::ending_script::Cue::Achievement(id)) if id == "Ending_NetShut" => {
                    img_new.extend(ending_images(&id).iter().map(|s| s.to_string()));
                }
                Some(needy::ending_script::Cue::Close(w)) => g.windows.close_app(&w),
                Some(needy::ending_script::Cue::CloseAll) => g.windows.clean_all(),
                Some(needy::ending_script::Cue::YearsPass { back }) => {
                    yearspass = Some((g.status.get(StatusType::DayIndex) - 1, get_time() as f32, back));
                    want_se.push(needy::daypass::SE_YEARS.into());
                    if !matches!(pb.class(), "Ending_Work" | "Ending_Normal") {
                        pb_wait = get_time() + f64::from(needy::daypass::YEARS_TOTAL);
                    }
                }
                Some(needy::ending_script::Cue::Poem(id)) => {
                    let text = needy::poem::text(sys_text, &id, needy::settings::current_lang());
                    let d = needy::poem::duration(&text);
                    if std::env::var("NEEDY_CUE_LOG").is_ok() {
                        eprintln!("POEM {id} {} units → {d:.2}s", needy::poem::units(&text));
                    }
                    poem_show = Some(PoemShow::new(text, get_time(), true));
                    pb_wait = get_time() + f64::from(d);
                }
                Some(needy::ending_script::Cue::PoemClean) => {
                    if let Some(p) = poem_show.as_mut() {
                        if p.clean_t0.is_none() {
                            p.clean_t0 = Some(get_time());
                        }
                    }
                }
                Some(needy::ending_script::Cue::JineRaw { id, count }) => {
                    let t = needy::poem::text(sys_text, &id, needy::settings::current_lang());
                    for _ in 0..count {
                        push_jine_msg(
                            &mut g,
                            &mut jine_msgs,
                            &mut jine_births,
                            &mut jine_part,
                            part,
                            true,
                            t.clone(),
                        );
                    }
                    if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") {
                        g.windows.new_window("Jine", false);
                    }
                }
                Some(needy::ending_script::Cue::Prompt(o)) => pb_prompt = o,
                Some(needy::ending_script::Cue::Bgm { id, looped }) => want_bgm = Some((id, looped)),
                Some(needy::ending_script::Cue::Se(id)) => want_se.push(id),

                Some(needy::ending_script::Cue::StopSe(id)) => want_stop_type.push(id),
                Some(needy::ending_script::Cue::StopAudio) => want_stop = true,
                Some(needy::ending_script::Cue::StopAll) => want_stop_all = true,

                Some(needy::ending_script::Cue::LoveOut) => {
                    love_start = Some(get_time());
                    love_next = get_time();
                    love_drawn = 0;
                    love_texts.clear();
                }

                Some(needy::ending_script::Cue::NowEnding(n)) if n == "Ending_Sucide" => {
                    for cut in ["ShortCutParent", "HakkyoShortCutParent", "LoginShortCut"] {
                        scene::set_alpha(&mut roots, cut, 0.0);
                    }
                    hits = scene::shortcuts_ex(&roots, start_open);
                    list = scene::draw_list_ex(&roots, Some(&only), start_open);
                }

                Some(needy::ending_script::Cue::Call(m)) if m == "startCast" => {
                    g.windows.close_app("Bank");
                    want_bgm = Some(("BGM_event_emo".into(), true));
                    meta_prepare_scene(&mut roots);
                    scene::set_active(&mut roots, "EndingCover", true);
                    scene::set_active(&mut roots, "castwindow", true);
                    scene::set_active(&mut roots, "jimaku", true);
                    scene::set_active(&mut roots, "meta", false);
                    scene::set_active(&mut roots, "chotenchanbody", true);
                    scene::set_scale(&mut roots, "chotenchanbody", 1.0, 1.0);
                    meta = Some(needy::ending_script::MetaScene::new());
                    for it in scene::draw_list(&roots, Some("EndingCover"))
                        .into_iter()
                        .chain(scene::draw_list(&roots, Some("MetaCanvas")))
                    {
                        if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                            ensure_tex(&mut tex, &sp.png).await;
                        }
                    }
                    list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    hits = scene::shortcuts_ex(&roots, start_open);
                    started_meta = true;
                    if std::env::var("NEEDY_CUE_LOG").is_ok() {
                        eprintln!("META startCast");
                    }
                }
                _ => {}
            }
        }
        if pb.awaiting_choice().is_some() {
            opts_now = pb_prompt.iter().map(|o| format!("\u{1}line:{o}")).collect();
            if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") {
                g.windows.new_window("Jine", false);
            }
            if let Some(i) = forced_pick {
                pb_pick = Some(i);
            }
            if pb_pick.is_some() {
                click = None;
            }
        }
        if let Some(i) = pb_pick {
            pb.choose(&g, i);
        }
        for e in pb.take_events() {
            enq(&mut runner, &mut ending_q, &e);
        }

        if pb.finished() {
            if pb.class() == "Ending_Completed_Day30" {
                g.desktop_history.jine.clone_from(&jine_msgs);
                g.desktop_history.tweets.clone_from(&timeline.tweets);
                if let Ok(()) = boot_slots.save_day(&g, boot_slot, 30) {
                    settings.adieu = true;
                    let _ = settings.save(&settings_path);
                }
            }
            playback = None;
            if !started_meta {
                want_stop_all = true;
                status_line = "концовка окончена".into();
            }

            if g.flags.now_ending_name.as_deref() == Some("NetShut") {
                shader_active.clear();
                shader_w = 0.0;
                shader_tween = None;
                shader_fade_out = false;
            }
        }

        if playback.is_none() && g.flags.now_ending_name.as_deref() == Some("Sucide") {
            scene::set_active(&mut roots, "liveend", true);
            hits = scene::shortcuts_ex(&roots, start_open);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }
    }
}
