use super::*;
pub(super) fn poke_items(
    pk: &PokeData,
    area: Rect,
    bounds: Option<Rect>,
    from: &str,
    out: &mut Vec<Item>,
    hits: &mut Vec<ActionHit>,
) {
    let mut clip = area;
    if let Some(b) = bounds {
        let x0 = area.x.max(b.x);
        let y0 = area.y.max(b.y);
        let x1 = (area.x + area.w).min(b.x + b.w);
        let y1 = (area.y + area.h).min(b.y + b.h);
        clip = Rect {
            x: x0,
            y: y0,
            w: (x1 - x0).max(1.0),
            h: (y1 - y0).max(1.0),
        };
    }
    let inset = pk.clip_bottom.clamp(0.0, (clip.h - 1.0).max(0.0));
    clip = Rect {
        x: clip.x,
        y: clip.y + inset,
        w: clip.w,
        h: (clip.h - inset).max(1.0),
    };
    out.push(Item {
        path: "poke".into(),
        rect: clip,
        alpha: 0.0,
        kind: Kind::Image {
            sprite: None,
            color: [0.0; 4],
            sliced: false,
        },
    });
    let spr = |name: &str| {
        find_by_name(&pk.cell, name)
            .and_then(|b| b.sprite_renderer.as_ref())
            .map(|s| (s.sprite.clone(), s.color))
    };
    let (_icon, icon_color) = spr("Icon").unwrap_or((None, [1.0; 4]));
    let (rt_icon, rt_color) = spr("RTIcon2D").unwrap_or((None, [0.376, 0.898, 0.478, 1.0]));
    let (fav_icon, fav_color) = spr("FavIcon2D").unwrap_or((None, [1.0, 0.984, 0.514, 1.0]));
    let (sen, sen_color) = spr("SenImage_2D").unwrap_or((None, [1.0; 4]));
    let text_color = |name, fallback| {
        let mut color = find_by_name(&pk.cell, name)
            .and_then(|t| t.tmp.as_ref())
            .map(|t| t.color)
            .unwrap_or(fallback);
        for channel in &mut color[..3] {
            *channel = if *channel <= 0.0031308 {
                *channel * 12.92
            } else {
                1.055 * channel.powf(1.0 / 2.4) - 0.055
            };
        }
        color
    };
    let body_color = text_color("BodyText2D", [0.08, 0.01, 0.65, 1.0]);
    let rt_num_color = text_color("RTNumber2D", [0.03, 0.47, 0.11, 1.0]);
    let fav_num_color = text_color("FavNumber2D", [0.48, 0.47, 0.09, 1.0]);
    let user_color = text_color("UserText2D", [0.07, 0.23, 0.63, 1.0]);
    let (cell_w, body_w, reply_w) = poke_widths(clip.w);
    let left = clip.x + 20.0 + (clip.w - POKE_CELL_W - 40.0).clamp(0.0, 32.0);
    let bare_w = poke_reply_width(cell_w);
    let x = left + POKE_TEXT_X;
    let user_w = 580.31f32.min((cell_w - POKE_TEXT_X).max(1.0));

    let arrow = SpriteRef {
        png: "image_kusorep_arrow_0.png".into(),
        rect: None,
        border: [0.0; 4],
        pivot: [0.5, 0.5],
        ppu: 100.0,
    };

    let loading_shift = if pk.loading.is_some() && !pk.loading_bottom {
        58.0
    } else {
        0.0
    };
    if let Some(frame) = &pk.loading {
        let spinner = SpriteRef {
            png: frame.clone(),
            rect: None,
            border: [0.0; 4],
            pivot: [0.5, 0.5],
            ppu: 100.0,
        };
        let y = if pk.loading_bottom {
            clip.y + 18.0
        } else {
            clip.y + clip.h - 49.0 + pk.scroll
        };
        out.push(Item {
            path: "poke/loading".into(),
            rect: Rect {
                x: clip.x + (clip.w - 18.0) / 2.0,
                y,
                w: 18.0,
                h: 18.0,
            },
            alpha: 1.0,
            kind: Kind::Image {
                sprite: Some(spinner),
                color: [1.0; 4],
                sliced: false,
            },
        });
    }
    let mut top = clip.y + clip.h - 33.0 - loading_shift + pk.scroll;
    for idx in poke_range(pk.tweets.len(), pk.extra) {
        let t = &pk.tweets[idx];
        let text = &t.text;

        let anim = pk.anims.get(idx);
        let age = anim.map_or(f32::INFINITY, |a| a.age);
        let show_done = poke_cell_show_duration(poke_text_len(text));
        let cell_start = out.len();
        if t.bare {
            let h = poke_cell_height_measured(t, clip.w, pk.measure);
            out.push(Item {
                path: "poke/reply_arrow".into(),
                rect: Rect {
                    x: left,
                    y: top - 33.0,
                    w: 25.0,
                    h: 33.0,
                },
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: Some(arrow.clone()),
                    color: [1.0; 4],
                    sliced: false,
                },
            });

            let reply_sprite = Some(SpriteRef {
                png: if t.icon.is_empty() {
                    suteaka_icon(&format!("{}{}", t.user, text))
                } else {
                    t.icon.clone()
                },
                rect: None,
                border: [0.0; 4],
                pivot: [0.5, 0.5],
                ppu: 100.0,
            });
            out.push(Item {
                path: "poke/reply_icon".into(),
                rect: Rect {
                    x: left + 34.4,
                    y: top - 51.0,
                    w: 51.0,
                    h: 51.0,
                },
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: reply_sprite,
                    color: [1.0; 4],
                    sliced: false,
                },
            });
            let mut ttop = top;
            if !t.user.is_empty() && t.user != "N/A" {
                out.push(Item {
                    path: "poke/reply_user".into(),
                    rect: Rect {
                        x: left + 95.7,
                        y: top - 24.0,
                        w: bare_w.min(550.0),
                        h: 24.0,
                    },
                    alpha: 1.0,
                    kind: Kind::Text {
                        text: format!("{from} {}", t.user),
                        size: 20.0,
                        color: POKE_REPLY_USER_COLOR,
                        align: 0,
                    },
                });
                ttop -= 30.0;
            }
            let rl = poke_wrap(text, bare_w, POKE_BODY_SIZE, pk.measure);
            for (j, l) in rl.iter().enumerate() {
                out.push(Item {
                    path: "poke/reply".into(),
                    rect: Rect {
                        x: left + 95.7,
                        y: ttop - (j as f32 + 1.0) * POKE_LINE_H,
                        w: bare_w,
                        h: POKE_LINE_H,
                    },
                    alpha: 1.0,
                    kind: Kind::Text {
                        text: l.clone(),
                        size: POKE_BODY_SIZE,
                        color: POKE_REPLY_BODY_COLOR,
                        align: TEXT_NO_SHRINK,
                    },
                });
            }
            poke_animate_cell(&mut out[cell_start..], top, age);
            top -= h + POKE_GAP;
            continue;
        }
        let lines = poke_wrap(text, body_w, POKE_BODY_SIZE, pk.measure);
        let body_h = poke_body_height(lines.len());
        let has_img = !t.image.is_empty();
        let user = if t.user.is_empty() {
            sys_text("Account_Omote").unwrap_or_default()
        } else {
            t.user.clone()
        };

        let cho_icon = SpriteRef {
            png: "icon_cho.png".into(),
            rect: None,
            border: [0.0; 4],
            pivot: [0.5, 0.5],
            ppu: 100.0,
        };
        let ame_icon = SpriteRef {
            png: "icon_ame.png".into(),
            rect: None,
            border: [0.0; 4],
            pivot: [0.5, 0.5],
            ppu: 100.0,
        };
        let avatar = if !t.icon.is_empty() {
            Some(SpriteRef {
                png: t.icon.clone(),
                rect: None,
                border: [0.0; 4],
                pivot: [0.5, 0.5],
                ppu: 100.0,
            })
        } else if t.omote {
            Some(cho_icon)
        } else {
            Some(ame_icon)
        };
        out.push(Item {
            path: "poke/icon".into(),
            rect: Rect {
                x: left,
                y: top - 51.0,
                w: 51.0,
                h: 51.0,
            },
            alpha: 1.0,
            kind: Kind::Image {
                sprite: avatar,
                color: icon_color,
                sliced: false,
            },
        });
        out.push(Item {
            path: "poke/user".into(),
            rect: Rect {
                x,
                y: top - POKE_USER_SIZE,
                w: user_w,
                h: POKE_USER_SIZE,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: user,
                size: POKE_USER_SIZE,
                color: user_color,
                align: TEXT_NO_SHRINK,
            },
        });
        let body_top = top - 26.0;
        for (i, l) in lines.iter().enumerate() {
            out.push(Item {
                path: "poke/body".into(),
                rect: Rect {
                    x,
                    y: body_top - (i as f32 + 1.0) * POKE_LINE_H,
                    w: body_w,
                    h: POKE_LINE_H,
                },
                alpha: 1.0,
                kind: Kind::Text {
                    text: l.clone(),
                    size: POKE_BODY_SIZE,
                    color: body_color,
                    align: TEXT_NO_SHRINK,
                },
            });
        }
        let mut y = body_top - body_h;
        if has_img {
            y -= 6.0;
            let rect = Rect {
                x,
                y: y - POKE_IMAGE_H,
                w: POKE_IMAGE_W.min(body_w.max(POKE_IMAGE_W)),
                h: POKE_IMAGE_H,
            };
            let sprite = SpriteRef {
                png: format!("pics/{}.png", t.image),
                rect: None,
                border: [0.0; 4],
                pivot: [0.5, 0.5],
                ppu: 100.0,
            };
            out.push(Item {
                path: format!("poke/image{idx}"),
                rect,
                alpha: 1.0,
                kind: Kind::Image {
                    sprite: Some(sprite),
                    color: [1.0; 4],
                    sliced: false,
                },
            });
            hits.push(ActionHit {
                action: if t.image == "MV_thumbnail" {
                    "poke:mv".into()
                } else {
                    format!("poke:img:{}", t.image)
                },
                rect,
            });
            y -= POKE_IMAGE_H;
        }
        y -= 6.0;

        out.push(Item {
            path: "poke/rt_icon".into(),
            rect: Rect {
                x,
                y: y - 20.0,
                w: 20.0,
                h: 20.0,
            },
            alpha: 1.0,
            kind: Kind::Image {
                sprite: rt_icon.clone(),
                color: rt_color,
                sliced: false,
            },
        });
        out.push(Item {
            path: "poke/rt".into(),
            rect: Rect {
                x: x + 27.4,
                y: y - 18.0,
                w: 96.0,
                h: 16.0,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: poke_buzz_text(t.rt, age, show_done, t.omote),
                size: 16.0,
                color: rt_num_color,
                align: 0,
            },
        });
        out.push(Item {
            path: "poke/fav_icon".into(),
            rect: Rect {
                x: x + 213.0,
                y: y - 20.0,
                w: 18.0,
                h: 20.0,
            },
            alpha: 1.0,
            kind: Kind::Image {
                sprite: fav_icon.clone(),
                color: fav_color,
                sliced: false,
            },
        });
        out.push(Item {
            path: "poke/fav".into(),
            rect: Rect {
                x: x + 213.0 + 40.83,
                y: y - 18.0,
                w: 80.0,
                h: 16.0,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: poke_buzz_text(t.fav, age, show_done, t.omote),
                size: 16.0,
                color: fav_num_color,
                align: 0,
            },
        });
        y -= 20.0 + 6.0;

        let day = t.day.unwrap_or(pk.day);
        let date = if day >= 30 {
            "????".into()
        } else {
            let cmd = if t.cmd.is_empty() || t.cmd == "N/A" {
                String::new()
            } else {
                crate::needy_end::odekake_label(&t.cmd, crate::settings::current_lang())
            };
            format!("{} {}", day_text(day, false), cmd).trim().to_string()
        };
        if !t.no_date {
            out.push(Item {
                path: "poke/date".into(),
                rect: Rect {
                    x,
                    y: y - 30.0,
                    w: body_w.min(536.6),
                    h: 30.0,
                },
                alpha: 1.0,
                kind: Kind::Text {
                    text: date,
                    size: 16.0,
                    color: [0.64, 0.65, 0.66, 1.0],
                    align: 0,
                },
            });
        }
        y -= 30.0;
        let num = top - y;

        let mut cell_h = num + 12.0;
        if !t.replies.is_empty() && age >= show_done {
            cell_h += 16.0 * (t.replies.len() - 1) as f32;
            let mut ry = top - num - 6.0;
            let rx = left + 28.0;
            for (_i, reply) in t.replies.iter().enumerate().rev() {
                let (txt, user, rico) = (&reply.text, &reply.user, &reply.icon);
                let h = reply_height(reply, reply_w, pk.measure);

                let reply_age = anim
                    .and_then(|a| a.reply_ages.get(_i))
                    .copied()
                    .unwrap_or(f32::INFINITY);
                if reply_age < 0.0 {
                    continue;
                }
                let rise = h * out_quad(reply_age / POKE_REPLY_RISE_S);
                cell_h += rise;
                let ra = poke_reply_alpha(reply_age);
                if ra <= 0.0 {
                    ry -= rise + 16.0;
                    continue;
                }
                out.push(Item {
                    path: "poke/reply_arrow".into(),
                    rect: Rect {
                        x: rx,
                        y: ry - 33.0,
                        w: 25.0,
                        h: 33.0,
                    },
                    alpha: ra,
                    kind: Kind::Image {
                        sprite: Some(arrow.clone()),
                        color: [1.0; 4],
                        sliced: false,
                    },
                });

                let rs = Some(SpriteRef {
                    png: if rico.is_empty() {
                        suteaka_icon(&format!("{user}{txt}{_i}"))
                    } else {
                        rico.clone()
                    },
                    rect: None,
                    border: [0.0; 4],
                    pivot: [0.5, 0.5],
                    ppu: 100.0,
                });
                out.push(Item {
                    path: "poke/reply_icon".into(),
                    rect: Rect {
                        x: rx + 34.4,
                        y: ry - 51.0,
                        w: 51.0,
                        h: 51.0,
                    },
                    alpha: ra,
                    kind: Kind::Image {
                        sprite: rs,
                        color: [1.0; 4],
                        sliced: false,
                    },
                });
                let mut ttop = ry;
                if !user.is_empty() && user != "N/A" {
                    out.push(Item {
                        path: "poke/reply_user".into(),
                        rect: Rect {
                            x: rx + 95.7,
                            y: ry - 24.0,
                            w: reply_w.min(550.0),
                            h: 24.0,
                        },
                        alpha: ra,
                        kind: Kind::Text {
                            text: format!("{from} {user}"),
                            size: 20.0,
                            color: POKE_REPLY_USER_COLOR,
                            align: 0,
                        },
                    });
                    ttop -= 30.0;
                }
                let rl = poke_wrap(txt, reply_w, POKE_REPLY_SIZE, pk.measure);
                for (j, l) in rl.iter().enumerate() {
                    out.push(Item {
                        path: "poke/reply".into(),
                        rect: Rect {
                            x: rx + 95.7,
                            y: ttop - (j as f32 + 1.0) * POKE_REPLY_LINE_H,
                            w: reply_w,
                            h: POKE_REPLY_LINE_H,
                        },
                        alpha: ra,
                        kind: Kind::Text {
                            text: l.clone(),
                            size: POKE_REPLY_SIZE,
                            color: POKE_REPLY_BODY_COLOR,
                            align: TEXT_NO_SHRINK,
                        },
                    });
                }
                if !reply.image.is_empty() {
                    let (w, height) = reply_picture::size(&reply.image, reply_w);
                    let rect = Rect {
                        x: rx + 95.7,
                        y: ry - h + 6.0,
                        w,
                        h: height,
                    };
                    let sprite = SpriteRef {
                        png: format!("pics/{}.png", reply.image),
                        rect: None,
                        border: [0.0; 4],
                        pivot: [0.5, 0.5],
                        ppu: 100.0,
                    };
                    out.push(Item {
                        path: format!("poke/reply_image{idx}_{_i}"),
                        rect,
                        alpha: ra,
                        kind: Kind::ImageFit {
                            sprite: Some(sprite),
                            color: [1.0; 4],
                        },
                    });
                    if rect.y < clip.y + clip.h
                        && rect.y + rect.h > clip.y
                        && rect.x < clip.x + clip.w
                        && rect.x + rect.w > clip.x
                    {
                        hits.push(ActionHit {
                            action: format!("poke:img:{}", reply.image),
                            rect: intersect(rect, clip),
                        });
                    }
                }
                ry -= h + 16.0;
            }
        }
        if let Some(sprite) = &sen {
            out.push(Item {
                path: "poke/sen".into(),
                rect: Rect {
                    x: left,
                    y: top - cell_h - 2.0,
                    w: cell_w.min(682.0),
                    h: 2.0,
                },
                alpha: 0.45,
                kind: Kind::Image {
                    sprite: Some(sprite.clone()),
                    color: sen_color,
                    sliced: false,
                },
            });
        }
        poke_animate_cell(&mut out[cell_start..], top, age);
        top -= cell_h * poke_cell_show(age).1 + POKE_GAP;
    }
}

