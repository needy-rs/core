{
    for (wi, (app, pose, tag, win_kind, active, id, key)) in wl.iter().enumerate() {
        let rect = pose.layout;
        let title = titles.get(app).map_or_else(|| app.to_string(), |a| a.title());
        let poke_clip = if matches!(
            app.as_str(),
            "Poketter" | "Result" | "App_Ending_Grand" | "App_Ending_Netshut"
        ) {
            let empty = scene::PokeView::default();
            let (items, _) = scene::window_layout_dyn(
                &prefabs,
                app,
                &title,
                rect,
                &|_| None,
                &scene::Dyn {
                    poke: Some(&empty),
                    win_kind: Some(*win_kind),
                    ..Default::default()
                },
            );
            items.iter().find(|i| i.path == "poke").map(|i| i.rect)
        } else {
            None
        };

        let tooltips_off = *win_kind == needy::windows::WinKind::NoInteractive
            || app == "TaskManager" && g.flags.now_ending_name.as_deref() == Some("Ideon");
        let hovered = topmost_hover == Some(wi) && !tooltips_off && rect.contains(hover_point);
        if hovered {
            if let Some((_, hs)) = prev_win_hits.iter().find(|(r, _)| {
                (r.x - rect.x).abs() < 0.5
                    && (r.y - rect.y).abs() < 0.5
                    && (r.w - rect.w).abs() < 0.5
                    && (r.h - rect.h).abs() < 0.5
            }) {
                if let Some(h) = hs.iter().rev().find(|h| {
                    h.action.starts_with("chipstatus:")
                        && hover_point.0 >= h.rect.x
                        && hover_point.0 <= h.rect.x + h.rect.w
                        && hover_point.1 >= h.rect.y
                        && hover_point.1 <= h.rect.y + h.rect.h
                }) {
                    let mut it = h.action.split(':').skip(1);
                    let alpha = it.next().unwrap_or_default();
                    let level = it.next().and_then(|l| l.parse().ok()).unwrap_or(0);
                    if let Some(tip) = chip_tooltip(&g, alpha, level) {
                        hover_status = Some(tip);
                        hover_status_right = hover_point.0 > CANVAS_W / 2.0;
                    }
                }
            }
        }
        let sv = (app == "Broadcast" || dark_cast && app == "LiveDark").then(|| {
            let watcher = live_s
                .as_ref()
                .map_or((g.status.get(StatusType::Follower) / 5).max(192), |s| s.watcher);

            let (jimaku, jimaku_plate) = if live_s.is_some() && !live_jimaku.is_empty() {
                let measure =
                    |s: &str, size: f32| FONT.with(|f| measure_advance(s, f.borrow().as_ref(), size * k) / k);
                let (_, plate) = scene::jimaku_layout(&live_jimaku, &measure);
                let visible: String = live_jimaku.chars().take(live_jimaku_shown).collect();
                let shown = if visible.is_empty() {
                    String::new()
                } else {
                    scene::wrap_measure(&scene::jimaku_display(&visible), scene::JIMAKU_TEXT_W, 24.0, &measure)
                        .join("\n")
                };
                (shown, Some(plate))
            } else {
                (String::new(), None)
            };
            scene::StreamView {
                title: live_title.clone(),
                anti: live_s.as_ref().and_then(|s| s.anti.clone()),
                speed_tint: live_speed_flash.map_or(0.0, |start: f32| {
                    let age = now_s - start;
                    if (0.0..4.0).contains(&age) {
                        age.fract()
                    } else {
                        0.0
                    }
                }),
                detail: scene::live_detail_for(
                    watcher,
                    g.status.get(StatusType::DayIndex),
                    g.flags.now_ending_name.as_deref() == Some("Meta"),
                ),
                jimaku,
                jimaku_plate,
                comments: live_comments.clone(),
                deletion_tints: live_deletions
                    .iter()
                    .map(|(id, at)| (*id, live::comment_delete_tint(now_s - at)))
                    .collect(),

                read_comments: live_s.as_ref().map_or_else(Vec::new, |s| {
                    s.read_list
                        .iter()
                        .map(|c| scene::StreamComment {
                            id: c.id,
                            text: c.text.clone(),
                            clickable: false,
                            pickable: false,
                            bg: None,
                            height: live::slot_height(&c.text, false),
                            deleted: false,
                        })
                        .collect()
                }),
                hover: live_hover,
                scroll: live_scroll,

                ame_frame: if live_end_card {
                    None
                } else {
                    clips.get(&ten_clip).map(|c| c.frame_at(now_s - ten_t0).to_string())
                },
                bg: {
                    let al = g.flags.alpha.clone().unwrap_or_default();
                    Some(live::stream_background(
                        g.status.get(StatusType::Follower),
                        g.status.get(StatusType::DayIndex),
                        &al,
                        g.flags.alpha_level,
                        g.flags.now_ending_name.as_deref(),
                        g.flags.is_horror,
                    ))
                },
                no_chair: {
                    let al = g.flags.alpha.clone().unwrap_or_default();
                    live::stream_no_chair(g.status.get(StatusType::DayIndex), &al, g.flags.alpha_level)
                },
                speed: live_s.as_ref().map_or(settings.haishin_speed, |s| s.speed),
                speed_locked: live_s.as_ref().is_some_and(|s| s.speed_locked),
                paused: live_hover.is_some(),
                start_read: live_s.as_ref().is_some_and(|s| s.is_start_read),
                uncontrollable: live_s.as_ref().is_some_and(|s| s.uncontrollable || s.is_oiwai),
                progress: if g.flags.now_ending_name.as_deref() == Some("Meta") {
                    0.0
                } else {
                    live_s.as_ref().map_or(0.0, |s| s.progress())
                },
                end_card: live_end_card,
            }
        });
        let egosa_ms = (app == "EgosaResult").then(|| {
            let start = egosa_start.get_or_insert_with(|| {
                want_se.push("SE_yokan".into());
                now_ms
            });
            now_ms.saturating_sub(*start)
        });
        if egosa_ms.is_some_and(|ms| ms >= needy::egosa::SEARCH_MS) && !egosa_ready {
            let last = g
                .day_action_history
                .iter()
                .rev()
                .find(|s| s.contains('_'))
                .map(String::as_str);
            let ectx = needy::egosa::EgosaCtx {
                followers: g.status.get(StatusType::Follower),
                day: g.status.get(StatusType::DayIndex),
                day_part: g.status.get(StatusType::DayPart),
                horror: g.flags.is_horror,
                last_haishin_cmd: last,
                hint_pr5: std::mem::take(&mut egosa_pr5),
            };
            (egosa_page, egosa_icons) =
                needy::egosa::page_with_icons(&egosa_t, needy::settings::current_lang(), &ectx, &mut roll);
            egosa_ready = true;
            want_se.push("SE_tweet_kusorep".into());
        }
        let el: Option<&[String]> = (app == "EgosaResult").then_some(egosa_page.as_slice());
        let pv = (app == "Result" || app == "Poketter").then(|| {
            let acct = |omote: bool| {
                scene::sys_text(if omote { "Account_Omote" } else { "Account_Ura_Name" }).unwrap_or_default()
            };

            let entries: Vec<(String, bool)> = if app == "Result" {
                result_view.entries.clone()
            } else {
                timeline.tweets.iter().map(|t| (t.id.clone(), t.omote)).collect()
            };
            let posts = if app == "Result" {
                &result_view.posts.tweets
            } else {
                &timeline.tweets
            };
            let mk = |t: &needy::poketter::TweetView| pictures::feed_post(t, acct(t.omote));

            let now = get_time();

            let just_opened = !poke_state.contains_key(app);

            let st = poke_feeds.entry(app.clone()).or_default();
            if app == "Poketter" && !st.initialized {
                st.initialized = true;
                for key in &entries {
                    if !st.births.contains_key(key) {
                        st.static_ids.insert(key.clone());
                    }
                }
            }

            if app == "Poketter"
                && st
                    .advance_cells(
                        app,
                        &entries,
                        posts,
                        now,
                        pointer_press.is_some(),
                        just_opened,
                        frame as u64,
                    )
                    .is_some()
            {
                want_se.push("SE_tweet_load".into());
            }
            let mut tweets: Vec<scene::PokeTweet> = vec![];
            let mut anims: Vec<scene::CellAnim> = vec![];
            for (index, (id, omote)) in entries.iter().enumerate() {
                let key = (id.clone(), *omote);
                let age = if let Some(b) = st.births.get(&key) {
                    Some((now - b) as f32 + st.reading_skips.get(&key).copied().unwrap_or(0.0))
                } else if st.static_ids.contains(&key) {
                    None
                } else {
                    continue;
                };
                let post = posts.get(index);
                let Some(t) = post.map(mk) else { continue };
                if app == "Poketter" && !pictures::feed_cell_visible(&t, age.is_some()) {
                    continue;
                }
                anims.push(match age {
                    Some(a) => scene::CellAnim::at(a, scene::poke_text_len(&t.text), t.replies.len()),
                    None => scene::CellAnim::default(),
                });
                tweets.push(t);
            }

            if app == "Result" && tweets.is_empty() && result_view.entries.is_empty() {
                tweets = timeline.tweets.iter().map(mk).collect();
                anims.clear();
            }

            let e = poke_state.entry(app.clone()).or_default();
            let view = poke_clip.unwrap_or(rect);
            let delta = scroll_delta(app, rect);
            let queue_loading = st.queue.loading() || (app == "Poketter" && poke_fresh.loading());
            let paging = e.update(now, delta, &tweets, view, Some(measure_scene_text), queue_loading);
            let loading = if paging.is_some() || queue_loading {
                clips
                    .get("icon_ loading_poketter2D")
                    .map(|c| c.frame_at(now as f32).to_string())
            } else {
                None
            };
            scene::PokeView {
                tweets,
                day: g.status.get(StatusType::DayIndex),
                scroll: e.scroll,
                extra: e.page,
                clip_bottom: 0.0,
                anims,
                loading,
                loading_bottom: paging == Some(true),
            }
        });
        let stamps_hidden = tutorial_hides_stamps
            || pinojien_reply.is_some()
            || runner.current.as_ref().is_some_and(|a| {
                horror::scripted(&a.event)
                    || a.event == "Event_DateHolic"
                    || (a.event == "Event_Yutabon" && a.finished() && now_ms < event_hold_until)
            });
        let jv = (app == "Jine").then(|| {
            if jine_msgs.len() < jine_len {
                chat_history = ChatHistory::default();
            }
            let area_w = (rect.w - 8.0).max(0.0);
            let area_h = (rect.h - 248.0).max(0.0);
            let delta = scroll_delta(app, rect);
            let old_limit = (jine_content_h - area_h).max(0.0);
            let older = delta > 0.0 && jine_scroll + delta >= old_limit * 0.99;
            let page = chat_history.load_page(&jine_msgs, &jine_births, get_time(), older, &line_t, &mut img_new);
            chat_history.sync_reactions(
                &jine_opts,
                jine_input.is_some(),
                stamps_hidden,
                jine_msgs.len(),
                g.flags.ending_completed,
                now_ms,
                jine_scroll,
                old_limit,
            );
            let content_h = scene::jine_content_height(&page.msgs, area_w);
            let limit = (content_h - area_h).max(0.0);
            if jine_msgs.len() != jine_len {
                jine_scroll = chat_history.receive(
                    &jine_msgs,
                    jine_len,
                    g.flags.ending_completed,
                    now_ms,
                    jine_scroll,
                    old_limit,
                    area_w,
                    content_h,
                );
                jine_len = jine_msgs.len();
            }
            jine_content_h = content_h;
            jine_scroll = chat_history.update(now_ms, jine_scroll, delta).clamp(0.0, limit);
            scene::JineView {
                show_latest: chat_history.show_latest,
                options_age: page.now - jine_options_since,
                stamps_hidden,
                options: jine_opts.clone(),
                input: jine_input.clone(),
                scroll: jine_scroll,
                ..page
            }
        });
        let nv = (app == "NetaChoose").then(|| neta::view(&g.neta, neta_page, neta_chosen));
        if app == "Dinder" && deck.is_none() {
            deck = needy::dinder::Deck::new(needy::dinder::card_files(), &mut roll);
        }
        let kc = needy::keijiban::Ctx {
            followers: g.status.get(StatusType::Follower),
            day: g.status.get(StatusType::DayIndex),
            day_part: g.status.get(StatusType::DayPart),
            horror: g.flags.is_horror,
            ending: g.flags.now_ending_name.as_deref(),
            jien: &g.kitune_jien,
        };
        if app == "Keijiban" && kthread.is_none() {
            kthread =
                needy::keijiban::update_contents(&kc, -1, &sys_text, &kitune_t, needy::settings::current_lang());
        }

        let mini_num =
            (app == "KeijibanMini").then(|| tag.as_deref().and_then(|t| t.parse::<i32>().ok()).unwrap_or(-1));
        if let Some(n) = mini_num {
            if n >= 0 && !kmini.contains_key(&n) {
                if let Some(t) =
                    needy::keijiban::update_contents(&kc, n, &sys_text, &kitune_t, needy::settings::current_lang())
                {
                    kmini.insert(n, t);
                }
            }
        }
        let kv = if app == "Keijiban" {
            kthread.as_ref().map(|t| scene::KeijibanView {
                title: t.title.clone(),
                input: t.input.clone(),
                replies: t
                    .replies
                    .iter()
                    .map(|r| (r.no, r.handle.clone(), r.text.clone()))
                    .collect(),
                read_only: t.read_only,
            })
        } else {
            mini_num.and_then(|n| kmini.get(&n)).map(|t| scene::KeijibanView {
                title: t.title.clone(),
                input: t.input.clone(),
                replies: t
                    .replies
                    .iter()
                    .map(|r| (r.no, r.handle.clone(), r.text.clone()))
                    .collect(),
                read_only: t.read_only,
            })
        };
        let drug = match app.as_str() {
            "PillDypass" => Some("dypass"),
            "PillPuron" | "PillPuron_Horror" => Some("puron"),
            "PillHipron" => Some("hyporon"),
            "PillHappa" => Some("happa"),
            "PillPsyche" => Some("psyche"),
            _ => None,
        };
        let pillv = drug.map(|d| {
            let f = ["namae", "tekiryo", "kounou", "hukusayou", "memo"];
            let g = |kind: &str, c: &str| {
                needy::yakujo::entry(&yakujo_t, kind, c, needy::settings::current_lang()).unwrap_or_default()
            };
            scene::PillView {
                headers: f.map(|c| g("midasi", c)),
                values: f.map(|c| g(d, c)),
            }
        });

        let pill_sheet = horror.sheet(*id, now_ms).or_else(|| {
            pill_tekiryou(app).map(|tekiryou| scene::PillSheetView {
                app: app.as_str(),
                dose: *pill_dose.get(app).unwrap_or(&0),
                tekiryou,
                shake: pill_shake
                    .get(app)
                    .map(|t0| pill_shake_offset((get_time() - t0) as f32))
                    .unwrap_or(0.0),
            })
        });
        let wc_frame = (app == "Webcam")
            .then(|| {
                let clip = if completed_after_out {
                    "stream_ame_out_a"
                } else {
                    &ame.current
                };
                clips.get(clip).map(|c| c.frame_at(now_s - ame.started).to_string())
            })
            .flatten();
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
            pic_scroll = (pic_scroll - scroll_delta(app, rect)).max(0.0);
        }
        let pcv = (app == "MyPicture").then(|| pic_view(&settings, pic_open, pic_scroll));
        if app == "ManualHaishin" {
            mh.scroll_keys(&pointer);
        }
        let mhv = (app == "ManualHaishin").then(|| mh.view(anim_tick, &clips));
        if mhv.as_ref().is_some_and(|v| mh.typing_sound(&v.subtitle)) {
            want_se.push("SE_per".into());
        }
        let ldv = (app == "LoadData").then(|| scene::LoadView {
            slots: [1u32, 2, 3].map(|n| {
                let d: Vec<u32> = (1..=30).rev().filter(|d| boot_slots.exists(n, *d)).collect();
                let has1 = d.contains(&1);
                (d, has1)
            }),
        });
        let lgv = (app == "Login").then(|| scene::LoginView {
            text: login_text.clone(),
            caret: anim_tick / 30 % 2 == 0,
        });
        let dv = (app == "Dinder")
            .then(|| deck.as_mut().map(|d| d.frame(now_ms, &mut roll)))
            .flatten();

        let page_scroll = if scene::scrollable_page(app) {
            let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
            e.0 -= scroll_delta(app, rect);
            e.0 = e.0.clamp(0.0, e.1);
            e.0
        } else if app == "App_Ending_Grand" || app == "App_Ending_Netshut" {
            let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
            let view = poke_clip.unwrap_or(rect);
            let max =
                (scene::ending_content_height_measured(&app, view.w, Some(measure_scene_text)) - view.h).max(0.0);
            e.0 -= scroll_delta(app, rect);
            e.0 = e.0.clamp(0.0, max);
            e.0
        } else if app == "EgosaResult" {
            let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
            let max = e.1;
            e.0 -= scroll_delta(app, rect);
            e.0 = e.0.clamp(0.0, max);
            e.0
        } else if app == "Keijiban" {
            let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
            e.0 = (e.0 - scroll_delta(app, rect)).clamp(0.0, e.1);
            e.0.max(0.0)
        } else {
            0.0
        };

        let end_id = g.flags.now_ending_name.as_ref().map(|n| {
            if n.starts_with("Ending_") {
                n.clone()
            } else {
                format!("Ending_{n}")
            }
        });
        let (page_scroll, thread_progress) = match (app.as_str(), thread_start) {
            ("Keijiban", Some(scroll)) => {
                let (from, progress) = scroll.frame(now_ms);
                (from, Some(progress))
            }
            _ => (page_scroll, None),
        };

        let train_pose = train_t0
            .get(app)
            .and_then(|t0| needy::goout::odekake_pose(app, (real_now - t0) as f32));
        let stat = |t: i32| {
            StatusType::from_index(t).map(|ty| {
                (
                    g.status.get(ty),
                    g.status.get_max(ty),
                    sys_text
                        .find(&format!("{ty:?}"))
                        .map_or(String::new(), |r| r.str("BodyJp").to_string()),
                )
            })
        };
        let (mut items, mut hits_w) = scene::window_layout_dyn(
            &prefabs,
            app,
            &title,
            rect,
            &stat,
            &scene::Dyn {
                egosa_ms,
                thread_progress,
                scroll: page_scroll,
                neta: nv.as_ref(),
                graph: Some(&graph_hist),
                stream: sv.as_ref(),
                jine: jv.as_ref(),
                poke: pv.as_ref(),
                poke_measure: Some(measure_scene_text),
                lines: el,
                dinder: dv.as_ref(),
                keijiban: kv.as_ref(),
                pill: pillv.as_ref(),
                webcam: wc_frame.as_deref(),
                blocked_poketter: blocked_poketter && g.flags.now_ending,
                deleted_poketter: deleted_poketter && g.flags.now_ending,
                panel: pnl.as_ref(),
                pics: pcv.as_ref(),
                manual: mhv.as_ref(),
                load: ldv.as_ref(),
                login: lgv.as_ref(),
                hinted: Some(hinted_acts.as_slice()),
                disabled: Some(disabled_acts.as_slice()),
                hidden: Some(hidden_acts.as_slice()),
                goout: Some(&goout_view),
                train: train_pose.as_ref(),
                bank_frame: bank_frame.as_deref(),
                wrist: wrist_view.as_ref(),
                pill_sheet: pill_sheet.as_ref(),
                ending: end_id.as_deref(),
                uraura: uraura_frame.as_ref(),
                win_kind: Some(*win_kind),
            },
        );
        if let Some(view) = &jv {
            chat_history.fade.apply(view, &mut items);
        }
        if let Some(v) = &mhv {
            mh.editor.layout(
                v,
                &mut items,
                &mut hits_w,
                |area| scroll_delta(app, area),
                measure_scene_text,
            );
        }
        localize_dialog(app, &mut items);
        lastend_buttons(app, &mut items, &mut hits_w);
        if app == "Keijiban" {
            if let Some(limit) = items.iter().find(|i| i.path == "thread/limit") {
                let e = text_scroll.entry(app.clone()).or_default();
                e.1 = limit.rect.h;
                if thread_progress.is_some_and(|p| p >= 1.0) {
                    e.0 = e.1;
                    thread_start = None;
                }
            }
        } else if app == "EgosaResult" {
            scene::apply_egosa_icons(&mut items, &egosa_icons);
            if let Some(area) = items.iter().find(|i| i.path == "list") {
                text_scroll.entry(app.clone()).or_default().1 =
                    (scene::egosa_content_height(&egosa_page) - area.rect.h).max(0.0);
            }
        }
        if app == "Webcam" && ame.current == "stream_ame_h_heart" {
            if let Some(start) = heart_beat_at {
                let dy = needy::webcam::heart_background_y(now_ms.saturating_sub(start));
                if let Some(bg) = items.iter_mut().find(|it| it.path.ends_with("/App_Webcam/BG")) {
                    bg.rect.y += dy;
                }
            }
        }
        if app == "Webcam" && hide_ending_girl && g.flags.now_ending {
            items.retain(|i| !i.path.contains("/stream_ame_handspinner"));
            hits_w.retain(|h| h.action != "ame:nade");
        }
        if matches!(
            (g.flags.now_ending_name.as_deref(), app.as_str()),
            (Some("Work"), "Jine") | (Some("Normal"), "Poketter")
        ) {
            hits_w.retain(|h| !matches!(h.action.as_str(), "win:min" | "win:max"));
        }
        if let Some(load) = &ldv {
            input::load_history(load, &mut load_offsets, &mut items, &mut hits_w, &scroll_delta);
        }
        scene::clip_window_hits(&items, &mut hits_w);
        if ADAPTIVE {
            adapt_header(rect, &mut items, &mut hits_w);
        }
        header_hits(g.windows.get(key).is_some_and(|w| w.closeable), &mut hits_w);
        if scene::scrollable_page(app) {
            if let Some(e) = text_scroll.get_mut(app.as_str()) {
                e.1 = scene::text_page_max_scroll(&items, page_scroll, &|t, w, sz| {
                    needy::ui::wrap_px(t, w, sz).len().max(1) as f32 * sz * 1.25
                });
            }
        }

        if app == "ImageViewer" {
            if let Some(png) = photos.png(*id) {
                ensure_tex(&mut tex, &png).await;
            }
            photos.layout(*id, &prefabs, rect, &mut items, &tex, get_time());
        }
        for h in hits_w.iter_mut() {
            if h.action.starts_with("win:") {
                h.action = format!("{}:{key}", h.action);
            }
        }
        if app == "Webcam" && std::env::var("NEEDY_DEBUG_NADE").is_ok() {
            for h in hits_w.iter().filter(|h| h.action == "ame:nade") {
                eprintln!("NADE zone {:?} window {:?} clip={}", h.rect, rect, ame.current);
            }
            for it in items.iter().filter(|i| i.path.ends_with("/ame")) {
                eprintln!("NADE ame image {:?}", it.rect);
            }
            if let Some(h) = hits_w.iter().find(|h| h.action == "ame:nade") {
                let (hx, hy) = (h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0);
                for o in hits_w.iter().filter(|o| {
                    hx >= o.rect.x && hx <= o.rect.x + o.rect.w && hy >= o.rect.y && hy <= o.rect.y + o.rect.h
                }) {
                    eprintln!("NADE over head: {} {:?}", o.action, o.rect);
                }
            }
        }
        focus_actions(&mut hits_w, *active);
        if hovered && hover_status.is_none() {
            let (tip, action) = if let Some(sheet) = &pill_sheet {
                let result = pill_hover(&prefabs, app, rect, hover_point, sheet.dose, &hits_w);
                highlight_pill_button(&mut items, hover_point, result.1.as_deref());
                result
            } else {
                let hovers = scene::window_hovers(&prefabs, app, rect, &hinted_acts);
                if std::env::var_os("NEEDY_TIP_DEBUG").is_some() {
                    for t in &hovers {
                        eprintln!(
                            "TIP target {app} {:?} rect={:?}",
                            t.body.chars().take(16).collect::<String>(),
                            t.rect
                        );
                    }
                }
                (
                    scene::hover_tip_at(hovers, hover_point),
                    scene::action_at_dyn(&prefabs, app, rect, hover_point, Some(&goout_view)),
                )
            };
            hover_tip = tip;
            if let Some(a) = action.filter(|_| *active) {
                if let Some(v) = action_tooltip(&g, &a) {
                    if hinted_acts.contains(&a) {
                        if let Some(t) = scene::sys_text("System_NewNeta") {
                            hover_tip = Some(scene::HoverTip {
                                rect: scene::Rect {
                                    x: 0.0,
                                    y: 0.0,
                                    w: 0.0,
                                    h: 0.0,
                                },
                                speaker: scene::sys_text("Tooltip_Ame").unwrap_or_default(),
                                body: t,
                                icon: Some(scene::TIP_ICON_AME),
                                tutorial: false,
                            });
                        }
                    }
                    hover_status = Some(v);
                    hover_status_right = hover_point.0 > CANVAS_W / 2.0;
                }
            }
        }
        focus_frame(&mut items, *active);
        pose.apply(&mut items, &mut hits_w);
        if pose.interactive {
            let area = pcv
                .as_ref()
                .and_then(|v| input::picture_area(&items, v, &mut pic_scroll));
            pointer_input.window_area(
                key,
                pose.rect,
                &hits_w,
                (*win_kind == needy::windows::WinKind::Normal).then(|| titles.get(app).is_some_and(|a| a.is2d)),
                area,
            );
            if ldv.is_some() {
                hits_w.retain(|h| !h.action.starts_with("ld:scroll:"));
            }
        }
        if pose.interactive {
            win_rects.push((key.clone(), pose.rect, *win_kind));
        }
        win_hits.push((pose.rect, hits_w));
        if app == "Broadcast" || dark_cast && app == "LiveDark" || std::env::var("NEEDY_DUMP_ALL").is_ok() {
            live_comment_rects = win_hits
                .last()
                .map(|(_, hs)| {
                    hs.iter()
                        .filter_map(|h| {
                            h.action
                                .strip_prefix("comment:")
                                .and_then(|i| i.parse().ok())
                                .map(|id| (id, h.rect))
                        })
                        .collect()
                })
                .unwrap_or_default();

            live_scroll_rect = win_hits
                .last()
                .and_then(|(_, hs)| hs.iter().find(|h| h.action == "live:scroll").map(|h| h.rect));

            if std::env::var("NEEDY_DUMP_ITEMS").is_ok() {
                eprintln!(
                    "FRAME {frame} win {:?} screen {:.0}x{:.0} dpr {:.3} k {:.4}",
                    (rect.x, rect.y, rect.w, rect.h),
                    screen_width(),
                    screen_height(),
                    screen_dpi_scale(),
                    k
                );
                for it in &items {
                    if it.path.contains("/CommentParent")
                        || it.path.contains("/Yomu")
                        || it.path.starts_with("stream/")
                        || std::env::var("NEEDY_DUMP_ALL").is_ok()
                    {
                        let rect = (it.rect.x, it.rect.y, it.rect.w, it.rect.h);
                        match &it.kind {
                            Kind::Image {
                                sprite: Some(s), color, ..
                            } => eprintln!("ITEM {rect:?} {} {} {:?}", it.path, s.png, color),
                            Kind::Image { color, .. } => eprintln!("ITEM {rect:?} {} <solid> {:?}", it.path, color),
                            Kind::ImageFit { sprite: Some(s), color } => {
                                eprintln!("ITEM {rect:?} {} {} fit {:?}", it.path, s.png, color)
                            }
                            Kind::ImageFit { color, .. } => {
                                eprintln!("ITEM {rect:?} {} <fit-solid> {:?}", it.path, color)
                            }
                            Kind::Text { text, size, .. } => {
                                eprintln!("ITEM {rect:?} {} text={text:?} size={size}", it.path)
                            }
                        }
                    }
                }
                for (id, r) in &live_comment_rects {
                    eprintln!("HIT comment:{id} {:?}", (r.x, r.y, r.w, r.h));
                }
            }
        }
        ensure_window_assets(&items, &mut tex).await;
        let separate_window = panel_flipped && titles.get(app).is_some_and(|a| a.is2d);
        if separate_window {
            set_camera(&camera_for_rt(sw, sh, view, rt.clone()));
        }
        draw_items_in_target(&items, &tex, k);
        if separate_window {
            set_camera(&panel_camera);
        }

        if app == "Broadcast" && !live_superchats.is_empty() {
            let tnow = now_s;
            live_superchats.retain(|(start, ..)| tnow - *start < live::SUPERCHAT_MOVE_S);
            let area = if g.flags.now_ending_name.as_deref() == Some("Happy") {
                Some(pose.rect)
            } else {
                items
                    .iter()
                    .find(|i| i.path.ends_with("/eizo/tenArea") || i.path.ends_with("/eizo/nochair"))
                    .map(|i| i.rect)
            };
            if let Some(area) = area {
                for (t0, icon, ox, oy) in &live_superchats {
                    let t = (tnow - *t0).max(0.0);
                    let (dy, scale, rot) = live::superchat_move(t, area.h);
                    let cx = area.x + area.w * (0.5 + *ox);
                    let cy = area.y + area.h * (0.5 + *oy) + dy;
                    let size = live::SUPERCHAT_ICON_SIZE * scale * k;
                    let (sx, sy) = (cx * k, (CANVAS_H - cy) * k);
                    ensure_tex(&mut tex, icon).await;
                    if let Some(Some(texture)) = tex.get(*icon) {
                        draw_texture_ex(
                            texture,
                            sx - size / 2.0,
                            sy - size / 2.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(size, size)),
                                rotation: rot,
                                ..Default::default()
                            },
                        );
                    }
                }
            }
        }

        if app == "Webcam" && std::env::var("NEEDY_DEBUG_NADE").is_ok() {
            if let Some((_, hs)) = win_hits.last() {
                for h in hs.iter().filter(|h| h.action == "ame:nade") {
                    draw_rectangle_lines(
                        h.rect.x * k,
                        (CANVAS_H - h.rect.y - h.rect.h) * k,
                        h.rect.w * k,
                        h.rect.h * k,
                        2.0,
                        RED,
                    );
                }
            }
        }
    }
}
