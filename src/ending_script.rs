use crate::game::Game;
use crate::status::StatusType;
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};

const SCRIPTS_JSON: &str = include_str!("../data/ending_scripts.json");

/// `Ending_Ideon.GenerateWindowOutOfScreen`: окна, которые появляются из-за экрана (`NewWindow_Compact`,
/// `makeTaskButton: false`), затем `PopWindows` выставляет их и добавляет кнопки панели задач.
const IDEON_COMPACT: [&str; 7] = ["Ideon_taiki", "KeijibanMini", "Ideon_hutaba", "Ideon_nico", "Ideon_news", "Ideon_Insta", "Ideon_wiki"];
/// Пометка экземпляров `Ending_Ideon` (среди них `KeijibanMini` — не одиночное окно).
const IDEON_TAG: &str = "ideon";

/// Сырая команда из `tools/extract_endings.py` (набор необязательных полей).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Raw {
    jine: Option<String>,
    tweet: Option<String>,
    kuso: Option<Vec<String>>,
    bgm: Option<String>,
    #[serde(rename = "loop")]
    looped: bool,
    stop_audio: bool,
    stop_all: bool,
    /// `StopByType(SoundType.X)` — остановка конкретного эффекта (`SE_gamePlay` в `Ending_Completed_*`).
    stop_se: Option<String>,
    se: Option<String>,
    wait: Option<serde_json::Value>,
    shader: Option<String>,
    window: Option<String>,
    close: Option<String>,
    option: Option<Vec<String>>,
    option_var: Option<String>,
    achievement: Option<String>,
    now_ending: Option<String>,
    anim: Option<String>,
    set_stat: Option<String>,
    range: Option<Vec<i32>>,
    value: Option<i32>,
    call: Option<String>,
    maturo: bool,
    close_all: bool,
    time_passing: Option<i32>,
    queue_event: Option<String>,
    years_pass: Option<bool>,
    /// `Poem.StartPoem(...)`: id `SystemTextType` (переменная, объявленная как `NgoEx.SystemTextFromType`).
    poem: Option<String>,
    /// `Poem.CleanPoem()`.
    poem_clean: bool,
    /// `AddJineHistoryFromString(...)` в цикле: id `SystemTextType` и число повторов.
    jine_raw: Option<String>,
    jine_raw_count: Option<u32>,
    end: bool,
}

/// Команда таймлайна концовки.
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Jine(String),
    Tweet { id: String, kuso: Vec<String> },
    Bgm { id: String, looped: bool },
    /// `StopBgm()`.
    StopAudio,
    /// `StopAll()`.
    StopAll,
    /// `StopByType(SoundType.X)`: гасит конкретный эффект (`SE_gamePlay` после 4.4 с игры).
    StopSe(String),
    Se(String),
    /// Пауза в миллисекундах.
    Wait(u32),
    Shader(String),
    Window(String),
    Close(String),
    /// Варианты ответа (id реплик `JineType`).
    Prompt(Vec<String>),
    Achievement(String),
    NowEnding(String),
    Anim(String),
    SetStat { stat: String, range: Option<(i32, i32)>, value: Option<i32> },
    Call(String),
    /// Ждать наступления ночи (`DayPart == 3`).
    WaitNight,
    /// Уведомление «Maturo»: дальше сцена начнётся только ночью.
    Maturo,
    /// `WindowManager.CleanAll`.
    CloseAll,
    /// `StatusManager.timePassing(n)`.
    TimePassing(i32),
    /// `EventManager.AddEvent<X>()` — событие, которое ставит концовка.
    QueueEvent(String),
    /// `IDayPassing.yearsPass(isBackObi)` — заставка «годы» (4.61 с).
    YearsPass { back: bool },
    /// `Poem.StartPoem(text)`: id строки `systemtext` (экран стихотворения).
    Poem(String),
    /// `Poem.CleanPoem()` — затухание экрана (1.4 с, шум `OutExpo`).
    PoemClean,
    /// `AddJineHistoryFromString` в цикле (флуд одинаковых сообщений в JINE, `Ending_Megaten`).
    JineRaw { id: String, count: u32 },
    End,
}

fn cue_of(r: Raw) -> Option<Cue> {
    Some(if let Some(j) = r.jine {
        Cue::Jine(j)
    } else if let Some(t) = r.tweet {
        Cue::Tweet { id: t, kuso: r.kuso.unwrap_or_default() }
    } else if let Some(b) = r.bgm {
        Cue::Bgm { id: b, looped: r.looped }
    } else if r.stop_all {
        Cue::StopAll
    } else if r.stop_audio {
        Cue::StopAudio
    } else if let Some(s) = r.stop_se {
        Cue::StopSe(s)
    } else if let Some(s) = r.se {
        Cue::Se(s)
    } else if let Some(w) = r.wait {
        // нечисловые выражения (`Constants.SLOW * 20` и т.п.) уже вычислены экстрактором; неизвестные — 0
        Cue::Wait(w.as_u64().unwrap_or(0) as u32)
    } else if let Some(s) = r.shader {
        Cue::Shader(s)
    } else if let Some(w) = r.window {
        Cue::Window(w)
    } else if let Some(c) = r.close {
        Cue::Close(c)
    } else if let Some(o) = r.option {
        Cue::Prompt(o)
    } else if let Some(a) = r.achievement {
        Cue::Achievement(a)
    } else if let Some(n) = r.now_ending {
        Cue::NowEnding(n)
    } else if let Some(a) = r.anim {
        Cue::Anim(a)
    } else if let Some(st) = r.set_stat {
        Cue::SetStat { stat: st, range: r.range.filter(|v| v.len() == 2).map(|v| (v[0], v[1])), value: r.value }
    } else if let Some(c) = r.call {
        Cue::Call(c)
    } else if r.maturo {
        Cue::Maturo
    } else if r.close_all {
        Cue::CloseAll
    } else if let Some(n) = r.time_passing {
        Cue::TimePassing(n)
    } else if let Some(e) = r.queue_event {
        Cue::QueueEvent(e)
    } else if let Some(b) = r.years_pass {
        Cue::YearsPass { back: b }
    } else if let Some(p) = r.poem {
        Cue::Poem(p)
    } else if r.poem_clean {
        Cue::PoemClean
    } else if let Some(j) = r.jine_raw {
        Cue::JineRaw { id: j, count: r.jine_raw_count.unwrap_or(1) }
    } else if r.end {
        Cue::End
    } else {
        return None; // `option_var` и прочие — обрабатываются драйверами ветвления
    })
}

