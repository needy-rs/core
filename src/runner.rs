use crate::actionfx::{self, wait_ms, Fx};
use crate::dialogue::{event_tooltip, Dialogue, Line};
use crate::effects::{self, EventEffects};
use crate::game::Game;
use crate::master::Table;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};

pub const SEA_DECLINE_WAIT_MS: u32 = 1100;
pub const SEA_REPLY_WAIT_MS: u32 = 2400;

const META_JSON: &str = include_str!("../data/event_meta.json");
const BRANCHES_JSON: &str = include_str!("../data/event_branches.json");


#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventMeta {
    pub flags: Vec<(String, String)>,
    pub next: Vec<String>,
    pub bgm: Vec<String>,
    pub tooltips: Vec<String>,
    pub day_passing: bool,
}

pub fn load_meta() -> HashMap<String, EventMeta> {
    serde_json::from_str(META_JSON).expect("data/event_meta.json invalid")
}


fn scenario_chip(name: &str) -> Option<(&'static str, i32)> {
    Some(match name {
        "Scenario_Angel1" => ("Angel", 1),
        "Scenario_Angel2" => ("Angel", 2),
        "Scenario_Angel3" => ("Angel", 3),
        "Scenario_Angel4" => ("Angel", 4),
        "Scenario_Angel5" => ("Angel", 5),
        "Scenario_Angel6" => ("Angel", 6),
        "Scenario_PR1" => ("PR", 1),
        _ => return None,
    })
}



pub type BranchOps = Vec<Value>;

pub fn load_branches() -> HashMap<String, HashMap<String, BranchOps>> {
    serde_json::from_str(BRANCHES_JSON).expect("data/event_branches.json invalid")
}



pub fn apply_flag(g: &mut Game, key: &str, value: &str) -> bool {
    let b = value == "true";
    match key {
        "isHorror" => g.flags.is_horror = b,
        "isGedatsu" => {
            g.flags.is_gedatsu = b;
            g.is_gedatsu = b;
        }
        "inNightBonus" => g.in_night_bonus = b,
        "isOpenGinga" => g.flags.is_open_ginga = b,
        "wishlist" => match value.parse() {
            Ok(n) => g.flags.wishlist = n,
            Err(_) => return false,
        },
        "alphaLevel" => match value.parse() {
            Ok(n) => g.flags.alpha_level = n,
            Err(_) => return false,
        },
        "alpha" => match value.strip_prefix("AlphaType.") {
            Some(a) => g.flags.alpha = Some(a.to_string()),
            None => return false,
        },
        "nowEnding" => {
            let Some(name) = value.strip_prefix("EndingType.Ending_") else { return false };
            g.flags.ending_completed = name == "Completed";
            g.flags.ending_meta = name == "Meta";
            g.flags.now_ending = name != "None";
            g.flags.now_ending_name = if name == "None" { None } else { Some(name.to_string()) };
        }
        _ => return false,
    }
    true
}


pub struct Active {
    pub event: String,
    pub dialogue: Option<Dialogue>,
    pub tooltip: Option<String>,
    pub bgm: Vec<String>,
    next: Vec<String>,
    day_passing: bool,
    
    pub branch_fx: Vec<(u32, Fx)>,
    
    pending_ending: Option<String>,
    
    pending_achv: Option<String>,
    
    fired_lines: Vec<String>,

    sea_trip: bool,
}

impl Active {
    pub fn finished(&self) -> bool {
        self.dialogue.as_ref().is_none_or(Dialogue::finished)
    }
}

pub struct Runner {
    queue: VecDeque<String>,
    pub current: Option<Active>,
    lines: Table,
    effects: HashMap<String, EventEffects>,
    meta: HashMap<String, EventMeta>,
    branches: HashMap<String, HashMap<String, BranchOps>>,
    tooltips: Table,
    pub en: bool,
    
    pub last_ending: Option<String>,
}

impl Default for Runner {
    fn default() -> Self {
        Self::new()
    }
}

