{
    want_stop = true;
    want_se.push("SE_command_execute".into());
    let p: Vec<&str> = r.split(':').collect();
    if let Some((slot, saved)) = taskbar_intro(&p) {
        include!("reset_slot.rs");
        g = Game::new();
        boot_slot = slot;
        runner = Runner::new();
        horror_water = false;
        reset_wrist!(g);
        last_saved_day = saved;
        reset_jine_conversation(&mut jine_msgs, &mut jine_births, &mut jine_opts, &mut jine_part, &mut jine_scroll);
        tekitou = needy::jine::Tekitouhenji::new();
        timeline = Default::default();
        live_s = None;
        live_comments.clear();
        daypass = None;
        yearspass = None;
        shader_active.clear();
        shader_tween = None;
        shader_w = 0.0;
        shader_fade_out = false;
        last_day = -1;
        last_part = -1;
        basic_opened = false;
        load_entry = false;
        just_loaded = false;
        status_line = format!("новая игра в слоте {slot}");
    } else if let ["load", n, d] = p.as_slice() {
        if let (Ok(n), Ok(d)) = (n.parse::<u32>(), d.parse::<u32>()) {
            match boot_slots.load_file(&needy::boot::Slots::file_name(n, d)) {
                Ok(loaded) => {
                    include!("reset_slot.rs");
                    g = loaded; boot_slot = n; runner = Runner::new(); horror_water = false;
                    reset_wrist!(g);
                    last_saved_day = g.status.get(StatusType::DayIndex);

                    reset_jine_conversation(&mut jine_msgs, &mut jine_births, &mut jine_opts, &mut jine_part, &mut jine_scroll);
                    tekitou = needy::jine::Tekitouhenji::new();
                    jine_shown = None; jine_since = now_ms; jine_len = 0;
                    restore_history(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, &mut timeline);
                    timeline.restore_localized(g.status.get(StatusType::DayIndex), &tweets_t, &krep_t, needy::settings::current_lang(), &mut roll);
                    live_s = None; live_comments.clear();
                    daypass = None; yearspass = None;
                    shader_active.clear(); shader_tween = None; shader_w = 0.0; shader_fade_out = false;
                    last_day = -1; last_part = -1;

                    let c = load_scene_windows(&mut g, &mut roll);
                    if g.wrist_event_pending() {
                        g.windows.new_window("Darkness", false);
                        g.windows.uncloseable("Darkness");
                    }
                    ame.set_base(&clips, c, now_s);
                    basic_opened = true;
                    load_entry = false;
                    just_loaded = true;
                    status_line = format!("загружено Data{n}_Day{d}");
                }
                Err(e) => {
                    status_line = format!("ошибка загрузки Data{n}_Day{d}: {e}");
                    eprintln!("{status_line}");
                }
            }
        }
    }
}