type Scripts = HashMap<String, HashMap<String, Vec<Raw>>>;

fn load_raw() -> Scripts {
    serde_json::from_str(SCRIPTS_JSON).expect("data/ending_scripts.json invalid")
}

pub struct EndingScripts {
    raw: Scripts,
}

impl Default for EndingScripts {
    fn default() -> Self {
        Self::new()
    }
}

impl EndingScripts {
    pub fn new() -> Self {
        Self { raw: load_raw() }
    }

    pub fn classes(&self) -> Vec<&str> {
        self.raw.keys().map(String::as_str).collect()
    }

    pub fn methods(&self, class: &str) -> Vec<&str> {
        self.raw.get(class).map(|m| m.keys().map(String::as_str).collect()).unwrap_or_default()
    }

    /// Команды одного метода как есть (`Call` остаются вызовами).
    pub fn method(&self, class: &str, method: &str) -> Vec<Cue> {
        self.raw.get(class).and_then(|m| m.get(method)).map(|v| v.iter().cloned().filter_map(cue_of).collect()).unwrap_or_default()
    }

    /// Разворачивает вызовы методов того же класса; вызовы из `stops` остаются `Cue::Call`.
    pub fn flatten(&self, class: &str, method: &str, stops: &[&str]) -> Vec<Cue> {
        self.flatten_depth(class, method, stops, 0)
    }

    fn flatten_depth(&self, class: &str, method: &str, stops: &[&str], depth: usize) -> Vec<Cue> {
        // `PopWindows` (`Ending_Ideon`) сама показывает компактные окна: её `SE_kari` — часть этого действия,
        // а не отдельный сценарий, поэтому вызов остаётся `Cue::Call`.
        const OPAQUE_CALLS: [&str; 1] = ["PopWindows"];
        let mut out = vec![];
        for c in self.method(class, method) {
            match c {
                Cue::Call(m) if !stops.contains(&m.as_str()) && !OPAQUE_CALLS.contains(&m.as_str()) && depth < 16 && self.raw.get(class).is_some_and(|x| x.contains_key(&m)) => {
                    out.extend(self.flatten_depth(class, &m, stops, depth + 1));
                }
                other => out.push(other),
            }
        }
        out
    }
}

/// Побочные эффекты команд на состояние игры (то, что делает код концовки со статами/флагами).
pub fn apply(g: &mut Game, cue: &Cue, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
    let mut events = vec![];
    match cue {
        Cue::NowEnding(n) => {
            let name = n.strip_prefix("Ending_").unwrap_or(n);
            g.flags.now_ending = name != "None";
            g.flags.ending_completed = name == "Completed";
            g.flags.ending_meta = name == "Meta";
            g.flags.now_ending_name = (name != "None").then(|| name.to_string());
        }
        Cue::SetStat { stat, range, value } => {
            if let Some(t) = StatusType::from_name(stat) {
                let v = match (range, value) {
                    (Some((lo, hi)), _) => lo + roll((hi - lo).max(1) as u32) as i32,
                    (None, Some(v)) => *v,
                    _ => return events,
                };
                g.status.set(t, v);
            }
        }
        Cue::Window(app) => {
            g.windows.new_window(app, true);
        }
        Cue::Close(app) => g.windows.close_app(app),
        Cue::CloseAll => g.windows.clean_all(),
        Cue::TimePassing(n) => events.extend(g.time_passing(*n, roll)),
        Cue::QueueEvent(e) => events.push(e.clone()),
        Cue::Achievement(a) => {
            if !g.achievements.contains(a) {
                g.achievements.push(a.clone());
            }
        }
        // `Ending_Ideon.GenerateWindowOutOfScreen`: пул компактных окон уезжает за экран (+2000,+2000)
        Cue::Call(m) if m == "GenerateWindowOutOfScreen" => {
            for app in IDEON_COMPACT {
                if g.windows.new_window_compact_tagged(app, IDEON_TAG, false, false).is_some() {
                    g.windows.move_tagged(app, IDEON_TAG, 2000.0, 2000.0);
                }
            }
        }
        // `Ending_Ideon.PopWindows`: окна возвращаются на место и поднимаются (`MakeTaskButton` + `Touched`)
        Cue::Call(m) if m == "PopWindows" => {
            for app in IDEON_COMPACT {
                g.windows.reset_position_tagged(app, IDEON_TAG);
                g.windows.touched_tagged(app, IDEON_TAG);
                g.windows.sounds.push("SE_kari");
            }
        }
        _ => {}
    }
    events
}

/// Проигрывание концовки: очередь команд + паузы на ночь и на вопросы.
pub struct Playback {
    scripts: EndingScripts,
    class: String,
    queue: VecDeque<Cue>,
    kind: Kind,
    awaiting: Option<Vec<String>>,
    waiting_night: bool,
    ctx: PlayCtx,
    emitted: Vec<String>,
    /// `AchievementStatsUpdater.UpdateStats`: один и тот же id награждается один раз,
    /// даже если в скрипте он продублирован ветками ответов (Ending_Work/Needy).
    seen_achievements: std::collections::HashSet<String>,
}

/// Внешние условия концовки (`Settings.mitaEnd`, проверка интернета).
#[derive(Debug, Clone, Copy)]
pub struct PlayCtx {
    /// `Ending_Happy` уже была просмотрена раньше.
    pub happy_seen: bool,
    /// Результат запроса на weibo.com (`GetRequestAsync`).
    pub internet_ok: bool,
}

