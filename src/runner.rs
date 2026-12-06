use crate::actionfx::{wait_ms, Fx};
use crate::dialogue::{event_tooltip, Dialogue, Line};
use crate::effects::{self, EventEffects};
use crate::game::Game;
use crate::master::Table;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};

const META_JSON: &str = include_str!("../data/event_meta.json");
const BRANCHES_JSON: &str = include_str!("../data/event_branches.json");

/// Метаданные класса события (`tools/extract_event_meta.py`).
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

/// Плашка, которую в `startEvent` выдаёт сценарий (`EventManager.getChip(AlphaType, level)`).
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

/// Ветвь выбора: ops из `tools/extract_event_branches.py` (`["jine", id]`, `["se", SoundType.X]`, ...).
/// Реплики (`jine`) уже есть в линейном сценарии — они задают пейсинг эффектов (1250 мс на реплику).
pub type BranchOps = Vec<Value>;

pub fn load_branches() -> HashMap<String, HashMap<String, BranchOps>> {
    serde_json::from_str(BRANCHES_JSON).expect("data/event_branches.json invalid")
}

/// Применить присваивание `EventManager.<key> = <value>` из кода события. Возвращает `false` для неподдержанных
/// (непостоянные выражения вроде `jines[id]`).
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

/// Запущенное событие.
pub struct Active {
    pub event: String,
    pub dialogue: Option<Dialogue>,
    pub tooltip: Option<String>,
    pub bgm: Vec<String>,
    next: Vec<String>,
    day_passing: bool,
    /// Эффекты ветви последнего выбора (окна/звук/анимации со сдвигом мс от момента выбора).
    pub branch_fx: Vec<(u32, Fx)>,
    /// `nowEnding = EndingType.X` в ветви: применяется при завершении события, когда реплики отыграли.
    pending_ending: Option<String>,
    /// Достижение ветви (`AchievementStatsUpdater`).
    pending_achv: Option<String>,
    /// Реплики-«опции» (`*_pi`), для которых эффекты ветви уже запущены показом строки.
    fired_lines: Vec<String>,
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
    /// Концовка из ветви последнего события (`Ending_Jisatu`): desktop показывает её после `finish`.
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

    /// `EventManager.AddEventQueue`. Непроигрываемые события (нет класса) отбрасываются.
    pub fn enqueue(&mut self, name: &str) {
        if crate::uzagarami::is_playable(name) {
            self.queue.push_back(name.to_string());
        }
    }

    /// Концовки со скриптом (`Ending_*` с `startEvent`) идут через `Playback`, а не как диалог: если такая стоит
    /// первой в очереди (её поставили сами события, например `TimePassing`), забрать её у раннера.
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

    /// Убрать событие из очереди. Нужно для действий, которые порт выполняет сам
    /// (`Action_HaishinStart`: реклама банка и запуск стрима), чтобы не дублировать их через раннер.
    pub fn remove_queued(&mut self, name: &str) {
        self.queue.retain(|n| n != name);
    }

    /// `EventManager.isEventForcePushed`/`ClearEventQueue`: очередь и текущее событие сбрасываются
    /// (так `StartHaishin` прерывает идущее ночное событие).
    pub fn clear(&mut self) {
        self.queue.clear();
        self.current = None;
    }

