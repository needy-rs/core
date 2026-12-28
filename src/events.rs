use crate::status::{StatusManager, StatusType};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub type Alpha = (&'static str, i32);

#[derive(Debug, Clone)]
pub struct Neta {
    pub got_alpha: HashSet<Alpha>,
    pub used_alpha: HashSet<Alpha>,
}

impl Default for Neta {
    fn default() -> Self {
        let mut got_alpha = HashSet::new();
        got_alpha.insert(("Zatudan", 1));
        Self {
            got_alpha,
            used_alpha: HashSet::new(),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct EventFlags {
    pub is_gedatsu: bool,
    pub is_horror: bool,
    pub is_wrist_cut: bool,
    pub before_wrist_cut: bool,
    pub is_hakkyo: bool,
    pub is_hear_trauma: bool,
    pub is_shurokued: bool,
    pub wishlist: i32,
    pub ending_completed: bool,

    pub now_ending: bool,

    pub ending_meta: bool,
    pub psyche_count: i32,

    pub now_ending_name: Option<String>,
    pub alpha: Option<String>,
    pub alpha_level: i32,
    pub is_open_ginga: bool,
    pub is_juncho: bool,
    pub is_happa_ok: bool,
    pub love_diary: i32,
    pub is_150mil: bool,
    pub is_300mil: bool,
    pub is_500mil: bool,

    pub kyuusi_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayEvent {
    None,

    Event(String),

    ForceOdekakeZikka,

    ChooseEnding,

    Dialog,
}

fn ev(s: &str) -> DayEvent {
    DayEvent::Event(s.to_string())
}

pub fn fetch_day_event(f: &mut EventFlags, st: &StatusManager, neta: &Neta) -> DayEvent {
    use StatusType::*;
    let day = st.get(DayIndex);
    if f.is_gedatsu && day != 30 {
        return DayEvent::None;
    }
    if day == 1 {
        return DayEvent::None;
    }
    if f.ending_completed && day != 1 {
        return DayEvent::Event(format!("Ending_Completed_Day{day}"));
    }
    if neta.used_alpha.contains(&("Angel", 6)) {
        return ev("Ending_DarkAngel");
    }
    match day {
        3 => return ev("Scenario_Yachin"),
        5 => return ev("Event_Wishlist_day1"),
        6 if f.wishlist != 0 => {
            return ev(match f.wishlist {
                1 => "Event_Wishlist_day2_1",
                2 => "Event_Wishlist_day2_2",
                3 => "Event_Wishlist_day2_3",
                _ => "Event_Wishlist_day2_4",
            })
        }
        _ => {}
    }
    if day == 16 && f.is_hear_trauma {
        return ev("YamiHi_SukiHi_3");
    }
    match day {
        20 => return ev("Event_Day20"),
        24 if st.get(Love) >= 80 => return DayEvent::ForceOdekakeZikka,
        _ => {}
    }
    if !f.is_horror && day == 27 && st.get(Follower) >= 500_000 {
        f.is_shurokued = true;
        return ev("Event_MV_shuroku");
    }
    if day == 29 && f.is_shurokued {
        return ev("Event_MV_koukai");
    }
    if day == 30 {
        return DayEvent::ChooseEnding;
    }
    let stress = st.get(Stress);
    if stress >= 80 && !f.is_wrist_cut && f.before_wrist_cut {
        f.is_wrist_cut = true;
        return ev("Status_Stress1_Day");
    }
    f.before_wrist_cut = !f.is_wrist_cut && stress >= 80 && st.get_max(Stress) == 100;
    if f.is_wrist_cut && !f.is_hakkyo && stress == 100 {
        f.is_hakkyo = true;
        return ev("Status_Stress2_Day");
    }
    if day == 25 && f.is_hakkyo && stress >= 80 {
        f.is_horror = true;
        return ev("Scenario_horror_day1_day");
    }
    if f.is_horror {
        match day {
            26 => return ev("Scenario_horror_day2_day"),
            27 => return ev("Scenario_horror_day3_day"),
            28 => return ev("Scenario_horror_day4_day"),
            29 => return ev("Scenario_horror_day5_day"),
            _ => {}
        }
    }
    let fol = st.get(Follower);
    let got = |t: &'static str, l: i32| neta.got_alpha.contains(&(t, l));
    let used = |t: &'static str, l: i32| neta.used_alpha.contains(&(t, l));
    if fol >= 10_000 && !got("Angel", 1) {
        ev("Scenario_Angel1")
    } else if fol >= 30_000 && !got("PR", 1) {
        ev("Scenario_PR1")
    } else if fol >= 100_000 && !got("Angel", 2) {
        ev("Scenario_Angel2")
    } else if fol >= 250_000 && !got("Angel", 3) {
        ev("Scenario_Angel3")
    } else if fol >= 500_000 && !got("Angel", 4) {
        ev("Scenario_Angel4")
    } else if fol >= 1_000_000 && !got("Angel", 5) && !used("Angel", 6) && !f.is_hakkyo {
        ev("Scenario_Angel5")
    } else if fol >= 1_000_000 && !got("Angel", 6) && !used("Angel", 5) && f.is_hakkyo {
        ev("Scenario_Angel6")
    } else if day == 2 {
        ev("Scenario_loop1_day1_day")
    } else {
        DayEvent::Dialog
    }
}

pub struct NightCtx<'a> {
    pub mita_end_distinct: usize,

    pub roll: &'a mut dyn FnMut(u32) -> u32,
}

pub fn fetch_uzagarami(f: &EventFlags, st: &StatusManager) -> Option<&'static str> {
    if f.is_gedatsu || f.ending_completed {
        return None;
    }
    Some(if st.get(StatusType::Stress) >= 80 {
        "Event_CheckBGM"
    } else {
        "Event_Uzagarami_Dokuhaku"
    })
}

pub fn fetch_dialog(st: &StatusManager) -> &'static str {
    if st.get(StatusType::Stress) >= 80 {
        "Event_CheckBGM"
    } else {
        "Event_Uzagarami_Kaiwa"
    }
}

pub fn night_due(part: i32, last_part: i32) -> bool {
    part == 2 && part != last_part
}

pub fn fetch_night_event(f: &mut EventFlags, st: &mut StatusManager, ctx: &mut NightCtx) -> Vec<String> {
    use StatusType::*;
    let one = |s: &str| vec![s.to_string()];
    if f.is_horror || f.ending_completed || f.now_ending {
        return vec![];
    }
    let day = st.get(DayIndex);
    if day == 1 {
        return one("Scenario_loop1_day0_night");
    }
    if f.is_wrist_cut && f.before_wrist_cut {
        f.before_wrist_cut = false;
        return one("Status_Stress1_Night");
    }

    if f.is_hakkyo && st.get_max(Stress) == 100 {
        st.set_max(Stress, 120);
        return one("Status_Stress2_Night");
    }
    if st.get(Stress) >= 120 {
        return one("Ending_Stressful");
    }
    if st.get(Yami) == 0 {
        return one("Ending_Healthy");
    }
    if st.get(Love) == st.get_max(Love) {
        return one("Ending_Sukisuki");
    }
    let yami_max = st.get(Yami) == st.get_max(Yami);
    if (yami_max && (ctx.roll)(100) == 66) || (ctx.mita_end_distinct >= 16 && yami_max && (ctx.roll)(20) == 6) {
        return one("Ending_Megaten");
    }
    if st.get(Love) == 0 {
        return one("Ending_Ntr");
    }
    if f.psyche_count >= 5 && !f.is_gedatsu {
        f.now_ending = true;
        f.ending_meta = true;
        return one("Ending_Meta");
    }
    let mut out: Vec<String> = fetch_uzagarami(f, st).map(|e| e.to_string()).into_iter().collect();
    if day == 2 {
        out.push("Scenario_loop1_day1_night".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: i32) -> StatusManager {
        let mut s = StatusManager::new();
        s.set(StatusType::DayIndex, day);
        s
    }

    #[test]
    fn fixed_day_events() {
        let n = Neta::default();
        let mut f = EventFlags::default();
        assert_eq!(fetch_day_event(&mut f, &at(1), &n), DayEvent::None);
        assert_eq!(
            fetch_day_event(&mut f, &at(2), &n),
            DayEvent::Event("Scenario_loop1_day1_day".into())
        );
        assert_eq!(
            fetch_day_event(&mut f, &at(3), &n),
            DayEvent::Event("Scenario_Yachin".into())
        );
        assert_eq!(fetch_day_event(&mut f, &at(4), &n), DayEvent::Dialog);
        assert_eq!(
            fetch_day_event(&mut f, &at(20), &n),
            DayEvent::Event("Event_Day20".into())
        );
        assert_eq!(fetch_day_event(&mut f, &at(30), &n), DayEvent::ChooseEnding);
        f.wishlist = 3;
        assert_eq!(
            fetch_day_event(&mut f, &at(6), &n),
            DayEvent::Event("Event_Wishlist_day2_3".into())
        );
    }

    #[test]
    fn day24_date_and_follower_milestones() {
        let n = Neta::default();
        let mut f = EventFlags::default();
        let mut s = at(24);
        s.set(StatusType::Love, 80);
        assert_eq!(fetch_day_event(&mut f, &s, &n), DayEvent::ForceOdekakeZikka);
        let mut s = at(8);
        s.set(StatusType::Follower, 10_000);
        assert_eq!(
            fetch_day_event(&mut f, &s, &n),
            DayEvent::Event("Scenario_Angel1".into())
        );
        let mut n2 = Neta::default();
        n2.got_alpha.insert(("Angel", 1));
        assert_eq!(fetch_day_event(&mut f, &s, &n2), DayEvent::Dialog);
    }

    #[test]
    fn follower_milestones_take_one_missing_topic_before_day_two_dialogue() {
        let mut s = at(2);
        let mut f = EventFlags::default();
        let mut n = Neta::default();
        let fallback = ev("Scenario_loop1_day1_day");
        for (threshold, topic, event) in [
            (10_000, ("Angel", 1), "Scenario_Angel1"),
            (30_000, ("PR", 1), "Scenario_PR1"),
            (100_000, ("Angel", 2), "Scenario_Angel2"),
            (250_000, ("Angel", 3), "Scenario_Angel3"),
            (500_000, ("Angel", 4), "Scenario_Angel4"),
            (1_000_000, ("Angel", 5), "Scenario_Angel5"),
        ] {
            s.set(StatusType::Follower, threshold - 1);
            assert_eq!(fetch_day_event(&mut f, &s, &n), fallback);
            s.set(StatusType::Follower, threshold);
            assert_eq!(fetch_day_event(&mut f, &s, &n), ev(event));
            s.set(StatusType::Follower, 1_000_000);
            assert_eq!(fetch_day_event(&mut f, &s, &n), ev(event));
            n.got_alpha.insert(topic);
        }
        assert_eq!(fetch_day_event(&mut f, &s, &n), fallback);
        f.is_hakkyo = true;
        assert_eq!(fetch_day_event(&mut f, &s, &n), ev("Scenario_Angel6"));
        n.used_alpha.insert(("Angel", 5));
        assert_eq!(fetch_day_event(&mut f, &s, &n), fallback);
    }

    #[test]
    fn day24_outing_preserves_pending_stress_until_love_falls_below_80() {
        let mut s = at(24);
        let mut f = EventFlags {
            before_wrist_cut: true,
            ..Default::default()
        };
        let n = Neta::default();
        s.set(StatusType::Stress, 80);
        s.set(StatusType::Follower, 10_000);
        s.set(StatusType::Love, 80);
        assert_eq!(fetch_day_event(&mut f, &s, &n), DayEvent::ForceOdekakeZikka);
        assert!(f.before_wrist_cut && !f.is_wrist_cut);
        s.set(StatusType::Love, 79);
        assert_eq!(fetch_day_event(&mut f, &s, &n), ev("Status_Stress1_Day"));
        assert!(f.before_wrist_cut && f.is_wrist_cut);
    }

    #[test]
    fn day25_stress_escalation_preempts_horror_and_active_horror_skips_recording() {
        use StatusType::*;
        let mut s = at(25);
        let mut f = EventFlags {
            is_wrist_cut: true,
            ..Default::default()
        };
        let n = Neta::default();
        s.set(Follower, 500_000);
        s.set(Stress, 100);
        assert_eq!(fetch_day_event(&mut f, &s, &n), ev("Status_Stress2_Day"));
        assert!(f.is_hakkyo && !f.is_horror);
        s.set(Stress, 79);
        assert_eq!(fetch_day_event(&mut f, &s, &n), ev("Scenario_Angel1"));
        assert!(!f.is_horror);
        s.set(Stress, 80);
        assert_eq!(fetch_day_event(&mut f, &s, &n), ev("Scenario_horror_day1_day"));
        assert!(f.is_horror);
        s.set(Stress, 79);
        for day in 26..=29 {
            s.set(DayIndex, day);
            let expected = format!("Scenario_horror_day{}_day", day - 24);
            assert_eq!(fetch_day_event(&mut f, &s, &n), ev(&expected));
            assert!(!f.is_shurokued);
        }
    }

    #[test]
    fn stress_warning_resets_below_80_and_checks_the_cap_only_when_arming() {
        use StatusType::*;
        let mut s = at(7);
        let mut f = EventFlags::default();
        let n = Neta::default();
        for (day, stress, cap, pending) in [
            (7, 80, 100, true),
            (8, 79, 100, false),
            (9, 80, 120, false),
            (10, 80, 100, true),
        ] {
            s.set(DayIndex, day);
            s.set_max(Stress, cap);
            s.set(Stress, stress);
            assert_eq!(fetch_day_event(&mut f, &s, &n), DayEvent::Dialog, "day {day}");
            assert_eq!(f.before_wrist_cut, pending, "day {day}");
            assert!(!f.is_wrist_cut);
        }
        s.set(DayIndex, 11);
        s.set_max(Stress, 120);
        assert_eq!(fetch_day_event(&mut f, &s, &n), ev("Status_Stress1_Day"));
        assert!(f.is_wrist_cut && f.before_wrist_cut);
    }

    #[test]
    fn wrist_cut_chain_and_horror() {
        let n = Neta::default();
        let mut f = EventFlags::default();
        let mut s = at(10);
        s.set(StatusType::Stress, 85);
        assert_eq!(fetch_day_event(&mut f, &s, &n), DayEvent::Dialog);
        assert!(f.before_wrist_cut);
        assert_eq!(
            fetch_day_event(&mut f, &s, &n),
            DayEvent::Event("Status_Stress1_Day".into())
        );
        assert!(f.is_wrist_cut);
        s.set(StatusType::Stress, 100);
        assert_eq!(
            fetch_day_event(&mut f, &s, &n),
            DayEvent::Event("Status_Stress2_Day".into())
        );
        assert!(f.is_hakkyo);
        let mut s = at(25);
        s.set(StatusType::Stress, 90);
        assert_eq!(
            fetch_day_event(&mut f, &s, &n),
            DayEvent::Event("Scenario_horror_day1_day".into())
        );
        assert!(f.is_horror);
        assert_eq!(
            fetch_day_event(&mut f, &at(27), &n),
            DayEvent::Event("Scenario_horror_day3_day".into())
        );
    }

    #[test]
    fn gedatsu_and_completed_override() {
        let n = Neta::default();
        let mut f = EventFlags {
            is_gedatsu: true,
            ..Default::default()
        };
        assert_eq!(fetch_day_event(&mut f, &at(7), &n), DayEvent::None);
        assert_eq!(fetch_day_event(&mut f, &at(30), &n), DayEvent::ChooseEnding);
        let mut f = EventFlags {
            ending_completed: true,
            ..Default::default()
        };
        assert_eq!(
            fetch_day_event(&mut f, &at(9), &n),
            DayEvent::Event("Ending_Completed_Day9".into())
        );
    }

    #[test]
    fn night_runs_after_load_and_only_once() {
        assert!(night_due(2, -1), "загрузка ночью должна запросить ночное событие");
        assert!(!night_due(2, 2), "повторный кадр не дублирует событие");
        assert!(!night_due(1, -1));
    }

    #[test]
    fn night_event_branches() {
        let mut never = |_n: u32| 99u32;
        let mut ctx = NightCtx {
            mita_end_distinct: 0,
            roll: &mut never,
        };
        let mut f = EventFlags::default();
        let mut s = at(1);
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Scenario_loop1_day0_night"]
        );
        let mut s = at(2);
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Event_Uzagarami_Dokuhaku", "Scenario_loop1_day1_night"]
        );
        s.set(StatusType::Stress, 85);
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Event_CheckBGM", "Scenario_loop1_day1_night"]
        );
        let mut s = at(5);
        s.set(StatusType::Stress, 120);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Stressful"]);
        let mut s = at(5);
        s.set(StatusType::Yami, 0);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Healthy"]);
        let mut s = at(5);
        s.set(StatusType::Love, 100);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Sukisuki"]);
        let mut s = at(5);
        s.set(StatusType::Love, 0);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Ntr"]);
    }

    #[test]
    fn pending_hakkyo_max_raise_precedes_stress_120() {
        let mut never = |_n: u32| 99u32;
        let mut ctx = NightCtx {
            mita_end_distinct: 0,
            roll: &mut never,
        };
        let mut f = EventFlags {
            is_hakkyo: true,
            is_wrist_cut: true,
            ..Default::default()
        };
        let mut s = at(10);
        s.set(StatusType::Stress, 120);
        assert_eq!(s.get_max(StatusType::Stress), 100);
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Status_Stress2_Night"]
        );
        assert_eq!(s.get_max(StatusType::Stress), 120);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Stressful"]);

        let mut f = EventFlags {
            is_hakkyo: true,
            is_wrist_cut: true,
            ..Default::default()
        };
        let mut s = at(10);
        s.set(StatusType::Stress, 100);
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Status_Stress2_Night"]
        );
        assert_eq!(s.get_max(StatusType::Stress), 120);
        s.set(StatusType::Stress, 120);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Stressful"]);
    }

    #[test]
    fn night_stress_gates_megaten_and_meta() {
        let mut never = |_n: u32| 99u32;
        let mut ctx = NightCtx {
            mita_end_distinct: 0,
            roll: &mut never,
        };
        let mut f = EventFlags {
            is_wrist_cut: true,
            before_wrist_cut: true,
            ..Default::default()
        };
        let mut s = at(10);
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Status_Stress1_Night"]
        );
        assert!(!f.before_wrist_cut);
        f.is_hakkyo = true;
        assert_eq!(
            fetch_night_event(&mut f, &mut s, &mut ctx),
            vec!["Status_Stress2_Night"]
        );
        assert_eq!(s.get_max(StatusType::Stress), 120);

        let mut hit = |n: u32| if n == 100 { 66 } else { 0 };
        let mut ctx2 = NightCtx {
            mita_end_distinct: 0,
            roll: &mut hit,
        };
        let mut f = EventFlags::default();
        let mut s = at(10);
        s.set(StatusType::Yami, 100);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx2), vec!["Ending_Megaten"]);

        let mut f = EventFlags {
            psyche_count: 5,
            ..Default::default()
        };
        let mut s = at(10);
        assert_eq!(fetch_night_event(&mut f, &mut s, &mut ctx), vec!["Ending_Meta"]);
        assert!(f.ending_meta && f.now_ending);

        assert!(fetch_night_event(&mut f, &mut s, &mut ctx).is_empty());
    }

    #[test]
    fn trauma_and_recording_preempt_stress_and_follower_events() {
        use StatusType::*;
        let mut f = EventFlags {
            is_hear_trauma: true,
            ..Default::default()
        };
        let mut s = at(16);
        let neta = Neta::default();
        s.set(Stress, 80);
        s.set(Follower, 500_000);
        assert_eq!(fetch_day_event(&mut f, &s, &neta), ev("YamiHi_SukiHi_3"));
        assert!(!f.before_wrist_cut);
        s.set(DayIndex, 27);
        s.set(Follower, 499_999);
        assert_eq!(fetch_day_event(&mut f, &s, &neta), ev("Scenario_Angel1"));
        assert!(f.before_wrist_cut && !f.is_shurokued);
        s.set(Follower, 500_000);
        assert_eq!(fetch_day_event(&mut f, &s, &neta), ev("Event_MV_shuroku"));
        assert!(f.is_shurokued && !f.is_wrist_cut);
        s.set(DayIndex, 29);
        s.set(Follower, 0);
        assert_eq!(fetch_day_event(&mut f, &s, &neta), ev("Event_MV_koukai"));
        assert!(f.before_wrist_cut && !f.is_wrist_cut);
    }

    #[test]
    fn uzagarami_and_dialog() {
        let mut s = at(3);
        let mut f = EventFlags::default();
        assert_eq!(fetch_uzagarami(&f, &s), Some("Event_Uzagarami_Dokuhaku"));
        assert_eq!(fetch_dialog(&s), "Event_Uzagarami_Kaiwa");
        for stress in [60, 79] {
            s.set(StatusType::Stress, stress);
            assert_eq!(fetch_uzagarami(&f, &s), Some("Event_Uzagarami_Dokuhaku"));
            assert_eq!(fetch_dialog(&s), "Event_Uzagarami_Kaiwa");
        }
        s.set(StatusType::Stress, 80);
        assert_eq!(fetch_uzagarami(&f, &s), Some("Event_CheckBGM"));
        assert_eq!(fetch_dialog(&s), "Event_CheckBGM");
        f.is_gedatsu = true;
        assert_eq!(fetch_uzagarami(&f, &s), None);
    }
}