impl Runner {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            current: None,
            lines: crate::dialogue::load_lines(),
            effects: effects::load(),
            meta: load_meta(),
            branches: load_branches(),
            tooltips: crate::master::tooltip(),
            en: true,
            last_ending: None,
        }
    }

    
    pub fn enqueue(&mut self, name: &str) {
        if crate::uzagarami::is_playable(name) {
            self.queue.push_back(name.to_string());
        }
    }

    
    
    pub fn take_scripted_ending(&mut self) -> Option<String> {
        let front = self.queue.front()?;
        if front.starts_with("Ending_") && front != "Ending_Needy" && crate::ending_script::Playback::start(front).is_some() {
            return self.queue.pop_front();
        }
        None
    }

    pub fn queued(&self) -> Vec<&str> {
        self.queue.iter().map(String::as_str).collect()
    }

    
    
    pub fn remove_queued(&mut self, name: &str) {
        self.queue.retain(|n| n != name);
    }

    
    
    pub fn clear(&mut self) {
        self.queue.clear();
        self.current = None;
    }

    
    
    
    
    pub fn apply_meta_flags(&mut self, g: &mut Game, name: &str) {
        let Some(meta) = self.meta.get(name) else { return };
        for (k, v) in &meta.flags {
            apply_flag(g, k, v);
        }
        g.events_history.push(name.to_string());
    }

    pub fn start_next(&mut self, g: &mut Game) -> Option<&Active> {
        let name = self.queue.pop_front()?;
        effects::on_event_start(&self.effects, &name, &mut g.status);
        let meta = self.meta.get(&name).cloned().unwrap_or_default();
        for (k, v) in &meta.flags {
            apply_flag(g, k, v);
        }
        g.events_history.push(name.clone());
        crate::mail::window_event(g, &name);
        if name == "Event_LongLine" {
            g.pick_trauma();
        }
        if name == "Event_Sea" {
            g.shortcuts_enabled = false;
        }
        
        if let Some((alpha, level)) = scenario_chip(&name) {
            for e in g.get_chip(alpha, level) {
                self.queue.push_back(e);
            }
        }
        if let Some(n) = name.strip_prefix("TimePassing").and_then(|n| n.parse::<i32>().ok()) {
            for e in g.run_time_passing_event(n) {
                self.queue.push_back(e);
            }
        }
        let tooltip = meta
            .tooltips
            .first()
            .map(String::as_str)
            .or_else(|| event_tooltip(&name))
            .and_then(|id| self.tooltips.find(id))
            .map(|r| r.str(if self.en { "BodyEn" } else { "BodyJp" }).split_whitespace().collect::<Vec<_>>().join(" "));
        let next: Vec<String> = meta.next.iter().filter(|n| *n != "DayPassing").cloned().collect();
        self.current = Some(Active {
            dialogue: Dialogue::for_event(&name, &self.lines, self.en),
            event: name,
            tooltip,
            bgm: meta.bgm,
            next,
            day_passing: meta.day_passing,
            branch_fx: vec![],
            pending_ending: None,
            pending_achv: None,
            fired_lines: vec![],
            sea_trip: false,
        });
        self.current.as_ref()
    }

    pub fn advance(&mut self) -> bool {
        self.current.as_mut().and_then(|a| a.dialogue.as_mut()).is_some_and(Dialogue::advance)
    }

    
    
    
    pub fn choose(&mut self, g: &mut Game, idx: usize) -> Option<Line> {
        let a = self.current.as_mut()?;
        let d = a.dialogue.as_mut()?;
        let group = d.choice_ids();
        let picked = d.choose(idx)?;
        if a.event != "Event_Sea" {
            effects::on_option(&self.effects, &a.event, &picked.id, &mut g.status);
        }
        let Some(branches) = self.branches.get(&a.event) else { return Some(picked) };
        let Some(ops) = branches.get(&picked.id) else { return Some(picked) };
        d.set_skip_ids(other_branch_lines(branches, group.as_deref().unwrap_or_default(), &picked.id, ops));
        if a.event == "Event_Sea" {
            a.sea_trip = picked.id == "Event_Sea_JINE002_Option001";
            if a.sea_trip {
                a.branch_fx = actionfx::sea_trip(&g.status, g.flags.is_horror, g.flags.now_ending_name.as_deref() == Some("Ginga"));
            }
        } else {
            a.branch_fx = branch_ops_fx(ops, g, &mut a.pending_ending, &mut a.pending_achv);
        }
        Some(picked)
    }

    
    
    
    pub fn fire_line_branch(&mut self, g: &mut Game, line_id: &str) -> bool {
        let Some(a) = self.current.as_mut() else { return false };
        if line_id.contains("_Option") || a.fired_lines.iter().any(|x| x == line_id) {
            return false;
        }
        let Some(ops) = self.branches.get(&a.event).and_then(|b| b.get(line_id)) else { return false };
        a.fired_lines.push(line_id.to_string());
        let fx = branch_ops_fx(ops, g, &mut a.pending_ending, &mut a.pending_achv);
        a.branch_fx.extend(fx);
        true
    }

    
    pub fn take_branch_fx(&mut self) -> Vec<(u32, Fx)> {
        self.current.as_mut().map(|a| std::mem::take(&mut a.branch_fx)).unwrap_or_default()
    }

    
    
    pub fn finish(&mut self, g: &mut Game) -> Option<String> {
        if self.current.as_ref().is_some_and(|a| a.event == "Event_Sea" && !a.finished()) {
            return None;
        }
        let a = self.current.take()?;
        if a.event == "Event_Sea" {
            if a.sea_trip {
                effects::option_stats(&self.effects, &a.event, "Event_Sea_JINE002_Option001", &mut g.status);
                g.add_tweet(&crate::master::tweet(), "Event_Sea_Tweet001");
                let part = g.status.get(crate::status::StatusType::DayPart);
                let lang = g.notifications.lang.unwrap_or(if self.en { crate::stream::Lang::En } else { crate::stream::Lang::Jp });
                g.notifications.add_time_passing_lang(2, part, crate::master::system_text_cached(), lang);
                g.windows.new_window("Webcam", false);
                self.queue.clear();
            } else {
                g.shortcuts_enabled = true;
            }
        }
        for n in &a.next {
            self.enqueue(n);
        }
        if let Some(name) = &a.pending_ending {
            apply_flag(g, "nowEnding", &format!("EndingType.Ending_{name}"));
            if let Some(achv) = &a.pending_achv {
                if !g.achievements.iter().any(|x| x == achv) {
                    g.achievements.push(achv.clone());
                }
            }
            self.last_ending = Some(name.clone());
        }
        if a.day_passing {
            g.pass_day();
        }
        if a.event == "DayPassing" {
            g.day_passing();
        }
        Some(a.event)
    }

    
    pub fn take_last_ending(&mut self) -> Option<String> {
        self.last_ending.take()
    }
}



