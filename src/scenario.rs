use crate::events::{EventFlags, Neta};
use crate::status::{StatusManager, StatusType};

/// Порт `EventManager.FetchScenarioEvent`: сюжетные события утра по дню и статам.
/// Возвращает `(было ли событие, очередь событий)`; `NightKaiwaSeparator` — служебный разделитель в очереди.
pub fn fetch_scenario_event(
    f: &mut EventFlags,
    st: &StatusManager,
    neta: &Neta,
    roll: &mut dyn FnMut(u32) -> u32,
) -> (bool, Vec<String>) {
    use StatusType::*;
    let sep = "NightKaiwaSeparator";
    let q = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    if f.is_horror || f.ending_completed {
        return (false, vec![]);
    }
    let day = st.get(DayIndex);
    let fol = st.get(Follower);
    let love = st.get(Love);
    let yami = st.get(Yami);

    if day == 8 && fol < 10_000 {
        return (true, q(&["Scenario_Yachin_Aseri"]));
    }
    if day == 10 {
        return if fol >= 10_000 {
            (true, q(&[sep, "Scenario_Achieved_Aim"]))
        } else {
            (true, q(&["Ending_Jikka"]))
        };
    }
    let mut out: Vec<String> = vec![];
    if day == 14 {
        if fol >= 100_000 {
            out.push("Scenario_start_follower_high".into());
            f.is_juncho = true;
        } else {
            out.push("Scenario_start_follower_low".into());
            f.is_juncho = false;
        }
    }
    if day == 15 {
        if love >= 60 && yami >= 60 {
            f.is_hear_trauma = true;
            out.extend(q(&["Event_LongLine", "Scenario_trauma_bimyou"]));
        } else {
            f.is_hear_trauma = false;
            out.push("Event_Dialog".into());
        }
    }
    let j = f.is_juncho;
    match day {
        17 => {
            if fol > 250_000 {
                f.is_juncho = true;
            }
            let j = f.is_juncho;
            f.is_happa_ok = yami >= 60;
            let name = match (yami >= 60, j, love >= 60) {
                (true, true, true) => "Scenario_happa_yamitoraikeike",
                (true, true, false) => "Scenario_happa_yamihateikeike",
                (true, false, true) => "Scenario_happa_yamitora",
                (true, false, false) => "Scenario_happa_yamihate",
                (false, true, true) => "Scenario_happa_kentoraikeike",
                (false, true, false) => "Scenario_happa_kenhateikeike",
                (false, false, true) => "Scenario_happa_kentora",
                (false, false, false) => "Scenario_happa_kenhate",
            };
            out.extend(q(&[sep, name]));
            return (true, out);
        }
        22 => {
            let name = if fol >= 250_000 {
                "Scenario_topstreamer_yadakenjoikeike"
            } else if yami >= 60 {
                "Scenario_topstreamer_trahappa"
            } else {
                "Scenario_topstreamer_trakenjo"
            };
            out.extend(q(&[sep, name]));
            return (true, out);
        }
        23 => {
            f.love_diary = if love < 20 { 1 } else if love < 40 { 2 } else if love < 80 { 3 } else { 4 };
            if love >= 80 {
                out.push("Scenario_jikka".into());
                return (true, out);
            }
        }
        27 => {
            let name = if fol >= 1_000_000 {
                match (love >= 80, yami >= 60, j) {
                    (true, true, true) => "Scenario_topstreamer_trahappaikeike",
                    (true, true, false) => "Scenario_topstreamer_trahappaikeikeatonobi",
                    (true, false, true) => "Scenario_topstreamer_trakenjoikeike",
                    (true, false, false) => "Scenario_topstreamer_trakenjoikeikeatonobi",
                    (false, _, true) => "Scenario_topstreamer_yadahappakeike",
                    (false, _, false) => "Scenario_topstreamer_yadahappakeikeatonobi",
                }
            } else if fol >= 500_000 {
                "Scenario_topstreamer_yadahappa"
            } else {
                "Scenario_topstreamer_yadakenjo"
            };
            out.extend(q(&[sep, name]));
            return (true, out);
        }
        _ => {}
    }
    if !f.is_open_ginga && neta.used_alpha.contains(&("Kaidan", 5)) {
        out.extend(q(&[sep, "Event_OpenGinga"]));
        return (true, out);
    }
    if fol >= 1_500_000 && !f.is_150mil {
        f.is_150mil = true;
        out.push("Event_150mil".into());
        return (true, out);
    }
    if fol >= 3_000_000 && !f.is_300mil {
        f.is_300mil = true;
        out.push("Event_300mil".into());
        return (true, out);
    }
    if fol >= 5_000_000 && !f.is_500mil {
        f.is_500mil = true;
        out.push("Event_500mil".into());
        return (true, out);
    }
    if fol >= 9_999_999 {
        out.push("Ending_Ideon".into());
        return (true, out);
    }
    // дни 14/15 могли добавить события без `return` — функция продолжает, как в оригинале
    let r = roll(100);
    match r {
        0..=4 => {
            out.push(format!("Event_jinsei{r}"));
            return (true, out);
        }
        5 if !st.is_today_haishined => {
            out.push("Event_Nerarenai_Night".into());
            return (true, out);
        }
        _ => {}
    }
    (false, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: i32, fol: i32, love: i32, yami: i32) -> StatusManager {
        let mut s = StatusManager::new();
        s.set(StatusType::DayIndex, day);
        s.set(StatusType::Follower, fol);
        s.set(StatusType::Love, love);
        s.set(StatusType::Yami, yami);
        s
    }

    fn run(day: i32, fol: i32, love: i32, yami: i32, f: &mut EventFlags) -> (bool, Vec<String>) {
        fetch_scenario_event(f, &at(day, fol, love, yami), &Neta::default(), &mut |_| 99)
    }

    #[test]
    fn fixed_days() {
        let mut f = EventFlags::default();
        assert_eq!(run(8, 100, 0, 0, &mut f), (true, vec!["Scenario_Yachin_Aseri".to_string()]));
        assert_eq!(run(8, 20_000, 0, 0, &mut f), (false, vec![]));
        assert_eq!(run(10, 20_000, 0, 0, &mut f).1, vec!["NightKaiwaSeparator", "Scenario_Achieved_Aim"]);
        assert_eq!(run(10, 5, 0, 0, &mut f).1, vec!["Ending_Jikka"]);
        assert_eq!(run(23, 1, 85, 0, &mut f).1, vec!["Scenario_jikka"]);
        assert_eq!(f.love_diary, 4);
        run(23, 1, 10, 0, &mut f);
        assert_eq!(f.love_diary, 1);
    }

    #[test]
    fn day14_15_set_flags_and_fall_through() {
        let mut f = EventFlags::default();
        let (ret, q) = run(14, 200_000, 0, 0, &mut f);
        assert!(!ret && f.is_juncho && q == vec!["Scenario_start_follower_high"]);
        let (_, q) = run(14, 50, 0, 0, &mut f);
        assert!(!f.is_juncho && q == vec!["Scenario_start_follower_low"]);
        let (_, q) = run(15, 50, 70, 70, &mut f);
        assert!(f.is_hear_trauma && q == vec!["Event_LongLine", "Scenario_trauma_bimyou"]);
        let (_, q) = run(15, 50, 10, 70, &mut f);
        assert!(!f.is_hear_trauma && q == vec!["Event_Dialog"]);
    }

    #[test]
    fn day17_eight_branches() {
        for (yami, juncho_fol, love, want) in [
            (70, 300_000, 70, "Scenario_happa_yamitoraikeike"),
            (70, 300_000, 10, "Scenario_happa_yamihateikeike"),
            (70, 100, 70, "Scenario_happa_yamitora"),
            (70, 100, 10, "Scenario_happa_yamihate"),
            (10, 300_000, 70, "Scenario_happa_kentoraikeike"),
            (10, 300_000, 10, "Scenario_happa_kenhateikeike"),
            (10, 100, 70, "Scenario_happa_kentora"),
            (10, 100, 10, "Scenario_happa_kenhate"),
        ] {
            let mut f = EventFlags::default();
            let (ret, q) = run(17, juncho_fol, love, yami, &mut f);
            assert!(ret);
            assert_eq!(q, vec!["NightKaiwaSeparator", want]);
            assert_eq!(f.is_happa_ok, yami >= 60);
        }
    }

    #[test]
    fn day22_and_27() {
        let mut f = EventFlags::default();
        assert_eq!(run(22, 300_000, 0, 0, &mut f).1[1], "Scenario_topstreamer_yadakenjoikeike");
        assert_eq!(run(22, 100, 0, 70, &mut f).1[1], "Scenario_topstreamer_trahappa");
        assert_eq!(run(22, 100, 0, 0, &mut f).1[1], "Scenario_topstreamer_trakenjo");
        assert_eq!(run(27, 100, 0, 0, &mut f).1[1], "Scenario_topstreamer_yadakenjo");
        assert_eq!(run(27, 600_000, 0, 0, &mut f).1[1], "Scenario_topstreamer_yadahappa");
        f.is_juncho = true;
        assert_eq!(run(27, 2_000_000, 90, 70, &mut f).1[1], "Scenario_topstreamer_trahappaikeike");
        f.is_juncho = false;
        assert_eq!(run(27, 2_000_000, 90, 10, &mut f).1[1], "Scenario_topstreamer_trakenjoikeikeatonobi");
        assert_eq!(run(27, 2_000_000, 10, 10, &mut f).1[1], "Scenario_topstreamer_yadahappakeikeatonobi");
    }

    #[test]
    fn milestones_once_and_random_events() {
        let mut f = EventFlags::default();
        assert_eq!(run(12, 1_500_000, 0, 0, &mut f).1, vec!["Event_150mil"]);
        assert!(f.is_150mil);
        assert!(!run(12, 1_500_000, 0, 0, &mut f).0, "второй раз не срабатывает");
        // вехи идут по очереди, затем финал на максимуме подписчиков
        assert_eq!(run(12, 9_999_999, 0, 0, &mut f).1, vec!["Event_300mil"]);
        assert_eq!(run(12, 9_999_999, 0, 0, &mut f).1, vec!["Event_500mil"]);
        assert_eq!(run(12, 9_999_999, 0, 0, &mut f).1, vec!["Ending_Ideon"]);
        let mut seq = [3u32];
        let (ret, q) = fetch_scenario_event(&mut f, &at(12, 100, 0, 0), &Neta::default(), &mut |_| seq[0]);
        assert!(ret && q == vec!["Event_jinsei3"]);
        seq[0] = 5;
        let (ret, q) = fetch_scenario_event(&mut f, &at(12, 100, 0, 0), &Neta::default(), &mut |_| seq[0]);
        assert!(ret && q == vec!["Event_Nerarenai_Night"]);
        let mut st = at(12, 100, 0, 0);
        st.is_today_haishined = true;
        assert!(!fetch_scenario_event(&mut f, &st, &Neta::default(), &mut |_| 5).0);
        f.is_horror = true;
        assert_eq!(run(10, 1, 0, 0, &mut f), (false, vec![]));
    }

    #[test]
    fn ginga_event_from_used_kaidan5() {
        let mut f = EventFlags::default();
        let mut n = Neta::default();
        n.used_alpha.insert(("Kaidan", 5));
        let (ret, q) = fetch_scenario_event(&mut f, &at(12, 100, 0, 0), &n, &mut |_| 99);
        assert!(ret && q == vec!["NightKaiwaSeparator", "Event_OpenGinga"]);
    }
}
