use crate::status::{StatusManager, StatusType};

mod playback;
#[cfg(test)]
mod source_tests;
pub use playback::Playback;

pub const STREAM_DEFAULT_CLIP: &str = "stream_cho_akaruku";

pub fn is_webcam_clip(name: &str) -> bool {
    name.starts_with("stream_ame_")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    A,
    B,
    C,
    E,
    F,
    G,
}

pub fn tier(yami: i32, love: i32) -> Tier {
    if yami >= 80 && love >= 80 {
        return Tier::G;
    }
    if love >= yami {
        if love >= 80 {
            return Tier::F;
        }
        if love >= 60 {
            return Tier::E;
        }
    } else {
        if yami >= 80 {
            return Tier::C;
        }
        if yami >= 60 {
            return Tier::B;
        }
    }
    Tier::A
}

impl Tier {
    fn letter(self) -> &'static str {
        match self {
            Tier::A => "a",
            Tier::B => "b",
            Tier::C => "c",
            Tier::E => "e",
            Tier::F => "f",
            Tier::G => "g",
        }
    }
}

const NORMAL: [&str; 9] = [
    "stream_ame_handspinner1",
    "stream_ame_headphone",
    "stream_ame_idle",
    "stream_ame_nail",
    "stream_ame_selfie",
    "stream_ame_sleep",
    "stream_ame_voice_training",
    "stream_ame_idle_normal_a",
    "stream_ame_idle_happy_a",
];
const NORMAL_STRESS: [&str; 2] = ["stream_ame_idle_iraira_a", "stream_ame_idle_anxiety_a"];
const HORROR: [&str; 2] = ["stream_ame_idle_iraira_c", "stream_ame_idle_anxiety_c"];

pub fn status_face(st: &StatusManager, horror: bool) -> Vec<String> {
    if horror {
        return HORROR.iter().map(|s| s.to_string()).collect();
    }
    let stress = st.get(StatusType::Stress) >= 60;
    let t = tier(st.get(StatusType::Yami), st.get(StatusType::Love));
    if t == Tier::A {
        let src: &[&str] = if stress { &NORMAL_STRESS } else { &NORMAL };
        return src.iter().map(|s| s.to_string()).collect();
    }
    let l = t.letter();
    if stress {
        vec![
            format!("stream_ame_idle_iraira_{l}"),
            format!("stream_ame_idle_anxiety_{l}"),
        ]
    } else {
        vec![
            format!("stream_ame_idle_normal_{l}"),
            format!("stream_ame_idle_happy_{l}"),
        ]
    }
}

pub fn randomize(st: &StatusManager, horror: bool, roll: &mut dyn FnMut(u32) -> u32) -> String {
    let pool = status_face(st, horror);
    pool[roll(pool.len() as u32) as usize % pool.len()].clone()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Happy,
    WatchSp,
    Movie,
    Gaming,
    GoOut,
}

pub fn action_clip(a: Action, yami: i32, love: i32, horror: bool) -> String {
    if a == Action::WatchSp && horror {
        return "stream_ame_talk_c".into();
    }
    let t = tier(yami, love);
    let (prefix, base) = match a {
        Action::Happy => ("stream_ame_idle_happy", "stream_ame_smile"),
        Action::WatchSp => ("stream_ame_talk", "stream_ame_talk_a"),
        Action::Movie => ("stream_ame_movie", "stream_ame_movie"),
        Action::Gaming => ("stream_ame_game", "stream_ame_game_a"),
        Action::GoOut => ("stream_ame_out", "stream_ame_out_a"),
    };
    if t == Tier::A {
        base.to_string()
    } else {
        format!("{prefix}_{}", t.letter())
    }
}

pub fn heart_background_y(elapsed_ms: u64) -> f32 {
    if elapsed_ms >= 400 {
        return 0.0;
    }
    let remaining = 1.0 - (elapsed_ms % 200) as f32 / 200.0;
    let y = if elapsed_ms < 200 {
        remaining * remaining - 1.0
    } else {
        -remaining * remaining
    };
    (10.0 * y).round_ties_even()
}

