use crate::status::{StatusManager, StatusType};
use serde::Deserialize;
use std::collections::HashMap;

const EFFECTS_JSON: &str = include_str!("../data/effects.json");

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventEffects {
    /// Эффекты без выбора варианта (при запуске события).
    pub always: Vec<(String, i32)>,
    /// Эффекты по id выбранного варианта ответа (`*_Option00N`).
    pub options: HashMap<String, Vec<(String, i32)>>,
    /// `TimeDelta(n)` по ключу `always` или id варианта.
    pub time: HashMap<String, i32>,
}

/// Эффекты на статы, извлечённые из декомпилированных `NgoEvent` (`tools/extract_effects.py`).
pub fn load() -> HashMap<String, EventEffects> {
    serde_json::from_str(EFFECTS_JSON).expect("data/effects.json invalid")
}

/// Применить список эффектов (`UpdateStatus`: сдвиг + clamp). Возвращает число применённых.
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

/// `TimeDelta(n)` = продвинуть часть дня; оригинал кладёт значение в `DayPart.delta`,
/// здесь применяем сразу с clamp до максимума части дня (приближение).
fn apply_time(st: &mut StatusManager, pass: i32) {
    st.update(StatusType::DayPart, pass);
}

/// Эффекты при запуске события.
pub fn on_event_start(map: &HashMap<String, EventEffects>, event: &str, st: &mut StatusManager) -> usize {
    let Some(e) = map.get(event) else { return 0 };
    if let Some(t) = e.time.get("always") {
        apply_time(st, *t);
    }
    apply_list(st, &e.always)
}

/// Эффекты при выборе варианта ответа.
pub fn on_option(map: &HashMap<String, EventEffects>, event: &str, option_id: &str, st: &mut StatusManager) -> usize {
    let Some(e) = map.get(event) else { return 0 };
    if let Some(t) = e.time.get(option_id) {
        apply_time(st, *t);
    }
    e.options.get(option_id).map_or(0, |l| apply_list(st, l))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracted_effects_cover_events() {
        let m = load();
        assert_eq!(m.len(), 77);
        let total: usize = m.values().map(|e| e.always.len() + e.options.values().map(Vec::len).sum::<usize>()).sum();
        assert_eq!(total, 163);
    }

    #[test]
    fn event_sea_option_applies_stats_and_time() {
        let m = load();
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 50);
        st.set(StatusType::DayPart, 0);
        assert_eq!(on_event_start(&m, "Event_Sea", &mut st), 0);
        assert_eq!(on_option(&m, "Event_Sea", "Event_Sea_JINE002_Option002", &mut st), 0); // другой вариант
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
        let e = EventEffects { always: vec![("Stress".into(), -15), ("Bogus".into(), 1)], ..Default::default() };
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
