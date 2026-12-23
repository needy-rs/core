if let Some(scr) = ending_screen.as_mut() {
    tips.hide("ending screen");
    effect = None;
    let k = view.k;
    let (mut items, blocks) = scene::ending_screen_items_at(&prefabs, &scr.id, &settings.mita_end, get_time() - scr.t0);
    if ADAPTIVE {
        if let Some(bg) = items.iter_mut().find(|i| i.path == "EndingBlue") {
            bg.rect = screen_rect(view);
        }
    }
    ensure_item_tex(&items, &mut tex).await;
    draw_items(&items, &tex, k);

    let (mx, my) = mouse_position();
    let pt = view.to_canvas(mx, my);
    if let Some(b) = blocks.iter().find(|b| b.id != scr.id && pt.0 >= b.rect.x && pt.0 <= b.rect.x + b.rect.w && pt.1 >= b.rect.y && pt.1 <= b.rect.y + b.rect.h) {
        let t = needy::master::ending();
        let lang = needy::settings::current_lang();
        let name = needy::endings::title(&t, &b.id, lang).unwrap_or_default();
        let js = t.find(&b.id).map(|r| needy::stream::body_with(r, "Jisseki", lang).to_string()).unwrap_or_default();
        let label = if js.is_empty() || js == "N/A" { name } else { format!("{name}\n{js}") };
        let lines: Vec<&str> = label.lines().collect();
        let bw = lines.iter().map(|l| needy::ui::text_width(l, 18.0)).fold(0.0_f32, f32::max) * k + 16.0;
        let bh = (lines.len() as f32 * 22.0 + 10.0) * k;
        let bx = (mx - view.ox + 12.0).min(CANVAS_W * k - bw).max(-view.ox);
        let by = (my - view.oy - bh - 8.0).max(-view.oy);
        draw_rectangle(bx, by, bw, bh, Color::new(0.0, 0.0, 0.1, 0.92));
        for (i, l) in lines.iter().enumerate() { text(l, bx + 8.0, by + (22.0 + i as f32 * 22.0) * k, 18.0 * k, WHITE); }
    }


    let stand_click = frame == 30 && std::env::var("NEEDY_ENDING_CLICK").is_ok();
    if (stand_click || (pointer_press.is_some() && !stand_ui)) && scr.clicked.is_none() && (stand_click || get_time() - scr.t0 > 0.4) {
        scr.clicked = Some(get_time());


        audio.stop_all();
        if scr.jisatu {

            runner.enqueue("Event_Rentan_Comeback");
            ending_screen = None;
            status_line = "концовка-обманка: день продолжается".into();
        }
    } else if let Some(t) = scr.clicked {

        if get_time() - t > 1.4 {
            let mut zips: Vec<i32> = settings.unlocked_zip.clone();
            zips.sort();
            zips.dedup();
            if zips.len() < 30 {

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
