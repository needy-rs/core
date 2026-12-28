use crate::status::{StatusManager, StatusType};

const HEIJOU: &[&str] = &[
    "Event_AmePiercerd",
    "Event_Fetish",
    "Event_Haikuwoyome",
    "Event_Hairstyle",
    "Event_Instead",
    "Event_Kurorekishi",
    "Event_Money",
    "Event_MuchaGag",
    "Event_NextDate",
    "Event_Pudding",
    "Event_Sea",
    "Event_Seikei",
    "Event_Suki10",
    "Event_Test",
    "Event_UberEats",
    "Event_Yutabon",
    "Event_AmeFuture",
    "Event_Charahen",
    "Event_Sumabura",
    "Event_Yandeiru",
];
const FOLLOWER_HIGH: &[&str] = &[
    "Event_Copyceleb",
    "Event_Dox",
    "Event_MailInterview",
    "Event_MenheraFriend",
];
const FOLLOWER_LOW: &[&str] = &[
    "Event_Anxiety",
    "Event_Approval",
    "Event_Choudare",
    "Event_Urge",
    "Event_Pinojien",
];
const STRESS_HIGH: &[&str] = &[
    "Event_Damon",
    "Event_HelpJINE",
    "Event_Limit",
    "Event_Okiru_Afternoon",
    "Event_Okiru_Night",
];
const STRESS_LOW: &[&str] = &["Event_Newthings", "Event_Nickname", "Event_Watchword"];
const LOVE_HIGH: &[&str] = &[
    "Event_Antherline",
    "Event_Gameholic",
    "Event_Hemp",
    "Event_LoveJINE",
    "Event_Manicure",
    "Event_MentalCare",
    "Event_Chyoroin",
    "Event_DateHolic",
    "Event_Okusan",
];
const LOVE_LOW: &[&str] = &["Event_Doubt", "Event_Singlebed", "Event_Suggest"];
const YAMI_HIGH: &[&str] = &[
    "Event_4timesJINE",
    "Event_Amecalling_Kowai",
    "Event_Brokenphone",
    "Event_Negativ",
    "Event_DrugHolic",
    "Event_Jisatumisui",
];
const YAMI_LOW: &[&str] = &[
    "Event_Advice",
    "Event_Amecalling_Kawaii",
    "Event_Cheerup",
    "Event_Flower",
];

pub fn all_candidate_ids() -> Vec<&'static str> {
    let mut v: Vec<&str> = vec![
        "Kenjo_1",
        "Kenjo_2",
        "Kenjo_3",
        "Kenjo_4",
        "StressHi_FollowHi_1",
        "StressHi_FollowHi_2",
        "StressHi_FollowHi_3",
        "StressHi_FollowHi_4",
        "YamiHi_FollowHi_3",
        "YamiHi_FollowHi_4",
        "YamiHi_FollowHi_5",
        "YamiHi_SukiHi_1",
        "YamiHi_SukiHi_2",
        "YamiHi_SukiHi_4",
        "Event_Sokubaku",
        "Event_Kasoworry",
        "Event_Egosastop",
        "Event_HaishinSiyou",
        "Event_tekiTalk",
    ];
    for l in [
        HEIJOU,
        FOLLOWER_HIGH,
        FOLLOWER_LOW,
        STRESS_HIGH,
        STRESS_LOW,
        LOVE_HIGH,
        LOVE_LOW,
        YAMI_HIGH,
        YAMI_LOW,
    ] {
        v.extend_from_slice(l);
    }
    v
}

pub const MISSING_IN_ORIGINAL: &[&str] = &["Event_MuchaGag"];

pub fn is_playable(id: &str) -> bool {
    !MISSING_IN_ORIGINAL.contains(&id)
}

