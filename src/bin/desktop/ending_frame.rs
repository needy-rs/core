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
        if bios {
            include!("reset_bios.rs");
            status_line = "концовка: BiosToLoad".into();
        } else {
            ending_screen = None;
            omake = Some(OmakeState::new(None));
            status_line = "галерея: ChooseZip".into();
        }
    }
    set_default_camera();
    reset_scissor();
    if !ADAPTIVE {
        draw_letterbox(view);
    }
    frame += 1;
    if let Some(p) = shot.as_deref() {
        if frame == shot_frame {
            get_screen_data().export_png(p);
            break;
        }
    }
    finish_frame(&mut tex, &audio, clips.len());
    next_frame().await;
    continue;
}