    /// Запустить следующее событие очереди: эффекты старта, флаги, подсказка, музыка, диалог.
    /// Применить флаги `event_meta` события, которое исполняет не раннер, а скрипт концовки
    /// (`Playback`) — например `Ending_Yami` перед вторым ночным стримом ставит
    /// `alpha = Yamihaishin`, `alphaLevel = 5`. Реплики и очередь остаются за скриптом.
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
        // `Scenario_Angel*`/`Scenario_PR1.startEvent`: `EventManager.getChip` — плашка и `BlurWatchingSp`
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
        });
        self.current.as_ref()
    }

    pub fn advance(&mut self) -> bool {
        self.current.as_mut().and_then(|a| a.dialogue.as_mut()).is_some_and(Dialogue::advance)
    }

    /// Выбор варианта ответа: эффекты варианта применяются к статам, а по ветви
    /// (`OnChangeHistory.Where(id == опция).Subscribe`) диалог пропускает реплики чужих ветвей,
    /// эффекты (окна/звук/анимации) копятся в [`Active::branch_fx`], концовка откладывается до `finish`.
    pub fn choose(&mut self, g: &mut Game, idx: usize) -> Option<Line> {
        let ev = self.current.as_ref()?.event.clone();
        let br = self.branches.get(&ev).cloned();
        let a = self.current.as_mut()?;
        let d = a.dialogue.as_mut()?;
        let group = d.choice_ids();
        let picked = d.choose(idx)?;
        effects::on_option(&self.effects, &a.event, &picked.id, &mut g.status);
        let Some(ops) = br.as_ref().and_then(|b| b.get(&picked.id)) else { return Some(picked) };
        // реплики чужих ветвей той же группы: показывается только выбранная часть диалога
        let own = jine_ids(ops);
        let mut skip: Vec<String> = vec![];
        if let (Some(group), Some(b)) = (&group, br.as_ref()) {
            for other in group {
                if other == &picked.id {
                    continue;
                }
                if let Some(oops) = b.get(other) {
                    for id in jine_ids(oops) {
                        if !own.contains(&id) && !skip.contains(&id) {
                            skip.push(id);
                        }
                    }
                }
            }
        }
        if let Some(d) = a.dialogue.as_mut() {
            d.set_skip_ids(skip);
        }
        a.branch_fx = branch_ops_fx(&ops, g, &mut a.pending_ending, &mut a.pending_achv);
        Some(picked)
    }

    /// Эффекты ветви, которая в оригинале запускается показом реплики-«опции» (`x.Value.id == *_pi`
    /// с одной опцией): порт играет такие строки линейно, поэтому эффекты ставятся в момент показа.
    /// Возвращает `false`, если строки нет среди ветвей события или она уже обработана.
    pub fn fire_line_branch(&mut self, g: &mut Game, line_id: &str) -> bool {
        let Some(a) = self.current.as_mut() else { return false };
        if line_id.contains("_Option") || a.fired_lines.iter().any(|x| x == line_id) {
            return false;
        }
        let Some(ops) = self.branches.get(&a.event).and_then(|b| b.get(line_id)).cloned() else { return false };
        a.fired_lines.push(line_id.to_string());
        let fx = branch_ops_fx(&ops, g, &mut a.pending_ending, &mut a.pending_achv);
        a.branch_fx.extend(fx);
        true
    }

    /// Эффекты ветви последнего выбора (для `fx_queue` вызывающей стороны).
    pub fn take_branch_fx(&mut self) -> Vec<(u32, Fx)> {
        self.current.as_mut().map(|a| std::mem::take(&mut a.branch_fx)).unwrap_or_default()
    }

    /// Завершить текущее событие: цепочки уходят в очередь, `DayPassing` сдвигает день,
    /// концовка из ветви ставит `nowEnding` и достижение.
    pub fn finish(&mut self, g: &mut Game) -> Option<String> {
        let a = self.current.take()?;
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

    /// Забрать концовку последнего завершённого события (для показа).
    pub fn take_last_ending(&mut self) -> Option<String> {
        self.last_ending.take()
    }
}

