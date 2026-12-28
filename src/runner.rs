use crate::actionfx::{self, wait_ms, Fx};
use crate::dialogue::{event_tooltip, Dialogue, Line};
use crate::effects::{self, EventEffects};
use crate::game::Game;
use crate::master::Table;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};

#[cfg(test)]
mod ordinary;

pub const SEA_DECLINE_WAIT_MS: u32 = 1100;
pub const SEA_REPLY_WAIT_MS: u32 = 2400;
const AFTER_TUTORIAL_STREAM: &str = "Scenario_loop1_day0_night_AfterHaisin";
const FIRST_STAMP_DAY: &str = "Scenario_loop1_day1_day";

const META_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/event_meta.json"));
const BRANCHES_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/event_branches.json"));

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventMeta {
    pub flags: Vec<(String, String)>,
    pub next: Vec<String>,
    pub bgm: Vec<String>,
    pub tooltips: Vec<String>,
    pub day_passing: bool,
    pub jine_text: Option<String>,
    #[serde(default)]
    pub love_ending_flags: Vec<(String, String)>,
    #[serde(default)]
    pub love_ending_next: Vec<String>,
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
            let Some(name) = value.strip_prefix("EndingType.Ending_") else {
                return false;
            };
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
    rent: Option<crate::mail::RentIntro>,
    popups: Option<crate::mail::PopupBurst>,
    pc_chat: bool,
    pc_stress: i32,
    pc_before_line: Option<(String, i32)>,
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
    dialog_points: i32,
    dialog_reply: Option<DialogReply>,
    pending_action: Option<String>,
    pending_unclose: Option<String>,
    pending_state: Vec<Value>,
    branch_duration_ms: u32,
    drain: Option<actionfx::DrainKind>,
    first_stamp: Option<FirstStamp>,
    tutorial_result: Option<TutorialResult>,
}

enum DialogReply {
    Next(u32),
    Publish,
}