fn branch_ops_fx(ops: &[Value], g: &Game, pending_ending: &mut Option<String>, pending_achv: &mut Option<String>) -> Vec<(u32, Fx)> {
    let (yami, love) = (g.status.get(crate::status::StatusType::Yami), g.status.get(crate::status::StatusType::Love));
    let mut t = 0u32;
    let mut fx: Vec<(u32, Fx)> = vec![];
    for op in ops {
        let Some(kind) = op.as_array().and_then(|a| a.first()).and_then(Value::as_str) else { continue };
        let arg = op.as_array().and_then(|a| a.get(1)).and_then(Value::as_str).unwrap_or("");
        let cond = op.as_array().and_then(|a| a.get(2)).and_then(Value::as_str);
        let live = cond.is_none_or(|c| branch_cond_ok(g, c));
        match kind {
            "notify" if live => {
                if let Some(n) = op.get(1).and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok()) {
                    fx.push((t, Fx::NotifyTime(n)));
                }
            }
            "jine" => t += 1250,
            "wait" => t += wait_ms(arg),
            "se" if live => fx.push((t, Fx::Se(arg.into()))),
            "bgm" if live => fx.push((t, Fx::Bgm(arg.into()))),
            "anim" if live => fx.push((t, Fx::Anim(arg.into()))),
            "anim_base" if live => fx.push((t, Fx::AnimBase(arg.into()))),
            "tweet" if live => fx.push((t, Fx::Tweet(arg.into()))),
            "window" if live => fx.push((t, Fx::Window(arg.into()))),
            "close" if live => fx.push((t, Fx::Close(arg.into()))),
            
            "webcam" | "call" if live && arg == "GoOut" => {
                fx.push((t, Fx::Anim(crate::webcam::action_clip(crate::webcam::Action::GoOut, yami, love, g.flags.is_horror))));
            }
            "ending" => *pending_ending = Some(arg.trim_start_matches("Ending_").to_string()),
            "achv" => *pending_achv = Some(arg.to_string()),
            
            
            _ => {}
        }
    }
    fx
}


