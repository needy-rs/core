use super::*;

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
