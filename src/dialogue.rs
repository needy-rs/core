use crate::master::{self, Row, Table};
use serde_json::Value;
use std::collections::HashMap;

const SCENARIOS_JSON: &str = include_str!("../data/scenarios.json");

/// Порядок реплик (`JineType`) каждого события, извлечённый из декомпилированных `NgoEvent`.
pub fn scenario_ids() -> HashMap<String, Vec<String>> {
    serde_json::from_str::<HashMap<String, Value>>(SCENARIOS_JSON)
        .expect("data/scenarios.json invalid")
        .into_iter()
        .map(|(k, v)| {
            let ids = v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            (k, ids)
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub speaker: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Say(Line),
    /// Варианты ответа игрока (подряд идущие `*_Option*`).
    Choice(Vec<Line>),
}

fn line_of(r: &Row, lang_en: bool) -> Line {
    // выбранный игроком язык (настройки) важнее флага `en`; без выбора — английский или японский по флагу
    let text = match crate::settings::selected_lang() {
        Some(l) => crate::stream::body(r, l),
        None => if lang_en { r.str("BodyEn") } else { r.str("BodyJp") },
    };
    Line { id: r.id().to_string(), speaker: r.str("Speaker").to_string(), text: text.replace("\r\n", "\n") }
}

pub struct Dialogue {
    steps: Vec<Step>,
    pos: usize,
    pub event: String,
    /// Реплики чужих ветвей выбора (`*_Option*`): после выбора пропускаются до конца диалога.
    skip_ids: Vec<String>,
    /// Показанные после последнего выбора: ветвь не проигрывает одну реплику дважды
    /// (`Event_Hairstyle`: все 4 ветки зовут один и тот же `JINE002`).
    shown_since_choice: Vec<String>,
}

impl Dialogue {
    /// Построить диалог события по имени класса; `None`, если у события нет реплик.
    pub fn start(event: &str, lines: &Table, en: bool) -> Option<Self> {
        let ids = scenario_ids().remove(event)?;
        let steps = build_steps(&ids, lines, en);
        if steps.is_empty() {
            return None;
        }
        Some(Self { steps, pos: 0, event: event.to_string(), skip_ids: vec![], shown_since_choice: vec![] })
    }

    /// Одиночная реплика из таблицы `line` (`LineWeekDayNNN` и подобные), без сценария.
    pub fn single(line_id: &str, lines: &Table, en: bool) -> Option<Self> {
        let row = lines.find(line_id)?;
        Some(Self { steps: vec![Step::Say(line_of(row, en))], pos: 0, event: line_id.to_string(), skip_ids: vec![], shown_since_choice: vec![] })
    }

    /// Диалог по имени события: сценарий или одиночная реплика.
    pub fn for_event(name: &str, lines: &Table, en: bool) -> Option<Self> {
        Self::start(name, lines, en).or_else(|| Self::single(name, lines, en))
    }

    pub fn current(&self) -> Option<&Step> {
        self.steps.get(self.pos)
    }

    pub fn finished(&self) -> bool {
        self.pos >= self.steps.len()
    }

    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Следующая реплика. На `Choice` нужно вызвать [`Dialogue::choose`].
    pub fn advance(&mut self) -> bool {
        if matches!(self.current(), Some(Step::Choice(_))) {
            return false;
        }
        if self.pos < self.steps.len() {
            if let Some(Step::Say(l)) = self.steps.get(self.pos) {
                self.shown_since_choice.push(l.id.clone());
            }
            self.pos += 1;
        }
        self.skip_foreign();
        true
    }

    /// Пропустить реплики чужих ветвей и повторы: до первой «своей» реплики или следующего выбора.
    fn skip_foreign(&mut self) {
        while let Some(Step::Say(l)) = self.steps.get(self.pos) {
            if self.skip_ids.iter().any(|s| *s == l.id) || self.shown_since_choice.iter().any(|s| *s == l.id) {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// id вариантов текущего выбора (для вычисления чужих реплик при ответе).
    pub fn choice_ids(&self) -> Option<Vec<String>> {
        match self.current() {
            Some(Step::Choice(v)) => Some(v.iter().map(|l| l.id.clone()).collect()),
            _ => None,
        }
    }

    /// Реплики, которые после выбора не показывать: ветвь играет только свою часть диалога.
    pub fn set_skip_ids(&mut self, ids: Vec<String>) {
        self.skip_ids = ids;
        self.skip_foreign();
    }

    /// Выбор варианта: реплика-выбор попадает в историю, диалог идёт дальше.
    pub fn choose(&mut self, idx: usize) -> Option<Line> {
        if let Some(Step::Choice(opts)) = self.current() {
            let picked = opts.get(idx)?.clone();
            self.pos += 1;
            self.shown_since_choice.clear();
            self.skip_foreign();
            return Some(picked);
        }
        None
    }
}

fn build_steps(ids: &[String], lines: &Table, en: bool) -> Vec<Step> {
    let mut out: Vec<Step> = vec![];
    let mut seen_opts: Vec<String> = vec![];
    for id in ids {
        let Some(row) = lines.find(id) else { continue };
        let l = line_of(row, en);
        if id.contains("_Option") {
            if seen_opts.contains(id) {
                continue; // повторная подписка на тот же вариант
            }
            seen_opts.push(id.clone());
            match out.last_mut() {
                Some(Step::Choice(v)) => v.push(l),
                _ => out.push(Step::Choice(vec![l])),
            }
        } else {
            out.push(Step::Say(l));
        }
    }
    out
}

/// События без реплик, которые показывают туториал-подсказку (`TooltipManager.ShowTutorial`).
pub fn event_tooltip(event: &str) -> Option<&'static str> {
    match event {
        "Scenario_loop1_day1_night" => Some("tutorial_night"),
        _ => None,
    }
}

/// Удобный конструктор для рантайма: таблица `line` загружается один раз снаружи.
pub fn load_lines() -> Table {
    master::line()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_table_covers_events() {
        let s = scenario_ids();
        assert_eq!(s.len(), 226);
        assert!(s.contains_key("Scenario_loop1_day1_day"));
    }

    #[test]
    fn day1_dialogue_plays_with_choice() {
        let lines = load_lines();
        let mut d = Dialogue::start("Scenario_loop1_day1_day", &lines, true).unwrap();
        match d.current().unwrap() {
            Step::Say(l) => {
                assert_eq!(l.speaker, "ame");
                assert!(l.text.starts_with("good morning!"));
            }
            _ => panic!("первая реплика — Say"),
        }
        // 8 реплик -> выбор -> ещё одна
        for _ in 0..7 {
            assert!(d.advance());
        }
        let Some(Step::Say(_)) = d.current() else { panic!() };
        d.advance();
        assert!(matches!(d.current(), Some(Step::Choice(v)) if v.len() == 1));
        assert!(!d.advance(), "на выборе advance запрещён");
        let picked = d.choose(0).unwrap();
        assert_eq!(picked.id, "Day1_JINE008_Option001");
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Day1_JINE009"));
        d.advance();
        assert!(d.finished());
    }

    #[test]
    fn single_line_and_tooltip_events() {
        let lines = load_lines();
        let d = Dialogue::for_event("LineWeekDay003", &lines, true).unwrap();
        assert_eq!(d.len(), 1);
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.speaker == "ame" && l.text.contains("woke up")));
        assert!(Dialogue::for_event("Scenario_loop1_day1_day", &lines, true).unwrap().len() > 1);
        assert!(Dialogue::for_event("Scenario_loop1_day1_night", &lines, true).is_none());
        let tip = event_tooltip("Scenario_loop1_day1_night").unwrap();
        assert!(master::tooltip().find(tip).is_some());
    }

    #[test]
    fn unknown_event_has_no_dialogue() {
        assert!(Dialogue::start("NoSuchEvent", &load_lines(), true).is_none());
    }

    #[test]
    fn hairstyle_branch_plays_shared_line_once() {
        let lines = load_lines();
        let mut d = Dialogue::start("Event_Hairstyle", &lines, true).unwrap();
        while !matches!(d.current(), Some(Step::Choice(_))) {
            assert!(d.advance());
        }
        // все 4 ветки зовут один и тот же `JINE002`: реплика показывается один раз, не четыре
        let mut shared = 0;
        let picked = d.choose(1).unwrap();
        assert_eq!(picked.id, "Event_Hairstyle_JINE001_Option002");
        while !d.finished() {
            assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_Hairstyle_JINE002"), "{:?}", d.current());
            shared += 1;
            d.advance();
        }
        assert_eq!(shared, 1);
    }

    #[test]
    fn set_skip_ids_hides_foreign_replies() {
        let lines = load_lines();
        let mut d = Dialogue::start("Event_Dialog", &lines, true).unwrap();
        while !matches!(d.current(), Some(Step::Choice(_))) {
            assert!(d.advance());
        }
        assert_eq!(d.choice_ids().unwrap().len(), 3);
        d.choose(0).unwrap(); // `Event_Dialog_JINE001_Option001`
        // как `Runner::choose`: чужие ответы Reply002/Reply003 не показываются
        d.set_skip_ids(vec!["Event_Dialog_JINE001_Reply002".into(), "Event_Dialog_JINE001_Reply003".into()]);
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_Dialog_JINE001_Reply001"));
        assert!(d.advance());
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_Dialog_JINE002"));
    }
}