#[test]
fn heart_background_returns_after_each_beat() {
    assert_eq!(
        [0, 100, 200, 300, 400, 800].map(heart_background_y),
        [0.0, -8.0, -10.0, -2.0, 0.0, 0.0]
    );
}

pub fn after_clip_ends(clip: &str) -> Option<&'static str> {
    (clip == "stream_ame_handspinner1").then_some("stream_ame_handspinner2")
}

pub fn happy(yami: i32, love: i32) -> &'static str {
    match tier(yami, love) {
        Tier::G => "stream_ame_idle_happy_g",
        Tier::F => "stream_ame_idle_happy_f",
        Tier::E => "stream_ame_idle_happy_e",
        Tier::C => "stream_ame_idle_happy_c",
        Tier::B => "stream_ame_idle_happy_b",
        Tier::A => "stream_ame_smile",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nade {
    pub sound: bool,
    pub clip: Option<&'static str>,
}

pub fn nade(horror: bool, clip: &str, hidegirl: bool, yami: i32, love: i32) -> Nade {
    if horror || clip == "stream_ame_h_heart" || hidegirl || clip.starts_with("stream_ame_out_") {
        return Nade {
            sound: false,
            clip: None,
        };
    }
    let clip = (!clip.starts_with("stream_ame_hair_")).then(|| happy(yami, love));
    Nade { sound: true, clip }
}

pub fn first_existing<'a>(cands: &[&'a str], exists: impl Fn(&str) -> bool) -> Option<&'a str> {
    cands.iter().copied().find(|c| exists(c))
}

pub fn action_for_command(parent_act: &str) -> Option<Action> {
    match parent_act {
        a if a.starts_with("SleepTo") || a.starts_with("Odekake") => crate::cmd::all()
            .iter()
            .any(|cmd| cmd.id == a || cmd.parent_act == a)
            .then_some(Action::GoOut),
        "EntameGame" => Some(Action::Gaming),
        "InternetYoutube" => Some(Action::Movie),
        _ => None,
    }
}

pub fn haishin_first_animation(day: i32, ending: Option<&str>, horror: bool, alpha: &str, level: i32) -> &'static str {
    if let Some(e) = ending {
        return match e {
            "Grand" => "stream_cho_grandend1",
            "Kyouso" => "stream_cho_kyouso1",
            "Ntr" => "stream_cho_ntr1",
            "Sucide" => "stream_cho_sayonara1",
            "Happy" | "Ideon" => "stream_cho_kashikoma",
            "KowaiInternet" => "stream_cho_horror_iei",
            "Ginga" => "stream_cho_g_express1",
            "DarkAngel" => "stream_cho_b_idle2_1",
            "Completed" => haishin_first_normal(alpha, level),
            _ => "",
        };
    }
    if day == 1 {
        return "stream_cho_kashikoma";
    }
    if horror {
        return match day {
            25 | 26 => "stream_cho_kashikoma",
            27 => "stream_cho_bad",
            28 => "stream_cho_horror_kashikoma",
            29 => "stream_cho_horror_iei",
            _ => "",
        };
    }
    haishin_first_normal(alpha, level)
}

