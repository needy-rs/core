use crate::status::{StatusManager, StatusType};
use serde::Deserialize;
use std::collections::HashMap;

const EFFECTS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/effects.json"));

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventEffects {
    pub always: Vec<(String, i32)>,

    pub options: HashMap<String, Vec<(String, i32)>>,

    pub time: HashMap<String, i32>,
}

pub fn load() -> HashMap<String, EventEffects> {
    let mut map: HashMap<String, EventEffects> = serde_json::from_str(EFFECTS_JSON).expect("data/effects.json invalid");
    for event in ["Event_Instead", "StressHi_FollowHi_1", "YamiHi_SukiHi_4"] {
        if let Some(e) = map.get_mut(event) {
            e.always.clear();
        }
    }
    for (event, id) in [
        ("Event_Kurorekishi", "Event_Kurorekisi009_Option001"),
        ("Event_Kurorekishi", "Event_Kurorekisi009_Option002"),
        ("Event_Kurorekishi", "Event_Kurorekisi009_Option003"),
        ("Event_Yandeiru", "Event_Yandeiru009_Option003"),
        ("YamiHi_SukiHi_4", "YamiHi_SukiHi4_001_pi"),
    ] {
        if let Some(changes) = map.get_mut(event).and_then(|e| e.options.get_mut(id)) {
            changes.truncate(1);
        }
    }
    for (event, prefix, first) in [
        ("StressHi_FollowHi_1", "StHi_FollowHi1_003_Option", 1),
        ("Event_Yandeiru", "Event_Yandeiru013_Option", 2),
    ] {
        let Some(e) = map.get_mut(event) else { continue };
        if let Some(shared) = e.options.get(&format!("{prefix}003")).cloned() {
            for i in first..3 {
                e.options
                    .entry(format!("{prefix}{i:03}"))
                    .or_insert_with(|| shared.clone());
            }
        }
    }
    map
}

fn apply_list(st: &mut StatusManager, list: &[(String, i32)]) -> usize {
    let mut n = 0;
    for (name, d) in list {
        if let Some(t) = StatusType::from_name(name) {
            st.update(t, *d);
            n += 1;
        }
    }
    n
}

fn apply_time(st: &mut StatusManager, pass: i32) {
    st.update(StatusType::DayPart, pass);
}

pub fn on_event_start(map: &HashMap<String, EventEffects>, event: &str, st: &mut StatusManager) -> usize {
    let Some(e) = map.get(event) else { return 0 };
    if let Some(t) = e.time.get("always") {
        apply_time(st, *t);
    }
    apply_list(st, &e.always)
}

pub fn on_option(map: &HashMap<String, EventEffects>, event: &str, option_id: &str, st: &mut StatusManager) -> usize {
    let Some(e) = map.get(event) else { return 0 };
    if let Some(t) = e.time.get(option_id) {
        apply_time(st, *t);
    }
    e.options.get(option_id).map_or(0, |l| apply_list(st, l))
}

pub(crate) fn option_stats(map: &HashMap<String, EventEffects>, event: &str, option_id: &str, st: &mut StatusManager) {
    if let Some(changes) = map.get(event).and_then(|e| e.options.get(option_id)) {
        apply_list(st, changes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracted_effects_cover_events() {
        let m: HashMap<String, EventEffects> = serde_json::from_str(EFFECTS_JSON).unwrap();
        assert_eq!(m.len(), 77);
        let total: usize = m
            .values()
            .map(|e| e.always.len() + e.options.values().map(Vec::len).sum::<usize>())
            .sum();
        assert_eq!(total, 163);
    }

    #[test]
    fn consumer_replies_do_not_stack_with_freeform_or_timeout_effects() {
        let map = load();
        for (event, prefix, deltas) in [
            ("Event_Instead", "Event_Instead_JINE001_Option", [-2, -2, -2]),
            ("StressHi_FollowHi_1", "StHi_FollowHi1_003_Option", [-1, -1, -1]),
            ("Event_Kurorekishi", "Event_Kurorekisi009_Option", [-1, -2, -2]),
            ("Event_Yandeiru", "Event_Yandeiru009_Option", [1, 1, -1]),
            ("Event_Yandeiru", "Event_Yandeiru013_Option", [-1, 1, 1]),
        ] {
            for (i, delta) in deltas.into_iter().enumerate() {
                let id = format!("{prefix}{:03}", i + 1);
                let mut st = StatusManager::new();
                st.set(StatusType::Stress, 40);
                assert_eq!(on_event_start(&map, event, &mut st), 0, "{event}");
                assert_eq!(on_option(&map, event, &id, &mut st), 1, "{id}");
                assert_eq!(st.get(StatusType::Stress), 40 + delta, "{id}");
            }
        }
    }

    #[test]
    fn reply_at_zero_stress_never_applies_the_alternative_penalty() {
        let map = load();
        for (event, id) in [
            ("YamiHi_SukiHi_4", "YamiHi_SukiHi4_001_pi"),
            ("Event_Yandeiru", "Event_Yandeiru009_Option003"),
        ] {
            let mut st = StatusManager::new();
            st.set(StatusType::Stress, 0);
            assert_eq!(on_event_start(&map, event, &mut st), 0);
            assert_eq!(on_option(&map, event, id, &mut st), 1);
            assert_eq!(st.get(StatusType::Stress), 0);
        }
    }

    #[test]
    fn event_sea_option_applies_stats_and_time() {
        let m = load();
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 50);
        st.set(StatusType::DayPart, 0);
        assert_eq!(on_event_start(&m, "Event_Sea", &mut st), 0);
        assert_eq!(on_option(&m, "Event_Sea", "Event_Sea_JINE002_Option002", &mut st), 0);
        assert_eq!(on_option(&m, "Event_Sea", "Event_Sea_JINE002_Option001", &mut st), 2);
        assert_eq!(st.get(StatusType::Stress), 35);
        assert_eq!(st.get(StatusType::Love), 46);
        assert_eq!(st.get(StatusType::DayPart), 2);
    }

    #[test]
    fn effects_clamp_and_unknown_event_is_noop() {
        let m = load();
        let mut st = StatusManager::new();
        assert_eq!(on_event_start(&m, "NoSuchEvent", &mut st), 0);
        st.set(StatusType::Stress, 3);
        let e = EventEffects {
            always: vec![("Stress".into(), -15), ("Bogus".into(), 1)],
            ..Default::default()
        };
        let mut mm = HashMap::new();
        mm.insert("X".to_string(), e);
        assert_eq!(on_event_start(&mm, "X", &mut st), 1);
        assert_eq!(st.get(StatusType::Stress), 0);
    }

    #[test]
    fn all_extracted_stat_names_are_known() {
        for (ev, e) in load() {
            let all = e.always.iter().chain(e.options.values().flatten());
            for (n, _) in all {
                assert!(StatusType::from_name(n).is_some(), "{ev}: неизвестный статус {n}");
            }
        }
    }
}
