use crate::game::Game;
use crate::status::StatusType;
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};

const SCRIPTS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/ending_scripts.json"));

const IDEON_COMPACT: [&str; 7] = [
    "Ideon_taiki",
    "KeijibanMini",
    "Ideon_hutaba",
    "Ideon_nico",
    "Ideon_news",
    "Ideon_Insta",
    "Ideon_wiki",
];

const IDEON_TAG: &str = "ideon";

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
    alpha: Option<String>,
    alpha_level: Option<i32>,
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

    poem: Option<String>,

    poem_clean: bool,

    jine_raw: Option<String>,
    jine_raw_count: Option<u32>,
    end: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Jine(String),
    Tweet {
        id: String,
        kuso: Vec<String>,
    },
    Bgm {
        id: String,
        looped: bool,
    },

    StopAudio,

    StopAll,

    StopSe(String),
    Se(String),

    Wait(u32),
    Shader(String),
    Window(String),
    Close(String),

    Prompt(Vec<String>),
    Achievement(String),
    NowEnding(String),
    Alpha(String),
    AlphaLevel(i32),
    Anim(String),
    SetStat {
        stat: String,
        range: Option<(i32, i32)>,
        value: Option<i32>,
    },
    Call(String),

    WaitNight,

    Maturo,

    CloseAll,

    TimePassing(i32),

    QueueEvent(String),

    YearsPass {
        back: bool,
    },

    Poem(String),

    PoemClean,

    JineRaw {
        id: String,
        count: u32,
    },
    Maximize(String),
    HideGirl,
    BlockPoketter,
    DeletePoketter,
    LoveOut,
    Osimai,
    ShaderWeight(f32),
    AnmakuWeight(f32),
    Panel(&'static str, &'static str),
    HomingTip(&'static str),
    ReturnToBios,
    End,
}

fn cue_of(r: Raw) -> Option<Cue> {
    Some(if let Some(j) = r.jine {
        Cue::Jine(j)
    } else if let Some(t) = r.tweet {
        Cue::Tweet {
            id: t,
            kuso: r.kuso.unwrap_or_default(),
        }
    } else if let Some(b) = r.bgm {
        Cue::Bgm {
            id: b,
            looped: r.looped,
        }
    } else if r.stop_all {
        Cue::StopAll
    } else if r.stop_audio {
        Cue::StopAudio
    } else if let Some(s) = r.stop_se {
        Cue::StopSe(s)
    } else if let Some(s) = r.se {
        Cue::Se(s)
    } else if let Some(w) = r.wait {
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
    } else if let Some(alpha) = r.alpha {
        Cue::Alpha(alpha)
    } else if let Some(level) = r.alpha_level {
        Cue::AlphaLevel(level)
    } else if let Some(a) = r.anim {
        Cue::Anim(a)
    } else if let Some(st) = r.set_stat {
        Cue::SetStat {
            stat: st,
            range: r.range.filter(|v| v.len() == 2).map(|v| (v[0], v[1])),
            value: r.value,
        }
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
        Cue::JineRaw {
            id: j,
            count: r.jine_raw_count.unwrap_or(1),
        }
    } else if r.end {
        Cue::End
    } else {
        return None;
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
        self.raw
            .get(class)
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }

    pub fn method(&self, class: &str, method: &str) -> Vec<Cue> {
        self.raw
            .get(class)
            .and_then(|m| m.get(method))
            .map(|v| v.iter().cloned().filter_map(cue_of).collect())
            .unwrap_or_default()
    }

    pub fn flatten(&self, class: &str, method: &str, stops: &[&str]) -> Vec<Cue> {
        self.flatten_depth(class, method, stops, 0)
    }

    fn playback_cues(&self, class: &str, method: &str, stops: &[&str]) -> Vec<Cue> {
        let raw = self.flatten(class, method, stops);
        if !matches!(
            class,
            "Ending_Normal"
                | "Ending_Bad"
                | "Ending_Sukisuki"
                | "Ending_Yarisute"
                | "Ending_Work"
                | "Ending_Stressful"
                | "Ending_Lust"
        ) {
            return raw;
        }
        let mut out = Vec::new();
        let mut messages = 0;
        for cue in raw {
            match (class, &cue) {
                ("Ending_Bad", Cue::Window(app)) if app == "Poketter" => out.push(Cue::HideGirl),
                ("Ending_Normal" | "Ending_Bad" | "Ending_Stressful", Cue::Shader(s)) if s == "None" => {
                    out.push(if class == "Ending_Stressful" {
                        Cue::DeletePoketter
                    } else {
                        Cue::BlockPoketter
                    });
                    out.push(cue);
                    if class == "Ending_Bad" {
                        out.push(Cue::Jine("Ending_Work_Last".into()));
                    }
                    continue;
                }
                ("Ending_Normal" | "Ending_Bad" | "Ending_Stressful", Cue::Achievement(id)) if id == class => {
                    out.extend([cue, Cue::Osimai, Cue::End]);
                    break;
                }
                ("Ending_Normal", Cue::Tweet { id, .. }) if id == "Ending_Normal_001" => {
                    out.push(Cue::AnmakuWeight(0.2))
                }
                ("Ending_Normal", Cue::Tweet { id, .. }) if id == "Ending_Normal_002" => {
                    out.push(Cue::AnmakuWeight(0.3))
                }
                ("Ending_Normal", Cue::Wait(_))
                    if matches!(
                        out.last(),
                        Some(Cue::Tweet { id, .. }) if id == "Ending_Normal_002"
                    ) =>
                {
                    out.extend([cue, Cue::AnmakuWeight(0.4)]);
                    continue;
                }
                ("Ending_Normal", Cue::Bgm { id, .. }) if id == "BGM_endng_normal" => {
                    out.extend([cue, Cue::AnmakuWeight(0.0), Cue::Panel("Body", "in")]);
                    continue;
                }
                ("Ending_Normal", Cue::Wait(_)) if matches!(out.last(), Some(Cue::Panel("Body", "in"))) => {
                    out.extend([cue, Cue::Panel("Body", "win")]);
                    continue;
                }
                ("Ending_Lust", Cue::Window(app)) if app == "AsobuLust" => {
                    out.push(Cue::HomingTip("Tooltip_yaru"));
                }
                ("Ending_Lust", Cue::Shader(kind)) if kind == "Otona" => {
                    out.extend([cue, Cue::Panel("Porori", "in")]);
                    continue;
                }
                ("Ending_Sukisuki", Cue::Jine(_)) => {
                    messages += 1;
                    out.push(cue);
                    if messages == 4 {
                        out.push(Cue::LoveOut);
                    }
                    continue;
                }
                ("Ending_Sukisuki", Cue::Achievement(_)) => {
                    out.extend([cue, Cue::Osimai]);
                    for _ in 0..100 {
                        out.extend([Cue::Jine("JINE_Ending_Sukisuki002".into()), Cue::Wait(300)]);
                    }
                    out.push(Cue::End);
                    break;
                }
                ("Ending_Yarisute", Cue::Shader(s)) if s == "Bleeding" => {
                    out.extend([cue, Cue::ShaderWeight(0.02)]);
                    continue;
                }
                ("Ending_Yarisute", Cue::Bgm { id, .. }) if id == "BGM_event_yami" => out.push(Cue::ShaderWeight(0.3)),
                ("Ending_Yarisute", Cue::Tweet { id, .. }) if id == "Ending_Yarisute_Tweet014" => {
                    out.push(Cue::Panel("Chainsaw", "in"));
                }
                ("Ending_Yarisute", Cue::Wait(_))
                    if matches!(out.as_slice(),
                    [.., Cue::Tweet { id, .. }, Cue::Wait(_)] if id == "Ending_Yarisute_Tweet019") =>
                {
                    out.push(Cue::Panel("Chainsaw", "win"));
                }
                ("Ending_Yarisute", Cue::Achievement(_)) => {
                    out.extend([cue, Cue::Osimai]);
                    continue;
                }
                ("Ending_Work", Cue::Prompt(opts))
                    if opts.first().is_some_and(|id| id == "Ending_Futaride_JINE005_Option007") =>
                {
                    out.push(cue);
                    break;
                }
                _ => {}
            }
            out.push(cue);
        }
        out
    }

    fn flatten_depth(&self, class: &str, method: &str, stops: &[&str], depth: usize) -> Vec<Cue> {
        const OPAQUE_CALLS: [&str; 1] = ["PopWindows"];
        let mut out = vec![];
        for c in self.method(class, method) {
            match c {
                Cue::Call(m)
                    if !stops.contains(&m.as_str())
                        && !OPAQUE_CALLS.contains(&m.as_str())
                        && depth < 16
                        && self.raw.get(class).is_some_and(|x| x.contains_key(&m)) =>
                {
                    out.extend(self.flatten_depth(class, &m, stops, depth + 1));
                }
                other => out.push(other),
            }
        }
        out
    }
}

pub fn apply(g: &mut Game, cue: &Cue, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
    let mut events = vec![];
    match cue {
        Cue::Osimai => {
            g.windows.new_window("EndingDialog", true);
            g.windows.uncloseable("EndingDialog");
        }
        Cue::Alpha(alpha) => g.flags.alpha = Some(alpha.clone()),
        Cue::AlphaLevel(level) => g.flags.alpha_level = *level,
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
            if matches!(
                app.as_str(),
                "EndingDialog" | "App_Ending_Netshut" | "App_Ending_Grand" | "LiveDark"
            ) {
                g.windows.uncloseable(app);
            }
            if matches!(app.as_str(), "App_Ending_Netshut" | "App_Ending_Grand") {
                g.windows.unmovable(app);
            }
        }
        Cue::Maximize(app) => g.windows.maximize(app),
        Cue::Close(app) => g.windows.close_app(app),
        Cue::CloseAll => g.windows.clean_all(),
        Cue::TimePassing(n) => events.extend(g.time_passing(*n, roll)),
        Cue::QueueEvent(e) => events.push(e.clone()),
        Cue::Achievement(a) => {
            if !g.achievements.contains(a) {
                g.achievements.push(a.clone());
            }
        }

        Cue::Call(m) if m == "GenerateWindowOutOfScreen" => {
            for app in IDEON_COMPACT {
                if g.windows
                    .new_window_compact_tagged(app, IDEON_TAG, false, false)
                    .is_some()
                {
                    if app == "Ideon_taiki" {
                        g.windows.uncloseable(app);
                    }
                    g.windows.move_tagged(app, IDEON_TAG, 2000.0, 2000.0);
                }
            }
        }

        Cue::Call(m) if m == "PopWindows" => {
            for app in IDEON_COMPACT {
                g.windows.reveal_compact(app, IDEON_TAG, 2000.0);
            }
        }
        _ => {}
    }
    events
}

