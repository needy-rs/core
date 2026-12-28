use crate::master::Table;
use crate::status::{StatusManager, StatusType};
use crate::stream::{self, body, Lang};
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};

const SCENARIOS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/live_scenarios.json"));
const READ_ANIM_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/read_anim.json"));

pub const FAST: u32 = 1100;

pub const MIDDLE: u32 = 2200;

pub fn horror_dialog_due(last_caption_ms: u64, now_ms: u64) -> bool {
    now_ms.saturating_sub(last_caption_ms) >= u64::from(FAST / 8 + MIDDLE)
}
pub const SLOW: u32 = 4400;

pub const TOGGLED_BASE_SPEED: i32 = 3000;

mod timing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Typing {
    pub chars: usize,
    pub per_char_ms: u32,
}

impl Typing {
    pub fn duration_ms(self) -> u32 {
        self.chars as u32 * self.per_char_ms
    }
}

#[derive(Debug, Clone)]
pub struct Step {
    pub outs: Vec<Out>,

    pub delay_ms: u32,

    pub typing: Option<Typing>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Item {
    Jimaku {
        #[serde(default)]
        text: Vec<String>,
        #[serde(default)]
        literal: Vec<String>,
        #[serde(default)]
        anim: Vec<String>,
        #[serde(default)]
        anti: Vec<String>,
        #[serde(default)]
        add: i32,
    },
    Comment {
        #[serde(default)]
        text: Vec<String>,
        #[serde(default)]
        literal: Vec<String>,
        #[serde(default)]
        bad: bool,
        #[serde(default)]
        stat: Option<String>,
        #[serde(default)]
        delta: i32,
        #[serde(default)]
        add: i32,
        #[serde(default)]
        henji: Vec<String>,
        #[serde(default)]
        henji_anim: Vec<String>,
        #[serde(default)]
        color: Option<String>,
    },
    Mob {
        pos: String,
    },
    Read,
    Sound {
        id: String,
        #[serde(rename = "loop")]
        looped: bool,
    },
    Effect {
        id: String,
        inout: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scenario {
    pub title: Vec<String>,
    pub title_literal: Option<String>,
    pub items: Vec<Item>,
}

pub fn scenarios() -> HashMap<String, Scenario> {
    serde_json::from_str(SCENARIOS_JSON).expect("data/live_scenarios.json invalid")
}

pub fn read_animation(alpha: &str, level: i32) -> String {
    if level == 5 || alpha == "Angel" {
        return String::new();
    }
    let level = if alpha == "Kaisetu" { 1 } else { level };
    let m: HashMap<String, String> = serde_json::from_str(READ_ANIM_JSON).expect("data/read_anim.json invalid");
    m.get(&format!("{alpha}_{level}"))
        .cloned()
        .unwrap_or_else(|| "stream_cho_reaction1".into())
}

pub fn yomi_reaction_exists(alpha: &str, level: i32) -> bool {
    !(alpha == "Angel" || level == 5 || (alpha == "ASMR" && matches!(level, 1 | 3 | 4)))
}

pub struct StreamCtx<'a> {
    pub day: i32,
    pub loop_count: i32,
    pub now_ending: Option<&'a str>,
    pub is_gedatsu: bool,
    pub is_horror: bool,
    pub alpha: &'a str,
    pub level: i32,
}

pub fn choose_scenario(c: &StreamCtx, all: &HashMap<String, Scenario>) -> Option<String> {
    let has = |n: &str| all.contains_key(n);
    if c.loop_count == 1 && c.day == 1 {
        let n = format!("Haishin_Day{}", c.day - 1);
        return has(&n).then_some(n);
    }
    let by_ending = match c.now_ending {
        Some("Meta") => Some("Ending_Meta_haishin"),
        Some("Happy") => Some("Haishin_Happyend"),
        Some("Ntr") => Some("Ending_Ntr_Haishin"),
        Some("Kyouso") => Some("Ending_kyouso_haishin"),
        Some("Sucide") => Some("Ending_Sucide_haishin"),
        Some("Grand") => Some("Ending_Grand_haishin"),
        Some("DarkAngel") => Some("Ending_DarkAngel_haishin"),
        Some("Ginga") => Some("Ending_Ginga_haishin"),
        Some("KowaiInternet") if c.is_horror && c.day == 29 => Some("haishin_horror_day5"),
        Some("Ideon") => Some("Ending_Ideon_haishin"),
        _ => None,
    };
    if let Some(n) = by_ending {
        return Some(n.to_string());
    }
    if c.is_gedatsu {
        return Some("Ending_kyouso_haishin".into());
    }
    if c.is_horror && (25..=29).contains(&c.day) {
        return Some(format!("haishin_horror_day{}", c.day - 24));
    }
    let n = format!("Netatip_{}_Level{}", c.alpha, c.level);
    has(&n).then_some(n)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub id: u32,
    pub text: String,

    pub stat: Option<(StatusType, i32)>,
    pub henji: Vec<String>,

    pub henji_anim: Vec<String>,

    pub color: Option<String>,

    pub click: CommentKind,
    pub add_tension: i32,
    pub deleted: bool,
    pub picked: bool,
}

impl Comment {
    pub fn kind(&self) -> CommentKind {
        self.click
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentKind {
    Deletable,
    Pickable,
    Super,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Superchat {
    pub kind: &'static str,
    pub color: [f32; 4],
    pub lifetime: f32,
    pub common: i32,
    pub super_chat: i32,
    pub angel: i32,
    pub fever: i32,
}

pub const SUPERCHATS: [Superchat; 8] = [
    Superchat {
        kind: "Red",
        color: [231.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0],
        lifetime: 4.0,
        common: 0,
        super_chat: 1,
        angel: 1,
        fever: 5,
    },
    Superchat {
        kind: "Blue",
        color: [161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0],
        lifetime: 1.0,
        common: 0,
        super_chat: 8,
        angel: 21,
        fever: 15,
    },
    Superchat {
        kind: "Cyan",
        color: [139.0 / 255.0, 213.0 / 255.0, 1.0, 1.0],
        lifetime: 1.2,
        common: 0,
        super_chat: 5,
        angel: 13,
        fever: 15,
    },
    Superchat {
        kind: "LightGreen",
        color: [141.0 / 255.0, 1.0, 198.0 / 255.0, 1.0],
        lifetime: 2.0,
        common: 0,
        super_chat: 3,
        angel: 8,
        fever: 15,
    },
    Superchat {
        kind: "Yellow",
        color: [250.0 / 255.0, 1.0, 141.0 / 255.0, 1.0],
        lifetime: 2.2,
        common: 0,
        super_chat: 2,
        angel: 5,
        fever: 15,
    },
    Superchat {
        kind: "Orange",
        color: [1.0, 202.0 / 255.0, 16.0 / 255.0, 1.0],
        lifetime: 2.2,
        common: 0,
        super_chat: 1,
        angel: 3,
        fever: 15,
    },
    Superchat {
        kind: "Magenta",
        color: [234.0 / 255.0, 160.0 / 255.0, 232.0 / 255.0, 1.0],
        lifetime: 3.0,
        common: 0,
        super_chat: 1,
        angel: 2,
        fever: 15,
    },
    Superchat {
        kind: "Red",
        color: [231.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0],
        lifetime: 4.0,
        common: 0,
        super_chat: 1,
        angel: 1,
        fever: 5,
    },
];

pub fn superchat_color(kind: &str) -> [f32; 4] {
    SUPERCHATS.iter().find(|s| s.kind == kind).map_or([1.0; 4], |s| s.color)
}

pub fn random_superchat(index: usize) -> &'static Superchat {
    &SUPERCHATS[index % SUPERCHATS.len()]
}

pub fn read_panel_background(uncontrollable: bool, start_read: bool) -> [f32; 4] {
    if uncontrollable || start_read {
        [0.8, 0.8, 0.8, 1.0]
    } else {
        [1.0, 1.0, 1.0, 0.0]
    }
}

pub const SUPERCHAT_ICONS: [&str; 5] = [
    "icon_bear_0.png",
    "icon_heart.png",
    "icon_mendako.png",
    "icon_pien_cat.png",
    "icon_tea.png",
];
pub const SUPERCHAT_ICON_SIZE: f32 = 100.0;
pub const SUPERCHAT_RISE_S: f32 = 0.2;
pub const SUPERCHAT_GROW_S: f32 = 0.4;
pub const SUPERCHAT_SHAKE_S: f32 = 2.0;
pub const SUPERCHAT_FALL_S: f32 = 0.4;
pub const SUPERCHAT_MOVE_S: f32 = SUPERCHAT_GROW_S + SUPERCHAT_SHAKE_S + SUPERCHAT_FALL_S;

pub fn superchat_move(t: f32, parent_h: f32) -> (f32, f32, f32) {
    let rise = SUPERCHAT_RISE_S;
    let shake_end = SUPERCHAT_GROW_S + SUPERCHAT_SHAKE_S;
    let fall = SUPERCHAT_FALL_S;
    if t <= 0.0 {
        return (0.0, 0.5, 0.0);
    }
    let scale = 1.0 - 0.5 * (1.0 - t / SUPERCHAT_GROW_S).max(0.0).powi(2);
    if t < rise {
        let x = t / rise;
        let ease = 1.0 - (1.0 - x) * (1.0 - x);
        return (60.0 * ease, scale, 0.0);
    }
    if t < SUPERCHAT_GROW_S {
        return (60.0, scale, 0.0);
    }
    if t < shake_end {
        let phase = t - SUPERCHAT_GROW_S;
        let strength = 20.0_f32.to_radians() * (1.0 - phase / SUPERCHAT_SHAKE_S);
        return (60.0, scale, (phase * 20.0).sin() * strength);
    }
    let x = ((t - shake_end) / fall).min(1.0);
    let ease = x * x;
    (60.0 - parent_h * ease, (1.0 - x).powi(2), 0.0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    Jimaku {
        text: String,
        anim: String,
        anti: Option<String>,
    },
    Comment(Comment),
    Sound {
        id: String,
        looped: bool,
    },
    Effect {
        id: String,
        inout: String,
    },
}

pub fn stream_background(
    follower: i32,
    day: i32,
    alpha: &str,
    level: i32,
    ending: Option<&str>,
    horror: bool,
) -> &'static str {
    let mut bg = "bg_stream.png";
    if follower > 100_000 && day > 14 {
        bg = "bg_stream_shield_silver.png";
    }
    if follower > 1_000_000 && day > 27 {
        bg = "bg_stream_shield_gold.png";
    }
    if alpha == "Angel" {
        bg = match level {
            1 => "bg_stream_angel_lv1.png",
            2 => "bg_stream_angel_lv2.png",
            3 => "bg_stream_angel_lv3.png",
            4 => "bg_stream_angel_lv4.png",
            _ => "bg_stream_angel_lv5.png",
        };
    }
    if ending == Some("Kyouso") {
        bg = "bg_stream_kyouso.png";
    }
    if horror && day >= 28 {
        bg = "bg_stream_horror.png";
    }
    match ending {
        Some("Happy") => bg = "bg_stream_mansion.png",
        Some("Ntr") => bg = "stream_cho_ntr_011_0.png",
        Some("Sucide") => bg = "bg_stream_sayonara_002.png",
        _ => {}
    }
    bg
}

pub fn stream_no_chair(day: i32, alpha: &str, level: i32) -> bool {
    day < 11 || (alpha == "Hnahaisin" && level == 4) || (alpha == "ASMR" && level == 5) || alpha == "Angel"
}

#[derive(Debug, Clone)]
struct Pending {
    item: Item,
}

pub struct Session {
    pub name: String,
    pub title: String,
    pub anti: Option<String>,
    queue: VecDeque<Pending>,
    pub comments: Vec<Comment>,
    pub read_list: Vec<Comment>,
    pub is_start_read: bool,
    next_id: u32,
    alpha: String,
    level: i32,

    lang: Lang,

    pub speed: i32,

    start_speed: i32,

    hayakuti: bool,

    base_speed: i32,
    clock: timing::CueClock,

    scenario_len: usize,

    pub watcher: i32,

    pub progress: f32,

    pub uncontrollable: bool,

    pub is_oiwai: bool,

    pub delete_blocked: bool,

    pub ending: Option<String>,

    pub speed_locked: bool,

    pub bgm: Option<&'static str>,

    pub bgm_looped: bool,

    pub bgm_started: bool,
}

fn join_texts(ids: &[String], t: &Table, lang: Lang) -> String {
    ids.iter()
        .filter_map(|i| stream::talk(t, i, lang))
        .collect::<Vec<_>>()
        .join("___")
}

pub fn scenario_bgm(name: &str) -> Option<&'static str> {
    Some(match name {
        "Ending_DarkAngel_haishin" => "BGM_InternetOverdose8bit",
        "Ending_Ginga_haishin" => "BGM_ending_ginga",
        "Ending_Grand_haishin" => "BGM_event_emo",
        "Ending_Ideon_haishin" => "BGM_ending_ideon",
        "Ending_kyouso_haishin" => "BGM_event_emo",
        "Ending_Ntr_Haishin" => "BGM_ending_kenjo",
        "Ending_Sucide_haishin" => "BGM_wind",
        "Haishin_Happyend" => "BGM_event_happy",
        "haishin_horror_day3" => "BGM_zarazaranoise_lv2",
        "haishin_horror_day5" => "BGM_horrornoise_B",
        "Netatip_Angel_Level1" | "Netatip_Angel_Level2" | "Netatip_Angel_Level3" | "Netatip_Angel_Level4" => {
            "BGM_event_emo"
        }
        "Netatip_Angel_Level5" => "BGM_InternetOverdose8bit",
        "Netatip_Angel_Level6" => "BGM_ending_grand",
        "Netatip_ASMR_Level5" => "BGM_ending_kenjo",
        "Netatip_Darkness_Level1" => "BGM_event_kincho",
        "Netatip_Darkness_Level2" => "BGM_event_yami",
        "Netatip_Gamejikkyou_Level5"
        | "Netatip_Kaidan_Level5"
        | "Netatip_Kaisetu_Level5"
        | "Netatip_Otakutalk_Level5"
        | "Netatip_Taiken_Level5"
        | "Netatip_Zatudan_Level5" => "BGM_endng_normal",
        "Netatip_Imbouron_Level5" => "BGM_event_happy",
        "Netatip_PR_Level5" => "BGM_ending_kenjo",
        "Netatip_Yamihaishin_Level5" => "BGM_event_kincho",
        _ => return None,
    })
}

pub fn scenario_bgm_looped(name: &str) -> bool {
    !matches!(
        name,
        "Ending_Ginga_haishin" | "Ending_Ideon_haishin" | "Ending_Ntr_Haishin"
    )
}

pub fn dark_cast_active(ending: Option<&str>, windows: &crate::windows::Windows) -> bool {
    matches!(ending, Some("Grand" | "Ginga" | "KowaiInternet"))
        && windows.is_app_open("LiveDark")
        && !windows.is_app_open("EndingDialog")
}

pub fn finish_dark_cast(game: &mut crate::game::Game) {
    let id = match game.flags.now_ending_name.as_deref() {
        Some("Grand") => "Ending_Grand",
        Some("Ginga") => {
            game.haishin_clean();
            game.windows.close_app("LiveDark");
            "Ending_Ginga"
        }
        Some("KowaiInternet") => "Ending_KowaiInternet",
        _ => return,
    };
    game.windows.new_window("EndingDialog", true);
    game.windows.uncloseable("EndingDialog");
    if !game.achievements.iter().any(|a| a == id) {
        game.achievements.push(id.into());
    }
}

pub fn finish_scenario(game: &mut crate::game::Game, scenario: Option<&str>) {
    if scenario == Some("Netatip_Yamihaishin_Level3") {
        game.flags.kyuusi_count = 3;
    }
}

pub fn bind_cast_ending(game: &mut crate::game::Game, session: &mut Session) -> &'static str {
    if session.name == "Ending_kyouso_haishin" {
        game.flags.now_ending = true;
        game.flags.now_ending_name = Some("Kyouso".into());
    }
    let clip = crate::webcam::haishin_first_animation(
        game.status.get(crate::status::StatusType::DayIndex),
        game.flags.now_ending_name.as_deref(),
        game.flags.is_horror,
        &session.alpha,
        session.level,
    );
    if session.name == "haishin_horror_day2" {
        game.flags.now_ending_name = Some("KowaiInternet".into());
    }
    session.ending = game.flags.now_ending_name.clone();
    clip
}

pub fn scenario_tick_ready(broadcast_open: bool, bank_ad: bool) -> bool {
    broadcast_open && !bank_ad
}

pub fn start_cast_bgm_after_bank(scenario_bgm_started: bool, day: i32, followers: i32) -> Option<&'static str> {
    (!scenario_bgm_started).then(|| crate::audio::start_cast_bgm(day, followers))
}

pub fn scenario_next(name: &str) -> Option<&'static str> {
    Some(match name {
        "Netatip_Yamihaishin_Level5" => "Ending_Yami_AfterHaishin",
        "Haishin_Happyend" => "Ending_Happy_AfterHaishin",
        "Ending_Ideon_haishin" => "Ending_Ideon_afterHaishin",
        "Ending_Ntr_Haishin" => "Ending_Ntr_AfterHaishin",
        "haishin_horror_day1" => "TimePassing1",
        "haishin_horror_day2" => "Scenario_horror_day2_Afterhaisin",

        "haishin_horror_day3" => "TimePassing1",
        "haishin_horror_day4" => "Scenario_horror_day4_Afterhaisin",
        _ => return None,
    })
}

