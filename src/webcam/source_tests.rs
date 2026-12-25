use super::*;

#[test]
fn only_registered_sleep_and_outing_commands_select_departure() {
    let mut count = 0;
    for cmd in crate::cmd::all() {
        if !cmd.id.starts_with("SleepTo") && !cmd.id.starts_with("Odekake") {
            continue;
        }
        let source = std::fs::read_to_string(format!("decomp/ngov3/Action_{}.cs", cmd.id)).unwrap();
        assert!(source.contains("GoOut();"), "{}", cmd.id);
        for name in [&cmd.id, &cmd.parent_act] {
            assert_eq!(action_for_command(name), Some(Action::GoOut), "{name}");
        }
        count += 1;
    }
    assert_eq!(count, 25);
    for name in ["Odekake", "OdekakeHospital2", "SleepToNight3", "SleepTo"] {
        assert_eq!(action_for_command(name), None, "{name}");
    }
}

#[test]
fn reactions_follow_manager_order_and_exported_loop_flags_during_interruptions() {
    let source = std::fs::read_to_string("decomp/ngov3/WebCamManager.cs").unwrap();
    let clips = crate::anim::load();
    let intro = "stream_ame_handspinner1";
    for (method, action) in [
        ("happy", Action::Happy),
        ("WatchSp", Action::WatchSp),
        ("Movie", Action::Movie),
        ("Gaming", Action::Gaming),
        ("GoOut", Action::GoOut),
    ] {
        let signature = format!("public void {method}()");
        let body = source.split_once(&signature).unwrap().1.split("\n\t}").next().unwrap();
        let mut names = body.lines().filter_map(|line| {
            line.split_once("_currentAnim.OnNext(\"")?.1.split('"').next()
        });
        if action == Action::WatchSp {
            assert_eq!(names.next().unwrap(), action_clip(action, 80, 80, true));
        }
        for (yami, love) in [(80, 80), (79, 80), (60, 60), (80, 79), (60, 59), (59, 59)] {
            let name = names.next().unwrap();
            assert_eq!(action_clip(action, yami, love, false), name);
            let looped = matches!(action, Action::Happy | Action::Gaming) || name == "stream_ame_movie";
            assert_eq!(clips[name].looped, looped, "{name}");
            let mut p = Playback::new(intro.into(), 0.0);
            p.play(&clips, name, 0.25);
            p.play(&clips, name, 0.5);
            assert_eq!(p.started, if looped { 0.25 } else { 0.5 }, "{name}");
            let end = clips[intro].stop + clips[name].stop + 1.0;
            p.tick(&clips, end);
            assert_eq!(p.current, name);
            p.reset(&clips, end);
            assert_eq!(p.current, intro);
            assert_eq!(p.started, end);
        }
        assert_eq!(names.next(), None);
    }
}

#[test]
fn every_idle_roll_matches_the_order_in_webcam_manager() {
    let source = std::fs::read_to_string("decomp/ngov3/WebCamManager.cs").unwrap();
    let clips = crate::anim::load();
    let mut st = StatusManager::new();
    for (yami, love, pool) in [
        (59, 59, "normal"),
        (60, 59, "yami4"),
        (80, 79, "yami5"),
        (60, 60, "suki4"),
        (79, 80, "suki5"),
        (80, 80, "yamisuki5"),
    ] {
        st.set(StatusType::Yami, yami);
        st.set(StatusType::Love, love);
        for stress in [59, 60] {
            st.set(StatusType::Stress, stress);
            for horror in [false, true] {
                let name = match (horror, stress) {
                    (true, _) => "horror".to_owned(),
                    (false, 60) => format!("{pool}Stress"),
                    _ => pool.to_owned(),
                };
                let field = format!("string[] {name} =");
                let line = source.lines().find(|line| line.contains(&field)).unwrap();
                let expected: Vec<_> = line.split('"').skip(1).step_by(2).collect();
                assert_eq!(status_face(&st, horror), expected, "{name}");
                for (index, clip) in expected.iter().enumerate() {
                    let mut calls = 0;
                    let selected = randomize(&st, horror, &mut |limit| {
                        calls += 1;
                        assert_eq!(limit as usize, expected.len());
                        index as u32
                    });
                    assert_eq!(calls, 1);
                    assert_eq!(selected, *clip);
                    assert!(clips.contains_key(*clip), "{clip}");
                }
            }
        }
    }
}

#[test]
fn ordinary_outings_match_go_out_and_scheduled_webcam_clip() {
    let source = std::fs::read_to_string("decomp/ngov3/NgoEvent.cs").unwrap();
    assert!(source.contains("WebCamManager>.Instance.GoOut()"));
    let mut st = StatusManager::new();
    st.set(StatusType::Yami, 80);
    st.set(StatusType::Love, 79);
    let mut checked = 0;
    for entry in std::fs::read_dir("decomp/ngov3").unwrap() {
        let path = entry.unwrap().path();
        let Some(id) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("Action_"))
        else {
            continue;
        };
        if !crate::goout::returns_home(id) {
            continue;
        }
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("await GoOut();"),
            "{id}"
        );
        assert_eq!(action_for_command(id), Some(Action::GoOut), "{id}");
        let fx = crate::actionfx::effects(id, &st, false, &mut |_| 0);
        assert!(
            fx.contains(&(
                0,
                crate::actionfx::Fx::Anim(action_clip(Action::GoOut, 80, 79, false))
            )),
            "{id}"
        );
        checked += 1;
    }
    assert_eq!(checked, 18);
}
