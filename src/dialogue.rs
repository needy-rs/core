use crate::master::{self, Row, Table};
use serde_json::Value;
use std::collections::HashMap;

const SCENARIOS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/scenarios.json"));

pub const PINOJIEN_REPLY_DELAY_MS: u32 = 1600;

pub fn pinojien_reply(body: &str) -> Line {
    Line {
        id: "Event_Pinojien_Tweet001".into(),
        speaker: "ame".into(),
        text: body.into(),
    }
}

pub fn scenario_ids() -> HashMap<String, Vec<String>> {
    serde_json::from_str::<HashMap<String, Value>>(SCENARIOS_JSON)
        .expect("data/scenarios.json invalid")
        .into_iter()
        .map(|(k, v)| {
            let ids = v
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_str().unwrap().to_string())
                .collect();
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

    Choice(Vec<Line>),
}

fn line_of(r: &Row, lang_en: bool) -> Line {
    let text = match crate::settings::selected_lang() {
        Some(l) => crate::stream::body(r, l),
        None => {
            if lang_en {
                r.str("BodyEn")
            } else {
                r.str("BodyJp")
            }
        }
    };
    Line {
        id: r.id().to_string(),
        speaker: r.str("Speaker").to_string(),
        text: text.replace("\r\n", "\n"),
    }
}

pub struct Dialogue {
    steps: Vec<Step>,
    pos: usize,
    pub event: String,

    skip_ids: Vec<String>,

    shown_since_choice: Vec<String>,
}

impl Dialogue {
    pub(crate) fn pc_chat(event: &str, lines: &Table, en: bool) -> Option<Self> {
        if event.starts_with("LineWeekDay") {
            let mut d = Self::single(event, lines, en)?;
            d.steps
                .insert(0, Step::Say(line_of(lines.find("Jine_Label_days")?, en)));
            return Some(d);
        }
        if event == "Event_Dialog" {
            return Self::start(event, lines, en);
        }
        if matches!(event, "Event_Suki10" | "Event_Pinojien") {
            let mut d = Self::start(event, lines, en)?;
            if event == "Event_Suki10" {
                d.steps.pop();
            }
            d.steps.push(Step::Choice(vec![]));
            return Some(d);
        }
        if !matches!(
            event,
            "Event_Fetish"
                | "Event_Haikuwoyome"
                | "Event_Instead"
                | "Event_Kurorekishi"
                | "StressHi_FollowHi_1"
                | "YamiHi_SukiHi_4"
                | "Event_Yandeiru"
        ) {
            return None;
        }
        let mut ids = scenario_ids().remove(event)?;
        ids.truncate(ids.iter().position(|id| id == "None")?);
        let mut steps = build_steps(&ids, lines, en);
        crate::jine::FreeformPrompt::after_line(ids.last()?)?;
        steps.push(Step::Choice(vec![]));
        Some(Self {
            steps,
            pos: 0,
            event: event.into(),
            skip_ids: vec![],
            shown_since_choice: vec![],
        })
    }

    pub fn pc_prompt(&self) -> Option<crate::jine::FreeformPrompt> {
        if !matches!(self.current(), Some(Step::Choice(opts)) if opts.is_empty()) {
            return None;
        }
        let Step::Say(line) = self.steps.get(self.pos.checked_sub(1)?)? else {
            return None;
        };
        crate::jine::FreeformPrompt::after_line(&line.id)
    }

    pub(crate) fn resolve_pc(
        &mut self,
        elapsed: u64,
        body: Option<&str>,
        lines: &Table,
        en: bool,
    ) -> Option<crate::jine::FreeformReply> {
        use crate::jine::FreeformPrompt::*;
        let prompt = self.pc_prompt()?;
        let reply = prompt.poll(elapsed, body)?;
        let mut ids: Vec<String> = reply.lines.iter().map(|id| id.to_string()).collect();
        if prompt == KuroSecond {
            let scenario = scenario_ids().remove(&self.event)?;
            let start = scenario.iter().position(|id| id == "Event_Kurorekisi009_Option001")?;
            ids.extend(
                scenario[start..]
                    .iter()
                    .take_while(|id| *id != "Jine_Label_days")
                    .cloned(),
            );
        }
        self.steps.truncate(self.pos);
        self.steps.extend(build_steps(&ids, lines, en));
        if prompt == KuroFirst {
            self.steps.push(Step::Choice(vec![]));
        }
        Some(reply)
    }

    pub fn start(event: &str, lines: &Table, en: bool) -> Option<Self> {
        let mut ids = scenario_ids().remove(event)?;
        if event == "Event_Pudding" {
            ids.retain(|id| !id.starts_with("Event_Sea_"));
        }
        if event == "Event_Kurorekishi" {
            let consumer = ids.iter().rposition(|id| id == "Jine_Label_days")?;
            ids.drain(..consumer);
        }
        if event == "Event_Suki10" {
            ids.truncate(ids.iter().position(|id| id == "Event_Suki10_JINE002")? + 1);
        }
        let steps = if event == "Event_Pinojien" {
            let row = lines.find("Event_Pinojien_JINE001")?;
            vec![Step::Say(line_of(row, en))]
        } else {
            build_steps(&ids, lines, en)
        };
        if steps.is_empty() {
            return None;
        }
        Some(Self {
            steps,
            pos: 0,
            event: event.to_string(),
            skip_ids: vec![],
            shown_since_choice: vec![],
        })
    }

    pub fn single(line_id: &str, lines: &Table, en: bool) -> Option<Self> {
        let row = lines.find(line_id)?;
        Some(Self::one_line(line_of(row, en)))
    }

    pub(crate) fn ame_message(event: &str, text: String) -> Self {
        Self::one_line(Line {
            id: event.into(),
            speaker: "ame".into(),
            text,
        })
    }

    fn one_line(line: Line) -> Self {
        Self {
            event: line.id.clone(),
            steps: vec![Step::Say(line)],
            pos: 0,
            skip_ids: vec![],
            shown_since_choice: vec![],
        }
    }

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

    fn skip_foreign(&mut self) {
        while let Some(Step::Say(l)) = self.steps.get(self.pos) {
            if self.skip_ids.iter().any(|s| *s == l.id) || self.shown_since_choice.iter().any(|s| *s == l.id) {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    pub fn choice_ids(&self) -> Option<Vec<String>> {
        match self.current() {
            Some(Step::Choice(v)) => Some(v.iter().map(|l| l.id.clone()).collect()),
            _ => None,
        }
    }

    pub fn awaiting_freeform(&self) -> bool {
        matches!(self.current(), Some(Step::Choice(opts)) if opts.is_empty())
    }

    pub fn submit_freeform(&mut self, body: &str) -> Option<Line> {
        if self.event != "Event_Pinojien" || !self.awaiting_freeform() || body.is_empty() {
            return None;
        }
        self.pos = self.steps.len();
        Some(Line {
            id: String::new(),
            speaker: "pi".into(),
            text: body.into(),
        })
    }

    pub fn set_skip_ids(&mut self, ids: Vec<String>) {
        self.skip_ids = ids;
        self.skip_foreign();
    }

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
        if id.contains("_Option")
            || id.starts_with("Event_Yandeiru001_Optuion")
            || matches!(
                id.as_str(),
                "Scenario_jikka_LINE004_pi" | "Scenario_topstreamer_trakenjoikeike_LINE004_pi"
            )
            || (id.starts_with("Ending_KowaiInternet_Day4_LINE") && id.ends_with("_pi"))
            || id.starts_with("Event_NextDate006_Optuion")
            || id == "Event_NextDate013_Optuin001"
            || id.starts_with("Day0_JINE023_Oprtion")
            || matches!(
                id.as_str(),
                "Event_Song_LINE004_pi" | "Ending_KowaiInternet_Day1_LINE009_pi"
            )
        {
            if seen_opts.contains(id) {
                continue;
            }
            seen_opts.push(id.clone());
            match out.last_mut() {
                Some(Step::Choice(v)) => v.push(l),
                _ if matches!(
                    id.as_str(),
                    "Event_NextDate013_Optuin001" | "Event_Yutabon004_Option001"
                ) =>
                {
                    out.push(Step::Choice(vec![l; 3]));
                }
                _ => out.push(Step::Choice(vec![l])),
            }
        } else {
            out.push(Step::Say(l));
        }
    }
    out
}

pub fn event_tooltip(event: &str) -> Option<&'static str> {
    match event {
        "Scenario_loop1_day1_night" => Some("tutorial_night"),
        _ => None,
    }
}

pub fn load_lines() -> Table {
    master::line()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kurorekishi_pc_consumes_each_message_once_and_defers_stress() {
        check_kurorekishi(true);
    }

    #[test]
    fn kurorekishi_static_dialogue_plays_only_one_version() {
        check_kurorekishi(false);
    }

    fn check_kurorekishi(pc: bool) {
        use crate::jine::FreeformPrompt::{KuroFirst, KuroSecond};
        use crate::status::StatusType::Stress;
        let mut r = crate::runner::Runner::new();
        let mut g = crate::game::Game::new();
        let event = "Event_Kurorekishi";
        for (index, tail, delta) in [(0, 10..=10, -1), (1, 11..=12, -2), (2, 13..=14, -2)] {
            g.status.set(Stress, 40);
            r.enqueue(event);
            let active = if pc {
                r.start_next_pc(&mut g)
            } else {
                r.start_next(&mut g)
            }
            .unwrap();
            assert_eq!(active.is_pc_chat(), pc);
            let say = |r: &mut crate::runner::Runner, expected: &str| {
                let d = r.current.as_ref().unwrap().dialogue.as_ref().unwrap();
                assert!(
                    matches!(d.current(), Some(Step::Say(line)) if line.id == expected),
                    "{expected}: {:?}",
                    d.current()
                );
                assert!(r.advance());
            };
            say(&mut r, "Jine_Label_days");
            say(&mut r, "Event_Kurorekisi001");
            for (prompt, first) in [(KuroFirst, 2), (KuroSecond, 6)] {
                if pc {
                    assert_eq!(
                        r.current.as_ref().unwrap().dialogue.as_ref().unwrap().pc_prompt(),
                        Some(prompt)
                    );
                    assert!(!r.advance());
                    assert!(r.choose(&mut g, 0).is_none());
                    assert!(r.finish(&mut g).is_none());
                    assert!(r.resolve_pc(60000, None).is_none());
                    assert!(r.resolve_pc(60000, Some("")).is_none());
                    assert_eq!(r.resolve_pc(60000, Some("reply")).unwrap().delay_ms, 1100);
                    assert!(r.resolve_pc(0, Some("duplicate")).is_none());
                }
                for n in first..first + 4 {
                    say(&mut r, &format!("Event_Kurorekisi{n:03}"));
                }
            }
            assert_eq!(g.status.get(Stress), 40);
            assert!(r.resolve_pc(0, Some("late")).is_none());
            assert!(r.choose(&mut g, 3).is_none());
            let choice = r.choose(&mut g, index).unwrap();
            assert_eq!(choice.id, format!("Event_Kurorekisi009_Option00{}", index + 1));
            assert!(r.choose(&mut g, index).is_none());
            if pc {
                assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), 1100);
                assert!(r.finish(&mut g).is_none());
            }
            for n in tail {
                r.begin_pc_line(&mut g);
                assert_eq!(g.status.get(Stress), if pc { 40 } else { 40 + delta });
                say(&mut r, &format!("Event_Kurorekisi{n:03}"));
            }
            assert!(r.current.as_ref().unwrap().finished());
            assert_eq!(r.finish(&mut g).as_deref(), Some(event));
            assert!(r.finish(&mut g).is_none());
            assert_eq!(g.status.get(Stress), 40 + delta);
        }
    }

    #[test]
    fn pinojien_pc_runner_waits_for_one_custom_message() {
        let mut r = crate::runner::Runner::new();
        let mut g = crate::game::Game::new();
        r.enqueue("Event_Pinojien");
        let active = r.start_next_pc(&mut g).unwrap();
        assert!(active.is_pc_chat());
        assert!(matches!(active.dialogue.as_ref().unwrap().current(),
            Some(Step::Say(line)) if line.id == "Event_Pinojien_JINE001"));
        assert!(r.advance());
        assert!(!r.advance());
        assert!(r.finish(&mut g).is_none());
        assert!(r.choose(&mut g, 0).is_none());
        assert!(r.resolve_pc(1600, Some("unrelated")).is_none());
        let d = r.current.as_mut().unwrap().dialogue.as_mut().unwrap();
        assert_eq!(d.pc_prompt(), None);
        let body = "  あめ\r\nПривет  ";
        let pi = d.submit_freeform(body).unwrap();
        assert!(d.submit_freeform("again").is_none());
        assert!(d.finished());
        assert_eq!(pinojien_reply(&pi.text).text, body);
        assert!(g.kitune_jien.is_empty());
    }

    #[test]
    fn pinojien_static_plays_intro_once_without_blocking_on_input() {
        let mut r = crate::runner::Runner::new();
        let mut g = crate::game::Game::new();
        g.kitune_jien = "previous".into();
        r.enqueue("Event_Pinojien");
        let active = r.start_next(&mut g).unwrap();
        assert!(!active.is_pc_chat());
        assert!(matches!(active.dialogue.as_ref().unwrap().current(),
            Some(Step::Say(line)) if line.id == "Event_Pinojien_JINE001"));
        assert!(r.advance());
        assert!(r.current.as_ref().unwrap().finished());
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Pinojien"));
        assert_eq!(g.kitune_jien, "previous");
    }

    #[test]
    fn pinojien_and_kurorekishi_consumer_buttons_are_absent_from_pc_master() {
        let lines = load_lines();
        let branches = crate::runner::load_branches();
        for (event, prompts) in [
            ("Event_Pinojien", &["Event_Pinojien_JINE001"][..]),
            ("Event_Kurorekishi", &["Event_Kurorekisi001", "Event_Kurorekisi005"][..]),
        ] {
            let source = std::fs::read_to_string(format!("decomp/ngov3/{event}.cs")).unwrap();
            let consumer = source
                .split_once("private async UniTask ConsumerStartEvent()")
                .unwrap()
                .1;
            let mut options = consumer.split(".StartOption(").skip(1);
            for prompt in prompts {
                let buttons = option_ids(options.next().unwrap());
                assert_eq!(buttons.len(), 3);
                for (i, id) in buttons.into_iter().enumerate() {
                    assert_eq!(id, format!("{prompt}_Option00{}", i + 1));
                    assert!(lines.find(id).is_none(), "{id}");
                    let ops = &branches[event][id];
                    assert_eq!(ops[0][0], "wait");
                    if event == "Event_Pinojien" {
                        assert_eq!(ops.len(), 3);
                        assert_eq!(ops[0][1], "1600");
                        assert_eq!(ops[1][0], "stamp");
                        assert_eq!(ops[2][0], "end");
                    } else {
                        assert_eq!(ops.len(), 5, "nested callback leaked into {id}");
                        assert_eq!(ops[0][1], "Constants.FAST");
                        let first = if *prompt == "Event_Kurorekisi001" { 2 } else { 6 };
                        for n in 0..4 {
                            assert_eq!(ops[n + 1][0], "jine");
                            assert_eq!(ops[n + 1][1], format!("Event_Kurorekisi{:03}", first + n));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn pinojien_pc_freeform_echoes_exact_custom_body() {
        let mut d = Dialogue::pc_chat("Event_Pinojien", &load_lines(), true).unwrap();
        assert!(!d.awaiting_freeform());
        assert!(d.submit_freeform("too early").is_none());
        while matches!(d.current(), Some(Step::Say(_))) {
            d.advance();
        }
        assert!(d.awaiting_freeform());
        assert!(!d.advance());
        assert_eq!(d.choice_ids(), Some(vec![]));
        assert!(d.choose(0).is_none());
        assert!(d.choose(usize::MAX).is_none());
        assert!(d.awaiting_freeform());
        assert!(d.submit_freeform("").is_none());
        assert!(d.awaiting_freeform());
        let body = "  custom あめ <3\nsecond line  ";
        let pi = d.submit_freeform(body).unwrap();
        assert_eq!(pi.speaker, "pi");
        assert_eq!(pi.text, body);
        assert!(pi.id.is_empty());
        assert!(d.finished());
        assert!(!d.awaiting_freeform());
        assert!(d.submit_freeform("duplicate").is_none());
        let ame = pinojien_reply(&pi.text);
        assert_eq!(ame.id, "Event_Pinojien_Tweet001");
        assert_eq!(ame.speaker, "ame");
        assert_eq!(ame.text, body);
        assert_eq!(PINOJIEN_REPLY_DELAY_MS, 1600);
    }

    #[test]
    fn yutabon_repeats_only_the_final_reply_across_three_buttons() {
        let mut d = Dialogue::start("Event_Yutabon", &load_lines(), true).unwrap();
        for prompt in 1..=4 {
            while matches!(d.current(), Some(Step::Say(_))) {
                d.advance();
            }
            let expected: Vec<_> = (1..=3)
                .map(|button| {
                    let reply = if prompt == 4 { 1 } else { button };
                    format!("Event_Yutabon00{prompt}_Option00{reply}")
                })
                .collect();
            assert_eq!(d.choice_ids().unwrap(), expected);
            assert!(!d.advance());
            assert_eq!(d.choose(2).unwrap().id, expected[2]);
        }
        assert!(d.finished());
    }

    #[test]
    fn next_date_waits_for_all_four_three_button_prompts() {
        let mut d = Dialogue::start("Event_NextDate", &load_lines(), true).unwrap();
        for prefix in ["001_Option", "006_Optuion", "012_Option", "013_Optuin"] {
            while matches!(d.current(), Some(Step::Say(_))) {
                d.advance();
            }
            let expected: Vec<_> = (1..=3)
                .map(|i| {
                    let n = if prefix == "013_Optuin" { 1 } else { i };
                    format!("Event_NextDate{prefix}00{n}")
                })
                .collect();
            assert!(!d.advance());
            assert_eq!(d.choice_ids().unwrap(), expected);
            assert_eq!(d.choose(2).unwrap().id, expected[2]);
        }
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_NextDate014"));
    }

    #[test]
    fn freeform_events_match_pc_prompts_and_consumer_alternatives() {
        let lines = crate::master::line();
        let mut counts = [0; 2];
        for event in [
            "Event_Pinojien",
            "Event_Instead",
            "Event_Kurorekishi",
            "Event_Yandeiru",
            "StressHi_FollowHi_1",
            "YamiHi_SukiHi_4",
        ] {
            let source = std::fs::read_to_string(format!("decomp/ngov3/{event}.cs")).unwrap();
            let (pc, consumer) = source.split_once("private async UniTask Consumer").unwrap();
            let mut expected = Vec::new();
            for call in pc.split(".Start").skip(1) {
                if call.starts_with("Message()") {
                    expected.push(vec![]);
                } else if call.starts_with("Option(") {
                    expected.push(option_ids(call));
                    counts[0] += 1;
                }
            }
            let mut d = Dialogue::pc_chat(event, &lines, true).expect(event);
            let mut actual = Vec::new();
            let mut alternatives = consumer.split(".StartOption(").skip(1);
            while !d.finished() {
                if d.advance() {
                    continue;
                }
                actual.push(d.choice_ids().unwrap());
                if !d.awaiting_freeform() {
                    d.choose(0).unwrap();
                    continue;
                }
                let Step::Say(previous) = &d.steps[d.pos - 1] else {
                    panic!("{event}")
                };
                let buttons = option_ids(alternatives.next().expect(event));
                let ids = if event == "YamiHi_SukiHi_4" {
                    vec![format!("{}_pi", previous.id)]
                } else {
                    (1..=3).map(|i| format!("{}_Option00{i}", previous.id)).collect()
                };
                assert_eq!(buttons, ids, "{event}");
                counts[1] += 1;
                if event == "Event_Pinojien" {
                    d.submit_freeform("ok").unwrap();
                } else {
                    d.resolve_pc(0, Some("ok"), &lines, true).unwrap();
                }
            }
            for extra in alternatives {
                assert_eq!(event, "Event_Kurorekishi");
                assert_eq!(option_ids(extra), *actual.last().unwrap());
                counts[1] += 1;
            }
            assert_eq!(actual, expected, "{event}");
        }
        assert_eq!(counts, [4, 8]);
    }

    fn option_ids(call: &str) -> Vec<&str> {
        call.split_once(");")
            .unwrap()
            .0
            .split("JineType.")
            .skip(1)
            .map(|s| {
                s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .next()
                    .unwrap()
            })
            .collect()
    }

    #[test]
    fn static_jine_prompts_match_original_button_order() {
        let lines = crate::master::line();
        let mut counts = [0usize; 4];
        let mut events = 0;
        for entry in std::fs::read_dir("decomp/ngov3").unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "cs") {
                continue;
            }
            let event = path.file_stem().unwrap().to_str().unwrap();
            let source = std::fs::read_to_string(&path).unwrap();
            let mut expected = vec![];
            for call in source.split(".StartOption(").skip(1) {
                let ids = option_ids(call);
                if event.starts_with("Ending_") {
                    counts[1] += 1;
                } else if event == "Scenario_horror_day5_day" {
                    counts[2] += 1;
                } else if matches!(
                    event,
                    "Event_Pinojien"
                        | "Event_Instead"
                        | "Event_Kurorekishi"
                        | "Event_Yandeiru"
                        | "StressHi_FollowHi_1"
                        | "YamiHi_SukiHi_4"
                ) {
                    counts[3] += 1;
                } else {
                    assert!(!ids.is_empty(), "{event}");
                    expected.push(ids);
                    counts[0] += 1;
                }
            }
            if expected.is_empty() {
                continue;
            }
            let dialogue = Dialogue::start(event, &lines, true).expect(event);
            let actual: Vec<_> = dialogue
                .steps
                .iter()
                .filter_map(|step| match step {
                    Step::Choice(options) => Some(options.iter().map(|line| line.id.as_str()).collect::<Vec<_>>()),
                    _ => None,
                })
                .collect();
            assert_eq!(actual, expected, "{event}");
            for button in 0..expected.iter().map(Vec::len).max().unwrap() {
                check_static_replies(event, &source, &expected, button);
            }
            events += 1;
        }
        eprintln!("JINE: {events} scenarios; static, endings, day 29, freeform: {counts:?}");
        assert_eq!((events, counts), (40, [61, 12, 5, 12]));
    }

    fn check_static_replies(event: &str, source: &str, prompts: &[Vec<&str>], button: usize) {
        let mut runner = crate::runner::Runner::new();
        let mut game = crate::game::Game::new();
        runner.enqueue(event);
        runner.start_next(&mut game).expect(event);
        let mut history = vec![];
        let mut picked = vec![];
        while let Some(step) = runner.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
            match step {
                Step::Say(line) => {
                    history.push((line.speaker.clone(), line.id.clone()));
                    assert!(runner.advance());
                }
                Step::Choice(_) => {
                    let options = &prompts[picked.len()];
                    let index = button % options.len();
                    assert!(runner.choose(&mut game, options.len()).is_none());
                    let line = runner.choose(&mut game, index).expect(event);
                    assert_eq!(line.speaker, "pi", "{}", line.id);
                    assert_eq!(line.id, options[index]);
                    history.push((line.speaker, line.id));
                    picked.push(options[index]);
                }
            }
        }
        assert_eq!(picked.len(), prompts.len(), "{event}");
        let mut expected = vec![];
        let mut choices = picked.iter();
        let mut selected = true;
        for line in source.lines() {
            if let Some((_, condition)) = line.split_once("x.Value.id == JineType.") {
                let id = condition.split(')').next().unwrap();
                selected = picked.contains(&id);
            } else if line.trim() == "}).AddTo(compositeDisposable);" {
                selected = true;
            } else if !selected {
                continue;
            } else if line.contains(".StartOption(") {
                expected.push(("pi".to_owned(), choices.next().unwrap().to_string()));
            } else if let Some((_, call)) = line.split_once(".AddJineHistory(JineType.") {
                expected.push(("ame".to_owned(), call.split(')').next().unwrap().to_owned()));
            } else if let Some((_, call)) = line.split_once(".addEventSeparator(JineType.") {
                expected.push(("separator".to_owned(), call.split(')').next().unwrap().to_owned()));
            }
        }
        assert_eq!(history, expected, "{event}: {picked:?}");
    }

    #[test]
    fn localized_no_choices_remain_text() {
        let lines = crate::master::line();
        for id in ["Event_Sea_JINE002_Option002", "Event_Sumabura002_Option002"] {
            let row = lines.find(id).unwrap();
            assert_eq!(row.str("BodyEn"), "No");
            assert_eq!(row.str("BodySp"), "No");
        }
        assert_eq!(
            lines.find("Event_Dialog_JINE005_Option002").unwrap().str("BodyIt"),
            "No"
        );
    }

    #[test]
    fn ordinary_choices_reject_freeform() {
        let mut d = Dialogue::start("Event_Hairstyle", &load_lines(), true).unwrap();
        while matches!(d.current(), Some(Step::Say(_))) {
            d.advance();
        }
        assert!(matches!(d.current(), Some(Step::Choice(_))));
        assert!(!d.awaiting_freeform());
        assert!(d.submit_freeform("custom text").is_none());
        assert!(d.choose(0).is_some());
    }

    #[test]
    fn pinojien_whitespace_and_unicode_are_not_normalized() {
        for body in [" ", "\t\n", "あめ💜𐐀", "e\u{301}", "\u{200b}", "  text  "] {
            let mut d = Dialogue::pc_chat("Event_Pinojien", &load_lines(), true).unwrap();
            d.advance();
            let pi = d.submit_freeform(body).unwrap();
            assert_eq!(pi.text.as_bytes(), body.as_bytes());
            assert_eq!(pinojien_reply(&pi.text).text.as_bytes(), body.as_bytes());
            assert!(d.submit_freeform(body).is_none());
        }
    }

    #[test]
    fn scenario_table_covers_events() {
        let s = scenario_ids();
        assert_eq!(s.len(), 226);
        assert!(s.contains_key("Scenario_loop1_day1_day"));
    }

    #[test]
    fn tutorial_stream_waits_for_one_of_two_replies() {
        let lines = load_lines();
        let mut d = Dialogue::start("Scenario_loop1_day0_night_AfterHaisin", &lines, true).unwrap();
        for i in 17..=23 {
            assert!(matches!(d.current(), Some(Step::Say(line)) if line.id == format!("Day0_JINE{i:03}")));
            assert!(d.advance());
        }
        assert_eq!(
            d.choice_ids().unwrap(),
            ["Day0_JINE023_Oprtion001", "Day0_JINE023_Oprtion002"]
        );
        assert!(!d.advance());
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
        assert!(
            Dialogue::for_event("Scenario_loop1_day1_day", &lines, true)
                .unwrap()
                .len()
                > 1
        );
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

        let mut shared = 0;
        let picked = d.choose(1).unwrap();
        assert_eq!(picked.id, "Event_Hairstyle_JINE001_Option002");
        while !d.finished() {
            assert!(
                matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_Hairstyle_JINE002"),
                "{:?}",
                d.current()
            );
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
        d.choose(0).unwrap();

        d.set_skip_ids(vec![
            "Event_Dialog_JINE001_Reply002".into(),
            "Event_Dialog_JINE001_Reply003".into(),
        ]);
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_Dialog_JINE001_Reply001"));
        assert!(d.advance());
        assert!(matches!(d.current(), Some(Step::Say(l)) if l.id == "Event_Dialog_JINE002"));
    }
}