pub fn stream_end_se(ending: Option<&str>, lang: Lang) -> bool {
    if matches!(
        ending,
        Some("Meta" | "KowaiInternet" | "Kyouso" | "Grand" | "Sucide" | "Ginga" | "DarkAngel")
    ) {
        return false;
    }
    !(ending == Some("Yami") && lang == Lang::Jp)
}

pub fn scenario_uncontrollable(name: &str) -> bool {
    matches!(
        name,
        "Ending_DarkAngel_haishin"
            | "Ending_Ginga_haishin"
            | "Ending_Ideon_haishin"
            | "Ending_kyouso_haishin"
            | "Ending_Meta_haishin"
            | "Ending_Ntr_Haishin"
            | "Ending_Sucide_haishin"
            | "haishin_horror_day1"
            | "haishin_horror_day2"
            | "haishin_horror_day3"
            | "haishin_horror_day4"
    )
}

pub fn scenario_oiwai(name: &str) -> bool {
    matches!(
        name,
        "Haishin_Happyend"
            | "Netatip_Angel_Level1"
            | "Netatip_Angel_Level2"
            | "Netatip_Angel_Level3"
            | "Netatip_Angel_Level4"
            | "Netatip_Angel_Level5"
            | "Netatip_Angel_Level6"
            | "Netatip_ASMR_Level5"
            | "Netatip_Darkness_Level1"
            | "Netatip_Darkness_Level2"
            | "Netatip_Gamejikkyou_Level5"
            | "Netatip_Imbouron_Level5"
            | "Netatip_Kaidan_Level5"
            | "Netatip_Kaisetu_Level5"
            | "Netatip_Otakutalk_Level5"
            | "Netatip_PR_Level5"
            | "Netatip_Taiken_Level5"
            | "Netatip_Yamihaishin_Level5"
            | "Netatip_Zatudan_Level5"
    )
}

impl Session {
    pub fn new(
        name: &str,
        all: &HashMap<String, Scenario>,
        ten: &Table,
        alpha: &str,
        level: i32,
        en: bool,
    ) -> Option<Self> {
        Self::new_lang(name, all, ten, alpha, level, if en { Lang::En } else { Lang::Jp })
    }

    pub fn new_lang(
        name: &str,
        all: &HashMap<String, Scenario>,
        ten: &Table,
        alpha: &str,
        level: i32,
        lang: Lang,
    ) -> Option<Self> {
        let s = all.get(name)?;
        Some(Self {
            name: name.to_string(),
            title: s
                .title_literal
                .clone()
                .unwrap_or_else(|| join_texts(&s.title, ten, lang)),
            anti: None,
            queue: s.items.iter().cloned().map(|item| Pending { item }).collect(),
            comments: vec![],
            read_list: vec![],
            is_start_read: false,
            next_id: 1,
            alpha: alpha.to_string(),
            level,
            lang,
            speed: 0,
            start_speed: TOGGLED_BASE_SPEED,
            hayakuti: false,
            base_speed: TOGGLED_BASE_SPEED,
            clock: timing::CueClock::default(),
            scenario_len: s.items.len(),
            watcher: 0,
            progress: 0.0,
            uncontrollable: scenario_uncontrollable(name),
            is_oiwai: scenario_oiwai(name),
            delete_blocked: false,
            ending: None,

            speed_locked: name == "Ending_Ideon_haishin",
            bgm: scenario_bgm(name),
            bgm_looped: scenario_bgm_looped(name),
            bgm_started: false,
        })
    }

