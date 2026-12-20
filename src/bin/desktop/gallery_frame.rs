if let Some(om) = omake.as_mut() {
    let k = view.k;

    if let Some(z) = om.open {
        let pics = scene::omake_pics(z);
        if om.revealed < pics.len() {
            if get_time() >= om.next_reveal {
                om.revealed += 1;
                om.next_reveal = get_time() + 0.12;
                audio.se("SE_tweet_load").await;
            }
        } else if !om.finished_open {
            om.finished_open = true;
            om.show_continue = true;
            if !settings.unlocked_zip.contains(&(z as i32)) { settings.unlocked_zip.push(z as i32); }
            for (_, f) in &pics { settings.add_image(f); }
            let _ = settings.save(&settings_path);
        }
    }
    let (mut items, mut hits) = scene::omake_items(&prefabs, om.open, om.revealed, om.show_continue, &settings.unlocked_zip);
    if let Some(z) = om.open {
        if let Some(area) = items.iter().find(|i| i.path.ends_with("/Contents/Nakami")).map(|i| i.rect) {
            let mut pics = scene::omake_pics(z);
            pics.truncate(om.revealed);
            let delta = if viewer.is_none() { scroll_delta("Omake", area) } else { 0.0 };
            pointer_input.gallery(area, delta, &pics, &mut items, &mut hits);
        }
    } else {
        pointer_input.reset_gallery();
    }
    if ADAPTIVE {
        if let Some(panel) = items.iter_mut().find(|i| i.path == "omake/panel") { panel.rect = screen_rect(view); }
    }
    ensure_item_tex(&items, &mut tex).await;
    draw_items(&items, &tex, k);
    let (mx, my) = mouse_position();

    let mut pt = pointer_press.or(cursor_at).unwrap_or_else(|| view.to_canvas(mx, my));
    let mut clicked = pointer_press.is_some() && !stand_ui;

    if (frame == 10 && std::env::var("NEEDY_OMAKE_CLICK").is_ok()) || (frame == 150 && std::env::var("NEEDY_OMAKE_CLICK2").is_ok()) {
        let v = if frame == 10 { std::env::var("NEEDY_OMAKE_CLICK").unwrap_or_default() } else { std::env::var("NEEDY_OMAKE_CLICK2").unwrap_or_default() };
        if let Some(p) = parse_canvas_point(&v) { pt = p; clicked = true; }
    }
    if let Some(photo) = &viewer {
        let file = &photo.file;
        ensure_tex(&mut tex, &format!("pics/{file}.png")).await;
        draw_viewer(&tex, photo);
        if clicked { viewer = None; }
    } else if clicked {
        let hit = hits.iter().rev().find(|h| pt.0 >= h.rect.x && pt.0 <= h.rect.x + h.rect.w && pt.1 >= h.rect.y && pt.1 <= h.rect.y + h.rect.h).map(|h| h.action.clone());
        if let Some(act) = hit {
            if let Some(n) = act.strip_prefix("omake:zip:").and_then(|v| v.parse::<usize>().ok()) {

                audio.se("SE_piporo").await;
                om.open = Some(n);
                om.revealed = 0;
                om.next_reveal = get_time();
                om.show_continue = false;
                om.finished_open = false;
            } else if let Some(f) = act.strip_prefix("omake:pic:") {
                viewer = Some(PictureViewer::instant(f));
            } else if act == "omake:continue" {
                pointer_input.reset_gallery();

                g = Game::new();
                reset_wrist!(g);
                runner = Runner::new();
                ending_q.clear();
                playback = None;
                omake = None;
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
                status_line = "галерея: BiosToLoad".into();
            }
        }
    }


    set_default_camera();
    reset_scissor();
    if !ADAPTIVE { draw_letterbox(view); }
    let kind = gallery_cursor(&hits, viewer.is_some(), pt);
    if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} omake"); }
    draw_cursor(&cursor_tex, kind, view.to_screen(pt.0, pt.1));
    frame += 1;
    if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
    finish_frame(&mut tex, &audio, clips.len());
    next_frame().await;
    continue;
}