fn haishin_first_normal(alpha: &str, level: i32) -> &'static str {
    match (alpha, level) {
        ("Zatudan", 1 | 2 | 4) => "stream_cho_akaruku",
        ("Zatudan", 3) => "stream_cho_eeto",
        ("Zatudan", 5) => "stream_cho_teach",
        ("Gamejikkyou", 1) => "stream_cho_kashikoma",
        ("Gamejikkyou", 2) => "stream_cho_su_superchat",
        ("Gamejikkyou", 3) => "stream_cho_game_ape1",
        ("Gamejikkyou", 4) => "stream_cho_game_twilight1",
        ("Gamejikkyou", 5) => "stream_cho_game_sayo1",
        ("Otakutalk", 1) => "stream_cho_kashikoma_otaku",
        ("Otakutalk", 2) => "stream_cho_gaoo",
        ("Otakutalk", 3) => "stream_cho_teach",
        ("Otakutalk", 4) => "stream_cho_kobiru_superchat",
        ("Otakutalk", 5) => "stream_cho_eeto",
        ("Imbouron", 1 | 2) => "stream_cho_kashikoma",
        ("Imbouron", 3) => "stream_cho_eeto",
        ("Imbouron", 4) => "stream_cho_grgr3",
        ("Imbouron", 5) => "stream_cho_akaruku_superchat",
        ("Kaidan", 1) => "stream_cho_kashikoma",
        ("Kaidan", 2) => "stream_cho_dokuzetsu_superchat",
        ("Kaidan", 3) => "stream_cho_pout",
        ("Kaidan", 4 | 5) => "stream_cho_eeto",
        ("ASMR", 1 | 3) => "stream_cho_asmr1",
        ("ASMR", 2) => "stream_cho_asmr2",
        ("ASMR", 4) => "stream_cho_asmr4",
        ("ASMR", 5) => "stream_cho_balanceball_asmr",
        ("Hnahaisin", 1) => "stream_cho_akaruku_superchat",
        ("Hnahaisin", 2 | 4) => "stream_cho_kashikoma",
        ("Hnahaisin", 3) => "stream_cho_ice1",
        ("Kaisetu", 1 | 3) => "stream_cho_yukkuri_idle",
        ("Kaisetu", 2) => "stream_cho_yukkuri_smile",
        ("Kaisetu", 4) => "stream_cho_yukkuri_cry",
        ("Kaisetu", 5) => "stream_cho_yukkuri_teach",
        ("Taiken", 1) => "stream_cho_kakkoyoku_superchat",
        ("Taiken", 2) => "stream_cho_dokuzetsu_fever",
        ("Taiken", 3) => "stream_cho_pointing_microphone",
        ("Taiken", 4) => "stream_cho_kobiru_superchat",
        ("Taiken", 5) => "stream_cho_kashikoma",
        ("Yamihaishin", 1 | 4) => "stream_cho_kashikoma",
        ("Yamihaishin", 2 | 3) => "stream_cho_pout",
        ("Yamihaishin", 5) => "stream_ame_yanda_carisma",
        ("PR", 1) => "stream_cho_akaruku_superchat",
        ("PR", 2) => "stream_cho_anken_make1",
        ("PR", 3) => "stream_cho_anken_game1",
        ("PR", 4) => "stream_cho_anken_figure1",
        ("PR", 5) => "stream_cho_anken_business1",
        ("Angel", 1 | 2) => "stream_cho_kashikoma",
        ("Angel", 3) => "stream_cho_kobiru_fever",
        ("Angel", 4) => "stream_cho_peace",
        ("Angel", 5) => "stream_cho_angel",
        ("Angel", 6) => "stream_cho_b_angle",
        ("Darkness", 1) => "stream_cho_pout",
        ("Darkness", 2) => "stream_cho_craziness1",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim;

    #[test]
    fn command_to_action_mapping() {
        assert_eq!(action_for_command("SleepToNight"), Some(Action::GoOut));
        assert_eq!(action_for_command("SleepToTomorrow"), Some(Action::GoOut));
        assert_eq!(action_for_command("EntameGame"), Some(Action::Gaming));
        assert_eq!(action_for_command("InternetYoutube"), Some(Action::Movie));
        assert_eq!(action_for_command("Haishin"), None);
    }

    #[test]
    fn ginga_uses_the_departure_clip_without_returning_home() {
        let id = "OdekakeGinga";
        assert!(!crate::goout::returns_home(id));
        assert_eq!(action_for_command(id), Some(Action::GoOut));
        let mut st = StatusManager::new();
        st.set(StatusType::Yami, 80);
        st.set(StatusType::Love, 79);
        let fx = crate::actionfx::effects(id, &st, false, &mut |_| 0);
        assert!(fx.contains(&(0, crate::actionfx::Fx::Anim("stream_ame_out_c".into()))));
    }

    #[test]
    fn tier_thresholds() {
        assert_eq!(tier(10, 10), Tier::A);
        assert_eq!(tier(10, 60), Tier::E);
        assert_eq!(tier(10, 80), Tier::F);
        assert_eq!(tier(60, 10), Tier::B);
        assert_eq!(tier(80, 10), Tier::C);
        assert_eq!(tier(80, 80), Tier::G);
        assert_eq!(tier(70, 70), Tier::E);
        assert_eq!(tier(50, 50), Tier::A);
    }

    #[test]
    fn idle_and_watch_sp_at_status_boundaries() {
        use StatusType::*;
        let mut st = StatusManager::new();
        for (yami, love, suffix) in [
            (60, 59, "b"),
            (80, 79, "c"),
            (60, 60, "e"),
            (79, 80, "f"),
            (80, 80, "g"),
        ] {
            st.set(Yami, yami);
            st.set(Love, love);
            for (stress, faces) in [(59, ["normal", "happy"]), (60, ["iraira", "anxiety"])] {
                st.set(Stress, stress);
                assert_eq!(
                    status_face(&st, false),
                    faces.map(|face| format!("stream_ame_idle_{face}_{suffix}"))
                );
            }
            assert_eq!(
                action_clip(Action::WatchSp, yami, love, false),
                format!("stream_ame_talk_{suffix}")
            );
            assert_eq!(action_clip(Action::WatchSp, yami, love, true), "stream_ame_talk_c");
            for action in [Action::Happy, Action::Movie, Action::Gaming, Action::GoOut] {
                assert_eq!(
                    action_clip(action, yami, love, true),
                    action_clip(action, yami, love, false)
                );
            }
        }
    }

    #[test]
    fn status_face_pools() {
        let mut st = StatusManager::new();
        assert_eq!(status_face(&st, false).len(), 9);
        st.set(StatusType::Stress, 60);
        assert_eq!(
            status_face(&st, false),
            vec!["stream_ame_idle_iraira_a", "stream_ame_idle_anxiety_a"]
        );
        st.set(StatusType::Yami, 85);
        st.set(StatusType::Love, 85);
        assert_eq!(
            status_face(&st, false),
            vec!["stream_ame_idle_iraira_g", "stream_ame_idle_anxiety_g"]
        );
        st.set(StatusType::Stress, 0);
        assert_eq!(
            status_face(&st, false),
            vec!["stream_ame_idle_normal_g", "stream_ame_idle_happy_g"]
        );
        assert_eq!(
            status_face(&st, true),
            vec!["stream_ame_idle_iraira_c", "stream_ame_idle_anxiety_c"]
        );
        assert_eq!(randomize(&st, false, &mut |_| 1), "stream_ame_idle_happy_g");
    }

    #[test]
    fn happy_branches_match_webcam_manager() {
        assert_eq!(happy(80, 80), "stream_ame_idle_happy_g");
        assert_eq!(happy(95, 99), "stream_ame_idle_happy_g");

        assert_eq!(happy(10, 80), "stream_ame_idle_happy_f");
        assert_eq!(happy(79, 80), "stream_ame_idle_happy_f");
        assert_eq!(happy(10, 60), "stream_ame_idle_happy_e");
        assert_eq!(happy(59, 60), "stream_ame_idle_happy_e");

        assert_eq!(happy(80, 10), "stream_ame_idle_happy_c");
        assert_eq!(happy(80, 79), "stream_ame_idle_happy_c");
        assert_eq!(happy(60, 10), "stream_ame_idle_happy_b");
        assert_eq!(happy(60, 59), "stream_ame_idle_happy_b");

        assert_eq!(happy(10, 10), "stream_ame_smile");
        assert_eq!(happy(59, 59), "stream_ame_smile");
        assert_eq!(happy(0, 0), "stream_ame_smile");
    }

    #[test]
    fn nade_conditions_and_clip_choice() {
        let n = nade(false, "stream_ame_idle", false, 15, 40);
        assert!(n.sound && n.clip == Some("stream_ame_smile"), "{n:?}");

        assert_eq!(
            nade(true, "stream_ame_idle", false, 90, 90),
            Nade {
                sound: false,
                clip: None
            }
        );
        assert_eq!(
            nade(false, "stream_ame_h_heart", false, 15, 40),
            Nade {
                sound: false,
                clip: None
            }
        );
        assert_eq!(
            nade(false, "stream_ame_out_e", false, 15, 40),
            Nade {
                sound: false,
                clip: None
            }
        );
        assert_eq!(
            nade(false, "stream_ame_idle", true, 15, 40),
            Nade {
                sound: false,
                clip: None
            }
        );

        let hair = nade(false, "stream_ame_hair_1", false, 15, 40);
        assert!(hair.sound && hair.clip.is_none(), "{hair:?}");

        assert_eq!(
            nade(false, "stream_ame_idle", false, 85, 85).clip,
            Some("stream_ame_idle_happy_g")
        );
        assert_eq!(
            nade(false, "stream_ame_idle", false, 65, 10).clip,
            Some("stream_ame_idle_happy_b")
        );
        assert_eq!(
            nade(false, "stream_ame_idle", false, 10, 65).clip,
            Some("stream_ame_idle_happy_e")
        );
    }

    #[test]
    fn nade_works_during_drug_trip_and_blocks_only_horror() {
        for clip in [
            "stream_ame_drag",
            "stream_ame_drag_g",
            "stream_ame_drag_c",
            "stream_ame_idle",
        ] {
            let n = nade(false, clip, false, 70, 70);
            assert!(
                n.sound && n.clip.is_some(),
                "в трипе клик должен работать: {clip} → {n:?}"
            );
        }

        assert_eq!(
            nade(true, "stream_ame_drag_g", false, 70, 70),
            Nade {
                sound: false,
                clip: None
            }
        );

        assert_eq!(
            nade(false, "stream_ame_out_a", false, 70, 70),
            Nade {
                sound: false,
                clip: None
            }
        );
    }

    #[test]
    fn missing_happy_clip_falls_back_to_existing() {
        let have = ["stream_ame_idle", "stream_ame_idle_happy_a"];
        let got = first_existing(
            &["stream_ame_smile", "stream_ame_idle_happy_a", "stream_ame_idle"],
            |c| have.contains(&c),
        );
        assert_eq!(got, Some("stream_ame_idle_happy_a"));
        assert_eq!(
            first_existing(&["nope", "stream_ame_idle"], |c| have.contains(&c)),
            Some("stream_ame_idle")
        );
        assert_eq!(first_existing(&["nope"], |_| false), None);
    }

    #[test]
    fn every_happy_clip_is_exported() {
        let clips = anim::load();
        for (y, l) in [(10, 10), (65, 10), (85, 10), (10, 65), (10, 85), (85, 85)] {
            let c = nade(false, "stream_ame_idle", false, y, l).clip.unwrap();
            assert!(clips.contains_key(c), "нет клипа happy {c}");
        }
    }

    #[test]
    fn handspinner_transitions_to_looping_clip() {
        assert_eq!(
            after_clip_ends("stream_ame_handspinner1"),
            Some("stream_ame_handspinner2")
        );
        assert_eq!(after_clip_ends("stream_ame_idle"), None);
        let clips = anim::load();
        let one = &clips["stream_ame_handspinner1"];
        let two = &clips["stream_ame_handspinner2"];
        assert!(!one.looped, "первый клип нецикличный");
        assert!(two.looped, "второй клип зациклен");
    }

    #[test]
    fn action_clips() {
        assert_eq!(action_clip(Action::Happy, 10, 10, false), "stream_ame_smile");
        assert_eq!(action_clip(Action::Happy, 85, 85, false), "stream_ame_idle_happy_g");
        assert_eq!(action_clip(Action::Gaming, 10, 65, false), "stream_ame_game_e");
        assert_eq!(action_clip(Action::GoOut, 65, 10, false), "stream_ame_out_b");
        assert_eq!(action_clip(Action::Movie, 10, 10, false), "stream_ame_movie");
        assert_eq!(action_clip(Action::WatchSp, 10, 10, true), "stream_ame_talk_c");
        assert_eq!(action_clip(Action::WatchSp, 10, 90, false), "stream_ame_talk_f");
    }

    #[test]
    fn webcam_pools_are_ame_and_stream_first_clip_is_kangel() {
        let mut st = StatusManager::new();
        for (y, l) in [(0, 0), (65, 10), (85, 10), (10, 65), (10, 85), (85, 85)] {
            st.set(StatusType::Yami, y);
            st.set(StatusType::Love, l);
            for c in status_face(&st, false) {
                assert!(is_webcam_clip(&c), "не клип Аме: {c}");
            }
            for a in [
                Action::Happy,
                Action::WatchSp,
                Action::Movie,
                Action::Gaming,
                Action::GoOut,
            ] {
                assert!(is_webcam_clip(&action_clip(a, y, l, false)), "{a:?} {y}/{l}");
            }
            assert!(is_webcam_clip(happy(y, l)));
        }
        assert!(is_webcam_clip(&randomize(&st, true, &mut |_| 0)));

        assert_eq!(STREAM_DEFAULT_CLIP, "stream_cho_akaruku");
        assert_eq!(haishin_first_animation(3, None, false, "ASMR", 2), "stream_cho_asmr2");
        assert_eq!(haishin_first_animation(3, None, false, "Angel", 5), "stream_cho_angel");
    }

    #[test]
    fn haishin_first_animation_matches_table() {
        assert_eq!(
            haishin_first_animation(1, None, false, "Zatudan", 1),
            "stream_cho_kashikoma"
        );

        assert_eq!(haishin_first_animation(5, None, false, "Zatudan", 3), "stream_cho_eeto");
        assert_eq!(haishin_first_animation(5, None, false, "Angel", 4), "stream_cho_peace");
        assert_eq!(
            haishin_first_animation(5, None, false, "Angel", 6),
            "stream_cho_b_angle"
        );
        assert_eq!(
            haishin_first_animation(5, None, false, "Darkness", 2),
            "stream_cho_craziness1"
        );

        assert_eq!(
            haishin_first_animation(5, None, false, "Yamihaishin", 5),
            "stream_ame_yanda_carisma"
        );

        assert_eq!(
            haishin_first_animation(28, None, true, "Zatudan", 1),
            "stream_cho_horror_kashikoma"
        );
        assert_eq!(haishin_first_animation(27, None, true, "Zatudan", 1), "stream_cho_bad");
        assert_eq!(haishin_first_animation(24, None, true, "Zatudan", 1), "");

        assert_eq!(
            haishin_first_animation(5, Some("Grand"), false, "Zatudan", 1),
            "stream_cho_grandend1"
        );
        assert_eq!(
            haishin_first_animation(5, Some("Sucide"), false, "Zatudan", 1),
            "stream_cho_sayonara1"
        );
        assert_eq!(
            haishin_first_animation(5, Some("DarkAngel"), false, "Zatudan", 1),
            "stream_cho_b_idle2_1"
        );
        assert_eq!(
            haishin_first_animation(5, Some("Completed"), false, "Zatudan", 1),
            "stream_cho_akaruku"
        );
    }

    #[test]
    fn haishin_first_animation_clips_exist() {
        let clips = anim::load();
        for alpha in crate::neta::ALPHAS {
            for level in 1..=6 {
                let c = haishin_first_animation(5, None, false, alpha, level);
                if !c.is_empty() {
                    assert!(clips.contains_key(c), "нет клипа первого кадра {alpha} {level}: {c}");
                }
            }
        }
    }

    #[test]
    fn tiered_clips_exist_as_exported_animations() {
        let clips = anim::load();
        let st = StatusManager::new();
        let mut names: Vec<String> = status_face(&st, true);
        for (y, l) in [(10, 10), (65, 10), (85, 10), (10, 65), (10, 85), (85, 85)] {
            for a in [
                Action::Happy,
                Action::WatchSp,
                Action::Movie,
                Action::Gaming,
                Action::GoOut,
            ] {
                names.push(action_clip(a, y, l, false));
            }
            let mut s = StatusManager::new();
            s.set(StatusType::Yami, y);
            s.set(StatusType::Love, l);
            names.extend(status_face(&s, false));
            s.set(StatusType::Stress, 80);
            names.extend(status_face(&s, false));
        }
        let missing: Vec<_> = names.iter().filter(|n| !clips.contains_key(n.as_str())).collect();

        for m in &missing {
            assert!(
                NORMAL.contains(&m.as_str()) || ["stream_ame_smile", "stream_ame_movie"].contains(&m.as_str()),
                "нет клипа {m}"
            );
        }
        assert!(names.iter().filter(|n| clips.contains_key(n.as_str())).count() > 40);
    }
}