/// Ops ветви → отложенные эффекты: реплики и паузы двигают время, `stat`/`tdelta` уже применены
/// через `data/effects.json`, `end`/`stamp` — исчерпание диалога.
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
            "jine" => t += 1250,
            "wait" => t += wait_ms(arg),
            "se" if live => fx.push((t, Fx::Se(arg.into()))),
            "bgm" if live => fx.push((t, Fx::Bgm(arg.into()))),
            "anim" if live => fx.push((t, Fx::Anim(arg.into()))),
            "anim_base" if live => fx.push((t, Fx::AnimBase(arg.into()))),
            "tweet" if live => fx.push((t, Fx::Tweet(arg.into()))),
            "window" if live => fx.push((t, Fx::Window(arg.into()))),
            "close" if live => fx.push((t, Fx::Close(arg.into()))),
            // `WebCamManager.GoOut()`/`NgoEvent.GoOut()`: клип вебкамеры «на улице»
            "webcam" | "call" if live && arg == "GoOut" => {
                fx.push((t, Fx::Anim(crate::webcam::action_clip(crate::webcam::Action::GoOut, yami, love, g.flags.is_horror))));
            }
            "ending" => *pending_ending = Some(arg.trim_start_matches("Ending_").to_string()),
            "achv" => *pending_achv = Some(arg.to_string()),
            // `stat`/`tdelta` уже применены через data/effects.json; `end`/`call`/`stamp` —
            // диалог завершается исчерпанием шагов, хвосты методов уже в сценарии
            _ => {}
        }
    }
    fx
}