impl Default for PlayCtx {
    fn default() -> Self {
        Self { happy_seen: false, internet_ok: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Линейная концовка: `startEvent` целиком.
    Simple,
    /// `Ending_Normal`: ночь → квиз про травму → хорошая или плохая развязка.
    Normal,
    /// `Ending_Happy`: ночью — `GoHappy` или, при повторе без интернета, `NetShut`.
    Happy,
    /// `Ending_Meta`: `startEvent` играется до `startCast`, дальше — сцена разговора
    /// (`MetaScene`): реплики Тен-чан, кнопки `MetaCanvas` и `CallEnding` в конце.
    Meta,
}

impl Playback {
    /// Начать концовку по имени класса (`Ending_*`). `None`, если скрипта нет.
    pub fn start(class: &str) -> Option<Self> {
        Self::start_with(class, PlayCtx::default())
    }

    pub fn start_with(class: &str, ctx: PlayCtx) -> Option<Self> {
        let scripts = EndingScripts::new();
        if scripts.method(class, "startEvent").is_empty() {
            return None;
        }
        let kind = match class {
            "Ending_Normal" => Kind::Normal,
            "Ending_Happy" => Kind::Happy,
            "Ending_Meta" => Kind::Meta,
            _ => Kind::Simple,
        };
        let stops: &[&str] = match kind {
            Kind::Normal => &["OnLonglineAsync"],
            Kind::Happy => &["GoHappy"],
            // `startCast()` — граница: дальше идёт интерактивная сцена `MetaScene`
            Kind::Meta => &["startCast"],
            Kind::Simple => &[],
        };
        let queue = scripts.flatten(class, "startEvent", stops).into();
        Some(Self { scripts, class: class.to_string(), queue, kind, awaiting: None, waiting_night: false, ctx, emitted: vec![], seen_achievements: Default::default() })
    }

    pub fn finished(&self) -> bool {
        self.queue.is_empty() && self.awaiting.is_none()
    }

    pub fn awaiting_choice(&self) -> Option<&[String]> {
        self.awaiting.as_deref()
    }

    /// События, которые поставила концовка (`AddEvent`, результат `timePassing`) — забирает вызывающий.
    pub fn take_events(&mut self) -> Vec<String> {
        std::mem::take(&mut self.emitted)
    }

    /// Следующая команда; побочные эффекты применяются к `g`. На вопрос возвращает `Prompt` и ждёт `choose`.
    pub fn next(&mut self, g: &mut Game, roll: &mut dyn FnMut(u32) -> u32) -> Option<Cue> {
        if self.awaiting.is_some() {
            return None;
        }
        if self.waiting_night {
            // ждём клика по уведомлению «Maturo» (`DayPart = 3`)
            if g.status.get(StatusType::DayPart) != 3 {
                return None;
            }
            self.waiting_night = false;
        }
        let cue = self.queue.pop_front()?;
        if let Cue::Achievement(a) = &cue {
            if !self.seen_achievements.insert(a.clone()) {
                return self.next(g, roll);
            }
        }
        match &cue {
            Cue::Maturo => {
                g.notifications.add_maturo_lang(crate::settings::current_lang());
                self.waiting_night = true;
                return Some(Cue::WaitNight);
            }
            Cue::Call(m) if self.kind == Kind::Happy && m == "GoHappy" => {
                // ночью: впервые — сразу `GoHappy`; при повторе — по проверке интернета
                let method = if !self.ctx.happy_seen || self.ctx.internet_ok { "GoHappy" } else { "GoNetshut" };
                for c in self.scripts.flatten(&self.class, method, &[]).into_iter().rev() {
                    self.queue.push_front(c);
                }
                return self.next(g, roll);
            }
            Cue::Call(m) if self.kind == Kind::Normal && m == "OnLonglineAsync" => {
                match g.trauma {
                    // травму не спрашивали — квиз пропускается, сразу «блокировка»
                    None => {
                        for c in self.scripts.flatten(&self.class, "BlockedByeBye", &[]).into_iter().rev() {
                            self.queue.push_front(c);
                        }
                    }
                    Some(_) => {
                        // реплики и вопрос между первым `BlockedByeBye` и `option_var`
                        let opts: Vec<String> = (1..=5).map(|i| format!("Ending_Normal_JINE004_Option{i:03}")).collect();
                        self.queue.push_front(Cue::Prompt(opts));
                        for c in [Cue::Jine("Ending_Normal_JINE004".into()), Cue::Jine("Ending_Normal_JINE003".into()), Cue::Wait(2200)] {
                            self.queue.push_front(c);
                        }
                    }
                }
                return self.next(g, roll);
            }
            Cue::Prompt(o) => {
                self.awaiting = Some(o.clone());
            }
            _ => {}
        }
        let ev = apply(g, &cue, roll);
        self.emitted.extend(ev);
        Some(cue)
    }

    /// Ответ на вопрос: верный ответ — `Seikai` (хорошая развязка), неверный — `BlockedByeBye`.
    pub fn choose(&mut self, g: &Game, idx: usize) -> bool {
        let Some(opts) = self.awaiting.take() else { return false };
        if idx >= opts.len() {
            self.awaiting = Some(opts);
            return false;
        }
        if self.kind != Kind::Normal {
            return true; // единственный вариант-реплика: сцена просто продолжается
        }
        let answer = g.trauma.map(|t| (t - 1) as usize);
        let method = if Some(idx) == answer { "Seikai" } else { "BlockedByeBye" };
        for c in self.scripts.flatten(&self.class, method, &[]).into_iter().rev() {
            self.queue.push_front(c);
        }
        true
    }
}

/// `Ending_Meta.startCast` (decomp/ngov3/Ending_Meta.cs): после банка Тен-чан говорит,
/// кнопки `MetaCanvas/Meta/Metacover/Button1|2` ведут по веткам, в конце — `CallEnding`.
///
/// `Speak` = `_jimaku.DOText(текст, len * 0.3)` + `Delay(MIDDLE)`; клик по кнопке — единственный
/// ввод, который ускоряет сцену (как `_button*.OnClickAsObservable`).
pub const META_TYPE_PER_CHAR: f32 = 0.3;
pub const META_MIDDLE: f32 = 2.2;
pub const META_SLOW: f32 = 4.4;

#[derive(Debug, Clone, PartialEq)]
pub enum MetaStep {
    Speak(String),
    Button1(String),
    Button2(String),
    WaitClick,
    Body(bool),
    Hand(bool),
    Wait(f32),
    Ending,
}

pub struct MetaScene {
    queue: VecDeque<MetaStep>,
    pub line: String,
    pub shown: usize,
    typing: bool,
    typed: f32,
    hold: f32,
    wait: f32,
    pub label1: Option<String>,
    pub label2: Option<String>,
    /// `_tenbody` (тело Тен-чан в `castwindow`) виден.
    pub body: bool,
    /// `EndingCover/meta` (рукa/окно `_tenhand`) виден.
    pub hand: bool,
    pub waiting_click: bool,
    /// `CallEnding()` уже вызван (`AchievementStatsUpdater.UpdateStats("Ending_Meta")`).
    pub ending: bool,
    /// `endEvent()` — сцена полностью закончена.
    pub finished: bool,
    /// Время сцены (для `DOScale(6f, 60f)` у `_tenbody`).
    pub elapsed: f32,
    events: Vec<String>,
}

impl MetaScene {
    fn text(table: &crate::master::Table, id: &str, lang: crate::stream::Lang) -> String {
        crate::stream::talk(table, id, lang).unwrap_or(id).to_string()
    }

    pub fn new() -> Self {
        Self::new_with_lang(crate::settings::current_lang())
    }

    pub fn new_with_lang(lang: crate::stream::Lang) -> Self {
        let table = crate::master::ten_comment();
        let t = |id: &str| Self::text(&table, id, lang);
        let mut queue = VecDeque::new();
        // `startCast`: Speak 001/002/003/005 → ShowButton1(006_pi)
        for id in ["Ending_Meta_Comment001", "Ending_Meta_Comment002", "Ending_Meta_Comment003", "Ending_Meta005"] {
            queue.push_back(MetaStep::Speak(t(id)));
        }
        queue.push_back(MetaStep::Button1(t("Ending_Meta006_pi")));
        queue.push_back(MetaStep::WaitClick);
        // клик: 007..010 → ShowButton1(011_pi)
        for id in ["Ending_Meta007", "Ending_Meta008", "Ending_Meta009", "Ending_Meta010"] {
            queue.push_back(MetaStep::Speak(t(id)));
        }
        queue.push_back(MetaStep::Button1(t("Ending_Meta011_pi")));
        queue.push_back(MetaStep::WaitClick);
        // клик: 012, 013 → две кнопки 014_pi/015_pi
        queue.push_back(MetaStep::Speak(t("Ending_Meta012")));
        queue.push_back(MetaStep::Speak(t("Ending_Meta013")));
        queue.push_back(MetaStep::Button1(t("Ending_Meta014_pi")));
        queue.push_back(MetaStep::Button2(t("Ending_Meta015_pi")));
        queue.push_back(MetaStep::WaitClick);
        // клик любой: 016, Comment004, тело → рука, Comment005, SLOW → CallEnding
        queue.push_back(MetaStep::Speak(t("Ending_Meta016")));
        queue.push_back(MetaStep::Speak(t("Ending_Meta_Comment004")));
        queue.push_back(MetaStep::Body(false));
        queue.push_back(MetaStep::Hand(true));
        queue.push_back(MetaStep::Speak(t("Ending_Meta_Comment005")));
        queue.push_back(MetaStep::Wait(META_SLOW));
        queue.push_back(MetaStep::Ending);
        Self {
            queue,
            line: String::new(),
            shown: 0,
            typing: false,
            typed: 0.0,
            hold: 0.0,
            wait: 0.0,
            label1: None,
            label2: None,
            body: true,
            hand: false,
            waiting_click: false,
            ending: false,
            finished: false,
            elapsed: 0.0,
            events: vec![],
        }
    }

    /// Видимая часть строки (эффект `DOText`).
    pub fn visible_text(&self) -> String {
        self.line.chars().take(self.shown).collect()
    }

    pub fn buttons(&self) -> (Option<&str>, Option<&str>) {
        (self.label1.as_deref(), self.label2.as_deref())
    }

    /// Подпись кнопки по номеру (`1`/`2`), если она сейчас видна.
    pub fn click(&mut self, button: usize) -> bool {
        if !self.waiting_click {
            return false;
        }
        let visible = match button {
            1 => self.label1.is_some(),
            2 => self.label2.is_some(),
            _ => false,
        };
        if !visible {
            return false;
        }
        self.waiting_click = false;
        self.label1 = None;
        self.label2 = None;
        self.events.push(format!("click {button}"));
        self.advance();
        true
    }

    /// Стенд: пропустить печать/паузу текущей реплики (кнопки остаются ждать клика).
    pub fn skip(&mut self) {
        if self.finished || self.waiting_click {
            return;
        }
        if self.typing {
            self.shown = self.line.chars().count();
            self.typing = false;
            self.hold = 0.0;
        } else if self.hold > 0.0 {
            self.hold = 0.0;
        }
        if self.wait > 0.0 {
            self.wait = 0.0;
        }
        self.advance();
    }

    pub fn tick(&mut self, dt: f32) {
        if self.finished {
            return;
        }
        self.elapsed += dt;
        if self.typing {
            self.typed += dt;
            let n = self.line.chars().count();
            let shown = (self.typed / META_TYPE_PER_CHAR).floor() as usize;
            if shown >= n {
                self.shown = n;
                self.typing = false;
                self.hold = META_MIDDLE;
            } else {
                self.shown = shown;
            }
            return;
        }
        if self.wait > 0.0 {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.wait = 0.0;
                self.advance();
            }
            return;
        }
        if self.hold > 0.0 {
            self.hold -= dt;
            if self.hold <= 0.0 {
                self.hold = 0.0;
                self.advance();
            }
            return;
        }
        if self.waiting_click {
            return;
        }
        self.advance();
    }

    fn advance(&mut self) {
        while let Some(step) = self.queue.pop_front() {
            match step {
                MetaStep::Speak(l) => {
                    self.line = l;
                    self.shown = 0;
                    self.typed = 0.0;
                    self.typing = true;
                    self.events.push(format!("speak {}", self.line));
                    return;
                }
                MetaStep::Button1(l) => {
                    self.label1 = Some(l.clone());
                    self.events.push(format!("button1 {l}"));
                }
                MetaStep::Button2(l) => {
                    self.label2 = Some(l.clone());
                    self.events.push(format!("button2 {l}"));
                }
                MetaStep::WaitClick => {
                    self.waiting_click = true;
                    self.events.push("wait click".into());
                    return;
                }
                MetaStep::Body(v) => { self.body = v; self.events.push(format!("body {v}")); }
                MetaStep::Hand(v) => { self.hand = v; self.events.push(format!("hand {v}")); }
                MetaStep::Wait(secs) => {
                    self.wait = secs;
                    return;
                }
                MetaStep::Ending => {
                    self.ending = true;
                    self.finished = true;
                    self.events.push("ending".into());
                    return;
                }
            }
        }
    }

    pub fn take_events(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }
}

impl Default for MetaScene {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio, endings, master};
    use crate::game::Ending;