fn other_branch_lines(
    branches: &HashMap<String, BranchOps>,
    choices: &[String],
    picked: &str,
    picked_ops: &BranchOps,
) -> Vec<String> {
    let mut seen: std::collections::HashSet<_> = jine_ids(picked_ops).collect();
    choices.iter()
        .filter(|choice| choice.as_str() != picked)
        .filter_map(|choice| branches.get(choice))
        .flat_map(jine_ids)
        .filter(|id| seen.insert(id))
        .map(str::to_owned)
        .collect()
}

fn jine_ids(ops: &BranchOps) -> impl Iterator<Item = &str> {
    ops.iter()
        .filter(|o| o.as_array().and_then(|a| a.first()).and_then(Value::as_str) == Some("jine"))
        .filter_map(|o| o.as_array().and_then(|a| a.get(1)).and_then(Value::as_str))
}


fn branch_cond_ok(g: &Game, cond: &str) -> bool {
    if cond == "isHorror" {
        return g.flags.is_horror;
    }
    let Some(rest) = cond.strip_prefix("stat:") else { return false };
    let Some(pos) = rest.find(|c: char| matches!(c, '=' | '!' | '>' | '<')) else { return false };
    let expr = &rest[pos..];
    let oplen = expr.chars().take_while(|c| matches!(c, '=' | '!' | '>' | '<')).count();
    let op = &expr[..oplen];
    let Some(v) = expr[oplen..].trim().parse::<i32>().ok() else { return false };
    let Some(ty) = crate::status::StatusType::from_name(rest[..pos].trim()) else { return false };
    let cur = g.status.get(ty);
    match op {
        "==" => cur == v,
        "!=" => cur != v,
        ">=" => cur >= v,
        "<=" => cur <= v,
        ">" => cur > v,
        "<" => cur < v,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::Step;
    use crate::status::StatusType;

    #[test]
    fn flags_parse_known_forms() {
        let mut g = Game::new();
        assert!(apply_flag(&mut g, "isHorror", "true"));
        assert!(g.flags.is_horror);
        assert!(apply_flag(&mut g, "isGedatsu", "true"));
        assert!(g.is_gedatsu && g.flags.is_gedatsu);
        assert!(apply_flag(&mut g, "wishlist", "3"));
        assert_eq!(g.flags.wishlist, 3);
        assert!(apply_flag(&mut g, "alpha", "AlphaType.Kaidan"));
        assert_eq!(g.flags.alpha.as_deref(), Some("Kaidan"));
        assert!(apply_flag(&mut g, "nowEnding", "EndingType.Ending_Completed"));
        assert!(g.flags.ending_completed && g.flags.now_ending);
        assert!(apply_flag(&mut g, "nowEnding", "EndingType.Ending_None"));
        assert!(!g.flags.now_ending && g.flags.now_ending_name.is_none());
        assert!(!apply_flag(&mut g, "Trauma", "jines[id]"));
    }

    #[test]
    fn every_extracted_flag_is_either_applied_or_known_dynamic() {
        for (name, m) in load_meta() {
            for (k, v) in &m.flags {
                let mut g = Game::new();
                let ok = apply_flag(&mut g, k, v);
                assert!(ok || k == "Trauma" || k == "KituneJien", "{name}: {k} = {v}");
            }
        }
    }

    #[test]
    fn event_with_dialogue_choice_and_effects() {
        let mut g = Game::new();
        g.status.set(StatusType::Stress, 50);
        g.status.set(StatusType::DayPart, 0);
        let mut r = Runner::new();
        r.enqueue("Event_Sea");
        let a = r.start_next(&mut g).unwrap();
        assert_eq!(a.event, "Event_Sea");
        
        let mut guard = 0;
        while !matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Choice(_))) {
            assert!(r.advance());
            guard += 1;
            assert!(guard < 50);
        }
        let l = r.choose(&mut g, 0).unwrap();
        assert!(l.id.ends_with("Option001"), "{}", l.id);
        assert!(!g.shortcuts_enabled);
        assert_eq!(g.status.get(StatusType::Stress), 50);
        assert_eq!(g.status.get(StatusType::Love), 40);
        assert!(!g.awaiting_notification());
        assert!(g.tweet_queue.is_empty());
        assert!(r.finish(&mut g).is_none());
        assert!(r.advance());
        assert!(r.current.as_ref().unwrap().finished());
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Sea"));
        assert_eq!(g.status.get(StatusType::Stress), 35);
        assert_eq!(g.status.get(StatusType::Love), 46);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(g.notifications.list().iter().any(|n| matches!(n.kind, crate::notifications::Kind::TimePassing(2))));
        assert!(g.tweet_queue.iter().any(|(id, _)| id == "Event_Sea_Tweet001"));
        assert!(g.windows.is_app_open("Webcam"));
        assert_eq!(g.events_history, vec!["Event_Sea".to_string()]);
    }

    #[test]
    fn angel_scenario_queues_chip_and_blur_watching() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Scenario_Angel1");
        let a = r.start_next(&mut g).unwrap();
        assert_eq!(a.event, "Scenario_Angel1");
        assert!(g.neta.got_alpha.contains(&("Angel", 1)));
        assert_eq!(r.queued(), vec!["SetJineSeparator", "ChipGet_Angel_1", "ChipGet_Show", "BlurWatchingSp"]);
        assert_eq!(scenario_chip("Scenario_PR1"), Some(("PR", 1)));
        assert_eq!(scenario_chip("Scenario_loop1_day1_day"), None);
    }

    #[test]
    fn chain_and_day_passing() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Action_PlayKimeLove");
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(r.queued(), vec!["Ending_Lust"]); 

        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Ending_Completed");
        r.start_next(&mut g);
        assert!(g.flags.ending_completed);
        let day = g.status.get(StatusType::DayIndex);
        r.finish(&mut g);
        assert_eq!(g.status.get(StatusType::DayIndex), day + 1);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
    }

    #[test]
    fn action_notification_click_advances_time_through_runner() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::DayIndex, 4);
        let mut r = Runner::new();
        
        assert_eq!(g.execute_action("Zatudan_1"), Some(crate::game::ActionResult::Done));
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(g.awaiting_notification());
        assert_eq!(g.execute_action("Zatudan_1"), None);
        
        let id = g.notifications.list()[0].id;
        let mut notes = std::mem::take(&mut g.notifications);
        let click = notes.click(id, &mut g).unwrap();
        g.notifications = notes;
        assert!(!g.awaiting_notification());
        for e in &click.events {
            r.enqueue(e);
        }
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        assert!(g.executing_action.is_none() && !g.moved);
        
        g.executing_action = Some("Zatudan_1".into());
        g.moved = true;
        let q = g.run_time_passing_event(2);
        assert_eq!(g.status.get(StatusType::DayPart), 4);
        assert_eq!(q, vec!["DayPassing".to_string()]);
        for e in &q {
            r.enqueue(e);
        }
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(g.status.get(StatusType::DayIndex), 5);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
    }

    #[test]
    fn tooltip_music_and_missing_events() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_MuchaGag"); 
        assert!(r.queued().is_empty());
        r.enqueue("Scenario_loop1_day1_night");
        let a = r.start_next(&mut g).unwrap();
        assert_eq!(a.tooltip.as_deref(), Some("lets stream and get some more followers"));
        assert!(a.finished()); 
        let with_bgm = load_meta().into_iter().find(|(_, m)| !m.bgm.is_empty()).unwrap().0;
        r.enqueue(&with_bgm);
        assert!(!r.start_next(&mut g).unwrap().bgm.is_empty());
    }

    #[test]
    fn branches_json_covers_reference_events() {
        let b = load_branches();
        let has = |ops: &BranchOps, k: &str, arg: &str| {
            ops.iter().any(|o| {
                let a = o.as_array().unwrap();
                a.first().and_then(serde_json::Value::as_str) == Some(k)
                    && a.get(1).and_then(serde_json::Value::as_str) == Some(arg)
            })
        };
        
        let j = &b["Event_Jisatumisui"];
        assert_eq!(j.len(), 3);
        assert!(has(&j["Event_Jisatumisui002_Option003"], "ending", "Ending_Jisatu"));
        assert!(has(&j["Event_Jisatumisui002_Option003"], "achv", "Ending_Jisatuhoujo"));
        assert!(has(&j["Event_Jisatumisui002_Option001"], "jine", "Event_Jisatumisui003"));
        
        assert!(has(&b["Event_Okusan"]["Event_Okusan002_Option1"], "window", "GoOut"));
        assert!(b["Event_Sea"]["Event_Sea_JINE002_Option001"].iter().any(|o| {
            let a = o.as_array().unwrap();
            a.first().and_then(serde_json::Value::as_str) == Some("tdelta") && a.get(1).and_then(serde_json::Value::as_i64) == Some(2)
        }));
        
        assert!(has(&b["Event_Hairstyle"]["Event_Hairstyle_JINE001_Option004"], "anim_base", "stream_ame_hair_drill"));
    }

    #[test]
    fn yutabon_final_choice_restores_stamps_and_ends_after_delay() {
        let branches = load_branches();
        let ops = &branches["Event_Yutabon"]["Event_Yutabon004_Option001"];
        assert_eq!(ops, &vec![serde_json::json!(["wait", "1500"]), serde_json::json!(["stamp"]), serde_json::json!(["end"])]);
        let mut runner = Runner::new();
        let mut game = Game::new();
        runner.enqueue("Event_Yutabon");
        runner.start_next(&mut game);
        for _ in 0..4 {
            while runner.current.as_ref().unwrap().dialogue.as_ref().unwrap().current().is_some_and(|s| matches!(s, crate::dialogue::Step::Say(_))) {
                runner.advance();
            }
            assert!(runner.choose(&mut game, 0).is_some());
        }
        assert!(runner.current.as_ref().unwrap().finished());
        assert_eq!(runner.finish(&mut game).as_deref(), Some("Event_Yutabon"));
    }

    #[test]
    fn jisatumisui_option3_leads_to_jisatu_ending() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Jisatumisui");
        r.start_next(&mut g);
        
        let mut seen: Vec<String> = vec![];
        let mut guard = 0;
        while !matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Choice(_))) {
            if let Some(Step::Say(l)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
                seen.push(l.id.clone());
            }
            assert!(r.advance());
            guard += 1;
            assert!(guard < 50);
        }
        assert!(seen.contains(&"Event_Jisatumisui001".to_string()));
        let picked = r.choose(&mut g, 2).unwrap();
        assert_eq!(picked.id, "Event_Jisatumisui002_Option003");
        
        let mut after: Vec<String> = vec![];
        while !r.current.as_ref().unwrap().finished() && guard < 50 {
            if let Some(Step::Say(l)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
                after.push(l.id.clone());
            }
            assert!(r.advance());
            guard += 1;
        }
        assert_eq!(after, ["Event_Jisatumisui006", "Event_Jisatumisui007", "Event_Jisatumisui008"]);
        r.finish(&mut g);
        
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jisatu"));
        assert!(g.flags.now_ending);
        assert!(g.achievements.contains(&"Ending_Jisatuhoujo".to_string()));
        assert_eq!(r.take_last_ending().as_deref(), Some("Jisatu"));
        assert!(r.take_last_ending().is_none());
    }

    #[test]
    fn jisatumisui_does_not_set_ending_at_start() {
        
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Jisatumisui");
        r.start_next(&mut g);
        assert!(g.flags.now_ending_name.is_none());
    }

    #[test]
    fn line_branch_applies_fx_once() {
        
        
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Scenario_jikka");
        r.start_next(&mut g);
        let mut guard = 0;
        while !matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Say(l)) if l.id == "Scenario_jikka_LINE004_pi") {
            assert!(r.advance());
            guard += 1;
            assert!(guard < 50);
        }
        assert!(r.fire_line_branch(&mut g, "Scenario_jikka_LINE004_pi"));
        assert!(!r.fire_line_branch(&mut g, "Scenario_jikka_LINE004_pi"), "повторно не срабатывает");
        let fx = r.take_branch_fx();
        assert_eq!(fx[0], (2200, Fx::Anim("positive".into())));
        assert!(!r.fire_line_branch(&mut g, "Event_Sea_JINE001"), "строки нет среди ветвей");
        assert!(!r.fire_line_branch(&mut g, "Event_Sea_JINE002_Option001"), "опции выбора — через choose()");
    }

    #[test]
    fn branch_set_base_anim_becomes_anim_base() {
        let g = Game::new();
        let ops: Vec<serde_json::Value> = serde_json::from_str(r#"[["anim_base","stream_ame_hair_side"],["anim","positive"]]"#).unwrap();
        let mut ending = None;
        let mut achv = None;
        let fx = branch_ops_fx(&ops, &g, &mut ending, &mut achv);
        assert_eq!(fx[0], (0, Fx::AnimBase("stream_ame_hair_side".into())));
        assert_eq!(fx[1], (0, Fx::Anim("positive".into())));
    }

    #[test]
    fn choose_collects_branch_fx() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        let mut r = Runner::new();
        r.enqueue("Event_Sea");
        r.start_next(&mut g);
        let mut guard = 0;
        while !matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Choice(_))) {
            assert!(r.advance());
            guard += 1;
            assert!(guard < 50);
        }
        r.choose(&mut g, 0);
        
        assert!(matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Say(l)) if l.id == "Event_Sea_JINE003"), "{:?}", r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current());
        
        let fx = r.take_branch_fx();
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Anim(_))));
        assert!(fx.contains(&(2000, Fx::Close("Webcam".into()))));
        assert!(fx.contains(&(2000, Fx::Window("Train".into()))));
        assert!(fx.contains(&(2000, Fx::Bgm("BGM_Train".into()))));
        assert!(fx.contains(&(15_000, Fx::SeaReturn { train: "Train", bgm: Some("BGM_mainloop_kenjo") })));
        assert!(r.take_branch_fx().is_empty(), "fx выгружаются один раз");
    }

    #[test]
    fn sea_decline_restores_shortcuts_without_trip() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Sea");
        r.start_next(&mut g);
        while !matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Choice(_))) {
            assert!(r.advance());
        }
        r.choose(&mut g, 1).unwrap();
        assert!(matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Say(l)) if l.id == "Event_Sea_JINE004"));
        assert!(!g.shortcuts_enabled);
        assert!(r.take_branch_fx().is_empty());
        r.advance();
        r.finish(&mut g).unwrap();
        assert!(g.shortcuts_enabled);
        assert!(!g.awaiting_notification());
        assert!(g.tweet_queue.is_empty());
    }

    #[test]
    fn horror_day27_chain_reaches_day28() {
        
        
        let mut g = Game::new();
        g.flags.is_horror = true;
        g.status.set(StatusType::DayIndex, 27);
        g.status.set(StatusType::DayPart, 0);
        let mut r = Runner::new();

        r.enqueue("Scenario_horror_day3_day");
        assert_eq!(r.start_next(&mut g).unwrap().event, "Scenario_horror_day3_day");
        r.finish(&mut g);
        assert!(r.queued().is_empty(), "день 3 сам по себе не ставит продолжение (его даёт кнопка `Dielog`)");

        
        r.enqueue("Scenario_horror_day3_day_AfterSine");
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(r.queued(), vec!["Action_HaishinStart"], "финал AfterSine — стрим дня 3");
        r.remove_queued("Action_HaishinStart");

        
        
        g.status.set(StatusType::DayPart, 2);
        r.enqueue("TimePassing1");
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(r.queued(), vec!["DayPassing"]);
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(g.status.get(StatusType::DayIndex), 28);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
    }
}