fn poke_animate_cell(items: &mut [Item], top: f32, age: f32) {
    let (alpha, scale) = poke_cell_show(age);
    if (alpha - 1.0).abs() < 1e-4 && (scale - 1.0).abs() < 1e-4 {
        return;
    }
    for it in items.iter_mut() {
        it.alpha *= alpha;
        if (scale - 1.0).abs() >= 1e-4 {
            it.rect.y = top - (top - it.rect.y) * scale;
            it.rect.h = (it.rect.h * scale).max(0.0);
            if let Kind::Text { size, .. } = &mut it.kind {
                *size *= scale;
            }
        }
    }
}

pub(super) fn giga_number(n: i32) -> String {
    if n > 1_000_000_000 {
        format!("{}G", n / 100_000_000)
    } else if n > 1_000_000 {
        format!("{}M", n / 100_000)
    } else if n > 10_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}

pub(super) fn keijiban_items(k: &KThreadData, area: Rect, path: &str, out: &mut Vec<Item>) {
    const PAD: f32 = 10.0;
    const TITLE_H: f32 = 60.0;
    const GAP: f32 = 12.0;
    const RES_PAD_TOP: f32 = 40.0;
    const RES_GAP: f32 = 20.0;
    const SIZE: f32 = 20.0;
    const LINE_H: f32 = SIZE * 1.25;
    const BODY_X: f32 = 60.0;
    const BODY_W: f32 = 800.0;
    let title_color = [0.90588236, 0.32156864, 0.32156864, 1.0];
    let text_color = [0.3019608, 0.13725491, 0.8117647, 1.0];
    let handle_color = [0.0, 0.49803922, 0.50980395, 1.0];
    let inner_x = area.x + PAD;
    let inner_w = (area.w - PAD * 2.0).max(1.0);
    let base = format!("{path}/Scroll View/Viewport/Content");
    let clean = |s: &str| s.replace("\\n", "\n").replace('\r', "");
    let body_w = BODY_W.min((inner_w - BODY_X).max(1.0));

    let title = clean(&k.title);
    let title_lines = crate::ui::wrap_px(&title, inner_w, SIZE);
    let mut content_h = PAD + TITLE_H + GAP + RES_PAD_TOP;
    for (_, _, text) in &k.replies {
        content_h += crate::ui::wrap_px(&clean(text), body_w, SIZE).len() as f32 * LINE_H + 34.0 + RES_GAP;
    }
    content_h += PAD - RES_GAP;

    let limit = (content_h - area.h).max(0.0);
    let start = k.scroll.clamp(0.0, limit);
    let scroll = start + (limit - start) * k.progress.unwrap_or(0.0).clamp(0.0, 1.0).powi(2);
    out.push(Item {
        path: "thread/limit".into(),
        rect: Rect {
            x: area.x,
            y: area.y,
            w: 0.0,
            h: limit,
        },
        alpha: 0.0,
        kind: Kind::Image {
            sprite: None,
            color: [0.0; 4],
            sliced: false,
        },
    });

    let title_top = area.y + area.h - PAD + scroll;
    let max_title = (TITLE_H / LINE_H).floor().max(1.0) as usize;
    for (i, line) in title_lines.iter().take(max_title).enumerate() {
        out.push(Item {
            path: format!("{base}/title/{i}"),
            rect: Rect {
                x: inner_x,
                y: title_top - (i as f32 + 1.0) * LINE_H,
                w: inner_w,
                h: LINE_H,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: line.clone(),
                size: SIZE,
                color: title_color,
                align: 0,
            },
        });
    }

    let mut top = title_top - TITLE_H - GAP - RES_PAD_TOP;
    for (no, handle, text) in &k.replies {
        if top < area.y {
            break;
        }

        out.push(Item {
            path: format!("{base}/res{no}/no"),
            rect: Rect {
                x: inner_x,
                y: top - 24.0,
                w: 120.0,
                h: 24.0,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: format!("{no}："),
                size: SIZE,
                color: text_color,
                align: 0,
            },
        });
        out.push(Item {
            path: format!("{base}/res{no}/handle"),
            rect: Rect {
                x: inner_x + BODY_X,
                y: top - 24.0,
                w: (inner_w - BODY_X).max(1.0),
                h: 24.0,
            },
            alpha: 1.0,
            kind: Kind::Text {
                text: handle.clone(),
                size: SIZE,
                color: handle_color,
                align: 0,
            },
        });

        let body = clean(text);
        let body_lines = crate::ui::wrap_px(&body, body_w, SIZE);
        for (i, line) in body_lines.iter().enumerate() {
            out.push(Item {
                path: format!("{base}/res{no}/line{i}"),
                rect: Rect {
                    x: inner_x + BODY_X,
                    y: top - 34.0 - (i as f32 + 1.0) * LINE_H,
                    w: body_w,
                    h: LINE_H,
                },
                alpha: 1.0,
                kind: Kind::Text {
                    text: line.clone(),
                    size: SIZE,
                    color: text_color,
                    align: 0,
                },
            });
        }

        top -= body_lines.len() as f32 * LINE_H + 34.0 + RES_GAP;
    }
}