#[derive(Clone, Copy)]
enum TutorialResult {
    Start,
    Opening(u64),
    Publishing(u64),
    Reading(u64),
    Reveal(u64),
    Webcam(u64),
    BeforeChat(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FirstStamp {
    Locked,
    Waiting,
    Sent,
}

impl Active {
    fn publish_dialog(&mut self, at: u32) {
        let result = match self.dialog_points {
            7.. => "Good",
            3..=6 => "Normal",
            _ => "Bad",
        };
        self.branch_fx
            .push((at, Fx::Tweet(format!("Event_Dialog_Tweet_{result}"))));
        self.branch_fx.push((at, Fx::Window("Poketter".into())));
        self.branch_fx.push((at, Fx::ShootTweets));
        self.branch_fx
            .push((at + 2 * crate::live::SLOW, Fx::Drain(actionfx::DrainKind::Tweets)));
        self.branch_duration_ms = at + 3 * crate::live::SLOW;
    }

    fn choose_dialog(&mut self, g: &mut Game, ops: &BranchOps) {
        let mut delayed = false;
        let mut replied = false;
        for op in ops {
            match op[0].as_str() {
                Some("point") => self.dialog_points += op[1].as_i64().unwrap_or_default() as i32,
                Some("wait") => delayed = true,
                Some("jine") => replied = true,
                Some("stat") if op[1] == "Stress" => {
                    let delta = op[2].as_i64().unwrap_or_default() as i32;
                    if !self.pc_chat || !delayed {
                        g.status.update(crate::status::StatusType::Stress, delta);
                    } else if replied {
                        self.pc_stress += delta;
                    } else if let Some(id) = jine_ids(ops).next() {
                        self.pc_before_line = Some((id.into(), delta));
                    }
                }
                Some("call") => {
                    self.dialog_reply = Some(match op[1].as_str() {
                        Some("lastTweet") => DialogReply::Publish,
                        Some("eventContinue3") => DialogReply::Next(0),
                        Some("eventContinue4" | "eventContinue5") => DialogReply::Next(crate::live::MIDDLE),
                        _ => DialogReply::Next(crate::live::FAST),
                    })
                }
                _ => {}
            }
        }
        self.branch_duration_ms = branch_elapsed(ops, Some("jine"));
        if !self.pc_chat && matches!(self.dialog_reply.take(), Some(DialogReply::Publish)) {
            self.publish_dialog(branch_elapsed(ops, None));
        }
    }

    pub fn tutorial_chat(&self) -> bool {
        matches!(self.event.as_str(), AFTER_TUTORIAL_STREAM | FIRST_STAMP_DAY)
    }

    pub fn tutorial_result_opening(&self) -> bool {
        matches!(
            self.tutorial_result,
            Some(TutorialResult::Start | TutorialResult::Opening(_))
        )
    }

    pub fn restore_tutorial_choice(&self, g: &mut Game) {
        if self.tutorial_chat()
            && !g.windows.is_app_open("Jine")
            && matches!(
                self.dialogue.as_ref().and_then(Dialogue::current),
                Some(crate::dialogue::Step::Choice(_))
            )
            && !g.notifications.list().iter().any(|n| n.app == "Jine")
        {
            g.windows.new_window("Jine", false);
        }
    }

    pub fn stamps_locked(&self) -> bool {
        self.first_stamp == Some(FirstStamp::Locked)
    }

    pub fn waiting_for_first_stamp(&self) -> bool {
        self.first_stamp == Some(FirstStamp::Waiting)
    }

    pub fn prompt_first_stamp(&mut self, g: &mut Game) -> bool {
        if !self.stamps_locked() || !self.dialogue.as_ref().is_some_and(Dialogue::finished) {
            return false;
        }
        self.first_stamp = Some(FirstStamp::Waiting);
        g.moved = false;
        g.shortcuts_enabled = true;
        if !g.windows.is_app_open("Jine") {
            g.windows.new_window("Jine", false);
        }
        true
    }

    pub fn player_sent_stamp(&mut self) {
        if self.waiting_for_first_stamp() {
            self.first_stamp = Some(FirstStamp::Sent);
        }
    }

    pub fn overnight_prompt(&self) -> bool {
        matches!(
            self.event.as_str(),
            "Scenario_jikka" | "Scenario_topstreamer_trakenjoikeike" | "Scenario_topstreamer_trakenjoikeikeatonobi"
        )
    }

    pub fn is_phone_call(&self) -> bool {
        phone_call(&self.event)
    }
    pub fn branch_duration_ms(&self) -> u32 {
        self.branch_duration_ms
    }

    pub fn is_pc_chat(&self) -> bool {
        self.pc_chat
    }

    pub fn finished(&self) -> bool {
        self.rent.is_none()
            && self.popups.is_none()
            && self.tutorial_result.is_none()
            && !self.stamps_locked()
            && !self.waiting_for_first_stamp()
            && self.dialogue.as_ref().is_none_or(Dialogue::finished)
    }
}

fn phone_call(event: &str) -> bool {
    matches!(event, "Event_Amecalling_Kawaii" | "Event_Amecalling_Kowai")
}

fn after_message(event: &str) -> bool {
    actionfx::closing_stress(event).is_some()
}

fn automatic_command(event: &str) -> Option<(&'static str, u32, u32)> {
    let middle = wait_ms("Constants.MIDDLE");
    match event {
        "Event_Limit" => Some(("SleepToTomorrow3", middle, 0)),
        "Event_Gameholic" => Some(("EntameGame", middle, 0)),
        "Event_Wishlist_day2_4" => Some(("PlayMakeLove", 3 * middle, 4500)),
        _ => None,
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
        if front.starts_with("Ending_")
            && front != "Ending_Needy"
            && crate::ending_script::Playback::start(front).is_some()
        {
            return self.queue.pop_front();
        }
        None
    }

    pub fn queued(&self) -> Vec<&str> {
        self.queue.iter().map(String::as_str).collect()
    }

    pub fn stamp_tutorial_pending(&self, g: &Game, last_day: i32) -> bool {
        if self.current.as_ref().is_some_and(Active::stamps_locked) || self.queue.iter().any(|e| e == FIRST_STAMP_DAY) {
            return true;
        }
        if last_day == 2 || g.status.get(crate::status::StatusType::DayIndex) != 2 || g.flags.now_ending {
            return false;
        }
        let mut flags = g.flags.clone();
        flags.is_gedatsu = g.is_gedatsu;
        matches!(crate::events::fetch_day_event(&mut flags, &g.status, &g.neta),
            crate::events::DayEvent::Event(name) if name == FIRST_STAMP_DAY)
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
        let love_action = matches!(name, "Action_PlayMakeLove" | "Action_PlayKimeLove");
        let love_ending = g.status.get(crate::status::StatusType::MadeLoveCounter) >= 6;
        for (k, v) in meta
            .flags
            .iter()
            .chain(meta.love_ending_flags.iter().filter(|_| love_action && love_ending))
        {
            if k == "nowEnding" && (name == "Scenario_horror_day5_day" || love_action && !love_ending) {
                continue;
            }
            apply_flag(g, k, v);
        }
        g.events_history.push(name.to_string());
    }

    pub fn take_haishin_end(&mut self) -> bool {
        if self.current.is_some() || self.queue.front().map(String::as_str) != Some("Action_HaishinEnd") {
            return false;
        }
        self.queue.pop_front();
        true
    }

    pub fn start_ending_bank(&mut self, g: &mut Game) -> bool {
        let horror = g.flags.is_horror && (25..=27).contains(&g.status.get(crate::status::StatusType::DayIndex));
        if self.current.is_some()
            || !(g.flags.now_ending || horror)
            || self.queue.front().map(String::as_str) != Some("Action_HaishinStart")
        {
            return false;
        }
        g.events_history.push(self.queue.pop_front().unwrap());
        g.shortcuts_enabled = false;
        g.commands_enabled = false;
        g.moved = true;
        g.status.set(crate::status::StatusType::Tension, 20);
        g.windows.clean_on_command(false, false);
        for app in ["Webcam", "NetaChoose"] {
            g.windows.close_app(app);
        }
        for app in ["Jine", "Poketter"] {
            g.windows.minify_app(app);
        }
        g.windows.new_window("Bank", false);
        true
    }

    pub fn start_next(&mut self, g: &mut Game) -> Option<&Active> {
        self.start_next_mode(g, false)
    }

    pub fn start_next_pc(&mut self, g: &mut Game) -> Option<&Active> {
        self.start_next_mode(g, true)
    }

    pub fn resolve_pc(&mut self, elapsed: u64, body: Option<&str>) -> Option<crate::jine::FreeformReply> {
        let a = self.current.as_mut().filter(|a| a.pc_chat)?;
        let reply = a.dialogue.as_mut()?.resolve_pc(elapsed, body, &self.lines, self.en)?;
        if a.event == "Event_Yandeiru" {
            a.pc_before_line = Some((reply.lines[0].into(), reply.stress));
        } else {
            a.pc_stress += reply.stress;
        }
        Some(reply)
    }

    pub fn begin_pc_line(&mut self, g: &mut Game) {
        let Some(a) = self.current.as_mut().filter(|a| a.pc_before_line.is_some()) else {
            return;
        };
        let Some(crate::dialogue::Step::Say(line)) = a.dialogue.as_ref().and_then(Dialogue::current) else {
            return;
        };
        if let Some((_, delta)) = a.pc_before_line.take_if(|(id, _)| *id == line.id) {
            g.status.update(crate::status::StatusType::Stress, delta);
        }
    }

    fn start_next_mode(&mut self, g: &mut Game, pc: bool) -> Option<&Active> {
        if self.current.is_some() {
            return None;
        }
        let name = self.queue.pop_front()?;
        if matches!(
            name.as_str(),
            "Scenario_horror_day1_day"
                | "Scenario_horror_day2_day"
                | "Scenario_horror_day3_day"
                | "Scenario_horror_day4_day"
                | "Scenario_horror_day4_day_hakkyoed"
                | "Scenario_horror_day5_day"
        ) {
            g.shortcuts_enabled = false;
        }
        if name == "Status_Stress1_Night" {
            g.command_achievements.insert("Command_Wrist".into());
        }
        let wake_after = match name.as_str() {
            "Event_Okiru_Afternoon" => 1,
            "Event_Okiru_Night" => 2,
            _ => 0,
        };
        if wake_after > 0 {
            self.queue.extend(g.advance_event_time(wake_after));
        }
        let love_action = matches!(name.as_str(), "Action_PlayMakeLove" | "Action_PlayKimeLove");
        let love_ending = g.status.get(crate::status::StatusType::MadeLoveCounter) >= 6;
        let chat = pc.then(|| Dialogue::pc_chat(&name, &self.lines, self.en)).flatten();
        let tutorial = name == AFTER_TUTORIAL_STREAM;
        if tutorial {
            g.executing_action = None;
        }
        let tutorial_result = (pc && tutorial).then_some(TutorialResult::Start);
        if tutorial_result.is_none() && chat.is_none() && !after_message(&name) {
            effects::on_event_start(&self.effects, &name, &mut g.status);
        }
        let mut meta = self.meta.get(&name).cloned().unwrap_or_default();
        if name == "Event_CheckBGM" {
            use crate::status::StatusType;
            let day = g.status.get(StatusType::DayIndex);
            let followers = g.status.get(StatusType::Follower);
            meta.bgm = crate::audio::mainloop_bgm(day, followers, g.flags.is_horror)
                .into_iter()
                .map(str::to_owned)
                .collect();
        }
        for (k, v) in meta
            .flags
            .iter()
            .chain(meta.love_ending_flags.iter().filter(|_| love_action && love_ending))
        {
            if name == "Event_Nerarenai_Night" && k == "inNightBonus" {
                continue;
            }
            if k == "nowEnding" && (name == "Scenario_horror_day5_day" || love_action && !love_ending) {
                continue;
            }
            apply_flag(g, k, v);
        }
        let reserved =
            (name.starts_with("LineWeekDay") || name == "Event_tekiTalk") && g.events_history.last() == Some(&name);
        if !reserved {
            g.events_history.push(name.clone());
        }
        if name == "Event_Rentan_Comeback" {
            g.shortcuts_enabled = false;
            g.windows.new_window("Webcam", true);
            g.windows.toggle_maximize("Webcam");
        }
        let rent = (pc && name == "Scenario_Yachin").then(crate::mail::RentIntro::default);
        let popups = if pc && name == crate::mail::crash_mail_submit() {
            Some(crate::mail::PopupBurst::new(g))
        } else {
            if rent.is_none() {
                crate::mail::window_event(g, &name);
            }
            None
        };
        if name == "HaishinStart_Ideon" {
            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.commands_enabled = false;
            g.shortcuts_enabled = false;
            g.windows.new_window("Broadcast", false);
            g.windows.uncloseable("Broadcast");
            g.windows.unmovable("Broadcast");
        }
        if name == "Scenario_horror_day5_day" {
            g.shortcuts_enabled = false;
            g.windows.close_app("TaskManager");
        }
        if name == "Action_HaishinDark" {
            g.windows.clean_on_command(false, false);
            for app in ["Webcam", "NetaChoose", "Login", "Bank"] {
                g.windows.close_app(app);
            }
            for app in ["Jine", "Poketter"] {
                g.windows.minify_app(app);
            }
            g.commands_enabled = false;
            g.shortcuts_enabled = false;
            g.moved = true;
            g.windows.new_window("LiveDark", false);
            g.windows.uncloseable("LiveDark");
            g.windows.unmovable("LiveDark");
        }
        if name == "Event_MV_shuroku" {
            g.commands_enabled = false;
            g.shortcuts_enabled = false;
        }
        if name == "Event_LongLine" {
            g.pick_trauma();
        }
        if automatic_command(&name).is_some()
            || matches!(
                name.as_str(),
                "Event_DateHolic" | "Event_Sea" | "Event_LoveJINE" | "Event_Okusan"
            )
        {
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
            .map(|r| {
                r.str(if self.en { "BodyEn" } else { "BodyJp" })
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            });
        let cast = name == "Action_HaishinStart";
        let yami_final =
            g.flags.alpha.as_deref() == Some("Yamihaishin") && g.flags.alpha_level == 5 && !g.flags.now_ending;
        let next: Vec<String> = meta
            .next
            .iter()
            .chain(meta.love_ending_next.iter().filter(|_| love_action && love_ending))
            .filter(|n| (tutorial || *n != "DayPassing") && (!love_action || love_ending || *n != "Ending_Lust"))
            .filter(|n| !cast || *n != "Ending_Yami" || yami_final)
            .cloned()
            .collect();
        self.current = Some(Active {
            tutorial_result,
            first_stamp: (pc && name == FIRST_STAMP_DAY).then_some(FirstStamp::Locked),
            rent,
            popups,
            pc_chat: chat.is_some(),
            pc_stress: 0,
            pc_before_line: None,
            dialogue: if cast {
                None
            } else {
                chat.or_else(|| meta.jine_text.map(|text| Dialogue::ame_message(&name, text)))
                    .or_else(|| Dialogue::for_event(&name, &self.lines, self.en))
            },
            event: name,
            tooltip,
            bgm: meta.bgm,
            next,
            day_passing: meta.day_passing && !tutorial,
            branch_fx: vec![],
            pending_ending: None,
            pending_achv: None,
            fired_lines: vec![],
            sea_trip: false,
            dialog_points: 0,
            dialog_reply: None,
            pending_action: None,
            pending_unclose: None,
            pending_state: vec![],
            branch_duration_ms: 0,
            drain: None,
        });
        self.current.as_ref()
    }

    pub fn wait_for_tutorial_result(&mut self, g: &mut Game, now: u64, skip: bool, queue: &mut Vec<(u64, Fx)>) -> bool {
        use TutorialResult::*;
        let Some(a) = self.current.as_mut() else { return false };
        let Some(stage) = a.tutorial_result else { return false };
        let middle = u64::from(crate::live::MIDDLE);
        let next = match stage {
            Start => Opening(now + middle),
            Opening(due) if skip || now >= due => Publishing(now + middle),
            Publishing(due) if now >= due => {
                Reading(now + middle + g.tweet_queue.len() as u64 * u64::from(crate::live::SLOW))
            }
            Reading(due) if skip || now >= due => {
                if !g.tweet_queue.is_empty() {
                    queue.push((now, Fx::ShootTweets));
                    a.tutorial_result = Some(Reading(now));
                    return true;
                }
                g.windows.new_window("TaskManager", true);
                effects::on_event_start(&self.effects, &a.event, &mut g.status);
                queue.push((now, Fx::Se("SE_renewal".into())));
                queue.push((now + 1250, Fx::Se("SE_status_up".into())));
                queue.push((now + 1250, Fx::Se("SE_stress_up_lv1".into())));
                Reveal(now + 1250)
            }
            Reveal(due) if now >= due => {
                g.status.delta_to_status();
                for (ms, fx) in actionfx::event_effects(&a.event, &g.status, g.flags.is_horror) {
                    if ms > 0 {
                        queue.push((now, fx));
                    }
                }
                Webcam(now + middle)
            }
            Webcam(due) if skip || now >= due => BeforeChat(now + middle),
            BeforeChat(due) if skip || now >= due => {
                a.tutorial_result = None;
                return skip;
            }
            _ => return true,
        };
        a.tutorial_result = Some(next);
        true
    }

    pub fn advance(&mut self) -> bool {
        let Some(a) = self
            .current
            .as_mut()
            .filter(|a| a.rent.is_none() && a.tutorial_result.is_none())
        else {
            return false;
        };
        if (a.tutorial_chat() || a.pc_chat) && a.dialogue.as_ref().is_some_and(Dialogue::finished) {
            return false;
        }
        a.dialogue.as_mut().is_some_and(Dialogue::advance)
    }

    pub fn advance_with_reply(&mut self, g: &mut Game) -> u32 {
        let last_tutorial_line = self.current.as_ref().is_some_and(|a| {
            a.event == FIRST_STAMP_DAY
                && matches!(
                    a.dialogue.as_ref().and_then(|d| d.current()),
                    Some(crate::dialogue::Step::Say(line)) if line.id == "Day1_JINE009"
                )
        });
        if !self.advance() {
            return 0;
        }
        if last_tutorial_line {
            return wait_ms("Constants.MIDDLE");
        }
        if let Some(a) = self.current.as_mut() {
            if a.event.starts_with("LineWeekDay") && a.finished() {
                return crate::live::MIDDLE;
            }
            if let Some(reply) = a.dialog_reply.take() {
                if a.pc_stress != 0 {
                    g.status
                        .update(crate::status::StatusType::Stress, std::mem::take(&mut a.pc_stress));
                }
                match reply {
                    DialogReply::Next(delay) => return delay,
                    DialogReply::Publish => a.publish_dialog(0),
                }
                return a.branch_duration_ms;
            }
        }
        let Some(a) = self
            .current
            .as_mut()
            .filter(|a| a.event == "Scenario_jikka" && a.finished())
        else {
            return 0;
        };
        if a.pending_state.is_empty() {
            return 0;
        }
        apply_branch_state(&std::mem::take(&mut a.pending_state), g, &mut self.queue);
        wait_ms("Constants.MIDDLE")
    }

    pub fn choose(&mut self, g: &mut Game, idx: usize) -> Option<Line> {
        let a = self.current.as_mut()?;
        let d = a.dialogue.as_mut()?;
        let group = d.choice_ids();
        let picked = d.choose(idx)?;
        if a.event == "Event_Dialog" {
            let branches = self.branches.get(&a.event)?;
            let ops = branches.get(&picked.id)?;
            d.set_skip_ids(other_branch_lines(
                branches,
                group.as_deref().unwrap_or_default(),
                &picked.id,
                ops,
            ));
            a.choose_dialog(g, ops);
            return Some(picked);
        }
        if a.pc_chat {
            if let Some(ops) = self.branches.get(&a.event).and_then(|b| b.get(&picked.id)) {
                for op in ops.iter().filter(|op| op[0] == "stat" && op[1] == "Stress") {
                    let delta = op[2].as_i64().unwrap_or_default() as i32;
                    if a.event == "Event_Kurorekishi" {
                        a.pc_stress += delta;
                    } else if let Some(id) = ops.iter().find(|op| op[0] == "jine").and_then(|op| op[1].as_str()) {
                        let at = if picked.id.starts_with("Event_Yandeiru001_") {
                            id
                        } else if picked.id.starts_with("Event_Yandeiru005_") {
                            "Event_Yandeiru009"
                        } else {
                            "Event_Yandeiru013"
                        };
                        a.pc_before_line = Some((at.into(), delta));
                    }
                }
            }
        } else if a.event == "Event_Pudding" {
            a.pc_stress = self
                .effects
                .get(&a.event)
                .and_then(|e| e.options.get(&picked.id))
                .into_iter()
                .flatten()
                .filter(|(stat, _)| stat == "Stress")
                .map(|(_, delta)| *delta)
                .sum();
        } else if a.event == "Event_MV_shuroku" {
            effects::option_stats(&self.effects, &a.event, &picked.id, &mut g.status);
        } else if !matches!(a.event.as_str(), "Event_Sea" | "Event_MailInterview") {
            effects::on_option(&self.effects, &a.event, &picked.id, &mut g.status);
        }
        let Some(branches) = self.branches.get(&a.event) else {
            return Some(picked);
        };
        let Some(ops) = branches.get(&picked.id) else {
            return Some(picked);
        };
        d.set_skip_ids(other_branch_lines(
            branches,
            group.as_deref().unwrap_or_default(),
            &picked.id,
            ops,
        ));
        if a.pc_chat || a.tutorial_chat() {
            a.branch_duration_ms = branch_elapsed(ops, Some("jine"));
            return Some(picked);
        }
        if a.event != "Event_Sea" {
            defer_branch_state(ops, g, &mut self.queue, &mut a.pending_state);
        }
        for op in ops {
            match op.get(0).and_then(Value::as_str) {
                Some("action") => a.pending_action = op.get(1).and_then(Value::as_str).map(str::to_owned),
                Some("unclose") => a.pending_unclose = op.get(1).and_then(Value::as_str).map(str::to_owned),
                _ => {}
            }
        }
        if a.event == "Scenario_horror_day1_day" {
            a.branch_duration_ms = branch_elapsed(ops, Some("jine"));
        } else if a.event == "Event_Sea" {
            a.sea_trip = picked.id == "Event_Sea_JINE002_Option001";
            if a.sea_trip {
                a.branch_fx = actionfx::sea_trip(
                    &g.status,
                    g.flags.is_horror,
                    g.flags.now_ending_name.as_deref() == Some("Ginga"),
                );
            } else {
                a.branch_duration_ms = branch_elapsed(ops, Some("jine"));
            }
        } else {
            a.branch_fx = branch_ops_fx(ops, g, &mut a.pending_ending, &mut a.pending_achv);
            if a.overnight_prompt() {
                a.branch_fx.retain(|(_, fx)| !matches!(fx, Fx::BranchState(_)));
            }
            let stop = (a.overnight_prompt() || a.event == "Event_Pudding").then_some("jine");
            a.branch_duration_ms = branch_elapsed(ops, stop);
            if let Some(id) = &a.pending_action {
                let t = branch_elapsed(ops, Some("action"));
                a.branch_fx.extend(
                    actionfx::effects(id, &g.status, g.flags.is_horror, &mut |_| 0)
                        .into_iter()
                        .map(|(at, fx)| (t + at, fx)),
                );
                a.branch_fx.extend(
                    actionfx::shader_ops(&format!("Action_{id}"))
                        .into_iter()
                        .map(|(at, fx)| (t + at, fx)),
                );
                a.branch_duration_ms = a
                    .branch_duration_ms
                    .max(t + actionfx::duration_ms(id, &g.status, g.flags.is_horror));
            }
            a.branch_duration_ms = a.branch_duration_ms.max(fx_duration(&a.branch_fx));
        }
        Some(picked)
    }

    pub fn fire_line_branch(&mut self, g: &mut Game, line_id: &str) -> bool {
        let Some(a) = self.current.as_mut() else { return false };
        if a.overnight_prompt() && line_id.ends_with("_pi") {
            return false;
        }
        if line_id.contains("_Option") || a.fired_lines.iter().any(|x| x == line_id) {
            return false;
        }
        let Some(ops) = self.branches.get(&a.event).and_then(|b| b.get(line_id)) else {
            return false;
        };
        a.fired_lines.push(line_id.to_string());
        defer_branch_state(ops, g, &mut self.queue, &mut a.pending_state);
        let fx = branch_ops_fx(ops, g, &mut a.pending_ending, &mut a.pending_achv);
        a.branch_fx.extend(fx);
        a.branch_duration_ms = branch_elapsed(ops, None).max(fx_duration(&a.branch_fx));
        true
    }

    pub fn horror_finale(&mut self, g: &mut Game) -> bool {
        let Some(a) = self.current.as_mut().filter(|a| a.event == "Scenario_horror_day5_day") else {
            return false;
        };
        let reply = "Ending_KowaiInternet_Day5_LINE023_pi";
        if a.fired_lines.iter().any(|id| id == reply) {
            return false;
        }
        let Some(ops) = self.branches.get(&a.event).and_then(|b| b.get(reply)) else {
            return false;
        };
        let Some(last) = ops.iter().rposition(|op| op[0] == "jine") else {
            return false;
        };
        let tail = &ops[last + 1..];
        a.fired_lines.push(reply.into());
        defer_branch_state(tail, g, &mut self.queue, &mut a.pending_state);
        a.branch_fx = branch_ops_fx(tail, g, &mut a.pending_ending, &mut a.pending_achv);
        a.branch_duration_ms = branch_elapsed(tail, None);
        true
    }

    pub fn take_branch_fx(&mut self) -> Vec<(u32, Fx)> {
        self.current
            .as_mut()
            .map(|a| std::mem::take(&mut a.branch_fx))
            .unwrap_or_default()
    }

    pub fn apply_scheduled_state(&mut self, g: &mut Game, op: &Value) {
        let Some(a) = self.current.as_mut() else { return };
        if a.event == "Event_Wishlist_day1" && !a.finished() {
            return;
        }
        let Some(pos) = a.pending_state.iter().position(|pending| pending == op) else {
            return;
        };
        a.pending_state.remove(pos);
        apply_branch_state(std::slice::from_ref(op), g, &mut self.queue);
    }

    pub fn begin_drain(&mut self, kind: actionfx::DrainKind) {
        if let Some(a) = self.current.as_mut() {
            a.drain = Some(kind);
        }
    }

    pub fn poll_drain(&mut self, notification_children_empty: bool, tweet_queue_empty: bool) -> bool {
        let Some(a) = self.current.as_mut() else { return true };
        let ready = match a.drain {
            Some(actionfx::DrainKind::Notifications) => notification_children_empty,
            Some(actionfx::DrainKind::Tweets) => tweet_queue_empty,
            None => true,
        };
        if ready {
            a.drain = None;
        }
        ready
    }

    pub fn wait_for_rent(&mut self, g: &mut Game, now: u64, skip: bool) -> bool {
        let Some(active) = self.current.as_mut() else {
            return false;
        };
        let Some(intro) = active.rent.as_mut() else {
            return false;
        };
        if !intro.tick(g, now, skip) {
            return true;
        }
        active.rent = None;
        skip
    }

    pub fn tick_mail(&mut self, g: &mut Game, now: u64) {
        if let Some(active) = self.current.as_mut() {
            if active.popups.as_mut().is_some_and(|burst| burst.tick(g, now)) {
                active.popups = None;
            }
        }
    }

    pub fn schedule_automatic_command(&mut self, g: &Game) -> Option<u32> {
        let a = self.current.as_mut()?;
        let (id, delay, tail) = automatic_command(&a.event)?;
        if !a.finished() || a.pending_action.is_some() || !g.notifications.list().is_empty() {
            return None;
        }
        a.pending_action = Some(id.into());
        let cues = actionfx::effects(id, &g.status, g.flags.is_horror, &mut |_| 0);
        a.branch_fx.extend(
            cues.into_iter()
                .chain(actionfx::shader_ops(&format!("Action_{id}")))
                .map(|(at, fx)| (delay + at, fx)),
        );
        let duration = delay + actionfx::duration_ms(id, &g.status, g.flags.is_horror);
        a.branch_duration_ms = duration.max(fx_duration(&a.branch_fx)) + tail;
        Some(a.branch_duration_ms)
    }

    fn notify_time_passing(&mut self, g: &mut Game, time: i32) {
        let part = g.status.get(crate::status::StatusType::DayPart);
        let lang = g.notifications.lang.unwrap_or(if self.en {
            crate::stream::Lang::En
        } else {
            crate::stream::Lang::Jp
        });
        g.notifications
            .add_time_passing_lang(time, part, crate::master::system_text_cached(), lang);
        self.queue.clear();
    }

    pub fn finish(&mut self, g: &mut Game) -> Option<String> {
        if let Some(a) = self.current.as_mut() {
            if a.event == "Event_DateHolic" {
                if !a.finished() || !g.notifications.list().is_empty() {
                    return None;
                }
                a.pending_unclose = Some("GoOut".into());
            } else if let Some((id, _, _)) = automatic_command(&a.event) {
                if !a.finished() || !g.notifications.list().is_empty() {
                    return None;
                }
                a.pending_action.get_or_insert_with(|| id.into());
            }
        }
        if self
            .current
            .as_ref()
            .is_some_and(|a| a.drain.is_some() || a.popups.is_some() || a.rent.is_some())
        {
            return None;
        }
        if self.current.as_ref().is_some_and(|a| {
            (a.overnight_prompt()
                || a.pc_chat
                || a.tutorial_chat()
                || after_message(&a.event)
                || matches!(
                    a.event.as_str(),
                    "Event_Pudding"
                        | "Event_Sea"
                        | "Event_MailInterview"
                        | "Event_Rentan_Comeback"
                        | "Event_Nerarenai_Night"
                        | "Event_Okusan"
                        | "Event_LoveJINE"
                        | "Event_Hairstyle"
                        | "Event_Wishlist_day1"
                        | "Scenario_horror_day1_day"
                        | "Scenario_horror_day4_day"
                        | "Scenario_horror_day4_day_hakkyoed"
                        | "Scenario_horror_day5_day"
                ))
                && !a.finished()
        }) {
            return None;
        }
        let a = self.current.take()?;
        if a.event == "Event_Nerarenai_Night" {
            g.shortcuts_enabled = true;
            g.in_night_bonus = true;
        }
        if let Some(delta) = actionfx::closing_stress(&a.event) {
            if let Some(id) = actionfx::wishlist_post(&a.event) {
                g.add_tweet(&crate::master::tweet(), id);
            }
            g.status.update(crate::status::StatusType::Stress, delta);
        }
        if a.event == "Event_Rentan_Comeback" {
            g.windows.toggle_maximize("Webcam");
            self.notify_time_passing(g, 3);
        }
        if a.event == "Event_MailInterview" {
            g.status.update(crate::status::StatusType::Stress, -1);
        }
        if let Some((_, delta)) = a.pc_before_line {
            g.status.update(crate::status::StatusType::Stress, delta);
        }
        if a.pc_stress != 0 {
            g.status.update(crate::status::StatusType::Stress, a.pc_stress);
        }
        apply_branch_state(&a.pending_state, g, &mut self.queue);
        if let Some(app) = &a.pending_unclose {
            g.windows.new_window(app, a.event == "Event_DateHolic");
            g.windows.uncloseable(app);
        }
        if let Some(id) = &a.pending_action {
            let tweets = crate::master::tweet();
            let tweet = if id == "PlayMakeLove" {
                let count = g.status.get(crate::status::StatusType::MadeLoveCounter);
                if count >= 6 {
                    apply_flag(g, "nowEnding", "EndingType.Ending_Lust");
                    self.queue.push_back("Ending_Lust".into());
                }
                let tweet = if count < 6 {
                    g.love_tweet(&tweets, id, &mut |_| 0)
                } else {
                    None
                };
                g.status.update(crate::status::StatusType::MadeLoveCounter, 1);
                tweet
            } else {
                g.command_tweet(&tweets, id, &mut |_| 0)
            };
            if g.execute_event_command(id) {
                g.shortcuts_enabled = false;
                if let Some(tweet) = tweet {
                    g.add_tweet(&tweets, &tweet);
                }
            }
        }
        if a.event == "Event_Sea" {
            if a.sea_trip {
                effects::option_stats(&self.effects, &a.event, "Event_Sea_JINE002_Option001", &mut g.status);
                g.add_tweet(&crate::master::tweet(), "Event_Sea_Tweet001");
                self.notify_time_passing(g, 2);
                g.windows.new_window("Webcam", false);
            } else {
                g.shortcuts_enabled = true;
            }
        }
        if matches!(
            a.event.as_str(),
            "Scenario_horror_day2_day" | "Scenario_horror_day3_day_AfterSine"
        ) {
            self.queue.extend(g.advance_event_time(2));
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
            if a.event != "Scenario_horror_day5_day" {
                self.last_ending = Some(name.clone());
            }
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

fn defer_branch_state(ops: &[Value], _g: &mut Game, _queue: &mut VecDeque<String>, pending: &mut Vec<Value>) {
    pending.extend(ops.iter().filter(|op| is_branch_state(op)).cloned());
}

fn is_branch_state(op: &Value) -> bool {
    matches!(
        op.get(0).and_then(Value::as_str),
        Some(
            "wishlist" | "statmax" | "clear" | "tdelta" | "timePassing" | "shortcuts" | "water" | "minify" | "commands"
        )
    )
}

fn fx_duration(fx: &[(u32, Fx)]) -> u32 {
    fx.iter()
        .map(|(t, fx)| {
            t + match fx {
                Fx::Shader { dur, .. } => (dur.max(0.0) * 1000.0) as u32,
                _ => 0,
            }
        })
        .max()
        .unwrap_or(0)
}

fn apply_branch_state(ops: &[Value], g: &mut Game, queue: &mut VecDeque<String>) {
    for op in ops {
        if op
            .as_array()
            .and_then(|a| a.last())
            .and_then(Value::as_str)
            .is_some_and(|cond| (cond == "isHorror" || cond.starts_with("stat:")) && !branch_cond_ok(g, cond))
        {
            continue;
        }
        match op.get(0).and_then(Value::as_str) {
            Some("commands") => {
                if let Some(value) = op.get(1).and_then(Value::as_bool) {
                    g.commands_enabled = value;
                }
            }
            Some("minify") => {
                if let Some(app) = op.get(1).and_then(Value::as_str) {
                    g.windows.minify_app(app);
                }
            }
            Some("wishlist") => {
                if let Some(value) = op.get(1).and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok()) {
                    g.flags.wishlist = value;
                }
            }
            Some("statmax") => {
                if let (Some(ty), Some(value)) = (
                    op.get(1)
                        .and_then(Value::as_str)
                        .and_then(crate::status::StatusType::from_name),
                    op.get(2).and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok()),
                ) {
                    g.status.set_max(ty, value);
                }
            }
            Some("clear") => queue.clear(),
            Some("tdelta") => {
                if let Some(n) = op.get(1).and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok()) {
                    g.time_delta(n);
                }
            }
            Some("timePassing") => {
                if let Some(n) = op.get(1).and_then(Value::as_i64).and_then(|n| i32::try_from(n).ok()) {
                    queue.extend(g.advance_event_time(n));
                }
            }
            Some("shortcuts") => {
                if let Some(value) = op.get(1).and_then(Value::as_bool) {
                    g.shortcuts_enabled = value;
                }
            }
            _ => {}
        }
    }
}

fn branch_elapsed(ops: &[Value], stop: Option<&str>) -> u32 {
    let mut t = 0;
    for op in ops {
        let kind = op.get(0).and_then(Value::as_str).unwrap_or("");
        if stop == Some(kind) {
            break;
        }
        match kind {
            "jine" => t += 1250,
            "wait" => t += wait_ms(op.get(1).and_then(Value::as_str).unwrap_or("")),
            "call" if op[1] == "GoOut" => t += actionfx::SEA_TRIP_MS,
            _ => {}
        }
    }
    t
}

fn branch_ops_fx(
    ops: &[Value],
    g: &Game,
    pending_ending: &mut Option<String>,
    pending_achv: &mut Option<String>,
) -> Vec<(u32, Fx)> {
    let (yami, love) = (
        g.status.get(crate::status::StatusType::Yami),
        g.status.get(crate::status::StatusType::Love),
    );
    let mut t = 0u32;
    let mut fx: Vec<(u32, Fx)> = vec![];
    for op in ops {
        let Some(kind) = op.as_array().and_then(|a| a.first()).and_then(Value::as_str) else {
            continue;
        };
        let arg = op
            .as_array()
            .and_then(|a| a.get(1))
            .and_then(Value::as_str)
            .unwrap_or("");
        let cond = op.as_array().and_then(|a| a.get(2)).and_then(Value::as_str);
        let live = cond.is_none_or(|c| branch_cond_ok(g, c));
        match kind {
            _ if is_branch_state(op) => fx.push((t, Fx::BranchState(op.clone()))),
            "drain" if arg == "notifications" => fx.push((t, Fx::Drain(actionfx::DrainKind::Notifications))),
            "drain" if arg == "tweets" => fx.push((t, Fx::Drain(actionfx::DrainKind::Tweets))),
            "shootTweets" => fx.push((t, Fx::ShootTweets)),
            "clean" => fx.push((t, Fx::Clean { all: arg == "CleanAll" })),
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
            "shader" if live => fx.push((
                t,
                Fx::Shader {
                    op: arg.into(),
                    kind: String::new(),
                    weight: 1.0,
                    dur: 0.0,
                    ease: String::new(),
                    cond: None,
                },
            )),
            "shader_set" if live => fx.push((
                t,
                Fx::Shader {
                    op: "set".into(),
                    kind: arg.into(),
                    weight: 1.0,
                    dur: 0.0,
                    ease: String::new(),
                    cond: None,
                },
            )),
            "shader_calm" if live => fx.push((
                t,
                Fx::Shader {
                    op: "calm".into(),
                    kind: String::new(),
                    weight: 0.0,
                    dur: arg.parse().unwrap_or(16.0),
                    ease: "Linear".into(),
                    cond: None,
                },
            )),
            "webcam" if live && arg == "WatchSp" => fx.push((
                t,
                Fx::Anim(crate::webcam::action_clip(
                    crate::webcam::Action::WatchSp,
                    yami,
                    love,
                    g.flags.is_horror,
                )),
            )),
            "webcam" if live && arg == "RandomizeAmeAnimation" => fx.push((t, Fx::RandomizeAme)),

            "call" if live && arg == "GoOut" => {
                fx.extend(
                    actionfx::sea_trip(&g.status, g.flags.is_horror, false)
                        .into_iter()
                        .map(|(at, f)| (t + at, f)),
                );
                t += actionfx::SEA_TRIP_MS;
            }
            "webcam" if live && arg == "GoOut" => {
                fx.push((
                    t,
                    Fx::Anim(crate::webcam::action_clip(
                        crate::webcam::Action::GoOut,
                        yami,
                        love,
                        g.flags.is_horror,
                    )),
                ));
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
    choices
        .iter()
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
    let Some(rest) = cond.strip_prefix("stat:") else {
        return false;
    };
    let Some(pos) = rest.find(|c: char| matches!(c, '=' | '!' | '>' | '<')) else {
        return false;
    };
    let expr = &rest[pos..];
    let oplen = expr.chars().take_while(|c| matches!(c, '=' | '!' | '>' | '<')).count();
    let op = &expr[..oplen];
    let Some(v) = expr[oplen..].trim().parse::<i32>().ok() else {
        return false;
    };
    let Some(ty) = crate::status::StatusType::from_name(rest[..pos].trim()) else {
        return false;
    };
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
    fn love_ending_metadata_is_conditional_and_all_consumers_respect_threshold() {
        let meta = load_meta();
        for name in ["Action_PlayMakeLove", "Action_PlayKimeLove"] {
            let m = &meta[name];
            assert!(!m.next.iter().any(|n| n == "Ending_Lust"));
            assert!(!m.flags.iter().any(|(k, _)| k == "nowEnding"));
            assert_eq!(m.love_ending_next, ["Ending_Lust"]);
            let source = std::fs::read_to_string(format!("decomp/ngov3/{name}.cs")).unwrap();
            assert!(source.contains(
                "switch (SingletonMonoBehaviour<StatusManager>.Instance.GetStatus(StatusType.MadeLoveCounter))"
            ));
            for count in [0, 5, 6, 7] {
                let mut g = Game::new();
                g.status.set(StatusType::MadeLoveCounter, count);
                let mut r = Runner::new();
                r.apply_meta_flags(&mut g, name);
                assert_eq!(g.flags.now_ending, name == "Action_PlayMakeLove" && count >= 6);
                r.enqueue(name);
                r.start_next(&mut g).unwrap();
                r.finish(&mut g).unwrap();
                assert_eq!(r.queued().contains(&"Ending_Lust"), count >= 6);
            }
        }
    }

    #[test]
    fn day_15_dialog_publishes_before_waiting_and_reaches_day_16() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 15);
        let mut r = Runner::new();
        for event in g.next_morning(&mut |_| 99) {
            r.enqueue(&event);
        }
        r.start_next(&mut g).unwrap();
        let tweets = crate::master::tweet();
        while let Some(step) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
            if matches!(step, Step::Say(_)) {
                assert!(r.advance());
                continue;
            }
            r.choose(&mut g, 0).unwrap();
            for (_, fx) in r.take_branch_fx() {
                match fx {
                    Fx::Tweet(id) => g.add_tweet(&tweets, &id),
                    Fx::ShootTweets => {
                        g.shoot_all_tweets();
                    }
                    Fx::Drain(kind) => {
                        r.begin_drain(kind);
                        assert!(r.poll_drain(g.notifications.is_empty(), g.tweet_queue.is_empty()));
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Dialog"));
        assert!(g.tweet_history.iter().any(|id| id == "Event_Dialog_Tweet_Good"));
        r.start_next(&mut g).unwrap();
        assert_eq!(r.finish(&mut g).as_deref(), Some("DayPassing"));
        assert_eq!(g.status.get(StatusType::DayIndex), 16);
    }

    #[test]
    fn dialog_points_select_final_tweet_at_thresholds() {
        for (points, expected) in [
            (0, "Bad"),
            (2, "Bad"),
            (3, "Normal"),
            (6, "Normal"),
            (7, "Good"),
            (8, "Good"),
        ] {
            let mut g = Game::new();
            let mut r = Runner::new();
            r.enqueue("Event_Dialog");
            r.start_next(&mut g).unwrap();
            for n in 0..8 {
                while matches!(
                    r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
                    Some(Step::Say(_))
                ) {
                    assert!(r.advance());
                }
                r.choose(&mut g, if n < points { 0 } else { 2 }).unwrap();
                let fx = r.take_branch_fx();
                if n == 7 {
                    assert!(fx
                        .iter()
                        .any(|(_, f)| *f == Fx::Tweet(format!("Event_Dialog_Tweet_{expected}"))));
                    let tweet_at = fx.iter().find(|(_, f)| matches!(f, Fx::Tweet(_))).unwrap().0;
                    assert!(fx.contains(&(tweet_at + 8800, Fx::Drain(actionfx::DrainKind::Tweets))));
                    assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), tweet_at + 13200);
                } else {
                    assert!(!fx.iter().any(|(_, f)| matches!(f, Fx::Tweet(_))));
                }
            }
        }
    }

    #[test]
    fn short_jine_events_apply_stress_only_after_the_last_message() {
        let mut r = Runner::new();
        for (event, messages, delta) in [
            ("4timesJINE", 4, 2),
            ("Antherline", 3, -1),
            ("Anxiety", 6, 2),
            ("Approval", 2, -1),
            ("Brokenphone", 2, 3),
            ("Choudare", 1, 1),
            ("Chyoroin", 4, -1),
            ("Damon", 3, 1),
            ("Doubt", 2, 1),
            ("Dox", 3, -1),
            ("HelpJINE", 3, -1),
            ("Kasoworry", 1, 1),
            ("Nickname", 6, -1),
            ("OpenGinga", 4, -1),
            ("Singlebed", 2, 1),
            ("Sokubaku", 4, -1),
            ("Suggest", 3, 1),
            ("Suki10", 2, -1),
            ("Urge", 1, -1),
        ] {
            let mut g = Game::new();
            g.status.set(StatusType::Stress, 50);
            let name = format!("Event_{event}");
            r.enqueue(&name);
            r.start_next(&mut g).unwrap();
            let mut count = 0;
            while let Some(Step::Say(line)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
                if !line.id.starts_with("Jine_Label") {
                    count += 1;
                }
                assert_eq!(g.status.get(StatusType::Stress), 50, "{event}");
                assert!(r.finish(&mut g).is_none());
                assert!(r.advance());
            }
            assert_eq!(count, messages, "{event}");
            r.finish(&mut g).unwrap();
            assert_eq!(g.status.get(StatusType::Stress), 50 + delta, "{event}");
        }
    }

    #[test]
    fn wishlist_posts_follow_the_reply_once_on_day_six() {
        for gift in 1..=3 {
            let mut g = Game::new();
            g.status.set(StatusType::DayIndex, 6);
            g.status.set(StatusType::Stress, 40);
            let mut r = Runner::new();
            let event = format!("Event_Wishlist_day2_{gift}");
            r.enqueue(&event);
            r.start_next_pc(&mut g).unwrap();
            assert!(actionfx::event_effects(&event, &g.status, false).is_empty());
            r.advance();
            assert!(r.finish(&mut g).is_none());
            assert!(g.tweet_queue.is_empty());
            assert_eq!(g.status.get(StatusType::Stress), 40);
            r.advance();
            r.finish(&mut g).unwrap();
            assert!(r.finish(&mut g).is_none());
            assert_eq!(g.status.get(StatusType::Stress), 39);
            let posts = g.shoot_all_tweets();
            if gift == 3 {
                assert!(posts.is_empty());
            } else {
                let id = format!("Event_Wishlist_Tweet00{gift}");
                assert!(!posts.is_empty());
                assert!(posts.iter().all(|(name, _, day)| name == &id && *day == 6));
                assert_eq!(
                    posts.len(),
                    crate::tweetfetch::valid_variants(&crate::master::tweet(), &id).len()
                );
            }
        }
    }

    #[test]
    fn rentan_comeback_restores_webcam_and_offers_next_day_after_nine_lines() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 12);
        g.status.set(StatusType::DayPart, 0);
        g.flags.now_ending = true;
        let mut r = Runner::new();
        r.enqueue("Event_Rentan_Comeback");
        r.enqueue("Event_Sea");
        r.start_next_pc(&mut g).unwrap();
        assert!(!g.flags.now_ending && !g.shortcuts_enabled);
        let id = g.windows.get("Webcam").unwrap().id;
        assert!(g.windows.is_maximized(id));
        for n in 1..=9 {
            assert!(!g.awaiting_notification());
            assert!(r.finish(&mut g).is_none());
            let Some(Step::Say(line)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() else {
                panic!()
            };
            assert_eq!(line.id, format!("Event_Rentan_Comeback{n:03}"));
            r.advance();
        }
        assert_eq!(r.queued(), ["Event_Sea"]);
        r.finish(&mut g).unwrap();
        assert!(r.queued().is_empty());
        assert!(!g.windows.is_maximized(id));
        let mut notes = std::mem::take(&mut g.notifications);
        assert_eq!(notes.list().len(), 1);
        let click = notes.click(notes.list()[0].id, &mut g).unwrap();
        g.notifications = notes;
        assert_eq!(click.events, ["TimePassing3"]);
        for event in g.run_time_passing_event(3) {
            r.enqueue(&event);
        }
        assert_eq!(r.start_next_pc(&mut g).unwrap().event, "DayPassing");
        r.finish(&mut g).unwrap();
        assert_eq!(g.status.get(StatusType::DayIndex), 13);
        assert!(g.shortcuts_enabled);
    }

    #[test]
    fn interview_stress_drops_once_after_the_shared_final_reply() {
        for choice in 0..3 {
            let mut g = Game::new();
            g.status.set(StatusType::Stress, 50);
            let mut r = Runner::new();
            r.enqueue("Event_MailInterview");
            r.start_next_pc(&mut g).unwrap();
            let mut prompts = 0;
            let mut last = String::new();
            for _ in 0..16 {
                match r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
                    Some(Step::Say(line)) => {
                        last = line.id.clone();
                        r.advance();
                    }
                    Some(Step::Choice(opts)) => {
                        assert_eq!(opts.len(), 3);
                        r.choose(&mut g, choice).unwrap();
                        prompts += 1;
                    }
                    None => break,
                }
                assert_eq!(g.status.get(StatusType::Stress), 50);
            }
            assert_eq!(prompts, 4);
            assert_eq!(last, "Event_MailInterbiew_JINE005");
            r.finish(&mut g).unwrap();
            assert!(r.finish(&mut g).is_none());
            assert_eq!(g.status.get(StatusType::Stress), 49);
        }
    }

    #[test]
    fn okiru_advances_once_before_dialogue_in_both_runners() {
        use StatusType::{DayPart, Stress, Yami};
        for pc in [false, true] {
            for (event, part, choice, stress, yami) in [
                ("Event_Okiru_Afternoon", 1, 0, 34, 38),
                ("Event_Okiru_Afternoon", 1, 1, 34, 38),
                ("Event_Okiru_Night", 2, 0, 32, 37),
            ] {
                let mut g = Game::new();
                g.status.set(DayPart, 0);
                g.status.set(Stress, 40);
                g.status.set(Yami, 40);
                let mut r = Runner::new();
                r.enqueue(event);
                r.start_next_mode(&mut g, pc).unwrap();
                assert_eq!(g.status.get(DayPart), part);
                assert_eq!(g.status.day_part_remaining_ms, 1800);
                assert!(!actionfx::event_effects(event, &g.status, false)
                    .iter()
                    .any(|(_, fx)| matches!(fx, Fx::Time(_))));
                let mut prompts = 0;
                for _ in 0..10 {
                    match r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
                        Some(Step::Say(_)) => {
                            r.advance();
                        }
                        Some(Step::Choice(_)) => {
                            r.choose(&mut g, choice).unwrap();
                            prompts += 1;
                        }
                        None => break,
                    }
                }
                assert_eq!(prompts, 1);
                assert!(r.current.as_ref().unwrap().finished());
                r.finish(&mut g).unwrap();
                assert_eq!(
                    (g.status.get(DayPart), g.status.get(Stress), g.status.get(Yami)),
                    (part, stress, yami)
                );
            }
        }
    }

    #[test]
    fn dateholic_locks_goout_only_after_messages_and_notifications() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_DateHolic");
        r.start_next_pc(&mut g).unwrap();
        assert!(actionfx::event_effects("Event_DateHolic", &g.status, false).is_empty());
        assert!(!g.shortcuts_enabled);
        assert!(r.finish(&mut g).is_none());
        for _ in 0..3 {
            r.advance();
        }
        g.notifications
            .add_day_passing_lang(crate::master::system_text_cached(), crate::stream::Lang::En);
        assert!(r.finish(&mut g).is_none());
        assert!(!g.windows.is_app_open("GoOut"));
        g.notifications.clean();
        r.finish(&mut g).unwrap();
        assert!(!g.windows.get("GoOut").unwrap().closeable);
    }

    #[test]
    fn automatic_events_wait_for_notifications_and_execute_once() {
        for (event, cmd, count) in [
            ("Event_Limit", "SleepToTomorrow3", 4),
            ("Event_Gameholic", "EntameGame", 1),
            ("Event_Wishlist_day2_4", "PlayMakeLove", 1),
        ] {
            let mut g = Game::new();
            g.status.set(StatusType::DayIndex, 12);
            let mut r = Runner::new();
            r.enqueue(event);
            r.start_next_pc(&mut g).unwrap();
            assert!(!g.shortcuts_enabled);
            assert!(r.finish(&mut g).is_none());
            let mut lines = 0;
            while !r.current.as_ref().unwrap().finished() {
                r.advance();
                lines += 1;
                assert!(lines <= count + 1, "{event}");
            }
            assert_eq!(lines, count + 1, "{event}");
            g.notifications
                .add_day_passing_lang(crate::master::system_text_cached(), crate::stream::Lang::En);
            assert!(r.schedule_automatic_command(&g).is_none());
            assert!(r.finish(&mut g).is_none());
            g.notifications.clean();
            assert!(r.schedule_automatic_command(&g).unwrap() >= wait_ms("Constants.MIDDLE"));
            assert!(r.schedule_automatic_command(&g).is_none());
            assert!(!r.take_branch_fx().is_empty());
            assert_eq!(r.finish(&mut g).as_deref(), Some(event));
            assert!(r.finish(&mut g).is_none());
            assert_eq!(g.day_action_history, [cmd]);
            assert!(g.awaiting_notification());
            assert_eq!(g.midokumushi, 0);
            if event == "Event_Limit" {
                let mut notes = std::mem::take(&mut g.notifications);
                let click = notes.click(notes.list()[0].id, &mut g).unwrap();
                g.notifications = notes;
                assert_eq!(click.events, ["TimePassing3"]);
                for event in g.run_time_passing_event(3) {
                    r.enqueue(&event);
                }
                assert_eq!(r.start_next_pc(&mut g).unwrap().event, "DayPassing");
                r.finish(&mut g).unwrap();
                assert_eq!(g.status.get(StatusType::DayIndex), 13);
            }
        }
    }

    #[test]
    fn okusan_waits_for_both_replies_before_opening_go_out() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Okusan");
        r.start_next(&mut g).unwrap();
        assert!(r.finish(&mut g).is_none());
        while matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Say(_))
        ) {
            r.advance();
        }
        assert_eq!(r.choose(&mut g, 0).unwrap().id, "Event_Okusan002_Option1");
        for id in ["Event_Okusan004", "Event_Okusan005"] {
            assert!(matches!(
                r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
                Some(Step::Say(line)) if line.id == id
            ));
            assert!(r.finish(&mut g).is_none());
            assert!(!g.windows.is_app_open("GoOut"));
            r.advance();
        }
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_Okusan"));
        assert!(!g.windows.get("GoOut").unwrap().closeable);
        assert!(!g.shortcuts_enabled);
    }

    #[test]
    fn lovejine_event_command_uses_explicit_command_and_counter_threshold() {
        for count in [0, 5, 6] {
            let mut g = Game::new();
            g.status.set(StatusType::MadeLoveCounter, count);
            g.status.is_today_gangimari = true;
            let mut r = Runner::new();
            r.enqueue("Event_LoveJINE");
            r.start_next(&mut g).unwrap();
            assert!(!g.shortcuts_enabled);
            while matches!(
                r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
                Some(Step::Say(_))
            ) {
                r.advance();
            }
            r.choose(&mut g, 0).unwrap();
            let a = r.current.as_ref().unwrap();
            assert!(
                a.branch_duration_ms() >= 4550 + actionfx::duration_ms("PlayMakeLove", &g.status, g.flags.is_horror)
            );
            assert!(a
                .branch_fx
                .iter()
                .any(|(_, fx)| matches!(fx, Fx::Shader { kind, .. } if kind == "Otona")));
            assert!(!g.moved);
            assert!(matches!(
                a.dialogue.as_ref().unwrap().current(),
                Some(Step::Say(line)) if line.id == "Event_LoveJINE_JINE002"
            ));
            assert!(r.finish(&mut g).is_none());
            assert_eq!(g.status.get(StatusType::MadeLoveCounter), count);
            r.advance();
            r.finish(&mut g).unwrap();
            assert_eq!(g.executing_action.as_deref(), Some("PlayMakeLove"));
            assert_eq!(g.status.get(StatusType::MadeLoveCounter), count + 1);
            assert_eq!(r.queued().contains(&"Ending_Lust"), count >= 6);
            assert_eq!(g.midokumushi, 0);
        }
    }

    #[test]
    fn okusan_and_lovejine_branches_extract_event_commands() {
        let b = load_branches();
        assert!(b["Event_Okusan"]["Event_Okusan002_Option2"]
            .contains(&serde_json::json!(["action", "PlayIchatukuIchatuku"])));
        assert!(b["Event_Okusan"]["Event_Okusan002_Option3"].contains(&serde_json::json!(["action", "PlayMakeLove"])));
        assert!(b["Event_Okusan"]["Event_Okusan002_Option1"].contains(&serde_json::json!(["unclose", "GoOut"])));
        assert!(
            b["Event_LoveJINE"]["Event_LoveJINE_JINE001_Option002"].contains(&serde_json::json!(["shortcuts", true]))
        );
    }

    #[test]
    fn branch_event_time_and_cosmetic_effects_follow_source() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.moved = true;
        let mut queue = VecDeque::new();
        apply_branch_state(&[serde_json::json!(["tdelta", 2])], &mut g, &mut queue);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        apply_branch_state(&[serde_json::json!(["timePassing", 1])], &mut g, &mut queue);
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        let b = load_branches();
        let mut ending = None;
        let mut achv = None;
        let hair = branch_ops_fx(
            &b["Event_Hairstyle"]["Event_Hairstyle_JINE001_Option002"],
            &g,
            &mut ending,
            &mut achv,
        );
        assert!(hair
            .iter()
            .any(|(t, fx)| *t == 0 && matches!(fx, Fx::Shader { op, dur, .. } if op == "anmaku" && *dur == 0.0)));
        assert!(hair
            .iter()
            .any(|(t, fx)| *t == 5600 && matches!(fx, Fx::Shader { op, .. } if op == "reset")));
        let nails = branch_ops_fx(
            &b["Event_Manicure"]["Event_Manicure_JINE001_Option1"],
            &g,
            &mut ending,
            &mut achv,
        );
        assert!(nails.iter().any(|(t, fx)| *t == 2200 && matches!(fx, Fx::Anim(_))));
        assert!(nails.iter().any(|(t, fx)| *t == 4400 && matches!(fx, Fx::RandomizeAme)));
    }

    #[test]
    fn branch_state_defers_time_passing_and_preserves_following_state_order() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        let mut queue = VecDeque::from(["before".to_string()]);
        let mut pending = vec![];
        defer_branch_state(
            &[
                serde_json::json!(["wishlist", 3]),
                serde_json::json!(["statmax", "Stress", 150]),
                serde_json::json!(["wait", "4400"]),
                serde_json::json!(["timePassing", 1]),
                serde_json::json!(["wishlist", 4]),
                serde_json::json!(["clear"]),
            ],
            &mut g,
            &mut queue,
            &mut pending,
        );
        assert_eq!(g.flags.wishlist, 0);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert_eq!(queue.front().map(String::as_str), Some("before"));
        apply_branch_state(&pending, &mut g, &mut queue);
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        assert_eq!(g.flags.wishlist, 4);
        assert!(queue.is_empty());
    }

    #[test]
    fn mutable_branch_ops_and_randomize_are_scheduled_in_source_order() {
        let g = Game::new();
        let ops = vec![
            serde_json::json!(["wait", "4400"]),
            serde_json::json!(["wishlist", 3]),
            serde_json::json!(["statmax", "Stress", 150]),
            serde_json::json!(["webcam", "RandomizeAmeAnimation"]),
            serde_json::json!(["jine", "test"]),
            serde_json::json!(["timePassing", 1]),
        ];
        let fx = branch_ops_fx(&ops, &g, &mut None, &mut None);
        assert_eq!(
            fx,
            vec![
                (4400, Fx::BranchState(ops[1].clone())),
                (4400, Fx::BranchState(ops[2].clone())),
                (4400, Fx::RandomizeAme),
                (5650, Fx::BranchState(ops[5].clone())),
            ]
        );
        let b = load_branches();
        let wishlist = branch_ops_fx(
            &b["Event_Wishlist_day1"]["Event_Wishlist_JINE002_Option001"],
            &g,
            &mut None,
            &mut None,
        );
        assert!(wishlist.contains(&(2350, Fx::BranchState(serde_json::json!(["wishlist", 1])))));
        let source = std::fs::read_to_string("decomp/ngov3/Event_Wishlist_day1.cs").unwrap();
        assert!(source.contains("wishlist = 1"));
    }

    #[test]
    fn notification_drain_precedes_callback_delay_and_action_in_source() {
        let b = load_branches();
        for (event, choice, at) in [
            ("Event_LoveJINE", "Event_LoveJINE_JINE001_Option001", 2350),
            ("Event_Okusan", "Event_Okusan002_Option1", 3600),
            ("Event_Okusan", "Event_Okusan002_Option2", 3600),
            ("Event_Okusan", "Event_Okusan002_Option3", 3600),
        ] {
            let source = std::fs::read_to_string(format!("decomp/ngov3/{event}.cs")).unwrap();
            assert!(source.contains("_notiferParent.childCount"));
            assert!(source.contains("where v == 0"));
            let ops = &b[event][choice];
            let gate = ops
                .iter()
                .position(|op| op == &serde_json::json!(["drain", "notifications"]))
                .unwrap();
            assert_eq!(ops[gate + 1], serde_json::json!(["wait", "Constants.MIDDLE"]));
            let fx = branch_ops_fx(ops, &Game::new(), &mut None, &mut None);
            assert!(fx.contains(&(at, Fx::Drain(actionfx::DrainKind::Notifications))));
        }
    }

    #[test]
    fn horror_day29_dialogue_to_locked_cast() {
        use crate::status::StatusType;
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 29);
        g.status.set(StatusType::DayPart, 0);
        g.windows.new_window("Webcam", false);
        let mut r = Runner::new();
        r.enqueue("Scenario_horror_day5_day");
        r.start_next(&mut g).unwrap();
        let mut replies = 0;
        while let Some(crate::dialogue::Step::Say(l)) = r
            .current
            .as_ref()
            .unwrap()
            .dialogue
            .as_ref()
            .unwrap()
            .current()
            .cloned()
        {
            assert!(r.finish(&mut g).is_none(), "premature finish at {}", l.id);
            assert!(r.queued().is_empty());
            if l.id.ends_with("_pi") {
                replies += 1;
            }
            if l.id == "Ending_KowaiInternet_Day5_LINE026" {
                assert!(r.horror_finale(&mut g));
                assert!(!r.horror_finale(&mut g));
            } else if l.id != "Ending_KowaiInternet_Day5_LINE023_pi" {
                r.fire_line_branch(&mut g, &l.id);
            }
            r.advance();
        }
        assert_eq!(replies, 5);
        assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), 4400);
        for (ms, fx) in r.take_branch_fx() {
            if let Fx::BranchState(op) = fx {
                assert_eq!(ms, if op[0] == "timePassing" { 2200 } else { 4400 });
                r.apply_scheduled_state(&mut g, &op);
            }
        }
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        assert!(!g.flags.now_ending);
        r.finish(&mut g).unwrap();
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("KowaiInternet"));
        assert!(r.take_last_ending().is_none());
        assert_eq!(r.queued(), ["Action_HaishinDark"]);
        r.start_next(&mut g).unwrap();
        let w = g.windows.get("LiveDark").unwrap();
        assert!(!w.closeable && !w.movable && g.moved && !g.commands_enabled && !g.shortcuts_enabled);
        assert!(!g.windows.is_app_open("Webcam") && !g.windows.is_app_open("EndingDialog"));
    }

    #[test]
    fn horror_final_callbacks_emit_timed_state_and_tweet_drain() {
        let b = load_branches();
        let g = Game::new();
        let day4 = &b["Scenario_horror_day4_day_hakkyoed"]["Ending_KowaiInternet_Day4_LINE020_pi"];
        let fx = branch_ops_fx(day4, &g, &mut None, &mut None);
        assert_eq!(fx.iter().filter(|(_, f)| matches!(f, Fx::ShootTweets)).count(), 5);
        assert!(fx.contains(&(29850, Fx::Drain(actionfx::DrainKind::Tweets))));
        for op in [
            serde_json::json!(["timePassing", 2]),
            serde_json::json!(["minify", "Jine"]),
            serde_json::json!(["minify", "Poketter"]),
            serde_json::json!(["commands", false]),
        ] {
            assert!(is_branch_state(&op));
            assert!(fx.contains(&(32050, Fx::BranchState(op))));
        }
        assert!(fx.contains(&(32050, Fx::Clean { all: false })));
        assert!(fx.contains(&(32050, Fx::Close("Webcam".into()))));
        assert!(fx.contains(&(32050, Fx::Window("Bank".into()))));
        assert!(fx.contains(&(48050, Fx::Close("Bank".into()))));
        assert!(fx.contains(&(48050, Fx::Window("Broadcast".into()))));
        assert!(fx.contains(&(48050, Fx::Bgm("BGM_horrornoise_B".into()))));
        assert!(fx
            .iter()
            .any(|(t, f)| *t == 32050 && matches!(f, Fx::Shader { kind, .. } if kind == "Psyche")));
        let psyche = fx
            .iter()
            .position(|(_, f)| matches!(f, Fx::Shader { kind, .. } if kind == "Psyche"))
            .unwrap();
        assert!(matches!(
            &fx[psyche + 1],
            (32050, Fx::Shader { op, dur, ease, .. }) if op == "calm" && *dur == 16.0 && ease == "Linear"
        ));
        let gate = fx
            .iter()
            .position(|(_, f)| matches!(f, Fx::Drain(actionfx::DrainKind::Tweets)))
            .unwrap();
        assert!(gate < psyche);
        assert_eq!(fx[psyche].0 - fx[gate].0, 2200);
        let source4 = std::fs::read_to_string("decomp/ngov3/Scenario_horror_day4_day_hakkyoed.cs").unwrap();
        let tail = source4.split("SetShader(EffectType.Psyche)").nth(1).unwrap();
        assert!(tail.find("SetShaderWeight(1f)").unwrap() < tail.find("ResetShaderCalmly()").unwrap());
        let manager = std::fs::read_to_string("decomp/ngov3/PostEffectManager.cs").unwrap();
        assert!(manager.contains("}, 0f, 16f).SetEase(Ease.Linear)"));
        let day5 = &b["Scenario_horror_day5_day"]["Ending_KowaiInternet_Day5_LINE023_pi"];
        let fx = branch_ops_fx(day5, &g, &mut None, &mut None);
        assert!(fx.contains(&(9250, Fx::BranchState(serde_json::json!(["timePassing", 2])))));
        assert!(fx.contains(&(11450, Fx::BranchState(serde_json::json!(["water", false])))));
        assert!(fx
            .iter()
            .any(|(t, f)| *t == 11450 && matches!(f, Fx::Shader { op, .. } if op == "reset")));
        let source = std::fs::read_to_string("decomp/ngov3/Scenario_horror_day5_day.cs").unwrap();
        assert!(source.contains("}, 1f, 2.2f).SetEase"));
        assert!(source.contains("Find(\"water\").gameObject.SetActive(value: false)"));
    }

    #[test]
    fn drain_waits_for_matching_ui_queue_and_blocks_finish() {
        let mut r = Runner::new();
        let mut g = Game::new();
        r.enqueue("Event_LoveJINE");
        r.start_next(&mut g).unwrap();
        r.begin_drain(actionfx::DrainKind::Notifications);
        assert!(!r.poll_drain(false, true));
        assert!(r.finish(&mut g).is_none());
        assert!(r.poll_drain(true, false));
        r.begin_drain(actionfx::DrainKind::Tweets);
        assert!(!r.poll_drain(true, false));
        assert!(r.poll_drain(false, true));
        assert!(r.poll_drain(false, false));
    }

    #[test]
    fn scheduled_state_is_acknowledged_and_not_repeated_at_finish() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_LoveJINE");
        r.start_next(&mut g);
        let op = serde_json::json!(["tdelta", 1]);
        r.current.as_mut().unwrap().pending_state.push(op.clone());
        r.apply_scheduled_state(&mut g, &op);
        assert!(r.current.as_ref().unwrap().pending_state.is_empty());
        let part = g.status.get(StatusType::DayPart);
        r.apply_scheduled_state(&mut g, &op);
        while matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Say(_))
        ) {
            r.advance();
        }
        r.choose(&mut g, 1).unwrap();
        r.advance();
        r.finish(&mut g).unwrap();
        assert_eq!(g.status.get(StatusType::DayPart), part);
    }

    #[test]
    fn branch_state_conditions_use_execution_state_for_dispatch_and_fallback() {
        let mut g = Game::new();
        let mut queue = VecDeque::new();
        let op = serde_json::json!(["wishlist", 3, "stat:Love>=80"]);
        g.status.set(StatusType::Love, 79);
        apply_branch_state(std::slice::from_ref(&op), &mut g, &mut queue);
        assert_eq!(g.flags.wishlist, 0);
        g.status.set(StatusType::Love, 80);
        apply_branch_state(std::slice::from_ref(&op), &mut g, &mut queue);
        assert_eq!(g.flags.wishlist, 3);
        apply_branch_state(&[serde_json::json!(["wishlist", 4, "isHorror"])], &mut g, &mut queue);
        assert_eq!(g.flags.wishlist, 3);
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
    fn teki_talk_sends_one_literal_ame_message() {
        let source = std::fs::read_to_string("decomp/ngov3/Event_tekiTalk.cs").unwrap();
        let expected = source
            .split_once("AddJineHistoryFromString(\"")
            .unwrap()
            .1
            .split_once("\")")
            .unwrap()
            .0;
        assert!(!expected.is_empty());
        let mut g = Game::new();
        let mut r = Runner::new();
        for en in [true, false] {
            r.en = en;
            r.enqueue("Event_tekiTalk");
            let active = r.start_next(&mut g).unwrap();
            let dialogue = active.dialogue.as_ref().unwrap();
            let Some(Step::Say(line)) = dialogue.current() else {
                panic!("expected a JINE message")
            };
            assert_eq!(line.id, "Event_tekiTalk");
            assert_eq!(line.speaker, "ame");
            assert_eq!(line.text, expected);
            assert!(r.lines.find("Event_tekiTalk").is_none());
            assert!(r.advance());
            assert_eq!(r.finish(&mut g).as_deref(), Some("Event_tekiTalk"));
            assert!(r.queued().is_empty());
        }
    }

    #[test]
    fn busy_runner_preserves_choice_and_queue_until_explicit_cancellation() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Sea");
        r.start_next(&mut g).unwrap();
        while matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Say(_))
        ) {
            assert!(r.advance());
        }
        r.enqueue("Event_Pudding");
        r.enqueue("Event_MailInterview");
        assert!(r.start_next_pc(&mut g).is_none());
        assert!(r.start_next(&mut g).is_none());
        assert_eq!(r.queued(), ["Event_Pudding", "Event_MailInterview"]);
        assert_eq!(g.events_history, ["Event_Sea"]);
        assert!(matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Choice(_))
        ));
        r.clear();
        assert!(r.choose(&mut g, 0).is_none());
        assert!(r.start_next(&mut g).is_none());
        r.enqueue("Event_Pudding");
        assert_eq!(r.start_next_pc(&mut g).unwrap().event, "Event_Pudding");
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
        while !matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Choice(_))
        ) {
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
        assert!(g
            .notifications
            .list()
            .iter()
            .any(|n| matches!(n.kind, crate::notifications::Kind::TimePassing(2))));
        assert!(g.tweet_queue.iter().any(|(id, _, _)| id == "Event_Sea_Tweet001"));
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
        assert_eq!(
            r.queued(),
            vec!["SetJineSeparator", "ChipGet_Angel_1", "ChipGet_Show", "BlurWatchingSp"]
        );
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
        assert!(r.queued().is_empty());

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
    fn love_action_metadata_only_reaches_lust_after_six_previous_actions() {
        for action in ["Action_PlayMakeLove", "Action_PlayKimeLove"] {
            for count in [0, 5, 6] {
                let mut g = Game::new();
                g.status.set(StatusType::MadeLoveCounter, count);
                let mut r = Runner::new();
                r.enqueue(action);
                r.start_next(&mut g).unwrap();
                assert_eq!(
                    g.flags.now_ending_name.as_deref() == Some("Lust"),
                    action == "Action_PlayMakeLove" && count >= 6,
                    "{action}: {count}"
                );
                r.finish(&mut g).unwrap();
                assert_eq!(r.queued().contains(&"Ending_Lust"), count >= 6, "{action}: {count}");
                let mut g = Game::new();
                g.status.set(StatusType::MadeLoveCounter, count);
                r.apply_meta_flags(&mut g, action);
                assert_eq!(
                    g.flags.now_ending_name.as_deref() == Some("Lust"),
                    action == "Action_PlayMakeLove" && count >= 6
                );
            }
        }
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
    fn check_bgm_uses_current_followers_when_stressed_dialog_starts() {
        let mut g = Game::new();
        let mut r = Runner::new();
        g.status.set(StatusType::DayIndex, 10);
        g.status.set(StatusType::Stress, 80);
        g.status.set(StatusType::Follower, 4999);
        let event = g.afternoon_dialog(&mut |_| 0).unwrap();
        assert_eq!(event, "Event_CheckBGM");
        r.enqueue(&event);
        g.status.set(StatusType::Follower, 5000);
        let a = r.start_next_pc(&mut g).unwrap();
        assert_eq!(a.bgm, ["BGM_mainloop_normal"]);
        assert!(a.finished());
        assert_eq!(r.finish(&mut g).as_deref(), Some("Event_CheckBGM"));
        assert!(r.queued().is_empty());
    }

    #[test]
    fn check_bgm_respects_day_overrides_and_horror_cutoff() {
        let mut g = Game::new();
        let mut r = Runner::new();
        g.status.set(StatusType::Follower, 10_000);
        for (day, horror, expected) in [
            (1, false, None),
            (10, false, Some("BGM_mainloop_yami")),
            (11, false, Some("BGM_mainloop_middle")),
            (20, false, Some("BGM_mainloop_shuban")),
            (27, true, Some("BGM_mainloop_shuban")),
            (28, true, None),
            (28, false, Some("BGM_mainloop_shuban")),
        ] {
            g.status.set(StatusType::DayIndex, day);
            g.flags.is_horror = horror;
            r.enqueue("Event_CheckBGM");
            let a = r.start_next(&mut g).unwrap();
            assert_eq!(a.bgm, expected.as_slice(), "day {day}, horror {horror}");
            assert!(a.finished());
            r.finish(&mut g).unwrap();
        }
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
        r.finish(&mut g).unwrap();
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
        assert!(has(
            &j["Event_Jisatumisui002_Option001"],
            "jine",
            "Event_Jisatumisui003"
        ));

        assert!(has(&b["Event_Okusan"]["Event_Okusan002_Option1"], "window", "GoOut"));
        assert!(b["Event_Sea"]["Event_Sea_JINE002_Option001"].iter().any(|o| {
            let a = o.as_array().unwrap();
            a.first().and_then(serde_json::Value::as_str) == Some("tdelta")
                && a.get(1).and_then(serde_json::Value::as_i64) == Some(2)
        }));

        assert!(has(
            &b["Event_Hairstyle"]["Event_Hairstyle_JINE001_Option004"],
            "anim_base",
            "stream_ame_hair_drill"
        ));
    }

    #[test]
    fn next_date_choices_apply_four_stress_and_two_love_once() {
        use crate::status::StatusType::{Love, Stress};
        for choice in 0..3 {
            let mut runner = Runner::new();
            let mut g = Game::new();
            g.status.set(Stress, 40);
            g.status.set(Love, 40);
            runner.enqueue("Event_NextDate");
            runner.start_next(&mut g);
            let mut prompts = 0;
            let mut lines = vec![];
            while let Some(step) = runner.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
                match step {
                    Step::Say(l) => {
                        lines.push(l.id.clone());
                        runner.advance();
                    }
                    Step::Choice(opts) => {
                        assert_eq!(opts.len(), 3);
                        runner.choose(&mut g, choice).unwrap();
                        prompts += 1;
                    }
                }
                assert!(lines.len() + prompts < 24);
            }
            assert_eq!(prompts, 4);
            assert_eq!(lines.last().unwrap(), "Event_NextDate014");
            assert_eq!(runner.finish(&mut g).as_deref(), Some("Event_NextDate"));
            assert_eq!((g.status.get(Stress), g.status.get(Love)), (36, 42));
        }
    }

    #[test]
    fn yutabon_final_choice_restores_stamps_and_ends_after_delay() {
        let branches = load_branches();
        let ops = &branches["Event_Yutabon"]["Event_Yutabon004_Option001"];
        assert_eq!(
            ops,
            &vec![
                serde_json::json!(["wait", "1500"]),
                serde_json::json!(["stamp"]),
                serde_json::json!(["end"])
            ]
        );
        let mut runner = Runner::new();
        let mut game = Game::new();
        runner.enqueue("Event_Yutabon");
        runner.start_next(&mut game);
        for _ in 0..4 {
            while runner
                .current
                .as_ref()
                .unwrap()
                .dialogue
                .as_ref()
                .unwrap()
                .current()
                .is_some_and(|s| matches!(s, crate::dialogue::Step::Say(_)))
            {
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
        while !matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Choice(_))
        ) {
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
        assert_eq!(
            after,
            ["Event_Jisatumisui006", "Event_Jisatumisui007", "Event_Jisatumisui008"]
        );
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
    fn mv_recording_restores_controls_after_notification() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 27);
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Follower, 500_000);
        let mut r = Runner::new();
        r.enqueue("Event_MV_shuroku");
        r.start_next(&mut g);
        assert!(!g.commands_enabled && !g.shortcuts_enabled);
        while matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Say(_))
        ) {
            assert!(r.advance());
        }
        assert_eq!(r.choose(&mut g, 0).unwrap().id, "Event_Song_LINE004_pi");
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        let scheduled = r.take_branch_fx();
        let arrival = scheduled
            .iter()
            .position(|(_, f)| matches!(f, Fx::SeaReturn { .. }))
            .unwrap();
        assert!(scheduled[arrival + 1..].contains(&(scheduled[arrival].0, Fx::NotifyTime(2))));
        for (_, fx) in scheduled {
            match fx {
                Fx::BranchState(op) => r.apply_scheduled_state(&mut g, &op),
                Fx::NotifyTime(n) => g
                    .notifications
                    .add_time_passing(n, 0, crate::master::system_text_cached(), true),
                _ => {}
            }
        }
        while !r.current.as_ref().unwrap().finished() {
            assert!(r.advance());
        }
        r.finish(&mut g);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(!g.commands_enabled);
        let mut notes = std::mem::take(&mut g.notifications);
        let id = notes
            .list()
            .iter()
            .find(|n| matches!(n.kind, crate::notifications::Kind::TimePassing(2)))
            .unwrap()
            .id;
        let click = notes.click(id, &mut g).unwrap();
        g.notifications = notes;
        assert_eq!(click.events, ["TimePassing2"]);
        r.enqueue(&click.events[0]);
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        assert!(g.commands_enabled && g.shortcuts_enabled && g.neta_choose_enabled());
    }

    #[test]
    fn pudding_only_plays_the_selected_reply_before_stress() {
        for index in 0..3 {
            let mut g = Game::new();
            let mut r = Runner::new();
            r.enqueue("Event_Pudding");
            r.start_next_pc(&mut g).unwrap();
            while !r.current.as_ref().unwrap().finished() && r.advance() {}
            let before = g.status.get(StatusType::Stress);
            r.choose(&mut g, index).unwrap();
            assert!(r.finish(&mut g).is_none());
            let a = r.current.as_ref().unwrap();
            assert_eq!(a.branch_duration_ms(), 1100);
            assert!(matches!(
                a.dialogue.as_ref().unwrap().current(),
                Some(Step::Say(l)) if l.id == format!("Event_Pudding_JINE_Respond_{index:03}")
            ));
            assert_eq!(g.status.get(StatusType::Stress), before);
            assert!(r.advance());
            r.finish(&mut g).unwrap();
            assert_eq!(g.status.get(StatusType::Stress), before + index as i32);
        }
    }

    #[test]
    fn overnight_prompt_requires_choice_before_final_message() {
        for event in [
            "Scenario_topstreamer_trakenjoikeike",
            "Scenario_topstreamer_trakenjoikeikeatonobi",
        ] {
            let mut g = Game::new();
            let mut r = Runner::new();
            r.enqueue(event);
            r.start_next_pc(&mut g).unwrap();
            while !r.current.as_ref().unwrap().finished() && r.advance() {}
            assert!(r.finish(&mut g).is_none());
            assert_eq!(
                r.choose(&mut g, 0).unwrap().id,
                "Scenario_topstreamer_trakenjoikeike_LINE004_pi"
            );
            assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), 1100);
            assert!(r.finish(&mut g).is_none());
            assert!(r.advance());
            assert_eq!(r.finish(&mut g).as_deref(), Some(event));
        }
    }

    #[test]
    fn line_branch_applies_fx_once() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Scenario_jikka");
        r.start_next(&mut g);
        for _ in 0..4 {
            assert!(r.advance());
        }
        assert!(!r.advance());
        assert!(r.finish(&mut g).is_none());
        assert!(!r.fire_line_branch(&mut g, "Scenario_jikka_LINE004_pi"));
        assert_eq!(r.choose(&mut g, 0).unwrap().id, "Scenario_jikka_LINE004_pi");
        assert!(r.choose(&mut g, 0).is_none());
        assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), 4700);
        let fx = r.take_branch_fx();
        assert_eq!(fx[0], (2200, Fx::Anim("positive".into())));
        assert!(
            !r.fire_line_branch(&mut g, "Event_Sea_JINE001"),
            "строки нет среди ветвей"
        );
        assert!(
            !r.fire_line_branch(&mut g, "Event_Sea_JINE002_Option001"),
            "опции выбора — через choose()"
        );
        assert_eq!(g.status.get_max(StatusType::Love), 100);
        assert_eq!(r.advance_with_reply(&mut g), 2200);
        assert_eq!(g.status.get_max(StatusType::Love), 120);
        assert_eq!(r.advance_with_reply(&mut g), 0);
        r.finish(&mut g).unwrap();
        assert_eq!(g.status.get_max(StatusType::Love), 120);
    }

    #[test]
    fn branch_set_base_anim_becomes_anim_base() {
        let g = Game::new();
        let ops: Vec<serde_json::Value> =
            serde_json::from_str(r#"[["anim_base","stream_ame_hair_side"],["anim","positive"]]"#).unwrap();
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
        while !matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Choice(_))
        ) {
            assert!(r.advance());
            guard += 1;
            assert!(guard < 50);
        }
        r.choose(&mut g, 0);

        assert!(
            matches!(
                r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
                Some(Step::Say(l)) if l.id == "Event_Sea_JINE003"
            ),
            "{:?}",
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current()
        );

        let fx = r.take_branch_fx();
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Anim(_))));
        assert!(fx.contains(&(2000, Fx::Close("Webcam".into()))));
        assert!(fx.contains(&(2000, Fx::Window("Train".into()))));
        assert!(fx.contains(&(2000, Fx::Bgm("BGM_Train".into()))));
        assert!(fx.contains(&(
            15_000,
            Fx::SeaReturn {
                train: "Train",
                bgm: Some("BGM_mainloop_kenjo")
            }
        )));
        assert!(r.take_branch_fx().is_empty(), "fx выгружаются один раз");
    }

    #[test]
    fn sea_decline_restores_shortcuts_without_trip() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Sea");
        r.start_next(&mut g);
        while !matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Choice(_))
        ) {
            assert!(r.advance());
        }
        r.choose(&mut g, 1).unwrap();
        assert_eq!(
            r.current.as_ref().unwrap().branch_duration_ms(),
            wait_ms("Constants.FAST")
        );
        assert!(matches!(
            r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(),
            Some(Step::Say(l)) if l.id == "Event_Sea_JINE004"
        ));
        assert!(!g.shortcuts_enabled);
        assert!(r.take_branch_fx().is_empty());
        r.advance();
        r.finish(&mut g).unwrap();
        assert!(g.shortcuts_enabled);
        assert!(!g.awaiting_notification());
        assert!(g.tweet_queue.is_empty());
    }

    #[test]
    fn horror_day25_reply_advances_once_before_cast() {
        let mut g = Game::new();
        g.flags.is_horror = true;
        g.status.set(StatusType::DayIndex, 25);
        g.status.set(StatusType::DayPart, 0);
        let mut r = Runner::new();
        r.enqueue("Scenario_horror_day1_day");
        r.start_next_pc(&mut g).unwrap();
        assert!(!g.shortcuts_enabled);
        assert!(r.finish(&mut g).is_none());
        let mut choices = 0;
        while !r.current.as_ref().unwrap().finished() {
            if !r.advance() {
                assert_eq!(r.choose(&mut g, 0).unwrap().id, "Ending_KowaiInternet_Day1_LINE009_pi");
                choices += 1;
                assert!(r.take_branch_fx().is_empty());
            }
        }
        assert_eq!(choices, 1);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        r.finish(&mut g).unwrap();
        assert!(r.finish(&mut g).is_none());
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        assert_eq!(g.status.get(StatusType::DayIndex), 25);
        assert_eq!(r.queued(), ["Action_HaishinStart"]);
    }

    #[test]
    fn horror_day26_waits_for_tweets_then_advances_once_before_cast() {
        let mut g = Game::new();
        g.flags.is_horror = true;
        g.status.set(StatusType::DayIndex, 26);
        g.status.set(StatusType::DayPart, 0);
        g.shortcuts_enabled = true;
        let mut r = Runner::new();
        r.enqueue("Scenario_horror_day2_day");
        assert!(r.start_next_pc(&mut g).unwrap().dialogue.is_none());
        assert!(!g.shortcuts_enabled);
        r.begin_drain(actionfx::DrainKind::Tweets);
        assert!(!r.poll_drain(true, false));
        assert!(r.finish(&mut g).is_none());
        assert!(r.queued().is_empty());
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(r.poll_drain(false, true));
        r.finish(&mut g).unwrap();
        assert!(r.finish(&mut g).is_none());
        assert_eq!(g.status.get(StatusType::DayIndex), 26);
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        assert_eq!(r.queued(), ["Action_HaishinStart"]);
    }

    #[test]
    fn horror_day28_requires_seven_player_replies_before_publication() {
        for (event, expected) in [
            ("Scenario_horror_day4_day", &[3][..]),
            ("Scenario_horror_day4_day_hakkyoed", &[15, 16, 17, 18, 19, 20][..]),
        ] {
            let mut game = Game::new();
            game.flags.is_horror = true;
            game.status.set(StatusType::DayIndex, 28);
            game.status.set(StatusType::DayPart, 0);
            let mut runner = Runner::new();
            runner.enqueue(event);
            runner.start_next_pc(&mut game).unwrap();
            for &number in expected {
                while !runner.current.as_ref().unwrap().finished() && runner.advance() {}
                assert!(runner.finish(&mut game).is_none());
                let id = format!("Ending_KowaiInternet_Day4_LINE{number:03}_pi");
                let dialogue = runner.current.as_ref().unwrap().dialogue.as_ref().unwrap();
                assert_eq!(dialogue.choice_ids().unwrap(), [id.clone()]);
                assert!(runner.choose(&mut game, 1).is_none());
                assert_eq!(runner.choose(&mut game, 0).unwrap().id, id);
                let fx = runner.take_branch_fx();
                assert_eq!(
                    fx.iter().filter(|(_, f)| matches!(f, Fx::ShootTweets)).count(),
                    if number == 20 { 5 } else { 0 }
                );
                assert_eq!(game.status.get(StatusType::DayPart), 0);
            }
            while !runner.current.as_ref().unwrap().finished() {
                assert!(runner.advance());
            }
            assert!(runner.current.as_ref().unwrap().finished());
            runner.finish(&mut game).unwrap();
            assert_eq!(
                game.status.get(StatusType::DayPart),
                if expected.len() == 6 { 2 } else { 0 }
            );
        }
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
        assert!(
            r.queued().is_empty(),
            "день 3 сам по себе не ставит продолжение (его даёт кнопка `Dielog`)"
        );

        assert_eq!(g.status.get(StatusType::DayPart), 0);
        r.enqueue("Scenario_horror_day3_day_AfterSine");
        let event = &r.start_next(&mut g).unwrap().event;
        for (_, cue) in actionfx::event_effects(event, &g.status, true) {
            match cue {
                Fx::Time(n) => assert!(g.advance_event_time(n).is_empty()),
                Fx::Window(app) => {
                    g.windows.new_window(&app, false);
                }
                Fx::Close(app) => g.windows.close_app(&app),
                _ => {}
            }
        }
        assert!(!g.windows.is_app_open("Darkness"));
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        g.moved = true;
        r.finish(&mut g).unwrap();
        assert!(r.finish(&mut g).is_none());
        assert!(!g.moved);
        assert_eq!(r.queued(), vec!["Action_HaishinStart"], "финал AfterSine — стрим дня 3");
        assert!(r.start_ending_bank(&mut g));
        assert!(g.windows.is_app_open("Bank"));
        assert_eq!(g.status.get(StatusType::DayIndex), 27);
        g.windows.close_app("Bank");
        g.haishin_clean();
        assert_eq!(g.status.get(StatusType::DayPart), 2);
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
