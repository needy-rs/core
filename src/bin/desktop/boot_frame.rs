if boot_stage < 3 {
    if boot_stage == 0 && clock < app_load_started + f64::from(needy::boot::COLD_BOOT_MS) / 1000.0 {
        next_frame().await;
        continue;
    }
    let k = view.k;
    boot_frames += 1;
    let mut roots_b = bios_template.get_or_insert_with(scene::bios_scene).clone();
    let mut click_b = pointer_press;
    let only = ["Bios", "Splash", "Login"][boot_stage as usize];

    scene::set_active(
        &mut roots_b,
        "nso",
        needy::settings::current_lang() == needy::stream::Lang::En,
    );

    if boot_sound_stage != boot_stage {
        boot_started = clock;
        hdd_played = false;
    }
    let bt = (clock - boot_started) as f32;
    let elapsed_ms = ((clock - boot_started) * 1000.0) as u32;
    let splash_a = if boot_stage == 1 {
        needy::boot::splash_alpha(elapsed_ms)
    } else {
        1.0
    };
    scene::set_alpha(&mut roots_b, "Splash", splash_a);
    scene::set_alpha(&mut roots_b, "Login", 1.0);
    if boot_stage == 2 {
        scene::set_active(&mut roots_b, "Login", true);
        scene::set_active(&mut roots_b, "WindowParent", false);
        let (c, u, d, w) = if welcome.is_some() {
            (false, false, false, true)
        } else {
            match boot_menu.screen {
                needy::boot::Screen::Caution => (true, false, false, false),
                needy::boot::Screen::ChooseUser => (false, true, false, false),
                needy::boot::Screen::ChooseDay { .. } => (false, false, true, false),
                _ => (false, false, false, true),
            }
        };
        for (n, on) in [("Caution", c), ("ChooseUser", u), ("ChooseDay", d), ("Welcome", w)] {
            scene::set_active(&mut roots_b, n, on);
            scene::set_alpha(&mut roots_b, n, 1.0);
        }
        prepare_login(&mut roots_b, &boot_info, boot_dm.as_ref(), !c);
        if let Some((_, start, new_game)) = welcome {
            prepare_welcome(&mut roots_b, now_ms.saturating_sub(start), new_game);
        }
    }

    if boot_sound_stage != boot_stage {
        boot_sound_stage = boot_stage;
        boot_frames = 0;
        match boot_stage {
            0 => {
                audio.stop_all();
                audio.se(needy::audio::BOOT_SE_PIKO).await
            }
            1 => audio.se(needy::audio::BOOT_SE_BOOT).await,

            _ => {
                audio.stop_by_type(needy::audio::BOOT_SE_BOOT);
                audio.se(needy::audio::BOOT_SE_CAUTION).await;
                audio.bgm(needy::audio::BOOT_BGM_PV, true).await;
            }
        }
    }
    if boot_stage == 0 && !hdd_played && bt >= 1.4 {
        hdd_played = true;
        audio.se(needy::audio::BOOT_SE_HDD).await;
    }
    let mut list_b = scene::draw_list(&roots_b, Some(only));
    if boot_stage == 2
        && matches!(boot_menu.screen, needy::boot::Screen::Caution)
        && needy::settings::current_lang() == needy::stream::Lang::Ru
    {
        panel_fonts_used();
        ensure_font("dinkie7").await;
        ensure_font("caution9").await;
    }

    for it in list_b.iter_mut() {
        if let Kind::Text { text, .. } = &mut it.kind {
            let p = it.path.as_str();
            if boot_stage == 0 && p.ends_with("/booting") {
                *text = needy::boot::bios_text(elapsed_ms).into();
            }
            let id = if p.ends_with("/Caution/WindowBase/Nakami/Text (TMP) (1)") {
                Some("System_caution")
            } else if p.ends_with("/Caution/WindowBase/Nakami/Text (TMP)") {
                Some("System_caution_title")
            } else if p.ends_with("/Caution/WindowBase/Nakami/OK/ButtonText") {
                Some("Dialog_OK")
            } else if p.ends_with("/Caution/WindowBase/Nakami/Cancel/ButtonText") {
                Some("Dialog_Cancell")
            } else {
                None
            };
            if let Some(id) = id {
                if let Some(t) = scene::sys_text(id) {
                    *text = t;
                }
            }
        }
    }
    if let (2, Some(dm), needy::boot::Screen::ChooseDay { slot }) = (boot_stage, boot_dm.as_ref(), boot_menu.screen)
    {
        for it in list_b.iter_mut() {
            if let Kind::Text { text, .. } = &mut it.kind {
                if it.path.ends_with("/datachosen/Text (TMP)") {
                    *text = format!("Data{slot}");
                }
                if it.path.ends_with("/ChooseDay/Back") {
                    *text = "◀".into();
                }
                if it.path.ends_with("/kettei/ButtonText") {
                    if let Some(t) = scene::sys_text(dm.start_label) {
                        *text = t;
                    }
                }
            }

            if it.path.ends_with("/datachosen/Image") {
                if let Kind::Image { sprite, .. } = &mut it.kind {
                    *sprite = Some(scene::SpriteRef {
                        png: if dm.new_account_button {
                            "icon_cho.png".into()
                        } else {
                            "icon_ame.png".into()
                        },
                        rect: None,
                        border: [0.0; 4],
                        pivot: [0.5, 0.5],
                        ppu: 100.0,
                    });
                }
            }
        }
    }
    if boot_stage == 2 {
        let slots = needy::boot::Slots::new(&saves_dir);
        for it in list_b.iter_mut() {
            let p = it.path.as_str();
            let slot = if p.contains("/ChooseUser/data1/") {
                Some(1)
            } else if p.contains("/ChooseUser/data2/") {
                Some(2)
            } else if p.contains("/ChooseUser/data3/") {
                Some(3)
            } else {
                None
            };
            if let Some(n) = slot {
                if p.ends_with("/Image") {
                    if let Kind::Image { sprite, .. } = &mut it.kind {
                        let ten = slots.exists(n, 1);
                        *sprite = Some(scene::SpriteRef {
                            png: if ten {
                                "icon_cho.png".into()
                            } else {
                                "icon_ame.png".into()
                            },
                            rect: None,
                            border: [0.0; 4],
                            pivot: [0.5, 0.5],
                            ppu: 100.0,
                        });
                    }
                }
            }
        }
    }

    if boot_stage == 1 && needy::settings::current_lang() == needy::stream::Lang::En {
        for it in list_b.iter_mut() {
            if it.path.ends_with("/Splash") {
                if let Kind::Image { sprite, .. } = &mut it.kind {
                    *sprite = Some(scene::SpriteRef {
                        png: "bg_boot_en.png".into(),
                        rect: None,
                        border: [0.0; 4],
                        pivot: [0.5, 0.5],
                        ppu: 100.0,
                    });
                }
            }
        }
    }
    for it in &list_b {
        if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
            ensure_tex(&mut tex, &sp.png).await;
        }
    }

    draw_items(&list_b, &tex, k);
    let draw_dropdown = |boot_dd_scroll: &mut f32| {
        if let (2, Some(dm), Some(r)) = (
            boot_stage,
            boot_dm.as_ref(),
            list_b.iter().find(|i| i.path.ends_with("/Dropdown")).map(|i| i.rect),
        ) {
            if boot_dd_open {
                let list = dd_list_rect(r, dm.days.len());
                let (mx, my) = mouse_position();
                let pt = view.to_canvas(mx, my);
                let over = pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= list.y && pt.1 <= r.y + r.h;
                let wheel = if over { mouse_wheel().1 } else { 0.0 };
                *boot_dd_scroll = dd_scroll(*boot_dd_scroll, pointer.delta("Dropdown"), wheel, dm.days.len());
                draw_day_list(r, dm, *boot_dd_scroll, k);
            }
        }
    };
    let scroll_delta = |app: &str, rect| if boot_dd_open { 0.0 } else { scroll_delta(app, rect) };
    if boot_stage == 2 {
        boot_photos.sync(&boot_win);
        boot_motion.sync(&boot_win, clock);
    }
    let mut boot_gal_hover = false;
    if boot_stage == 2 && !matches!(boot_menu.screen, needy::boot::Screen::Caution) {
        let gal = needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang());
        let strip = SRect {
            x: 242.0,
            y: 6.0,
            w: 1436.0,
            h: 124.0,
        };
        let lay = scene::Layout {
            vertical: false,
            pad: [0.0; 4],
            spacing: 8.0,
            align: 4,
            control_w: false,
            control_h: false,
            expand_w: false,
            expand_h: false,
        };
        let slots = scene::layout_slots(&lay, strip, &vec![[32.0, 40.0]; gal.len()]);
        let (mx, my) = mouse_position();
        let (ptx, pty) = view.to_canvas(mx, my);
        let mut tip: Option<String> = None;
        for (e, r) in gal.iter().zip(&slots) {
            let (x, y, w, h) = (r.x * k, (CANVAS_H - r.y - r.h) * k, r.w * k, r.h * k);
            draw_rectangle(x - 2.0 * k, y - 2.0 * k, w + 4.0 * k, h + 4.0 * k, WHITE);
            draw_rectangle(
                x,
                y,
                w,
                h,
                if e.achieved {
                    Color::new(1.0, 1.0, 1.0, 1.0)
                } else {
                    Color::new(0.09, 0.0, 0.996, 1.0)
                },
            );
            if ptx >= r.x && ptx <= r.x + r.w && pty >= r.y && pty <= r.y + r.h {
                tip = Some(format!("{}\n{}", e.name, e.jisseki));
                boot_gal_hover = true;
            }
        }
        if boot_gal_hover
            && boot_win.list().iter().filter(|w| boot_motion.visible(w.id)).any(|w| {
                let rect = window_screen_rect(&titles, &w.app, w.x, w.y, w.w, w.h);
                boot_motion.pose(w.id, rect).rect.contains((ptx, pty))
            })
        {
            tip = None;
            boot_gal_hover = false;
        }
        if let Some(t) = tip {
            let msz = (18.0 * k) as u16;
            let measure = |s: &str| FONT.with(|f| measure_advance(s, f.borrow().as_ref(), msz as f32));
            let mut lines: Vec<String> = vec![];
            for (i, para) in t.lines().enumerate() {
                let w = if i == 0 { 340.0 * k } else { 320.0 * k };
                lines.extend(wrap_measured(para, w, &measure));
            }
            let bw = lines.iter().map(|l| measure(l)).fold(0.0_f32, f32::max) + 16.0;
            let bh = lines.len() as f32 * 22.0 * k + 10.0 * k;
            let (bx, by) = (
                (mx - view.ox + 12.0).min(CANVAS_W * k - bw).max(-view.ox),
                (my - view.oy - bh - 8.0).max(-view.oy),
            );
            draw_rectangle(bx, by, bw, bh, Color::new(0.1, 0.0, 0.15, 0.92));
            for (i, l) in lines.iter().enumerate() {
                text(l, bx + 8.0, by + (22.0 + i as f32 * 22.0) * k, 18.0 * k, WHITE);
            }
        }
    }

    let mut boot_rects = vec![];
    if boot_stage == 2 {
        for win in boot_win.list().iter().filter(|win| boot_motion.visible(win.id)) {
            let app = &win.app;
            let key = win.input_key();
            let pose = boot_motion.pose(win.id, window_screen_rect(&titles, app, win.x, win.y, win.w, win.h));
            let rect = pose.layout;
            let title = titles.get(app).map_or_else(|| app.to_string(), |a| a.title());
            if app == "ControlPanel" && cp.is_none() {
                cp = Some(Cp::from(&settings));
            }
            let pnl = (app == "ControlPanel")
                .then(|| {
                    cp.as_ref().map(|c| scene::PanelView {
                        bgm: c.bgm,
                        se: c.se,
                        lang: c.lang,
                        res: c.res,
                    })
                })
                .flatten();
            if app == "MyPicture" {
                pic_scroll = (pic_scroll - scroll_delta(&key, rect)).max(0.0);
            }
            let pcv = (app == "MyPicture").then(|| pic_view(&settings, pic_open, pic_scroll));
            if app == "ManualHaishin" && win.active && !boot_dd_open {
                input::manual_keys(&mut mh, anim_tick);
            }
            if app == "ManualHaishin" && !boot_dd_open {
                mh.scroll_keys(&pointer);
            }
            let mhv = (app == "ManualHaishin").then(|| mh.view(anim_tick, &clips));
            if mhv.as_ref().is_some_and(|v| mh.typing_sound(&v.subtitle)) {
                audio.se("SE_per").await;
            }
            let scroll = if app == "HintTextAfterEnding" {
                let e = text_scroll.entry(app.clone()).or_default();
                e.0 = (e.0 - scroll_delta(&key, rect)).clamp(0.0, e.1);
                e.0
            } else {
                0.0
            };
            let (mut items, mut hits) = scene::window_layout_dyn(
                &prefabs,
                app,
                &title,
                rect,
                &|_| None,
                &scene::Dyn {
                    scroll,
                    panel: pnl.as_ref(),
                    pics: pcv.as_ref(),
                    manual: mhv.as_ref(),
                    ..Default::default()
                },
            );
            if let Some(v) = &mhv {
                mh.editor.layout(
                    v,
                    &mut items,
                    &mut hits,
                    |area| scroll_delta(&key, area),
                    measure_scene_text,
                );
            }
            if let Some(e) = text_scroll.get_mut(app).filter(|_| app == "HintTextAfterEnding") {
                e.1 = scene::text_page_max_scroll(&items, scroll, &|t, w, sz| {
                    needy::ui::wrap_px(t, w, sz).len().max(1) as f32 * sz * 1.25
                });
            }
            localize_dialog(app, &mut items);
            lastend_buttons(app, &mut items, &mut hits);
            if ADAPTIVE {
                adapt_header(rect, &mut items, &mut hits);
            }
            header_hits(win.closeable, &mut hits);
            for h in hits.iter_mut() {
                if h.action.starts_with("win:") {
                    h.action = format!("{}:{key}", h.action);
                }
            }
            ensure_window_assets(&items, &mut tex).await;
            if app == "ImageViewer" {
                if let Some(png) = boot_photos.png(win.id) {
                    ensure_tex(&mut tex, &png).await;
                }
                boot_photos.layout(win.id, &prefabs, rect, &mut items, &tex, get_time());
            }
            focus_frame(&mut items, win.active);
            pose.apply(&mut items, &mut hits);
            draw_items(&items, &tex, k);
            if !pose.interactive {
                continue;
            }
            let area = pcv
                .as_ref()
                .and_then(|v| input::picture_area(&items, v, &mut pic_scroll));
            let resizable = (win.movable && win.kind == needy::windows::WinKind::Normal)
                .then(|| titles.get(app).is_some_and(|a| a.is2d));
            pointer_input.window_area(&key, pose.rect, &hits, resizable, area);
            #[cfg(target_os = "android")]
            if let Some(bottom) =
                input::field_bottom(view, &hits, mh.selected, macroquad::miniquad::window::dpi_scale())
            {
                if keyboard_bottom != bottom {
                    keyboard_bottom = bottom;
                    input::position_keyboard(bottom);
                }
            }
            boot_rects.push((key, pose.rect, hits, resizable));
        }
    }

    let window_at = |pt: (f32, f32), extended: bool| {
        boot_rects.iter().rev().find_map(|(key, r, hits, resizable)| {
            let inside = r.contains(pt);
            let hit = hits.iter().rfind(|h| inside && h.rect.contains(pt));
            let edge = resizable.and_then(|is2d| {
                if hit.is_some() {
                    return None;
                }
                let sc = if is2d { 0.926 } else { 1.0 };
                let (x, y) = (pt.0 - r.x, pt.1 - r.y);
                let e = needy::windows::Edge::hit(is2d, r.w / sc, r.h / sc, x / sc, y / sc).or_else(|| {
                    if extended && !is2d {
                        needy::windows::Edge::touch_extension(r.w, r.h, x, y)
                    } else {
                        None
                    }
                });
                e.map(|e| (e, is2d))
            });
            (inside || edge.is_some()).then_some((key, hit, edge))
        })
    };
    draw_dropdown(&mut boot_dd_scroll);
    let area = |name: &str| -> Option<SRect> {
        if name == "Dropdown" {
            return list_b.iter().find(|i| i.path.ends_with("/Dropdown")).map(|i| i.rect);
        }
        let mut r: Option<SRect> = None;
        for it in list_b
            .iter()
            .filter(|i| i.path.ends_with(&format!("/{name}")) || i.path.contains(&format!("/{name}/")))
        {
            r = Some(match r {
                None => it.rect,
                Some(a) => {
                    let (x0, y0) = (a.x.min(it.rect.x), a.y.min(it.rect.y));
                    let (x1, y1) = (
                        (a.x + a.w).max(it.rect.x + it.rect.w),
                        (a.y + a.h).max(it.rect.y + it.rect.h),
                    );
                    SRect {
                        x: x0,
                        y: y0,
                        w: x1 - x0,
                        h: y1 - y0,
                    }
                }
            });
        }
        r
    };
    let mut pressed: Option<String> = None;
    if boot_frames % 20 == 0 {
        if let Some(st) = boot_script.pop() {
            pressed = Some(st);
        }
    }
    if let Some(p) = pressed.as_deref().and_then(|p| p.strip_prefix("at:")) {
        let v: Vec<f32> = p.split([';', 'x']).filter_map(|x| x.trim().parse().ok()).collect();
        if let [x, y] = v[..] {
            click_b = Some((x, y));
        }
    }

    if let Some(p) = pressed.as_deref().and_then(|p| p.strip_prefix("cursor:at:")) {
        if let Some(pt) = parse_canvas_point(p) {
            cursor_at = Some(pt);
        }
    }

    if let (Some(st), Some(c)) = (pressed.as_deref().filter(|p| p.starts_with("cp:")), cp.as_mut()) {
        let (act, v) = st
            .split_once('@')
            .map_or((st, 0.0), |(a, v)| (a, v.parse().unwrap_or(0.0)));
        match cp_action(
            act,
            SRect {
                x: 0.0,
                y: 0.0,
                w: 100.0,
                h: 1.0,
            },
            v,
            c,
        ) {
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
                boot_win.close_app("ControlPanel");
                cp = None;
            }
            Some(false) => {
                audio.set_volumes(
                    needy::audio::channel_gain(settings.bgm_volume),
                    needy::audio::channel_gain(settings.se_volume),
                );
                boot_win.close_app("ControlPanel");
                cp = None;
            }
            None => {
                if act == "cp:bgm" || act == "cp:se" {
                    audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                }
            }
        }
    }
    if let Some(st) = pressed.as_deref().filter(|p| p.starts_with("mh:")) {
        if mh.apply_input(st, anim_tick) {
            audio.se("SE_endHaishin").await;
        }
    }
    if let Some(st) = pressed.as_deref().filter(|p| p.starts_with("pic:")) {
        if st.starts_with("pic:folder:") {
            audio.se("SE_piporo").await;
        }
        if let Some(f) = pic_action(st, &mut pic_open, &mut pic_scroll) {
            ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
            boot_photos.open(&mut boot_win, f, false, get_time());
        }
    }
    if boot_stage != 2 || boot_dd_open || welcome.is_some() || click_b.is_some() {
        drag = None;
        resize = None;
    }
    if welcome.is_some() {
        click_b = None;
    }
    let dd_click = dd_take_click(boot_dd_open, &mut click_b);
    if let Some((cx, cy)) = click_b {
        let front = window_at((cx, cy), pointer.extended_resize && pointer.press == click_b);
        if pointer.press == click_b
            && !pointer.accepts_hit(front.and_then(|(_, h, _)| h.map(|h| h.action.as_str())))
        {
            click_b = None;
        } else if let Some((key, _, _)) = front.filter(|(key, _, _)| !boot_win.is_app_active(key)) {
            boot_win.touched(key);
            click_b = None;
        } else if let Some((key, _, Some((edge, is2d)))) = front {
            if let Some(w) = boot_win.get(key) {
                resize = Some((key.clone(), edge, (cx, cy), (w.x, w.y, w.w, w.h), is2d));
            }
            click_b = None;
        } else if let Some((_, Some(h), _)) = front {
            if let Some(key) = h.action.strip_prefix("win:grab:") {
                drag = Some(WindowDrag {
                    app: key.into(),
                    x: cx,
                    y: cy,
                    guiiin: false,
                });
            } else if let Some(app) = h.action.strip_prefix("win:close:") {
                boot_win.close_app(app);
                if app == "ManualHaishin" {
                    audio.bgm("BGM_OP_PV", false).await;
                }
                if app == "ControlPanel" {
                    cp = None;
                    audio.set_volumes(
                        needy::audio::channel_gain(settings.bgm_volume),
                        needy::audio::channel_gain(settings.se_volume),
                    );
                }
            } else if let Some(app) = h.action.strip_prefix("win:min:") {
                boot_win.minify_app(app);
            } else if let Some(app) = h.action.strip_prefix("win:max:") {
                boot_win.toggle_maximize(app);
            } else if h.action.starts_with("mh:") {
                if mh.apply_input(&h.action, anim_tick) {
                    audio.se("SE_endHaishin").await;
                }
                input::focus_field(&h.action);
            } else if h.action.starts_with("pic:") {
                if h.action.starts_with("pic:folder:") {
                    audio.se("SE_piporo").await;
                }
                if let Some(f) = pic_action(&h.action, &mut pic_open, &mut pic_scroll) {
                    ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
                    boot_photos.open(&mut boot_win, f, false, get_time());
                }
            } else if h.action.starts_with("cp:") {
                if let Some(c) = cp.as_mut() {
                    let cx = pointer.slider_start(&mut cp_drag, &h.action, h.rect, cx);
                    match cp_action(&h.action, h.rect, cx, c) {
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
                            boot_win.close_app("ControlPanel");
                            cp = None;
                        }
                        Some(false) => {
                            audio.set_volumes(
                                needy::audio::channel_gain(settings.bgm_volume),
                                needy::audio::channel_gain(settings.se_volume),
                            );
                            boot_win.close_app("ControlPanel");
                            cp = None;
                        }
                        None => {
                            if h.action == "cp:bgm" || h.action == "cp:se" {
                                audio.set_volumes(
                                    needy::audio::channel_gain(c.bgm),
                                    needy::audio::channel_gain(c.se),
                                );
                            }
                        }
                    }
                }
            } else if h.action == "lastend:cancel" {
                boot_win.close_app("LastEnd");
                boot_win.close_app("sayonalastDialog");
            } else if h.action == "lastend:ok" {
                include!("reset_slot.rs");
                g = completed_game();
                reset_wrist!(g);
                boot_slot = 0;
                runner = Runner::new();
                ending_q.clear();
                ending_q.push("Ending_Completed".into());
                boot_stage = 3;
                boot_frames = 0;
                boot_sound_stage = u8::MAX;
                last_day = -1;
                last_part = -1;
                last_saved_day = -1;

                load_entry = false;
                basic_opened = false;
                boot_dm = None;
                boot_dd_open = false;
                status_line = "LastEnd: новая игра".into();
            }
            click_b = None;
        } else if front.is_some() {
            click_b = None;
        }
    }
    let hit = |name: &str| -> bool {
        area(name).is_some_and(|r| {
            click_b.is_some_and(|(cx, cy)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
        })
    };
    match boot_stage {
        0 | 1 => {
            if needy::boot::boot_sequence_done(boot_stage, elapsed_ms, click_b.is_some(), clock >= app_loaded_at) {
                boot_stage += 1;
                boot_frames = 0;
            }
        }
        _ => {
            use needy::boot::{Action, Screen};
            let is = |n: &str| pressed.as_deref() == Some(n) || hit(n);

            if !boot_dd_open && !matches!(boot_menu.screen, Screen::Caution) {
                if boot_info.hint && is("hint") {
                    boot_win.new_window("HintTextAfterEnding", false);
                }
                for (btn, app) in [
                    ("button_setting", "ControlPanel"),
                    ("button_picture", "MyPicture"),
                    ("button_livestream_generator", "ManualHaishin"),
                ] {
                    if is(btn) {
                        if app == "ManualHaishin" {
                            audio.stop();
                        }
                        boot_win.new_window(app, false);
                    }
                }
            }
            let mut act: Option<Action> = None;
            match boot_menu.screen {
                Screen::Caution => {
                    if is("OK") {
                        audio.stop_by_type(needy::audio::BOOT_SE_HDD);
                        audio.se("SE_piporo").await;
                        boot_menu.accept();
                    }
                    if is("Cancel") {
                        audio.se("SE_piporo").await;
                        act = boot_menu.cancel();
                    }
                }
                Screen::ChooseUser => {
                    if is("data0") && boot_info.data0_visible {
                        boot_win.new_window("LastEnd", false);
                    }
                    for slot in 1..=3u32 {
                        if is(&format!("data{slot}")) {
                            audio.se("SE_piporo").await;
                            boot_dm = boot_menu.choose_slot(slot);
                        }
                    }
                }
                Screen::ChooseDay { .. } => {
                    let mut dd_used = boot_dd_open;

                    if let (Some(dm), Some(r)) = (boot_dm.as_ref(), area("Dropdown")) {
                        let list = dd_list_rect(r, dm.days.len());
                        if boot_dd_open {
                            if let Some(pt) = dd_click {
                                if let Some(d) = dd_day_at(&dm.days, boot_dd_scroll, r, pt) {
                                    boot_dm = boot_menu.choose_day(d);
                                }
                                boot_dd_open = false;
                                boot_dd_scroll = 0.0;
                            }
                        } else if is("Dropdown") {
                            boot_dd_open = true;
                            dd_used = true;
                            let idx = dm.days.iter().position(|d| *d == dm.chosen).unwrap_or(0);
                            boot_dd_scroll = dd_scroll_to_show(idx, dm.days.len());
                        }
                        if boot_dd_open {
                            pointer_input.list(playable, "DropdownBackdrop");
                            pointer_input.list(list, "Dropdown");
                        }
                    }
                    if !dd_used && is("kettei") {
                        act = boot_menu.press_start();
                    }

                    if !dd_used && is("tensei") && boot_dm.as_ref().is_some_and(|m| m.new_account_button) {
                        act = boot_menu.press_new_account();
                    }
                    if !dd_used && is("Back") {
                        audio.se("SE_piporo").await;
                        boot_menu.back();
                        boot_dd_open = false;
                    }
                }
                _ => {}
            }
            match act {
                Some(a @ Action::NewGame { .. }) | Some(a @ Action::Resume { .. }) => {
                    audio.stop();
                    audio.se("SE_command_execute").await;
                    let new_game = matches!(a, Action::NewGame { .. });
                    ensure_tex(&mut tex, "icon_cho.png").await;
                    welcome = Some((a, (get_time() * 1000.0) as u64, new_game));
                }
                Some(Action::Quit) => break,
                None => {}
            }
        }
    }

    if let Some((a, t0, new_game)) = welcome.clone() {
        if now_ms.saturating_sub(t0) >= welcome_duration(new_game) {
            welcome = None;
            match a {
                Action::NewGame { slot } => {
                    include!("reset_slot.rs");
                    g = Game::new();
                    reset_wrist!(g);
                    runner = Runner::new();
                    last_day = -1;
                    last_part = -1;
                    just_loaded = false;
                    boot_slot = slot;
                    load_entry = false;

                    basic_opened = false;
                    last_saved_day = -1;
                    boot_stage = 3;
                }
                Action::Resume { slot, file } => {
                    boot_slot = slot;
                    match boot_slots.load_file(&file) {
                        Ok(loaded) => {
                            include!("reset_slot.rs");
                            g = loaded;
                            reset_wrist!(g);
                            runner = Runner::new();
                            restore_history(
                                &mut g,
                                &mut jine_msgs,
                                &mut jine_births,
                                &mut jine_part,
                                &mut timeline,
                            );
                            timeline.restore_localized(
                                g.status.get(StatusType::DayIndex),
                                &tweets_t,
                                &krep_t,
                                needy::settings::current_lang(),
                                &mut roll,
                            );
                            just_loaded = true;
                            last_saved_day = g.status.get(StatusType::DayIndex);
                            last_day = -1;
                            last_part = -1;
                            if let Some(b) = needy::audio::mainloop_bgm(
                                g.status.get(StatusType::DayIndex),
                                g.status.get(StatusType::Follower),
                                g.flags.is_horror,
                            ) {
                                want_bgm = Some((b.to_string(), true));
                            }
                            if slot == 0 {
                                g.flags.now_ending = true;
                                g.flags.ending_completed = true;
                                g.flags.now_ending_name = Some("Completed".into());
                            }
                            load_entry = true;
                            basic_opened = false;
                            boot_stage = 3;
                        }
                        Err(e) => {
                            eprintln!("не удалось загрузить {file}: {e}");
                            status_line = format!("не удалось загрузить {file}: {e}");
                            let mut m = needy::boot::start(&settings, &saves_dir).0;
                            m.accept();
                            boot_dm = if (1..=3).contains(&slot) {
                                m.choose_slot(slot)
                            } else {
                                None
                            };
                            boot_menu = m;
                            boot_dd_open = false;
                            boot_stage = 2;
                            boot_frames = 0;
                            boot_sound_stage = u8::MAX;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    for snd in boot_win.take_sounds() {
        audio.se(snd).await;
    }
    if mh.sync_settings(&mut settings) {
        let _ = settings.save(&settings_path);
    }
    if let Some((cx, cy)) = drag_point.filter(|_| boot_stage == 2 && !boot_dd_open && welcome.is_none()) {
        if let Some(d) = drag.as_mut().filter(|d| boot_win.is_app_active(&d.app)) {
            if d.update(&mut boot_win, &titles, (cx, cy)) {
                audio.se(DRAG_START).await;
            }
        }
        if let Some((key, edge, (sx, sy), orig, is2d)) = resize.as_ref().filter(|r| boot_win.is_app_active(&r.0)) {
            let sc = if *is2d { 0.926 } else { 1.0 };
            boot_win.resize_window(key, *orig, *edge, (cx - sx) / sc, (cy - sy) / sc, *is2d);
        }
    } else {
        if drag.take().is_some_and(|d| d.guiiin) {
            audio.stop_by_type(DRAG_START);
            audio.se(DRAG_RELEASE).await;
        }
        resize = None;
    }

    set_default_camera();
    reset_scissor();
    draw_letterbox(view);
    if boot_stage >= 2 && welcome.is_none() {
        if !boot_cursor_shown {
            boot_cursor_shown = true;
            boot_center = 1;
        }
        let pt = cursor_at.unwrap_or_else(|| {
            let (mx, my) = mouse_position();
            view.to_canvas(mx, my)
        });
        let inside = |r: SRect| pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= r.y && pt.1 <= r.y + r.h;
        let front = window_at(pt, false);
        let (over_click, edge) = if boot_dd_open {
            (
                area("Dropdown").is_some_and(|r| {
                    inside(r)
                        || boot_dm
                            .as_ref()
                            .is_some_and(|dm| inside(dd_list_rect(r, dm.days.len())))
                }),
                None,
            )
        } else if let Some((_, hit, edge)) = front {
            (hit.is_some(), edge.map(|e| e.0))
        } else {
            let buttons = [
                "OK",
                "Cancel",
                "data0",
                "data1",
                "data2",
                "data3",
                "Dropdown",
                "kettei",
                "tensei",
                "Back",
                "hint",
                "button_setting",
                "button_picture",
                "button_livestream_generator",
            ];
            (
                boot_gal_hover || buttons.iter().any(|n| area(n).is_some_and(inside)),
                None,
            )
        };
        let edge = resize.as_ref().map(|r| r.1).or(edge);
        let kind = cursor::pick(cursor::Hover {
            over_clickable: over_click,
            edge,
            waiting: false,
            denied: false,
        });

        let at = if boot_center > 0 {
            boot_center -= 1;
            view.to_screen(CANVAS_W * 0.5, CANVAS_H * 0.5)
        } else {
            view.to_screen(pt.0, pt.1)
        };
        if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() {
            eprintln!("CURSOR {kind:?} canvas={pt:?} click={over_click}");
        }
        draw_cursor(&cursor_tex, kind, at);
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