pub struct Playback {
    ideon_start: Option<f64>,
    scripts: EndingScripts,
    class: String,
    queue: VecDeque<Cue>,
    kind: Kind,
    awaiting: Option<Vec<String>>,
    waiting_night: bool,
    ctx: PlayCtx,
    emitted: Vec<String>,

    seen_achievements: std::collections::HashSet<String>,
}

impl Playback {
    pub fn needs_happy_probe(&self, g: &Game) -> bool {
        self.kind == Kind::Happy && self.ctx.happy_seen && self.waiting_night && g.status.get(StatusType::DayPart) == 3
    }

    pub fn set_online(&mut self, online: bool) {
        self.ctx.internet_ok = online;
    }

    pub fn lust_step(g: &Game) -> Option<Self> {
        if g.flags.now_ending_name.as_deref() != Some("Lust")
            || !g.windows.is_app_open("AsobuLust")
            || g.windows.is_app_open("EndingDialog")
        {
            return None;
        }
        let count = g.status.get(StatusType::MadeLoveCounter);
        let mut p = Self::start("Ending_Lust")?;
        p.queue.clear();
        if count > 8 {
            p.queue.push_back(Cue::Achievement("Ending_Lust".into()));
            p.queue.push_back(Cue::Osimai);
        }
        if count == 7 {
            p.queue.push_back(Cue::Anim("stream_ame_out_e".into()));
            p.queue.push_back(Cue::Wait(4000));
        }
        p.queue.push_back(Cue::Anim("stream_ame_h_heart".into()));
        for _ in 0..8 {
            p.queue
                .extend([Cue::Wait(200), Cue::Se("SE_piyo".into()), Cue::Wait(200)]);
        }
        p.queue.push_back(Cue::Wait(3400));
        p.queue.push_back(Cue::SetStat {
            stat: "MadeLoveCounter".into(),
            range: None,
            value: Some(count + 1),
        });
        p.queue
            .extend([Cue::Panel("Porori", "win"), Cue::HomingTip("Tooltip_yaru")]);
        Some(p)
    }

    pub fn needy_finale(alive: bool) -> Self {
        let mut p = Self::start("Ending_Needy").expect("Needy script");
        p.queue = if alive {
            VecDeque::from([
                Cue::Wait(12600),
                Cue::Close("Webcam".into()),
                Cue::Tweet {
                    id: "Ending_Kyouizon_ChoutenTweet001".into(),
                    kuso: vec![],
                },
                Cue::Tweet {
                    id: "Ending_Kyouizon_AmechanTweet001".into(),
                    kuso: vec![],
                },
                Cue::Window("Poketter".into()),
                Cue::Maximize("Poketter".into()),
                Cue::Wait(3400),
                Cue::Achievement("Ending_Needy".into()),
                Cue::Window("EndingDialog".into()),
            ])
        } else {
            p.scripts.method("Ending_Needy", "DieByNeedyEvent").into()
        };
        p
    }

    pub fn start_ideon_flash(&mut self, now: f64) {
        self.ideon_start = Some(now);
    }

    pub fn ideon_flash(&self, g: &mut Game, now: f64, roll: &mut dyn FnMut(u32) -> u32) -> Option<f32> {
        let elapsed = now - self.ideon_start?;
        if !(0.0..9.0).contains(&elapsed) {
            return None;
        }
        for (ty, range) in [
            (StatusType::Follower, 9_999_998),
            (StatusType::Stress, 99),
            (StatusType::Love, 99),
            (StatusType::Yami, 99),
        ] {
            g.status.set(ty, 1 + roll(range) as i32);
        }
        Some(((elapsed - 2.0).max(0.0) * 10.0) as f32)
    }