pub fn pick(
    st: &StatusManager,
    day_actions: &[String],
    events_done: &[String],
    roll: &mut dyn FnMut(u32) -> u32,
) -> String {
    use StatusType::*;
    let f = st.get(Follower);
    let love = st.get(Love);
    let yami = st.get(Yami);
    let stress = st.get(Stress);
    let flag = st.get_max(Stress) >= 120;
    let mut l: Vec<&str> = vec![];
    if yami < 20 {
        l.push("Kenjo_1");
    }
    if yami < 15 {
        l.push("Kenjo_2");
    }
    if yami < 10 {
        l.push("Kenjo_3");
    }
    if yami < 5 {
        l.push("Kenjo_4");
    }
    if yami > 40 && love > 40 {
        l.push("YamiHi_SukiHi_1");
    }
    if yami > 60 && love > 60 {
        l.push("YamiHi_SukiHi_2");
    }
    if yami > 80 && love > 80 {
        l.extend(["YamiHi_SukiHi_4", "Event_Sokubaku"]);
    }
    if flag && f > 100_000 {
        l.push("StressHi_FollowHi_1");
    }
    if flag && f > 250_000 {
        l.push("StressHi_FollowHi_2");
    }
    if flag && f > 500_000 {
        l.push("StressHi_FollowHi_3");
    }
    if flag && f > 1_000_000 {
        l.push("StressHi_FollowHi_4");
    }
    if yami > 60 && f > 250_000 {
        l.push("YamiHi_FollowHi_3");
    }
    if yami > 60 && f > 500_000 {
        l.push("YamiHi_FollowHi_4");
    }
    if yami > 60 && f > 1_000_000 {
        l.push("YamiHi_FollowHi_5");
    }
    if f > 500_000 {
        l.extend(FOLLOWER_HIGH);
    }
    if f < 100_000 {
        l.extend(FOLLOWER_LOW);
    }
    if f < 100_000 && day_actions.last().is_some_and(|s| s.contains('_')) {
        l.push("Event_Kasoworry");
    }
    if love > 60 {
        l.extend(LOVE_HIGH);
    }
    if love < 20 {
        l.extend(LOVE_LOW);
    }
    if yami > 60 {
        l.extend(YAMI_HIGH);
    }
    if yami < 40 {
        l.extend(YAMI_LOW);
    }
    if stress > 60 {
        l.extend(STRESS_HIGH);
    }
    let last3 = &day_actions[day_actions.len().saturating_sub(3)..];
    if stress > 60 && last3.iter().any(|s| s == "InternetPoketterF0Y3") {
        l.push("Event_Egosastop");
    }
    if stress < 20 {
        l.extend(STRESS_LOW);
    }
    let last12 = &day_actions[day_actions.len().saturating_sub(12)..];
    if f > 10_000 && !last12.iter().any(|s| s.contains('_')) {
        l.push("Event_HaishinSiyou");
    }

    let except = |list: &[&str]| -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for s in list {
            if !events_done.iter().any(|d| d == s) && !out.iter().any(|o| o == s) {
                out.push(s.to_string());
            }
        }
        out
    };
    let mut src = except(&l);
    if src.len() < 5 {
        l.extend(HEIJOU);
        src = except(&l);
    }
    if src.is_empty() {
        return "Event_tekiTalk".to_string();
    }
    let i = roll(src.len() as u32) as usize % src.len();
    src.swap_remove(i)
}

pub fn pick_dokuhaku(events_done: &[String], roll: &mut dyn FnMut(u32) -> u32) -> String {
    let pool: Vec<String> = (3..=152)
        .map(|i| format!("LineWeekDay{i:03}"))
        .filter(|id| !events_done.iter().any(|d| d == id))
        .collect();
    if pool.is_empty() {
        return "Event_tekiTalk".to_string();
    }
    pool[roll(pool.len() as u32) as usize % pool.len()].clone()
}

#[cfg(test)]
#[path = "runner/ordinary_events.rs"]
mod ordinary_events;