    pub fn update_detail(&mut self, roll: &mut dyn FnMut(u32) -> u32) {
        self.watcher += roll(3) as i32 - 1;
    }

    pub fn init_watcher(&mut self, followers: i32) {
        self.watcher = (followers / 5).max(192);
        match self.ending.as_deref() {
            Some("DarkAngel") => self.watcher = 1_000_422,
            Some("Ideon") => self.watcher = 100_000_000,
            _ => {}
        }
    }

    pub fn start_with_speed(&mut self, saved: i32) {
        let speed = if self.name == "Ending_Ideon_haishin" {
            if self.lang == Lang::En {
                3
            } else {
                0
            }
        } else {
            saved
        };
        self.set_speed(speed);
    }

    pub fn set_speed(&mut self, speed: i32) {
        self.speed = speed;
        match speed {
            0 => {
                self.start_speed = TOGGLED_BASE_SPEED;
                self.hayakuti = false;
            }
            1 => {
                self.start_speed = TOGGLED_BASE_SPEED / 3;
                self.hayakuti = true;
            }
            3 => {
                self.start_speed = (TOGGLED_BASE_SPEED as f32 / 1.1).ceil() as i32;
                self.hayakuti = true;
            }
            _ => {
                self.start_speed = TOGGLED_BASE_SPEED / 10;
                self.hayakuti = true;
            }
        }
    }

    pub fn toggle_speed(&mut self) {
        if self.speed_locked {
            return;
        }
        self.set_speed((self.speed + 1) % 3);
    }

    pub fn down_speed(&mut self) {
        if !self.speed_locked {
            self.set_speed((self.speed - 1) % 3);
        }
    }

