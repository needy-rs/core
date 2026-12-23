if let Some(scr) = ending_screen.as_mut() {
    tips.hide("ending screen");
    effect = None;
    let k = view.k;
    let (mut items, _) = scene::ending_screen_items_at(&prefabs, &scr.id, &settings.mita_end, get_time() - scr.t0);
    if ADAPTIVE {
        if let Some(bg) = items.iter_mut().find(|i| i.path == "EndingBlue") {
            bg.rect = screen_rect(view);
        }
    }
    ensure_item_tex(&items, &mut tex).await;
    draw_items(&items, &tex, k);

    let stand_click = frame == 30 && std::env::var("NEEDY_ENDING_CLICK").is_ok();
    if (stand_click || (pointer_press.is_some() && !stand_ui)) && scr.begin_exit(get_time()) {


        audio.stop_all();
        if scr.jisatu {

            runner.enqueue("Event_Rentan_Comeback");
            ending_screen = None;
            status_line = "концовка-обманка: день продолжается".into();
        }
    } else if let Some(bios) = scr.exit_to_bios(get_time(), &settings.unlocked_zip) {
            if !bios {

                ending_screen = None;
                omake = Some(OmakeState::new(None));
                status_line = "галерея: ChooseZip".into();
            } else {
            g = Game::new();
            reset_wrist!(g);
            runner = Runner::new();
            ending_q.clear();
            playback = None;
            ending_screen = None;
            needy = None;
            needy_prompt = None;
            live_s = None;
            timeline = needy::poketter::Timeline::default();
            jine_msgs.clear(); jine_births.clear();
            jine_opts.clear();
            tekitou = needy::jine::Tekitouhenji::new();
            poke_state.clear();
            poke_feeds.clear();
            poke_fresh.clear();
            fx_queue.clear();
            daypass = None;
            last_day = -1;
            last_part = -1;
            result_view.clear();
            result_posts = Default::default();
            start_open = false;
            (boot_menu, boot_info) = needy::boot::start(&settings, &saves_dir);
            boot_dm = None;
            boot_dd_open = false;
            boot_stage = 0;
            boot_frames = 0;
            boot_sound_stage = u8::MAX;
            status_line = "концовка: BiosToLoad".into();
            }
    }
    set_default_camera();
    reset_scissor();
    if !ADAPTIVE { draw_letterbox(view); }
    frame += 1;
    if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
    finish_frame(&mut tex, &audio, clips.len());
    next_frame().await;
    continue;
}