    #[test]
    fn stop_by_type_is_extracted_for_completed_days() {
        // `Ending_Completed_Day2.startEvent`: `PlaySeByType(SE_gamePlay)` … `Delay(4400)` …
        // `StopByType(SE_gamePlay)`; раньше `stop_se` не извлекался и звук играл 10 с поверх стрима.
        let s = EndingScripts::new();
        for cls in ["Ending_Completed_Day2", "Ending_Completed_Day7", "Ending_Completed_Day8", "Ending_Completed_Day10", "Ending_Completed_Day17", "Ending_Completed_Day20"] {
            let cues = s.method(cls, "startEvent");
            assert!(cues.contains(&Cue::Se("SE_gamePlay".into())), "{cls}: нет SE_gamePlay");
            assert!(cues.iter().any(|c| matches!(c, Cue::StopSe(id) if id == "SE_gamePlay")), "{cls}: нет StopSe(SE_gamePlay)");
        }
        // Day3 играет `SE_gosogoso` и не останавливает его (`StopByType` в источнике нет)
        let day3 = s.method("Ending_Completed_Day3", "startEvent");
        assert!(day3.contains(&Cue::Se("SE_gosogoso".into())));
        assert!(!day3.iter().any(|c| matches!(c, Cue::StopSe(_))));
    }

