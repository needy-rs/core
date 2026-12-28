use crate::cmd::Cmd;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusType {
    Tension,
    ThisLoopHaishinCount,
    Follower,
    Stress,
    Love,
    Yami,
    DayIndex,
    DayPart,
    Wadaisei,
    OkusuriedCounter,
    OirokeCounter,
    MadeLoveCounter,
    RenzokuHaishinCount,
    SnsZizenKokutiBonus,
    GameCountBonus,
    CinePhillCountBonus,
    DougaTvShabekuriCountBonus,
    Bonus,
    Harumagedo,
    OdekakeSpots,
    TestAlphaLevel,
}

impl StatusType {
    pub fn from_index(i: i32) -> Option<Self> {
        use StatusType::*;
        const ALL: [StatusType; 21] = [
            Tension,
            ThisLoopHaishinCount,
            Follower,
            Stress,
            Love,
            Yami,
            DayIndex,
            DayPart,
            Wadaisei,
            OkusuriedCounter,
            OirokeCounter,
            MadeLoveCounter,
            RenzokuHaishinCount,
            SnsZizenKokutiBonus,
            GameCountBonus,
            CinePhillCountBonus,
            DougaTvShabekuriCountBonus,
            Bonus,
            Harumagedo,
            OdekakeSpots,
            TestAlphaLevel,
        ];
        usize::try_from(i).ok().and_then(|i| ALL.get(i).copied())
    }