    pub fn skip(&mut self) {
        self.clock.skip_after_caption = self.clock.caption;
        self.base_speed = 1;
        self.queue.clear();
        self.queue.push_back(Pending {
            item: Item::Sound {
                id: "SE_piyo".into(),
                looped: false,
            },
        });
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn remaining(&self) -> usize {
        self.queue.len()
    }

    pub fn finished(&self) -> bool {
        self.queue.is_empty()
    }

    fn lang(&self) -> Lang {
        self.lang
    }

    #[allow(clippy::too_many_arguments)]
    fn new_comment(
        &mut self,
        text: String,
        stat: Option<(StatusType, i32)>,
        henji: Vec<String>,
        henji_anim: Vec<String>,
        color: Option<String>,
        click: CommentKind,
        add: i32,
    ) -> Comment {
        let c = Comment {
            id: self.next_id,
            text,
            stat,
            henji,
            henji_anim,
            color,
            click,
            add_tension: add,
            deleted: false,
            picked: false,
        };
        self.next_id += 1;
        c
    }

    pub fn play_one(
        &mut self,
        followers: i32,
        ten: &Table,
        kuso: &Table,
        mobs: &Table,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Option<Step> {
        self.play_item(followers, ten, kuso, mobs, roll)
            .map(|(outs, delay_ms, typing, _)| Step { outs, delay_ms, typing })
    }

    pub fn play_to_next_serihu(
        &mut self,
        followers: i32,
        ten: &Table,
        kuso: &Table,
        mobs: &Table,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Vec<Out> {
        let mut out = vec![];
        while let Some((outs, _, _, is_jimaku)) = self.play_item(followers, ten, kuso, mobs, roll) {
            out.extend(outs);
            if is_jimaku {
                break;
            }
        }
        out
    }

    #[allow(clippy::type_complexity)]
    fn play_item(
        &mut self,
        followers: i32,
        ten: &Table,
        kuso: &Table,
        mobs: &Table,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Option<(Vec<Out>, u32, Option<Typing>, bool)> {
        let p = self.queue.pop_front()?;
        let lang = self.lang();
        let mut outs = vec![];
        let mut typing = None;
        let mut is_jimaku = false;

        self.scenario_len = self.scenario_len.max(1);
        let delay_ms;
        match p.item {
            Item::Jimaku {
                text,
                literal,
                anim,
                anti,
                ..
            } => {
                let mut t = join_texts(&text, ten, lang);
                if t.is_empty() {
                    t = literal.join("");
                }
                self.base_speed = self.start_speed;
                let per_char_ms = if self.hayakuti { 20 } else { 50 };

                let chars = t.encode_utf16().count();
                typing = Some(Typing { chars, per_char_ms });

                delay_ms = chars as u32 * per_char_ms + FAST / 8 + self.base_speed.max(1) as u32;
                is_jimaku = true;
                outs.push(Out::Jimaku {
                    text: display_text(&t),
                    anim: anim.into_iter().find(|a| !a.is_empty()).unwrap_or_default(),
                    anti: (!anti.is_empty()).then(|| join_texts(&anti, ten, lang)),
                });
            }
            Item::Comment {
                text,
                literal,
                bad,
                stat,
                delta,
                add,
                henji,
                henji_anim,
                color,
            } => {
                let mut t = join_texts(&text, kuso, lang);
                if t.is_empty() {
                    t = literal.join("");
                }

                let st = if bad {
                    Some((StatusType::Stress, -1))
                } else {
                    stat.as_deref()
                        .and_then(StatusType::from_name)
                        .map(|s| (s, delta))
                        .or(Some((StatusType::Tension, 1)))
                };
                let reply = join_texts(&henji, ten, lang);
                let hen = reply_lines(&reply);
                let anims = henji_anim
                    .iter()
                    .flat_map(|a| a.split("___"))
                    .map(str::to_owned)
                    .collect();
                self.update_detail(roll);

                let color = color.filter(|kind| kind != "White");
                let oiwai_pick = color.is_none() && (!reply.is_empty() || (self.is_oiwai && roll(3) < 2));
                let click = if color.is_some() {
                    CommentKind::Super
                } else if oiwai_pick {
                    CommentKind::Pickable
                } else {
                    CommentKind::Deletable
                };
                let color = if color.is_some() {
                    color
                } else if click == CommentKind::Pickable {
                    Some(
                        random_superchat(roll(SUPERCHATS.len() as u32) as usize)
                            .kind
                            .to_string(),
                    )
                } else {
                    None
                };
                let c = self.new_comment(t.clone(), st, hen, anims, color, click, add);
                self.comments.push(c.clone());

                if self.ending.as_deref() != Some("Meta") {
                    self.progress = (1.0 - (self.queue.len() + 1) as f32 / self.scenario_len as f32).max(0.0);
                }
                let mut speed = (self.start_speed / 14) * t.encode_utf16().count() as i32;
                if self.lang == Lang::En {
                    match self.ending.as_deref() {
                        Some("Ideon") => speed = (speed as f32 / 2.5).ceil() as i32,
                        Some("Ginga") => speed = (speed as f32 / 2.0).ceil() as i32,
                        _ => {}
                    }
                }
                self.base_speed = speed;
                delay_ms = self.base_speed as u32;
                outs.push(Out::Comment(c));
            }
            Item::Mob { pos } => {
                self.base_speed = 1;
                outs.extend(self.add_mob(&pos, followers, mobs, roll));
                delay_ms = 1;
            }
            Item::Read => {
                self.read_comments(ten, roll);
                self.base_speed = 1;
                delay_ms = 1;
            }
            Item::Sound { id, looped } => {
                delay_ms = self.base_speed.max(1) as u32;
                outs.push(Out::Sound { id, looped });
            }
            Item::Effect { id, inout } => {
                self.base_speed = 1;
                delay_ms = 1;
                outs.push(Out::Effect { id, inout });
            }
        }
        Some((outs, delay_ms, typing, is_jimaku))
    }

    fn add_mob(&mut self, pos: &str, followers: i32, mobs: &Table, roll: &mut dyn FnMut(u32) -> u32) -> Vec<Out> {
        if pos == "rainbow" {
            for (i, c) in ["Blue", "Cyan", "LightGreen", "Yellow", "Orange", "Magenta", "Red"]
                .iter()
                .enumerate()
            {
                self.queue.insert(
                    i,
                    Pending {
                        item: Item::Comment {
                            text: vec![],
                            literal: vec![String::new()],
                            bad: false,
                            stat: None,
                            delta: 1,
                            add: 0,
                            henji: vec![],
                            henji_anim: vec![],
                            color: Some(c.to_string()),
                        },
                    },
                );
            }
            return vec![];
        }
        let n = stream::comment_count(followers, self.level);
        let pool = stream::mob_pool(mobs, pos, followers);
        for i in 0..n {
            if let Some(r) = stream::pick_mob(&pool, roll) {
                let lit = body(r, self.lang()).to_string();
                self.queue.insert(
                    i,
                    Pending {
                        item: Item::Comment {
                            text: vec![],
                            literal: vec![lit],
                            bad: false,
                            stat: None,
                            delta: 0,
                            add: 0,
                            henji: vec![],
                            henji_anim: vec![],
                            color: None,
                        },
                    },
                );
            }
        }
        vec![]
    }

    fn read_comments(&mut self, ten: &Table, roll: &mut dyn FnMut(u32) -> u32) {
        self.is_start_read = true;
        self.clear_hover();
        if self.read_list.is_empty() {
            return;
        }
        let lang = self.lang();
        let (open, close) = if self.lang == Lang::En {
            ("“", "”")
        } else {
            ("「", "」")
        };
        let mut list: Vec<Item> = vec![];
        if yomi_reaction_exists(&self.alpha, self.level) {
            let id = format!("StartRead_{:03}", roll(9) + 1);
            list.push(Item::Jimaku {
                text: vec![id],
                literal: vec![],
                anim: vec![read_animation(&self.alpha, self.level)],
                anti: vec![],
                add: 0,
            });
        }
        let _ = (ten, lang);
        for c in &self.read_list {
            list.push(Item::Jimaku {
                text: vec![],
                literal: vec![format!("{open}{}{close}", c.text)],
                anim: vec![],
                anti: vec![],
                add: c.add_tension,
            });
            for (j, h) in c.henji.iter().enumerate() {
                let anim = c
                    .henji_anim
                    .get(j)
                    .or_else(|| c.henji_anim.last())
                    .cloned()
                    .unwrap_or_default();
                list.push(Item::Jimaku {
                    text: vec![],
                    literal: vec![h.clone()],
                    anim: vec![anim],
                    anti: vec![],
                    add: 0,
                });
            }
        }
        for (i, item) in list.into_iter().enumerate() {
            self.queue.insert(i, Pending { item });
        }
    }

    fn active_reaction(&self) -> bool {
        !self.is_start_read && !self.uncontrollable && !self.is_oiwai
    }

    fn comment_for_action(&mut self, id: u32, kind: CommentKind) -> Option<&mut Comment> {
        if !self.active_reaction() {
            self.clear_hover();
            return None;
        }
        if kind == CommentKind::Deletable && self.delete_blocked {
            return None;
        }
        let c = self.comments.iter_mut().find(|c| c.id == id)?;
        if c.deleted || c.picked || c.kind() != kind {
            return None;
        }
        self.clock.hovering = false;
        self.base_speed = self.start_speed;
        Some(c)
    }

    pub fn delete_comment(&mut self, id: u32, st: &mut StatusManager) -> bool {
        let Some(c) = self.comment_for_action(id, CommentKind::Deletable) else {
            return false;
        };
        c.deleted = true;
        if let Some((s, d)) = c.stat {
            if d != 0 && s != StatusType::Tension {
                st.update(s, d);
            }
        }
        true
    }

    pub fn pick_comment(&mut self, id: u32) -> bool {
        let pending = !self.queue.is_empty();
        let Some(c) = self.comment_for_action(id, CommentKind::Pickable) else {
            return false;
        };
        c.picked = true;
        if !pending {
            return false;
        }
        let mut read = c.clone();
        if self.read_list.len() >= 2 {
            self.read_list.remove(0);
        }
        read.color = None;
        self.read_list.push(read);
        true
    }
}

fn reply_lines(reply: &str) -> Vec<String> {
    reply
        .split("___")
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn display_text(t: &str) -> String {
    t.replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

pub fn horror_comment_text(text: &str, lang: crate::stream::Lang) -> String {
    if lang == crate::stream::Lang::En {
        "縺溘☆縺代※".into()
    } else {
        encoding_rs::SHIFT_JIS
            .decode_without_bom_handling(text.as_bytes())
            .0
            .into_owned()
    }
}

pub fn comment_delete_tint(elapsed: f32) -> [f32; 4] {
    let remaining = (1.0 - elapsed.max(0.0) / 0.4).clamp(0.0, 1.0);
    let remaining = remaining * remaining;
    [remaining, remaining, remaining, remaining]
}

pub fn slot_height_measured(text: &str, superchat: bool, measure: &dyn Fn(&str, f32) -> f32) -> f32 {
    if superchat {
        10.0
    } else {
        30.0 * crate::scene::wrap_measure(&display_text(text), 296.0, 24.0, measure)
            .len()
            .max(1) as f32
    }
}

pub fn slot_height(text: &str, superchat: bool) -> f32 {
    if superchat {
        10.0
    } else {
        30.0 * crate::ui::wrap_px(&display_text(text), 296.0, 24.0).len().max(1) as f32
    }
}

#[cfg(test)]
mod cues_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn horror_hover_corrupts_utf8_as_shift_jis_except_english() {
        assert_eq!(
            super::horror_comment_text("助けて", crate::stream::Lang::En),
            "縺溘☆縺代※"
        );
        assert_eq!(super::horror_comment_text("test", crate::stream::Lang::Jp), "test");
        assert_eq!(super::horror_comment_text("あ", crate::stream::Lang::Jp), "縺�");
    }

    #[test]
    fn comment_deletion_tweens_to_transparent_black_in_four_tenths() {
        assert_eq!(super::comment_delete_tint(0.0), [1.0; 4]);
        assert_eq!(super::comment_delete_tint(0.2), [0.25; 4]);
        assert_eq!(super::comment_delete_tint(0.4), [0.0; 4]);
        assert_eq!(super::comment_delete_tint(1.0), [0.0; 4]);
    }
    use super::*;
    use crate::master;

    fn ctx<'a>() -> StreamCtx<'a> {
        StreamCtx {
            day: 5,
            loop_count: 0,
            now_ending: None,
            is_gedatsu: false,
            is_horror: false,
            alpha: "Zatudan",
            level: 1,
        }
    }

    #[test]
    fn taiken2_anti_comments_are_separate_from_subtitles_and_chat() {
        let all = scenarios();
        let ten = master::ten_comment();
        let kuso = master::kuso_comment();
        let mobs = master::mob_comment();
        let mut session = Session::new_lang("Netatip_Taiken_Level2", &all, &ten, "Taiken", 2, Lang::En).unwrap();
        let mut expected = ["Taiken2_Anti004", "Taiken2_Anti005", "Taiken2_Anti006"].into_iter();
        let mut needs_clear = false;
        while let Some(step) = session.play_one(100, &ten, &kuso, &mobs, &mut |_| 0) {
            for out in step.outs {
                if let Out::Jimaku { text, anti, .. } = out {
                    if let Some(anti) = anti {
                        assert!(text.is_empty());
                        assert_eq!(anti, stream::talk(&ten, expected.next().unwrap(), Lang::En).unwrap());
                        assert!(!needs_clear);
                        needs_clear = true;
                    } else if needs_clear {
                        assert!(!text.is_empty());
                        needs_clear = false;
                    }
                }
            }
        }
        assert!(expected.next().is_none() && !needs_clear);
    }

    #[test]
    fn extracted_scenarios_are_complete() {
        let s = scenarios();
        assert_eq!(s.len(), 83);
        assert_eq!(s.values().map(|x| x.items.len()).sum::<usize>(), 3232);
        let ten = master::ten_comment();
        let kuso = master::kuso_comment();
        for (name, sc) in &s {
            for i in &sc.items {
                let (ids, table): (Vec<&String>, &Table) = match i {
                    Item::Jimaku { text, anti, .. } => (text.iter().chain(anti).collect(), &ten),
                    Item::Comment { text, henji, .. } => (text.iter().chain(henji.iter()).collect(), &kuso),
                    _ => continue,
                };
                for id in ids {
                    assert!(table.find(id).is_some() || ten.find(id).is_some(), "{name}: {id}");
                }
            }
        }
    }

    #[test]
    fn scenario_waits_for_broadcast_window() {
        assert!(!scenario_tick_ready(false, true), "банк + окна нет");
        assert!(
            !scenario_tick_ready(false, false),
            "порт снял bank_ad, но startCast ещё не открыл окно"
        );
        assert!(!scenario_tick_ready(true, true), "банк ещё идёт");
        assert!(scenario_tick_ready(true, false), "окно открыто — можно");

        let mut ch = crate::audio::Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        assert!(!scenario_tick_ready(false, false));
        ch.switch_bgm("BGM_event_emo");
        assert_eq!(ch.bgm.as_deref(), Some("BGM_event_emo"), "трек сценария последний");
    }

    #[test]
    fn bank_click_does_not_restore_mainloop_over_holiday_bgm() {
        let cast = crate::audio::start_cast_bgm(5, 10_000);
        let holiday = scenario_bgm("Netatip_Angel_Level1").unwrap();
        assert_eq!(holiday, "BGM_event_emo");
        let mut ch = crate::audio::Channels::default();
        ch.switch_bgm(cast);

        assert_eq!(
            ch.switch_bgm("BANK_bank"),
            crate::audio::BgmUpdate::Switched {
                previous: Some(cast.into())
            }
        );
        assert!(!scenario_tick_ready(false, false), "до окна Broadcast сценарий молчит");

        assert_eq!(start_cast_bgm_after_bank(false, 5, 10_000), Some(cast));
        assert_eq!(
            ch.switch_bgm(cast),
            crate::audio::BgmUpdate::Switched {
                previous: Some("BANK_bank".into())
            }
        );
        assert_eq!(
            ch.switch_bgm(holiday),
            crate::audio::BgmUpdate::Switched {
                previous: Some(cast.into())
            }
        );
        assert_eq!(
            ch.bgm.as_deref(),
            Some(holiday),
            "звучит ровно один трек — трек сценария"
        );

        assert_eq!(start_cast_bgm_after_bank(true, 5, 10_000), None);
        assert_eq!(
            ch.bgm.as_deref(),
            Some(holiday),
            "дневной mainloop не затирает праздничный трек"
        );

        assert_eq!(scenario_bgm("Haishin_Day0"), None);
        assert_eq!(start_cast_bgm_after_bank(false, 1, 1), Some("BGM_mainloop_kenjo"));

        let c = crate::audio::catalog();
        let vol = |id: &str| crate::audio::find(&c, id).unwrap().volume();
        assert!(vol(holiday) > vol(cast), "{} vs {}", vol(holiday), vol(cast));
    }

    #[test]
    fn scenario_bgm_matches_decomp() {
        assert_eq!(scenario_bgm("Netatip_Darkness_Level1"), Some("BGM_event_kincho"));
        assert_eq!(scenario_bgm("Netatip_Darkness_Level2"), Some("BGM_event_yami"));

        assert_eq!(scenario_bgm("Netatip_Angel_Level5"), Some("BGM_InternetOverdose8bit"));
        assert_eq!(scenario_bgm("Netatip_Angel_Level1"), Some("BGM_event_emo"));
        assert_eq!(scenario_bgm("Netatip_Angel_Level6"), Some("BGM_ending_grand"));

        assert_eq!(scenario_bgm("Ending_Sucide_haishin"), Some("BGM_wind"));
        assert_eq!(scenario_bgm("Haishin_Happyend"), Some("BGM_event_happy"));

        assert_eq!(scenario_bgm("haishin_horror_day3"), Some("BGM_zarazaranoise_lv2"));
        assert_eq!(scenario_bgm("haishin_horror_day5"), Some("BGM_horrornoise_B"));

        assert_eq!(scenario_bgm("Netatip_Zatudan_Level5"), Some("BGM_endng_normal"));
        assert_eq!(scenario_bgm("Netatip_Zatudan_Level1"), None);

        assert_eq!(scenario_bgm("Haishin_Day0"), None);
        assert_eq!(scenario_bgm("Ending_Meta_haishin"), None);
        assert_eq!(scenario_bgm("haishin_horror_day1"), None);

        let catalog = crate::audio::catalog();
        let sound_ids: Vec<&str> = catalog.iter().map(|s| s.id.as_str()).collect();
        for name in scenarios().keys() {
            if let Some(b) = scenario_bgm(name) {
                assert!(sound_ids.contains(&b), "{name}: {b} нет в sounds.json");
            }
        }

        assert_eq!(scenarios().keys().filter(|n| scenario_bgm(n).is_some()).count(), 28);

        let (s, _ten, _kuso, _mobs) = session();
        assert_eq!(s.bgm, scenario_bgm(&s.name));
        assert!(!s.bgm_started);
    }

    #[test]
    fn angel1_switches_start_cast_music_to_event_emo_once() {
        let cast = crate::audio::start_cast_bgm(3, 10_000);
        assert_eq!(cast, "BGM_mainloop_yami");
        let scenario = scenario_bgm("Netatip_Angel_Level1").unwrap();
        assert_eq!(scenario, "BGM_event_emo");
        let mut ch = crate::audio::Channels::default();
        assert_eq!(
            ch.switch_bgm(cast),
            crate::audio::BgmUpdate::Switched { previous: None }
        );
        assert_eq!(
            ch.switch_bgm(scenario),
            crate::audio::BgmUpdate::Switched {
                previous: Some(cast.into())
            }
        );

        assert_eq!(ch.switch_bgm(scenario), crate::audio::BgmUpdate::Unchanged);
        assert_eq!(ch.bgm.as_deref(), Some("BGM_event_emo"));

        assert_eq!(crate::audio::channel_gain(crate::audio::BGM_VOLUME_DEFAULT), 0.6);
    }

    #[test]
    fn scenario_bgm_loop_flag_matches_decomp() {
        for n in [
            "Netatip_Angel_Level1",
            "Netatip_Angel_Level5",
            "Netatip_Angel_Level6",
            "Haishin_Happyend",
            "Netatip_Zatudan_Level5",
            "haishin_horror_day5",
        ] {
            assert!(scenario_bgm_looped(n), "{n}");
        }

        for n in ["Ending_Ginga_haishin", "Ending_Ideon_haishin", "Ending_Ntr_Haishin"] {
            assert!(!scenario_bgm_looped(n), "{n}");
        }

        let (s, _ten, _kuso, _mobs) = session();
        assert_eq!(s.bgm_looped, scenario_bgm_looped(&s.name));
        let all = scenarios();
        let ten = master::ten_comment();
        let angel = Session::new("Netatip_Angel_Level1", &all, &ten, "Angel", 1, true).unwrap();
        assert_eq!(angel.bgm, Some("BGM_event_emo"));
        assert!(angel.bgm_looped);
    }

    #[test]
    fn stream_end_se_follows_tenchan_on_end_stream() {
        assert!(stream_end_se(None, Lang::Ru));
        assert!(stream_end_se(Some("Happy"), Lang::Ru));
        assert!(
            !stream_end_se(Some("DarkAngel"), Lang::Ru),
            "DarkAngel показывает cover, без звука"
        );
        for e in ["Meta", "KowaiInternet", "Kyouso", "Grand", "Sucide", "Ginga"] {
            assert!(!stream_end_se(Some(e), Lang::Ru), "{e}");
        }

        assert!(!stream_end_se(Some("Yami"), Lang::Jp));
        assert!(stream_end_se(Some("Yami"), Lang::Ru));
    }

    #[test]
    fn scenario_next_matches_decomp() {
        assert_eq!(
            scenario_next("Netatip_Yamihaishin_Level5"),
            Some("Ending_Yami_AfterHaishin")
        );
        assert_eq!(scenario_next("Haishin_Happyend"), Some("Ending_Happy_AfterHaishin"));
        assert_eq!(scenario_next("Ending_Ideon_haishin"), Some("Ending_Ideon_afterHaishin"));
        assert_eq!(scenario_next("Ending_Ntr_Haishin"), Some("Ending_Ntr_AfterHaishin"));

        assert_eq!(scenario_next("haishin_horror_day1"), Some("TimePassing1"));
        assert_eq!(
            scenario_next("haishin_horror_day2"),
            Some("Scenario_horror_day2_Afterhaisin")
        );

        assert_eq!(scenario_next("haishin_horror_day3"), Some("TimePassing1"));
        assert_eq!(
            scenario_next("haishin_horror_day4"),
            Some("Scenario_horror_day4_Afterhaisin")
        );

        assert_eq!(scenario_next("Netatip_Darkness_Level1"), None);
        assert_eq!(scenario_next("Netatip_Yamihaishin_Level1"), None);
        assert_eq!(scenario_next("Haishin_Day0"), None);

        let all = scenarios();
        let scripts = std::fs::read_to_string("data/ending_scripts.json").unwrap();
        let runner_events: Vec<&str> = [
            "TimePassing1",
            "Scenario_horror_day2_Afterhaisin",
            "Scenario_horror_day4_Afterhaisin",
        ]
        .to_vec();
        for n in all.keys() {
            if let Some(e) = scenario_next(n) {
                assert!(
                    all.contains_key(e) || scripts.contains(&format!("\"{e}\"")) || runner_events.contains(&e),
                    "{n}: продолжение {e} нигде не найдено"
                );
            }
        }
    }

    #[test]
    fn scenario_selection_priority() {
        let all = scenarios();
        assert_eq!(choose_scenario(&ctx(), &all).as_deref(), Some("Netatip_Zatudan_Level1"));
        let mut c = ctx();
        c.alpha = "Nope";
        assert_eq!(choose_scenario(&c, &all), None);
        let mut c = ctx();
        c.day = 1;
        c.loop_count = 1;
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("Haishin_Day0"));
        let mut c = ctx();
        c.now_ending = Some("Happy");
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("Haishin_Happyend"));
        c.now_ending = Some("Meta");
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("Ending_Meta_haishin"));
        let mut c = ctx();
        c.is_gedatsu = true;
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("Ending_kyouso_haishin"));
        let mut c = ctx();
        c.is_horror = true;
        c.day = 27;
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("haishin_horror_day3"));
        c.day = 20;
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("Netatip_Zatudan_Level1"));
        for a in [
            "Zatudan",
            "Gamejikkyou",
            "Otakutalk",
            "Imbouron",
            "Kaidan",
            "ASMR",
            "Hnahaisin",
            "Kaisetu",
            "Taiken",
            "Yamihaishin",
            "PR",
            "Darkness",
        ] {
            let mut c = ctx();
            c.alpha = a;
            let _ = choose_scenario(&c, &all);
        }
    }

    #[test]
    fn read_animation_applies_unconditional_rules_outside_the_generated_table() {
        assert_eq!(read_animation("Angel", 0), "");
        assert_eq!(read_animation("None", 5), "");
        assert_eq!(read_animation("Kaisetu", 5), "");
        assert_eq!(read_animation("Kaisetu", 7), "stream_cho_reaction_yukkuri1");
        assert_eq!(read_animation("ASMR", 7), "stream_cho_reaction1");
    }

    #[test]
    fn read_animations_and_yomi_rules() {
        assert_eq!(read_animation("Zatudan", 1), "stream_cho_reaction1");
        assert_eq!(read_animation("ASMR", 2), "stream_cho_reaction_asmr1");
        assert_eq!(read_animation("PR", 1), "stream_cho_reaction_juice");
        assert_eq!(read_animation("Zatudan", 5), "");
        assert!(yomi_reaction_exists("Zatudan", 1));
        assert!(!yomi_reaction_exists("ASMR", 3));
        assert!(!yomi_reaction_exists("Angel", 1));
        assert!(!yomi_reaction_exists("Imbouron", 5));
    }

    #[test]
    fn yami_level_three_blocks_two_stream_nights_then_queues_recovery() {
        let mut game = crate::game::Game::new();
        game.status.set(StatusType::DayIndex, 12);
        let all = scenarios();
        let ten = crate::master::ten_comment();
        for level in [2, 3] {
            let name = format!("Netatip_Yamihaishin_Level{level}");
            let mut cast = Session::new(&name, &all, &ten, "Yamihaishin", level, true).unwrap();
            bind_cast_ending(&mut game, &mut cast);
            assert_eq!(game.flags.kyuusi_count, 0);
            finish_scenario(&mut game, Some(&cast.name));
            assert_eq!(game.flags.kyuusi_count, if level == 3 { 3 } else { 0 });
        }
        for remaining in [2, 1, 0] {
            game.status.set(StatusType::DayPart, 2);
            let events = game.run_time_passing_event(1);
            assert_eq!(game.flags.kyuusi_count, remaining);
            assert_eq!(events.iter().any(|e| e == "Event_hukkatu"), remaining == 0);
            game.pass_day();
            game.status.set(StatusType::DayPart, 2);
            assert_eq!(game.neta_choose_enabled(), remaining == 0);
        }
    }

    #[test]
    fn horror_cast_sets_name_after_first_clip_without_finishing_the_route() {
        let mut g = crate::game::Game::new();
        g.flags.is_horror = true;
        let all = scenarios();
        let ten = master::ten_comment();
        for day in 26..=28 {
            g.status.set(crate::status::StatusType::DayIndex, day);
            let name = format!("haishin_horror_day{}", day - 24);
            let mut cast = Session::new(&name, &all, &ten, "", 0, true).unwrap();
            let clip = bind_cast_ending(&mut g, &mut cast);
            assert_eq!(
                clip,
                if day == 26 {
                    "stream_cho_kashikoma"
                } else {
                    "stream_cho_horror_iei"
                }
            );
            assert_eq!(cast.ending.as_deref(), Some("KowaiInternet"));
            assert!(!stream_end_se(cast.ending.as_deref(), crate::stream::Lang::En));
            assert!(!g.flags.now_ending);
            g.this_turn_midoku = true;
            assert!(!g.haishin_clean());
            assert_eq!(g.midokumushi, day - 25);
            assert!(g.achievements.is_empty());
        }
    }

    #[test]
    fn gedatsu_cast_sets_ending_before_playback() {
        let all = scenarios();
        let mut game = crate::game::Game::new();
        let mut c = ctx();
        c.is_gedatsu = true;
        let name = choose_scenario(&c, &all).unwrap();
        let mut s = Session::new(&name, &all, &master::ten_comment(), c.alpha, c.level, true).unwrap();
        bind_cast_ending(&mut game, &mut s);
        assert!(game.flags.now_ending);
        assert_eq!(s.ending.as_deref(), Some("Kyouso"));
        assert_eq!(game.flags.now_ending_name, s.ending);
    }

    fn session() -> (Session, Table, Table, Table) {
        let all = scenarios();
        let ten = master::ten_comment();
        let s = Session::new("Netatip_Zatudan_Level1", &all, &ten, "Zatudan", 1, true).unwrap();
        (s, ten, master::kusocomment_alias(), master::mob_comment())
    }

    #[test]
    fn plays_until_next_serihu_with_comments() {
        let (mut s, ten, kuso, mobs) = session();
        assert!(!s.title.is_empty());
        let o = s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        assert_eq!(o.len(), 1);
        let Out::Jimaku { text, anim, .. } = &o[0] else {
            panic!()
        };
        assert!(!text.is_empty());
        assert_eq!(anim, "stream_cho_akaruku_superchat");

        let o = s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        assert_eq!(o.iter().filter(|x| matches!(x, Out::Comment(_))).count(), 3);
        assert!(matches!(o.last(), Some(Out::Jimaku { .. })));
        assert_eq!(s.comments.len(), 3);
    }

    #[test]
    fn delete_bad_comment_reduces_stress_once() {
        let (mut s, ten, kuso, mobs) = session();
        s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 20);
        let bad = s.comments[0].clone();
        assert_eq!(bad.stat, Some((StatusType::Stress, -1)));
        assert_eq!(bad.kind(), CommentKind::Deletable);
        assert!(s.delete_comment(bad.id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 19);
        assert!(!s.delete_comment(bad.id, &mut st), "повторно нельзя");

        let ok = s.comments[1].clone();
        assert!(s.delete_comment(ok.id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 19);

        let pickable = s
            .comments
            .iter()
            .find(|c| c.kind() == CommentKind::Pickable)
            .cloned()
            .expect("Kuso016 с ответом");
        assert!(!s.delete_comment(pickable.id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 19);
    }

    #[test]
    fn ginga_train_opens_dark_cast_and_plays_to_completion() {
        let mut game = crate::game::Game::new();
        let mut c = ctx();
        c.now_ending = Some("Ginga");
        assert!(!dark_cast_active(c.now_ending, &game.windows));
        for (ms, fx) in crate::actionfx::effects("OdekakeGinga", &game.status, false, &mut |_| 0) {
            match fx {
                crate::actionfx::Fx::Window(app) => {
                    game.windows.new_window(&app, false);
                }
                crate::actionfx::Fx::Close(app) => game.windows.close_app(&app),
                _ => {}
            }
            if ms < 15000 {
                assert!(!dark_cast_active(c.now_ending, &game.windows));
            }
        }
        assert!(dark_cast_active(c.now_ending, &game.windows));
        let all = scenarios();
        let name = choose_scenario(&c, &all).unwrap();
        let (_, ten, kuso, mobs) = session();
        let mut stream = Session::new_lang(&name, &all, &ten, "", 0, Lang::Ru).unwrap();
        stream.ending = Some("Ginga".into());
        let mut captions = 0;
        for _ in 0..1000 {
            if stream.finished() {
                break;
            }
            let step = stream.play_one(10000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
            captions += step
                .outs
                .iter()
                .filter(|o| matches!(o, Out::Jimaku { text, .. } if !text.is_empty()))
                .count();
        }
        assert!(stream.finished() && captions > 1);
        game.windows.new_window("EndingDialog", false);
        assert!(!dark_cast_active(c.now_ending, &game.windows));
    }

    #[test]
    fn horror_day29_dialog_after_empty_caption() {
        let mut c = ctx();
        c.day = 29;
        c.is_horror = true;
        c.now_ending = Some("KowaiInternet");
        let all = scenarios();
        assert_eq!(choose_scenario(&c, &all).as_deref(), Some("haishin_horror_day5"));
        assert!(!horror_dialog_due(5000, 7336));
        assert!(horror_dialog_due(5000, 7337));
        for (ending, scenario) in [("Grand", "Ending_Grand_haishin"), ("Ginga", "Ending_Ginga_haishin")] {
            c.now_ending = Some(ending);
            assert_eq!(choose_scenario(&c, &all).as_deref(), Some(scenario));
        }
    }

    #[test]
    fn horror_day29_blocks_comment_deletion() {
        let (mut s, ten, kuso, mobs) = session();
        s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 20);
        let bad = s.comments[0].clone();

        s.delete_blocked = true;
        assert!(!s.delete_comment(bad.id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 20);
        assert!(!s.comments[0].deleted, "текст не погас");
        s.delete_blocked = false;
        assert!(s.delete_comment(bad.id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 19);
    }

    #[test]
    fn stream_background_follows_live_bg_view() {
        assert_eq!(stream_background(500, 5, "Zatudan", 1, None, false), "bg_stream.png");

        assert_eq!(
            stream_background(200_000, 15, "Zatudan", 1, None, false),
            "bg_stream_shield_silver.png"
        );
        assert_eq!(
            stream_background(2_000_000, 28, "Zatudan", 1, None, false),
            "bg_stream_shield_gold.png"
        );
        assert_eq!(
            stream_background(200_000, 14, "Zatudan", 1, None, false),
            "bg_stream.png"
        );

        assert_eq!(
            stream_background(0, 3, "Angel", 2, None, false),
            "bg_stream_angel_lv2.png"
        );
        assert_eq!(
            stream_background(0, 3, "Angel", 6, None, false),
            "bg_stream_angel_lv5.png"
        );

        assert_eq!(
            stream_background(0, 28, "Zatudan", 1, None, true),
            "bg_stream_horror.png"
        );
        assert_eq!(stream_background(0, 27, "Zatudan", 1, None, true), "bg_stream.png");
        assert_eq!(
            stream_background(0, 28, "Zatudan", 1, Some("Kyouso"), true),
            "bg_stream_horror.png"
        );
        assert_eq!(
            stream_background(0, 28, "Zatudan", 1, Some("Ntr"), true),
            "stream_cho_ntr_011_0.png"
        );
        assert_eq!(
            stream_background(0, 5, "Zatudan", 1, Some("Happy"), false),
            "bg_stream_mansion.png"
        );
        assert_eq!(
            stream_background(0, 5, "Zatudan", 1, Some("Sucide"), false),
            "bg_stream_sayonara_002.png"
        );

        assert!(stream_no_chair(3, "Zatudan", 1));
        assert!(stream_no_chair(20, "Angel", 1));
        assert!(!stream_no_chair(20, "Zatudan", 1));
        assert!(stream_no_chair(20, "ASMR", 5));
        assert!(!stream_no_chair(20, "ASMR", 4));
    }

    #[test]
    fn slot_height_uses_real_font_metric_for_line_count() {
        let measure = |s: &str, _size: f32| s.chars().count() as f32 * 10.0;
        assert_eq!(slot_height_measured("короткий", false, &measure), 30.0);
        assert_eq!(slot_height_measured(&"a".repeat(30), false, &measure), 60.0);
        assert_eq!(
            slot_height_measured("любой", true, &measure),
            10.0,
            "цветной суперчат — 10 px"
        );

        assert_eq!(slot_height_measured("раз<br>два", false, &measure), 60.0);
    }

    #[test]
    fn pick_comment_then_reading_inserts_quote_and_reply() {
        let (mut s, ten, kuso, mobs) = session();
        let mut seen_pickable = None;

        for _ in 0..8 {
            s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
            if let Some(c) = s.comments.iter().find(|c| c.kind() == CommentKind::Pickable) {
                seen_pickable = Some(c.clone());
                break;
            }
        }
        let c = seen_pickable.expect("в Zatudan_Level1 есть комментарии с ответом");
        assert!(s.pick_comment(c.id));
        assert_eq!(s.read_list.len(), 1);
        assert!(!s.pick_comment(c.id));
        let original = s.comments.iter().find(|item| item.id == c.id).unwrap();
        assert!(original.picked && !original.deleted);
        assert!(!s.read_list[0].deleted);
        let mut st = StatusManager::new();
        assert!(!s.delete_comment(c.id, &mut st), "подобранный уже не удалить");

        let mut got_quote = false;
        let mut got_reply = false;
        for _ in 0..30 {
            if s.finished() {
                break;
            }
            for o in s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0) {
                if let Out::Jimaku { text, .. } = o {
                    got_quote |= text.starts_with('“') && text.contains(&c.text);
                    got_reply |= c.henji.iter().any(|h| *h == text);
                }
            }
        }
        assert!(s.is_start_read);
        assert!(got_quote && got_reply);

        assert!(!s.delete_comment(1, &mut st));
    }

    #[test]
    fn rainbow_queue_expansion_keeps_slider_at_zero_until_it_catches_up() {
        let (mut s, ten, kuso, mobs) = session();
        s.add_mob("rainbow", 1000, &mobs, &mut |_| 0);
        for _ in 0..7 {
            s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
            assert_eq!(s.progress(), 0.0);
        }
    }

    #[test]
    fn mob_comments_count_follows_formula() {
        let (mut s, ten, kuso, mobs) = session();

        let before = s.remaining();
        s.add_mob("middle", 1000, &mobs, &mut |_| 0);
        assert_eq!(s.remaining(), before + 1);
        let mut s2 = Session::new("Netatip_Zatudan_Level1", &scenarios(), &ten, "Zatudan", 4, true).unwrap();
        let b2 = s2.remaining();
        s2.add_mob("middle", 1_000_000, &mobs, &mut |_| 0);
        assert_eq!(s2.remaining(), b2 + 12);
        s2.add_mob("rainbow", 1000, &mobs, &mut |_| 0);
        assert_eq!(s2.remaining(), b2 + 12 + 7);
        let _ = kuso;
    }

    #[test]
    fn whole_scenario_runs_to_end() {
        let (mut s, ten, kuso, mobs) = session();
        let mut n = 0;
        while !s.finished() {
            s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
            n += 1;
            assert!(n < 200);
        }
        assert_eq!(s.remaining(), 0);
    }

    #[test]
    fn meta_comment_preserves_slider_but_updates_internal_watcher() {
        let (mut s, ten, kuso, mobs) = session();
        s.ending = Some("Meta".into());
        s.progress = 0.5;
        s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert!(matches!(step.outs.as_slice(), [Out::Comment(_)]));
        assert_eq!(s.progress(), 0.5);
        assert_eq!(s.watcher, -1);
    }

    #[test]
    fn play_one_uses_source_timing() {
        let (mut s, ten, kuso, mobs) = session();

        let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert_eq!(step.outs.len(), 1);
        let Out::Jimaku { .. } = &step.outs[0] else {
            panic!("ждём реплику")
        };
        let t = step.typing.expect("у реплики есть печать");
        assert_eq!(t.per_char_ms, 50);
        assert_eq!(step.delay_ms, t.chars as u32 * 50 + FAST / 8 + 3000);

        let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert_eq!(step.outs.len(), 1);
        let Out::Comment(c) = &step.outs[0] else {
            panic!("ждём комментарий")
        };
        assert!(step.typing.is_none());
        assert_eq!(step.delay_ms, (3000 / 14) * c.text.encode_utf16().count() as u32);

        assert_eq!(s.watcher, -1);
        assert_eq!(s.progress(), 1.0 - (s.remaining() + 1) as f32 / 24.0);
    }

    #[test]
    fn ideon_uses_language_speed_instead_of_saved_speed() {
        for (lang, speed, delay) in [(Lang::En, 3, 2728), (Lang::Ru, 0, 3000), (Lang::Jp, 0, 3000)] {
            let mut s = Session::new_lang(
                "Ending_Ideon_haishin",
                &scenarios(),
                &master::ten_comment(),
                "Zatudan",
                1,
                lang,
            )
            .unwrap();
            s.start_with_speed(2);
            s.toggle_speed();
            s.down_speed();
            assert_eq!((s.speed, s.start_speed), (speed, delay));
        }
    }

    #[test]
    fn down_speed_preserves_live_signed_remainder_and_lock() {
        let (mut s, _, _, _) = session();
        s.down_speed();
        assert_eq!((s.speed, s.start_speed, s.hayakuti), (-1, 300, true));
        s.speed_locked = true;
        s.down_speed();
        assert_eq!(s.speed, -1);
        s.speed_locked = false;
        s.down_speed();
        assert_eq!(s.speed, -2);
        s.down_speed();
        assert_eq!((s.speed, s.start_speed, s.hayakuti), (0, 3000, false));
    }

    #[test]
    fn speed_toggle_matches_live_set_speed() {
        let (mut s, ten, kuso, mobs) = session();
        assert_eq!(s.speed, 0);
        s.set_speed(0);
        let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert_eq!(step.typing.unwrap().per_char_ms, 50);
        assert_eq!(step.delay_ms, step.typing.unwrap().chars as u32 * 50 + FAST / 8 + 3000);
        let (mut s, ten, kuso, mobs) = session();
        s.set_speed(1);
        assert_eq!(s.speed, 1);
        let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert_eq!(step.typing.unwrap().per_char_ms, 20);
        assert_eq!(step.delay_ms, step.typing.unwrap().chars as u32 * 20 + FAST / 8 + 1000);
        s.toggle_speed();
        assert_eq!(s.speed, 2);
        let (mut s2, ten, kuso, mobs) = session();
        s2.set_speed(2);
        let step = s2.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert_eq!(step.delay_ms, step.typing.unwrap().chars as u32 * 20 + FAST / 8 + 300);
        s.toggle_speed();
        assert_eq!(s.speed, 0, "Speed %= 3");

        let ten_t = master::ten_comment();
        let mut ideon = Session::new("Ending_Ideon_haishin", &scenarios(), &ten_t, "Zatudan", 1, true).unwrap();
        ideon.set_speed(0);
        ideon.toggle_speed();
        assert_eq!(ideon.speed, 0);
    }

    #[test]
    fn skip_replaces_scenario_with_piyo() {
        let (mut s, ten, kuso, mobs) = session();
        s.skip();
        assert_eq!(s.remaining(), 1);
        let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert!(matches!(&step.outs[0], Out::Sound { id, .. } if id == "SE_piyo"));
        assert_eq!(step.delay_ms, 1, "`SkipScenario` ставит BASESPEED = 1");
        assert!(s.finished());
    }

    #[test]
    fn watcher_starts_from_followers_and_drifts() {
        let (mut s, ..) = session();
        s.init_watcher(1000);
        assert_eq!(s.watcher, 200, "max(Follower / 5, 192)");
        s.init_watcher(10);
        assert_eq!(s.watcher, 192);
        s.ending = Some("DarkAngel".into());
        s.init_watcher(10);
        assert_eq!(s.watcher, 1_000_422);
        s.ending = Some("Ideon".into());
        s.init_watcher(10);
        assert_eq!(s.watcher, 100_000_000);
        s.watcher = 500;
        let mut minus = |_n: u32| 0;
        s.update_detail(&mut minus);
        assert_eq!(s.watcher, 499, "Random.Range(-1, 2) может дать -1");
        let mut plus = |_n: u32| 2;
        s.update_detail(&mut plus);
        assert_eq!(s.watcher, 500);
    }

    #[test]
    fn reading_reaction_is_random_from_source_list() {
        let (mut s, ten, kuso, mobs) = session();

        for _ in 0..8 {
            s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
            if let Some(id) = s
                .comments
                .iter()
                .find(|c| c.kind() == CommentKind::Pickable)
                .map(|c| c.id)
            {
                assert!(s.pick_comment(id));
                break;
            }
        }

        let mut roll = |_n: u32| 4;
        let mut texts = vec![];
        for _ in 0..60 {
            if s.finished() {
                break;
            }
            let step = s.play_one(1000, &ten, &kuso, &mobs, &mut roll).unwrap();
            for o in step.outs {
                if let Out::Jimaku { text, .. } = o {
                    texts.push(text);
                }
            }
        }
        let ten_t = master::ten_comment();
        let phrase = stream::talk(&ten_t, "StartRead_005", Lang::En).expect("StartRead_005");
        assert!(
            texts.iter().any(|t| t == phrase),
            "реплика чтения StartRead_005: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t.starts_with('“')),
            "цитата подобранного комментария"
        );
    }

    #[test]
    fn jimaku_text_breaks_like_show_jimaku() {
        assert_eq!(display_text("a<br>b"), "a\nb");
        assert_eq!(display_text("a<br/>b\r\nc"), "a\nb\nc");
        assert_eq!(slot_height("a<br>b", false), 60.0, "две строки по 30");
    }

    #[test]
    fn literal_and_inherited_titles_survive_language_changes() {
        let ten = master::ten_comment();
        let all = scenarios();
        for name in [
            "Netatip_Hnahaisin_Level5",
            "TestScenario",
            "TestScenario2",
            "TestScenario3",
            "TestScenarioLast",
            "TestScenarioMiddle",
        ] {
            let source = if name.starts_with("Test") { "LiveScenario" } else { name };
            let cs = std::fs::read_to_string(format!("decomp/ngov3/{source}.cs")).unwrap();
            let expected = cs.split_once("title = \"").unwrap().1.split_once('"').unwrap().0;
            assert!(!expected.is_empty());
            for lang in [Lang::Jp, Lang::En, Lang::Ru] {
                let session = Session::new_lang(name, &all, &ten, "Hnahaisin", 5, lang).unwrap();
                assert_eq!(session.title, expected, "{name}");
            }
        }
    }

    #[test]
    fn meta_uses_final_localized_title_and_explicit_empty_titles_stay_empty() {
        let ten = master::ten_comment();
        let all = scenarios();
        let title = |name| Session::new_lang(name, &all, &ten, "None", 0, Lang::En).unwrap().title;
        assert_eq!(
            title("Ending_Meta_haishin"),
            stream::talk(&ten, "Ending_Meta_Haisin_Title001", Lang::En).unwrap()
        );
        for name in [
            "Ending_DarkAngel_haishin",
            "Ending_Grand_haishin",
            "Netatip_Angel_Level6",
        ] {
            assert!(title(name).is_empty(), "{name}");
        }
    }

    #[test]
    fn scenario_text_follows_player_language() {
        let ten = master::ten_comment();
        let all = scenarios();
        let en = Session::new("Netatip_Zatudan_Level1", &all, &ten, "Zatudan", 1, true).unwrap();
        let ru = Session::new_lang("Netatip_Zatudan_Level1", &all, &ten, "Zatudan", 1, Lang::Ru).unwrap();
        assert_ne!(en.title, ru.title);
        assert_eq!(
            ru.title.as_str(),
            stream::talk(&ten, "Zatudan1_Chouten001", Lang::Ru).unwrap()
        );
    }

    #[test]
    fn blocked_comment_actions_release_hover_without_consuming_the_row() {
        let (mut s, ten, kuso, mobs) = session();
        for _ in 0..2 {
            s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        }
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 20);
        let bad = s.comments[0].id;
        let pick = s.comments[2].id;
        assert!(!s.cue_ready(0, true, false));
        assert!(s.clock.hovering);
        s.uncontrollable = true;
        assert!(!s.delete_comment(bad, &mut st));
        assert!(!s.clock.hovering);
        assert_eq!(s.base_speed, s.start_speed);
        assert_eq!(st.get(StatusType::Stress), 20);
        s.uncontrollable = false;
        assert!(!s.cue_ready(1, true, false));
        assert!(s.clock.hovering);
        s.is_oiwai = true;
        assert!(!s.pick_comment(pick));
        assert!(!s.clock.hovering);
        assert_eq!(s.base_speed, s.start_speed);
        assert!(s.read_list.is_empty());
        s.is_oiwai = false;
        assert!(s.delete_comment(bad, &mut st));
        assert_eq!(st.get(StatusType::Stress), 19);
        assert!(s.pick_comment(pick));
    }

    #[test]
    fn zatudan_reads_two_picks_in_selection_order_with_replies_grouped() {
        let (mut s, ten, kuso, mobs) = session();
        let mut picks = Vec::new();
        while picks.len() < 4 {
            let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
            if let [Out::Comment(c)] = step.outs.as_slice() {
                if c.kind() == CommentKind::Pickable {
                    picks.push(c.id);
                }
            }
        }
        for i in [0, 3, 2] {
            assert!(s.pick_comment(picks[i]));
        }
        assert!(!s.pick_comment(picks[0]));
        let mut lines = Vec::new();
        while let Some(step) = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0) {
            if let [Out::Jimaku { text, .. }] = step.outs.as_slice() {
                lines.push(text.clone());
            }
        }
        let talk = |id| display_text(stream::talk(&ten, id, Lang::En).unwrap());
        let quote = |id| display_text(&format!("“{}”", stream::talk(&kuso, id, Lang::En).unwrap()));
        assert_eq!(
            lines,
            [
                talk("StartRead_001"),
                quote("Zatudan1_Kuso015"),
                talk("Zatudan1_Chouten008"),
                talk("Zatudan1_Chouten009"),
                quote("Zatudan1_Kuso014"),
                talk("Zatudan1_Chouten007"),
            ]
        );
    }

    #[test]
    fn uncontrollable_blocks_comment_reactions() {
        let (mut s, ten, kuso, mobs) = session();
        s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
        let mut st = StatusManager::new();
        let id = s.comments[0].id;
        s.uncontrollable = true;
        assert!(!s.delete_comment(id, &mut st));
        assert!(!s.pick_comment(id));
        s.uncontrollable = false;
        assert!(s.delete_comment(id, &mut st));

        let (mut s2, ten, kuso, mobs) = session();
        for _ in 0..8 {
            s2.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
            if s2.comments.iter().any(|c| c.kind() == CommentKind::Pickable) {
                break;
            }
        }
        s2.delete_blocked = true;
        let del = s2
            .comments
            .iter()
            .find(|c| c.kind() == CommentKind::Deletable)
            .unwrap()
            .id;
        let pick = s2
            .comments
            .iter()
            .find(|c| c.kind() == CommentKind::Pickable)
            .unwrap()
            .id;
        let mut st2 = StatusManager::new();
        assert!(!s2.delete_comment(del, &mut st2));
        assert!(s2.pick_comment(pick));
    }

    fn one_comment(
        stat: Option<&str>,
        delta: i32,
        bad: bool,
        henji: Vec<String>,
        color: Option<String>,
    ) -> HashMap<String, Scenario> {
        let item = Item::Comment {
            text: vec![],
            literal: vec!["тест".into()],
            bad,
            stat: stat.map(str::to_string),
            delta,
            add: 0,
            henji,
            henji_anim: vec![],
            color,
        };
        let mut all = HashMap::new();
        all.insert(
            "T".to_string(),
            Scenario {
                title: vec![],
                title_literal: None,
                items: vec![item],
            },
        );
        all
    }

    fn play_comment(all: &HashMap<String, Scenario>, is_oiwai: bool) -> Session {
        let ten = master::ten_comment();
        let mut s = Session::new("T", all, &ten, "Zatudan", 1, true).unwrap();
        s.is_oiwai = is_oiwai;
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        s
    }

    #[test]
    fn explicit_white_preserves_normal_comment_reactions() {
        let all = one_comment(None, 0, false, vec![], Some("White".into()));
        let mut s = play_comment(&all, false);
        let id = s.comments[0].id;
        assert_eq!(s.comments[0].color, None);
        assert!(s.delete_comment(id, &mut StatusManager::new()));

        let mut all = one_comment(None, 0, false, vec!["StartRead_001".into()], Some("White".into()));
        all.get_mut("T").unwrap().items.push(Item::Read);
        let mut s = play_comment(&all, false);
        assert_eq!(s.comments[0].color.as_deref(), Some("Red"));
        assert!(s.pick_comment(s.comments[0].id));
    }

    #[test]
    fn sakujo_applies_delta_like_live_comment() {
        let all = one_comment(Some("Stress"), -5, false, vec![], None);
        let mut s = play_comment(&all, false);
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 20);
        assert_eq!(s.comments[0].stat, Some((StatusType::Stress, -5)));
        assert!(s.delete_comment(s.comments[0].id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 15);

        let all = one_comment(None, 0, false, vec![], None);
        let mut s = play_comment(&all, false);
        let mut st = StatusManager::new();
        st.set(StatusType::Tension, 20);
        assert_eq!(
            s.comments[0].stat,
            Some((StatusType::Tension, 1)),
            "дефолт конструктора Playing"
        );
        assert!(s.delete_comment(s.comments[0].id, &mut st));
        assert_eq!(st.get(StatusType::Tension), 20);

        let all = one_comment(Some("Stress"), 0, false, vec![], None);
        let mut s = play_comment(&all, false);
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 20);
        assert!(s.delete_comment(s.comments[0].id, &mut st));
        assert_eq!(st.get(StatusType::Stress), 20);
    }

    #[test]
    fn superchat_table_matches_live_comment() {
        assert_eq!(SUPERCHATS.len(), 8);
        assert_eq!(SUPERCHATS[0].kind, "Red");
        assert_eq!(SUPERCHATS[7].kind, "Red", "последняя запись снова Red");
        assert_eq!(SUPERCHATS[1].kind, "Blue");
        assert!((SUPERCHATS[0].lifetime - 4.0).abs() < 1e-6);
        assert!((SUPERCHATS[1].lifetime - 1.0).abs() < 1e-6);
        assert_eq!((SUPERCHATS[2].super_chat, SUPERCHATS[2].angel), (5, 13));
        assert_eq!(SUPERCHATS[1].angel, 21);
        assert_eq!(SUPERCHATS[7].fever, 5);
        assert_eq!(
            superchat_color("Blue"),
            [161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]
        );
        assert_eq!(superchat_color("Nope"), [1.0; 4]);
        assert_eq!(random_superchat(7).kind, "Red");
        assert_eq!(random_superchat(8).kind, "Red", "индекс по модулю 8");

        for icon in SUPERCHAT_ICONS {
            assert!(std::path::Path::new("assets/scene").join(icon).is_file(), "{icon}");
        }
    }

    #[test]
    fn superchat_growth_finishes_before_shake_and_relative_fall() {
        assert_eq!(superchat_move(0.0, 400.0), (0.0, 0.5, 0.0));
        let (y, scale, _) = superchat_move(SUPERCHAT_RISE_S, 400.0);
        assert!((y - 60.0).abs() < 1e-4 && (scale - 0.875).abs() < 1e-4);
        assert_eq!(superchat_move(0.3, 400.0).2, 0.0);
        assert_eq!(superchat_move(0.4, 400.0), (60.0, 1.0, 0.0));
        assert_eq!(superchat_move(2.3, 400.0).0, 60.0);
        let (y, scale, rot) = superchat_move(2.6, 400.0);
        assert!((y + 40.0).abs() < 0.001 && (scale - 0.25).abs() < 1e-5);
        assert_eq!(rot, 0.0);
        assert!((SUPERCHAT_MOVE_S - 2.8).abs() < 1e-6);
        let (y, _, _) = superchat_move(SUPERCHAT_MOVE_S - 1e-3, 400.0);
        assert!(y < -300.0, "падение на высоту родителя: {y}");
    }

    #[test]
    fn henji_comment_gets_random_superchat_color() {
        let (mut s, ten, kuso, mobs) = session();
        let mut pick = None;
        for _ in 0..8 {
            s.play_to_next_serihu(1000, &ten, &kuso, &mobs, &mut |_| 0);
            if let Some(c) = s.comments.iter().find(|c| c.kind() == CommentKind::Pickable) {
                pick = Some(c.clone());
                break;
            }
        }
        let c = pick.expect("комментарий с ответом");
        assert!(
            c.color.is_some(),
            "`SetContent`: henji != \"\" → случайный цвет _superchats"
        );
        assert!(SUPERCHATS.iter().any(|sc| Some(sc.kind) == c.color.as_deref()));
        assert!(c.kind() == CommentKind::Pickable);

        let mut st = StatusManager::new();
        assert!(!s.delete_comment(c.id, &mut st));
        assert!(s.pick_comment(c.id));
        assert_eq!(s.read_list.len(), 1);
        assert_eq!(s.read_list[0].color, None);
        assert!(s.comments.iter().find(|row| row.id == c.id).unwrap().color.is_some());
    }

    #[test]
    fn read_panel_turns_gray_on_read_or_disabled() {
        assert_eq!(read_panel_background(false, false), [1.0, 1.0, 1.0, 0.0]);
        for (disabled, reading) in [(true, false), (false, true), (true, true)] {
            assert_eq!(read_panel_background(disabled, reading), [0.8, 0.8, 0.8, 1.0]);
        }
    }

    #[test]
    fn oiwai_and_uncontrollable_flags_follow_scenarios() {
        let all = scenarios();
        let ten = master::ten_comment();
        let make = |n: &str| Session::new(n, &all, &ten, "Zatudan", 1, true).unwrap();
        let angel = make("Netatip_Angel_Level1");
        assert!(
            angel.is_oiwai && !angel.uncontrollable,
            "`Netatip_Angel_Level1`: isOiwai"
        );
        assert!(!angel.active_reaction(), "`isActiveReaction`: isOiwai → нельзя кликать");
        assert!(make("Netatip_Zatudan_Level5").is_oiwai);
        assert!(!make("Netatip_Zatudan_Level1").is_oiwai);
        let meta = make("Ending_Meta_haishin");
        assert!(meta.uncontrollable && !meta.is_oiwai);
        assert!(!meta.active_reaction());
        let bad = one_comment(None, 0, false, vec![], None);
        let mut o = play_comment(&bad, true);
        let mut st = StatusManager::new();
        let id = o.comments[0].id;
        assert!(!o.delete_comment(id, &mut st), "oiwai блокирует sakujo");
        assert!(!o.pick_comment(id));
    }

    #[test]
    fn read_panel_keeps_last_two_and_consumes_late_pick_without_enqueueing() {
        let mut all = HashMap::new();
        let items: Vec<Item> = (0..4)
            .map(|i| Item::Comment {
                text: vec![],
                literal: vec![format!("c{i}")],
                bad: false,
                stat: Some("Tension".into()),
                delta: 0,
                add: 0,
                henji: vec!["Zatudan1_Chouten010".into()],
                henji_anim: vec![],
                color: None,
            })
            .collect();
        all.insert(
            "T".to_string(),
            Scenario {
                title: vec![],
                title_literal: None,
                items,
            },
        );
        let ten = master::ten_comment();
        let mut s = Session::new("T", &all, &ten, "Zatudan", 1, true).unwrap();
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        for _ in 0..3 {
            s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        }
        assert_eq!(s.comments.len(), 3);
        for c in s.comments.clone() {
            assert!(s.pick_comment(c.id));
        }
        assert_eq!(s.read_list.len(), 2, "панель «よむコメント» — максимум 2");
        assert_eq!(s.read_list.iter().map(|c| c.id).collect::<Vec<_>>(), vec![2, 3]);
        s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        assert!(!s.pick_comment(4));
        assert!(s.comments[3].picked);
        assert_eq!(s.read_list.iter().map(|c| c.id).collect::<Vec<_>>(), vec![2, 3]);
    }

    #[test]
    fn oiwai_colors_two_thirds_of_comments() {
        let all = one_comment(None, 0, false, vec![], None);
        let s0 = play_comment(&all, true);
        assert_eq!(s0.comments[0].click, CommentKind::Pickable);
        assert!(s0.comments[0].color.is_some());
        let ten = master::ten_comment();
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        let mut s2 = Session::new("T", &all, &ten, "Zatudan", 1, true).unwrap();
        s2.is_oiwai = true;
        s2.play_one(1000, &ten, &kuso, &mobs, &mut |_| 2).unwrap();
        assert_eq!(s2.comments[0].click, CommentKind::Deletable);
        assert!(s2.comments[0].color.is_none());

        let all = one_comment(None, 0, false, vec![], Some("Cyan".into()));
        let s3 = play_comment(&all, true);
        assert_eq!(s3.comments[0].click, CommentKind::Super);
        assert_eq!(s3.comments[0].color.as_deref(), Some("Cyan"));
    }
}