    #[test]
    fn extracted_scripts_resolve_to_game_data() {
        let s = EndingScripts::new();
        let lines = master::line();
        let tweets = master::tweet();
        let kuso = master::krep();
        let sounds = audio::catalog();
        let mut cues = 0;
        let mut missing: Vec<String> = vec![];
        for class in s.classes() {
            for m in s.methods(class) {
                for c in s.method(class, m) {
                    cues += 1;
                    match &c {
                        Cue::Jine(id) if lines.find(id).is_none() => missing.push(format!("{class}:{m}: jine {id}")),
                        Cue::Tweet { id, kuso: k } => {
                            if tweets.find(id).is_none() {
                                missing.push(format!("{class}:{m}: tweet {id}"));
                            }
                            for r in k {
                                if kuso.find(r).is_none() {
                                    missing.push(format!("{class}:{m}: kusorep {r}"));
                                }
                            }
                        }
                        Cue::Bgm { id, .. } | Cue::Se(id) | Cue::StopSe(id) if audio::find(&sounds, id).is_none() => missing.push(format!("{class}:{m}: sound {id}")),
                        _ => {}
                    }
                }
            }
        }
        assert!(cues > 1000);
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn ideon_compact_windows_are_generated_and_popped_back() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Ideon").unwrap();
        let mut saw_calls = vec![];
        loop {
            match p.next(&mut g, &mut |_| 5) {
                Some(Cue::Call(c)) => saw_calls.push(c),
                Some(_) => {}
                None => break,
            }
        }
        assert!(saw_calls.contains(&"GenerateWindowOutOfScreen".to_string()), "{saw_calls:?}");
        assert!(saw_calls.contains(&"PopWindows".to_string()), "PopWindows не развернулся в отдельные SE");
        let ideon: Vec<&crate::windows::Window> = g.windows.list().iter().filter(|w| w.tag.as_deref() == Some(IDEON_TAG)).collect();
        assert_eq!(ideon.len(), 7, "семь компактных окон Ideon");
        assert!(ideon.iter().all(|w| w.kind == crate::windows::WinKind::Compact));
        // `PopWindows` вернул их из-за экрана (позиции из `Apps.asset`, не +2000)
        assert!(ideon.iter().all(|w| w.x < 1500.0 && w.y < 1500.0), "{ideon:?}");
        // MakeTaskButton/Touched + SE_kari
        assert!(g.windows.take_sounds().iter().filter(|s| **s == "SE_kari").count() >= 7);
    }

    #[test]
    fn window_cues_open_and_close_real_windows() {
        let mut g = Game::new();
        g.windows.new_window("Webcam", false);
        g.windows.new_window("TaskManager", false);
        g.windows.new_window("Jine", false);
        let mut p = Playback::start("Ending_Normal").unwrap();
        g.trauma = None; // сразу BlockedByeBye: CloseApp(Webcam/TaskManager/Jine)
        let mut n = 0;
        loop {
            match p.next(&mut g, &mut |_| 0) {
                Some(Cue::WaitNight) => click_maturo(&mut g),
                Some(_) => {}
                None => break,
            }
            n += 1;
            assert!(n < 500);
        }
        assert_eq!(g.windows.count(), 0, "BlockedByeBye закрывает Webcam, TaskManager и Jine");
        assert!(g.windows.take_sounds().iter().filter(|s| **s == "SE_window_close").count() >= 3);
        // Ideon открывает окна приложений
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Ideon").unwrap();
        while p.next(&mut g, &mut |_| 5).is_some() {}
        assert!(g.windows.is_app_open("Poketter") || g.windows.get("Poketter").is_some());
    }

    #[test]
    fn option_branches_do_not_duplicate_achievements() {
        let s = EndingScripts::new();
        // `Ending_Work`: три ветки ответов на каждом из трёх шагов раньше давали 3×3×3 = 81
        // одинаковых `Achievement`. В C# они параллельны, играет только выбранная.
        let work = s.flatten("Ending_Work", "startEvent", &[]);
        assert_eq!(work.iter().filter(|c| matches!(c, Cue::Achievement(_))).count(), 1, "{work:?}");
        let meta = s.flatten("Ending_Meta", "startEvent", &[]);
        assert_eq!(meta.iter().filter(|c| matches!(c, Cue::Achievement(_))).count(), 1, "{meta:?}");
    }

    #[test]
    fn kyouso_ending_only_sets_flag_and_queues_the_stream() {
        // В `Ending_Kyouso.cs` нет ни реплик, ни BGM, ни окон: только `nowEnding` и
        // `AddEventQueue<Action_HaishinStart>()`; сам стрим — отдельный `Ending_kyouso_haishin`.
        // Тест фиксирует это, чтобы «нет контента» не приняли за сломанные данные.
        let s = EndingScripts::new();
        assert_eq!(
            s.flatten("Ending_Kyouso", "startEvent", &[]),
            vec![Cue::NowEnding("Ending_Kyouso".into()), Cue::QueueEvent("Action_HaishinStart".into()), Cue::End]
        );
        let mut g = Game::new();
        g.is_gedatsu = true;
        let mut p = Playback::start("Ending_Kyouso").unwrap();
        let mut n = 0;
        while p.next(&mut g, &mut |_| 0).is_some() {
            n += 1;
            assert!(n < 10);
        }
        assert!(p.finished());
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Kyouso"));
        assert_eq!(p.take_events(), vec!["Action_HaishinStart".to_string()]);
    }