    pub fn from_name(n: &str) -> Option<Self> {
        use StatusType::*;
        Some(match n {
            "Tension" => Tension,
            "ThisLoopHaishinCount" => ThisLoopHaishinCount,
            "Follower" => Follower,
            "Stress" => Stress,
            "Love" => Love,
            "Yami" => Yami,
            "DayIndex" => DayIndex,
            "DayPart" => DayPart,
            "Wadaisei" => Wadaisei,
            "OkusuriedCounter" => OkusuriedCounter,
            "OirokeCounter" => OirokeCounter,
            "MadeLoveCounter" => MadeLoveCounter,
            "RenzokuHaishinCount" => RenzokuHaishinCount,
            "SNSzizenKokutiBonus" => SnsZizenKokutiBonus,
            "GameCountBonus" => GameCountBonus,
            "CinePhillCountBonus" => CinePhillCountBonus,
            "DougaTVShabekuriCountBonus" => DougaTvShabekuriCountBonus,
            "Bonus" => Bonus,
            "Harumagedo" => Harumagedo,
            "OdekakeSpots" => OdekakeSpots,
            "testAlphaLevel" => TestAlphaLevel,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Status {
    pub ty: StatusType,
    pub current: i32,
    pub todays_delta: i32,
    pub max: i32,
    pub min: i32,
    pub disp_as_percent: bool,
}

impl Status {
    fn new(ty: StatusType, start: i32, max: i32, min: i32, pct: bool) -> Self {
        Self {
            ty,
            current: start,
            todays_delta: 0,
            max,
            min,
            disp_as_percent: pct,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StatusDiff {
    pub ty: StatusType,
    pub delta: i32,
}

#[derive(Debug, Clone)]
pub struct StatusManager {
    pub statuses: Vec<Status>,
    pub is_today_gangimari: bool,
    pub is_today_haishined: bool,
    pub day_part_delta: i32,
    pub(crate) day_part_remaining_ms: u64,
}

impl Default for StatusManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusManager {
    pub fn new() -> Self {
        use StatusType::*;
        let s = Status::new;
        Self {
            statuses: vec![
                s(Tension, 50, 100, 0, false),
                s(Follower, 1, 9_999_999, 0, false),
                s(Wadaisei, 100, 500, 100, true),
                s(Stress, 5, 100, 0, false),
                s(Love, 40, 100, 0, false),
                s(Yami, 15, 100, 0, false),
                s(OkusuriedCounter, 0, 60, 0, false),
                s(OirokeCounter, 0, 60, 0, false),
                s(RenzokuHaishinCount, 0, 30, 0, false),
                s(SnsZizenKokutiBonus, 0, 2, 0, false),
                s(GameCountBonus, 0, 60, 0, false),
                s(CinePhillCountBonus, 0, 60, 0, false),
                s(DougaTvShabekuriCountBonus, 0, 90, 0, false),
                s(MadeLoveCounter, 0, 30, 0, false),
                s(Harumagedo, 0, 100, 0, false),
                s(DayIndex, 1, 30, 0, false),
                s(DayPart, 2, 3, 0, false),
                s(TestAlphaLevel, 1, 5, 0, false),
            ],
            is_today_gangimari: false,
            is_today_haishined: false,
            day_part_delta: 0,
            day_part_remaining_ms: 0,
        }
    }

    fn find(&self, ty: StatusType) -> &Status {
        self.statuses.iter().find(|s| s.ty == ty).expect("unknown status")
    }
    fn find_mut(&mut self, ty: StatusType) -> &mut Status {
        self.statuses.iter_mut().find(|s| s.ty == ty).expect("unknown status")
    }

    pub fn get(&self, ty: StatusType) -> i32 {
        self.find(ty).current
    }
    pub fn get_max(&self, ty: StatusType) -> i32 {
        self.find(ty).max
    }
    pub fn get_min(&self, ty: StatusType) -> i32 {
        self.find(ty).min
    }
    pub fn todays_delta(&self, ty: StatusType) -> i32 {
        self.find(ty).todays_delta
    }

    pub fn update(&mut self, ty: StatusType, diff: i32) {
        let s = self.find_mut(ty);
        s.current = (s.current + diff).clamp(s.min, s.max);
    }

    pub fn set(&mut self, ty: StatusType, to: i32) {
        self.find_mut(ty).current = to;
    }

    pub fn set_max(&mut self, ty: StatusType, to: i32) {
        self.find_mut(ty).max = to;
    }

    pub fn diffs(cmd: Option<&Cmd>, angel5_haishin_immunity: bool) -> Vec<StatusDiff> {
        use StatusType::*;
        let Some(c) = cmd else { return vec![] };
        let stress = if angel5_haishin_immunity && c.parent_act == "Haishin" {
            0
        } else {
            c.stress_delta
        };
        vec![
            StatusDiff {
                ty: Follower,
                delta: c.follower_delta,
            },
            StatusDiff {
                ty: Stress,
                delta: stress,
            },
            StatusDiff {
                ty: Love,
                delta: c.favor_delta,
            },
            StatusDiff {
                ty: Yami,
                delta: c.yami_delta,
            },
            StatusDiff {
                ty: OkusuriedCounter,
                delta: c.okusuri_count,
            },
            StatusDiff {
                ty: OirokeCounter,
                delta: c.oiroke_count,
            },
            StatusDiff {
                ty: SnsZizenKokutiBonus,
                delta: c.sns,
            },
            StatusDiff {
                ty: GameCountBonus,
                delta: c.game_count,
            },
            StatusDiff {
                ty: CinePhillCountBonus,
                delta: c.cine_phill_count,
            },
            StatusDiff {
                ty: DougaTvShabekuriCountBonus,
                delta: c.shabekuri_count,
            },
            StatusDiff {
                ty: Harumagedo,
                delta: c.harumagedo,
            },
        ]
    }

    pub fn add_diff_to_delta(&mut self, diff: StatusDiff, c: &Cmd) {
        use StatusType::*;
        if diff.ty == Follower {
            let f = self.get(Follower);
            let haishin = c.parent_act == "Haishin";
            let log_term = (f as f32).log10() * 25.0;
            let base = log_term.min((f / 100) as f32);
            let mut v = diff.delta as f32 * base;
            if haishin {
                v *= self.get(RenzokuHaishinCount) as f32 + 1.0;
            }
            if self.get(SnsZizenKokutiBonus) != 0 {
                v *= 1.2;
            }
            if c.id.starts_with("Game") {
                v *= self.get(GameCountBonus) as f32 / 2.0 + 1.0;
            }
            if c.id.starts_with("Otakutalk") || c.id.starts_with("AnimeTalk") {
                v *= self.get(CinePhillCountBonus) as f32 / 2.0 + 1.0;
            }
            if c.id.starts_with("Yamihaishin") || c.id.starts_with("Darkness") {
                v *= self.get(OkusuriedCounter) as f32 / 2.0 + 1.0;
            }
            if c.id.starts_with("ASMR") || c.id.starts_with("Hnahaisin") {
                v *= self.get(OirokeCounter) as f32 / 2.0 + 1.0;
            }
            if haishin {
                v *= self.get(DougaTvShabekuriCountBonus) as f32 / 10.0 + 1.0;
                v *= (-self.get(Harumagedo)) as f32 / 100.0 + 1.0;
            }
            self.find_mut(Follower).todays_delta += v.ceil() as i32;
        } else {
            self.find_mut(diff.ty).todays_delta += diff.delta;
        }
    }

    pub fn apply_cmd(&mut self, cmd: &Cmd, angel5_haishin_immunity: bool) {
        for d in Self::diffs(Some(cmd), angel5_haishin_immunity) {
            self.add_diff_to_delta(d, cmd);
        }
    }

    pub fn delta_to_status(&mut self) {
        for s in &mut self.statuses {
            if s.todays_delta != 0 {
                s.current = (s.current + s.todays_delta).clamp(s.min, s.max);
                s.todays_delta = 0;
            }
        }
    }
}

pub fn follower_arrows(diff: i32) -> String {
    let num = diff / 4 + 1;
    let count = (num - 1).clamp(0, 6) as usize;
    "↑".repeat(count)
}

pub fn diff_arrows(delta: i32) -> String {
    let (ch, count) = if delta > 0 {
        ('↑', (delta / 2 + 1).clamp(0, 6))
    } else {
        ('↓', (-(delta / 2) + 1).clamp(0, 6))
    };
    ch.to_string().repeat(count as usize)
}

pub fn bonus_rows(st: &StatusManager, c: &Cmd) -> Vec<(StatusType, f32)> {
    use StatusType::*;
    let mut rows = vec![(RenzokuHaishinCount, st.get(RenzokuHaishinCount) as f32 + 1.0)];
    if st.get(SnsZizenKokutiBonus) != 0 {
        rows.push((SnsZizenKokutiBonus, 1.2));
    }
    if c.id.starts_with("Game") {
        rows.push((GameCountBonus, st.get(GameCountBonus) as f32 / 2.0 + 1.0));
    }
    if c.id.starts_with("Otakutalk") || c.id.starts_with("AnimeTalk") {
        rows.push((CinePhillCountBonus, st.get(CinePhillCountBonus) as f32 / 2.0 + 1.0));
    }
    if c.id.starts_with("Yamihaishin") || c.id.starts_with("Darkness") {
        rows.push((OkusuriedCounter, st.get(OkusuriedCounter) as f32 / 2.0 + 1.0));
    }
    if c.id.starts_with("ASMR") || c.id.starts_with("Hnahaisin") {
        rows.push((OirokeCounter, st.get(OirokeCounter) as f32 / 2.0 + 1.0));
    }
    rows.push((
        DougaTvShabekuriCountBonus,
        st.get(DougaTvShabekuriCountBonus) as f32 / 10.0 + 1.0,
    ));
    if st.get(Harumagedo) > 0 {
        rows.push((Harumagedo, (-st.get(Harumagedo)) as f32 / 100.0 + 1.0));
    }
    rows
}

pub fn ratio_text(ratio: f32) -> String {
    format!("{ratio}")
}

pub fn bonus_line_visible(c: &Cmd) -> bool {
    c.okusuri_count > 0
        || c.oiroke_count > 0
        || c.sns > 0
        || c.game_count > 0
        || c.cine_phill_count > 0
        || c.shabekuri_count > 0
        || c.harumagedo > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follower_and_status_arrows_are_capped() {
        assert_eq!(follower_arrows(1), "");
        assert_eq!(follower_arrows(4), "↑");
        assert_eq!(follower_arrows(8), "↑↑");
        assert_eq!(follower_arrows(100), "↑↑↑↑↑↑");
        assert_eq!(diff_arrows(1), "↑");
        assert_eq!(diff_arrows(5), "↑↑↑");
        assert_eq!(diff_arrows(100), "↑↑↑↑↑↑");
        assert_eq!(diff_arrows(-1), "↓");
        assert_eq!(diff_arrows(-100), "↓↓↓↓↓↓");
    }

    #[test]
    fn bonus_rows_follow_set_bonus() {
        let mut m = StatusManager::new();
        m.set(StatusType::RenzokuHaishinCount, 1);
        let mut c = Cmd {
            parent_act: "Haishin".into(),
            id: "ASMR_1".into(),
            ..Default::default()
        };

        assert_eq!(
            bonus_rows(&m, &c),
            vec![
                (StatusType::RenzokuHaishinCount, 2.0),
                (StatusType::OirokeCounter, 1.0),
                (StatusType::DougaTvShabekuriCountBonus, 1.0),
            ]
        );
        m.set(StatusType::SnsZizenKokutiBonus, 1);
        m.set(StatusType::OirokeCounter, 3);
        m.set(StatusType::Harumagedo, 5);
        c.okusuri_count = 0;
        let rows: Vec<(StatusType, String)> = bonus_rows(&m, &c)
            .into_iter()
            .map(|(t, r)| (t, ratio_text(r)))
            .collect();
        assert_eq!(
            rows,
            vec![
                (StatusType::RenzokuHaishinCount, "2".to_string()),
                (StatusType::SnsZizenKokutiBonus, "1.2".to_string()),
                (StatusType::OirokeCounter, "2.5".to_string()),
                (StatusType::DougaTvShabekuriCountBonus, "1".to_string()),
                (StatusType::Harumagedo, "0.95".to_string()),
            ]
        );
        assert!(bonus_line_visible(&Cmd {
            harumagedo: 1,
            ..Default::default()
        }));
        assert!(!bonus_line_visible(&Cmd::default()));
    }

    #[test]
    fn initial_values_match_original() {
        let m = StatusManager::new();
        assert_eq!(m.get(StatusType::Tension), 50);
        assert_eq!(m.get(StatusType::Follower), 1);
        assert_eq!(m.get_min(StatusType::Wadaisei), 100);
        assert_eq!(m.get(StatusType::DayPart), 2);
    }

    #[test]
    fn update_clamps() {
        let mut m = StatusManager::new();
        m.update(StatusType::Stress, 500);
        assert_eq!(m.get(StatusType::Stress), 100);
        m.update(StatusType::Stress, -500);
        assert_eq!(m.get(StatusType::Stress), 0);
    }

    #[test]
    fn direct_sets_and_max_changes_wait_for_a_relative_update_to_clamp() {
        use StatusType::*;
        let mut m = StatusManager::new();
        m.set(Stress, 115);
        assert_eq!(m.get(Stress), 115);
        m.set_max(Stress, 90);
        assert_eq!(m.get_max(Stress), 90);
        assert_eq!(m.get(Stress), 115);
        m.update(Stress, -5);
        assert_eq!(m.get(Stress), 90);
        m.set(Wadaisei, 50);
        assert_eq!(m.get(Wadaisei), 50);
        m.update(Wadaisei, 0);
        assert_eq!(m.get(Wadaisei), 100);
    }

    #[test]
    fn daily_deltas_use_current_values_and_limits_once_at_apply_time() {
        use StatusType::*;
        let mut m = StatusManager::new();
        m.set(Stress, 95);
        m.set(Love, 3);
        m.day_part_delta = 2;
        m.apply_cmd(
            &Cmd {
                stress_delta: 30,
                favor_delta: -8,
                yami_delta: 4,
                ..Default::default()
            },
            false,
        );
        m.apply_cmd(
            &Cmd {
                stress_delta: -10,
                favor_delta: 6,
                yami_delta: -4,
                ..Default::default()
            },
            false,
        );
        assert_eq!((m.get(Stress), m.todays_delta(Stress)), (95, 20));
        assert_eq!((m.get(Love), m.todays_delta(Love)), (3, -2));
        m.set_max(Stress, 120);
        m.update(Stress, 10);
        m.set_max(Yami, 10);
        m.delta_to_status();
        assert_eq!((m.get(Stress), m.get(Love), m.get(Yami)), (120, 1, 15));
        assert!(m.statuses.iter().all(|s| s.todays_delta == 0));
        assert_eq!(m.day_part_delta, 2);
        m.delta_to_status();
        assert_eq!(m.get(Love), 1);
    }

    #[test]
    fn follower_gain_formula() {
        let mut m = StatusManager::new();
        m.set(StatusType::Follower, 1000);
        let c = Cmd {
            id: "X".into(),
            follower_delta: 3,
            ..Default::default()
        };
        m.apply_cmd(&c, false);
        assert_eq!(m.todays_delta(StatusType::Follower), 30);
        m.delta_to_status();
        assert_eq!(m.get(StatusType::Follower), 1030);
    }

    #[test]
    fn follower_gain_switches_from_whole_hundreds_to_logarithmic_cap() {
        use StatusType::Follower;
        let c = Cmd {
            follower_delta: 3,
            ..Default::default()
        };
        for (followers, gain) in [(99, 0), (100, 3), (10_099, 300), (10_100, 301), (100_000, 375)] {
            let mut m = StatusManager::new();
            m.set(Follower, followers);
            m.apply_cmd(&c, false);
            assert_eq!(m.todays_delta(Follower), gain, "followers={followers}");
        }
    }

    #[test]
    fn follower_modifiers_round_per_command_and_gate_stream_bonuses() {
        use StatusType::*;
        let mut m = StatusManager::new();
        m.set(Follower, 1000);
        m.set(RenzokuHaishinCount, 1);
        m.set(SnsZizenKokutiBonus, 2);
        m.set(GameCountBonus, 1);
        m.set(DougaTvShabekuriCountBonus, 5);
        m.set(Harumagedo, 25);
        let mut c = Cmd {
            parent_act: "Haishin".into(),
            id: "Game_1".into(),
            follower_delta: 1,
            ..Default::default()
        };
        m.apply_cmd(&c, false);
        m.apply_cmd(&c, false);
        assert_eq!(m.todays_delta(Follower), 82);
        m.set(Harumagedo, 100);
        m.apply_cmd(&c, false);
        assert_eq!(m.todays_delta(Follower), 82);
        c.parent_act.clear();
        m.apply_cmd(&c, false);
        assert_eq!(m.todays_delta(Follower), 100);
        m.delta_to_status();
        assert_eq!(m.get(Follower), 1100);
        assert_eq!(m.todays_delta(Follower), 0);
    }

    #[test]
    fn stacked_stream_penalty_keeps_single_precision_until_ceiling() {
        use StatusType::*;
        let c = Cmd {
            parent_act: "Haishin".into(),
            id: "AnimeTalk_1".into(),
            follower_delta: 1,
            ..Default::default()
        };
        for (penalty, gain) in [(0, 90), (89, 10), (90, 10), (91, 9), (99, 1), (100, 0)] {
            let mut m = StatusManager::new();
            m.set(Follower, 1000);
            m.set(RenzokuHaishinCount, 1);
            m.set(SnsZizenKokutiBonus, 1);
            m.set(CinePhillCountBonus, 3);
            m.set(DougaTvShabekuriCountBonus, 5);
            m.set(Harumagedo, penalty);
            m.apply_cmd(&c, false);
            assert_eq!(m.todays_delta(Follower), gain, "penalty={penalty}");
        }
    }

    #[test]
    fn haishin_multipliers_and_angel_immunity() {
        let mut m = StatusManager::new();
        m.set(StatusType::Follower, 1000);
        m.set(StatusType::RenzokuHaishinCount, 1);
        let c = Cmd {
            parent_act: "Haishin".into(),
            id: "ASMR_1".into(),
            follower_delta: 1,
            stress_delta: 7,
            ..Default::default()
        };
        m.apply_cmd(&c, true);

        assert_eq!(m.todays_delta(StatusType::Follower), 20);
        assert_eq!(m.todays_delta(StatusType::Stress), 0);
    }
}