/// Реплики (`jine`) ветви.
fn jine_ids(ops: &BranchOps) -> Vec<String> {
    ops.iter()
        .filter(|o| o.as_array().and_then(|a| a.first()).and_then(Value::as_str) == Some("jine"))
        .filter_map(|o| o.as_array().and_then(|a| a.get(1)).and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// Условие `cond` у op ветви: `isHorror` или сравнение стата (`stat:Stress>=10`).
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
        // доходим до выбора и берём вариант 1 (+2 к времени, -15 стресс, +6 любви)
        let mut guard = 0;
        while !matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Choice(_))) {
            assert!(r.advance());
            guard += 1;
            assert!(guard < 50);
        }
        let l = r.choose(&mut g, 0).unwrap();
        assert!(l.id.ends_with("Option001"), "{}", l.id);
        assert_eq!(g.status.get(StatusType::Stress), 35);
        assert_eq!(g.status.get(StatusType::Love), 46);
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
        assert_eq!(r.queued(), vec!["Ending_Lust"]); // `AddEvent<Ending_Lust>` из класса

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
        // действие не двигает время, а ставит уведомление и блокирует новые команды
        assert_eq!(g.execute_action("Zatudan_1"), Some(crate::game::ActionResult::Done));
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(g.awaiting_notification());
        assert_eq!(g.execute_action("Zatudan_1"), None);
        // клик → событие TimePassing1 → DayPart 1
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
        // ещё одно действие на 2 части: 1 + 2 > 2 → наступает утро и выстраивается DayPassing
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
        r.enqueue("Event_MuchaGag"); // нет класса — не ставится в очередь
        assert!(r.queued().is_empty());
        r.enqueue("Scenario_loop1_day1_night");
        let a = r.start_next(&mut g).unwrap();
        assert_eq!(a.tooltip.as_deref(), Some("lets stream and get some more followers"));
        assert!(a.finished()); // нет диалога — событие закончено сразу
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
        // самоубийство в ванной: три ветки, Option003 — концовка
        let j = &b["Event_Jisatumisui"];
        assert_eq!(j.len(), 3);
        assert!(has(&j["Event_Jisatumisui002_Option003"], "ending", "Ending_Jisatu"));
        assert!(has(&j["Event_Jisatumisui002_Option003"], "achv", "Ending_Jisatuhoujo"));
        assert!(has(&j["Event_Jisatumisui002_Option001"], "jine", "Event_Jisatumisui003"));
        // реплики/окна/эффекты эталонных событий
        assert!(has(&b["Event_Okusan"]["Event_Okusan002_Option1"], "window", "GoOut"));
        assert!(b["Event_Sea"]["Event_Sea_JINE002_Option001"].iter().any(|o| {
            let a = o.as_array().unwrap();
            a.first().and_then(serde_json::Value::as_str) == Some("tdelta") && a.get(1).and_then(serde_json::Value::as_i64) == Some(2)
        }));
        // `SetBaseAnim` в ветви — `anim_base` (после реплик возвращает `PlayCurrentAnim`)
        assert!(has(&b["Event_Hairstyle"]["Event_Hairstyle_JINE001_Option004"], "anim_base", "stream_ame_hair_drill"));
    }

    #[test]
    fn jisatumisui_option3_leads_to_jisatu_ending() {
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Jisatumisui");
        r.start_next(&mut g);
        // вводная часть: разделитель, 001, 002 — до выбора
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
        // ветка Option003 играет реплики 006..008; чужие 003..005 пропущены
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
        // `nowEnding` и достижение ставятся после реплик ветки, не при старте события
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jisatu"));
        assert!(g.flags.now_ending);
        assert!(g.achievements.contains(&"Ending_Jisatuhoujo".to_string()));
        assert_eq!(r.take_last_ending().as_deref(), Some("Jisatu"));
        assert!(r.take_last_ending().is_none());
    }

    #[test]
    fn jisatumisui_does_not_set_ending_at_start() {
        // `nowEnding` присваивается только внутри ветки Option003: при старте события его нет
        let mut g = Game::new();
        let mut r = Runner::new();
        r.enqueue("Event_Jisatumisui");
        r.start_next(&mut g);
        assert!(g.flags.now_ending_name.is_none());
    }

    #[test]
    fn line_branch_applies_fx_once() {
        // `Scenario_jikka_LINE004_pi` — единственная «опция» ветви; порт показывает её линейно,
        // поэтому эффекты ветви (anim `positive` после паузы MIDDLE) стартуют при показе строки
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
        // сразу после выбора: своя реплика ветки (чужая JINE004 — за ней)
        assert!(matches!(r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current(), Some(Step::Say(l)) if l.id == "Event_Sea_JINE003"), "{:?}", r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current());
        // ветка Option001: вебкамера «на улице», твит и окно Webcam со сдвигом после реплики и паузы
        let fx = r.take_branch_fx();
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Anim(_))));
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Tweet(t) if t == "Event_Sea_Tweet001")));
        let win = fx.iter().position(|(_, f)| matches!(f, Fx::Window(w) if w == "Webcam")).unwrap();
        assert!(fx[win].0 >= 1250 + 2400, "Webcam открывается после реплики и паузы: {:?}", fx[win]);
        assert!(r.take_branch_fx().is_empty(), "fx выгружаются один раз");
    }

    #[test]
    fn horror_day27_chain_reaches_day28() {
        // `Scenario_horror_day3_day` (день 27) → клик `Dielog` → `Scenario_horror_day3_day_AfterSine`
        // → `Action_HaishinStart` → `haishin_horror_day3` → `TimePassing1` → утро дня 28.
        let mut g = Game::new();
        g.flags.is_horror = true;
        g.status.set(StatusType::DayIndex, 27);
        g.status.set(StatusType::DayPart, 0);
        let mut r = Runner::new();

        r.enqueue("Scenario_horror_day3_day");
        assert_eq!(r.start_next(&mut g).unwrap().event, "Scenario_horror_day3_day");
        r.finish(&mut g);
        assert!(r.queued().is_empty(), "день 3 сам по себе не ставит продолжение (его даёт кнопка `Dielog`)");

        // `Dielog.OnSubmit`: `AddEvent<Scenario_horror_day3_day_AfterSine>`
        r.enqueue("Scenario_horror_day3_day_AfterSine");
        r.start_next(&mut g);
        r.finish(&mut g);
        assert_eq!(r.queued(), vec!["Action_HaishinStart"], "финал AfterSine — стрим дня 3");
        r.remove_queued("Action_HaishinStart");

        // `AfterSine.timePassing(2)` (применяется `Fx::Time`) доводит часть дня до ночи, затем стрим;
        // `haishin_horror_day3` заканчивает день `TimePassing1`, как в декомпиляции.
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