    #[test]
    fn playback_awards_each_achievement_once() {
        // Даже если ветки скрипта (Ending_Needy) содержат повторный `UpdateStats`,
        // `Playback` отдаёт награду один раз — как `AchievementStatsUpdater`.
        for class in ["Ending_Work", "Ending_Meta", "Ending_Needy"] {
            let mut g = Game::new();
            g.trauma = Some(1);
            let mut p = Playback::start(class).unwrap();
            let mut awarded: Vec<String> = vec![];
            let mut n = 0;
            loop {
                match p.next(&mut g, &mut |_| 0) {
                    Some(Cue::WaitNight) => click_maturo(&mut g),
                    Some(Cue::Prompt(_)) => {
                        p.choose(&g, 0);
                    }
                    Some(Cue::Achievement(a)) => awarded.push(a),
                    Some(_) => {}
                    None => break,
                }
                n += 1;
                assert!(n < 5000, "{class} зациклился");
            }
            let mut uniq = awarded.clone();
            uniq.dedup();
            assert_eq!(awarded, uniq, "{class}: достижение выдано повторно");
            assert_eq!(g.achievements.len(), awarded.len(), "{class}");
        }
    }

    #[test]
    fn final_endings_play_to_completion() {
        use crate::status::StatusType as St;
        // (Ending, followers, love, yami, gedatsu, has_angel5)
        let cases = [
            (Ending::Bad, 1, 40, 15, false, false),
            (Ending::Work, 1, 60, 15, false, false),
            (Ending::Sucide, 1, 40, 60, false, false),
            (Ending::Needy, 1, 60, 60, false, false),
            (Ending::Yarisute, 500_000, 10, 10, false, false),
            (Ending::Normal, 500_000, 80, 10, false, false),
            (Ending::Happy, 1_000_000, 80, 10, false, false),
            (Ending::Grand, 1_000_000, 80, 80, false, true),
            (Ending::Kyouso, 1, 1, 1, true, false),
        ];
        for (e, fol, love, yami, gedatsu, angel5) in cases {
            let mut g = Game::new();
            g.status.set(St::Follower, fol);
            g.status.set(St::Love, love);
            g.status.set(St::Yami, yami);
            g.is_gedatsu = gedatsu;
            g.has_angel5 = angel5;
            assert_eq!(g.choose_ending(), e, "выбор концовки по статам");
            let class = endings::class_id(e);
            let mut p = Playback::start_with(class, PlayCtx::default()).unwrap_or_else(|| panic!("{class}: нет скрипта"));
            let mut saw_content = false;
            let mut steps = 0;
            loop {
                match p.next(&mut g, &mut |_| 0) {
                    Some(Cue::WaitNight) => click_maturo(&mut g),
                    Some(Cue::Prompt(_)) => {
                        p.choose(&g, 0);
                    }
                    Some(Cue::Jine(_)) | Some(Cue::Bgm { .. }) | Some(Cue::Window(_)) | Some(Cue::Tweet { .. })
                    | Some(Cue::QueueEvent(_)) | Some(Cue::NowEnding(_)) => saw_content = true,
                    Some(_) => {}
                    None => break,
                }
                steps += 1;
                assert!(steps < 5000, "{class} зациклился");
            }
            assert!(p.finished(), "{class} не доиграла");
            assert!(saw_content, "{class}: нет ни реплик, ни музыки, ни окон");
            let expected = class.strip_prefix("Ending_").unwrap();
            assert_eq!(g.flags.now_ending_name.as_deref(), Some(expected), "{class}");
        }
    }

    #[test]
    fn flatten_follows_calls() {        let s = EndingScripts::new();
        let seikai = s.flatten("Ending_Normal", "Seikai", &[]);
        assert!(seikai.contains(&Cue::Jine("Ending_Normal_JINE005".into())));
        assert!(seikai.contains(&Cue::Tweet { id: "Ending_Normal_ChoutenTweet004".into(), kuso: vec![] }), "через hibi → hutuutumannai");
        assert!(seikai.contains(&Cue::Achievement("Ending_Normal".into())), "заканчивается BlockedByeBye");
        assert_eq!(seikai.last(), Some(&Cue::End));
        // стоп-вызовы остаются вызовами
        let stopped = s.flatten("Ending_Normal", "Seikai", &["hibi"]);
        assert_eq!(stopped.last(), Some(&Cue::Call("hibi".into())));
    }

    #[test]
    fn stop_cues_keep_bgm_and_stop_all_apart() {
        let s = EndingScripts::new();
        // `Ending_Ideon.startEvent`: `StopBgm()` — останавливается только музыка
        assert!(s.method("Ending_Ideon", "startEvent").contains(&Cue::StopAudio));
        // `Ending_Needy.DieByNeedyEvent` и `Ending_Sucide_haishin`: `StopAll()` — и музыка, и эффекты
        assert!(s.method("Ending_Needy", "DieByNeedyEvent").contains(&Cue::StopAll));
        assert!(s.method("Ending_Sucide_haishin", "StartScenario").contains(&Cue::StopAll));
        assert!(s.method("Ending_Needy", "OnStartNeedyEnd").contains(&Cue::StopAudio));
        // после StopAll в той же ветке ставится новая дорожка, а не тишина
        let die = s.method("Ending_Needy", "DieByNeedyEvent");
        assert!(!die.iter().any(|c| matches!(c, Cue::Bgm { .. })), "в DieByNeedyEvent музыка не возвращается");
    }

    /// Клик по уведомлению «Maturo» — наступает ночь.
    fn click_maturo(g: &mut Game) {
        let id = g.notifications.list().iter().find(|n| n.kind == crate::notifications::Kind::Maturo).expect("Maturo").id;
        let mut notes = std::mem::take(&mut g.notifications);
        notes.click(id, g);
        g.notifications = notes;
    }

    fn drain(p: &mut Playback, g: &mut Game) -> Vec<Cue> {
        let mut out = vec![];
        while let Some(c) = p.next(g, &mut |_| 0) {
            let stop = matches!(c, Cue::WaitNight | Cue::Prompt(_));
            out.push(c);
            if stop {
                break;
            }
        }
        out
    }

