use crate::status::{StatusManager, StatusType};

pub fn choose_command(action: &str, st: &StatusManager, is_today_gangimari: bool) -> Option<String> {
    use StatusType::*;
    let yami = st.get(Yami);
    let love = st.get(Love);
    let part = st.get(DayPart);
    let f = st.get(Follower);
    let s = |x: &str| Some(x.to_string());
    match action {
        "SleepToTwilight" => s("SleepToTwilight1"),
        "SleepToNight" => s(if part == 0 { "SleepToNight2" } else { "SleepToNight1" }),
        "SleepToTomorrow" => s(match part {
            0 => "SleepToTomorrow3",
            1 => "SleepToTomorrow2",
            _ => "SleepToTomorrow1",
        }),
        a if a.starts_with("Odekake") && crate::cmd::find(crate::cmd::all(), a).is_some() => s(a),
        "PlayIchatuku" => s(if love < 40 {
            "PlayIchatukuTalk"
        } else if love >= 80 {
            "PlayIchatukuKizu"
        } else {
            "PlayIchatukuIchatuku"
        }),
        "PlayMakeLove" => s(if is_today_gangimari {
            "PlayKimeLove"
        } else {
            "PlayMakeLove"
        }),
        "OkusuriDaypassModerate"
        | "OkusuriPuronModerate"
        | "OkusuriHipuronModerate"
        | "OkusuriPsyche"
        | "EntameGame" => s(action),
        "OkusuriDaypassOverdose" => s(match yami {
            y if y < 20 => "OkusuriDaypassOverdoseY1",
            y if y < 40 => "OkusuriDaypassOverdoseY2",
            y if y < 60 => "OkusuriDaypassOverdoseY3",
            y if y < 80 => "OkusuriDaypassOverdoseY4",
            _ => "OkusuriDaypassOverdoseY5",
        }),
        "OkusuriPuronOverdose" => s(match yami {
            y if y < 40 => "OkusuriPuronOverdoseY2",
            y if y < 60 => "OkusuriPuronOverdoseY3",
            y if y < 80 => "OkusuriPuronOverdoseY4",
            _ => "OkusuriPuronOverdoseY5",
        }),
        "OkusuriHiPuronOverdose" => s(match yami {
            y if y < 60 => "OkusuriHiPuronOverdoseY3",
            y if y < 80 => "OkusuriHiPuronOverdoseY4",
            _ => "OkusuriHiPuronOverdoseY5",
        }),
        "OkusuriHappa" => s(if yami < 80 { "OkusuriHappaY4" } else { "OkusuriHappaY5" }),
        "Darkness" => s(if st.get(Stress) < 120 {
            "DarknessS1"
        } else {
            "DarknessS2"
        }),
        "EntameMoviezzzzz" | "EntameTVzzzzz" | "InternetYoutube" => s("InternetYoutube"),
        "InternetPoketter" => s(if f >= 100_000 {
            "InternetPoketterPoem"
        } else if f >= 10_000 {
            if yami >= 60 {
                "InternetPoketterF1Y45"
            } else if yami >= 40 {
                "InternetPoketterF0Y45"
            } else {
                "InternetPoketterF1Y12"
            }
        } else if yami >= 20 {
            "InternetPoketterF0Y45"
        } else {
            "InternetPoketterF0Y12"
        }),
        "InternetPoketterEgosa" => s("InternetPoketterF0Y3"),
        "Internet2ch" => s(if yami >= 60 {
            "Internet2chY45"
        } else if yami < 40 {
            "Internet2chY12"
        } else {
            "Internet2chY3"
        }),
        "InternetDeai" => s("InternetDeai2"),
        _ => None,
    }
}