#[cfg(test)]
#[path = "runner/teki_tests.rs"]
mod teki_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn first(st: &StatusManager, acts: &[String], done: &[String]) -> String {
        pick(st, acts, done, &mut |_| 0)
    }

    #[test]
    fn pool_by_stats() {
        let mut st = StatusManager::new();
        st.set(StatusType::Follower, 1000);
        st.set(StatusType::Yami, 2);

        assert_eq!(first(&st, &[], &[]), "Kenjo_1");
        let done: Vec<String> = ["Kenjo_1", "Kenjo_2", "Kenjo_3", "Kenjo_4"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(first(&st, &[], &done), "Event_Anxiety");
    }

    #[test]
    fn falls_back_to_heijou_and_teki_talk() {
        let mut st = StatusManager::new();
        st.set(StatusType::Follower, 50_000);
        st.set(StatusType::Yami, 50);
        st.set(StatusType::Love, 40);
        st.set(StatusType::Stress, 30);

        let streamed = vec!["Zatudan_1".to_string(), "OdekakeShibuya".to_string()];
        let r = first(&st, &streamed, &[]);
        assert!(FOLLOWER_LOW.contains(&r.as_str()), "{r}");

        let mut done: Vec<String> = FOLLOWER_LOW.iter().map(|s| s.to_string()).collect();
        let r = first(&st, &streamed, &done);
        assert!(HEIJOU.contains(&r.as_str()), "{r}");
        done.extend(HEIJOU.iter().map(|s| s.to_string()));
        assert_eq!(first(&st, &streamed, &done), "Event_tekiTalk");
    }

    #[test]
    fn history_conditions() {
        let mut st = StatusManager::new();
        st.set(StatusType::Follower, 50_000);
        st.set(StatusType::Stress, 70);
        let acts = vec!["InternetPoketterF0Y3".to_string()];
        let mut all = vec![];
        for i in 0..40u32 {
            all.push(pick(&st, &acts, &[], &mut |n| i % n));
        }
        assert!(all.iter().any(|s| s == "Event_Egosastop"));

        let none: Vec<String> = vec![];
        let mut seen = false;
        for i in 0..40u32 {
            seen |= pick(&st, &none, &[], &mut |n| i % n) == "Event_Egosastop";
        }
        assert!(!seen);

        st.set(StatusType::Stress, 30);
        let stream_last = vec!["Zatudan_1".to_string()];
        let seen = (0..40u32).any(|i| pick(&st, &stream_last, &[], &mut |n| i % n) == "Event_Kasoworry");
        assert!(seen);
    }

    #[test]
    fn dokuhaku_picks_unplayed_weekday_lines() {
        assert_eq!(pick_dokuhaku(&[], &mut |_| 0), "LineWeekDay003");
        assert_eq!(pick_dokuhaku(&[], &mut |n| n - 1), "LineWeekDay152");
        let done: Vec<String> = ["LineWeekDay003", "LineWeekDay004"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(pick_dokuhaku(&done, &mut |_| 0), "LineWeekDay005");
        let all: Vec<String> = (3..=152).map(|i| format!("LineWeekDay{i:03}")).collect();
        assert_eq!(pick_dokuhaku(&all, &mut |_| 0), "Event_tekiTalk");
    }

    #[test]
    fn afternoon_draws_once_from_ordered_unseen_lines_through_stress_79() {
        let mut game = crate::game::Game::new();
        game.events_history = [
            "LineWeekDay151",
            "LineWeekDay004",
            "LineWeekDay004",
            "LineWeekDay002",
            "LineWeekDay153",
            "lineweekday005",
            "Event_Fetish",
        ]
        .map(String::from)
        .to_vec();
        for (stress, count, index, expected) in [
            (59, 148, 1, "LineWeekDay005"),
            (60, 147, 1, "LineWeekDay006"),
            (79, 146, 145, "LineWeekDay152"),
        ] {
            game.status.set(StatusType::Stress, stress);
            let before = game.events_history.len();
            let mut draws = Vec::new();
            let event = game.afternoon_dialog(&mut |n| {
                draws.push(n);
                index
            });
            assert_eq!(draws, [count]);
            assert_eq!(event.as_deref(), Some(expected));
            assert_eq!(&game.events_history[before..], [expected]);
        }
    }

    #[test]
    fn afternoon_gates_preserve_history_and_skip_rng() {
        let mut game = crate::game::Game::new();
        let before = game.events_history.clone();
        for (stress, gedatsu, completed, expected) in [
            (80, false, false, Some("Event_CheckBGM")),
            (79, true, false, None),
            (80, true, false, None),
            (79, false, true, None),
            (80, false, true, None),
        ] {
            game.status.set(StatusType::Stress, stress);
            game.flags.is_gedatsu = gedatsu;
            game.flags.ending_completed = completed;
            let event = game.afternoon_dialog(&mut |_| panic!("blocked monologue drew a line"));
            assert_eq!(event.as_deref(), expected);
            assert_eq!(game.events_history, before);
        }
    }

    #[test]
    fn haishin_siyou_after_12_without_stream() {
        let mut st = StatusManager::new();
        st.set(StatusType::Follower, 20_000);
        st.set(StatusType::Yami, 50);
        st.set(StatusType::Love, 40);
        st.set(StatusType::Stress, 30);
        let done: Vec<String> = FOLLOWER_LOW.iter().map(|s| s.to_string()).collect();
        let acts: Vec<String> = (0..12).map(|_| "OdekakeShibuya".to_string()).collect();
        let seen = (0..20u32).any(|i| pick(&st, &acts, &done, &mut |n| i % n) == "Event_HaishinSiyou");
        assert!(seen);
    }

    #[test]
    fn action_windows_expire_after_one_three_and_twelve_entries() {
        use StatusType::*;
        let mut st = StatusManager::new();
        st.set(Follower, 10_001);
        st.set(Stress, 61);
        let mut acts = vec!["InternetPoketterF0Y3".to_string(), "Zatudan_1".to_string()];
        let has = |acts: &[String], target: &str| {
            let mut count = 0;
            let head = pick(&st, acts, &[], &mut |n| {
                count = n;
                0
            });
            head == target || (1..count).any(|i| pick(&st, acts, &[], &mut |_| i) == target)
        };
        assert!(has(&[], "Event_HaishinSiyou"));
        for elapsed in 0..=12 {
            assert_eq!(has(&acts, "Event_Kasoworry"), elapsed == 0);
            assert_eq!(has(&acts, "Event_Egosastop"), elapsed <= 1);
            assert_eq!(has(&acts, "Event_HaishinSiyou"), elapsed == 12);
            acts.push("OdekakeShibuya".into());
        }
    }

    #[test]
    fn five_remaining_topics_exclude_general_pool_and_four_append_unseen_only() {
        use StatusType::*;
        let mut st = StatusManager::new();
        st.set(Follower, 10_000);
        st.set(Yami, 40);
        st.set(Love, 20);
        st.set(Stress, 60);
        let mut done = vec![HEIJOU[0].to_string()];
        assert_eq!(
            pick(&st, &[], &done, &mut |n| {
                assert_eq!(n, 5);
                n - 1
            }),
            FOLLOWER_LOW[4]
        );
        done.extend([FOLLOWER_LOW[0], FOLLOWER_LOW[0]].map(String::from));
        let expected = FOLLOWER_LOW[1..].iter().chain(&HEIJOU[1..]);
        for (i, topic) in expected.enumerate() {
            assert_eq!(
                pick(&st, &[], &done, &mut |n| {
                    assert_eq!(n as usize, 4 + HEIJOU.len() - 1);
                    i as u32
                }),
                *topic
            );
        }
    }

    #[test]
    fn raised_stress_cap_unlocks_strict_follower_tiers_without_high_stress() {
        use StatusType::*;
        let mut st = StatusManager::new();
        st.set(Stress, 30);
        st.set(Yami, 61);
        st.set(Love, 40);
        st.set(Follower, 1_000_001);
        assert_eq!(first(&st, &[], &[]), "YamiHi_FollowHi_3");
        st.set_max(Stress, 120);
        for (i, threshold) in [100_000, 250_000, 500_000, 1_000_000].into_iter().enumerate() {
            let topic = format!("StressHi_FollowHi_{}", i + 1);
            st.set(Follower, threshold);
            assert_ne!(pick(&st, &[], &[], &mut |_| i as u32), topic);
            st.set(Follower, threshold + 1);
            assert_eq!(pick(&st, &[], &[], &mut |_| i as u32), topic);
        }
    }

    #[test]
    fn missing_topic_consumes_one_draw_before_exhaustion() {
        let mut game = crate::game::Game::new();
        game.status.set(StatusType::Stress, 30);
        game.events_history = all_candidate_ids()
            .into_iter()
            .filter(|id| is_playable(id) && *id != "Event_tekiTalk")
            .map(String::from)
            .collect();
        let mut draws = vec![];
        assert_eq!(
            game.morning_dialog(&mut |n| {
                draws.push(n);
                0
            }),
            None
        );
        assert_eq!(draws, [1]);
        assert_eq!(game.events_history.last().unwrap(), "Event_MuchaGag");
        let next = game.morning_dialog(&mut |_| panic!("empty pool drew a topic"));
        assert_eq!(next.as_deref(), Some("Event_tekiTalk"));
    }

    #[test]
    fn every_candidate_exists_in_original_code() {
        let root = env!("CARGO_MANIFEST_DIR");
        for id in all_candidate_ids() {
            let p = format!("{root}/decomp/ngov3/{id}.cs");
            assert_eq!(std::path::Path::new(&p).exists(), is_playable(id), "{id}");
        }
    }
}