    #[test]
    fn normal_good_route() {
        let mut g = Game::new();
        g.trauma = Some(2);
        let mut p = Playback::start("Ending_Normal").unwrap();
        let a = drain(&mut p, &mut g);
        assert_eq!(a.last(), Some(&Cue::WaitNight));
        // пока ночь не наступила (уведомление не нажато) — ничего не играет
        g.status.set(StatusType::DayPart, 1);
        assert!(p.next(&mut g, &mut |_| 0).is_none());
        click_maturo(&mut g);
        assert_eq!(g.status.get(StatusType::DayPart), 3);
        assert!(g.flags.now_ending && g.flags.now_ending_name.as_deref() == Some("Normal"));
        assert_eq!(a.iter().filter(|c| matches!(c, Cue::Jine(_))).count(), 3);
        let b = drain(&mut p, &mut g);
        assert!(b.contains(&Cue::Tweet { id: "Ending_Normal_ChoutenTweet003".into(), kuso: vec![] }));
        let Some(Cue::Prompt(opts)) = b.last().cloned() else { panic!("{b:?}") };
        assert_eq!(opts.len(), 5);
        assert!(p.awaiting_choice().is_some());
        assert!(p.next(&mut g, &mut |_| 0).is_none(), "пока не ответили — стоп");
        assert!(!p.choose(&g, 9));
        assert!(p.choose(&g, 1)); // травма 2 -> индекс 1
        let c = drain(&mut p, &mut g);
        assert!(c.contains(&Cue::Jine("Ending_Normal_JINE005".into())));
        assert_eq!(g.achievements, vec!["Ending_Normal".to_string()]);
        assert!(p.finished());
    }

    #[test]
    fn normal_wrong_answer_and_no_trauma() {
        let mut g = Game::new();
        g.trauma = Some(2);
        let mut p = Playback::start("Ending_Normal").unwrap();
        drain(&mut p, &mut g);
        click_maturo(&mut g);
        drain(&mut p, &mut g);
        assert!(p.choose(&g, 0));
        let c = drain(&mut p, &mut g);
        assert!(!c.contains(&Cue::Jine("Ending_Normal_JINE005".into())), "плохая развязка без хорошей сцены");
        assert!(c.contains(&Cue::Shader("Noisy".into())));
        assert!(g.achievements.contains(&"Ending_Normal".to_string()));
        // травму не спрашивали — сразу блокировка, без вопроса
        let mut g2 = Game::new();
        let mut p2 = Playback::start("Ending_Normal").unwrap();
        drain(&mut p2, &mut g2);
        click_maturo(&mut g2);
        let b = drain(&mut p2, &mut g2);
        assert!(p2.awaiting_choice().is_none());
        assert!(b.contains(&Cue::Shader("Noisy".into())) && b.last() == Some(&Cue::End));
    }

    fn run_to_night(p: &mut Playback, g: &mut Game) -> Vec<Cue> {
        let mut out = vec![];
        loop {
            match p.next(g, &mut |_| 0) {
                Some(Cue::WaitNight) => {
                    out.push(Cue::WaitNight);
                    break;
                }
                Some(c) => out.push(c),
                None => break,
            }
        }
        out
    }

    fn run_all(p: &mut Playback, g: &mut Game) -> Vec<Cue> {
        let mut out = vec![];
        let mut n = 0;
        while let Some(c) = p.next(g, &mut |_| 0) {
            out.push(c);
            n += 1;
            assert!(n < 2000);
        }
        out
    }

    #[test]
    fn happy_first_time_goes_straight_to_the_last_stream() {
        let mut g = Game::new();
        let mut p = Playback::start_with("Ending_Happy", PlayCtx { happy_seen: false, internet_ok: false }).unwrap();
        let a = run_to_night(&mut p, &mut g);
        assert_eq!(a.iter().filter(|c| matches!(c, Cue::Jine(_))).count(), 6);
        assert!(a.contains(&Cue::Bgm { id: "BGM_event_happy".into(), looped: true }));
        assert!(!g.flags.now_ending, "до ночи концовка ещё не началась");
        assert!(p.next(&mut g, &mut |_| 0).is_none(), "ждём ночь");
        click_maturo(&mut g);
        run_all(&mut p, &mut g);
        // первый просмотр: интернет не проверяется, даже если его нет
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Happy"));
        assert_eq!(p.take_events(), vec!["Action_HaishinStart".to_string()]);
        assert!(p.finished());
    }

    #[test]
    fn happy_repeat_depends_on_internet() {
        for (online, ending, events) in [(true, Some("Happy"), vec!["Action_HaishinStart"]), (false, None, vec!["Ending_NetShut"])] {
            let mut g = Game::new();
            let mut p = Playback::start_with("Ending_Happy", PlayCtx { happy_seen: true, internet_ok: online }).unwrap();
            run_to_night(&mut p, &mut g);
            click_maturo(&mut g);
            run_all(&mut p, &mut g);
            assert_eq!(g.flags.now_ending_name.as_deref(), ending, "online={online}");
            assert_eq!(p.take_events(), events);
        }
    }

    #[test]
    fn endings_call_years_pass_with_back_flag() {
        let s = EndingScripts::new();
        for (class, method) in [("Ending_Yarisute", "eventContinue2"), ("Ending_Work", "startEvent"), ("Ending_Normal", "hibi")] {
            assert!(s.method(class, method).contains(&Cue::YearsPass { back: true }), "{class}.{method}");
        }
        // `Ending_Yami_AfterHaishin`: `yearsPass(isBackObi: false)`
        assert!(s.method("Ending_Yami_AfterHaishin", "startEvent").contains(&Cue::YearsPass { back: false }));
    }