pub fn sets_gangimari(cmd_id: &str) -> bool {
    crate::cmd::find(crate::cmd::all(), cmd_id).is_some_and(|row| {
        matches!(
            row.parent_act.as_str(),
            "OkusuriDaypassOverdose"
                | "OkusuriPuronOverdose"
                | "OkusuriHiPuronOverdose"
                | "OkusuriHappa"
                | "OkusuriPsyche"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmd;

    fn st(yami: i32, love: i32, part: i32, f: i32) -> StatusManager {
        let mut s = StatusManager::new();
        s.set(StatusType::Yami, yami);
        s.set(StatusType::Love, love);
        s.set(StatusType::DayPart, part);
        s.set(StatusType::Follower, f);
        s
    }

    #[test]
    fn action_type_dispatch_and_global_availability() {
        use crate::game::{ActionStatus, Game};
        let source = std::fs::read_to_string("decomp/ngov3/ActionType.cs").unwrap();
        let actions: Vec<_> = source
            .split_once('{')
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0
            .split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .collect();
        assert_eq!(actions.len(), 43);
        let mut game = Game::new();
        game.status.set(StatusType::DayPart, 0);
        let mut resolved = 0;
        for action in actions {
            game.commands_enabled = false;
            assert_eq!(game.action_status(action), ActionStatus::Yada, "{action}");
            game.commands_enabled = true;
            assert_eq!(game.action_status(action), ActionStatus::Executable, "{action}");
            let result = choose_command(action, &game.status, false);
            if matches!(action, "Haishin" | "None") {
                assert_eq!(result, None, "{action}");
                continue;
            }
            let id = result.unwrap_or_else(|| panic!("{action}"));
            assert!(cmd::find(cmd::all(), &id).is_some(), "{action}: {id}");
            resolved += 1;
        }
        assert_eq!(resolved, 41);
    }

    #[test]
    fn command_thresholds_and_poketter_intersections() {
        for (yami, tier, board, low, middle) in [
            (19, 1, "Y12", "F0Y12", "F1Y12"),
            (20, 2, "Y12", "F0Y45", "F1Y12"),
            (39, 2, "Y12", "F0Y45", "F1Y12"),
            (40, 3, "Y3", "F0Y45", "F0Y45"),
            (59, 3, "Y3", "F0Y45", "F0Y45"),
            (60, 4, "Y45", "F0Y45", "F1Y45"),
            (79, 4, "Y45", "F0Y45", "F1Y45"),
            (80, 5, "Y45", "F0Y45", "F1Y45"),
        ] {
            let state = st(yami, 0, 0, 1);
            for (action, minimum) in [
                ("OkusuriDaypassOverdose", 1),
                ("OkusuriPuronOverdose", 2),
                ("OkusuriHiPuronOverdose", 3),
                ("OkusuriHappa", 4),
            ] {
                assert_eq!(
                    choose_command(action, &state, false),
                    Some(format!("{action}Y{}", minimum.max(tier))),
                    "{yami}"
                );
            }
            assert_eq!(
                choose_command("Internet2ch", &state, false),
                Some(format!("Internet2ch{board}"))
            );
            for (followers, suffix) in [(9_999, low), (10_000, middle), (99_999, middle), (100_000, "Poem")] {
                let state = st(yami, 0, 0, followers);
                assert_eq!(
                    choose_command("InternetPoketter", &state, false),
                    Some(format!("InternetPoketter{suffix}")),
                    "{yami}/{followers}"
                );
            }
        }
        for (love, suffix) in [(39, "Talk"), (40, "Ichatuku"), (79, "Ichatuku"), (80, "Kizu")] {
            assert_eq!(
                choose_command("PlayIchatuku", &st(0, love, 0, 1), false),
                Some(format!("PlayIchatuku{suffix}"))
            );
        }
    }

    #[test]
    fn branches_by_status() {
        let c = |a: &str, s: &StatusManager| choose_command(a, s, false).unwrap();
        assert_eq!(c("PlayIchatuku", &st(0, 10, 0, 1)), "PlayIchatukuTalk");
        assert_eq!(c("PlayIchatuku", &st(0, 40, 0, 1)), "PlayIchatukuIchatuku");
        assert_eq!(c("PlayIchatuku", &st(0, 80, 0, 1)), "PlayIchatukuKizu");
        assert_eq!(
            choose_command("PlayMakeLove", &st(0, 0, 0, 1), true).unwrap(),
            "PlayKimeLove"
        );
        assert_eq!(c("PlayMakeLove", &st(0, 0, 0, 1)), "PlayMakeLove");
        assert_eq!(c("SleepToTomorrow", &st(0, 0, 0, 1)), "SleepToTomorrow3");
        assert_eq!(c("SleepToTomorrow", &st(0, 0, 1, 1)), "SleepToTomorrow2");
        assert_eq!(c("SleepToTomorrow", &st(0, 0, 2, 1)), "SleepToTomorrow1");
        assert_eq!(c("SleepToNight", &st(0, 0, 0, 1)), "SleepToNight2");
        assert_eq!(
            c("OkusuriDaypassOverdose", &st(19, 0, 0, 1)),
            "OkusuriDaypassOverdoseY1"
        );
        assert_eq!(
            c("OkusuriDaypassOverdose", &st(80, 0, 0, 1)),
            "OkusuriDaypassOverdoseY5"
        );
        assert_eq!(c("OkusuriPuronOverdose", &st(0, 0, 0, 1)), "OkusuriPuronOverdoseY2");
        assert_eq!(c("OkusuriHappa", &st(79, 0, 0, 1)), "OkusuriHappaY4");
        assert_eq!(c("OkusuriHappa", &st(80, 0, 0, 1)), "OkusuriHappaY5");
        assert_eq!(c("Internet2ch", &st(70, 0, 0, 1)), "Internet2chY45");
        assert_eq!(c("Internet2ch", &st(50, 0, 0, 1)), "Internet2chY3");
        assert_eq!(c("Internet2ch", &st(10, 0, 0, 1)), "Internet2chY12");
        assert_eq!(c("InternetPoketter", &st(10, 0, 0, 200_000)), "InternetPoketterPoem");
        assert_eq!(c("InternetPoketter", &st(70, 0, 0, 20_000)), "InternetPoketterF1Y45");
        assert_eq!(c("InternetPoketter", &st(45, 0, 0, 20_000)), "InternetPoketterF0Y45");
        assert_eq!(c("InternetPoketter", &st(10, 0, 0, 20_000)), "InternetPoketterF1Y12");
        assert_eq!(c("InternetPoketter", &st(25, 0, 0, 100)), "InternetPoketterF0Y45");
        assert_eq!(c("InternetPoketter", &st(5, 0, 0, 100)), "InternetPoketterF0Y12");
        assert_eq!(c("InternetDeai", &st(0, 0, 0, 1)), "InternetDeai2");
        assert_eq!(c("EntameTVzzzzz", &st(0, 0, 0, 1)), "InternetYoutube");
        assert!(choose_command("Haishin", &st(0, 0, 0, 1), false).is_none());
        assert!(choose_command("None", &st(0, 0, 0, 1), false).is_none());
    }

    #[test]
    fn outings_require_a_registered_destination() {
        let state = st(0, 0, 0, 1);
        for id in ["Odekake", "OdekakeUnknown", "OdekakeHospital2"] {
            assert_eq!(choose_command(id, &state, false), None);
        }
        for cmd in cmd::all().iter().filter(|c| c.parent_act.starts_with("Odekake")) {
            assert_eq!(
                choose_command(&cmd.parent_act, &state, false).as_deref(),
                Some(cmd.id.as_str())
            );
        }
    }

    #[test]
    fn darkness_by_stress() {
        let mut s = st(0, 0, 0, 1);
        s.set(StatusType::Stress, 100);
        assert_eq!(choose_command("Darkness", &s, false).unwrap(), "DarknessS1");
        s.set_max(StatusType::Stress, 150);
        s.set(StatusType::Stress, 119);
        assert_eq!(choose_command("Darkness", &s, false).unwrap(), "DarknessS1");
        s.set(StatusType::Stress, 120);
        assert_eq!(choose_command("Darkness", &s, false).unwrap(), "DarknessS2");
    }

    #[test]
    fn every_result_is_a_real_command_in_the_table() {
        let cmds = cmd::load_all();
        let actions = [
            "SleepToTwilight",
            "SleepToNight",
            "SleepToTomorrow",
            "OdekakeNakano",
            "OdekakeShibuya",
            "OdekakeGinga",
            "PlayIchatuku",
            "PlayMakeLove",
            "OkusuriDaypassModerate",
            "OkusuriDaypassOverdose",
            "OkusuriPuronModerate",
            "OkusuriPuronOverdose",
            "OkusuriHipuronModerate",
            "OkusuriHiPuronOverdose",
            "OkusuriHappa",
            "OkusuriPsyche",
            "Darkness",
            "EntameGame",
            "InternetYoutube",
            "InternetPoketter",
            "Internet2ch",
            "InternetDeai",
            "InternetPoketterEgosa",
        ];
        for a in actions {
            for yami in [0, 25, 45, 65, 85] {
                for part in 0..3 {
                    for (love, f, gang) in [(10, 1, false), (90, 500_000, true)] {
                        let id = choose_command(a, &st(yami, love, part, f), gang).unwrap_or_else(|| panic!("{a}"));
                        assert!(cmd::find(&cmds, &id).is_some(), "{a} → {id} нет в таблице команд");
                    }
                }
            }
        }
    }

    #[test]
    fn gangimari_requires_a_registered_command_with_a_source_trigger() {
        let mut triggers = std::collections::BTreeSet::new();
        for entry in std::fs::read_dir("decomp/ngov3").unwrap() {
            let path = entry.unwrap().path();
            let Some(id) = path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .strip_prefix("Action_")
                .and_then(|name| name.strip_suffix(".cs"))
            else {
                continue;
            };
            if std::fs::read_to_string(&path)
                .unwrap()
                .contains("isTodayGangimari = true;")
            {
                triggers.insert(id.to_owned());
            }
        }
        assert_eq!(triggers.len(), 15);
        for row in cmd::all() {
            assert_eq!(sets_gangimari(&row.id), triggers.remove(&row.id), "{}", row.id);
        }
        assert!(triggers.is_empty());
        for id in [
            "OkusuriDaypassOverdose",
            "OkusuriPuronOverdoseY1",
            "OkusuriHiPuronOverdoseY2",
            "OkusuriHappaY6",
        ] {
            assert!(!sets_gangimari(id), "{id}");
        }
    }

    #[test]
    fn only_overdoses_set_gangimari() {
        for id in [
            "OkusuriDaypassOverdoseY1",
            "OkusuriPuronOverdoseY2",
            "OkusuriHiPuronOverdoseY3",
            "OkusuriHappaY4",
            "OkusuriHappaY5",
            "OkusuriPsyche",
        ] {
            assert!(sets_gangimari(id), "{id}");
        }
        for id in [
            "OkusuriDaypassModerate",
            "OkusuriPuronModerate",
            "OkusuriHipuronModerate",
            "Zatudan_1",
            "OdekakeShibuya",
            "Haishin",
        ] {
            assert!(!sets_gangimari(id), "{id}");
        }
    }
}