    pub fn class(&self) -> &str {
        &self.class
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlayCtx {
    pub happy_seen: bool,

    pub internet_ok: bool,
}

impl Default for PlayCtx {
    fn default() -> Self {
        Self {
            happy_seen: false,
            internet_ok: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Simple,

    Normal,

    Happy,

    Meta,
}

impl Playback {
    pub fn start(class: &str) -> Option<Self> {
        Self::start_with(class, PlayCtx::default())
    }

    pub fn start_with(class: &str, ctx: PlayCtx) -> Option<Self> {
        Self::start_localized(class, ctx, crate::settings::current_lang())
    }

    fn start_localized(class: &str, ctx: PlayCtx, lang: crate::stream::Lang) -> Option<Self> {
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

            Kind::Meta => &["startCast"],
            Kind::Simple => &[],
        };
        let mut queue = VecDeque::new();
        for cue in scripts.playback_cues(class, "startEvent", stops) {
            if matches!(cue, Cue::End) {
                let completed_day = class
                    .strip_prefix("Ending_Completed_Day")
                    .and_then(|n| n.parse::<u8>().ok());
                if class == "Ending_Completed" || matches!(completed_day, Some(2..=21 | 23..=29)) {
                    queue.push_back(Cue::QueueEvent("DayPassing".into()));
                }
                if class == "Ending_Ideon_afterHaishin" {
                    queue.push_back(Cue::Osimai);
                }
            }
            if class == "Ending_Yami_AfterHaishin" && matches!(&cue, Cue::Achievement(id) if id == "Ending_Yami") {
                queue.push_back(Cue::Osimai);
            }
            if class == "Ending_Av" {
                if matches!(&cue, Cue::Se(id) if id == "SE_zugyaaaann") {
                    queue.extend([cue, Cue::HideGirl]);
                    continue;
                }
                if let Cue::Tweet { id, .. } = &cue {
                    use crate::stream::Lang::*;
                    let suffix = match lang {
                        Jp => "",
                        En => "_en",
                        Ru => "_ru",
                        Cn => "_cn",
                        Tw => "_tch",
                        Ko => "_ko",
                        Vn => "_vn",
                        Fr => "_fr",
                        It => "_it",
                        Ge => "_ge",
                        Sp => "_sp",
                    };
                    if id.strip_prefix("Ending_AV_Tweet001") != Some(suffix) {
                        continue;
                    }
                }
            }
            if matches!(
                class,
                "Ending_Healthy" | "Ending_Ntr_AfterHaishin" | "Ending_Av" | "Ending_Jikka"
            ) && matches!(cue, Cue::End)
            {
                queue.push_back(Cue::Window("EndingDialog".into()));
            }
            if class == "Ending_NetShut" && matches!(&cue, Cue::Achievement(id) if id == class) {
                queue.push_back(cue);
                queue.push_back(Cue::Window("EndingDialog".into()));
                continue;
            }
            if class == "Ending_Megaten" && matches!(cue, Cue::Wait(_)) && matches!(queue.back(), Some(Cue::Wait(_))) {
                queue.push_back(Cue::Maximize("Webcam".into()));
            }
            if class == "Ending_Megaten" {
                if matches!(cue, Cue::End) {
                    queue.push_back(Cue::ReturnToBios);
                }
                if let Cue::JineRaw { id, count } = &cue {
                    for _ in 1..*count {
                        queue.push_back(Cue::JineRaw {
                            id: id.clone(),
                            count: 1,
                        });
                        queue.push_back(Cue::Wait(30));
                    }
                    queue.push_back(Cue::JineRaw {
                        id: id.clone(),
                        count: 1,
                    });
                    continue;
                }
            }
            queue.push_back(cue);
        }
        Some(Self {
            ideon_start: None,
            scripts,
            class: class.to_string(),
            queue,
            kind,
            awaiting: None,
            waiting_night: false,
            ctx,
            emitted: vec![],
            seen_achievements: Default::default(),
        })
    }

    pub fn finished(&self) -> bool {
        self.queue.is_empty() && self.awaiting.is_none()
    }

    pub fn awaiting_choice(&self) -> Option<&[String]> {
        self.awaiting.as_deref()
    }

    pub fn take_events(&mut self) -> Vec<String> {
        std::mem::take(&mut self.emitted)
    }

    pub fn next(&mut self, g: &mut Game, roll: &mut dyn FnMut(u32) -> u32) -> Option<Cue> {
        if self.awaiting.is_some() {
            return None;
        }
        if self.waiting_night {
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
                let method = if !self.ctx.happy_seen || self.ctx.internet_ok {
                    "GoHappy"
                } else {
                    "GoNetshut"
                };
                for c in self.scripts.flatten(&self.class, method, &[]).into_iter().rev() {
                    self.queue.push_front(c);
                }
                return self.next(g, roll);
            }
            Cue::Call(m) if self.kind == Kind::Normal && m == "OnLonglineAsync" => {
                match g.trauma {
                    None => {
                        for c in self
                            .scripts
                            .playback_cues(&self.class, "BlockedByeBye", &[])
                            .into_iter()
                            .rev()
                        {
                            self.queue.push_front(c);
                        }
                    }
                    Some(_) => {
                        let opts: Vec<String> =
                            (1..=5).map(|i| format!("Ending_Normal_JINE004_Option{i:03}")).collect();
                        self.queue.push_front(Cue::Prompt(opts));
                        for c in [
                            Cue::Jine("Ending_Normal_JINE004".into()),
                            Cue::Jine("Ending_Normal_JINE003".into()),
                            Cue::Wait(2200),
                        ] {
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
        match (&*self.class, &cue) {
            ("Ending_Happy_AfterHaishin", Cue::Window(app)) if app == "Poketter" => g.windows.maximize(app),
            ("Ending_Happy_AfterHaishin", Cue::End) => {
                let text = crate::scene::sys_text("Ending_Happy_System001").unwrap_or_default();
                g.notifications.add_uraura(&text);
            }
            (
                "Ending_Bad" | "Ending_Normal" | "Ending_Work" | "Ending_Sukisuki" | "Ending_Yarisute" | "Ending_Ideon",
                Cue::NowEnding(_),
            ) => {
                g.shortcuts_enabled = false;
            }
            ("Ending_Normal", Cue::Window(app)) if app == "Poketter" => g.windows.uncloseable(app),
            ("Ending_Work", Cue::Window(app)) if app == "Jine" => {
                if let Some(w) = g.windows.get(app) {
                    g.windows.move_window(app, -w.x, -w.y);
                }
                g.windows.uncloseable(app);
            }
            ("Ending_Lust", Cue::NowEnding(_)) => {
                g.commands_enabled = false;
                g.shortcuts_enabled = false;
            }
            ("Ending_Lust", Cue::Window(app)) if app == "AsobuLust" => g.windows.uncloseable(app),
            ("Ending_Yami" | "Ending_Stressful", Cue::NowEnding(_)) => g.shortcuts_enabled = false,
            ("Ending_Yami_AfterHaishin", Cue::Window(app)) if app == "Keijiban" => {
                g.windows.maximize(app);
                g.windows.uncloseable(app);
            }
            (
                "Ending_Healthy" | "Ending_Ntr_AfterHaishin" | "Ending_Yarisute" | "Ending_Stressful",
                Cue::Window(app),
            ) if app == "Poketter" => {
                g.windows.maximize(app);
                g.windows.uncloseable(app);
            }
            ("Ending_Av", Cue::Window(app)) if app == "Result" => g.windows.uncloseable(app),
            ("Ending_Av", Cue::Se(sound)) if sound == "SE_wow" => g.status.update(StatusType::Follower, 50_000),
            ("Ending_Av" | "Ending_Jikka" | "Ending_Healthy" | "Ending_Ntr", Cue::NowEnding(_)) => {
                g.shortcuts_enabled = false
            }
            _ => {}
        }
        self.emitted.extend(ev);
        Some(cue)
    }

    pub fn choose(&mut self, g: &Game, idx: usize) -> bool {
        let Some(opts) = self.awaiting.take() else { return false };
        if idx >= opts.len() {
            self.awaiting = Some(opts);
            return false;
        }
        if self.class == "Ending_Work" && opts.first().is_some_and(|id| id == "Ending_Futaride_JINE005_Option007") {
            let early = opts[idx] == "Ending_Futaride_JINE005_Option009";
            self.queue = VecDeque::from([
                Cue::Wait(6000),
                Cue::Jine("Ending_Work_Last".into()),
                Cue::Bgm {
                    id: "BGM_ending_kenjo".into(),
                    looped: early,
                },
            ]);
            let award = Cue::Achievement(self.class.clone());
            let wait = Cue::Wait(6000);
            self.queue.extend(if early { [award, wait] } else { [wait, award] });
            self.queue.push_back(Cue::Osimai);
            return true;
        }
        if self.kind != Kind::Normal {
            return true;
        }
        let answer = g.trauma.map(|t| (t - 1) as usize);
        let method = if Some(idx) == answer { "Seikai" } else { "BlockedByeBye" };
        for c in self.scripts.playback_cues(&self.class, method, &[]).into_iter().rev() {
            self.queue.push_front(c);
        }
        true
    }
}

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

    pub body: bool,

    pub hand: bool,
    pub waiting_click: bool,

    pub ending: bool,

    pub finished: bool,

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

        for id in [
            "Ending_Meta_Comment001",
            "Ending_Meta_Comment002",
            "Ending_Meta_Comment003",
            "Ending_Meta005",
        ] {
            queue.push_back(MetaStep::Speak(t(id)));
        }
        queue.push_back(MetaStep::Button1(t("Ending_Meta006_pi")));
        queue.push_back(MetaStep::WaitClick);

        for id in ["Ending_Meta007", "Ending_Meta008", "Ending_Meta009", "Ending_Meta010"] {
            queue.push_back(MetaStep::Speak(t(id)));
        }
        queue.push_back(MetaStep::Button1(t("Ending_Meta011_pi")));
        queue.push_back(MetaStep::WaitClick);

        queue.push_back(MetaStep::Speak(t("Ending_Meta012")));
        queue.push_back(MetaStep::Speak(t("Ending_Meta013")));
        queue.push_back(MetaStep::Button1(t("Ending_Meta014_pi")));
        queue.push_back(MetaStep::Button2(t("Ending_Meta015_pi")));
        queue.push_back(MetaStep::WaitClick);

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

    pub fn visible_text(&self) -> String {
        self.line.chars().take(self.shown).collect()
    }

    pub fn buttons(&self) -> (Option<&str>, Option<&str>) {
        (self.label1.as_deref(), self.label2.as_deref())
    }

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
                MetaStep::Body(v) => {
                    self.body = v;
                    self.events.push(format!("body {v}"));
                }
                MetaStep::Hand(v) => {
                    self.hand = v;
                    self.events.push(format!("hand {v}"));
                }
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
    use crate::game::Ending;
    use crate::{audio, endings, master};

    #[test]
    fn stop_by_type_is_extracted_for_completed_days() {
        let s = EndingScripts::new();
        for cls in [
            "Ending_Completed_Day2",
            "Ending_Completed_Day7",
            "Ending_Completed_Day8",
            "Ending_Completed_Day10",
            "Ending_Completed_Day17",
            "Ending_Completed_Day20",
        ] {
            let cues = s.method(cls, "startEvent");
            assert!(cues.contains(&Cue::Se("SE_gamePlay".into())), "{cls}: нет SE_gamePlay");
            assert!(
                cues.iter().any(|c| matches!(c, Cue::StopSe(id) if id == "SE_gamePlay")),
                "{cls}: нет StopSe(SE_gamePlay)"
            );
        }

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
                        Cue::Bgm { id, .. } | Cue::Se(id) | Cue::StopSe(id) if audio::find(&sounds, id).is_none() => {
                            missing.push(format!("{class}:{m}: sound {id}"))
                        }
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
                Some(Cue::Call(c)) => {
                    if c == "GenerateWindowOutOfScreen" {
                        for app in IDEON_COMPACT {
                            let w = g.windows.get_tagged(app, IDEON_TAG).unwrap();
                            assert!(!w.task_button && w.x > 1500.0);
                        }
                    }
                    saw_calls.push(c);
                }
                Some(_) => {}
                None => break,
            }
        }
        assert!(
            saw_calls.contains(&"GenerateWindowOutOfScreen".to_string()),
            "{saw_calls:?}"
        );
        assert!(
            saw_calls.contains(&"PopWindows".to_string()),
            "PopWindows не развернулся в отдельные SE"
        );
        let ideon: Vec<&crate::windows::Window> = g
            .windows
            .list()
            .iter()
            .filter(|w| w.tag.as_deref() == Some(IDEON_TAG))
            .collect();
        assert_eq!(ideon.len(), 7, "семь компактных окон Ideon");
        let mut order = g.windows.get("Poketter").unwrap().task_order;
        for app in IDEON_COMPACT {
            let w = g.windows.get_tagged(app, IDEON_TAG).unwrap();
            assert!(w.task_button && w.task_order > order);
            order = w.task_order;
        }
        assert!(ideon.iter().all(|w| w.kind == crate::windows::WinKind::Compact));
        assert!(!g.shortcuts_enabled);
        assert!(ideon.iter().all(|w| w.closeable == (w.app != "Ideon_taiki")));

        assert!(ideon.iter().all(|w| w.x < 1500.0 && w.y < 1500.0), "{ideon:?}");

        assert!(g.windows.take_sounds().iter().filter(|s| **s == "SE_kari").count() >= 7);
    }

    #[test]
    fn window_cues_open_and_close_real_windows() {
        let mut g = Game::new();
        g.windows.new_window("Webcam", false);
        g.windows.new_window("TaskManager", false);
        g.windows.new_window("Jine", false);
        let mut p = Playback::start("Ending_Normal").unwrap();
        g.trauma = None;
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
        assert_eq!(g.windows.count(), 1);
        assert!(g.windows.is_app_active("EndingDialog"));
        assert!(!g.windows.get("EndingDialog").unwrap().closeable);
        assert!(
            g.windows
                .take_sounds()
                .iter()
                .filter(|s| **s == "SE_window_close")
                .count()
                >= 3
        );

        let mut g = Game::new();
        let mut p = Playback::start("Ending_Ideon").unwrap();
        while p.next(&mut g, &mut |_| 5).is_some() {}
        assert!(g.windows.is_app_open("Poketter") || g.windows.get("Poketter").is_some());
    }

    #[test]
    fn option_branches_do_not_duplicate_achievements() {
        let s = EndingScripts::new();

        let work = s.flatten("Ending_Work", "startEvent", &[]);
        assert_eq!(
            work.iter().filter(|c| matches!(c, Cue::Achievement(_))).count(),
            1,
            "{work:?}"
        );
        let meta = s.flatten("Ending_Meta", "startEvent", &[]);
        assert_eq!(
            meta.iter().filter(|c| matches!(c, Cue::Achievement(_))).count(),
            1,
            "{meta:?}"
        );
    }

    #[test]
    fn kyouso_ending_only_sets_flag_and_queues_the_stream() {
        let s = EndingScripts::new();
        assert_eq!(
            s.flatten("Ending_Kyouso", "startEvent", &[]),
            vec![
                Cue::NowEnding("Ending_Kyouso".into()),
                Cue::QueueEvent("Action_HaishinStart".into()),
                Cue::End
            ]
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
    fn yami_followup_locks_the_forum_after_years_pass() {
        let mut game = Game::new();
        let mut p = Playback::start("Ending_Yami").unwrap();
        run_all(&mut p, &mut game);
        assert!(!game.shortcuts_enabled);
        let mut after = Playback::start(crate::live::scenario_next("Netatip_Yamihaishin_Level5").unwrap()).unwrap();
        let cues = run_all(&mut after, &mut game);
        assert!(cues.contains(&Cue::YearsPass { back: false }));
        let forum = game.windows.get("Keijiban").unwrap();
        assert!(!forum.closeable);
        assert_eq!((forum.w, forum.h), (1440.0, 1030.0));
        assert_eq!(game.achievements, ["Ending_Yami"]);
    }

    #[test]
    fn yami_ending_prepares_its_fifth_stream_before_opening_broadcast() {
        let mut game = Game::new();
        let mut playback = Playback::start("Ending_Yami").unwrap();
        while let Some(cue) = playback.next(&mut game, &mut |_| 0) {
            if cue == Cue::Window("Broadcast".into()) {
                assert_eq!(game.flags.alpha.as_deref(), Some("Yamihaishin"));
                assert_eq!(game.flags.alpha_level, 5);
                let context = crate::live::StreamCtx {
                    day: 10,
                    loop_count: 1,
                    now_ending: game.flags.now_ending_name.as_deref(),
                    is_gedatsu: false,
                    is_horror: false,
                    alpha: game.flags.alpha.as_deref().unwrap(),
                    level: game.flags.alpha_level,
                };
                assert_eq!(
                    crate::live::choose_scenario(&context, &crate::live::scenarios()).as_deref(),
                    Some("Netatip_Yamihaishin_Level5")
                );
                return;
            }
        }
        panic!("Ending_Yami не открыл Broadcast");
    }

    #[test]
    fn playback_awards_each_achievement_once() {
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
            if angel5 {
                g.neta.used_alpha.insert(("Angel", 5));
            }
            assert_eq!(g.choose_ending(), e, "выбор концовки по статам");
            let class = endings::class_id(e);
            let mut p =
                Playback::start_with(class, PlayCtx::default()).unwrap_or_else(|| panic!("{class}: нет скрипта"));
            let mut saw_content = false;
            let mut steps = 0;
            loop {
                match p.next(&mut g, &mut |_| 0) {
                    Some(Cue::WaitNight) => click_maturo(&mut g),
                    Some(Cue::Prompt(_)) => {
                        p.choose(&g, 0);
                    }
                    Some(Cue::Jine(_))
                    | Some(Cue::Bgm { .. })
                    | Some(Cue::Window(_))
                    | Some(Cue::Tweet { .. })
                    | Some(Cue::QueueEvent(_))
                    | Some(Cue::NowEnding(_)) => saw_content = true,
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
    fn flatten_follows_calls() {
        let s = EndingScripts::new();
        let seikai = s.flatten("Ending_Normal", "Seikai", &[]);
        assert!(seikai.contains(&Cue::Jine("Ending_Normal_JINE005".into())));
        assert!(
            seikai.contains(&Cue::Tweet {
                id: "Ending_Normal_ChoutenTweet004".into(),
                kuso: vec![]
            }),
            "через hibi → hutuutumannai"
        );
        assert!(
            seikai.contains(&Cue::Achievement("Ending_Normal".into())),
            "заканчивается BlockedByeBye"
        );
        assert_eq!(seikai.last(), Some(&Cue::End));

        let stopped = s.flatten("Ending_Normal", "Seikai", &["hibi"]);
        assert_eq!(stopped.last(), Some(&Cue::Call("hibi".into())));
    }

    #[test]
    fn stop_cues_keep_bgm_and_stop_all_apart() {
        let s = EndingScripts::new();

        assert!(s.method("Ending_Ideon", "startEvent").contains(&Cue::StopAudio));

        assert!(s.method("Ending_Needy", "DieByNeedyEvent").contains(&Cue::StopAll));
        assert!(s
            .method("Ending_Sucide_haishin", "StartScenario")
            .contains(&Cue::StopAll));
        assert!(s.method("Ending_Needy", "OnStartNeedyEnd").contains(&Cue::StopAudio));

        let die = s.method("Ending_Needy", "DieByNeedyEvent");
        assert!(
            !die.iter().any(|c| matches!(c, Cue::Bgm { .. })),
            "в DieByNeedyEvent музыка не возвращается"
        );
    }

    fn click_maturo(g: &mut Game) {
        let id = g
            .notifications
            .list()
            .iter()
            .find(|n| n.kind == crate::notifications::Kind::Maturo)
            .expect("Maturo")
            .id;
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
    fn bad_blocks_before_separator_and_finishes_without_idle_wait() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Bad").unwrap();
        drain(&mut p, &mut g);
        click_maturo(&mut g);
        let cues = drain(&mut p, &mut g);
        assert!(cues
            .windows(2)
            .any(|w| w == [Cue::HideGirl, Cue::Window("Poketter".into())]));
        assert!(cues.windows(3).any(|w| w
            == [
                Cue::BlockPoketter,
                Cue::Shader("None".into()),
                Cue::Jine("Ending_Work_Last".into())
            ]));
        assert!(cues.ends_with(&[Cue::Achievement("Ending_Bad".into()), Cue::Osimai, Cue::End]));
        assert!(p.finished());
    }

    #[test]
    fn ending_start_options_match_source_order() {
        use crate::needy_end::{odekake_label, NeedyEnding, Prompt, LONG_MESSAGE_OPTIONS};

        fn groups(class: &str) -> Vec<Vec<String>> {
            let source = std::fs::read_to_string(format!("decomp/ngov3/{class}.cs")).unwrap();
            let mut groups = Vec::new();
            for (at, _) in source.match_indices(".StartOption(") {
                let arg = source[at..].split_once('(').unwrap().1.split_once(')').unwrap().0;
                let list = if arg == "resList" {
                    source[..at]
                        .rsplit_once("resList = ")
                        .unwrap()
                        .1
                        .split_once(';')
                        .unwrap()
                        .0
                } else {
                    arg
                };
                if list == "NgoEx_Temp.GetOdekakeResponseList()" {
                    groups.push(Vec::new());
                    continue;
                }
                let ids = list.split_once('{').unwrap().1.split_once('}').unwrap().0;
                groups.push(
                    ids.split(',')
                        .map(|s| s.trim().strip_prefix("JineType.").unwrap().to_owned())
                        .collect(),
                );
            }
            groups
        }

        for (class, count) in [("Ending_Work", 4), ("Ending_Normal", 1), ("Ending_Yarisute", 2)] {
            let expected = groups(class);
            assert_eq!(expected.len(), count);
            let mut g = Game::new();
            g.trauma = Some(1);
            let mut p = Playback::start(class).unwrap();
            let mut actual = Vec::new();
            while let Some(cue) = p.next(&mut g, &mut |_| 0) {
                match cue {
                    Cue::WaitNight => click_maturo(&mut g),
                    Cue::Prompt(ids) => {
                        actual.push(ids);
                        assert!(p.choose(&g, 0));
                    }
                    _ => {}
                }
            }
            assert_eq!(actual, expected, "{class}");
        }

        let expected = groups("Ending_Needy");
        assert_eq!(expected.len(), 5);
        assert!(expected[1].is_empty());
        let mut g = Game::new();
        g.first_date = Some("OdekakeShibuya".into());
        g.trauma = Some(1);
        g.status.set(StatusType::MadeLoveCounter, 1);
        let (mut e, _) = NeedyEnding::start(&mut g);
        g.status.set(StatusType::DayPart, 3);
        let night = e.on_day_part(&g).unwrap();
        assert_eq!(night.prompt, Some(Prompt::Options(expected[0].clone())));
        let date = e.choose(&g, 0, &mut |_| 0).unwrap();
        let Some(Prompt::Options(places)) = date.prompt else {
            panic!()
        };
        assert_eq!(places.len(), 4);
        assert!(places.windows(2).all(|pair| pair[0] <= pair[1]));
        let answer = odekake_label("OdekakeShibuya", crate::settings::current_lang());
        let mut idx = places.iter().position(|p| p == &answer).unwrap();
        for ids in &expected[2..4] {
            let step = e.choose(&g, idx, &mut |_| 0).unwrap();
            assert_eq!(step.prompt, Some(Prompt::Options(ids.clone())));
            idx = 0;
        }
        assert_eq!(e.choose(&g, 0, &mut |_| 0).unwrap().prompt, Some(Prompt::Text));
        assert_eq!(expected[4], LONG_MESSAGE_OPTIONS);
    }

    #[test]
    fn work_last_choice_controls_music_and_award_time() {
        for choice in 0..3 {
            let mut g = Game::new();
            let mut p = Playback::start("Ending_Work").unwrap();
            for _ in 0..4 {
                let cues = drain(&mut p, &mut g);
                assert!(matches!(cues.last(), Some(Cue::Prompt(opts)) if opts.len() == 3));
                assert!(!p.finished());
                assert!(p.choose(&g, choice));
            }
            let w = g.windows.get("Jine").unwrap();
            assert!(!w.closeable);
            assert_eq!((w.x, w.y), (0.0, 0.0));
            let cues = drain(&mut p, &mut g);
            assert!(cues.starts_with(&[
                Cue::Wait(6000),
                Cue::Jine("Ending_Work_Last".into()),
                Cue::Bgm {
                    id: "BGM_ending_kenjo".into(),
                    looped: choice == 2
                }
            ]));
            let award = Cue::Achievement("Ending_Work".into());
            assert_eq!(cues[if choice == 2 { 3 } else { 4 }], award);
            assert_eq!(cues[if choice == 2 { 4 } else { 3 }], Cue::Wait(6000));
            assert_eq!(cues.last(), Some(&Cue::Osimai));
            assert!(p.finished());
        }
    }

    #[test]
    fn sukisuki_continues_messages_after_osimai() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Sukisuki").unwrap();
        let cues = drain(&mut p, &mut g);
        let love = cues.iter().position(|c| *c == Cue::LoveOut).unwrap();
        let end = cues.iter().position(|c| *c == Cue::Osimai).unwrap();
        assert_eq!(cues[..love].iter().filter(|c| matches!(c, Cue::Jine(_))).count(), 4);
        assert_eq!(cues[end - 1], Cue::Achievement("Ending_Sukisuki".into()));
        assert!(g.windows.is_app_open("EndingDialog"));
        assert_eq!(
            cues[end + 1..]
                .windows(2)
                .filter(|w| matches!(w, [Cue::Jine(_), Cue::Wait(300)]))
                .count(),
            100
        );
        assert!(p.finished());
    }

    #[test]
    fn normal_good_route() {
        let mut g = Game::new();
        g.trauma = Some(2);
        let mut p = Playback::start("Ending_Normal").unwrap();
        let a = drain(&mut p, &mut g);
        assert_eq!(a.last(), Some(&Cue::WaitNight));

        g.status.set(StatusType::DayPart, 1);
        assert!(p.next(&mut g, &mut |_| 0).is_none());
        click_maturo(&mut g);
        assert_eq!(g.status.get(StatusType::DayPart), 3);
        assert!(g.flags.now_ending && g.flags.now_ending_name.as_deref() == Some("Normal"));
        assert_eq!(a.iter().filter(|c| matches!(c, Cue::Jine(_))).count(), 3);
        let b = drain(&mut p, &mut g);
        assert!(b.contains(&Cue::Tweet {
            id: "Ending_Normal_ChoutenTweet003".into(),
            kuso: vec![]
        }));
        let Some(Cue::Prompt(opts)) = b.last().cloned() else {
            panic!("{b:?}")
        };
        assert_eq!(opts.len(), 5);
        assert!(p.awaiting_choice().is_some());
        assert!(p.next(&mut g, &mut |_| 0).is_none(), "пока не ответили — стоп");
        assert!(!p.choose(&g, 9));
        assert!(p.choose(&g, 1));
        let c = drain(&mut p, &mut g);
        assert!(c.contains(&Cue::Jine("Ending_Normal_JINE005".into())));
        assert!(c.windows(5).any(|w| w
            == [
                Cue::AnmakuWeight(0.0),
                Cue::Panel("Body", "in"),
                Cue::Wait(4400),
                Cue::Panel("Body", "win"),
                Cue::Shader("Noisy".into())
            ]));
        assert!(!g.windows.get("Poketter").unwrap().closeable);
        assert_eq!(
            c.iter()
                .filter_map(|c| match c {
                    Cue::AnmakuWeight(w) => Some(*w),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            [0.2, 0.3, 0.4, 0.0]
        );
        assert!(c.ends_with(&[Cue::Achievement("Ending_Normal".into()), Cue::Osimai, Cue::End]));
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
        assert!(
            !c.contains(&Cue::Jine("Ending_Normal_JINE005".into())),
            "плохая развязка без хорошей сцены"
        );
        assert!(c.contains(&Cue::Shader("Noisy".into())));
        assert!(c.contains(&Cue::BlockPoketter));
        assert!(c.ends_with(&[Cue::Achievement("Ending_Normal".into()), Cue::Osimai, Cue::End]));
        assert!(g.achievements.contains(&"Ending_Normal".to_string()));

        let mut g2 = Game::new();
        let mut p2 = Playback::start("Ending_Normal").unwrap();
        drain(&mut p2, &mut g2);
        click_maturo(&mut g2);
        let b = drain(&mut p2, &mut g2);
        assert!(p2.awaiting_choice().is_none());
        assert!(b.contains(&Cue::Shader("Noisy".into())) && b.last() == Some(&Cue::End));
        assert!(!b.iter().chain(&c).any(|cue| matches!(cue, Cue::Panel(..))));
        assert!(b.ends_with(&[Cue::Achievement("Ending_Normal".into()), Cue::Osimai, Cue::End]));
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
    fn lust_waits_for_the_third_action_before_awarding() {
        use crate::status::StatusType::MadeLoveCounter;
        let mut g = Game::new();
        g.status.set(MadeLoveCounter, 7);
        let mut p = Playback::start("Ending_Lust").unwrap();
        let cues = drain(&mut p, &mut g);
        assert!(cues
            .windows(2)
            .any(|w| w == [Cue::HomingTip("Tooltip_yaru"), Cue::Window("AsobuLust".into())]));
        assert!(cues
            .windows(3)
            .any(|w| w == [Cue::Shader("Otona".into()), Cue::Panel("Porori", "in"), Cue::Wait(2200)]));
        assert!(!g.windows.get("AsobuLust").unwrap().closeable);
        for expected in [8, 9] {
            let mut action = Playback::lust_step(&g).unwrap();
            let cues = drain(&mut action, &mut g);
            if expected == 8 {
                assert!(cues.starts_with(&[
                    Cue::Anim("stream_ame_out_e".into()),
                    Cue::Wait(4000),
                    Cue::Anim("stream_ame_h_heart".into())
                ]));
            } else {
                assert!(!cues.contains(&Cue::Wait(4000)));
            }
            assert!(cues.ends_with(&[Cue::Panel("Porori", "win"), Cue::HomingTip("Tooltip_yaru")]));
            assert_eq!(g.status.get(MadeLoveCounter), expected);
            assert!(g.achievements.is_empty() && !g.windows.is_app_open("EndingDialog"));
        }
        let mut action = Playback::lust_step(&g).unwrap();
        let cues = drain(&mut action, &mut g);
        assert!(cues.starts_with(&[Cue::Achievement("Ending_Lust".into()), Cue::Osimai]));
        assert!(!cues.contains(&Cue::Wait(4000)));
        assert!(cues.ends_with(&[Cue::Panel("Porori", "win"), Cue::HomingTip("Tooltip_yaru")]));
        assert_eq!(g.status.get(MadeLoveCounter), 10);
        assert_eq!(g.achievements, ["Ending_Lust"]);
        assert!(g.windows.is_app_active("EndingDialog"));
        assert!(Playback::lust_step(&g).is_none());
    }

    #[test]
    fn route_checks_healthy_ntr_av_jikka() {
        use crate::status::StatusType::*;
        use crate::stream::Lang;
        for ending in ["Healthy", "Ntr", "Av", "Jikka"] {
            let mut g = Game::new();
            g.status.set(DayIndex, 10);
            g.status.set(Follower, 9999);
            let events = match ending {
                "Av" => {
                    g.status.set(DayPart, 2);
                    g.start_haishin("Hnahaisin", 5).unwrap()
                }
                "Jikka" => g.next_morning(&mut |_| 99),
                _ => {
                    g.status.set(if ending == "Healthy" { Yami } else { Love }, 0);
                    g.enter_night(&mut |_| 0)
                }
            };
            assert_eq!(events, [format!("Ending_{ending}")]);
            let mut p = Playback::start_localized(&events[0], PlayCtx::default(), Lang::Ru).unwrap();
            let mut cues = run_all(&mut p, &mut g);
            if ending == "Ntr" {
                assert_eq!(p.take_events(), ["Action_HaishinStart"]);
                let all = crate::live::scenarios();
                let ctx = crate::live::StreamCtx {
                    day: 10,
                    loop_count: 1,
                    now_ending: g.flags.now_ending_name.as_deref(),
                    is_gedatsu: false,
                    is_horror: false,
                    alpha: "",
                    level: 0,
                };
                let name = crate::live::choose_scenario(&ctx, &all).unwrap();
                let ten = crate::master::ten_comment();
                let kuso = crate::master::kuso_comment();
                let mobs = crate::master::mob_comment();
                let mut stream = crate::live::Session::new_lang(&name, &all, &ten, "", 0, Lang::Ru).unwrap();
                stream.ending = Some(ending.into());
                assert!(stream.remaining() > 0);
                for _ in 0..1000 {
                    if stream.finished() {
                        break;
                    }
                    stream.play_one(9999, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
                }
                assert!(stream.finished());
                p = Playback::start(crate::live::scenario_next(&name).unwrap()).unwrap();
                cues.extend(run_all(&mut p, &mut g));
            }
            let posts: Vec<_> = cues
                .iter()
                .filter_map(|c| {
                    if let Cue::Tweet { id, .. } = c {
                        Some(id.as_str())
                    } else {
                        None
                    }
                })
                .collect();
            match ending {
                "Av" => {
                    assert_eq!(posts, ["Ending_AV_Tweet001_ru"]);
                    assert!(cues
                        .windows(3)
                        .any(|w| w == [Cue::Se("SE_zugyaaaann".into()), Cue::HideGirl, Cue::Wait(4400)]));
                    assert_eq!(g.status.get(Follower), 59_999);
                    assert!(!g.windows.get("Result").unwrap().closeable);
                }
                "Jikka" => assert!(cues.contains(&Cue::Anim("stream_ame_out_a".into()))),
                _ => {
                    assert_eq!(posts.len(), if ending == "Healthy" { 3 } else { 1 });
                    assert!(!g.windows.get("Poketter").unwrap().closeable);
                }
            }
            let award = if ending == "Jikka" { "Ending_Common" } else { &events[0] };
            assert!(g.achievements.iter().any(|id| id == award));
            assert!(p.finished() && g.windows.is_app_active("EndingDialog"));
            assert!(!g.windows.get("EndingDialog").unwrap().closeable);
            println!("{ending}: {} posts, {award}, locked EndingDialog", posts.len());
        }
    }

    #[test]
    fn angel_routes_play_the_final_broadcast_after_day_change() {
        use crate::live::{self, Session, StreamCtx};
        use crate::status::StatusType::*;
        let all = live::scenarios();
        let ten = crate::master::ten_comment();
        let comments = crate::master::kuso_comment();
        let mobs = crate::master::mob_comment();
        for (level, ending) in [(5, "Grand"), (6, "DarkAngel")] {
            let mut g = Game::new();
            g.status.set(DayIndex, 29);
            g.status.set(DayPart, 2);
            g.status.set(Follower, 1_000_000);
            g.status.set(Love, 80);
            g.status.set(Yami, 80);
            g.start_haishin("Angel", level).unwrap();
            g.day_passing();
            let class = match g.day_event() {
                crate::events::DayEvent::ChooseEnding => endings::class_id(g.choose_ending_queue().0).to_string(),
                crate::events::DayEvent::Event(name) => name,
                other => panic!("{other:?}"),
            };
            assert_eq!(class, format!("Ending_{ending}"));
            let mut p = Playback::start(&class).unwrap();
            if level == 5 {
                run_to_night(&mut p, &mut g);
                assert!(!g.windows.is_app_open("LiveDark"));
                click_maturo(&mut g);
            }
            let cues = run_all(&mut p, &mut g);
            if level == 5 {
                assert!(cues
                    .windows(2)
                    .any(|w| w == [Cue::Wait(106000), Cue::Window("LiveDark".into())]));
                assert!(live::dark_cast_active(g.flags.now_ending_name.as_deref(), &g.windows));
                assert!(!g.windows.get("LiveDark").unwrap().closeable);
            } else {
                assert_eq!(p.take_events(), ["Action_HaishinStart"]);
            }
            let ctx = StreamCtx {
                day: g.status.get(DayIndex),
                loop_count: 1,
                now_ending: g.flags.now_ending_name.as_deref(),
                is_gedatsu: false,
                is_horror: false,
                alpha: "Angel",
                level,
            };
            let name = live::choose_scenario(&ctx, &all).unwrap();
            assert_eq!(name, format!("{class}_haishin"));
            let mut stream = Session::new_lang(&name, &all, &ten, "Angel", level, crate::stream::Lang::Ru).unwrap();
            stream.ending = Some(ending.into());
            let mut captions = 0;
            for _ in 0..1000 {
                if stream.finished() {
                    break;
                }
                let step = stream.play_one(1_000_000, &ten, &comments, &mobs, &mut |_| 0).unwrap();
                captions += step
                    .outs
                    .iter()
                    .filter(|o| matches!(o, live::Out::Jimaku { text, .. } if !text.is_empty()))
                    .count();
            }
            assert!(stream.finished() && captions > 1, "{name}: {captions}");
            if level == 5 {
                live::finish_dark_cast(&mut g);
                assert!(g.windows.is_app_open("EndingDialog"));
                assert_eq!(g.achievements, [class]);
            }
            println!("Angel {level}: {ending}, {captions} captions, queue drained");
        }
    }

    #[test]
    fn netshut_dialog_opens_at_120_seconds_not_245() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_NetShut").unwrap();
        let mut elapsed = 0;
        while let Some(cue) = p.next(&mut g, &mut |_| 0) {
            if let Cue::Wait(ms) = cue {
                elapsed += ms;
            }
            if g.windows.is_app_open("EndingDialog") {
                break;
            }
        }
        assert_eq!(elapsed, 120000);
        let app = g.windows.get("App_Ending_Netshut").unwrap();
        assert!(!app.closeable && !app.movable);
        assert!(!g.windows.get("EndingDialog").unwrap().closeable);
        assert!(g.achievements.iter().any(|id| id == "Ending_NetShut"));
    }

    #[test]
    fn needy_finales_reach_achievement_without_restarting_questions() {
        for alive in [true, false] {
            let mut g = Game::new();
            let mut p = Playback::needy_finale(alive);
            let cues = run_all(&mut p, &mut g);
            assert!(p.finished());
            assert!(!cues
                .iter()
                .any(|c| matches!(c, Cue::Maturo | Cue::WaitNight | Cue::Prompt(_))));
            assert!(g.achievements.iter().any(|id| id == "Ending_Needy"));
            assert_eq!(g.windows.is_app_open("EndingDialog"), alive);
            if alive {
                let tweets = crate::master::tweet();
                let mut variants = vec![];
                for cue in cues {
                    if let Cue::Tweet { id, .. } = cue {
                        variants.extend(crate::tweetfetch::valid_variants(&tweets, &id));
                    }
                }
                assert_eq!(variants, [true, false]);
            } else {
                assert!(cues.contains(&Cue::Shader("Bleeding".into())));
            }
        }
    }

    #[test]
    fn happy_private_account_notification_follows_the_last_message() {
        use crate::notifications::Kind;
        let mut g = Game::new();
        let mut p = Playback::start(crate::live::scenario_next("Haishin_Happyend").unwrap()).unwrap();
        let mut messaged = false;
        while let Some(cue) = p.next(&mut g, &mut |_| 0) {
            if cue == Cue::End {
                break;
            }
            assert!(!g.notifications.list().iter().any(|n| n.kind == Kind::Uraura));
            if let Cue::Jine(id) = cue {
                assert_eq!(id, "Ending_Happy_JINE001");
                assert!(g.windows.get("Poketter").unwrap().w >= 1436.0);
                messaged = true;
            }
        }
        assert!(messaged);
        let mut notes = std::mem::take(&mut g.notifications);
        let note = notes.list().iter().find(|n| n.kind == Kind::Uraura).unwrap();
        assert!(!note.text.is_empty());
        notes.click(note.id, &mut g);
        assert!(!g.windows.get("Uratter").unwrap().closeable);
        assert!(!g.windows.is_app_open("EndingDialog"));
    }

    #[test]
    fn happy_first_time_goes_straight_to_the_last_stream() {
        let mut g = Game::new();
        let mut p = Playback::start_with(
            "Ending_Happy",
            PlayCtx {
                happy_seen: false,
                internet_ok: false,
            },
        )
        .unwrap();
        let a = run_to_night(&mut p, &mut g);
        assert_eq!(a.iter().filter(|c| matches!(c, Cue::Jine(_))).count(), 6);
        assert!(a.contains(&Cue::Bgm {
            id: "BGM_event_happy".into(),
            looped: true
        }));
        assert!(!g.flags.now_ending, "до ночи концовка ещё не началась");
        assert!(p.next(&mut g, &mut |_| 0).is_none(), "ждём ночь");
        click_maturo(&mut g);
        run_all(&mut p, &mut g);

        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Happy"));
        assert_eq!(p.take_events(), vec!["Action_HaishinStart".to_string()]);
        assert!(p.finished());
    }

    #[test]
    fn happy_repeat_depends_on_internet() {
        for (online, ending, events) in [
            (true, Some("Happy"), vec!["Action_HaishinStart"]),
            (false, None, vec!["Ending_NetShut"]),
        ] {
            let mut g = Game::new();
            let mut p = Playback::start_with(
                "Ending_Happy",
                PlayCtx {
                    happy_seen: true,
                    internet_ok: online,
                },
            )
            .unwrap();
            run_to_night(&mut p, &mut g);
            assert!(!p.needs_happy_probe(&g));
            click_maturo(&mut g);
            assert!(p.needs_happy_probe(&g));
            p.set_online(online);
            run_all(&mut p, &mut g);
            assert!(!p.needs_happy_probe(&g));
            assert_eq!(g.flags.now_ending_name.as_deref(), ending, "online={online}");
            assert_eq!(p.take_events(), events);
        }
    }

    #[test]
    fn endings_call_years_pass_with_back_flag() {
        let s = EndingScripts::new();
        for (class, method) in [
            ("Ending_Yarisute", "eventContinue2"),
            ("Ending_Work", "startEvent"),
            ("Ending_Normal", "hibi"),
        ] {
            assert!(
                s.method(class, method).contains(&Cue::YearsPass { back: true }),
                "{class}.{method}"
            );
        }

        assert!(s
            .method("Ending_Yami_AfterHaishin", "startEvent")
            .contains(&Cue::YearsPass { back: false }));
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
        assert_eq!(
            prompts,
            vec![
                vec!["Ending_Yarisute_LINE005_pi".to_string()],
                vec!["Ending_Yarisute_LINE006_pi".to_string()]
            ]
        );
        assert_eq!(lines.len(), 7);
        assert!(all.contains(&Cue::CloseAll) && all.contains(&Cue::TimePassing(2)));
        assert!(g.windows.is_app_open("Poketter"), "окна закрыты, потом открыт Poketter");
        let w = g.windows.get("Poketter").unwrap();
        assert!(!w.closeable && w.w >= 1440.0);
        assert!(all
            .windows(2)
            .any(|w| w == [Cue::Shader("Bleeding".into()), Cue::ShaderWeight(0.02)]));
        assert!(all.contains(&Cue::ShaderWeight(0.3)));
        assert!(all.contains(&Cue::Osimai));
        assert!(g.windows.get("Webcam").is_none() && g.windows.get("Jine").is_none());
        assert_eq!(all.iter().filter(|c| matches!(c, Cue::Tweet { .. })).count(), 19);
        assert!(all.windows(2).any(
            |w| matches!(w, [Cue::Panel("Chainsaw", "in"), Cue::Tweet { id, .. }] if id == "Ending_Yarisute_Tweet014")
        ));
        assert!(all.windows(5).any(|w| matches!(
            w,
            [
                Cue::Tweet { id: a, .. },
                Cue::Wait(4400),
                Cue::Panel("Chainsaw", "win"),
                Cue::Wait(4400),
                Cue::Tweet { id: b, .. },
            ] if a == "Ending_Yarisute_Tweet019" && b == "Ending_Yarisute_Tweet020"
        )));
        assert_eq!(g.achievements, vec!["Ending_Yarisute".to_string()]);
        assert!(p.finished());

        assert_eq!(g.status.get(StatusType::DayPart), 4);
        assert_eq!(p.take_events(), vec!["Event_jinsei0".to_string()]);
        assert!(g.pending_day_notifier);
    }

    #[test]
    fn megaten_spaces_messages_before_achievement() {
        let mut p = Playback::start("Ending_Megaten").unwrap();
        let mut g = Game::new();
        let mut count = 0;
        let mut elapsed = 0;
        let mut tail = Vec::new();
        while let Some(cue) = p.next(&mut g, &mut |_| 0) {
            if count == 30 {
                tail.push(cue.clone());
            }
            match cue {
                Cue::JineRaw { count: 1, .. } => {
                    assert_eq!(elapsed, count * 30);
                    count += 1;
                }
                Cue::Wait(ms) if count > 0 => elapsed += ms,
                Cue::Achievement(_) => assert_eq!((count, elapsed), (30, 900)),
                _ => {}
            }
        }
        assert_eq!(count, 30);
        assert_eq!(
            tail,
            [
                Cue::Wait(30),
                Cue::Achievement("Ending_Megaten".into()),
                Cue::Shader("None".into()),
                Cue::ReturnToBios,
                Cue::End
            ]
        );
    }

    #[test]
    fn ideon_flash_changes_values_and_ramps_after_two_seconds() {
        let mut p = Playback::start("Ending_Ideon").unwrap();
        let mut g = Game::new();
        p.start_ideon_flash(10.0);
        assert_eq!(p.ideon_flash(&mut g, 11.0, &mut |_| 0), Some(0.0));
        assert_eq!(g.status.get(StatusType::Follower), 1);
        assert_eq!(p.ideon_flash(&mut g, 15.5, &mut |n| n - 1), Some(35.0));
        assert_eq!(g.status.get(StatusType::Follower), 9_999_998);
        assert_eq!(g.status.get(StatusType::Yami), 99);
        assert_eq!(p.ideon_flash(&mut g, 19.0, &mut |_| 0), None);
    }

    #[test]
    fn ideon_randomizes_stats_and_unknown_class() {
        let mut g = Game::new();
        let mut p = Playback::start("Ending_Ideon").unwrap();
        let mut seq = 0u32;
        let mut n = 0;
        while let Some(_c) = p.next(&mut g, &mut |m| {
            seq += 7;
            seq % m.max(1)
        }) {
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
            assert!(
                c != Cue::Achievement("Ending_Meta".into()),
                "до сцены достижение не выдаётся"
            );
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
            }
            if m.typing {
                spoken.push(m.line.clone());
            }
            if m.finished {
                break;
            }
            frames += 1;
            assert!(frames < 100_000, "сцена не дошла до CallEnding");
        }
        assert_eq!(clicks, 3, "три выбора: 006_pi → 011_pi → 014_pi/015_pi");
        assert!(m.ending && m.finished);
        assert!(
            !m.body && m.hand,
            "в конце `_tenbody` скрыт, `EndingCover/meta` показан"
        );
        let expected = [
            "Ending_Meta_Comment001",
            "Ending_Meta_Comment002",
            "Ending_Meta_Comment003",
            "Ending_Meta005",
            "Ending_Meta007",
            "Ending_Meta008",
            "Ending_Meta009",
            "Ending_Meta010",
            "Ending_Meta012",
            "Ending_Meta013",
            "Ending_Meta016",
            "Ending_Meta_Comment004",
            "Ending_Meta_Comment005",
        ];
        for id in expected {
            let line = talk(id);
            assert!(spoken.contains(&line), "реплика {id} не прозвучала");
        }
        assert!(buttons.iter().any(|(a, _)| a == &talk("Ending_Meta006_pi")));
        assert!(buttons.iter().any(|(a, _)| a == &talk("Ending_Meta011_pi")));
        assert!(buttons
            .iter()
            .any(|(a, b)| a == &talk("Ending_Meta014_pi") && b == &talk("Ending_Meta015_pi")));
    }

    #[test]
    fn meta_scene_letters_follow_dotext_speed() {
        let mut m = MetaScene::new_with_lang(crate::stream::Lang::Jp);
        m.tick(1.0 / 60.0);
        let first = m.line.clone();
        assert!(!first.is_empty());

        m.tick(0.6);
        assert_eq!(m.visible_text().chars().count(), 2);

        m.skip();
        assert_ne!(m.line, first);
        assert_eq!(m.visible_text().chars().count(), 0, "новая строка печатается с нуля");
    }
}