    #[test]
    fn yarisute_two_replies_then_years_pass_and_tweets() {
        let mut g = Game::new();
        g.windows.new_window("Webcam", false);
        g.windows.new_window("Jine", false);
        let mut p = Playback::start("Ending_Yarisute").unwrap();
        let a = run_to_night(&mut p, &mut g);
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Yarisute"));
        assert_eq!(a.iter().filter(|c| matches!(c, Cue::Jine(_))).count(), 3);
        click_maturo(&mut g);
        // первая реплика игрока
        let mut prompts = vec![];
        let mut lines = vec![];
        let mut all = vec![];
        let mut n = 0;
        loop {
            match p.next(&mut g, &mut |_| 0) {
                Some(Cue::Prompt(o)) => {
                    prompts.push(o);
                    assert!(p.choose(&g, 0));
                }
                Some(Cue::Jine(j)) => lines.push(j),
                Some(c) => all.push(c),
                None => break,
            }
            n += 1;
            assert!(n < 500);
        }
        assert_eq!(prompts, vec![vec!["Ending_Yarisute_LINE005_pi".to_string()], vec!["Ending_Yarisute_LINE006_pi".to_string()]]);
        assert_eq!(lines.len(), 7); // LINE001..LINE007
        assert!(all.contains(&Cue::CloseAll) && all.contains(&Cue::TimePassing(2)));
        assert!(g.windows.is_app_open("Poketter"), "окна закрыты, потом открыт Poketter");
        assert!(g.windows.get("Webcam").is_none() && g.windows.get("Jine").is_none());
        assert_eq!(all.iter().filter(|c| matches!(c, Cue::Tweet { .. })).count(), 19);
        assert_eq!(g.achievements, vec!["Ending_Yarisute".to_string()]);
        assert!(p.finished());
        // timePassing(2) из DayPart=3 → наступает утро (DayPart=4); утреннее событие выпало (roll=0 → jinsei0),
        // поэтому «завтра» станет уведомлением позже, а не событием сразу
        assert_eq!(g.status.get(StatusType::DayPart), 4);
        assert_eq!(p.take_events(), vec!["Event_jinsei0".to_string()]);
        assert!(g.pending_day_notifier);
    }

    #[test]
    fn ideon_randomizes_stats_and_unknown_class() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Ideon").unwrap();
        let mut seq = 0u32;
        let mut n = 0;
        while let Some(_c) = p.next(&mut g, &mut |m| { seq += 7; seq % m.max(1) }) {
            n += 1;
            assert!(n < 500);
        }
        assert!(g.flags.now_ending_name.as_deref() == Some("Ideon"));
        assert!(g.status.get(StatusType::Follower) >= 1);
        assert!(g.status.get(StatusType::Follower) != 1);
        assert!((1..100).contains(&g.status.get(StatusType::Love)));
        assert!(Playback::start("Ending_Nope").is_none());
    }

    #[test]
    fn every_script_class_plays_to_completion() {
        let s = EndingScripts::new();
        for class in s.classes() {
            if s.method(class, "startEvent").is_empty() {
                continue;
            }
            let mut g = Game::new();
            g.trauma = Some(1);
            let mut p = Playback::start(class).unwrap();
            let mut steps = 0;
            loop {
                match p.next(&mut g, &mut |_| 0) {
                    Some(Cue::WaitNight) => click_maturo(&mut g),
                    Some(Cue::Prompt(_)) => {
                        p.choose(&g, 0);
                    }
                    Some(_) => {}
                    None => break,
                }
                steps += 1;
                assert!(steps < 5000, "{class} зациклился");
            }
        }
    }

    #[test]
    fn meta_playback_stops_at_start_cast() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Meta").unwrap();
        let mut saw_call = false;
        let mut n = 0;
        while let Some(c) = p.next(&mut g, &mut |_| 0) {
            if c == Cue::Call("startCast".into()) {
                saw_call = true;
                break;
            }
            assert!(c != Cue::Achievement("Ending_Meta".into()), "до сцены достижение не выдаётся");
            n += 1;
            assert!(n < 100);
        }
        assert!(saw_call, "Playback останавливается на `startCast`");
    }

    #[test]
    fn meta_scene_reaches_call_ending_with_source_lines() {
        let table = master::ten_comment();
        let lang = crate::stream::Lang::Jp;
        let talk = |id: &str| crate::stream::talk(&table, id, lang).unwrap_or(id).to_string();
        let mut m = MetaScene::new_with_lang(lang);
        let mut spoken = vec![];
        let mut buttons = vec![];
        let mut clicks = 0;
        let mut frames = 0;
        loop {
            m.tick(0.05);
            // `Speak`: печать 0.3 с/символ + MIDDLE; кнопки ждут клика
            if let (Some(a), Some(b)) = (m.label1.clone(), m.label2.clone()) {
                assert!(m.waiting_click, "с двумя кнопками сцена ждёт клик");
                buttons.push((a, b));
                assert!(m.click(1), "клик по видимой кнопке");
                clicks += 1;
            } else if m.waiting_click {
                buttons.push((m.label1.clone().unwrap_or_default(), String::new()));
                assert!(m.click(1));
                clicks += 1;
            } else if m.typing {
                // пока строка печатается, кнопки не показаны
            }
            if m.typing { spoken.push(m.line.clone()); }
            if m.finished {
                break;
            }
            frames += 1;
            assert!(frames < 100_000, "сцена не дошла до CallEnding");
        }
        assert_eq!(clicks, 3, "три выбора: 006_pi → 011_pi → 014_pi/015_pi");
        assert!(m.ending && m.finished);
        assert!(!m.body && m.hand, "в конце `_tenbody` скрыт, `EndingCover/meta` показан");
        let expected = [
            "Ending_Meta_Comment001", "Ending_Meta_Comment002", "Ending_Meta_Comment003", "Ending_Meta005",
            "Ending_Meta007", "Ending_Meta008", "Ending_Meta009", "Ending_Meta010",
            "Ending_Meta012", "Ending_Meta013", "Ending_Meta016", "Ending_Meta_Comment004", "Ending_Meta_Comment005",
        ];
        for id in expected {
            let line = talk(id);
            assert!(spoken.contains(&line), "реплика {id} не прозвучала");
        }
        assert!(buttons.iter().any(|(a, _)| a == &talk("Ending_Meta006_pi")));
        assert!(buttons.iter().any(|(a, _)| a == &talk("Ending_Meta011_pi")));
        assert!(buttons.iter().any(|(a, b)| a == &talk("Ending_Meta014_pi") && b == &talk("Ending_Meta015_pi")));
    }

    #[test]
    fn meta_scene_letters_follow_dotext_speed() {
        let mut m = MetaScene::new_with_lang(crate::stream::Lang::Jp);
        m.tick(1.0 / 60.0);
        let first = m.line.clone();
        assert!(!first.is_empty());
        // 0.3 с/символ: через 0.6 с видны два символа
        m.tick(0.6);
        assert_eq!(m.visible_text().chars().count(), 2);
        // `skip` дорисовывает строку и отпускает паузу MIDDLE, затем начинается следующая реплика
        m.skip();
        assert_ne!(m.line, first);
        assert_eq!(m.visible_text().chars().count(), 0, "новая строка печатается с нуля");
    }
}
