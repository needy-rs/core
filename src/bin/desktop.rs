use macroquad::prelude::*;
#[cfg(any(test, target_os = "android"))]
#[path = "desktop/lifecycle.rs"]
mod lifecycle;
#[cfg(target_os = "android")]
use lifecycle::get_time;
use needy::scene::{self, Kind, Rect as SRect, CANVAS_H, CANVAS_W};
use needy::commands::choose_command;
use needy::{live, neta};
use needy::game::{ActionResult, Game};
use needy::runner::Runner;
use needy::status::StatusType;
use needy::windows::State;
use needy::boot::Action;
use needy::cursor;
use std::collections::{HashMap, HashSet};

#[path = "desktop/viewport.rs"]
mod viewport;
use viewport::*;

#[path = "desktop/input.rs"]
mod input;

#[path = "desktop/fonts.rs"]
mod fonts;
use fonts::*;

#[path = "desktop/render.rs"]
mod render;
use render::*;

#[path = "desktop/postfx.rs"]
mod postfx;
use postfx::*;

#[path = "desktop/poem.rs"]
mod poem;
use poem::*;

#[path = "desktop/pictures.rs"]
mod pictures;
use pictures::*;

#[path = "desktop/manual.rs"]
mod manual;
use manual::*;

#[path = "desktop/endings.rs"]
mod endings;
use endings::*;

#[path = "desktop/boot_menu.rs"]
mod boot_menu;
use boot_menu::*;

#[path = "desktop/jine.rs"]
mod jine;
use jine::*;

#[path = "desktop/control_panel.rs"]
mod control_panel;
use control_panel::*;

#[path = "desktop/audio.rs"]
mod audio;
use audio::*;

#[path = "desktop/textures.rs"]
mod textures;
use textures::*;

#[path = "desktop/windows.rs"]
mod windows;
use windows::*;

#[path = "desktop/tips.rs"]
mod tips;
use tips::*;

#[path = "desktop/actions.rs"]
mod actions;
use actions::*;

#[path = "desktop/calendar.rs"]
mod calendar;
use calendar::*;
#[path = "desktop/fx_timing.rs"]
mod fx_timing;

#[cfg(test)]
#[path = "desktop/tests.rs"]
mod tests;

#[cfg(target_os = "android")]
static SOFT_KB: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn app_icon() -> Option<miniquad::conf::Icon> {
    let img = image::load_from_memory(include_bytes!("../../android_res/mipmap-xxxhdpi/ic_launcher.png")).ok()?.to_rgba8();
    let mut icon = miniquad::conf::Icon { small: [0; 16 * 16 * 4], medium: [0; 32 * 32 * 4], big: [0; 64 * 64 * 4] };
    icon.small.copy_from_slice(image::imageops::resize(&img, 16, 16, image::imageops::FilterType::Lanczos3).as_raw());
    icon.medium.copy_from_slice(image::imageops::resize(&img, 32, 32, image::imageops::FilterType::Lanczos3).as_raw());
    icon.big.copy_from_slice(image::imageops::resize(&img, 64, 64, image::imageops::FilterType::Lanczos3).as_raw());
    Some(icon)
}

fn conf() -> Conf {
    Conf { window_title: "Needy.rs".into(), window_width: 1280, window_height: 720, icon: app_icon(), ..Default::default() }
}

fn read_asset(path: &str) -> std::io::Result<Vec<u8>> {
    let out = std::sync::Arc::new(std::sync::Mutex::new(None));
    let slot = out.clone();
    macroquad::miniquad::fs::load_file(path, move |r| {
        *slot.lock().unwrap() = Some(r.map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string())));
    });
    let res = match out.lock().unwrap().take() {
        Some(r) => r,
        None => Err(std::io::Error::new(std::io::ErrorKind::NotFound, path.to_string())),
    };
    res
}

fn data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    {
        std::path::PathBuf::from("/data/data/com.needy.desktop/files")
    }
    #[cfg(not(target_os = "android"))]
    {
        std::path::PathBuf::from(".")
    }
}



#[derive(Default)]
struct PokeFeed {
    initialized: bool,
    active: Option<(String, bool)>,
    reading_skips: HashMap<(String, bool), f32>,
    static_ids: HashSet<(String, bool)>,
    births: HashMap<(String, bool), f64>,
    queue: needy::scene::PokeQueue<(String, bool)>,
}


fn bank_clip(lang: needy::stream::Lang, black: bool) -> String {
    let base = match lang {
        needy::stream::Lang::Ko => "BankAnimation_Kor",
        needy::stream::Lang::Cn | needy::stream::Lang::Tw => "BankAnimation_Chn",
        needy::stream::Lang::Jp => "BankAnimation",
        _ => "BankAnimation_Eng",
    };
    if black { format!("{base}_B") } else { base.to_string() }
}



fn bank_ad_duration(short_branch: bool) -> f64 {
    if short_branch { 9.0 } else { 15.0 }
}


fn bank_close_stops(current: Option<&str>) -> bool {
    current == Some("BANK_bank")
}



fn scenario_starts_with_stop_all(name: &str) -> bool {
    name == "Ending_Sucide_haishin"
}



fn parse_canvas_point(s: &str) -> Option<(f32, f32)> {
    let v: Vec<f32> = s.split([';', 'x']).filter_map(|x| x.trim().parse().ok()).collect();
    match v[..] { [x, y] => Some((x, y)), _ => None }
}

fn env_cursor_at() -> Option<(f32, f32)> {
    std::env::var("NEEDY_CURSOR_AT").ok().and_then(|v| parse_canvas_point(&v))
}



#[macroquad::main(conf)]
async fn main() {
    #[cfg(target_os = "android")]
    {
        std::panic::set_hook(Box::new(|info| {
            use std::io::Write;
            let dir = data_dir();
            let _ = std::fs::create_dir_all(&dir);
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("panic.log")) {
                let _ = writeln!(f, "{info}");
                let _ = f.flush();
            }
        }));
    }

    if !std::path::Path::new("assets").exists() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if dir.join("assets").exists() {
                    let _ = std::env::set_current_dir(dir);
                }
            }
        }
    }



    apply_font(needy::settings::current_lang()).await;
    ensure_fallback_font().await;
    ensure_emoji_tex().await;
    let mut roots = scene::main_scene();
    let mut shell_extra = 0.0;
    let only = std::env::var("NEEDY_ROOT").unwrap_or_else(|_| "MainPanel".into());
    let mut start_open = false;
    let mut list = scene::draw_list_ex(&roots, Some(&only), start_open);


    let mut last_hints: Option<Vec<String>> = None;

    let mut shortcuts_alpha = 1.0f32;
    if std::env::var("NEEDY_DEBUG_LABELS").is_ok() {
        for it in &list { if let Kind::Text { text, .. } = &it.kind { if it.path.contains("ShortCutParent") { eprintln!("LABEL {} = {text}", it.path); } } }
        eprintln!("LANG = {:?}", needy::settings::current_lang());
    }
    let mut tex = TexCache::new();

    ensure_tex(&mut tex, "icon_pinkheart.png").await;

    let mut cursor_tex: HashMap<cursor::Kind, Texture2D> = HashMap::new();
    for kind in cursor::Kind::ALL {
        if let Ok(t) = load_texture(&kind.path()).await {
            t.set_filter(FilterMode::Nearest);
            cursor_tex.insert(kind, t);
        }
    }

    show_mouse(false);
    for it in &list {
        if let Kind::Image { sprite: Some(s), .. } = &it.kind {
            if !tex.contains_key(&s.png) {
                let t = load_texture(&scene_asset_path(&s.png)).await.ok().map(|t| { t.set_filter(FilterMode::Nearest); t });
                tex.put(s.png.clone(), t);
            }
        }
    }

    for png in needy::notifications::TEXTURES {
        if !tex.contains_key(png) {
            let t = load_texture(&format!("assets/scene/{png}")).await.ok().map(|t| { t.set_filter(FilterMode::Nearest); t });
            tex.put(png.to_string(), t);
        }
    }
    let prefabs = scene::prefabs();

    let (notif_plate, notif_color, notif_size) = {
        let tree = prefabs.extra.get("Notification").map(|v| v.as_slice()).unwrap_or(&[]);
        let image = tree.first().and_then(|r| r.children.first());
        let plate = image.and_then(|n| n.image.as_ref()).and_then(|i| i.sprite.clone());
        let tmp = image.and_then(|n| n.children.iter().find(|c| c.name == "Text (TMP)")).and_then(|n| n.tmp.as_ref());
        (plate, tmp.map(|t| t.color).unwrap_or([1.0; 4]), tmp.map(|t| t.size).unwrap_or(24.0))
    };
    let live_all = live::scenarios();
    let ten_t = needy::master::ten_comment();
    let kuso_t = needy::master::kuso_comment();
    let mobs_t = needy::master::mob_comment();
    let mut seed: u32 = 12345;
    let mut roll = move |n: u32| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 8) % n.max(1) };
    let egosa_t = needy::master::egosa();
    let yakujo_t = needy::master::yakujo();
    let mut deck: Option<needy::dinder::Deck> = None;
    let mut kthread: Option<needy::keijiban::Thread> = None;

    let mut kmini: HashMap<i32, needy::keijiban::Thread> = HashMap::new();
    let kitune_t = needy::master::kitune();
    let mut egosa_page: Vec<String> = vec![];
    let mut egosa_start: Option<u64> = None;
    let mut egosa_ready = false;
    let mut egosa_pr5 = false;
    let mut thread_start: Option<u64> = None;
    let tweets_t = needy::master::tweet();
    let krep_t = needy::master::krep();
    let kpools = needy::poketter::pools();
    let mut timeline = needy::poketter::Timeline::default();
    let mut effect: Option<(String, String, f32)> = std::env::var("NEEDY_EFFECT").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.to_string(), b.to_string(), 0.0)));
    let mut live_s: Option<live::Session> = None;
    let mut live_title = String::new();
    let mut live_jimaku = String::new();
    let mut live_jimaku_shown = 0usize;

    let mut live_typing: Option<(f32, f32)> = None;
    let mut live_anti_at = None;
    let mut live_tutorial_tip = None;
    let mut live_speed_flash = None;

    let mut live_next_at = 0f32;

    let mut live_paused = false;

    let mut live_hover: Option<u32> = None;

    let mut live_comment_rects: Vec<(u32, SRect)> = vec![];

    let mut live_scroll = 0.0f32;

    let mut live_scroll_rect: Option<SRect> = None;

    enum LiveEnd {
        Card { since: f32 },
        Tutorial,
    }
    let mut live_end = None;

    let mut live_end_card = false;
    let mut live_comments: Vec<scene::StreamComment> = vec![];
    let mut live_deletions: HashMap<u32, f32> = HashMap::new();

    let mut live_superchats: Vec<(f32, [f32; 4], f32, f32)> = vec![];
    let mut tutorial_stream = false;

    let mut tutorial_after_bank = false;

    let mut broadcast_after_bank = false;
    let mut pill_preroll_until = None;
    let mut missing_wig = None;
    let clips = needy::anim::load();

    let mut ame_clip = String::from("stream_ame_idle_normal_a");


    let mut ame_base = String::from("stream_ame_idle_normal_a");
    let mut ame_t0 = 0f32;
    let mut heart_beat_at = None;
    let mut webcam_angry = None;
    let mut webcam_angry_reset = None;

    let mut ten_clip = String::from(needy::webcam::STREAM_DEFAULT_CLIP);
    let mut ten_t0 = 0f32;
    let mut audio = Audio { catalog: needy::audio::catalog(), loaded: HashMap::new(), ctx: None, pending_bgm: None, bgm_decoder: None, channels: needy::audio::Channels::default(), bgm_vol: 1.0, se_vol: 1.0, se_last: HashMap::new(), looping_se: HashSet::new(), keep_audio: std::env::var("NEEDY_AUDIO_KEEP").is_ok(), fx: needy::audio::AudioFx::default() };

    let mut want_bgm: Option<(String, bool)> = None;

    let mut bgm_cycle: Vec<String> = std::env::var("NEEDY_BGM_CYCLE").map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
    let mut bgm_next_at = 0.0f64;
    let mut want_se: Vec<String> = vec![];

    let mut want_se_looped: Vec<String> = vec![];
    let mut want_stop = false;
    let mut want_stop_type: Vec<String> = vec![];
    let mut want_stop_all = false;

    let mut bank_t0: Option<f64> = None;
    let mut bank_ad = false;

    let mut bank_short = false;
    let mut bank_bgm = false;

    let mut wrist_t0: Option<f64> = None;
    let mut wrist_bar_y: f32;
    let mut wrist_scars: Vec<f32> = vec![];
    let mut wrist_remaining = 3i32;
    let mut wrist_finish_at: Option<f64> = None;
    let mut wrist_dialog_done_at: Option<u64> = None;
    let mut wrist_red_since: Option<f64> = None;
    let mut wrist_fade_since: Option<f64> = None;
    let mut wrist_label: Option<String> = None;
    macro_rules! reset_wrist {
        ($game:expr) => {{
            wrist_t0 = None;
            wrist_scars.clear();
            wrist_remaining = 3;
            wrist_finish_at = None;
            wrist_dialog_done_at = None;
            wrist_red_since = if $game.wrist_event_pending() { Some(get_time()) } else { None };
            wrist_fade_since = None;
            wrist_label = None;
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }};
    }

    let mut pill_dose: HashMap<String, i32> = HashMap::new();
    let mut pill_shake: HashMap<String, f64> = HashMap::new();
    let mut needy: Option<needy::needy_end::NeedyEnding> = None;

    let mut needy_night_started = false;
    let mut needy_due = 0u64;
    let mut needy_answer: Option<String> = None;
    let mut needy_prompt: Option<needy::needy_end::Prompt> = None;
    let mut needy_input = String::new();
    let needy_text_env = std::env::var("NEEDY_TEXT").ok();
    let mut ending_q: Vec<String> = vec![];
    let mut playback: Option<needy::ending_script::Playback> = None;
    let mut happy_probe: Option<(std::sync::mpsc::Receiver<bool>, f64)> = None;
    let mut completed_departure_at = None;

    let mut chip_get: Option<needy::chipget::ChipGet> = std::env::var("NEEDY_CHIPGET").ok().and_then(|v| {
        let (a, l) = v.split_once(':')?;
        let l = l.trim().parse().ok()?;
        needy::neta::discovered_chip(a.trim(), l)?;
        Some(needy::chipget::ChipGet::start(a.trim(), l, get_time() as f32))
    });
    let mut pending_chip: Option<(String, i32)> = None;

    let mut chip_next_rect: Option<SRect>;

    if let Ok(v) = std::env::var("NEEDY_ENDING_PLAY") {
        ending_q.push(if v.starts_with("Ending_") { v } else { format!("Ending_{v}") });
    }

    let mut meta: Option<needy::ending_script::MetaScene> = None;

    let meta_speed: f32 = std::env::var("NEEDY_META_SPEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);

    let meta_auto = std::env::var("NEEDY_META_AUTO").is_ok();

    let mut horror_bakes: Option<Vec<String>> = None;

    let mut prev_win_hits: Vec<(SRect, Vec<scene::ActionHit>)> = vec![];

    let mut love_start: Option<f64> = None;
    let mut love_next = 0.0f64;
    let mut love_drawn: usize = 0;
    let mut love_texts: Vec<(f32, f32)> = vec![];

    let mut die_start: Option<f64> = None;
    let mut die_next = 0.0f64;
    let mut die_drawn: usize = 0;
    let mut die_texts: Vec<(f32, f32)> = vec![];


    let mut ending_screen: Option<EndingScreenState> = std::env::var("NEEDY_ENDING_SCREEN").ok().map(|id| EndingScreenState { id: ending_full_id(&id), jisatu: false, t0: get_time(), clicked: None });


    if ending_screen.is_some() { audio.enter_ending_screen().await; }


    let stand_ui = std::env::var("NEEDY_ENDING_SCREEN").is_ok() || std::env::var("NEEDY_OMAKE").is_ok() || std::env::var("NEEDY_OMAKE_OPEN").is_ok();
    let omake_env_open = std::env::var("NEEDY_OMAKE_OPEN").ok().and_then(|v| v.parse::<usize>().ok());
    let mut omake: Option<OmakeState> = if std::env::var("NEEDY_OMAKE").is_ok() || omake_env_open.is_some() { Some(OmakeState::new(omake_env_open)) } else { None };
    let mut pb_wait = 0.0_f64;
    let mut pb_prompt: Vec<String> = vec![];
    let line_t = needy::master::line();
    let mut jine_msgs: Vec<(bool, String)> = vec![];
    let mut jine_births: Vec<f64> = vec![];
    let mut jine_opts: Vec<String> = vec![];
    let mut jine_input: Option<String> = None;
    let mut pinojien_reply: Option<(f64, String)> = None;
    let mut pinojien_input = String::new();
    let water_frames: Vec<scene::SpriteRef> = serde_json::from_str(include_str!("../../data/water.json")).expect("data/water.json invalid");
    let mut horror_water = false;
    let mut horror_panel = HorrorPanel::default();
    let mut horror_wait_until = 0u64;
    let mut horror_caption_ms = 0u64;
    let mut horror_water_at: Option<f64> = None;
    let mut fx_drain_gate: Option<u64> = None;

    let mut tekitou = needy::jine::Tekitouhenji::new();

    let mut login_text = String::new();
    let mut jine_scroll = 0.0f32;

    let mut jine_stamp_lock = 0u64;

    let mut jine_content_h = 0.0f32;

    let mut jine_part: Option<i32> = None;

    let mut jine_send = false;

    let mut jine_last_ms = 0u64;
    let mut jine_last_from_player = false;

    let mut text_scroll: HashMap<String, (f32, f32)> = HashMap::new();

    let mut poke_state: HashMap<String, (f32, usize)> = HashMap::new();

    let mut poke_feeds: HashMap<String, PokeFeed> = HashMap::new();

    let mut poke_fresh: HashSet<(String, bool)> = HashSet::new();
    let mut jine_len = 0usize;
    let mut jine_shown: Option<String> = None;
    let mut jine_since = 0u64;

    let mut jine_hold = 1250u32;

    let mut jine_option_touched = false;
    let mut last_day = -1;
    let mut last_part = -1;
    let mut neta_page = 0usize;
    let mut neta_chosen: Option<(&'static str, i32)> = None;

    let mut pending_haishin: Option<(&'static str, i32)> = None;

    let mut pending_timepass: Option<String> = None;

    struct GoOutPost { action: String, id: String, due: u64, train: &'static str }
    let mut pending_goout: Option<GoOutPost> = None;

    let mut train_t0: HashMap<String, f64> = HashMap::new();

    let mut pending_action_post: Option<ActionPost> = None;

    let mut nade_task: Option<NadeTask> = None;



    let mut tips = Tips::default();

    let mut last_hover_key: Option<(String, f32, f32)> = None;

    let mut last_tip_sound: Option<(bool, String)> = None;

    let mut tip_log = String::new();


    let mut day1_wait_stamp = false;
    let _ = &mut neta_page;
    let sys_text = needy::master::system_text_cached();
    let titles = needy::windows::app_data();
    let mut hits = scene::shortcuts_ex(&roots, start_open);
    let mut g = Game::new();
    let mut runner = Runner::new();

    let mut win_events = g.windows.events;
    let mut status_line = String::new();

    let mut toast: Option<(String, f64)> = None;
    let mut script: Vec<String> = std::env::var("NEEDY_SCRIPT").map(|v| v.split(',').map(|x| x.to_string()).collect()).unwrap_or_default();
    script.reverse();

    let mut hover_at: Option<(f32, f32)> = None;

    let mut cursor_at: Option<(f32, f32)> = env_cursor_at();

    let mut boot_center = 0u8;
    let mut boot_cursor_shown = false;
    if std::env::var("NEEDY_MIDOKU").is_ok() { g.midokumushi = 1; g.midoku_tweet(); }
    if let Ok(c) = std::env::var("NEEDY_LOVE_COUNT") { if let Ok(c) = c.parse() { g.status.set(StatusType::MadeLoveCounter, c); } }
    if let Ok(t) = std::env::var("NEEDY_TRAUMA") { g.trauma = t.parse().ok(); }
    let mut env_events: Vec<String> = std::env::var("NEEDY_EVENT").map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default();
    if std::env::var("NEEDY_CHIPS").is_ok() { for a in neta::ALPHAS.iter().take(4) { g.neta.got_alpha.insert((a, 1)); } }
    if let Ok(d) = std::env::var("NEEDY_DAY") { if let Ok(d) = d.parse() { g.status.set(StatusType::DayIndex, d); last_day = d; } }
    if let Ok(d) = std::env::var("NEEDY_PART") { if let Ok(d) = d.parse() { g.status.set(StatusType::DayPart, d); } }

    if std::env::var("NEEDY_HORROR").is_ok() { g.flags.is_horror = true; }

    if std::env::var("NEEDY_GANGIMARI").is_ok() { g.status.is_today_gangimari = true; }
    if std::env::var("NEEDY_KAIDAN5").is_ok() { g.neta.used_alpha.insert(("Kaidan", 5)); }

    if let Ok(s) = std::env::var("NEEDY_STAT") {
        for p in s.split(',') { if let Some((n, v)) = p.split_once(':') { if let (Some(ty), Ok(v)) = (StatusType::from_name(n.trim()), v.trim().parse()) { g.status.set(ty, v); } } }
    }

    let mut graph_hist = scene::GraphHistory::new();
    let mut graph_tick = 0.0f32;
    let mut last_click = String::new();
    let mut auto_open: Option<String> = std::env::var("NEEDY_APP").ok();
    let mut forced_click: Option<String> = None;
    let _ = &mut forced_click;
    let shot = std::env::var("NEEDY_SHOT").ok();
    let shot_frame: u64 = std::env::var("NEEDY_SHOT_FRAME").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let mut frame = 0u64;

    let mut frame_t0 = get_time();
    let post_fx: HashMap<&'static str, PostFx> = ["OD", "OD2", "OD3", "Psyche", "Weed", "GoCrazy", "Kyouizon", "Bleeding", "SatujinNoise", "SatujinGata", "Anmaku", "Otona", "Noisy", "Invert", "horror", "Yugami", "BloomLight", "Kakusei", "Powapowa", "NetShut", "DayPassingNoise", "PoemNoise"]
        .into_iter()
        .filter_map(|k| PostFx::new(k).map(|p| (k, p)))
        .collect();

    let app_dir = data_dir();
    let _ = std::fs::create_dir_all(&app_dir);
    let settings_path = app_dir.join("settings.json");
    let saves_dir = app_dir.join("saves");
    let mut settings = needy::settings::Settings::load(&settings_path).unwrap_or_default();
    audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume));
    needy::settings::select_lang(settings.lang());
    apply_font(settings.lang()).await;


    let mut shell_lang = needy::settings::current_lang();

    if let Ok(v) = std::env::var("NEEDY_STREAM") {
        let (name, alpha, level) = match v.split_once(':') {
            Some((a, lv)) => (format!("Netatip_{a}_Level{}", lv.parse::<i32>().unwrap_or(1)), a.to_string(), lv.parse::<i32>().unwrap_or(1)),
            None => (v.clone(), String::new(), 1),
        };
        if let Some(mut sess) = live::Session::new_lang(&name, &live_all, &ten_t, &alpha, level, needy::settings::current_lang()) {

            sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
            sess.set_speed(settings.haishin_speed);
            sess.init_watcher(g.status.get(StatusType::Follower));
            sess.update_detail(&mut roll);
            live_title = sess.title.clone();
            live_next_at = 0.0;
            live_s = Some(sess);


            want_se.push("SE_piporo".into());
            want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));

            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.windows.minify_app("Jine");
            g.windows.minify_app("Poketter");
            g.windows.new_window("Broadcast", false);
            g.windows.uncloseable("Broadcast");
            g.windows.unmovable("Broadcast");
        }
    }

    list = scene::draw_list_ex(&roots, Some(&only), start_open);
    let (mut boot_menu, boot_info) = needy::boot::start(&settings, &saves_dir);
    let boot_slots = needy::boot::Slots::new(&saves_dir);
    let mut boot_stage: u8 = if std::env::var("NEEDY_NOBOOT").is_ok() { 3 } else { std::env::var("NEEDY_BOOT_STAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0) };
    let show_hud = std::env::var("NEEDY_HUD").is_ok();
    let mut fx_queue: Vec<(u64, needy::actionfx::Fx)> = vec![];


    let mut event_hold_until: u64 = 0;

    let mut uraura_view: Option<needy::uraura::View> = None;
    let mut uraura_error = false;
    let mut uraura_osimai = false;

    let mut poem_show: Option<PoemShow> = None;
    let mut poem_queue: std::collections::VecDeque<String> = Default::default();

    let mut poem_morning_pending = false;
    let mut shader_active: Vec<&'static str> = std::env::var("NEEDY_POSTFX")
        .ok()
        .filter(|s| !s.is_empty())
        .and_then(|s| needy::postfx::canonical(&s.to_lowercase()))
        .into_iter()
        .collect();
    let mut shader_w = 1.0f32;
    let mut shader_tween: Option<needy::postfx::Tween> = None;
    let mut shader_fade_out = false;

    let mut result_view: Vec<(String, bool)> = vec![];

    let mut result_posts = needy::poketter::Timeline::default();
    let mut daypass: Option<(i32, i32, i32, f32, bool)> = None;
    let mut post_rt: Option<RenderTarget> = None;
    let mut post_rt2: Option<RenderTarget> = None;


    let mut yearspass: Option<(i32, f32, bool)> = std::env::var("NEEDY_YEARS").ok().map(|v| (g.status.get(StatusType::DayIndex) - 1, get_time() as f32, v != "0"));
    if yearspass.is_some() { want_se.push(needy::daypass::SE_YEARS.into()); }
    let mut basic_opened = false;


    let mut load_entry = false;


    let mut just_loaded = false;
    let mut boot_frames = 0u32;
    let mut boot_started = 0.0;
    let mut hdd_played = false;
    let mut bios_template = None;
    let mut drag: Option<WindowDrag> = None;

    let mut resize: Option<(String, needy::windows::Edge, (f32, f32), (f32, f32, f32, f32), bool)> = None;
    let mut boot_slot = 1u32;
    let mut last_saved_day = -1;
    let mut boot_dm: Option<needy::boot::DayMenu> = None;
    let mut boot_dd_open = false;

    let mut boot_dd_scroll = 0.0f32;

    let mut welcome: Option<(needy::boot::Action, u64, bool)> = None;
    let mut boot_win = needy::windows::Windows::new();
    let mut img_new: Vec<String> = vec![];
    let mut video: Option<needy::video::Video> = None;
    let mut video_inside = false;
    let mut mv_started: Option<f64> = None;
    let mut mv_music_started = false;
    #[cfg(target_os = "android")]
    let mut movie_music: Option<std::sync::mpsc::Receiver<Vec<f32>>> = None;
    let mut video_tex = Texture2D::empty();
    let mut mh = Manual { history: settings.manual_animation_history.clone(), ..Default::default() };
    let mut pic_scroll = 0.0f32;

    let mut pic_open: Option<usize> = std::env::var("NEEDY_PICS_OPEN").ok().and_then(|v| v.parse().ok());
    let mut viewer: Option<String> = None;
    let mut cp: Option<Cp> = None;

    let mut cp_se_preview = 0u64;

    let mut cp_drag: Option<(String, SRect)> = None;
    let mut boot_sound_stage = 255u8;
    let mut boot_script: Vec<String> = std::env::var("NEEDY_BOOT_SCRIPT").map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default();
    boot_script.reverse();
    let mut res_applied = false;
    if boot_stage < 3 {
        if let Some(Action::Resume { slot, file }) = &boot_info.auto_resume {
            if let Ok(loaded) = boot_slots.load_file(file) {
                g = loaded;
                reset_wrist!(g);
                restore_history(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, &mut timeline);
                timeline.restore_posts(g.status.get(StatusType::DayIndex), &krep_t, &mut roll);
                boot_slot = *slot;
                boot_stage = 3;
                last_saved_day = g.status.get(StatusType::DayIndex);
                load_entry = true;
                just_loaded = true;
                ending_q.push("Ending_Completed_Day30_afterOut".into());
            }
        }
    }
    let mut pointer_input = input::PointerInput::default();
    let mut previous_clock = get_time();
    #[cfg(target_os = "android")]
    let mut generation = 0;
    #[cfg(target_os = "android")]
    let mut keyboard_bottom = 0;
    let pointer_subscriber = macroquad::input::utils::register_input_subscriber();
    loop {
        #[cfg(target_os = "android")]
        {
            let (paused, epoch) = lifecycle::status();
            if generation != epoch {
                generation = epoch;
                SOFT_KB.store(false, std::sync::atomic::Ordering::Relaxed);
                pointer_input = input::PointerInput::default();
                drag = None;
                resize = None;
                cp_drag = None;
                post_rt = None;
                post_rt2 = None;
            }
            if paused { next_frame().await; continue; }
        }
        let clock = get_time();
        let elapsed_s = (clock - previous_clock).max(0.0) as f32;
        previous_clock = clock;
        let now_ms = (clock * 1000.0) as u64;
        let now_s = clock as f32;
        let anim_tick = (clock * 60.0) as u64;
        audio.evict_se(clock);
        clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
        let view = viewport();
        let pointer = pointer_input.next_frame(pointer_subscriber, view, viewer.is_some() || omake.is_some() || ending_screen.is_some());
        let pointer_press = pointer.press;
        let drag_point = pointer.drag.or_else(|| (!pointer.touch && is_mouse_button_down(MouseButton::Left)).then(|| {
            let (x, y) = mouse_position();
            view.to_canvas(x, y)
        }));
        let scroll_delta = |app: &str, rect| pointer.delta(app) + if mouse_in_canvas_rect(rect) { mouse_wheel().1 * 40.0 } else { 0.0 };
        #[cfg(target_os = "android")]
        {
            let want_kb = if boot_stage < 3 { boot_stage == 2 && boot_win.is_app_open("ManualHaishin") } else {
                omake.is_none() && ending_screen.is_none() && (g.windows.is_app_open("Login")
                    || g.windows.is_app_open("ManualHaishin")
                    || runner.current.as_ref().and_then(|a| a.dialogue.as_ref()).is_some_and(|d| d.awaiting_freeform())
                    || matches!(needy_prompt, Some(needy::needy_end::Prompt::Text)))
            } || (SOFT_KB.load(std::sync::atomic::Ordering::Relaxed) && g.windows.is_app_open("Jine"));
            let prev = SOFT_KB.swap(want_kb, std::sync::atomic::Ordering::Relaxed);
            if prev != want_kb { macroquad::miniquad::window::show_keyboard(want_kb); }
            if !want_kb && keyboard_bottom != 0 {
                keyboard_bottom = 0;
                input::position_keyboard(0);
            }
        }
        set_camera(&camera_for(screen_width(), screen_height(), view));

        if !g.windows.is_app_open("ControlPanel") { retain_current_font(); }
        if !res_applied && frame > 2 { res_applied = true; apply_resolution(&settings.resolution); }

        g.notifications.lang = Some(needy::settings::current_lang());
        #[cfg(target_os = "android")]
        if boot_stage < 3 && data_dir().join("daypass_demo").exists() { boot_stage = 3; }
        if boot_stage < 3 {
            let k = view.k;
            boot_frames += 1;
            let mut roots_b = bios_template.get_or_insert_with(scene::bios_scene).clone();
            let mut click_b = pointer_press;
            let only = ["Bios", "Splash", "Login"][boot_stage as usize];

            scene::set_active(&mut roots_b, "nso", needy::settings::current_lang() == needy::stream::Lang::En);

            if boot_sound_stage != boot_stage {
                boot_started = clock;
                hdd_played = false;
            }
            let bt = (clock - boot_started) as f32;
            let splash_a = if boot_stage == 1 {
                if bt < 2.2 { bt / 2.2 } else if bt > 9.2 { ((9.4 - bt) / 0.2).max(0.0) } else { 1.0 }
            } else { 1.0 };
            scene::set_alpha(&mut roots_b, "Splash", splash_a);
            scene::set_alpha(&mut roots_b, "Login", 1.0);
            if boot_stage == 2 {
                scene::set_active(&mut roots_b, "Login", true);
                scene::set_active(&mut roots_b, "WindowParent", false);
                let (c, u, d, w) = if welcome.is_some() {
                    (false, false, false, true)
                } else {
                    match boot_menu.screen {
                        needy::boot::Screen::Caution => (true, false, false, false),
                        needy::boot::Screen::ChooseUser => (false, true, false, false),
                        needy::boot::Screen::ChooseDay { .. } => (false, false, true, false),
                        _ => (false, false, false, true),
                    }
                };
                for (n, on) in [("Caution", c), ("ChooseUser", u), ("ChooseDay", d), ("Welcome", w)] { scene::set_active(&mut roots_b, n, on); scene::set_alpha(&mut roots_b, n, 1.0); }
            }

            if boot_sound_stage != boot_stage { boot_sound_stage = boot_stage; boot_frames = 0; match boot_stage {

                0 => { audio.stop_all(); audio.se(needy::audio::BOOT_SE_PIKO).await }
                1 => audio.se(needy::audio::BOOT_SE_BOOT).await,


                _ => { audio.stop_by_type(needy::audio::BOOT_SE_BOOT); audio.se(needy::audio::BOOT_SE_CAUTION).await; audio.bgm(needy::audio::BOOT_BGM_PV, true).await; }
            } }
            if boot_stage == 0 && !hdd_played && bt >= 1.4 {
                hdd_played = true;
                audio.se(needy::audio::BOOT_SE_HDD).await;
            }
            let mut list_b = scene::draw_list(&roots_b, Some(only));

            for it in list_b.iter_mut() {
                if let Kind::Text { text, .. } = &mut it.kind {
                    let p = it.path.as_str();
                    let id = if p.ends_with("/Caution/WindowBase/Nakami/Text (TMP) (1)") { Some("System_caution") }
                        else if p.ends_with("/Caution/WindowBase/Nakami/Text (TMP)") { Some("System_caution_title") }
                        else if p.ends_with("/Caution/WindowBase/Nakami/OK/ButtonText") { Some("Dialog_OK") }
                        else if p.ends_with("/Caution/WindowBase/Nakami/Cancel/ButtonText") { Some("Dialog_Cancell") }
                        else { None };
                    if let Some(id) = id { if let Some(t) = scene::sys_text(id) { *text = t; } }
                }
            }
            if let (2, Some(dm), needy::boot::Screen::ChooseDay { slot }) = (boot_stage, boot_dm.as_ref(), boot_menu.screen) {

                for it in list_b.iter_mut() {
                    if let Kind::Text { text, .. } = &mut it.kind {
                        if it.path.ends_with("/datachosen/Text (TMP)") { *text = format!("Data{slot}"); }
                        if it.path.ends_with("/ChooseDay/Back") { *text = "◀".into(); }
                        if it.path.ends_with("/kettei/ButtonText") { if let Some(t) = scene::sys_text(dm.start_label) { *text = t; } }
                    }

                    if it.path.ends_with("/datachosen/Image") {
                        if let Kind::Image { sprite, .. } = &mut it.kind {
                            *sprite = Some(scene::SpriteRef { png: if dm.new_account_button { "icon_cho.png".into() } else { "icon_ame.png".into() }, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                        }
                    }
                }

                scene::set_active(&mut roots_b, "tensei", dm.new_account_button);
            }
            if boot_stage == 2 {
                scene::set_active(&mut roots_b, "data0", boot_info.data0_visible);

                let slots = needy::boot::Slots::new(&saves_dir);
                for it in list_b.iter_mut() {
                    let p = it.path.as_str();
                    let slot = if p.contains("/ChooseUser/data1/") { Some(1) } else if p.contains("/ChooseUser/data2/") { Some(2) } else if p.contains("/ChooseUser/data3/") { Some(3) } else { None };
                    if let Some(n) = slot {
                        if p.ends_with("/Image") {
                            if let Kind::Image { sprite, .. } = &mut it.kind {
                                let ten = slots.exists(n, 1);
                                *sprite = Some(scene::SpriteRef { png: if ten { "icon_cho.png".into() } else { "icon_ame.png".into() }, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                            }
                        }
                    }
                }
            }

            if boot_stage == 1 && needy::settings::current_lang() == needy::stream::Lang::En {
                for it in list_b.iter_mut() {
                    if it.path.ends_with("/Splash") {
                        if let Kind::Image { sprite, .. } = &mut it.kind {
                            *sprite = Some(scene::SpriteRef { png: "bg_boot_en.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                        }
                    }
                }
            }
            for it in &list_b { if let Kind::Image { sprite: Some(sp), .. } = &it.kind { ensure_tex(&mut tex, &sp.png).await; } }

            if let Some((_, t0, new_game)) = welcome {
                let t = (now_ms.saturating_sub(t0)) as f32 / 1000.0;
                scene::set_active(&mut roots_b, "Welcome", true);
                if let Some(txt) = scene::sys_text("Window_Welcome") {
                    for it in list_b.iter_mut() {
                        if it.path.ends_with("/Welcome/Text (TMP)") { if let Kind::Text { text, .. } = &mut it.kind { *text = txt.clone(); } }
                    }
                }
                let (icon, sx, sy) = if !new_game {
                    ("icon_cho.png", 2.0, 2.0)
                } else if t < 0.2 {
                    ("icon_ame.png", 1.0 - t / 0.2, 1.0 + t / 0.2)
                } else {
                    ("icon_cho.png", 2.0 * ((t - 0.2) / 0.2).min(1.0), 2.0)
                };
                scene::set_scale(&mut roots_b, "data", sx, sy);
                for it in list_b.iter_mut() {
                    if it.path.ends_with("/Welcome/data/Image") {
                        if let Kind::Image { sprite, .. } = &mut it.kind {
                            *sprite = Some(scene::SpriteRef { png: icon.into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                        }
                    }
                }
            }
            draw_items(&list_b, &tex, k);
            if let (2, Some(dm), Some(r)) = (boot_stage, boot_dm.as_ref(), list_b.iter().find(|i| i.path.ends_with("/Dropdown")).map(|i| i.rect)) {
                text(&format!("DAY {}", dm.chosen), (r.x + 14.0) * k, (CANVAS_H - r.y - r.h * 0.35) * k, 26.0 * k, Color::new(0.3, 0.14, 0.8, 1.0));
                if boot_dd_open {


                    let rows = dd_visible_rows(dm.days.len());
                    let max_scroll = dd_max_scroll(dm.days.len());
                    let list = dd_list_rect(r, dm.days.len());
                    let (mx, my) = mouse_position();
                    let pt = view.to_canvas(mx, my);
                    let over = pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= list.y && pt.1 <= r.y + r.h;
                    pointer_input.list(list, "Dropdown");
                    boot_dd_scroll -= pointer.delta("Dropdown");
                    if over { boot_dd_scroll -= mouse_wheel().1 * DD_ROW_H * 2.0; }
                    boot_dd_scroll = boot_dd_scroll.clamp(0.0, max_scroll);
                    let start = dd_start(boot_dd_scroll, dm.days.len());
                    for (i, d) in dm.days.iter().enumerate().skip(start).take(rows) {
                        let rr = dd_row_rect(r, i - start);
                        let sel = *d == dm.chosen;
                        draw_rectangle(rr.x * k, (CANVAS_H - rr.y - rr.h) * k, rr.w * k, rr.h * k, if sel { Color::new(0.85, 0.75, 1.0, 1.0) } else { Color::new(0.97, 0.9, 1.0, 1.0) });
                        draw_rectangle_lines(rr.x * k, (CANVAS_H - rr.y - rr.h) * k, rr.w * k, rr.h * k, 2.0, Color::new(0.3, 0.14, 0.8, 1.0));
                        text(&format!("DAY {d}"), (rr.x + 14.0) * k, (CANVAS_H - rr.y - rr.h * 0.35) * k, 26.0 * k, Color::new(0.3, 0.14, 0.8, 1.0));
                    }
                }
            }

            let mut boot_hits: Vec<scene::ActionHit> = vec![];
            let mut boot_rects: Vec<SRect> = vec![];
            if boot_stage == 2 {
                let wl: Vec<(String, f32, f32, f32, f32, Option<String>)> = boot_win.list().iter().filter(|w| w.state != State::Minimized).map(|w| (w.app.clone(), w.x, w.y, w.w, w.h, w.tag.clone())).collect();
                for (app, x, y, w, h, _tag) in &wl {
                    let rect = SRect { x: 242.0 + x, y: y - h, w: *w, h: *h };
                    let title = titles.get(app).map_or_else(|| app.to_string(), |a| a.title());
                    if app == "ControlPanel" && cp.is_none() { cp = Some(Cp::from(&settings)); }
                    let pnl = (app == "ControlPanel").then(|| cp.as_ref().map(|c| scene::PanelView { bgm: c.bgm, se: c.se, lang: c.lang, res: c.res })).flatten();
                    if app == "MyPicture" { pic_scroll = (pic_scroll - scroll_delta(app, rect)).max(0.0); }
                    let pcv = (app == "MyPicture").then(|| pic_view(&settings, pic_open, pic_scroll));
                    if app == "ManualHaishin" { input::manual_keys(&mut mh, anim_tick); }
                    let mhv = (app == "ManualHaishin").then(|| mh.view(anim_tick, &clips));
                    let (mut items, mut hits) = scene::window_layout_dyn(&prefabs, app, &title, rect, &|_| None, &scene::Dyn { panel: pnl.as_ref(), pics: pcv.as_ref(), manual: mhv.as_ref(), ..Default::default() });
            localize_dialog(app, &mut items);
                    lastend_buttons(app, &mut items, &mut hits);
                    if ADAPTIVE { adapt_header(rect, &mut items, &mut hits); }
                    for h in hits.iter_mut() { if h.action.starts_with("win:") { h.action = format!("{}:{app}", h.action); } }
                    for it in &items { if let Some(sp) = it.sprite() { ensure_tex(&mut tex, &sp.png).await; } }
                    draw_items(&items, &tex, k);
                    pointer_input.window(app, rect, &hits, None);
                    #[cfg(target_os = "android")]
                    if let Some(bottom) = input::field_bottom(view, &hits, mh.selected, macroquad::miniquad::window::dpi_scale()) {
                        if keyboard_bottom != bottom {
                            keyboard_bottom = bottom;
                            input::position_keyboard(bottom);
                        }
                    }
                    boot_hits = hits;
                    boot_rects.push(rect);
                }
            }


            let mut boot_gal_hover = false;
            if boot_stage == 2 && matches!(boot_menu.screen, needy::boot::Screen::ChooseUser) {
                let gal = needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang());
                let strip = SRect { x: 242.0, y: 6.0, w: 1436.0, h: 124.0 };
                let lay = scene::Layout { vertical: false, pad: [0.0; 4], spacing: 8.0, align: 4, control_w: false, control_h: false, expand_w: false, expand_h: false };
                let slots = scene::layout_slots(&lay, strip, &vec![[32.0, 40.0]; gal.len()]);
                let (mx, my) = mouse_position();
                let (ptx, pty) = view.to_canvas(mx, my);
                let mut tip: Option<String> = None;
                for (e, r) in gal.iter().zip(&slots) {
                    let (x, y, w, h) = (r.x * k, (CANVAS_H - r.y - r.h) * k, r.w * k, r.h * k);
                    draw_rectangle(x, y, w, h, if e.achieved { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.09, 0.0, 0.996, 1.0) });
                    if ptx >= r.x && ptx <= r.x + r.w && pty >= r.y && pty <= r.y + r.h { tip = Some(format!("{}\n{}", e.name, e.jisseki)); boot_gal_hover = true; }
                }
                if let Some(t) = tip {

                    let msz = (18.0 * k) as u16;
                    let measure = |s: &str| FONT.with(|f| measure_advance(s, f.borrow().as_ref(), msz as f32));
                    let mut lines: Vec<String> = vec![];
                    for (i, para) in t.lines().enumerate() {
                        let w = if i == 0 { 340.0 * k } else { 320.0 * k };
                        lines.extend(wrap_measured(para, w, &measure));
                    }
                    let bw = lines.iter().map(|l| measure(l)).fold(0.0_f32, f32::max) + 16.0;
                    let bh = lines.len() as f32 * 22.0 * k + 10.0 * k;
                    let (bx, by) = ((mx - view.ox + 12.0).min(CANVAS_W * k - bw).max(-view.ox), (my - view.oy - bh - 8.0).max(-view.oy));
                    draw_rectangle(bx, by, bw, bh, Color::new(0.1, 0.0, 0.15, 0.92));
                    for (i, l) in lines.iter().enumerate() { text(l, bx + 8.0, by + (22.0 + i as f32 * 22.0) * k, 18.0 * k, WHITE); }
                }
            }

            let area = |name: &str| -> Option<SRect> {


                if name == "Dropdown" {
                    return list_b.iter().find(|i| i.path.ends_with("/Dropdown")).map(|i| i.rect);
                }
                let mut r: Option<SRect> = None;
                for it in list_b.iter().filter(|i| i.path.ends_with(&format!("/{name}")) || i.path.contains(&format!("/{name}/"))) {
                    r = Some(match r { None => it.rect, Some(a) => {
                        let (x0, y0) = (a.x.min(it.rect.x), a.y.min(it.rect.y));
                        let (x1, y1) = ((a.x + a.w).max(it.rect.x + it.rect.w), (a.y + a.h).max(it.rect.y + it.rect.h));
                        SRect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
                    } });
                }
                r
            };
            let mut pressed: Option<String> = None;
            if boot_frames % 20 == 0 { if let Some(st) = boot_script.pop() { pressed = Some(st); } }
            if let Some(p) = pressed.as_deref().and_then(|p| p.strip_prefix("at:")) {
                let v: Vec<f32> = p.split([';', 'x']).filter_map(|x| x.trim().parse().ok()).collect();
                if let [x, y] = v[..] { click_b = Some((x, y)); }
            }

            if let Some(p) = pressed.as_deref().and_then(|p| p.strip_prefix("cursor:at:")) {
                if let Some(pt) = parse_canvas_point(p) { cursor_at = Some(pt); }
            }

            if let (Some(st), Some(c)) = (pressed.as_deref().filter(|p| p.starts_with("cp:")), cp.as_mut()) {
                let (act, v) = st.split_once('@').map_or((st, 0.0), |(a, v)| (a, v.parse().unwrap_or(0.0)));
                match cp_action(act, SRect { x: 0.0, y: 0.0, w: 100.0, h: 1.0 }, v, c) {
                    Some(true) => { settings.bgm_volume = c.bgm; settings.se_volume = c.se; settings.set_lang(CP_LANGS[c.lang]); settings.resolution = res_name(c.res).into(); apply_resolution(&settings.resolution); needy::settings::select_lang(CP_LANGS[c.lang]); apply_font(CP_LANGS[c.lang]).await; let _ = settings.save(&settings_path); audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se)); boot_win.close_app("ControlPanel"); cp = None; }
                    Some(false) => { audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume)); boot_win.close_app("ControlPanel"); cp = None; }
                    None => {
                        if act == "cp:bgm" || act == "cp:se" {
                            audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                        }
                    }
                }
            }
            if let Some(st) = pressed.as_deref().filter(|p| p.starts_with("mh:")) { mh.act(st, anim_tick); }
            if let Some(st) = pressed.as_deref().filter(|p| p.starts_with("pic:")) {
                if let Some(f) = pic_action(st, &mut pic_open, &mut pic_scroll) { ensure_tex(&mut tex, &format!("pics/{f}.png")).await; viewer = Some(f); }
            }
            let mut click_b = if viewer.is_some() && click_b.is_some() { viewer = None; None } else { click_b };
            if let Some((cx, cy)) = click_b {
                if let Some(h) = boot_hits.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h) {
                    if let Some(app) = h.action.strip_prefix("win:close:") { boot_win.close_app(app); if app == "ManualHaishin" { audio.bgm("BGM_OP_PV", false).await; } }
                    else if let Some(app) = h.action.strip_prefix("win:min:") { boot_win.minify_app(app); }
                    else if let Some(app) = h.action.strip_prefix("win:max:") { boot_win.toggle_maximize(app); }
                    else if h.action.starts_with("mh:") { mh.act(&h.action, anim_tick); input::focus_field(&h.action); }
                    else if h.action.starts_with("pic:") {
                        if let Some(f) = pic_action(&h.action, &mut pic_open, &mut pic_scroll) { ensure_tex(&mut tex, &format!("pics/{f}.png")).await; viewer = Some(f); }
                    }
                    else if h.action.starts_with("cp:") {
                        if let Some(c) = cp.as_mut() {
                            match cp_action(&h.action, h.rect, cx, c) {
                                Some(true) => { settings.bgm_volume = c.bgm; settings.se_volume = c.se; settings.set_lang(CP_LANGS[c.lang]); settings.resolution = res_name(c.res).into(); apply_resolution(&settings.resolution); needy::settings::select_lang(CP_LANGS[c.lang]); apply_font(CP_LANGS[c.lang]).await; let _ = settings.save(&settings_path); audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se)); boot_win.close_app("ControlPanel"); cp = None; }
                                Some(false) => { audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume)); boot_win.close_app("ControlPanel"); cp = None; }
                                None => {
                                    if h.action == "cp:bgm" || h.action == "cp:se" {
                                        audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                                    }
                                }
                            }
                        }
                    }
                    else if h.action == "lastend:cancel" {

                        boot_win.close_app("LastEnd");
                        boot_win.close_app("sayonalastDialog");
                    }
                    else if h.action == "lastend:ok" {

                        boot_win.clean_all();
                        g = completed_game();
                        reset_wrist!(g);
                        boot_slot = 0;
                        runner = Runner::new();
                        ending_q.clear();
                        ending_q.push("Ending_Completed".into());
                        boot_stage = 3;
                        boot_frames = 0;
                        boot_sound_stage = u8::MAX;
                        last_day = -1;
                        last_part = -1;
                        last_saved_day = -1;

                        load_entry = false;
                        basic_opened = false;
                        boot_dm = None;
                        boot_dd_open = false;
                        status_line = "LastEnd: новая игра".into();
                    }
                    click_b = None;
                } else if boot_rects.iter().any(|r| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) {
                    click_b = None;
                }
            }
            let hit = |name: &str| -> bool {
                area(name).is_some_and(|r| click_b.is_some_and(|(cx, cy)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h))
            };
            match boot_stage {

                0 => if bt >= 9.4 || click_b.is_some() { boot_stage = 1; boot_frames = 0; },
                1 => if bt >= 9.4 || click_b.is_some() { boot_stage = 2; boot_frames = 0; },
                _ => {
                    use needy::boot::{Action, Screen};
                    let is = |n: &str| pressed.as_deref() == Some(n) || hit(n);

                    if !matches!(boot_menu.screen, Screen::Caution) {
                        for (btn, app) in [("button_setting", "ControlPanel"), ("button_picture", "MyPicture"), ("button_livestream_generator", "ManualHaishin")] {

                            if is(btn) { if app == "ManualHaishin" { audio.stop(); } boot_win.new_window(app, false); }
                        }
                    }
                    let mut act: Option<Action> = None;
                    match boot_menu.screen {
                        Screen::Caution => {


                            if is("OK") { audio.stop_by_type(needy::audio::BOOT_SE_HDD); audio.se("SE_piporo").await; boot_menu.accept(); }
                            if is("Cancel") { audio.se("SE_piporo").await; act = boot_menu.cancel(); }
                        }
                        Screen::ChooseUser => {

                            if is("data0") && boot_info.data0_visible {
                                boot_win.new_window("LastEnd", false);
                            }
                            for slot in 1..=3u32 { if is(&format!("data{slot}")) { boot_dm = boot_menu.choose_slot(slot); } }
                        }
                        Screen::ChooseDay { .. } => {
                            let mut dd_used = false;

                            if let (Some(dm), Some(r)) = (boot_dm.as_ref(), area("Dropdown")) {
                                if boot_dd_open {
                                    if let Some(pt) = click_b {
                                        if let Some(d) = dd_day_at(&dm.days, boot_dd_scroll, r, pt) { boot_dm = boot_menu.choose_day(d); }
                                        boot_dd_open = false;
                                        boot_dd_scroll = 0.0;
                                        dd_used = true;
                                    }
                                } else if is("Dropdown") {


                                    boot_dd_open = true;
                                    let idx = dm.days.iter().position(|d| *d == dm.chosen).unwrap_or(0);
                                    boot_dd_scroll = dd_scroll_to_show(idx, dm.days.len());
                                }
                            }
                            if !dd_used && is("kettei") { act = boot_menu.press_start(); }

                            if !dd_used && is("tensei") { act = boot_menu.press_new_account(); }
                            if !dd_used && is("Back") { boot_menu.back(); boot_dd_open = false; }
                        }
                        _ => {}
                    }
                    match act {

                        Some(a @ Action::NewGame { .. }) | Some(a @ Action::Resume { .. }) => {
                            audio.stop();
                            audio.se("SE_command_execute").await;
                            let new_game = matches!(a, Action::NewGame { .. });
                            welcome = Some((a, now_ms, new_game));
                        }
                        Some(Action::Quit) => break,
                        None => {}
                    }
                }
            }

            if let Some((a, t0, _)) = welcome.clone() {
                if now_ms.saturating_sub(t0) >= 1500 {
                    welcome = None;
                    match a {
                        Action::NewGame { slot } => {
                            boot_slot = slot;
                            load_entry = false;

                            basic_opened = false;
                            last_saved_day = -1;
                            boot_stage = 3;
                        }
                        Action::Resume { slot, file } => {
                            boot_slot = slot;
                            match boot_slots.load_file(&file) {
                                Ok(loaded) => {
                                    g = loaded;
                                    reset_wrist!(g);
                                    runner = Runner::new();
                                    reset_jine_conversation(&mut jine_msgs, &mut jine_births, &mut jine_opts, &mut jine_part, &mut jine_scroll);
                                    restore_history(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, &mut timeline);
                                    timeline.restore_posts(g.status.get(StatusType::DayIndex), &krep_t, &mut roll);
                                    poke_state.clear(); poke_feeds.clear(); poke_fresh.clear();
                                    tekitou = needy::jine::Tekitouhenji::new();
                                    jine_shown = None;
                                    jine_since = now_ms;
                                    jine_len = 0;
                                    just_loaded = true;
                                    last_saved_day = g.status.get(StatusType::DayIndex);
                                    last_day = -1;
                                    last_part = -1;
                                    if let Some(b) = needy::audio::mainloop_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower), g.flags.is_horror) { want_bgm = Some((b.to_string(), true)); }
                                    if slot == 0 { g.flags.now_ending = true; g.flags.ending_completed = true; g.flags.now_ending_name = Some("Completed".into()); }
                                    load_entry = true;
                                    basic_opened = false;
                                    boot_stage = 3;
                                }
                                Err(e) => {
                                    eprintln!("не удалось загрузить {file}: {e}");
                                    status_line = format!("не удалось загрузить {file}: {e}");
                                    let mut m = needy::boot::start(&settings, &saves_dir).0;
                                    m.accept();
                                    boot_dm = if (1..=3).contains(&slot) { m.choose_slot(slot) } else { None };
                                    boot_menu = m;
                                    boot_dd_open = false;
                                    boot_stage = 2;
                                    boot_frames = 0;
                                    boot_sound_stage = u8::MAX;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            if settings.manual_animation_history != mh.history {
                settings.manual_animation_history.clone_from(&mh.history);
                let _ = settings.save(&settings_path);
            }
            if let Some(f) = &viewer { draw_viewer(&tex, f); }


            set_default_camera();
            reset_scissor();
            draw_letterbox(view);
            if boot_stage >= 2 && welcome.is_none() {
                if !boot_cursor_shown { boot_cursor_shown = true; boot_center = 1; }
                let pt = cursor_at.unwrap_or_else(|| { let (mx, my) = mouse_position(); view.to_canvas(mx, my) });
                let inside = |r: SRect| pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= r.y && pt.1 <= r.y + r.h;
                let mut over_click = boot_hits.iter().any(|h| inside(h.rect));
                for n in ["OK", "Cancel", "data1", "data2", "data3", "Dropdown", "kettei", "Back", "button_setting", "button_picture", "button_livestream_generator"] {
                    if area(n).is_some_and(inside) { over_click = true; }
                }
                over_click |= boot_gal_hover;
                let kind = cursor::pick(cursor::Hover { over_clickable: over_click, edge: None, waiting: false, denied: false });

                let at = if boot_center > 0 { boot_center -= 1; view.to_screen(CANVAS_W * 0.5, CANVAS_H * 0.5) } else { view.to_screen(pt.0, pt.1) };
                if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} click={over_click}"); }
                draw_cursor(&cursor_tex, kind, at);
            }
            frame += 1;
            if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
            finish_frame(&mut tex, &audio, clips.len());
            next_frame().await;
            continue;
        }

        if let Some(om) = omake.as_mut() {
            let k = view.k;

            if let Some(z) = om.open {
                let pics = scene::omake_pics(z);
                if om.revealed < pics.len() {
                    if get_time() >= om.next_reveal {
                        om.revealed += 1;
                        om.next_reveal = get_time() + 0.12;
                        audio.se("SE_tweet_load").await;
                    }
                } else if !om.finished_open {
                    om.finished_open = true;
                    om.show_continue = true;
                    if !settings.unlocked_zip.contains(&(z as i32)) { settings.unlocked_zip.push(z as i32); }
                    for (_, f) in &pics { settings.add_image(f); }
                    let _ = settings.save(&settings_path);
                }
            }
            let (mut items, hits) = scene::omake_items(&prefabs, om.open, om.revealed, om.show_continue, &settings.unlocked_zip);
            if ADAPTIVE {
                if let Some(panel) = items.iter_mut().find(|i| i.path == "omake/panel") { panel.rect = screen_rect(view); }
            }
            ensure_item_tex(&items, &mut tex).await;
            draw_items(&items, &tex, k);
            let (mx, my) = mouse_position();

            let mut pt = pointer_press.or(cursor_at).unwrap_or_else(|| view.to_canvas(mx, my));
            let mut clicked = pointer_press.is_some() && !stand_ui;

            if (frame == 10 && std::env::var("NEEDY_OMAKE_CLICK").is_ok()) || (frame == 150 && std::env::var("NEEDY_OMAKE_CLICK2").is_ok()) {
                let v = if frame == 10 { std::env::var("NEEDY_OMAKE_CLICK").unwrap_or_default() } else { std::env::var("NEEDY_OMAKE_CLICK2").unwrap_or_default() };
                if let Some(p) = parse_canvas_point(&v) { pt = p; clicked = true; }
            }
            if let Some(file) = viewer.clone() {

                ensure_tex(&mut tex, &format!("pics/{file}.png")).await;
                draw_viewer(&tex, &file);
                if clicked { viewer = None; }
            } else if clicked {
                let hit = hits.iter().rev().find(|h| pt.0 >= h.rect.x && pt.0 <= h.rect.x + h.rect.w && pt.1 >= h.rect.y && pt.1 <= h.rect.y + h.rect.h).map(|h| h.action.clone());
                if let Some(act) = hit {
                    if let Some(n) = act.strip_prefix("omake:zip:").and_then(|v| v.parse::<usize>().ok()) {

                        audio.se("SE_piporo").await;
                        om.open = Some(n);
                        om.revealed = 0;
                        om.next_reveal = get_time();
                        om.show_continue = false;
                        om.finished_open = false;
                    } else if let Some(f) = act.strip_prefix("omake:pic:") {
                        viewer = Some(f.to_string());
                    } else if act == "omake:continue" {

                        g = Game::new();
                        reset_wrist!(g);
                        runner = Runner::new();
                        ending_q.clear();
                        playback = None;
                        omake = None;
                        needy = None;
                        needy_prompt = None;
                        live_s = None;
                        timeline = needy::poketter::Timeline::default();
                        jine_msgs.clear(); jine_births.clear();
                        jine_opts.clear();
                        tekitou = needy::jine::Tekitouhenji::new();
                        poke_state.clear();
                        poke_feeds.clear();
                        poke_fresh.clear();
                        daypass = None;
                        last_day = -1;
                        last_part = -1;
                        result_view.clear();
                        result_posts = Default::default();
                        start_open = false;
                        boot_menu = needy::boot::start(&settings, &saves_dir).0;
                        boot_dm = None;
                        boot_dd_open = false;
                        boot_stage = 0;
                        boot_frames = 0;
                        boot_sound_stage = u8::MAX;
                        status_line = "галерея: BiosToLoad".into();
                    }
                }
            }


            set_default_camera();
            reset_scissor();
            if !ADAPTIVE { draw_letterbox(view); }
            let kind = gallery_cursor(&hits, viewer.is_some(), pt);
            if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} omake"); }
            draw_cursor(&cursor_tex, kind, view.to_screen(pt.0, pt.1));
            frame += 1;
            if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
            finish_frame(&mut tex, &audio, clips.len());
            next_frame().await;
            continue;
        }

        if let Some(scr) = ending_screen.as_mut() {
            let k = view.k;
            let (mut items, blocks) = scene::ending_screen_items(&prefabs, &scr.id, &settings.mita_end);
            if ADAPTIVE {
                if let Some(bg) = items.iter_mut().find(|i| i.path == "EndingBlue") {
                    bg.rect = screen_rect(view);
                }
            }
            ensure_item_tex(&items, &mut tex).await;
            draw_items(&items, &tex, k);

            let (mx, my) = mouse_position();
            let pt = view.to_canvas(mx, my);
            if let Some(b) = blocks.iter().find(|b| pt.0 >= b.rect.x && pt.0 <= b.rect.x + b.rect.w && pt.1 >= b.rect.y && pt.1 <= b.rect.y + b.rect.h) {
                let t = needy::master::ending();
                let lang = needy::settings::current_lang();
                let name = needy::endings::title(&t, &b.id, lang).unwrap_or_default();
                let js = t.find(&b.id).map(|r| needy::stream::body_with(r, "Jisseki", lang).to_string()).unwrap_or_default();
                let label = if js.is_empty() || js == "N/A" { name } else { format!("{name}\n{js}") };
                let lines: Vec<&str> = label.lines().collect();
                let bw = lines.iter().map(|l| needy::ui::text_width(l, 18.0)).fold(0.0_f32, f32::max) * k + 16.0;
                let bh = (lines.len() as f32 * 22.0 + 10.0) * k;
                let bx = (mx - view.ox + 12.0).min(CANVAS_W * k - bw).max(-view.ox);
                let by = (my - view.oy - bh - 8.0).max(-view.oy);
                draw_rectangle(bx, by, bw, bh, Color::new(0.0, 0.0, 0.1, 0.92));
                for (i, l) in lines.iter().enumerate() { text(l, bx + 8.0, by + (22.0 + i as f32 * 22.0) * k, 18.0 * k, WHITE); }
            }


            let stand_click = frame == 30 && std::env::var("NEEDY_ENDING_CLICK").is_ok();
            if (stand_click || (pointer_press.is_some() && !stand_ui)) && scr.clicked.is_none() && (stand_click || get_time() - scr.t0 > 0.4) {
                scr.clicked = Some(get_time());


                audio.stop_all();
                if scr.jisatu {

                    runner.enqueue("Event_Rentan_Comeback");
                    ending_screen = None;
                    status_line = "концовка-обманка: день продолжается".into();
                }
            } else if let Some(t) = scr.clicked {

                if get_time() - t > 1.4 {
                    let mut zips: Vec<i32> = settings.unlocked_zip.clone();
                    zips.sort();
                    zips.dedup();
                    if zips.len() < 30 {

                        ending_screen = None;
                        omake = Some(OmakeState::new(None));
                        status_line = "галерея: ChooseZip".into();
                    } else {
                    g = Game::new();
                    reset_wrist!(g);
                    runner = Runner::new();
                    ending_q.clear();
                    playback = None;
                    ending_screen = None;
                    needy = None;
                    needy_prompt = None;
                    live_s = None;
                    timeline = needy::poketter::Timeline::default();
                    jine_msgs.clear(); jine_births.clear();
                    jine_opts.clear();
                    tekitou = needy::jine::Tekitouhenji::new();
                    poke_state.clear();
                    poke_feeds.clear();
                    poke_fresh.clear();
                    fx_queue.clear();
                    daypass = None;
                    last_day = -1;
                    last_part = -1;
                    result_view.clear();
                    result_posts = Default::default();
                    start_open = false;
                    boot_menu = needy::boot::start(&settings, &saves_dir).0;
                    boot_dm = None;
                    boot_dd_open = false;
                    boot_stage = 0;
                    boot_frames = 0;
                    boot_sound_stage = u8::MAX;
                    status_line = "концовка: BiosToLoad".into();
                    }
                }
            }
            set_default_camera();
            reset_scissor();
            if !ADAPTIVE { draw_letterbox(view); }
            frame += 1;
            if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
            finish_frame(&mut tex, &audio, clips.len());
            next_frame().await;
            continue;
        }
        let k = view.k;
        let (sw, sh) = (screen_width(), screen_height());
        if ADAPTIVE {
            let extra = desktop_extension(view);
            if extra != shell_extra {
                shell_extra = extra;
                adapt_shell(&mut roots, extra);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
                hits = scene::shortcuts_ex(&roots, start_open);
                drag = None;
                resize = None;
            }
            g.windows.extend_desktop(extra);
        }
        if !post_rt.as_ref().is_some_and(|r| r.texture.width() == sw && r.texture.height() == sh) {
            scene::clear_poke_wraps();
            post_rt = Some(render_target(sw.max(1.0) as u32, sh.max(1.0) as u32));
            post_rt2 = Some(render_target(sw.max(1.0) as u32, sh.max(1.0) as u32));
            for r in [post_rt.as_ref(), post_rt2.as_ref()].into_iter().flatten() { r.texture.set_filter(FilterMode::Nearest); }
        }
        let rt = post_rt.clone().unwrap();
        let horror_dialogue = runner.current.as_ref().is_some_and(|a| a.event == "Scenario_horror_day5_day");
        let panel_flipped = horror_dialogue && horror_panel.flipped(now_ms);
        let mut panel_camera = camera_for_rt(sw, sh, view, rt.clone());
        if panel_flipped { panel_camera.zoom.y *= -1.0; }
        set_camera(&panel_camera);
        clear_background(Color::new(0.0, 0.0, 0.0, 1.0));

        let tutorial_at_start = tips.tutorial.is_some();


        if let Some((kind, r)) = cp_drag.clone() {
            if let Some((mx, _)) = drag_point {
                if let Some(c) = cp.as_mut() {
                    let v = (((mx - r.x) / r.w.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as i32;
                    let changed = if kind == "cp:bgm" { let old = c.bgm; c.bgm = v; old != v } else { let old = c.se; c.se = v; old != v };
                    if changed {
                        audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                        if kind == "cp:se" && now_ms >= cp_se_preview {
                            want_se.push("SE_per".into());
                            cp_se_preview = now_ms + 1667;
                        }
                    }
                }
            } else {
                cp_drag = None;
            }
        }


        let hints_now: Vec<String> = needy::neta::next_hints(&g.neta, g.status.get(StatusType::Follower)).into_iter().map(|h| h.0).collect();
        if last_hints.as_ref() != Some(&hints_now) {
            last_hints = Some(hints_now);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }



        let want_shortcuts_alpha = if g.shortcuts_enabled { 1.0f32 } else { 0.2f32 };
        if (shortcuts_alpha - want_shortcuts_alpha).abs() > 0.001 {
            shortcuts_alpha = want_shortcuts_alpha;
            scene::set_alpha(&mut roots, "ShortCutParent", shortcuts_alpha);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
            hits = scene::shortcuts_ex(&roots, start_open);
        }
        if let Some(h) = &last_hints {
            apply_sidebar_hints(&mut list, h, g.status.get(StatusType::Yami));
        }
        if wrist_red_since.is_some() {
            let fade = wrist_fade_since.map_or(0.0, |t| ((get_time() - t) / 32.0).clamp(0.0, 1.0) as f32);
            if let Some(item) = list.iter_mut().find(|it| it.path.ends_with("/MainPanel")) {
                if let Kind::Image { color, .. } = &mut item.kind {
                    *color = [1.0, fade, fade, 1.0];
                }
            }
            if fade >= 1.0 {
                wrist_red_since = None;
                wrist_fade_since = None;
            }
        }


        if needy::settings::current_lang() != shell_lang {
            shell_lang = needy::settings::current_lang();
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
            hits = scene::shortcuts_ex(&roots, start_open);
            timeline.relocalize(&tweets_t, &krep_t, shell_lang);
            result_posts.relocalize(&tweets_t, &krep_t, shell_lang);
        }

        let day_now_label = g.status.get(StatusType::DayIndex);
        for it in list.iter_mut() {
            if let Kind::Text { text, .. } = &mut it.kind {
                if it.path.ends_with("/Taskbar/StartButton/Text (TMP)") {
                    *text = scene::sys_text("Start_Menu_Open").unwrap_or_else(|| "スタート".into());
                } else if it.path.ends_with("/Taskbar/DayButton/Text (TMP)") {
                    *text = if day_now_label > 30 { "????".into() } else { scene::day_text(day_now_label, false) };
                }
            }
        }


        let mut meta_finished = false;
        if let Some(m) = meta.as_mut() {
            m.tick(elapsed_s * meta_speed);
            if meta_auto && m.waiting_click {
                m.click(1);
            }
            meta_sync_scene(&mut roots, m, 1.0 + 5.0 * (m.elapsed / 60.0).min(1.0));
            list = scene::draw_list_ex(&roots, Some(&only), start_open);

            if let Some(idx) = list.iter().position(|i| i.path.ends_with("/jimakuText")) {
                let r = list[idx].rect;
                let text = m.visible_text();
                let tw = text.lines().map(|l| needy::ui::text_width(l, 24.0)).fold(0.0_f32, f32::max) + 28.0;
                let pw = tw.clamp(120.0, r.w);
                let ph = if text.lines().count() > 1 { r.h } else { 44.0 };
                list.insert(idx, scene::Item {
                    path: "meta/jimaku_plate".into(),
                    rect: SRect { x: r.x + (r.w - pw) / 2.0, y: r.y + (r.h - ph) / 2.0, w: pw, h: ph },
                    alpha: 0.9,
                    kind: Kind::Image { sprite: Some(scene::SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 1.0 }), color: [0.3019608, 0.13725491, 0.8117647, 0.8], sliced: false },
                });
            }
            for e in m.take_events() {
                if std::env::var("NEEDY_CUE_LOG").is_ok() {
                    eprintln!("META f={frame} {e}");
                }
            }
            meta_finished = m.finished;
        }
        if meta_finished {

            if !g.achievements.iter().any(|a| a == "Ending_Meta") {
                g.achievements.push("Ending_Meta".into());
            }
            meta = None;
            want_stop_all = true;
            status_line = "концовка Meta: CallEnding".into();
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("META end → CallEnding");
            }
        }


        ensure_item_tex(&list, &mut tex).await;
        let horror_cast = g.flags.now_ending_name.as_deref() == Some("KowaiInternet") && g.windows.is_app_open("LiveDark");
        let ginga = g.flags.now_ending_name.as_deref() == Some("Ginga");
        let grand = g.flags.now_ending_name.as_deref() == Some("Grand");
        let dark_cast = horror_cast || ((ginga || grand) && g.windows.is_app_open("LiveDark"));
        let taskbar_locked = (live_s.is_some() && g.windows.is_app_open("Broadcast")) || wrist_red_since.is_some()
            || ginga || grand || g.flags.now_ending_name.as_deref() == Some("KowaiInternet")
            || runner.current.as_ref().is_some_and(|a| a.event == "Scenario_horror_day5_day");
        if taskbar_locked {
            g.windows.close_app("LoadData");
            g.windows.close_app("LoadDialog");
            if start_open {
                start_open = false;
                list = scene::draw_list_ex(&roots, Some(&only), false);
                hits = scene::shortcuts_ex(&roots, false);
            }
        }
        let split = scene::taskbar_index(&list);
        draw_items(&list[..split], &tex, k);
        if frame == 3 {


            if let Ok(v) = std::env::var("NEEDY_TWEET") {
                for t in v.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    let reps = if std::env::var("NEEDY_POKE_REPS").is_ok() {
                        kpools.for_tweet(t, g.status.get(StatusType::Follower), true, &mut roll)
                    } else {
                        vec![]
                    };
                    timeline.post_on(g.status.get(StatusType::DayIndex), &tweets_t, &krep_t, t, &reps, true, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll);
                }
            }
        }

        if frame == 4 {
            if let Ok(v) = std::env::var("NEEDY_ENDING_DIALOG") {
                g.flags.now_ending = true;
                g.flags.now_ending_name = Some(v.trim_start_matches("Ending_").to_string());
                g.windows.new_window("EndingDialog", true);
                g.windows.uncloseable("EndingDialog");
            }

            if let Ok(v) = std::env::var("NEEDY_COMPACT") {
                for app in v.split(',').filter(|s| !s.is_empty()) { g.windows.new_window_compact(app.trim(), false, false); }
            }
            if let Ok(v) = std::env::var("NEEDY_NOINTERACTIVE") {
                for app in v.split(',').filter(|s| !s.is_empty()) { g.windows.new_window_nointeractive(app.trim()); }
            }

            if std::env::var("NEEDY_DIE").is_ok() {
                let now = get_time();
                die_start = Some(now);
                die_next = now;
                die_drawn = 0;
                die_texts.clear();
            }
        }
        if frame == 5 {
            if let Ok(n) = std::env::var("NEEDY_VIDEO") { fx_queue.push((now_ms, needy::actionfx::Fx::Video(n))); }

            if let Ok(v) = std::env::var("NEEDY_CHIPGET_EVENT") {
                if let Some((a, l)) = v.split_once(':').and_then(|(a, l)| Some((a.trim().to_string(), l.trim().parse::<i32>().ok()?))) {
                    if needy::neta::discovered_chip(&a, l).is_some() {
                        runner.enqueue("SetJineSeparator");
                        runner.enqueue(&format!("ChipGet_{a}_{l}"));
                        runner.enqueue("ChipGet_Show");
                    }
                }
            }
        }


        if video_inside && video.is_some() {
            if let Some(started) = mv_started {
                let elapsed = get_time() - started;
                if !mv_music_started && elapsed >= f64::from(needy::audio::MV_BGM_DELAY_MS) / 1000.0 {
                    #[cfg(target_os = "android")]
                    if let Some(rx) = movie_music.take() {
                        match rx.try_recv() {
                            Ok(samples) => {
                                let sound = quad_snd::Sound::from_samples(audio.ensure_ctx(), samples);
                                audio.loaded.insert("BGM_InternetOverdose".into(), sound);
                            }
                            Err(std::sync::mpsc::TryRecvError::Empty) => movie_music = Some(rx),
                            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
                        }
                    }
                    #[cfg(target_os = "android")]
                    let ready = movie_music.is_none();
                    #[cfg(not(target_os = "android"))]
                    let ready = true;
                    if ready {
                        want_bgm = Some(("BGM_InternetOverdose".into(), false));
                        mv_music_started = true;
                    } else {
                        let origin = get_time() - f64::from(needy::audio::MV_BGM_DELAY_MS) / 1000.0;
                        mv_started = Some(origin);
                        if let Some(v) = &mut video { v.started = origin; }
                    }
                }
                if elapsed >= f64::from(needy::audio::MV_BGM_DELAY_MS + needy::audio::MV_DURATION_MS) / 1000.0 {
                    video = None;
                    mv_started = None;
                    want_bgm = Some(("BGM_InternetOverdose8bit".into(), true));
                }
            }
        }
        #[cfg(target_os = "android")]
        if video_inside && video.as_mut().is_some_and(|v| v.stalled(get_time())) {
            video = None;
            mv_started = None;
            want_bgm = Some(("BGM_InternetOverdose8bit".into(), true));
        }
        let mv_shown = video_inside && video.is_some();
        if mv_shown && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back)) {
            video = None;
            fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
            want_bgm = Some(("BGM_InternetOverdose8bit".into(), true));
        }



        let chip_now = get_time() as f32;
        if let Some(cg) = chip_get.as_mut() {
            if let Some(se) = cg.update(chip_now) {
                want_se.push(se.into());
            }
            if cg.finished() {
                chip_get = None;
                event_hold_until = 0;
            }
        }
        chip_next_rect = None;

        let result_open = g.windows.is_app_open("Result");
        if !result_open {
            result_view.clear();
            result_posts = Default::default();

            poke_state.remove("Result");
        } else {
            for q in &g.tweet_queue {
                if !result_view.iter().any(|(id, om)| id == &q.0 && *om == q.1) {


                    result_view.insert(0, (q.0.clone(), q.1));
                    let reps = kpools.for_tweet(&q.0, g.status.get(StatusType::Follower), q.1, &mut roll);
                    result_posts.post_on(q.2, &tweets_t, &krep_t, &q.0, &reps, q.1, shell_lang, g.status.get(StatusType::Follower), &mut roll);
                }
            }
        }

        if !g.windows.is_app_open("Poketter") { poke_state.remove("Poketter"); }



        if g.windows.get("Dinder").is_none() { deck = None; }
        let completed_after_out = g.flags.ending_completed && g.status.get(StatusType::DayIndex) == 30
            && completed_departure_at.is_some();
        if !completed_after_out && completed_departure_at.take().is_some() {
            roots = scene::main_scene();
            if ADAPTIVE { adapt_shell(&mut roots, shell_extra); }
            hits = scene::shortcuts_ex(&roots, start_open);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }
        let webcam_hidden = completed_after_out && completed_departure_at.is_some_and(|start: u64| {
            let second = now_ms.saturating_sub(start) / 1000;
            second < 8 && second % 2 == 0
        });
        if ADAPTIVE { g.windows.extend_desktop(shell_extra); }
        if g.windows.get("Keijiban").is_none() {
            kthread = None;
            thread_start = None;
            text_scroll.remove("Keijiban");
        }
        if g.windows.get("KeijibanMini").is_none() { kmini.clear(); }
        if g.windows.get("EgosaResult").is_none() {
            egosa_start = None;
            egosa_ready = false;
            egosa_page.clear();
            text_scroll.remove("EgosaResult");
        }
        let wl: Vec<(String, f32, f32, f32, f32, Option<String>, needy::windows::WinKind)> = g.windows.list().iter().filter(|w| w.state != State::Minimized && !(webcam_hidden && w.app == "Webcam")).map(|w| (w.app.clone(), w.x, w.y, w.w, w.h, w.tag.clone(), w.kind)).collect();

        let mut win_hits: Vec<(SRect, Vec<scene::ActionHit>)> = vec![];
        let mut win_rects: Vec<(String, SRect, needy::windows::WinKind)> = vec![];
        if !g.windows.is_app_open("ControlPanel") && !boot_win.is_app_open("ControlPanel") {
            cp_drag = None;

            if cp.take().is_some() {
                audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume));
            }
        }
        pill_dose.retain(|a, _| g.windows.is_app_open(a));
        pill_shake.retain(|a, _| g.windows.is_app_open(a));
        let real_now = get_time();
        if horror_water_at.is_some_and(|at| real_now >= at) {
            horror_water = true;
            horror_water_at = None;
        }
        if !runner.current.as_ref().is_some_and(|a| a.event == "Event_Pinojien") { pinojien_reply = None; pinojien_input.clear(); }
        if pinojien_reply.as_ref().is_some_and(|(at, _)| real_now >= *at) {
            if let Some((_, body)) = pinojien_reply.take() {
                g.kitune_jien = body.clone();
                let part = g.status.get(StatusType::DayPart);
                let reply = needy::dialogue::pinojien_reply(&body);
                push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, reply.text);
                if runner.current.as_ref().is_some_and(|a| a.event == "Event_Pinojien") { event_hold_until = now_ms; }
                want_se.push("SE_jine_send_stamp".into());
                kthread = None;
            }
        }
        if completed_after_out || taskbar_locked {
            webcam_angry = None;
        }
        if webcam_angry.is_some_and(|at| real_now >= at) {
            webcam_angry = None;
            if !g.windows.is_app_open("Webcam") { g.windows.new_window("Webcam", false); }
            g.windows.touched("Webcam");
            ame_clip = "stream_ame_henoji".into();
            ame_t0 = now_s;
            webcam_angry_reset = Some(real_now + 1.8);
        }
        if webcam_angry_reset.is_some_and(|at| real_now >= at) {
            webcam_angry_reset = None;
            if ame_clip == "stream_ame_henoji" {
                ame_clip.clone_from(&ame_base);
                ame_t0 = now_s;
            }
        }

        train_t0.retain(|app, _| g.windows.is_app_open(app));
        for w in g.windows.list() {
            if needy::goout::is_train_window(&w.app) {
                train_t0.entry(w.app.clone()).or_insert(real_now);
            }
        }



        if !g.windows.is_app_open("Uratter") {
            uraura_view = None;
        }
        let uraura_frame = if g.windows.is_app_open("Uratter") {
            let v = uraura_view.get_or_insert_with(|| {
                uraura_error = false;
                uraura_osimai = false;
                needy::uraura::View::open(real_now)
            });
            let f = v.frame(real_now);
            if f.blocked > 0.5 && !uraura_error {

                uraura_error = true;
                want_se.push("SE_Error".into());
            }
            if v.osimai_due(real_now) && !uraura_osimai {

                uraura_osimai = true;
                if !g.achievements.iter().any(|a| a == "Ending_Happy") { g.achievements.push("Ending_Happy".into()); }
                if !g.windows.is_app_open("EndingDialog") {
                    g.windows.new_window("EndingDialog", true);
                    g.windows.uncloseable("EndingDialog");
                }
                status_line = "Uratter: osimai".into();
            }
            Some(f)
        } else {
            None
        };


        if pill_preroll_until.is_some_and(|at| real_now >= at) {
            pill_preroll_until = None;
            if live_s.is_some() && broadcast_after_bank {
                g.windows.clean_on_command(false, false);
                g.windows.close_app("Webcam");
                g.windows.minify_app("Jine");
                g.windows.minify_app("Poketter");
                g.windows.new_window("Bank", false);
                bank_ad = true;
                bank_t0 = None;
                bank_bgm = false;
            }
        }
        let mut bank_frame: Option<String> = None;
        if g.windows.is_app_open("Bank") {
            let t0 = *bank_t0.get_or_insert(real_now);
            if bank_ad && !bank_bgm && real_now - t0 >= 0.35 {
                want_bgm = Some(("BANK_bank".into(), false));
                bank_bgm = true;
            }
            let angel6 = g.flags.alpha.as_deref() == Some("Angel") && g.flags.alpha_level == 6;
            let clip = bank_clip(needy::settings::current_lang(), angel6 || g.flags.now_ending_name.as_deref() == Some("DarkAngel"));
            bank_frame = clips.get(&clip).map(|c| c.frame_at((real_now - t0) as f32).to_string());
            let dur = bank_ad_duration(bank_short) + if bank_ad { 0.35 } else { 0.0 };
            if real_now - t0 >= dur {
                if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE bank close f={frame} t={real_now:.2} t0={t0:.2} dur={dur}"); }
                g.windows.close_app("Bank");
                if bank_short { missing_wig = Some((1, real_now)); }
                if bank_bgm || bank_close_stops(audio.channels.bgm.as_deref()) {


                    want_stop = true;
                    want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
                    bank_bgm = false;
                }
                bank_ad = false;
                bank_short = false;
            }
        } else {
            if bank_bgm || bank_close_stops(audio.channels.bgm.as_deref()) {
                want_stop = true;
                want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
                bank_bgm = false;
            }
            bank_t0 = None;
            bank_ad = false;
            bank_short = false;
        }


        if let Some((line, at)) = missing_wig {
            if real_now >= at {
                if line > 5 || live_s.is_none() {
                    missing_wig = None;
                } else {
                    let id = format!("Event_Missingwig_JINE{line:03}");
                    let token = jine_token(&line_t, &id, "");
                    let hold = f64::from(jine_hold_ms(&jine_hold_text(&token), needy::settings::current_lang())) / 1000.0;
                    let part = g.status.get(StatusType::DayPart);
                    g.windows.new_window("Jine", false);
                    push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, token);
                    want_se.push("SE_jine_send_stamp".into());
                    missing_wig = Some((line + 1, real_now + hold.max(0.35)));
                }
            }
        }
        if broadcast_after_bank && pill_preroll_until.is_none() && missing_wig.is_none() && !g.windows.is_app_open("Bank") {
            broadcast_after_bank = false;
            live_next_at = now_s;


            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.windows.minify_app("Jine");
            g.windows.minify_app("Poketter");
            g.windows.close_app("NetaChoose");
            g.stream_started();
            want_se.push("SE_piporo".into());



            if let Some(b) = live::start_cast_bgm_after_bank(live_s.as_ref().is_some_and(|s| s.bgm_started), g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)) {
                want_bgm = Some((b.to_string(), true));
            }
            g.windows.new_window("Broadcast", false);

            g.windows.uncloseable("Broadcast");
            g.windows.unmovable("Broadcast");



            if g.flags.alpha.as_deref() == Some("Darkness") {
                if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE startCast calm from={shader_w:.2} active={shader_active:?} f={frame}"); }
                shader_fade_out = true;
                shader_tween = Some(needy::postfx::Tween::new(shader_w, 0.0, 16.0, needy::postfx::Ease::Linear, get_time()));
            }
        }
        if tutorial_after_bank && !g.windows.is_app_open("Bank") {
            tutorial_after_bank = false;
            g.windows.close_app("Login");
            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.windows.minify_app("Jine");
            g.windows.minify_app("Poketter");
            if let Some(mut sess) = live::Session::new_lang("Haishin_Day0", &live_all, &ten_t, "", 0, needy::settings::current_lang()) {
                sess.set_speed(settings.haishin_speed);
                sess.init_watcher(g.status.get(StatusType::Follower));
                sess.update_detail(&mut roll);
                live_title = sess.title.clone();
                live_jimaku.clear();
                live_jimaku_shown = 0;
                live_typing = None;
                live_comments.clear();
                live_scroll = 0.0;
                live_end = None;
                live_end_card = false;
                live_next_at = now_s;
                live_s = Some(sess);
                tutorial_stream = true;

                g.stream_started();
                want_se.push("SE_piporo".into());


                want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
                g.windows.new_window("Broadcast", false);
                g.windows.uncloseable("Broadcast");
                g.windows.unmovable("Broadcast");
            }
        }

        let mut wrist_view: Option<scene::WristView> = None;
        if g.windows.is_app_open("Darkness") {
            let t0 = *wrist_t0.get_or_insert(real_now);
            let phase = ((real_now - t0) % 6.0) as f32;
            wrist_bar_y = -100.0 + wrist_bar_offset(phase);
            if wrist_label.is_none() { wrist_label = Some(scene::sys_text("WristGO").unwrap_or_else(|| "GO!".into())); }
            wrist_view = Some(scene::WristView { bar_y: wrist_bar_y, scars: wrist_scars.clone(), label: wrist_label.clone().unwrap_or_default() });
        } else {
            wrist_t0 = None;
            wrist_bar_y = -100.0;
            wrist_scars.clear();
            wrist_remaining = 3;
            wrist_finish_at = None;
            wrist_label = None;
        }

        if g.windows.is_app_open("ManualHaishin") && !g.windows.is_app_open("Login") { input::manual_keys(&mut mh, anim_tick); }
        if g.windows.is_app_open("Login") {
            input::read_text(&mut login_text);
            if is_key_pressed(KeyCode::Backspace) { login_text.pop(); }
        } else if !login_text.is_empty() {
            login_text.clear();
        }



        let graph_open = g.windows.get("TaskManager").is_some_and(|w| w.state != State::Closed);
        if graph_open {
            graph_tick += elapsed_s;
        } else {
            graph_tick = 0.0;
            graph_hist.clear();
        }
        let graph_sample = graph_open && graph_tick >= scene::GRAPH_INTERVAL;
        if graph_sample { graph_tick %= scene::GRAPH_INTERVAL; }
        scene::update_graphs(
            &mut graph_hist,
            |t| StatusType::from_index(t).map_or((0, 0), |ty| (g.status.get(ty), g.status.get_max(ty))),
            |t| StatusType::from_index(t).and_then(|ty| needy::scene::sys_text(&format!("{ty:?}"))).unwrap_or_default(),
            elapsed_s,
            graph_sample,
        );


        if let Some(r) = live_scroll_rect {
            live_scroll += scroll_delta("Broadcast", r);
        }
        live_scroll = live_scroll.clamp(0.0, scene::stream_scroll_limit(&live_comments));
        let (hmx, hmy) = mouse_position();
        let hover_point = hover_at.unwrap_or(view.to_canvas(hmx, hmy));




        let topmost_hover = {
            let rects: Vec<(f32, f32, f32, f32)> = wl
                .iter()
                .map(|(app, x, y, w, h, _, _)| {
                    let r = window_screen_rect(&titles, app, *x, *y, *w, *h);
                    (r.x, r.y, r.w, r.h)
                })
                .collect();
            needy::windows::topmost_containing(&rects, hover_point.0, hover_point.1)
        };

        let mut hover_tip: Option<scene::HoverTip> = None;

        let mut hover_status: Option<scene::StatusTooltipView> = None;
        let mut hover_status_right = false;


        let disabled_acts = g.blocked_actions();
        let hidden_acts = g.hidden_actions();

        let goout_view = scene::GoOutView { ginga: needy::goout::ginga_visible(g.status.is_today_gangimari, g.neta.used_alpha.contains(&("Kaidan", 5))) };
        let hinted_acts: Vec<String> = needy::neta::next_hints(&g.neta, g.status.get(StatusType::Follower)).into_iter().map(|h| h.0).collect();
        for (wi, (app, x, y, w, h, tag, win_kind)) in wl.iter().enumerate() {


            let rect = window_screen_rect(&titles, app, *x, *y, *w, *h);
            let title = titles.get(app).map_or_else(|| app.to_string(), |a| a.title());
            let poke_clip = if matches!(app.as_str(), "Poketter" | "Result" | "App_Ending_Grand" | "App_Ending_Netshut") {
                let empty = scene::PokeView::default();
                let (items, _) = scene::window_layout_dyn(&prefabs, app, &title, rect, &|_| None, &scene::Dyn { poke: Some(&empty), win_kind: Some(*win_kind), ..Default::default() });
                items.iter().find(|i| i.path == "poke").map(|i| i.rect)
            } else { None };


            let tooltips_off = app == "TaskManager" && g.flags.now_ending_name.as_deref() == Some("Ideon");
            if topmost_hover == Some(wi) && !tooltips_off && hover_point.0 >= rect.x && hover_point.0 <= rect.x + rect.w && hover_point.1 >= rect.y && hover_point.1 <= rect.y + rect.h {
                let hovers_here = scene::window_hovers(&prefabs, app, rect, &hinted_acts);
                if std::env::var("NEEDY_TIP_DEBUG").is_ok() {
                    for t in &hovers_here {
                        eprintln!("TIP target {app} {:?} rect={:?}", t.body.chars().take(16).collect::<String>(), t.rect);
                    }
                }
                hover_tip = scene::hover_tip_at(hovers_here, hover_point);



                if let Some(tekiryou) = pill_tekiryou(app) {
                    if scene::pill_sheet_rect(&prefabs, app, rect).is_some_and(|r| {
                        hover_point.0 >= r.x && hover_point.0 <= r.x + r.w && hover_point.1 >= r.y && hover_point.1 <= r.y + r.h
                    }) {
                        let dose = *pill_dose.get(app).unwrap_or(&0);
                        hover_tip = scene::pill_sheet_tip(&prefabs, app, rect, dose, tekiryou);
                    }
                }


                if let Some(a) = scene::action_at_dyn(&prefabs, app, rect, hover_point, Some(&goout_view)) {
                    if let Some(v) = action_tooltip(&g, &a) {
                        if hinted_acts.iter().any(|h| h == &a) {
                            if let Some(t) = scene::sys_text("System_NewNeta") {
                                hover_tip = Some(scene::HoverTip {
                                    rect: scene::Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 },
                                    speaker: scene::sys_text("Tooltip_Ame").unwrap_or_default(),
                                    body: t,
                                    icon: Some(scene::TIP_ICON_AME),
                                    tutorial: false,
                                });
                            }
                        }
                        hover_status = Some(v);
                        hover_status_right = hover_point.0 > CANVAS_W / 2.0;
                    }
                }



                if let Some((_, hs)) = prev_win_hits.iter().find(|(r, _)| (r.x - rect.x).abs() < 0.5 && (r.y - rect.y).abs() < 0.5 && (r.w - rect.w).abs() < 0.5 && (r.h - rect.h).abs() < 0.5) {
                    if let Some(h) = hs.iter().rev().find(|h| h.action.starts_with("chipstatus:") && hover_point.0 >= h.rect.x && hover_point.0 <= h.rect.x + h.rect.w && hover_point.1 >= h.rect.y && hover_point.1 <= h.rect.y + h.rect.h) {
                        let mut it = h.action.split(':').skip(1);
                        let alpha = it.next().unwrap_or_default();
                        let level = it.next().and_then(|l| l.parse().ok()).unwrap_or(0);
                        if let Some(tip) = chip_tooltip(&g, alpha, level) {
                            hover_status = Some(tip);
                            hover_status_right = hover_point.0 > CANVAS_W / 2.0;
                        }
                    }
                }
            }
            let stat = |t: i32| StatusType::from_index(t).map(|ty| (g.status.get(ty), g.status.get_max(ty), sys_text.find(&format!("{ty:?}")).map_or(String::new(), |r| r.str("BodyJp").to_string())));
            let sv = (app == "Broadcast" || dark_cast && app == "LiveDark").then(|| {
                let watcher = live_s.as_ref().map_or((g.status.get(StatusType::Follower) / 5).max(192), |s| s.watcher);

                let (jimaku, jimaku_plate) = if live_s.is_some() && !live_jimaku.is_empty() {
                    let measure = |s: &str, size: f32| FONT.with(|f| measure_advance(s, f.borrow().as_ref(), size * k) / k);
                    let (_, plate) = scene::jimaku_layout(&live_jimaku, &measure);
                    let visible: String = live_jimaku.chars().take(live_jimaku_shown).collect();
                    let shown = if visible.is_empty() {
                        String::new()
                    } else {
                        scene::wrap_measure(&scene::jimaku_display(&visible), scene::JIMAKU_TEXT_W, 24.0, &measure).join("\n")
                    };
                    (shown, Some(plate))
                } else {
                    (String::new(), None)
                };
                scene::StreamView {
                    title: live_title.clone(),
                    anti: live_s.as_ref().and_then(|s| s.anti.clone()),
                    speed_tint: live_speed_flash.map_or(0.0, |start: f32| {
                        let age = now_s - start;
                        if (0.0..4.0).contains(&age) { age.fract() } else { 0.0 }
                    }),
                    detail: scene::live_detail_for(watcher, g.status.get(StatusType::DayIndex), g.flags.now_ending_name.as_deref() == Some("Meta")),
                    jimaku,
                    jimaku_plate,
                    comments: live_comments.clone(),
                    deletion_tints: live_deletions.iter().map(|(id, at)| (*id, live::comment_delete_tint(now_s - at))).collect(),

                    read_comments: live_s.as_ref().map_or_else(Vec::new, |s| s.read_list.iter().map(|c| scene::StreamComment {
                        id: c.id,
                        text: c.text.clone(),
                        clickable: false,
                        pickable: false,
                        bg: None,
                        height: live::slot_height(&c.text, false),
                        deleted: false,
                    }).collect()),
                    hover: live_hover,
                    scroll: live_scroll,

                    ame_frame: if live_end_card { None } else { clips.get(&ten_clip).map(|c| c.frame_at(now_s - ten_t0).to_string()) },
                    bg: {
                        let al = g.flags.alpha.clone().unwrap_or_default();
                        Some(live::stream_background(g.status.get(StatusType::Follower), g.status.get(StatusType::DayIndex), &al, g.flags.alpha_level, g.flags.now_ending_name.as_deref(), g.flags.is_horror))
                    },
                    no_chair: {
                        let al = g.flags.alpha.clone().unwrap_or_default();
                        live::stream_no_chair(g.status.get(StatusType::DayIndex), &al, g.flags.alpha_level)
                    },
                    speed: live_s.as_ref().map_or(settings.haishin_speed, |s| s.speed),
                    paused: live_paused,
                    start_read: live_s.as_ref().is_some_and(|s| s.is_start_read),
                    uncontrollable: live_s.as_ref().is_some_and(|s| s.uncontrollable || s.is_oiwai),
                    progress: if g.flags.now_ending_name.as_deref() == Some("Meta") { 0.0 } else { live_s.as_ref().map_or(0.0, |s| s.progress()) },
                    end_card: live_end_card,
                }
            });
            let egosa_ms = (app == "EgosaResult").then(|| {
                let start = egosa_start.get_or_insert_with(|| {
                    want_se.push("SE_yokan".into());
                    now_ms
                });
                now_ms.saturating_sub(*start)
            });
            if egosa_ms.is_some_and(|ms| ms >= 600) && !egosa_ready {
                let last = g.day_action_history.iter().rev().find(|s| s.contains('_')).map(String::as_str);
                let ectx = needy::egosa::EgosaCtx { followers: g.status.get(StatusType::Follower), day: g.status.get(StatusType::DayIndex), day_part: g.status.get(StatusType::DayPart), horror: g.flags.is_horror, last_haishin_cmd: last, hint_pr5: std::mem::take(&mut egosa_pr5) };
                egosa_page = needy::egosa::page(&egosa_t, needy::settings::current_lang(), &ectx, &mut roll);
                egosa_ready = true;
                want_se.push("SE_tweet_kusorep".into());
            }
            let el: Option<&[String]> = (app == "EgosaResult").then_some(egosa_page.as_slice());
            let mut result_shot = None;
            let pv = (app == "Result" || app == "Poketter").then(|| {
                let acct = |omote: bool| scene::sys_text(if omote { "Account_Omote" } else { "Account_Ura_Name" }).unwrap_or_default();


                let entries: Vec<(String, bool)> = if app == "Result" {
                    result_view.clone()
                } else {
                    timeline.tweets.iter().map(|t| (t.id.clone(), t.omote)).collect()
                };
                let posts = if app == "Result" { &result_posts.tweets } else { &timeline.tweets };
                let find_post = |id: &str, omote: bool| posts.iter().find(|t| t.id == id && t.omote == omote);
                let mk = |t: &needy::poketter::TweetView| scene::PokeTweet {
                    day: t.day, text: t.text.clone(), user: acct(t.omote), icon: t.icon.clone(),
                    image: t.image.clone(), cmd: t.cmd.clone(), omote: t.omote, rt: t.rt, fav: t.fav,
                    replies: t.replies.clone(), ..Default::default()
                };

                let now = get_time();

                let just_opened = !poke_state.contains_key(app);

                let mut accel = pointer_press.is_some();
                let st = poke_feeds.entry(app.clone()).or_default();
                if accel {
                    let skipped = st.queue.skip_reading(now);
                    if skipped > 0.0 {
                        if let Some(key) = &st.active { *st.reading_skips.entry(key.clone()).or_default() += skipped; }
                        accel = false;
                    }
                }
                if !st.initialized {
                    st.initialized = true;



                    if app == "Poketter" {
                        for (id, omote) in &entries {
                            if !poke_fresh.contains(&(id.clone(), *omote)) {
                                st.static_ids.insert((id.clone(), *omote));
                            }
                        }
                    }
                }


                for (id, omote) in entries.iter().rev() {
                    let key = (id.clone(), *omote);
                    if st.static_ids.contains(&key) || st.births.contains_key(&key) || st.queue.contains(&key) { continue; }
                    st.queue.push(key, now);
                }
                if just_opened { st.queue.resume(now); }
                if let Some((id, omote)) = st.queue.front().cloned() {
                    let len = find_post(&id, omote).map_or(0, |t| scene::poke_text_len(&t.text));
                    let show = scene::poke_cell_show_duration(len);
                    if st.queue.tick(now, accel, show).is_some() {
                        st.births.insert((id.clone(), omote), now);
                        st.active = Some((id.clone(), omote));
                        poke_fresh.remove(&(id.clone(), omote));
                        if app == "Result" { result_shot = Some((id.clone(), omote)); }

                        want_se.push("SE_tweet_load".into());
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            let n = find_post(&id, omote).map_or(0, |t| t.replies.len());
                            let first_reply = if n > 0 { now + f64::from(show) + f64::from(needy::scene::POKE_REPLY_DELAY_S) } else { f64::NAN };
                            eprintln!("POKE {app} spawn {id} omote={omote} f={frame} t={now:.2} show={show:.2} replies={n} first_reply={first_reply:.2} queue {}", st.queue.len());
                        }
                    }
                }
                let mut tweets: Vec<scene::PokeTweet> = vec![];
                let mut anims: Vec<scene::CellAnim> = vec![];
                for (index, (id, omote)) in entries.iter().enumerate() {
                    let key = (id.clone(), *omote);
                    let age = if let Some(b) = st.births.get(&key) {
                        Some((now - b) as f32 + st.reading_skips.get(&key).copied().unwrap_or(0.0))
                    } else if st.static_ids.contains(&key) {
                        None
                    } else {
                        continue;
                    };
                    let post = if app == "Result" { find_post(id, *omote) } else { posts.get(index) };
                    let Some(t) = post.map(mk) else { continue };
                    anims.push(match age {
                        Some(a) => scene::CellAnim::at(a, scene::poke_text_len(&t.text), t.replies.len()),
                        None => scene::CellAnim::default(),
                    });
                    tweets.push(t);
                }

                if app == "Result" && tweets.is_empty() && result_view.is_empty() {
                    tweets = timeline.tweets.iter().map(mk).collect();
                    anims.clear();
                }

                let loading = if st.queue.loading() {
                    clips.get("icon_ loading_poketter2D").map(|c| c.frame_at(now as f32).to_string())
                } else {
                    None
                };
                let e = poke_state.entry(app.clone()).or_insert((0.0, 0usize));
                let view = poke_clip.unwrap_or(rect);
                let mut max = (scene::poke_content_height_measured(&tweets, e.1, view.w, Some(measure_scene_text)) + if loading.is_some() { 58.0 } else { 0.0 } - view.h).max(0.0);
                e.0 = (e.0 - scroll_delta(app, rect)).clamp(0.0, max);

                let old_page = e.1;
                if e.0 >= max - 0.5 && scene::poke_visible(&tweets, e.1) < tweets.len() {
                    e.1 += 1;
                } else if e.0 <= 0.5 && e.1 > 0 {
                    e.1 -= 1;
                }
                if old_page != e.1 {
                    max = (scene::poke_content_height_measured(&tweets, e.1, view.w, Some(measure_scene_text)) + if loading.is_some() { 58.0 } else { 0.0 } - view.h).max(0.0);
                    e.0 = e.0.clamp(0.0, max);
                }
                scene::PokeView { tweets, day: g.status.get(StatusType::DayIndex), scroll: e.0, extra: e.1, clip_bottom: 0.0, anims, loading }
            });
            if let Some((tid, omote)) = result_shot {
                if let Some(i) = g.tweet_queue.iter().position(|q| q.0 == tid && q.1 == omote) {
                    g.tweet_queue.remove(i);
                    if !g.tweet_history.contains(&tid) { g.tweet_history.push(tid.clone()); }
                    g.notifications.on_tweet_queue_removed();
                    if let Some(post) = result_posts.tweets.iter().find(|t| t.id == tid && t.omote == omote) {
                        timeline.publish(post.clone());
                    }
                }
            }
            if app == "Jine" {

                let area_w = (rect.w - 8.0).max(0.0);
                let area_h = (rect.h - 248.0).max(0.0);
                let content_h = scene::jine_content_height(&jine_msgs, area_w);
                let limit = (content_h - area_h).max(0.0);
                if jine_msgs.len() != jine_len {


                    let from_player = jine_msgs.last().is_some_and(|(ame, _)| !*ame);
                    if g.flags.ending_completed || from_player || jine_msgs.len() <= 20 || jine_scroll <= limit * 0.15 {
                        jine_scroll = 0.0;
                    } else {

                        jine_scroll += (content_h - jine_content_h).max(0.0);
                    }
                    jine_len = jine_msgs.len();
                    jine_last_ms = now_ms;
                    jine_last_from_player = from_player;
                }
                jine_content_h = content_h;
                jine_scroll += scroll_delta(app, rect);
                jine_scroll = jine_scroll.clamp(0.0, limit);
            }
            let jv = (app == "Jine").then(|| scene::JineView { stamps_hidden: pinojien_reply.is_some() || (runner.current.as_ref().is_some_and(|a| a.event == "Event_Yutabon" && a.finished()) && now_ms < event_hold_until), msgs: jine_msgs.clone(), births: jine_births.clone(), now: get_time(), options: jine_opts.clone(), input: jine_input.clone(), scroll: jine_scroll, read_last: !jine_last_from_player || now_ms.saturating_sub(jine_last_ms) >= 800 });
            let nv = (app == "NetaChoose").then(|| neta::view(&g.neta, neta_page, neta_chosen));
            if app == "Dinder" && deck.is_none() { deck = needy::dinder::Deck::new(needy::dinder::card_files(), &mut roll); }
            let kc = needy::keijiban::Ctx { followers: g.status.get(StatusType::Follower), day: g.status.get(StatusType::DayIndex), day_part: g.status.get(StatusType::DayPart), horror: g.flags.is_horror, ending: g.flags.now_ending_name.as_deref(), jien: &g.kitune_jien };
            if app == "Keijiban" && kthread.is_none() {
                kthread = needy::keijiban::update_contents(&kc, -1, &sys_text, &kitune_t, needy::settings::current_lang());
            }

            let mini_num = (app == "KeijibanMini").then(|| tag.as_deref().and_then(|t| t.parse::<i32>().ok()).unwrap_or(-1));
            if let Some(n) = mini_num {
                if n >= 0 && !kmini.contains_key(&n) {
                    if let Some(t) = needy::keijiban::update_contents(&kc, n, &sys_text, &kitune_t, needy::settings::current_lang()) {
                        kmini.insert(n, t);
                    }
                }
            }
            let kv = if app == "Keijiban" {
                kthread.as_ref().map(|t| scene::KeijibanView { title: t.title.clone(), replies: t.replies.iter().map(|r| (r.no, r.handle.clone(), r.text.clone())).collect(), read_only: t.read_only })
            } else {
                mini_num.and_then(|n| kmini.get(&n)).map(|t| scene::KeijibanView { title: t.title.clone(), replies: t.replies.iter().map(|r| (r.no, r.handle.clone(), r.text.clone())).collect(), read_only: t.read_only })
            };
            let drug = match app.as_str() { "PillDypass" => Some("dypass"), "PillPuron" | "PillPuron_Horror" => Some("puron"), "PillHipron" => Some("hyporon"), "PillHappa" => Some("happa"), "PillPsyche" => Some("psyche"), _ => None };
            let pillv = drug.map(|d| {
                let f = ["namae", "tekiryo", "kounou", "hukusayou", "memo"];
                let g = |kind: &str, c: &str| needy::yakujo::entry(&yakujo_t, kind, c, needy::settings::current_lang()).unwrap_or_default();
                scene::PillView { headers: f.map(|c| g("midasi", c)), values: f.map(|c| g(d, c)) }
            });

            let pill_sheet = pill_tekiryou(app).map(|tekiryou| scene::PillSheetView {
                app: app.as_str(),
                dose: *pill_dose.get(app).unwrap_or(&0),
                tekiryou,
                shake: pill_shake.get(app).map(|t0| pill_shake_offset((get_time() - t0) as f32)).unwrap_or(0.0),
            });
            let wc_frame = (app == "Webcam").then(|| {
                let clip = if completed_after_out { "stream_ame_out_a" } else { &ame_clip };
                clips.get(clip).map(|c| c.frame_at(now_s - ame_t0).to_string())
            }).flatten();
            if app == "ControlPanel" && cp.is_none() { cp = Some(Cp::from(&settings)); }
            let pnl = (app == "ControlPanel").then(|| cp.as_ref().map(|c| scene::PanelView { bgm: c.bgm, se: c.se, lang: c.lang, res: c.res })).flatten();
            if app == "MyPicture" { pic_scroll = (pic_scroll - scroll_delta(app, rect)).max(0.0); }
            let pcv = (app == "MyPicture").then(|| pic_view(&settings, pic_open, pic_scroll));
            let mhv = (app == "ManualHaishin").then(|| mh.view(anim_tick, &clips));
            let ldv = (app == "LoadData").then(|| scene::LoadView { slots: [1u32, 2, 3].map(|n| { let d: Vec<u32> = (1..=30).rev().filter(|d| boot_slots.exists(n, *d)).collect(); let has1 = d.contains(&1); (d, has1) }) });
            let lgv = (app == "Login").then(|| scene::LoginView { text: login_text.clone(), caret: anim_tick / 30 % 2 == 0 });
            let dv = (app == "Dinder").then(|| deck.as_ref().map(|d| scene::DinderView { front: d.front().to_string(), chosen: d.chosen })).flatten();

            let page_scroll = if scene::TEXT_PAGES.contains(&app.as_str()) {
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                e.0 -= scroll_delta(app, rect);
                e.0 = e.0.clamp(0.0, e.1);
                e.0
            } else if app == "App_Ending_Grand" || app == "App_Ending_Netshut" {
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                let view = poke_clip.unwrap_or(rect);
                let max = (scene::ending_content_height_measured(&app, view.w, Some(measure_scene_text)) - view.h).max(0.0);
                e.0 -= scroll_delta(app, rect);
                e.0 = e.0.clamp(0.0, max);
                e.0
            } else if app == "EgosaResult" {
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                let max = e.1;
                e.0 -= scroll_delta(app, rect);
                e.0 = e.0.clamp(0.0, max);
                e.0
            } else if app == "Keijiban" {

                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                e.0 = (e.0 - scroll_delta(app, rect)).clamp(0.0, e.1);
                e.0.max(0.0)
            } else { 0.0 };

            let end_id = g.flags.now_ending_name.as_ref().map(|n| if n.starts_with("Ending_") { n.clone() } else { format!("Ending_{n}") });
            let thread_progress = if app == "Keijiban" { thread_start.map(|start| now_ms.saturating_sub(start) as f32 / 4000.0) } else { None };

            let train_pose = train_t0.get(app).and_then(|t0| needy::goout::odekake_pose(app, (real_now - t0) as f32));
            let (mut items, mut hits_w) = scene::window_layout_dyn(&prefabs, app, &title, rect, &stat, &scene::Dyn { egosa_ms, thread_progress, scroll: page_scroll, neta: nv.as_ref(), graph: Some(&graph_hist), stream: sv.as_ref(), jine: jv.as_ref(), poke: pv.as_ref(), poke_measure: Some(measure_scene_text), lines: el, dinder: dv.as_ref(), keijiban: kv.as_ref(), pill: pillv.as_ref(), webcam: wc_frame.as_deref(), panel: pnl.as_ref(), pics: pcv.as_ref(), manual: mhv.as_ref(), load: ldv.as_ref(), login: lgv.as_ref(), hinted: Some(hinted_acts.as_slice()), disabled: Some(disabled_acts.as_slice()), hidden: Some(hidden_acts.as_slice()), goout: Some(&goout_view), train: train_pose.as_ref(), bank_frame: bank_frame.as_deref(), wrist: wrist_view.as_ref(), pill_sheet: pill_sheet.as_ref(), ending: end_id.as_deref(), uraura: uraura_frame.as_ref(), win_kind: Some(*win_kind) });
            localize_dialog(app, &mut items);
            lastend_buttons(app, &mut items, &mut hits_w);
            if app == "Keijiban" {
                if let Some(limit) = items.iter().find(|i| i.path == "thread/limit") {
                    let e = text_scroll.entry(app.clone()).or_default();
                    e.1 = limit.rect.h;
                    if thread_progress.is_some_and(|p| p >= 1.0) { e.0 = e.1; thread_start = None; }
                }
            } else if app == "EgosaResult" {
                if let Some(area) = items.iter().find(|i| i.path == "list") {
                    text_scroll.entry(app.clone()).or_default().1 = (scene::egosa_content_height(&egosa_page) - area.rect.h).max(0.0);
                }
            }
            if app == "Webcam" && ame_clip == "stream_ame_h_heart" {
                if let Some(start) = heart_beat_at {
                    let dy = needy::webcam::heart_background_y(now_ms.saturating_sub(start));
                    if let Some(bg) = items.iter_mut().find(|it| it.path.ends_with("/App_Webcam/BG")) {
                        bg.rect.y += dy;
                    }
                }
            }
            if ADAPTIVE { adapt_header(rect, &mut items, &mut hits_w); }
            if scene::TEXT_PAGES.contains(&app.as_str()) {
                if let Some(e) = text_scroll.get_mut(app.as_str()) {
                    e.1 = scene::text_page_max_scroll(&items, page_scroll, &|t, w, sz| needy::ui::wrap_px(t, w, sz).len().max(1) as f32 * sz * 1.25);
                }
            }


            let label = if app == "CrashMail" {
                Some(scene::sys_text("Event_Ayashii_System001").unwrap_or_else(|| "Button".into()))
            } else if app == "CrashNakami" {
                Some(scene::sys_text("Event_Ayashii_System004").unwrap_or_else(|| "Button".into()))
            } else { None };
            if let Some(l) = label {
                if let Some(h) = scene::app_button(&mut items, &l, &format!("crash:{app}")) { hits_w.push(h); }
            }
            for h in hits_w.iter_mut() { if h.action.starts_with("win:") { h.action = format!("{}:{app}", h.action); } }
            if app == "Webcam" && std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                for h in hits_w.iter().filter(|h| h.action == "ame:nade") { eprintln!("NADE zone {:?} window {:?} clip={ame_clip}", h.rect, rect); }
                for it in items.iter().filter(|i| i.path.ends_with("/ame")) { eprintln!("NADE ame image {:?}", it.rect); }
                if let Some(h) = hits_w.iter().find(|h| h.action == "ame:nade") {
                    let (hx, hy) = (h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0);
                    for o in hits_w.iter().filter(|o| hx >= o.rect.x && hx <= o.rect.x + o.rect.w && hy >= o.rect.y && hy <= o.rect.y + o.rect.h) {
                        eprintln!("NADE over head: {} {:?}", o.action, o.rect);
                    }
                }
            }
            pointer_input.window(app, rect, &hits_w, (*win_kind == needy::windows::WinKind::Normal).then(|| titles.get(app).is_some_and(|a| a.is2d)));
            win_rects.push((app.clone(), rect, *win_kind));
            win_hits.push((rect, hits_w));
            if app == "Broadcast" || dark_cast && app == "LiveDark" || std::env::var("NEEDY_DUMP_ALL").is_ok() {

                live_comment_rects = win_hits.last().map(|(_, hs)| hs.iter().filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok()).map(|id| (id, h.rect))).collect()).unwrap_or_default();

                live_scroll_rect = win_hits.last().and_then(|(_, hs)| hs.iter().find(|h| h.action == "live:scroll").map(|h| h.rect));

                if std::env::var("NEEDY_DUMP_ITEMS").is_ok() {
                    eprintln!("FRAME {frame} win {:?} screen {:.0}x{:.0} dpr {:.3} k {:.4}", (rect.x, rect.y, rect.w, rect.h), screen_width(), screen_height(), screen_dpi_scale(), k);
                    for it in &items {
                        if it.path.contains("/CommentParent") || it.path.contains("/Yomu") || it.path.starts_with("stream/") || std::env::var("NEEDY_DUMP_ALL").is_ok() {
                            let rect = (it.rect.x, it.rect.y, it.rect.w, it.rect.h);
                            match &it.kind {
                                Kind::Image { sprite: Some(s), color, .. } => eprintln!("ITEM {rect:?} {} {} {:?}", it.path, s.png, color),
                                Kind::Image { color, .. } => eprintln!("ITEM {rect:?} {} <solid> {:?}", it.path, color),
                                Kind::ImageFit { sprite: Some(s), color } => eprintln!("ITEM {rect:?} {} {} fit {:?}", it.path, s.png, color),
                                Kind::ImageFit { color, .. } => eprintln!("ITEM {rect:?} {} <fit-solid> {:?}", it.path, color),
                                Kind::Text { text, size, .. } => eprintln!("ITEM {rect:?} {} text={text:?} size={size}", it.path),
                            }
                        }
                    }
                    for (id, r) in &live_comment_rects { eprintln!("HIT comment:{id} {:?}", (r.x, r.y, r.w, r.h)); }
                }
            }
            for it in &items {
                if let Some(sp) = it.sprite() { ensure_tex(&mut tex, &sp.png).await; }

                if let Some(k) = label_font_key(&it.path) { ensure_font(k).await; }
            }
            draw_items_in_target(&items, &tex, k);

            if app == "Broadcast" && !live_superchats.is_empty() {
                let tnow = now_s;
                live_superchats.retain(|(t0, ..)| tnow - *t0 < live::SUPERCHAT_MOVE_S);
                if let Some(area) = items.iter().find(|i| i.path.contains("/tenArea/")).map(|i| i.rect) {
                    for (t0, color, ox, oy) in &live_superchats {
                        let t = (tnow - *t0).max(0.0);
                        let (dy, scale, rot) = live::superchat_move(t, area.h);
                        let cx = area.x + area.w * (0.5 + ox);
                        let cy = area.y + area.h * (0.5 + oy) + dy;
                        let (w, h) = ((160.0 * scale).max(1.0), (56.0 * scale).max(1.0));
                        let (sx, sy) = (cx * k, (CANVAS_H - cy) * k);
                        draw_rectangle_ex(sx, sy, w * k, h * k, DrawRectangleParams {
                            offset: vec2(0.5, 0.5),
                            rotation: rot,
                            color: Color::new(color[0], color[1], color[2], 0.95),
                        });
                        draw_rectangle_lines(sx - w * k / 2.0, sy - h * k / 2.0, w * k, h * k, 2.0 * k, WHITE);
                    }
                }
            }

            if app == "Webcam" && std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                if let Some((_, hs)) = win_hits.last() {
                    for h in hs.iter().filter(|h| h.action == "ame:nade") {
                        draw_rectangle_lines(h.rect.x * k, (CANVAS_H - h.rect.y - h.rect.h) * k, h.rect.w * k, h.rect.h * k, 2.0, RED);
                    }
                }
            }
        }

        prev_win_hits = win_hits.clone();
        if hover_tip.is_none() && topmost_hover.is_none() && !start_open {
            hover_tip = desktop_hint_at(&g, &hits, hover_point, &hinted_acts);
        }
        #[cfg(target_os = "android")]
        if SOFT_KB.load(std::sync::atomic::Ordering::Relaxed) {
            let bottom = win_hits.iter().rev().find_map(|(_, hits)| input::field_bottom(view, hits, mh.selected, macroquad::miniquad::window::dpi_scale())).unwrap_or(0);
            if keyboard_bottom != bottom {
                keyboard_bottom = bottom;
                input::position_keyboard(bottom);
            }
        }
        let taskbar_end = if split < list.len() { split + 1 } else { split };
        draw_items(&list[split..taskbar_end], &tex, k);
        let task_buttons_enabled = g.shortcuts_enabled && !taskbar_locked;
        let (task_items, task_hits) = taskbar_buttons(&roots, &list[split..], &g.windows, task_buttons_enabled);
        for it in &task_items {
            if let Some(sp) = it.sprite() { ensure_tex(&mut tex, &sp.png).await; }
        }
        draw_items(&task_items, &tex, k);
        draw_items(&list[taskbar_end..], &tex, k);
        let taskbar_rect = list.get(split).filter(|it| it.path.ends_with("/MainPanel/Taskbar")).map(|it| it.rect);
        let start_menu_rect = list[split..].iter().find(|it| it.path.ends_with("/StartMenuParent/StartMenu")).map(|it| it.rect);

        if meta.is_some() {
            let mc = scene::draw_list(&roots, Some("MetaCanvas"));
            draw_items(&mc, &tex, k);
        }

        if g.flags.now_ending_name.as_deref() != Some("Meta") {
            let png = scene::side_bar_sprite(g.status.get(StatusType::DayPart));
            ensure_tex(&mut tex, png).await;
            if let Some(Some(t)) = tex.get(png) {
                let margin = if ADAPTIVE { view.ox } else { 0.0 };
                let width = (scene::SIDE_BAR_W - shell_extra) * k + margin;
                for x in [-margin, CANVAS_W * k + margin - width] {
                    draw_texture_ex(t, x, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(width, CANVAS_H * k)), ..Default::default() });
                }
            }
        }

        if let Some((id, clip_name, t0)) = effect.clone() {
            let mut rr = roots.clone();
            let t = now_s - t0;
            let clip = clips.get(&clip_name);
            if scene::chance_effect(&mut rr, &id, clip.map(|c| (c, t))) {
                let el = scene::draw_list(&rr, Some(&format!("ChanceEffect_{id}Layout")));
                for it in &el { if let Kind::Image { sprite: Some(sp), .. } = &it.kind { ensure_tex(&mut tex, &sp.png).await; } }
                draw_items(&el, &tex, k);
            }
            if clip_name == "out" && clip.is_some_and(|c| t > c.stop) { effect = None; }
        }


        if love_start.is_some() && g.flags.now_ending_name.as_deref() == Some("Sukisuki") {
            let now = get_time();
            while love_drawn < needy::endings::LOVE_COUNT && now >= love_next {
                let rx = macroquad::rand::gen_range(0.0f32, 1.0);
                let ry = macroquad::rand::gen_range(0.0f32, 1.0);
                love_texts.push(needy::endings::love_position((CANVAS_W, CANVAS_H), (200.0, 40.0), rx, ry));
                love_next += needy::endings::love_delay_ms(love_drawn) as f64 / 1000.0;
                love_drawn += 1;
            }
        }
        if !love_texts.is_empty() && g.flags.now_ending_name.as_deref() == Some("Sukisuki") {
            let t = scene::sys_text("Status_Affection80").unwrap_or_default();
            for (x, y) in &love_texts {
                text(&t, x * k, (CANVAS_H - y) * k, 38.0 * k, Color::new(1.0, 0.4575, 0.9044, 1.0));
            }
        }

        if die_start.is_some() {
            let now = get_time();
            while die_drawn < needy::endings::DIE_COUNT && now >= die_next {
                let rx = macroquad::rand::gen_range(0.0f32, 1.0);
                let ry = macroquad::rand::gen_range(0.0f32, 1.0);

                die_texts.push(needy::endings::die_position((1436.0, CANVAS_H), (200.0, 60.0), rx, ry));
                die_next += needy::endings::DIE_DELAY_MS as f64 / 1000.0;
                die_drawn += 1;
            }

            if now - die_start.unwrap_or(now) > 5.0 {
                die_start = None;
                die_texts.clear();
            }
        }
        if !die_texts.is_empty() {
            let t = scene::sys_text("Die").unwrap_or_default();
            for (x, y) in &die_texts {
                text(&t, x * k, (CANVAS_H - y) * k, 52.0 * k, Color::new(0.85, 0.05, 0.08, 1.0));
            }
        }

        if let Some(cg) = chip_get.as_ref() {
            if let Some(chip) = needy::neta::discovered_chip(&cg.alpha, cg.level) {
                let (card, card_hits) = scene::chip_get_layout(&roots, &chip, cg.cover_alpha(chip_now));
                for it in &card {
                    if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                        ensure_tex(&mut tex, &sp.png).await;
                    }
                }
                draw_items(&card, &tex, k);
                if let Some(h) = card_hits.iter().find(|h| h.action == "chipget:next") {
                    chip_next_rect = Some(SRect { x: h.rect.x, y: h.rect.y, w: h.rect.w, h: h.rect.h });
                }
            }
        }





        if let Some(t) = tips.nade.as_mut() {
            t.tick(get_time());
        }


        let hover_key = hover_tip.as_ref().map(|t| (t.body.clone(), t.rect.x, t.rect.y));
        if hover_key.is_some() && hover_key != last_hover_key {
            if std::env::var("NEEDY_TIP_LOG").is_ok() { eprintln!("TIP hover edge {:?} (was {:?})", hover_key.as_ref().map(|k| k.0.chars().take(12).collect::<String>()), last_hover_key.as_ref().map(|k| k.0.chars().take(12).collect::<String>())); }
            tips.hover_shown();
        }
        last_hover_key = hover_key;


        let active_tip = live_tutorial_tip.as_ref().map(|(tip, _, _)| tip)
            .filter(|_| live_s.is_some() && g.windows.is_app_open("Broadcast"))
            .or_else(|| tips.active(hover_tip.as_ref()));



        let tip_sound_key = active_tip.map(|t| (t.tutorial, t.body.clone()));
        if tip_sound_key != last_tip_sound {
            if let Some((tutorial, _)) = &tip_sound_key {
                want_se.push(if *tutorial { "SE_pop_tutorial" } else { "SE_pop_tooltip" }.into());
            }
            last_tip_sound = tip_sound_key;
        }

        if std::env::var("NEEDY_TIP_LOG").is_ok() {
            let now = if let Some(t) = active_tip {
                format!("{}:{}", if t.tutorial { "PienTorial2D" } else { "Tooltip2D" }, t.body.chars().take(24).collect::<String>())
            } else if hover_status.is_some() {
                "StatusTooltip2D".to_string()
            } else {
                String::new()
            };
            if now != tip_log {
                eprintln!("TIP {} {}", if now.is_empty() { "hide" } else { "show" }, now);
                tip_log = now;
            }
        }
        if let Some(tip) = active_tip.filter(|_| chip_get.as_ref().is_none_or(|c| !c.blocks_clicks())) {

            let cursor = hover_at.unwrap_or_else(|| { let (mx, my) = mouse_position(); view.to_canvas(mx, my) });

            let measure = |s: &str, size: f32| FONT.with(|f| measure_advance(s, f.borrow().as_ref(), size * k) / k);
            let items = scene::tooltip_layout(tip, cursor, scene::Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H }, &measure);
            for it in &items {
                if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                    ensure_tex(&mut tex, &sp.png).await;
                }
            }
            draw_items(&items, &tex, k);
        }


        if let Some(v) = hover_status.as_ref().filter(|_| chip_get.as_ref().is_none_or(|c| !c.blocks_clicks())) {
            let items = scene::status_tooltip_layout(v, scene::Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H }, hover_status_right);
            for it in &items {
                if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                    ensure_tex(&mut tex, &sp.png).await;
                }
            }
            draw_items(&items, &tex, k);
        }

        let mut click = if dark_cast && !g.windows.is_app_open("EndingDialog") { None } else { pointer_press };
        let mut forced_action: Option<String> = None;
        let mut forced_note: Option<usize> = None;
        if !taskbar_locked && !start_open && viewer.is_none() && meta.is_none()
            && daypass.is_none() && yearspass.is_none() && drag.is_none() && resize.is_none()
            && !g.windows.is_app_open("EndingDialog") && !g.windows.is_app_open("TimePassDialog")
            && !g.windows.is_app_open("LoadDialog") && !g.windows.is_app_open("Login") {
            if task_buttons_enabled && !task_hits.is_empty() && is_key_pressed(KeyCode::Tab) {
                g.windows.cycle_task(is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift));
            } else if is_key_pressed(KeyCode::F8) {
                forced_note = Some(0);
            }
        }
        let mut forced_adv = false;
        let mut forced_pick: Option<usize> = None;
        let mut forced_point: Option<(f32, f32)> = None;
        if frame % 6 == 0 {
            if let Some(step) = script.pop() {
                if let Some(a) = step.strip_prefix("open:") {

                    if a == "Pills" {
                        let yami = g.status.get(StatusType::Yami);
                        for (w, need) in [("PillDypass", 0), ("PillPuron", 20), ("PillHipron", 40), ("PillHappa", 60), ("PillPsyche", 80)] {
                            if yami >= need { g.windows.new_window(w, false); }
                        }
                    } else {
                        g.windows.new_window(a, false);
                    }
                }
                if step == "start" { forced_click = Some("@start".into()); }
                if step == "completed" { g.flags.now_ending = true; g.flags.ending_completed = true; g.flags.now_ending_name = Some("Completed".into()); }
                if let Some(a) = step.strip_prefix("sc:") { forced_click = Some(a.to_string()); }
                if let Some(a) = step.strip_prefix("click:") { forced_action = Some(a.to_string()); }

                if let Some(s) = step.strip_prefix("stat:") {
                    if let Some((n, v)) = s.split_once(':') {
                        if let (Some(ty), Ok(v)) = (StatusType::from_name(n.trim()), v.trim().parse()) { g.status.set(ty, v); }
                    }
                }
                if let Some(i) = step.strip_prefix("note") { forced_note = Some(i.parse().unwrap_or(0)); }
                if step == "adv" || step == "w" { forced_adv = true; }
                if let Some(t) = step.strip_prefix("type:") { if g.windows.is_app_open("Login") { login_text.push_str(t); } else if runner.current.as_ref().and_then(|a| a.dialogue.as_ref()).is_some_and(|d| d.awaiting_freeform()) { pinojien_input.push_str(t); } }
                if let Some(i) = step.strip_prefix("pick:").and_then(|i| i.parse().ok()) { forced_pick = Some(i); }
                if let Some(p) = step.strip_prefix("hover:") {
                    if let Some((x, y)) = parse_canvas_point(p) { hover_at = Some((x, y)); }
                }
                if let Some(p) = step.strip_prefix("at:") {
                    if let Some((x, y)) = parse_canvas_point(p) { forced_point = Some((x, y)); }
                }

                if let Some(d) = step.strip_prefix("wheel:").and_then(|v| v.parse::<f32>().ok()) { live_scroll = (live_scroll + d).max(0.0); }

                if let Some(p) = step.strip_prefix("cursor:at:") {
                    if let Some((x, y)) = parse_canvas_point(p) { cursor_at = Some((x, y)); }
                }
            }
        }

        if viewer.is_some() && click.is_some() { viewer = None; click = None; }
        if let Some(target) = forced_click.take() {
            if let Some(h) = hits.iter().find(|h| h.app == target) { click = Some((h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0)); }
        }

        if let Some(p) = forced_point.take() { click = Some(p); }


        let any_click = click.is_some();
        if any_click {
            if let Some(index) = fx_queue.iter().position(|(_, fx)| {
                matches!(fx, needy::actionfx::Fx::SeaReturn { train, bgm: Some(_) } if g.windows.is_app_open(train))
            }) {
                if runner.current.as_ref().is_some_and(|a| a.event == "Event_MV_shuroku") {
                    let skipped = fx_queue[index].0.saturating_sub(now_ms);
                    for (at, fx) in &mut fx_queue[index..] {
                        *at = at.saturating_sub(skipped);
                        if matches!(fx, needy::actionfx::Fx::Window(app) if app == "Webcam") { break; }
                    }
                    event_hold_until = event_hold_until.saturating_sub(skipped);
                } else {
                    fx_queue[index].0 = now_ms;
                }
                click = None;
            } else if now_ms < event_hold_until
                && runner.current.as_ref().is_some_and(|a| a.event == "Event_Sea")
            {
                event_hold_until = now_ms;
                click = None;
            }
        }

        let click_se = any_click;

        if let Some(m) = meta.as_mut() {
            if forced_adv {
                m.skip();
            }
            if let Some(i) = forced_pick {
                if m.waiting_click && m.click(i + 1) {
                    click = None;
                }
            }
            if m.waiting_click {
                if let Some((cx, cy)) = click {
                    let (b1, b2) = meta_button_rects(&roots);
                    let inside = |r: SRect| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h;
                    if b1.is_some_and(inside) {
                        m.click(1);
                        click = None;
                    } else if b2.is_some_and(inside) {
                        m.click(2);
                        click = None;
                    }
                }
            }
        }


        if let Some(cg) = chip_get.as_ref() {
            if cg.blocks_clicks() {
                if let Some((cx, cy)) = click {
                    let on_next = chip_next_rect.is_some_and(|r| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h);
                    if on_next {
                        if let Some(c) = chip_get.as_mut() { c.begin_close(chip_now); }
                    }
                }
                click = None;
            }
        }


        if mv_shown && click.is_some() {
            video = None;
            fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
            want_bgm = Some(("BGM_InternetOverdose8bit".into(), true));
            click = None;
        }
        if daypass.is_some() || yearspass.is_some() { click = None; }


        if poem_show.is_some() {
            if click.is_some() {
                if let Some(p) = poem_show.as_mut() {
                    if poem_finish(p, get_time()) && p.blocking { pb_wait = 0.0; }
                }
            }
            click = None;
        }

        if bank_ad && !bank_short && g.windows.is_app_open("Bank") && click.is_some() {
            if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE bank skip by click {:?} f={frame}", click); }
            g.windows.close_app("Bank");
            want_stop = true;
            want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
            bank_ad = false;
            bank_bgm = false;
            click = None;
        }

        if let Some(pt) = click {
            if start_open {
                let on_start = hits.iter().any(|h| h.app == "@start" && h.rect.contains(pt));
                if !on_start && !start_menu_rect.is_some_and(|r| r.contains(pt)) {
                    start_open = false;
                    list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    hits = scene::shortcuts_ex(&roots, start_open);
                    click = None;
                }
            } else if let Some(&(id, _)) = task_hits.iter().find(|(_, r)| r.contains(pt)) {
                if task_buttons_enabled {
                    let webcam = g.windows.get("Webcam").is_some_and(|w| w.id == id);
                    g.windows.toggle_task_button(id);
                    if webcam && !completed_after_out { webcam_angry = Some(get_time() + 0.3); }
                }
                click = None;
            }
        }
        let shell_overlay = |pt| taskbar_rect.is_some_and(|r| r.contains(pt)) || start_menu_rect.is_some_and(|r| r.contains(pt));
        let edge_at = |hits: &[scene::Hit], cx: f32, cy: f32| -> Option<(String, needy::windows::Edge, bool)> {
            if shell_overlay((cx, cy)) || taskbar_hit_at(hits, (cx, cy)) { return None; }
            for (app, r, kind) in win_rects.iter().rev() {
                let is2d = titles.get(app).is_some_and(|a| a.is2d);
                let sc = if is2d { 0.926 } else { 1.0 };

                if *kind == needy::windows::WinKind::Normal {
                    if let Some(e) = needy::windows::Edge::hit(is2d, r.w / sc, r.h / sc, (cx - r.x) / sc, (cy - r.y) / sc) { return Some((app.clone(), e, is2d)); }
                }
                if cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h { return None; }
            }
            None
        };


        let on_window_button = click.is_some_and(|(cx, cy)| {
            win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
                .is_some_and(|(_, hs)| hs.iter().any(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h))
        });
        if resize.is_none() && !on_window_button {
            if let Some((cx, cy)) = click {
                if let Some((app, e, is2d)) = edge_at(&hits, cx, cy) {
                    if !g.windows.is_app_open("EndingDialog") || app == "EndingDialog" {
                        g.windows.touched(&app);
                        if let Some(w) = g.windows.get(&app) { resize = Some((app, e, (cx, cy), (w.x, w.y, w.w, w.h), is2d)); click = None; }
                    }
                }
            }
        }


        let mut do_rect: Option<(SRect, f32)> = None;
        if std::env::var("NEEDY_DEBUG_HITS").is_ok() {
            for (r, hs) in &win_hits { for h in hs { if h.action.contains("close") { eprintln!("HIT {} {:?} r={:?}", h.action, h.rect, r); } } }
        }
        let mut do_action: Option<String> = forced_action;

        let mut confirm_now = false;

        let mut ui_click = false;

        if let Some((a, l)) = pending_haishin.take() { neta_chosen = Some((a, l)); do_action = Some("haishin_start".into()); }
        if let Some((cx, cy)) = click {

            if !shell_overlay((cx, cy)) && !taskbar_hit_at(&hits, (cx, cy)) {

                if let Some((_, hs)) = win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) {
                    if let Some(h) = hs.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h) { do_action = Some(h.action.clone()); do_rect = Some((h.rect, cx)); ui_click = true; }
                }
            }
            if std::env::var("NEEDY_DEBUG_HITS").is_ok() {
                eprintln!("CLICK {cx:.0},{cy:.0} → {do_action:?}");
                if win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h).is_none() {
                    eprintln!("  windows: {:?}", win_hits.iter().map(|(r, _)| (r.x, r.y, r.w, r.h)).collect::<Vec<_>>());
                }
                if let Some((wr, hs)) = win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) {
                    eprintln!("  window r={wr:?}: {:?}", hs.iter().map(|h| (h.action.as_str(), h.rect.x, h.rect.y, h.rect.w, h.rect.h)).collect::<Vec<_>>());
                    for (i, h) in hs.iter().enumerate() {
                        let inside = cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h;
                        if inside { eprintln!("    #{i} {} {:?}", h.action, h.rect); }
                    }
                }
            }
        }




        raise_clicked_window(&mut g.windows, click.filter(|p| !shell_overlay(*p) && !taskbar_hit_at(&hits, *p)), &win_rects);



        if click_on_window(click.filter(|p| !shell_overlay(*p)), &win_rects) {
            tips.hide_tutorial("click on window");
        }
        if let Some(act) = do_action.clone() {
            if act == "timepass:ok" {

                do_action = None;
                g.windows.close_app("TimePassDialog");
                if let Some(a) = pending_timepass.take() {
                    do_action = Some(a);
                    confirm_now = true;
                    ui_click = true;
                }
            } else if act == "timepass:cancel" {

                do_action = None;
                g.windows.close_app("TimePassDialog");
                pending_timepass = None;
                ui_click = true;
            } else if act == "ame:nade" {

                do_action = None;
                let yami = g.status.get(StatusType::Yami);
                let love = g.status.get(StatusType::Love);
                let before = ame_clip.clone();

                let n = needy::webcam::nade(g.flags.is_horror, &ame_clip, false, yami, love);
                if n.sound {
                    want_se.push("SE_nadenade_1".into());
                }
                if let Some(c) = n.clip {

                    if let Some(clip) = needy::webcam::first_existing(&[c, "stream_ame_smile", "stream_ame_idle_happy_a", "stream_ame_idle"], |name| clips.contains_key(name)) {
                        ame_clip = clip.to_string();
                        ame_t0 = now_s;
                    }
                }
                if std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                    eprintln!("NADE hit clip {before} → {ame_clip} horror={} yami={yami} love={love} sound={} want={:?} shader={shader_active:?} video={}", g.flags.is_horror, n.sound, n.clip, video.is_some());
                }


                if let Some(task) = nade_task.as_mut() {
                    if task.nade() {
                        let id = task.id.clone();
                        nade_task = None;

                        tips.hide("nade done");
                        want_se.push("SE_nadenade_2".into());


                        let _ = g.finish_nade_action();
                        let tid = g.command_tweet(&tweets_t, &id, &mut roll).unwrap_or_default();
                        if !tid.is_empty() { g.add_tweet(&tweets_t, &tid); }
                        if !g.tweet_queue.is_empty() { g.windows.new_window("Result", true); }
                        let act_name = g.cmds.iter().find(|c| c.id == id).map(|c| c.parent_act.clone()).unwrap_or_else(|| id.clone());
                        for e in g.get_hinted_chip(&act_name) { enq(&mut runner, &mut ending_q, &e); }
                        g.windows.closeable("Webcam");
                        status_line = format!("{id}: поглажено 3 раза");
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("NADE done {id} queue {} love={} stress={}", g.tweet_queue.len(), g.status.get(StatusType::Love), g.status.get(StatusType::Stress)); }
                    } else {
                        status_line = format!("поглаживание {}/{}", task.seen, task.need);

                        if task.seen == 1 {
                            if let Some(t) = tips.nade.as_mut() {
                                t.more();
                            }
                        }
                    }
                }
            } else if act == "ending:Needy" {

                do_action = None;
                if g.windows.is_app_open("AsobuNeedy") && playback.is_none() {
                    g.windows.close_app("AsobuNeedy");
                    playback = Some(needy::ending_script::Playback::needy_finale(true));
                    pb_wait = 0.0;
                    for (ms, fx) in needy::actionfx::effects("Needy", &g.status, false, &mut roll).into_iter().chain(needy::actionfx::shader_ops("Action_Needy")) {
                        fx_queue.push((now_ms + u64::from(ms), fx));
                    }
                }
            } else if act == "ideon:start" {

                do_action = None;
                g.windows.close_app("Ideon_taiki");
                enq(&mut runner, &mut ending_q, "HaishinStart_Ideon");
            } else if act == "live:speed" {

                do_action = None;
                if let Some(sess) = live_s.as_mut() {
                    sess.toggle_speed();
                    settings.haishin_speed = sess.speed;
                    let _ = settings.save(&settings_path);
                    want_se.push("SE_piporo".into());
                }
            } else if act == "live:skip" {

                do_action = None;
                if let Some(sess) = live_s.as_mut() { sess.skip(); }
            } else if act == "chipget:next" {

                do_action = None;
                if let Some(c) = chip_get.as_mut() { c.begin_close(get_time() as f32); }
            } else if let Some(a) = act.strip_prefix("chip:") {

                let slots = neta::slots(&g.neta, neta_page);
                neta_chosen = slots.iter().find(|(al, _)| *al == a).copied();
                do_action = None;
            } else if let Some(p) = act.strip_prefix("neta:page:") {

                let pages = neta::page_count();
                neta_page = match p {
                    "next" => (neta_page + 1).min(pages.saturating_sub(1)),
                    "prev" => neta_page.saturating_sub(1),
                    n => n.parse::<usize>().unwrap_or(neta_page).min(pages.saturating_sub(1)),
                };
                neta_chosen = None;
                do_action = None;
            } else if act == "neta:reselect" {

                do_action = None;
                if let Some((a, _)) = neta_chosen.take() {
                    neta_page = neta::ALPHAS.iter().position(|x| *x == a).unwrap_or(0) / neta::PER_PAGE;
                }
            } else if act == "dinder:nope" || act == "dinder:like" {
                do_action = None;
                if act == "dinder:nope" {
                    if let Some(d) = deck.as_mut() { d.nope(&mut roll); }
                } else {




                    if g.action_block("InternetDeai").is_none() {
                        if let Some(d) = deck.as_mut() { let _ = d.like(); }
                    }
                    do_action = Some("InternetDeai".into());
                }
            } else if act == "input:focus" || act.starts_with("mh:") {
                do_action = None;
                if act.starts_with("mh:") { mh.act(&act, anim_tick); }
                input::focus_field(&act);
            } else if act == "login:go" {

                do_action = None;
                if g.windows.is_app_open("Login") && scene::login_password_ok(&login_text) {
                    tips.hide("login");
                    enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterLogin");


                    g.windows.new_window("Webcam", false);
                    ame_clip = "stream_ame_idle".to_string();
                    ame_t0 = now_s;
                    g.windows.new_window("TaskManager", false);
                    g.windows.close_app("Login");
                    want_bgm = Some(("BGM_mainloop_normal".into(), true));
                    scene::set_alpha(&mut roots, "LoginShortCut", 0.0);
                    hits = scene::shortcuts_ex(&roots, start_open);
                    list = scene::draw_list_ex(&roots, Some(&only), start_open);
                }

            } else if act.starts_with("pic:") {

                do_action = None;
                if let Some(f) = pic_action(&act, &mut pic_open, &mut pic_scroll) {
                    ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
                    viewer = Some(f.to_string());
                }
            } else if let Some(f) = image_viewer_file(&act) {

                do_action = None;
                ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
                viewer = Some(f.to_string());
            } else if act == "poke:mv" {

                do_action = None;
                fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
                fx_queue.push((now_ms, needy::actionfx::Fx::Video("INTERNETOVERDOSE".into())));
                want_stop = true;
            } else if let Some(p) = act.strip_prefix("pill:dose:") {

                do_action = None;
                *pill_dose.entry(p.to_string()).or_insert(0) += 1;
                pill_shake.insert(p.to_string(), get_time());
                want_se.push("SE_piporo".into());
            } else if act == "wrist:go" {

                do_action = None;
                if wrist_remaining > 0 && wrist_finish_at.is_none() {
                    wrist_scars.push(wrist_bar_y);
                    wrist_remaining -= 1;
                    wrist_label = Some(wrist_remaining.to_string());
                    want_se.push("SE_zubasi".into());
                    if wrist_remaining == 0 {

                        wrist_scars.push(wrist_bar_y);
                        want_se.push("SE_zubasi".into());
                        wrist_finish_at = Some(get_time() + 0.08);
                    }
                }
            } else if let Some(r) = act.strip_prefix("ld:") {
                do_action = None;

                want_stop = true;
                want_se.push("SE_command_execute".into());
                let p: Vec<&str> = r.split(':').collect();
                match p.as_slice() {
                    ["load", n, d] => if let (Ok(n), Ok(d)) = (n.parse::<u32>(), d.parse::<u32>()) {
                        match boot_slots.load_file(&needy::boot::Slots::file_name(n, d)) {
                            Ok(loaded) => {
                                g = loaded; boot_slot = n; runner = Runner::new(); fx_drain_gate = None; horror_water = false;
                                reset_wrist!(g);
                                last_saved_day = g.status.get(StatusType::DayIndex);

                                reset_jine_conversation(&mut jine_msgs, &mut jine_births, &mut jine_opts, &mut jine_part, &mut jine_scroll);
                                tekitou = needy::jine::Tekitouhenji::new();
                                jine_shown = None; jine_since = now_ms; jine_len = 0;
                                restore_history(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, &mut timeline);
                                timeline.restore_posts(g.status.get(StatusType::DayIndex), &krep_t, &mut roll);
                                poke_state.clear(); poke_feeds.clear(); poke_fresh.clear();
                                live_s = None; live_comments.clear();
                                fx_queue.clear(); daypass = None; yearspass = None;
                                shader_active.clear(); shader_tween = None; shader_w = 0.0; shader_fade_out = false;
                                last_day = -1; last_part = -1;

                                let c = load_scene_windows(&mut g, &mut roll);
                                if g.wrist_event_pending() {
                                    g.windows.new_window("Darkness", false);
                                    g.windows.uncloseable("Darkness");
                                }
                                if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = now_s; }
                                basic_opened = true;
                                load_entry = false;
                                just_loaded = true;
                                status_line = format!("загружено Data{n}_Day{d}");
                            }
                            Err(e) => {
                                status_line = format!("ошибка загрузки Data{n}_Day{d}: {e}");
                                eprintln!("{status_line}");
                            }
                        }
                    },
                    ["new", n] => if let Ok(n) = n.parse::<u32>() {
                        g = Game::new(); boot_slot = n; runner = Runner::new(); fx_drain_gate = None; horror_water = false;
                        reset_wrist!(g);
                        last_saved_day = -1;
                        jine_msgs.clear(); jine_births.clear(); jine_opts.clear(); jine_part = None; jine_scroll = 0.0;
                        tekitou = needy::jine::Tekitouhenji::new();
                        timeline = needy::poketter::Timeline::default(); live_s = None; live_comments.clear();
                        fx_queue.clear(); daypass = None; yearspass = None;
                                shader_active.clear(); shader_tween = None; shader_w = 0.0; shader_fade_out = false;
                        last_day = -1; last_part = -1;

                        basic_opened = false;
                        load_entry = false;
                        status_line = format!("новая игра в слоте {n}");
                    },
                    _ => {}
                }
            } else if let Some(i) = act.strip_prefix("jine:opt:").and_then(|i| i.parse::<usize>().ok()) {
                do_action = None;
                if let Some(t) = jine_opts.get(i).cloned() { let jine_day = g.status.get(StatusType::DayPart); push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, jine_day, false, t); want_se.push("SE_jine_send_stamp".into()); forced_pick = Some(i); }
            } else if let Some(i) = act.strip_prefix("jine:stamp:").and_then(|i| i.parse::<usize>().ok()) {
                do_action = None;
                if now_ms >= jine_stamp_lock && pinojien_reply.is_none() && !runner.current.as_ref().is_some_and(|a| a.event == "Event_Sea") {
                    if let Some(f) = scene::stamp_file(i, needy::settings::current_lang()) {
                        let jine_day = g.status.get(StatusType::DayPart);
                        push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, jine_day, false, format!("\u{1}stamp:{f}"));
                        want_se.push("SE_jine_send_stamp".into());
                        jine_stamp_lock = now_ms + 500;

                        if let Some(kind) = scene::USER_STAMPS.get(i) {
                            tekitou.on_stamp(get_time(), kind);
                        }


                        if day1_wait_stamp && day_now_label <= 2 {
                            day1_wait_stamp = false;
                            tips.show_tutorial(scene::tutorial_by_id("tooltip_day2"));
                        }
                    }
                }
            } else if act == "jine:bottom" {
                do_action = None;
                jine_scroll = 0.0;
            } else if act == "jine:send" {
                do_action = None;
                jine_send = true;
            } else if act.starts_with("cp:") {
                do_action = None;
                if let Some(c) = cp.as_mut() {


                    let (r, cx) = do_rect.unwrap_or((SRect { x: 0.0, y: 0.0, w: 100.0, h: 1.0 }, 0.0));
                    match cp_action(&act, r, cx, c) {
                        Some(true) => {
                            settings.bgm_volume = c.bgm; settings.se_volume = c.se; settings.set_lang(CP_LANGS[c.lang]); settings.resolution = res_name(c.res).into(); apply_resolution(&settings.resolution); needy::settings::select_lang(CP_LANGS[c.lang]); apply_font(CP_LANGS[c.lang]).await; let _ = settings.save(&settings_path); audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));


                            list = scene::draw_list_ex(&roots, Some(&only), start_open);
                            hits = scene::shortcuts_ex(&roots, start_open);
                            timeline.relocalize(&tweets_t, &krep_t, needy::settings::current_lang());
                            g.windows.close_app("ControlPanel"); cp = None;
                        }
                        Some(false) => {

                            audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume));
                            g.windows.close_app("ControlPanel"); cp = None;
                        }
                        None => {


                            if act == "cp:bgm" || act == "cp:se" {
                                audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                                if do_rect.is_some() { cp_drag = Some((act.clone(), r)); }
                                if act == "cp:se" && now_ms >= cp_se_preview {
                                    want_se.push("SE_per".into());
                                    cp_se_preview = now_ms + 1667;
                                }
                            }
                        }
                    }
                }
            } else if let Some(app) = act.strip_prefix("win:grab:") {
                do_action = None;
                drag = click.map(|(cx, cy)| WindowDrag { app: app.to_string(), x: cx, y: cy, moved: false, guiiin: false });
            } else if let Some(app) = act.strip_prefix("win:close:") {
                do_action = None;

                g.windows.close_button(app);
                if app == "ManualHaishin" && !g.windows.is_app_open(app) { want_bgm = Some(("BGM_OP_PV".into(), false)); }
                if app == "Webcam" && !completed_after_out && !g.windows.is_app_open(app) {
                    webcam_angry = Some(get_time() + 0.3);
                }
            } else if let Some(app) = act.strip_prefix("win:max:") {
                do_action = None;
                g.windows.toggle_maximize(app);
            } else if let Some(app) = act.strip_prefix("win:min:") {
                do_action = None;
                g.windows.minify_app(app);
                if app == "Webcam" && !completed_after_out && !g.windows.is_app_open(app) {
                    webcam_angry = Some(get_time() + 0.3);
                }
            } else if act == "uraura:tweets" {

                do_action = None;
                if g.windows.is_app_open("Uratter") {
                    let now = get_time();
                    uraura_view.get_or_insert_with(|| needy::uraura::View::open(now)).click_account(now);
                }
            } else if act == "uraura:follow" {

                do_action = None;
                if g.windows.is_app_open("Uratter") {
                    let now = get_time();
                    let first = uraura_view.as_ref().is_none_or(|v| v.follow_click.is_none());
                    uraura_view.get_or_insert_with(|| needy::uraura::View::open(now)).click_follow(now);
                    if first { want_se.push("SE_piporo".into()); }
                }
            } else if act == "poem:skip" {

                do_action = None;
                if let Some(p) = poem_show.as_mut() {
                    if poem_finish(p, get_time()) && p.blocking { pb_wait = 0.0; }
                }
            } else if act == "die:submit" {

                do_action = None;
                let next = "Scenario_horror_day3_day_AfterSine";
                let already = runner.current.as_ref().is_some_and(|a| a.event == next) || runner.queued().contains(&next);
                if !already {
                    enq(&mut runner, &mut ending_q, next);
                    status_line = "Die → AfterSine".into();
                }
            } else if act == "hakkyo:submit" {


                do_action = None;
                let next = "Scenario_horror_day4_day_hakkyoed";
                let already = runner.current.as_ref().is_some_and(|a| a.event == next) || runner.queued().contains(&next);
                if !already {
                    enq(&mut runner, &mut ending_q, next);
                    status_line = "Hakkyo → hakkyoed".into();
                }
            } else if act == "ending:submit" {

                do_action = None;
                if let Some(name) = g.flags.now_ending_name.clone() {
                    let full = ending_full_id(&name);
                    g.windows.clean_all();
                    settings.add_mita_end(&full);
                    let _ = settings.save(&settings_path);


                    audio.enter_ending_screen().await;
                    ending_screen = Some(EndingScreenState { id: full, jisatu: false, t0: get_time(), clicked: None });
                    status_line = format!("экран концовки: {name}");
                }
            } else if act == "reboot:cancel" {
                do_action = None;
                g.windows.close_app("RebootDialog");
            } else if act == "reboot:ok" {

                do_action = None;
                want_stop = true;
                g.windows.clean_all();
                shader_active.clear();
                shader_tween = None;
                shader_w = 0.0;
                shader_fade_out = false;
                g = Game::new();
                reset_wrist!(g);
                runner = Runner::new();
                ending_q.clear();
                playback = None;
                needy = None;
                needy_prompt = None;
                live_s = None;
                timeline = needy::poketter::Timeline::default();
                reset_jine_conversation(&mut jine_msgs, &mut jine_births, &mut jine_opts, &mut jine_part, &mut jine_scroll);
                jine_shown = None;
                jine_since = now_ms;
                jine_len = 0;
                tekitou = needy::jine::Tekitouhenji::new();
                poke_state.clear();
                poke_feeds.clear();
                poke_fresh.clear();
                fx_queue.clear();
                daypass = None;
                yearspass = None;
                last_day = -1;
                last_part = -1;
                last_saved_day = -1;
                result_view.clear();
                result_posts = Default::default();
                start_open = false;
                boot_menu = needy::boot::start(&settings, &saves_dir).0;
                boot_dm = None;
                boot_dd_open = false;

                basic_opened = false;
                load_entry = false;
                boot_stage = 0;
                boot_frames = 0;
                boot_sound_stage = u8::MAX;
                status_line = "перезапуск: BiosToLoad".into();
            } else if act == "lastend:cancel" {

                do_action = None;
                g.windows.close_app("sayonalastDialog");
                g.windows.close_app("LastEnd");
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("LASTEND cancel"); }
            } else if act == "lastend:ok" {


                do_action = None;
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("LASTEND ok → новая игра"); }
                want_stop = true;
                g.windows.clean_all();
                shader_active.clear();
                shader_tween = None;
                shader_w = 0.0;
                shader_fade_out = false;
                g = completed_game();
                boot_slot = 0;
                runner = Runner::new();
                ending_q.clear();
                ending_q.push("Ending_Completed".into());
                playback = None;
                meta = None;
                needy = None;
                needy_prompt = None;
                live_s = None;
                timeline = needy::poketter::Timeline::default();
                jine_msgs.clear(); jine_births.clear();
                jine_opts.clear();
                tekitou = needy::jine::Tekitouhenji::new();
                poke_state.clear();
                poke_feeds.clear();
                poke_fresh.clear();
                fx_queue.clear();
                daypass = None;
                yearspass = None;
                last_day = -1;
                last_part = -1;
                last_saved_day = -1;
                result_view.clear();
                result_posts = Default::default();
                start_open = false;
                boot_dm = None;
                boot_dd_open = false;

                basic_opened = false;
                load_entry = false;
                boot_stage = 3;
                boot_frames = 0;
                boot_sound_stage = u8::MAX;
                status_line = "LastEnd: новая игра (WindowUITestScene)".into();
            } else if act == "shutdown:cancel" {
                do_action = None;
                g.windows.close_app("ShutDownDialog");
            } else if act == "shutdown:ok" {

                break;
            } else if let Some(app) = act.strip_prefix("open:") {

                do_action = None;

                if app == "ManualHaishin" { want_stop = true; }
                if scene::shortcut_openable(app, g.flags.ending_completed || settings.all_endings_seen()) { g.windows.new_window(app, true); }
            } else if let Some(app) = act.strip_prefix("crash:") {
                do_action = None;
                g.windows.close_app(app);
                if app == "CrashMail" { enq(&mut runner, &mut ending_q, needy::mail::crash_mail_submit()); }
            } else if act == "haishin_start" {
                do_action = None;
                if let Some((alpha, level)) = neta_chosen.take() {
                    match g.start_haishin(alpha, level) {
                        Some(q) if q.iter().any(|n| n.starts_with("Ending_")) => { for n in &q { enq(&mut runner, &mut ending_q, n); } status_line = format!("стрим {alpha}_{level}: концовка"); }
                        Some(_) => {


                            runner.clear();
                            let al = g.flags.alpha.clone().unwrap_or_default();

                            let sctx = live::StreamCtx { day: g.status.get(StatusType::DayIndex), loop_count: 1, now_ending: g.flags.now_ending_name.as_deref(), is_gedatsu: g.is_gedatsu, is_horror: g.flags.is_horror, alpha: &al, level: g.flags.alpha_level };
                            if let Some((name, mut sess)) = live::choose_scenario(&sctx, &live_all).and_then(|n| live::Session::new_lang(&n, &live_all, &ten_t, &al, g.flags.alpha_level, needy::settings::current_lang()).map(|s| (n, s))) {
                                sess.ending = g.flags.now_ending_name.clone();
                                sess.set_speed(settings.haishin_speed);
                                sess.init_watcher(g.status.get(StatusType::Follower));
                                sess.update_detail(&mut roll);

                                sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
                                live_title = sess.title.clone();
                                live_deletions.clear();
                                live_jimaku.clear();
                                live_jimaku_shown = 0;
                                live_typing = None;
                                live_comments.clear();
                                live_scroll = 0.0;
                                live_end = None;
                                live_end_card = false;
                                live_next_at = now_s;


                                ten_clip = needy::webcam::STREAM_DEFAULT_CLIP.into();
                                ten_t0 = now_s;
                                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TEN CLIP {ten_clip} (haishin {alpha}_{level})"); }
                                live_s = Some(sess);


                                tutorial_stream = name == "Haishin_Day0";






                                g.windows.close_app("NetaChoose");
                                broadcast_after_bank = true;
                                let preroll = if alpha == "Yamihaishin" {
                                    g.windows.new_window("Webcam", false);
                                    want_se.push("SE_takepill_lv1".into());
                                    ame_clip = "stream_ame_drag_b".into();
                                    ame_t0 = now_s;
                                    2.2
                                } else { 0.0 };
                                pill_preroll_until = Some(get_time() + preroll);

                                bank_short = g.flags.alpha.as_deref() == Some("Darkness") && !g.flags.now_ending && g.roll(300) == 0;


                                for (ms, fx) in needy::actionfx::shader_ops("Action_HaishinStart") { fx_queue.push((now_ms + u64::from(ms), fx)); }
                                status_line = format!("стрим {alpha}_{level} идёт");
                            } else {
                                match g.end_haishin(&tweets_t, &mut roll) {
                                    Ok(q2) => { for n in &q2 { enq(&mut runner, &mut ending_q, n); } status_line = format!("стрим {alpha}_{level}: нет сценария, окончен"); }
                                    Err(e) => status_line = e,
                                }
                            }
                        }
                        None => {

                            let reason = if g.awaiting_notification() {
                                "Стрим: сначала нажмите уведомление «дальше»"
                            } else {
                                "Стрим: действие уже выполняется"
                            };
                            status_line = reason.into();
                            toast = Some((reason.into(), get_time()));
                        }
                    }
                    g.windows.close("NetaChoose");
                    neta_page = 0;
                }
            }
        }
        if let Some(id) = do_action.as_deref().and_then(|a| a.strip_prefix("comment:")).and_then(|i| i.parse::<u32>().ok()) {
            do_action = None;
            if let Some(sess) = live_s.as_mut() {

                if sess.delete_comment(id, &mut g.status) {
                    want_se.push("SE_pien".into());
                    live_deletions.insert(id, now_s);
                    if let Some(c) = live_comments.iter_mut().find(|c| c.id == id) { c.clickable = false; c.deleted = true; }
                } else if sess.pick_comment(id) {

                    if sess.remaining() > 0 { want_se.push("SE_kirarin".into()); }
                    if let Some(c) = live_comments.iter_mut().find(|c| c.id == id) { c.clickable = false; }
                }
            }
        }

        {
            let (mx, my) = mouse_position();
            let (cx, cy) = view.to_canvas(mx, my);

            live_hover = None;


            let reaction = live_s.as_ref().is_some_and(|s| !s.is_start_read && !s.uncontrollable && !s.is_oiwai);
            if reaction && (horror_cast || g.windows.is_app_open("Broadcast")) {
                live_hover = live_comment_rects.iter()
                    .find(|(_, r)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
                    .map(|(id, _)| *id);
            }
            let horror_hover = live_s.as_ref().is_some_and(|s| s.delete_blocked);
            if horror_hover {
                if let Some(id) = live_hover {
                    if let (Some(original), Some(shown)) = (live_s.as_ref().and_then(|s| s.comments.iter().find(|c| c.id == id)), live_comments.iter_mut().find(|c| c.id == id)) {
                        shown.text = live::horror_comment_text(&original.text, needy::settings::current_lang());
                    }
                }
                live_hover = None;
            }
            let hovering = live_hover.is_some();
            if live_paused && !hovering {
                live_next_at = live_next_at.max(now_s + 3.5);
            }
            live_paused = hovering;
        }
        let now = now_s;
        live_deletions.retain(|_, at| now - *at < 0.4);

        if let Some((t0, per)) = live_typing {
            let len = live_jimaku.chars().count();
            live_jimaku_shown = ((now - t0) / per).floor().max(0.0) as usize;
            if live_jimaku_shown >= len {
                live_jimaku_shown = len;
                live_typing = None;
            }
        }
        let mut stream_finish = false;




        let horror_playing = horror_cast && !g.windows.is_app_open("EndingDialog");
        let dark_playing = live::dark_cast_active(g.flags.now_ending_name.as_deref(), &g.windows);
        if live_s.is_none() && !bank_ad && !broadcast_after_bank && !tutorial_after_bank && (dark_playing || g.windows.is_app_open("Broadcast")) {
            let al = g.flags.alpha.clone().unwrap_or_default();
            let sctx = live::StreamCtx { day: g.status.get(StatusType::DayIndex), loop_count: 1, now_ending: g.flags.now_ending_name.as_deref(), is_gedatsu: g.is_gedatsu, is_horror: g.flags.is_horror, alpha: &al, level: g.flags.alpha_level };
            if let Some((name, mut sess)) = live::choose_scenario(&sctx, &live_all).and_then(|n| live::Session::new_lang(&n, &live_all, &ten_t, &al, g.flags.alpha_level, needy::settings::current_lang()).map(|s| (n, s))) {
                sess.ending = g.flags.now_ending_name.clone();
                if horror_playing || grand { settings.haishin_speed = 0; }
                if grand {
                    want_bgm = Some(("BGM_event_emo".into(), true));
                    needy::postfx::switch_enable(&mut shader_active, "BloomLight");
                    shader_tween = None;
                    shader_w = 0.17;
                }
                sess.set_speed(settings.haishin_speed);
                sess.init_watcher(g.status.get(StatusType::Follower));
                sess.update_detail(&mut roll);
                sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
                live_title = sess.title.clone();
                live_deletions.clear();
                live_jimaku.clear();
                live_jimaku_shown = 0;
                live_typing = None;
                live_comments.clear();
                live_scroll = 0.0;
                live_end = None;
                live_end_card = false;
                live_next_at = now;

                if !dark_playing {
                    g.windows.uncloseable("Broadcast");
                    g.windows.unmovable("Broadcast");
                }

                ten_clip = needy::webcam::haishin_first_animation(g.status.get(StatusType::DayIndex), g.flags.now_ending_name.as_deref(), g.flags.is_horror, &al, g.flags.alpha_level).into();
                ten_t0 = now;
                if !dark_playing { g.stream_started(); }
                tutorial_stream = name == "Haishin_Day0";
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TEN CLIP {ten_clip} (event haishin {name})"); }
                live_s = Some(sess);
            }
        }




        let scenario_ready = live::scenario_tick_ready(dark_playing || g.windows.is_app_open("Broadcast"), bank_ad);
        if !scenario_ready || live_s.is_none() {
            live_tutorial_tip = None;
            live_speed_flash = None;
            live_anti_at = None;
        }
        if let Some(sess) = live_s.as_mut().filter(|_| scenario_ready) {
            if let Some((at, _)) = &live_anti_at {
                if now >= *at {
                    sess.anti = live_anti_at.take().and_then(|(_, anti)| anti);
                    if sess.anti.is_some() { want_se.push("SE_tweet_kusorep".into()); }
                }
            }
            if live_tutorial_tip.as_ref().is_some_and(|(_, until, shown)| now >= *until || (any_click && now > *shown)) {
                live_tutorial_tip = None;
            }

            if sess.name == "Ending_Sucide_haishin" {
                g.windows.close_app("sayonalastDialog");
                scene::set_active(&mut roots, "liveend", false);
            }
            if let Some(end) = &live_end {
                match end {
                    LiveEnd::Card { .. } if horror_playing => stream_finish = live::horror_dialog_due(horror_caption_ms, now_ms),
                    LiveEnd::Card { since } if now - since >= live::MIDDLE as f32 / 1000.0 => {
                        if sess.name == "Haishin_Day0" {
                            live_end = Some(LiveEnd::Tutorial);
                            live_tutorial_tip = scene::tutorial_by_id("tutorial_afterHaishin")
                                .map(|tip| (tip, now + 2.0 * live::SLOW as f32 / 1000.0, now));
                        }
                        stream_finish = live_tutorial_tip.is_none();
                    }
                    LiveEnd::Tutorial => stream_finish = live_tutorial_tip.is_none(),
                    LiveEnd::Card { .. } => {}
                }
            } else if !live_paused && !bank_ad && now >= live_next_at {



                if !sess.bgm_started {
                    sess.bgm_started = true;

                    if scenario_starts_with_stop_all(&sess.name) { want_stop_all = true; }
                    if let Some(b) = sess.bgm { want_bgm = Some((b.to_string(), sess.bgm_looped)); }
                    let start_tip = if sess.name == "Haishin_Day0" {
                        Some(("turorial_beforeHaishin2", 3))
                    } else if g.status.get(StatusType::DayIndex) == 2 {
                        live_speed_flash = Some(now);
                        Some(("tooltip_secondHaishin", 1))
                    } else {
                        None
                    };
                    live_tutorial_tip = start_tip.and_then(|(id, count)| scene::tutorial_by_id(id)
                        .map(|tip| (tip, now + (count * live::SLOW) as f32 / 1000.0, now)));
                }
                let followers = g.status.get(StatusType::Follower);
                let step = if live_tutorial_tip.is_none() {
                    sess.play_one(followers, &ten_t, &kuso_t, &mobs_t, &mut roll)
                } else {
                    None
                };
                if let Some(step) = step {
                    live_next_at = now + step.delay_ms as f32 / 1000.0;
                    if let Some(t) = step.typing {
                        live_typing = Some((now, t.per_char_ms as f32 / 1000.0));
                        live_jimaku_shown = 0;
                    }
                    for o in step.outs {
                        match o {
                            live::Out::Jimaku { text, anim, anti } => {
                                live_jimaku = text;
                                let typing_ms = step.typing.map_or(0, |typing| typing.duration_ms());
                                live_anti_at = Some((now + (typing_ms + live::FAST / 8) as f32 / 1000.0, anti));

                                if !anim.is_empty() && clips.get(&anim).is_some_and(|clip| anim != ten_clip || !clip.looped) {
                                    ten_clip = anim;
                                    ten_t0 = now;
                                    if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TEN CLIP → {ten_clip}"); }
                                }
                            }
                            live::Out::Comment(c) => {
                                let sup = c.kind() == live::CommentKind::Super;


                                live_scroll = 0.0;

                                if c.color.is_some() {
                                    want_se.push("SE_haisin_superchat".into());

                                    let bg = live::superchat_color(c.color.as_deref().unwrap_or("Red"));
                                    live_superchats.push((now, bg, roll(1000) as f32 / 1000.0 - 0.5, roll(1000) as f32 / 1000.0 - 0.5));
                                }

                                let slot_h = FONT.with(|f| {
                                    let m = |s: &str, size: f32| measure_advance(s, f.borrow().as_ref(), size * k) / k;
                                    live::slot_height_measured(&c.text, sup, &m)
                                });
                                live_comments.push(scene::StreamComment {
                                    id: c.id,
                                    text: c.text.clone(),
                                    clickable: !sup,
                                    pickable: c.kind() == live::CommentKind::Pickable,
                                    bg: c.color.as_deref().map(live::superchat_color),
                                    height: slot_h,
                                    deleted: c.deleted,
                                });
                            }


                            live::Out::Sound { id, looped } => {
                                if looped { want_se_looped.push(id); } else { want_se.push(id); }
                            }
                            live::Out::Effect { id, inout } => effect = Some((id, inout, now)),
                        }
                    }
                }
                if sess.finished() {


                    let ending = g.flags.now_ending_name.as_deref();
                    if matches!(ending, Some("Grand") | Some("Ideon") | Some("Ginga") | Some("DarkAngel")) {
                        stream_finish = true;
                    } else {
                        if horror_playing { horror_caption_ms = now_ms; }
                        live_end = Some(LiveEnd::Card { since: now });
                        live_end_card = !matches!(ending, Some("Meta") | Some("KowaiInternet") | Some("Kyouso") | Some("Grand") | Some("Sucide") | Some("Ginga"));


                        if live::stream_end_se(ending, needy::settings::current_lang()) { want_se.push("SE_endHaishin".into()); }
                    }
                }
            }
        }
        if stream_finish && dark_playing {
            shader_active.clear();
            shader_tween = None;
            live::finish_dark_cast(&mut g);
            live_s = None;
            live_end = None;
        } else if stream_finish {


            let scenario_followup = live_s.as_ref().and_then(|s| live::scenario_next(&s.name)).map(|e| e.to_string());
            let ended_scenario = live_s.as_ref().map(|s| s.name.clone());
            live_s = None;
            live_tutorial_tip = None;
            live_speed_flash = None;
            live_anti_at = None;
            live_end = None;
            live_end_card = false;
            live_comment_rects.clear();
            live_comments.clear();
            live_superchats.clear();
            live_scroll = 0.0;
            live_scroll_rect = None;
            live_jimaku.clear();
            live_jimaku_shown = 0;
            live_typing = None;
            live_paused = false;

            if ended_scenario.as_deref() == Some("haishin_horror_day3") {
                let now = get_time();
                die_start = Some(now);
                die_next = now;
                die_drawn = 0;
                die_texts.clear();
            }
            g.windows.close("Broadcast");
            if ended_scenario.as_deref() == Some("Ending_DarkAngel_haishin") {
                if !g.achievements.iter().any(|id| id == "Ending_DarkAngel") { g.achievements.push("Ending_DarkAngel".into()); }
            } else if let Some(ev) = scenario_followup {



                if ev == "Ending_Happy_AfterHaishin" {
                    let text = needy::scene::sys_text("Ending_Happy_System001").unwrap_or_default();
                    g.notifications.add_uraura(&text);
                }
                enq(&mut runner, &mut ending_q, &ev);
                status_line = format!("стрим окончен: {ev}");
            } else if tutorial_stream {

                tutorial_stream = false;
                enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterHaisin");
            } else {

                let had_notifications = !g.notifications.is_empty();
                match g.end_haishin(&tweets_t, &mut roll) {
                    Ok(q2) => {
                        for n in &q2 { enq(&mut runner, &mut ending_q, n); }


                        g.windows.new_window("Webcam", false);
                        if !g.tweet_queue.is_empty() { g.windows.new_window("Result", false); }
                        if had_notifications { g.windows.new_window("Jine", false); }
                        status_line = "стрим окончен".into();
                    }
                    Err(e) => status_line = e,
                }
            }
        }
        if wrist_finish_at.is_some_and(|at| get_time() >= at) {
            wrist_finish_at = None;
            g.windows.close_app("Darkness");
            do_action = Some("Darkness".into());
        }
        if let Some(act) = do_action {

            if act != "timepass:ok" { tips.hide("action"); }
            match choose_command(&act, &g.status, g.status.is_today_gangimari) {
                Some(id) if g.action_block(&act).is_some() => {


                    let reason = action_block_text(g.action_block(&act).unwrap());
                    toast = Some((reason.clone(), get_time()));
                    status_line = format!("{act} → {id}: {reason}");
                }
                Some(id) if is_nade_action(&id) => {


                    let from_dialog = std::mem::take(&mut confirm_now);
                    if !from_dialog { want_se.push("SE_command_execute".into()); }
                    let fits = if from_dialog { Some(true) } else { g.action_fits(&id) };
                    match fits {
                        Some(true) => {
                            if g.begin_nade_action(&id) {

                                g.windows.clean_on_command(false, false);
                                if id == "PlayIchatukuKizu" {

                                    g.windows.new_window("Jine", false);
                                }

                                g.windows.new_window("Webcam", false);
                                g.windows.uncloseable("Webcam");

                                let c = needy::webcam::action_clip(needy::webcam::Action::WatchSp, g.status.get(StatusType::Yami), g.status.get(StatusType::Love), g.flags.is_horror);
                                if clips.contains_key(&c) { ame_clip = c; ame_t0 = now_s; }
                                nade_task = Some(NadeTask::new(&id));

                                tips.nade = NadeTip::new(get_time());
                                status_line = format!("{act} → {id}: погладьте Аме 3 раза");
                                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("NADE start {id}"); }
                            } else {
                                status_line = format!("{act} → {id}: нельзя");
                            }
                        }
                        Some(false) => {
                            pending_timepass = Some(act.clone());
                            g.windows.new_window("TimePassDialog", true);
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TIMEPASS dialog for {act} → {id}"); }
                            status_line = format!("{act} → {id}: подтверждение времени");
                        }
                        None => status_line = format!("{act}: нет команды"),
                    }
                }
                Some(id) => {
                    let from_dialog = std::mem::take(&mut confirm_now);

                    let stress_before = g.status.get(StatusType::Stress);
                    let r = if from_dialog {

                        if g.confirm_action(&id) { Some(ActionResult::Done) } else { None }
                    } else {
                        g.execute_action(&id)
                    };
                    if !from_dialog { want_se.push("SE_command_execute".into()); }


                    if r == Some(ActionResult::NeedsTimePassConfirm) {
                        pending_timepass = Some(act.clone());
                        g.windows.new_window("TimePassDialog", true);
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TIMEPASS dialog for {act} → {id}"); }
                    }
                    if r == Some(ActionResult::Done) {

                        for (ms, fx) in needy::actionfx::effects(&id, &g.status, g.flags.is_horror, &mut roll).into_iter().chain(needy::actionfx::shader_ops(&format!("Action_{id}"))).chain(needy::actionfx::video_ops(&format!("Action_{id}"))) { fx_queue.push((now_ms + u64::from(ms), fx)); }

                        if is_badtrip_od(&id) && stress_before > 80 {
                            want_se.push("SE_jine_send_stamp".into());
                            let jine_day = g.status.get(StatusType::DayPart);
                            push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, jine_day, true, jine_token(&line_t, "Event_Badtrip_Sihan_JINE001", ""));
                            if !g.windows.is_app_open("Jine") { g.windows.new_window("Jine", false); }
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("JINE badtrip for {id} stress={stress_before}"); }
                        }
                    }
                    if r == Some(ActionResult::Done) && id == "InternetPoketterF0Y3" {
                        egosa_pr5 = needy::neta::next_hints(&g.neta, g.status.get(StatusType::Follower)).into_iter()
                            .find(|(action, _, _)| action == "InternetPoketterEgosa").is_some_and(|(_, a, l)| a == "PR" && l == 5);
                    }
                    if r == Some(ActionResult::Done) && id.starts_with("Internet2ch") {
                        if let Some(thread) = kthread.as_mut().filter(|thread| !thread.read_only) {
                            thread.replies.push(needy::keijiban::jien(sys_text, &kitune_t, shell_lang, &mut roll));
                            want_se.push("SE_status_up".into());
                            thread_start = Some(now_ms);
                        }
                    }
                    if r == Some(ActionResult::Done) {
                        if id == "OdekakeGinga" {

                            g.flags.now_ending = true;
                            g.flags.now_ending_name = Some("Ginga".into());
                            g.windows.clean_all();
                            g.shortcuts_enabled = false;
                        }
                        if id.starts_with("Odekake") {


                            pending_goout = Some(GoOutPost {
                                action: act.clone(),
                                id: id.clone(),
                                due: now_ms + 15_000,
                                train: needy::goout::train_app(&id, g.status.get(StatusType::DayPart)),
                            });
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT travel {id} train={} due={}", needy::goout::train_app(&id, g.status.get(StatusType::DayPart)), now_ms + 15_000); }
                        } else {


                            let body = needy::actionfx::duration_ms(&id, &g.status, g.flags.is_horror);
                            let mut post = ActionPost {
                                due: now_ms + u64::from(body),
                                timepass: g.notifications.take_time_passing(),
                                ..Default::default()
                            };
                            if is_love_action(&id) {
                                g.windows.new_window("Webcam", false);
                                g.windows.uncloseable("Webcam");
                                let counter = g.status.get(StatusType::MadeLoveCounter);
                                if counter >= 6 {

                                    post.ending = Some("Ending_Lust".into());
                                    post.timepass = false;
                                } else {

                                    post.tweet = g.love_tweet(&tweets_t, &id, &mut roll).unwrap_or_default();
                                }
                                post.love_step = true;
                            } else {
                                post.tweet = g.command_tweet(&tweets_t, &id, &mut roll).or_else(|| g.cmds.iter().find(|c| c.id == id).map(|c| c.tweet_id.clone())).unwrap_or_default();
                            }
                            post.hinted = g.get_hinted_chip(&act);
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("ACTION post {id} due={} tweet={:?} ending={:?}", post.due, post.tweet, post.ending); }
                            pending_action_post = Some(post);
                        }
                    }
                    status_line = format!("{act} → {id}: {}", match r { Some(ActionResult::Done) => "выполнено", Some(ActionResult::NeedsTimePassConfirm) => "подтверждение времени", None => "нельзя" });
                    if from_dialog && r == Some(ActionResult::Done) { status_line.push_str(" (подтверждено)"); }
                }
                None => status_line = format!("{act}: нет команды"),
            }
        }

        if pending_timepass.is_some() && !g.windows.is_app_open("TimePassDialog") { pending_timepass = None; }


        if let Some(p) = pending_goout.as_mut() {
            if now_ms < p.due && click.is_some() && g.windows.is_app_open(p.train) {
                let due = p.due;
                for e in fx_queue.iter_mut() { if e.0 > now_ms && e.0 <= due { e.0 = now_ms; } }
                p.due = now_ms;
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT skip train {}", p.id); }
            }
        }


        if runner.current.is_none() { fx_drain_gate = None; }
        if let Some(gate) = fx_drain_gate {
            if runner.poll_drain(g.notifications.list().is_empty(), g.tweet_queue.is_empty()) {
                fx_timing::resume(&mut fx_queue, &mut event_hold_until, gate, now_ms);
                fx_drain_gate = None;
            }
        }
        fx_queue.sort_by_key(|(at, _)| *at);
        let due: Vec<_> = if fx_drain_gate.is_some() { Vec::new() } else { let (d, rest): (Vec<_>, Vec<_>) = fx_queue.drain(..).partition(|(t, _)| *t <= now_ms); fx_queue = rest; d };
        for (at, fx) in due {
            if fx_drain_gate.is_some() { fx_queue.push((at, fx)); continue; }
            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE fx {fx:?}"); }
            match fx {
                needy::actionfx::Fx::Drain(kind) => {
                    runner.begin_drain(kind);
                    if !runner.poll_drain(g.notifications.list().is_empty(), g.tweet_queue.is_empty()) { fx_drain_gate = Some(at); }
                }
                needy::actionfx::Fx::ShootTweets => {
                    for (tid, omote, posted) in g.shoot_all_tweets() {
                        if let Some(post) = result_posts.tweets.iter().find(|t| t.id == tid && t.omote == omote) {
                            timeline.publish(post.clone());
                        } else {
                            let reps = kpools.for_tweet(&tid, g.status.get(StatusType::Follower), omote, &mut roll);
                            timeline.post_on(posted, &tweets_t, &krep_t, &tid, &reps, omote, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll);
                        }
                    }
                }
                needy::actionfx::Fx::NotifyTime(n) => {
                    g.notifications.add_time_passing_lang(n, g.status.get(StatusType::DayPart), sys_text, needy::settings::current_lang());
                }
                needy::actionfx::Fx::Se(id) => want_se.push(id),
                needy::actionfx::Fx::Bgm(id) => want_bgm = Some((id, true)),
                needy::actionfx::Fx::Anim(c) => {
                    if clips.contains_key(&c) {
                        heart_beat_at = (c == "stream_ame_h_heart").then_some(at);
                        ame_t0 = if heart_beat_at.is_some() { at as f32 / 1000.0 } else { now_s };
                        ame_clip = c;
                    }
                }

                needy::actionfx::Fx::AnimBase(c) => { if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = now_s; } }

                needy::actionfx::Fx::Stop(id) => want_stop_type.push(id),
                needy::actionfx::Fx::StopAll => want_stop_all = true,
                needy::actionfx::Fx::BranchState(op) => {
                    match op.get(0).and_then(serde_json::Value::as_str) {
                        Some("water") => { horror_water = op.get(1).and_then(serde_json::Value::as_bool).unwrap_or(false); horror_water_at = None; },
                        Some("minify") => if let Some(app) = op.get(1).and_then(serde_json::Value::as_str) { g.windows.minify_app(app); },
                        Some("commands") => if let Some(enabled) = op.get(1).and_then(serde_json::Value::as_bool) { g.commands_enabled = enabled; },
                        _ => {}
                    }
                    runner.apply_scheduled_state(&mut g, &op);
                }
                needy::actionfx::Fx::RandomizeAme => {
                    let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
                    if clips.contains_key(&c) { ame_clip = c; ame_t0 = now_s; }
                }
                needy::actionfx::Fx::Video(name) => {
                    video = None;
                    mv_started = None;
                    mv_music_started = false;
                    video_inside = name == "INTERNETOVERDOSE";
                    if !name.is_empty() {
                        let file = if name == "Psyche" { format!("psyche{}", macroquad::rand::gen_range(1, 33)) } else { name };
                        video = needy::video::Video::open(&format!("assets/videos/{file}.m4v"), 960, get_time()).map(|v| { video_tex = Texture2D::from_rgba8(v.w as u16, v.h as u16, &vec![0u8; v.w * v.h * 4]); v });
                        #[cfg(target_os = "android")]
                        if video_inside && video.is_some() { movie_music = audio.prepare_movie_music(); }
                    }
                }
                needy::actionfx::Fx::Shader { op, kind, weight, dur, ease, cond, .. } if needy::actionfx::shader_cond_ok(cond.as_deref(), g.flags.alpha.as_deref()) => match op.as_str() {


                    "set" => {
                        shader_fade_out = false;
                        needy::postfx::switch_enable(&mut shader_active, &kind);
                        if let Some(effect) = needy::postfx::canonical(&kind.to_lowercase()) {
                            shader_w = needy::postfx::default_weight(effect);
                        }
                        shader_tween = match shader_active.last().copied() {
                            Some("Otona") => Some(needy::postfx::Tween::new(0.0, 1.0, 1.0, needy::postfx::Ease::OutQuad, get_time())),
                            Some("Noisy") => Some(needy::postfx::Tween::new(0.0, 1.0, 1.0, needy::postfx::Ease::InExpo, get_time())),
                            _ => None,
                        };
                    }

                    "tween" => {
                        shader_w = 0.0;
                        shader_fade_out = false;
                        shader_tween = Some(needy::postfx::Tween::new(0.0, weight, dur, needy::postfx::Ease::parse(&ease), get_time()));
                    }

                    "weight" => {
                        shader_w = weight;
                        shader_tween = None;
                        shader_fade_out = false;
                    }

                    "anmaku" => {
                        needy::postfx::switch_enable(&mut shader_active, "Anmaku");
                        shader_w = 0.0;
                        shader_fade_out = false;
                        shader_tween = Some(needy::postfx::Tween::new(0.0, weight, dur, needy::postfx::Ease::OutQuad, get_time()));
                    }

                    "calm" => {
                        shader_fade_out = true;
                        shader_tween = Some(needy::postfx::Tween::new(shader_w, 0.0, dur, needy::postfx::Ease::Linear, get_time()));
                    }

                    _ => {
                        shader_active.clear();
                        shader_tween = None;
                        shader_fade_out = false;
                    }
                },

                needy::actionfx::Fx::Shader { .. } => {}
                needy::actionfx::Fx::Window(app) => {
                    if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx window {app} f={frame}"); }
                    if app == "KeijibanMini" {

                        let n = g.windows.list().iter().filter(|w| w.app == "KeijibanMini").count();
                        g.windows.new_window_tagged("KeijibanMini", &n.to_string(), &mut roll);


                        g.windows.touched("Die");
                    } else {
                        g.windows.new_window(&app, false);
                        if app == "Darkness" || app == "Train_Ginga" || app == "LiveDark" { g.windows.uncloseable(&app); }
                        if app == "LiveDark" { g.windows.unmovable(&app); }
                    }
                }
                needy::actionfx::Fx::Close(app) => { if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx close {app} f={frame}"); } g.windows.close_app(&app) }
                needy::actionfx::Fx::Clean { all } => { if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx clean all={all} f={frame}"); } if all { g.windows.clean_all(); } else { g.windows.clean_on_command(false, false); } }
                needy::actionfx::Fx::Tweet(id) => g.add_tweet(&tweets_t, &id),

                needy::actionfx::Fx::Time(n) => {
                    if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx time {n} f={frame}"); }
                    for e in g.time_passing(n, &mut roll) { enq(&mut runner, &mut ending_q, &e); }
                }
                needy::actionfx::Fx::Morning => {
                    if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx morning f={frame}"); }
                    for e in g.next_morning(&mut roll) { enq(&mut runner, &mut ending_q, &e); }
                }
                needy::actionfx::Fx::SeaReturn { train, bgm } => {
                    g.windows.close_app(train);
                    if let Some(id) = bgm {
                        want_stop_type.push("BGM_Train".into());
                        want_bgm = Some((id.into(), true));
                    }
                }
            }
        }


        if pending_goout.as_ref().is_some_and(|p| now_ms >= p.due) {
            let p = pending_goout.take().expect("pending_goout");
            let tweet_of = |g: &Game, id: &str| g.cmds.iter().find(|c| c.id == id).map(|c| c.tweet_id.clone()).unwrap_or_default();
            if p.id != "OdekakeGinga" {
                let mut tid = String::new();
                if p.id == "OdekakeZikka" {

                    want_se.push("SE_jine_send_stamp".into());
                    let jine_day = g.status.get(StatusType::DayPart);
                    push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, jine_day, true, jine_token(&line_t, "Event_Hometown_JINE001", ""));
                    g.add_tweet(&tweets_t, "Event_Hometown_Tweet001");
                } else {
                    tid = g.command_tweet(&tweets_t, &p.id, &mut roll).or_else(|| Some(tweet_of(&g, &p.id))).unwrap_or_default();
                    if !tid.is_empty() { g.add_tweet(&tweets_t, &tid); }

                    if p.id != "OdekakeHospital" {
                        let line = needy::goout::back_jine(roll(5));
                        want_se.push("SE_jine_send_stamp".into());
                        let jine_day = g.status.get(StatusType::DayPart);
                        push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, jine_day, true, jine_token(&line_t, line, ""));
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT jine {line} total {}", jine_msgs.len()); }
                    }
                }
                for e in g.get_hinted_chip(&p.action) { enq(&mut runner, &mut ending_q, &e); }
                if !g.tweet_queue.is_empty() { g.windows.new_window("Result", true); }
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT back {} tweet {tid:?} queue {}", p.id, g.tweet_queue.len()); }
            }
        }


        if pending_action_post.as_ref().is_some_and(|p| now_ms >= p.due) {
            let p = pending_action_post.take().expect("pending_action_post");
            for e in &p.hinted { enq(&mut runner, &mut ending_q, e); }
            if let Some(ending) = p.ending {

                enq(&mut runner, &mut ending_q, &ending);
            }
            if !p.tweet.is_empty() {
                g.add_tweet(&tweets_t, &p.tweet);
            }
            if !g.tweet_queue.is_empty() {

                g.windows.new_window("Result", true);
            }
            if p.timepass {
                g.time_pass();
            }
            if p.love_step {
                g.windows.closeable("Webcam");
                g.status.update(StatusType::MadeLoveCounter, 1);
            }
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("ACTION done tweet={:?} queue {} love={} notes {:?}", p.tweet, g.tweet_queue.len(), g.status.get(StatusType::MadeLoveCounter), g.notifications.list().iter().map(|n| n.text.clone()).collect::<Vec<_>>());
            }
        }


        if let Some(next) = needy::webcam::after_clip_ends(&ame_clip) {
            if clips.get(&ame_clip).is_some_and(|c| now_s - ame_t0 > c.stop) {
                ame_clip = next.into();
                ame_t0 = now_s;
            }
        }

        g.day_notifier_tick(runner.current.is_none() && runner.queued().is_empty(), true);


        let open_apps: Vec<String> = g.windows.list().iter().filter(|w| g.windows.is_app_open(&w.app)).map(|w| w.app.clone()).collect();
        for app in &open_apps { g.notifications.on_window_added(app); }
        let notes: Vec<(u32, Option<needy::scene::SpriteRef>, String, f32)> = g.notifications.list().iter()
            .map(|n| (n.id, n.icon.clone(), n.text.clone(), n.born.elapsed().as_secs_f32())).collect();
        let slots = needy::notifications::slot_rects(notes.len());
        for (i, (id, icon, t, age)) in notes.iter().enumerate() {
            let slot = slots[i];

            let ease = 1.0 - (1.0 - (age / 0.1).min(1.0)).powi(2);
            let x = slot.x + 320.0 * (1.0 - ease);
            let mut items: Vec<scene::Item> = Vec::with_capacity(3);
            if let Some(plate) = &notif_plate {
                items.push(scene::Item { path: "notif/plate".into(), rect: SRect { x, y: slot.y, w: 320.0, h: 52.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(plate.clone()), color: [1.0; 4], sliced: true } });
            }
            if let Some(icon) = icon {
                items.push(scene::Item { path: "notif/icon".into(), rect: SRect { x: x + 8.0, y: slot.y + 10.0, w: 32.0, h: 32.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(icon.clone()), color: [1.0; 4], sliced: false } });
            }
            items.push(scene::Item { path: "notif/text".into(), rect: SRect { x: x + 48.0, y: slot.y + 11.0, w: 268.0, h: 30.0 }, alpha: 1.0, kind: Kind::Text { text: t.clone(), size: notif_size, color: notif_color, align: 3 } });
            draw_items(&items, &tex, k);
            let hit = click.is_some_and(|(cx, cy)| cx >= x && cx <= x + 320.0 && cy >= slot.y && cy <= slot.y + 52.0);
            if hit || forced_note == Some(i) {
                let mut tmp = std::mem::take(&mut g.notifications);
                let c = tmp.click(*id, &mut g);
                g.notifications = tmp;
                if let Some(c) = c {
                    for e in &c.events { enq(&mut runner, &mut ending_q, e); }

                    if c.stop_bgm { want_stop = true; }
                    if c.shoot_tweets {
                        for (tid, omote, posted) in g.shoot_all_tweets() {
                            if let Some(post) = result_posts.tweets.iter().find(|t| t.id == tid && t.omote == omote) {
                                timeline.publish(post.clone());
                            } else {
                                let reps = kpools.for_tweet(&tid, g.status.get(StatusType::Follower), omote, &mut roll);
                                timeline.post_on(posted, &tweets_t, &krep_t, &tid, &reps, omote, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll);
                            }


                            poke_fresh.insert((tid.clone(), omote));
                        }
                        g.windows.new_window("Poketter", true);
                    }
                }
            }
        }
        for n in std::mem::take(&mut env_events) { enq(&mut runner, &mut ending_q, &n); }
        if !basic_opened {

            basic_opened = true;
            if load_entry {


                load_entry = false;
                if std::env::var("NEEDY_NOBASIC").is_err() { g.windows.clean_on_load(g.flags.is_horror); }
                if g.wrist_event_pending() {
                    g.windows.new_window("Darkness", false);
                    g.windows.uncloseable("Darkness");
                }
            } else {


                let first_day = g.status.get(StatusType::DayIndex) == 1;
                if !first_day && std::env::var("NEEDY_NOBASIC").is_err() { g.windows.open_basic_window(g.flags.is_horror); }
            }


            if std::env::var("NEEDY_URATTER").is_ok() {
                g.windows.new_window("Uratter", false);
                g.windows.uncloseable("Uratter");
                want_stop = true;
            }

            let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
            if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = now_s; }
        }

        let (day, part) = (g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart));


        {
            let ctx = needy::jine::Ctx {
                now_ending: g.flags.now_ending,
                moved: g.moved,
                stress: g.status.get(StatusType::Stress),
                last_is_player_stamp: jine_msgs.last().is_some_and(|(ame, t)| !*ame && t.starts_with("\u{1}stamp:")),
            };
            for r in tekitou.tick(get_time(), &ctx, &mut roll) {
                match r {
                    needy::jine::Reply::Line(id) => {

                        want_se.push("SE_jine_send_stamp".into());
                        push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, jine_token(&line_t, id, ""));
                        if std::env::var("NEEDY_JINE_LOG").is_ok() { eprintln!("JINE auto line {id}"); }
                    }
                    needy::jine::Reply::Stamp(ty) => {

                        if let Some(f) = scene::stamp_file_type(ty, needy::settings::current_lang()) {
                            push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, format!("\u{1}stamp:{f}"));
                            if std::env::var("NEEDY_JINE_LOG").is_ok() { eprintln!("JINE auto stamp {ty} -> {f}"); }
                        }
                    }
                }
            }
        }

        if !g.flags.now_ending && !runner.current.as_ref().is_some_and(|a| a.event == "Scenario_horror_day5_day") {
            if day != last_day && day < 31 {

                if !just_loaded && std::env::var("NEEDY_NODAYPASS").is_err() && daypass.is_none() { daypass = Some((if last_day < 0 { day - 1 } else { last_day }, day, 0, get_time() as f32, false)); want_se.push(needy::daypass::SE_START.into()); }
                last_day = day;

                scene::sync_diaries(&mut roots, g.flags.psyche_count, g.flags.love_diary);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
                hits = scene::shortcuts_ex(&roots, start_open);
                jine_msgs.push((true, format!("\u{1}day:{day}")));
                jine_births.push(get_time());
                jine_part = None;
                if let Some(b) = needy::audio::mainloop_bgm(day, g.status.get(StatusType::Follower), g.flags.is_horror) { want_bgm = Some((b.to_string(), true)); }


                match g.day_event() {
                    needy::events::DayEvent::Event(n) => enq(&mut runner, &mut ending_q, &n),
                    needy::events::DayEvent::Dialog => {
                        if let Some(n) = g.morning_dialog(&mut roll) { enq(&mut runner, &mut ending_q, &n); }
                    }
                    needy::events::DayEvent::ForceOdekakeZikka => {


                        if g.execute_event_command("OdekakeZikka") {
                            for (ms, fx) in needy::actionfx::effects("OdekakeZikka", &g.status, g.flags.is_horror, &mut roll) { fx_queue.push((now_ms + u64::from(ms), fx)); }
                            pending_goout = Some(GoOutPost {
                                action: "OdekakeZikka".into(),
                                id: "OdekakeZikka".into(),
                                due: now_ms + 15_000,
                                train: needy::goout::train_app("OdekakeZikka", g.status.get(StatusType::DayPart)),
                            });
                            status_line = "день 24: поездка домой (OdekakeZikka)".into();
                        }
                    }
                    needy::events::DayEvent::ChooseEnding => {

                        let (ending, pre) = g.choose_ending_queue();
                        for n in pre { enq(&mut runner, &mut ending_q, &n); }
                        enq(&mut runner, &mut ending_q, needy::endings::class_id(ending));
                    }
                    _ => {}
                }
            }
            if needy::events::night_due(part, last_part) {

                for n in g.enter_night_with_history(settings.distinct_seen(), &mut roll) { enq(&mut runner, &mut ending_q, &n); }
                last_part = part;
            } else if part != last_part {
                if part == 1 {
                    if let Some(n) = g.afternoon_dialog(&mut roll) { enq(&mut runner, &mut ending_q, &n); }
                }
                last_part = part;
            }
        } else {
            last_day = day;
            last_part = part;
        }
        just_loaded = false;
        while let Some(e) = runner.take_scripted_ending() { ending_q.push(e); }
        if runner.current.is_none() && !runner.queued().is_empty() {
            if let Some(a) = runner.start_next(&mut g) {
                let ev = a.event.clone();
                if ev == "Status_Stress1_Day" {
                    wrist_red_since = Some(get_time());
                    wrist_fade_since = None;
                    wrist_dialog_done_at = None;
                    g.shortcuts_enabled = false;
                    ame_base = "stream_ame_craziness".into();
                    ame_clip.clone_from(&ame_base);
                    ame_t0 = now_s;
                } else if ev == "Status_Stress1_Night" && wrist_red_since.is_some() {
                    wrist_fade_since = Some(get_time());
                }


                if tutorial_holds_turn(&ev) {
                    g.moved = true;
                    g.shortcuts_enabled = false;
                }


                if ev == "Scenario_loop1_day0_night" {
                    tips.show_tutorial(scene::tutorial_by_id("tutorial_first"));
                } else if ev == "Scenario_loop1_day1_night" {
                    tips.show_tutorial(scene::tutorial_by_id("tutorial_night"));
                }

                if let Some(ch) = needy::chipget::parse_chip_event(&ev) {
                    pending_chip = Some(ch);
                }



                let haishin = ev == "Action_HaishinStart" && !g.flags.now_ending;
                let alpha = g.flags.alpha.as_deref().and_then(|s| needy::neta::ALPHAS.iter().find(|a| **a == s).copied());
                if haishin && alpha.is_some() {
                    let alpha = alpha.unwrap();
                    runner.clear();
                    pending_haishin = Some((alpha, g.flags.alpha_level));
                    if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE haishin from event {alpha}_{}", g.flags.alpha_level); }
                } else {
                    status_line = format!("событие: {ev}");
                    if ev == "Scenario_horror_day4_day_hakkyoed" { horror_water_at = Some(get_time() + 1.2); }
                    if ev == "Action_HaishinDark" { want_se.push("SE_busuri".into()); }
                    if ev == "Scenario_horror_day5_day" {
                        horror_panel = HorrorPanel::default();
                        horror_wait_until = 0;
                    }


                    if ev == "Scenario_horror_day4_day_hakkyoed" || ev == "Scenario_horror_day5_day" {
                        scene::set_alpha(&mut roots, "HakkyoShortCutParent", 0.0);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    }


                    if !ev.starts_with("Action_") {
                        let c = needy::webcam::action_clip(needy::webcam::Action::WatchSp, g.status.get(StatusType::Yami), g.status.get(StatusType::Love), g.flags.is_horror);
                        if clips.contains_key(&c) { ame_clip = c; ame_t0 = now_s; }
                    }


                    if ev == "BlurWatchingSp" {
                        let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
                        if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = now_s; }
                    }




                    let hold = if a.dialogue.is_none() || ev == "Status_Stress1_Day" { needy::actionfx::event_duration_ms(&ev, &g.status, g.flags.is_horror) } else { 0 };
                    event_hold_until = now_ms + u64::from(hold);

                    if ev == "ChipGet_Show" {
                        let ch = pending_chip.clone().or_else(|| g.events_history.iter().rev().find_map(|e| needy::chipget::parse_chip_event(e)));
                        if let Some((alpha, level)) = ch.filter(|(a, l)| needy::neta::discovered_chip(a, *l).is_some()) {
                            chip_get = Some(needy::chipget::ChipGet::start(alpha, level, get_time() as f32));
                            event_hold_until = u64::MAX;
                        } else {

                            event_hold_until = now_ms;
                        }
                    }
                    if ev == "Scenario_horror_day4_Afterhaisin" {


                        poem_queue.clear();
                        poem_queue.push_back(needy::poem::text(sys_text, "Ending_KowaiInternet_Day4_Poem1", needy::settings::current_lang()));
                        poem_queue.push_back(needy::poem::text(sys_text, "Ending_KowaiInternet_Day4_Poem2", needy::settings::current_lang()));
                        poem_show = poem_queue.pop_front().map(|t| PoemShow::new(t, get_time(), false));
                        poem_morning_pending = true;
                        event_hold_until = u64::MAX;
                    } else {
                        for (ms, fx) in needy::actionfx::event_effects(&ev, &g.status, g.flags.is_horror).into_iter().chain(needy::actionfx::shader_ops(&ev)) {
                            if ev == "Scenario_horror_day5_day" && ms > 0 { continue; }
                            if ev == "Status_Stress1_Day" && matches!(&fx, needy::actionfx::Fx::Window(app) if app == "Darkness") { continue; }
                            fx_queue.push((now_ms + u64::from(ms), fx));
                        }
                    }
                    if ev == "Scenario_loop1_day0_night_AfterHaisin" {

                        g.after_tutorial_stream(&tweets_t);
                    }
                    if let Some(b) = a.bgm.first() { want_bgm = Some((b.clone(), true)); }
                }
            }
        }




        if ending_screen.is_none() && playback.is_none() && meta.is_none() && needy.is_none() && runner.current.is_none() && runner.queued().is_empty() && ending_q.is_empty() {
            if let Some(name) = g.flags.now_ending_name.clone() {
                let waiting_needy = name == "Needy" && (g.windows.get("AsobuNeedy").is_some() || g.windows.get("EndingDialog").is_some());
                let waiting_cast = name == "DarkAngel" && (live_s.is_some() || bank_ad || broadcast_after_bank
                    || g.windows.is_app_open("Bank") || g.windows.is_app_open("Broadcast")
                    || fx_queue.iter().any(|(_, f)| matches!(f, needy::actionfx::Fx::Window(w) if w == "Bank" || w == "Broadcast")));
                if name != "None" && !name.starts_with("Completed") && !waiting_needy && !waiting_cast {
                    if ending_is_direct(&name) {
                        g.windows.clean_all();
                        let full = ending_full_id(&name);
                        settings.add_mita_end(&full);
                        let _ = settings.save(&settings_path);
                        audio.enter_ending_screen().await;
                        ending_screen = Some(EndingScreenState { id: full, jisatu: false, t0: get_time(), clicked: None });
                        status_line = format!("экран концовки: {name}");
                    } else {



                        let stream_pending = live_s.is_some()
                            || name == "Ginga" && (pending_goout.is_some() || g.windows.is_app_open("LiveDark"))
                            || matches!(name.as_str(), "KowaiInternet" | "Grand")
                            || bank_ad
                            || broadcast_after_bank
                            || g.windows.is_app_open("Bank")
                            || g.windows.is_app_open("Broadcast")
                            || fx_queue.iter().any(|(_, f)| matches!(f, needy::actionfx::Fx::Window(w) if w == "Bank" || w == "Broadcast"));


                        if !stream_pending && g.notifications.is_empty() && !g.windows.is_app_open("EndingDialog") && !g.windows.is_app_open("Uratter") {
                            g.windows.new_window("EndingDialog", true);
                            g.windows.uncloseable("EndingDialog");
                            status_line = format!("концовка: {name} (окно)");
                        }
                    }
                }
            }
        }
        if runner.current.as_ref().is_some_and(|a| a.event == "Scenario_loop1_day0_night_AfterLogin") && hits.iter().any(|h| h.app == "Login") {

            scene::set_alpha(&mut roots, "LoginShortCut", 0.0);
            hits = scene::shortcuts_ex(&roots, start_open);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }

        let mut opts_now: Vec<String> = vec![];
        let mut input_now: Option<String> = None;
        let mut pick: Option<usize> = forced_pick;
        let mut adv = forced_adv;
        let mut line_fire: Option<String> = None;


        let mut webcam_reset = false;

        let was_finished = runner.current.as_ref().is_some_and(|a| a.finished());
        let sea_waiting_for_reply = runner.current.as_ref().is_some_and(|a| a.event == "Event_Sea")
            && (now_ms < event_hold_until || fx_queue.iter().any(|(_, fx)| matches!(fx, needy::actionfx::Fx::SeaReturn { .. })));
        let horror_wait = horror_dialogue && now_ms < horror_wait_until;
        if let Some(act) = runner.current.as_ref().filter(|_| !sea_waiting_for_reply && !horror_wait) {
            if let Some(d) = act.dialogue.as_ref() {


                let clicked = jine_click_skips(click.is_some(), ui_click);
                match d.current().cloned() {
                    Some(needy::dialogue::Step::Say(l)) if act.event == "Scenario_horror_day5_day" && l.id.ends_with("_pi") => {
                        adv = pick.take() == Some(0);
                        if adv {
                            line_fire = Some(l.id);
                        } else {
                            opts_now.push(jine_token(&line_t, &l.id, &l.text));
                        }
                    }
                    Some(needy::dialogue::Step::Say(l)) => {
                        jine_option_touched = false;

                        if jine_shown.as_deref() != Some(l.id.as_str()) {
                            jine_shown = Some(l.id.clone());
                            let from_ame = l.speaker.to_lowercase().contains("ame");

                            if l.speaker.eq_ignore_ascii_case("separator") {
                                jine_msgs.push((true, format!("\u{1}sepline:{}", l.id)));
                                jine_births.push(get_time());
                            } else {
                                let tok = jine_token(&line_t, &l.id, &l.text);


                                want_se.push("SE_jine_send_stamp".into());

                                if from_ame {
                                    jine_hold = jine_hold_ms(&jine_hold_text(&tok), needy::settings::current_lang()).max(1);
                                }
                                push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, from_ame, tok);
                            }
                            if let Some(i) = line_image(&line_t, &l.id) { img_new.push(i); }
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE say {} [{}]", l.id, l.speaker); }
                            line_fire = Some(l.id.clone());
                            jine_since = now_ms;
                            if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                        }
                        if clicked || now_ms.saturating_sub(jine_since) >= u64::from(jine_hold) { adv = true; webcam_reset = true; }
                    }
                    Some(needy::dialogue::Step::Choice(opts)) => {
                        if d.awaiting_freeform() {
                            input::read_text(&mut pinojien_input);
                            if is_key_pressed(KeyCode::Backspace) { pinojien_input.pop(); }
                            input_now = Some(pinojien_input.clone());
                        } else {
                            opts_now = opts.iter().map(|o| jine_token(&line_t, &o.id, o.text.lines().next().unwrap_or(""))).collect();
                        }


                        if act.event == "Scenario_loop1_day0_night_AfterLogin" && tips.tutorial.is_none() {
                            tips.show_tutorial(scene::tutorial_by_id("tooltip_firstJine"));
                        }

                        if !jine_option_touched { g.windows.touched("Jine"); jine_option_touched = true; }
                        if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                    }
                    None => { jine_option_touched = false; }
                }
                if clicked { click = None; }
            }
        }

        if input_now.is_some() && (is_key_pressed(KeyCode::Enter) || jine_send) && !pinojien_input.is_empty() {
            if let Some(d) = runner.current.as_mut().and_then(|a| a.dialogue.as_mut()).filter(|d| d.awaiting_freeform()) {
                let body = pinojien_input.clone();
                if d.submit_freeform(&body).is_some() {
                    push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, false, body.clone());
                    want_se.push("SE_jine_send_stamp".into());
                    pinojien_reply = Some((get_time() + needy::dialogue::PINOJIEN_REPLY_DELAY_MS as f64 / 1000.0, body));
                    event_hold_until = u64::MAX;
                    pinojien_input.clear();
                    input_now = None;
                    adv = false;
                    click = None;
                    jine_send = false;
                }
            }
        }

        if let Some(id) = line_fire {
            if id != "Ending_KowaiInternet_Day5_LINE023_pi" && runner.fire_line_branch(&mut g, &id) {
                if let Some(a) = runner.current.as_ref() {
                    event_hold_until = event_hold_until.max(now_ms + u64::from(a.branch_duration_ms()));
                }
                for (ms, f) in runner.take_branch_fx() { fx_queue.push((now_ms + u64::from(ms), f)); }
            }
        }

        let happy_online = if playback.as_ref().is_some_and(|p| p.needs_happy_probe(&g))
            && std::env::var("NEEDY_NO_INTERNET").is_err()
        {
            let (result, deadline) = happy_probe.get_or_insert_with(|| {
                let (send, receive) = std::sync::mpsc::channel();
                std::thread::spawn(move || { let _ = send.send(needy::boot::internet_ok()); });
                (receive, get_time() + 4.0)
            });
            match result.try_recv() {
                Ok(online) => Some(online),
                Err(std::sync::mpsc::TryRecvError::Empty) if get_time() < *deadline => None,
                Err(_) => Some(false),
            }
        } else {
            happy_probe = None;
            Some(std::env::var("NEEDY_NO_INTERNET").is_err())
        };
        if playback.is_none() && needy.is_none() && runner.current.is_none() && !ending_q.is_empty() && happy_online.is_some() {
            happy_probe = None;
            let id = ending_q.remove(0);
            if id == "Ending_Completed_Day30_afterOut" {
                completed_departure_at = Some(now_ms);
                for shortcut in ["Live", "asobu", "neru", "okusuri", "internet", "Odekake", "AmechanShortcut", "TaskManagerShortcut"] {
                    scene::set_active(&mut roots, shortcut, false);
                }
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
            if id == "Ending_Needy" {
                let (e, st) = needy::needy_end::NeedyEnding::start(&mut g);
                for i in &st.lines { push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, jine_token(&line_t, i, "")); }
                if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                needy_night_started = false;
                needy_answer = None;
                needy_due = 0;
                needy = Some(e);
            } else {

                let ctx = needy::ending_script::PlayCtx {
                    happy_seen: settings.has_seen("Ending_Happy"),
                    internet_ok: happy_online.unwrap_or(false),
                };
                playback = needy::ending_script::Playback::start_with(&id, ctx);



                runner.apply_meta_flags(&mut g, &id);
            }
            if id != "Ending_NetShut" { img_new.extend(ending_images(&id).iter().map(|s| s.to_string())); }
            if !matches!(id.as_str(), "Ending_Normal" | "Ending_Ideon" | "Ending_Megaten" | "Ending_Needy") {
                for (ms, fx) in needy::actionfx::shader_ops(&id) { fx_queue.push((now_ms + u64::from(ms), fx)); }
            }

            if id == "Ending_NetShut" {
                shader_active.clear();
                needy::postfx::switch_enable(&mut shader_active, "NetShut");
                shader_w = 1.0;
                shader_tween = None;
                shader_fade_out = false;
            }
            status_line = format!("концовка: {id}");
        }

        let mut needy_dead = false;
        if let Some(e) = needy.as_mut() {
            use needy::needy_end::{Outcome, Phase, Prompt};
            let mut step: Option<needy::needy_end::Step> = None;

            if e.phase == Phase::WaitNight && g.status.get(StatusType::DayPart) == 3 && !needy_night_started {
                needy_night_started = true;
                needy_due = now_ms + 2200;
                g.windows.close_app("Webcam");
                g.windows.new_window("Jine", false);
                g.windows.uncloseable("Jine");
                needy::postfx::switch_enable(&mut shader_active, "Kyouizon");
                shader_tween = None;
                shader_w = 0.0;
                want_stop = true;
                want_bgm = Some(("BGM_event_kincho".into(), true));
            }
            if needy_night_started && e.phase != Phase::Finished {
                shader_w += 0.001;
                if shader_w > 1.0 { shader_w -= 0.2; }
            }
            if now_ms >= needy_due {
                if e.phase == Phase::WaitNight { step = e.on_day_part(&g); }
                if let Some(msg) = needy_answer.take() { step = e.text(&g, &msg); }
            }
            let lt = |id: &str| if id.starts_with("Jine_") || id.starts_with("Ending_") { needy::needy_end::line_text(&line_t, id, needy::settings::current_lang()) } else { id.to_string() };
            match needy_prompt.clone() {
                Some(Prompt::Options(o)) => {
                    opts_now = o.iter().map(|l| { let f = lt(l); jine_token(&line_t, l, f.lines().next().unwrap_or("")) }).collect();
                    if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                    let chosen = forced_pick;
                    if let Some(i) = chosen {
                        click = None;
                        if e.phase == Phase::NightChoice && i == 0 {
                            g.windows.new_window("Webcam", false);
                        }
                        step = e.choose(&g, i, &mut roll);
                    }
                }
                Some(Prompt::Text) => {
                    input::read_text(&mut needy_input);
                    if is_key_pressed(KeyCode::Backspace) { needy_input.pop(); }
                    if let Some(t) = &needy_text_env { needy_input = t.clone(); }

                    if needy_input.chars().count() > 100 { needy_input = needy_input.chars().take(100).collect(); }
                    input_now = Some(needy_input.clone());

                    if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") {
                        g.windows.new_window("Jine", false);
                    } else if g.windows.list().last().map(|w| w.app.as_str()) != Some("Jine") {
                        g.windows.touched("Jine");
                    }
                    if is_key_pressed(KeyCode::Enter) || jine_send || (needy_text_env.is_some() && forced_adv) {
                        jine_send = false;

                        if !needy_input.is_empty() {
                            push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, false, needy_input.clone());
                            want_se.push("SE_jine_send_stamp".into());
                            needy_answer = Some(std::mem::take(&mut needy_input));
                            needy_prompt = None;
                            input_now = None;
                            needy_due = now_ms + 3500;
                        }
                    }
                }
                None => {}
            }
            if let Some(st) = step {
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("NEEDY step: {} lines, prompt {:?}, outcome {:?}", st.lines.len(), st.prompt.as_ref().map(|p| format!("{p:?}").chars().take(40).collect::<String>()), st.outcome); }
                for i in &st.lines { push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, jine_token(&line_t, i, &lt(i))); if let Some(im) = line_image(&line_t, i) { img_new.push(im); } }
                needy_prompt = st.prompt.clone();
                if matches!(needy_prompt, Some(Prompt::Text)) { want_se.push("SE_heartbeat".into()); }
                match st.outcome {
                    Some(Outcome::Alive) => {
                        status_line = "Needy: Alive route".into();
                        shader_fade_out = true;
                        shader_tween = Some(needy::postfx::Tween::new(shader_w, 0.0, 16.0, needy::postfx::Ease::Linear, get_time()));
                        g.windows.new_window("Webcam", false);
                        needy_due = now_ms + 2200;
                    }
                    Some(Outcome::Dead { .. }) => { needy_dead = true; }
                    None => {}
                }
            }
            if e.phase == Phase::Finished || needy_dead { needy_prompt = None; }
        }
        if jine_send { jine_send = false; }
        if needy_dead {

            playback = Some(needy::ending_script::Playback::needy_finale(false));
            pb_wait = 0.0;
            needy = None;
            needy_night_started = false;
            status_line = "Needy: смерть".into();
        } else if now_ms >= needy_due && needy.as_ref().is_some_and(|e| e.phase == needy::needy_end::Phase::Finished) {
            g.windows.new_window("AsobuNeedy", false);
            g.windows.uncloseable("AsobuNeedy");
            needy = None;
        }
        let mut pb_pick: Option<usize> = None;
        let mut started_meta = false;
        if let Some(pb) = playback.as_mut() {
            if forced_adv { pb_wait = 0.0; }
            if let Some(intensity) = pb.ideon_flash(&mut g, get_time(), &mut roll) {
                shader_w = 0.2 * intensity / 400.0;
            }
            if pb.awaiting_choice().is_none() && get_time() >= pb_wait && happy_online.is_some() {
                if pb.needs_happy_probe(&g) { pb.set_online(happy_online.unwrap_or(false)); }
                let cue = pb.next(&mut g, &mut roll);
                if std::env::var("NEEDY_CUE_LOG").is_ok() { if let Some(c) = &cue { eprintln!("CUE frame {frame}: {c:?}"); } }
                match cue {
                    Some(needy::ending_script::Cue::Anim(clip)) if clips.contains_key(&clip) => {
                        if pb.class() == "Ending_Jikka" { ame_base.clone_from(&clip); }
                        ame_clip = clip;
                        ame_t0 = now_s;
                    }
                    Some(needy::ending_script::Cue::Window(app)) if pb.class() == "Ending_Av" && app == "Webcam" => {
                        ame_clip = needy::webcam::action_clip(needy::webcam::Action::GoOut, g.status.get(StatusType::Yami), g.status.get(StatusType::Love), g.flags.is_horror);
                        ame_t0 = now_s;
                    }
                    Some(needy::ending_script::Cue::Shader(kind)) if matches!(pb.class(), "Ending_Normal" | "Ending_Ideon" | "Ending_Megaten" | "Ending_Needy") => {
                        if kind == "None" {
                            shader_active.clear();
                            shader_w = 0.0;
                            shader_tween = None;
                            shader_fade_out = false;
                        } else {
                            needy::postfx::switch_enable(&mut shader_active, &kind);
                            shader_w = needy::postfx::default_weight(&kind);
                            shader_tween = (kind == "Noisy").then(|| needy::postfx::Tween::new(0.0, 1.0, 1.0, needy::postfx::Ease::InExpo, get_time()));
                            shader_fade_out = false;
                            if pb.class() == "Ending_Ideon" && kind == "BloomLight" {
                                let start = get_time();
                                pb.start_ideon_flash(start);
                                pb_wait = start + 9.0;
                                shader_w = 0.0;
                            }
                        }
                    }
                    Some(needy::ending_script::Cue::Jine(j)) => {
                        let who = line_t.find(&j).map_or(String::new(), |r| r.str("Speaker").to_lowercase());
                        let t = needy::needy_end::line_text(&line_t, &j, needy::settings::current_lang());
                        if who == "separator" {

                            jine_msgs.push((true, format!("\u{1}sepline:{j}")));
                            jine_births.push(get_time());
                        } else if !t.is_empty() {
                            push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, who.contains("ame"), jine_token(&line_t, &j, &t));
                            want_se.push("SE_jine_send_stamp".into());
                        }
                        if let Some(i) = line_image(&line_t, &j) { img_new.push(i); }
                        if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                        pb_wait = get_time() + 40.0 / 60.0;
                    }
                    Some(needy::ending_script::Cue::Tweet { id, kuso }) => {
                        for public in needy::tweetfetch::valid_variants(&tweets_t, &id) {
                            timeline.post_on(g.status.get(StatusType::DayIndex), &tweets_t, &krep_t, &id, &kuso, public, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll);
                        }
                    }
                    Some(needy::ending_script::Cue::Wait(ms)) => pb_wait = get_time() + f64::from(ms) / 1000.0,
                    Some(needy::ending_script::Cue::Window(w)) if pb.class() == "Ending_Ideon" && w == "TaskManager" => {
                        g.windows.maximize(&w);
                        g.windows.uncloseable(&w);
                    }
                    Some(needy::ending_script::Cue::Achievement(id)) if id == "Ending_NetShut" => {
                        img_new.extend(ending_images(&id).iter().map(|s| s.to_string()));
                    }
                    Some(needy::ending_script::Cue::Close(w)) => g.windows.close_app(&w),
                    Some(needy::ending_script::Cue::CloseAll) => g.windows.clean_all(),
                    Some(needy::ending_script::Cue::YearsPass { back }) => {

                        yearspass = Some((g.status.get(StatusType::DayIndex) - 1, get_time() as f32, back));
                        want_se.push(needy::daypass::SE_YEARS.into());
                        pb_wait = get_time() + f64::from(needy::daypass::YEARS_TOTAL);
                    }
                    Some(needy::ending_script::Cue::Poem(id)) => {

                        let text = needy::poem::text(sys_text, &id, needy::settings::current_lang());
                        let d = needy::poem::duration(&text);
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("POEM {id} {} units → {d:.2}s", needy::poem::units(&text)); }
                        poem_show = Some(PoemShow::new(text, get_time(), true));
                        pb_wait = get_time() + f64::from(d);
                    }
                    Some(needy::ending_script::Cue::PoemClean) => {

                        if let Some(p) = poem_show.as_mut() {
                            if p.clean_t0.is_none() { p.clean_t0 = Some(get_time()); }
                        }
                    }
                    Some(needy::ending_script::Cue::JineRaw { id, count }) => {

                        let t = needy::poem::text(sys_text, &id, needy::settings::current_lang());
                        for _ in 0..count {
                            push_jine_msg(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, part, true, t.clone());
                        }
                        if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                    }
                    Some(needy::ending_script::Cue::Prompt(o)) => pb_prompt = o,
                    Some(needy::ending_script::Cue::Bgm { id, looped }) => want_bgm = Some((id, looped)),
                    Some(needy::ending_script::Cue::Se(id)) => want_se.push(id),

                    Some(needy::ending_script::Cue::StopSe(id)) => want_stop_type.push(id),
                    Some(needy::ending_script::Cue::StopAudio) => want_stop = true,
                    Some(needy::ending_script::Cue::StopAll) => want_stop_all = true,


                    Some(needy::ending_script::Cue::NowEnding(n)) if n == "Ending_Sukisuki" => {
                        love_start = Some(get_time());
                        love_next = get_time();
                        love_drawn = 0;
                        love_texts.clear();
                    }


                    Some(needy::ending_script::Cue::NowEnding(n)) if n == "Ending_Sucide" => {
                        for cut in ["ShortCutParent", "HakkyoShortCutParent", "LoginShortCut"] {
                            scene::set_alpha(&mut roots, cut, 0.0);
                        }
                        hits = scene::shortcuts_ex(&roots, start_open);
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    }


                    Some(needy::ending_script::Cue::Call(m)) if m == "startCast" => {
                        g.windows.close_app("Bank");
                        want_bgm = Some(("BGM_event_emo".into(), true));
                        meta_prepare_scene(&mut roots);
                        scene::set_active(&mut roots, "EndingCover", true);
                        scene::set_active(&mut roots, "castwindow", true);
                        scene::set_active(&mut roots, "jimaku", true);
                        scene::set_active(&mut roots, "meta", false);
                        scene::set_active(&mut roots, "chotenchanbody", true);
                        scene::set_scale(&mut roots, "chotenchanbody", 1.0, 1.0);
                        meta = Some(needy::ending_script::MetaScene::new());
                        for it in scene::draw_list(&roots, Some("EndingCover")).into_iter().chain(scene::draw_list(&roots, Some("MetaCanvas"))) {
                            if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                                ensure_tex(&mut tex, &sp.png).await;
                            }
                        }
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        started_meta = true;
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!("META startCast");
                        }
                    }
                    _ => {}
                }
            }
            if pb.awaiting_choice().is_some() {
                opts_now = pb_prompt.iter().map(|o| format!("\u{1}line:{o}")).collect();
                if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                if let Some(i) = forced_pick { pb_pick = Some(i); }
                if pb_pick.is_some() { click = None; }
            }
            if let Some(i) = pb_pick { pb.choose(&g, i); }
            for e in pb.take_events() { enq(&mut runner, &mut ending_q, &e); }

            if pb.finished() {
                if pb.class() == "Ending_Completed_Day30" {
                    g.desktop_history.jine.clone_from(&jine_msgs);
                    g.desktop_history.tweets.clone_from(&timeline.tweets);
                    if let Ok(()) = boot_slots.save_day(&g, boot_slot, 30) {
                        settings.adieu = true;
                        let _ = settings.save(&settings_path);
                    }
                }
                playback = None;
                if !started_meta { want_stop_all = true; status_line = "концовка окончена".into(); }

                if g.flags.now_ending_name.as_deref() == Some("NetShut") {
                    shader_active.clear();
                    shader_w = 0.0;
                    shader_tween = None;
                    shader_fade_out = false;
                }
            }


            if playback.is_none() && g.flags.now_ending_name.as_deref() == Some("Sucide") {
                scene::set_active(&mut roots, "liveend", true);
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
        }
        if let Some(i) = pick {
            let was_day1_tutorial = runner.current.as_ref().is_some_and(|a| a.event == "Scenario_loop1_day1_day");
            let picked = runner.choose(&mut g, i);
            if picked.is_some() {
                if let Some(a) = runner.current.as_ref() {
                    event_hold_until = event_hold_until.max(now_ms + u64::from(a.branch_duration_ms()));
                }
            }
            if picked.as_ref().is_some_and(|l| l.id == "Event_Yutabon004_Option001") {
                event_hold_until = now_ms + 1500;
            }
            if picked.as_ref().is_some_and(|l| l.id == "Event_Sea_JINE002_Option002") {
                event_hold_until = now_ms + u64::from(needy::runner::SEA_DECLINE_WAIT_MS);
            }

            if picked.is_some() { tips.hide("choice"); }
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                if let Some(a) = runner.current.as_ref() { eprintln!("CUE choose {} #{}", a.event, i); }
            }



            if was_day1_tutorial && picked.as_ref().is_some_and(|l| l.id.starts_with("Day1_JINE008_Option")) {
                g.moved = false;
                g.shortcuts_enabled = true;
                let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
                if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = now_s; }
                tips.show_tutorial(scene::tutorial_by_id("tooltip_firstStamp"));
                day1_wait_stamp = true;
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE day1 option → Moved=false, shortcuts on"); }
            }

            for (ms, f) in runner.take_branch_fx() { fx_queue.push((now_ms + u64::from(ms), f)); }
        } else if adv && !sea_waiting_for_reply && !horror_wait {

            if runner.current.as_ref().and_then(|a| a.dialogue.as_ref()).and_then(|d| d.current())
                .is_some_and(|step| matches!(step, needy::dialogue::Step::Say(l) if l.id == "Event_Sea_JINE003"))
            {
                event_hold_until = now_ms + u64::from(needy::runner::SEA_REPLY_WAIT_MS);
            }

            if webcam_reset && clips.contains_key(&ame_base) {
                ame_clip = ame_base.clone();
                ame_t0 = now_s;
            }
            if let Some(needy::dialogue::Step::Say(l)) = runner.current.as_ref().filter(|a| a.event == "Scenario_horror_day5_day").and_then(|a| a.dialogue.as_ref()).and_then(|d| d.current()) {
                let pulse = horror_panel.cue(&l.id);
                let line = l.id.strip_prefix("Ending_KowaiInternet_Day5_LINE").unwrap_or_default();
                let pause = match line {
                    "006_pi" | "009_pi" => live::FAST,
                    "014_pi" | "018" | "024" => live::MIDDLE + live::FAST,
                    _ => 0,
                };
                horror_wait_until = now_ms + pulse + u64::from(pause);
                match line {
                    "026" => {
                        needy::postfx::switch_enable(&mut shader_active, "Yugami");
                        shader_w = 0.0;
                        shader_tween = Some(needy::postfx::Tween::new(0.0, 1.0, 2.2, needy::postfx::Ease::OutExpo, get_time()));
                        if runner.horror_finale(&mut g) {
                            event_hold_until = now_ms + u64::from(runner.current.as_ref().unwrap().branch_duration_ms());
                            for (ms, fx) in runner.take_branch_fx() { fx_queue.push((now_ms + u64::from(ms), fx)); }
                        }
                    }
                    "003" | "006" | "008" | "012" | "021" => shader_w = 0.0,
                    "005" | "006_pi" => shader_w = 0.05,
                    "011" | "020" => shader_w = 0.02,
                    _ => {}
                }
            }
            runner.advance();
        }



        if runner.current.as_ref().is_some_and(|a| a.event == "Status_Stress1_Day" && a.finished()) {
            let due = *wrist_dialog_done_at.get_or_insert(now_ms + 4400);
            if now_ms >= due || (any_click && was_finished) {
                g.windows.new_window("Darkness", false);
                g.windows.uncloseable("Darkness");
                event_hold_until = now_ms;
            } else {
                event_hold_until = due;
            }
        }
        if now_ms >= event_hold_until
            && runner.current.as_ref().is_some_and(|a| a.finished()) { if let Some(done) = runner.finish(&mut g) {
            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE finish {done}"); }
            status_line = format!("событие закончено: {done}");
            if done == "Scenario_loop1_day0_night" {

                scene::set_alpha(&mut roots, "LoginShortCut", 1.0);
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
            if done == "Scenario_loop1_day1_day" {

                g.moved = false;
                g.shortcuts_enabled = true;
                if !day1_wait_stamp {
                    tips.show_tutorial(scene::tutorial_by_id("tooltip_day2"));
                }
            }
            if done == "Scenario_loop1_day1_night" {
                tips.hide("event done");
            }
            if done == "Scenario_horror_day4_day" {


                scene::set_alpha(&mut roots, "HakkyoShortCutParent", 1.0);
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
            if done == "Scenario_loop1_day0_night_AfterLogin" {




                runner.remove_queued("Action_HaishinStart");
                g.windows.close_app("Login");
                g.windows.new_window("Bank", false);
                bank_ad = true;
                bank_t0 = None;
                bank_bgm = false;
                bank_short = false;
                tutorial_after_bank = true;
            }

            if let Some(name) = runner.take_last_ending() {
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE ending {name}"); }
                if name == "Jisatu" {


                    g.windows.clean_all();
                    settings.add_mita_end("Ending_Jisatu");
                    let _ = settings.save(&settings_path);
                    audio.enter_ending_screen().await;
                    ending_screen = Some(EndingScreenState { id: "Ending_Jisatu".into(), jisatu: true, t0: get_time(), clicked: None });
                    status_line = "концовка: Ending_Jisatu".into();
                } else {

                    enq(&mut runner, &mut ending_q, &format!("Ending_{name}"));
                }
            }
        } }

        if let Some(mut d) = drag.clone() {
            if let Some((cx, cy)) = drag_point {
                let sc = if titles.get(&d.app).is_some_and(|a| a.is2d) { 0.926 } else { 1.0 };
                g.windows.move_window(&d.app, (cx - d.x) / sc, (cy - d.y) / sc);

                if !d.moved && (cx != d.x || cy != d.y) {
                    d.moved = true;
                    if let Some((start, _)) = pill_drag_cues(&d.app) {
                        want_se.push(start.into());
                        d.guiiin = true;
                    }
                }
                d.x = cx;
                d.y = cy;
                drag = Some(d);
            } else {

                if let Some((start, release)) = pill_drag_cues(&d.app) {
                    if d.guiiin { want_stop_type.push(start.into()); }
                    if d.moved { want_se.push(release.into()); }
                }
                drag = None;
            }
        }
        if let Ok(v) = std::env::var("NEEDY_DRAG") {

            if frame == 20 { let p: Vec<&str> = v.split(',').collect(); if p.len() == 3 { g.windows.move_window(p[0], p[1].parse().unwrap_or(0.0), p[2].parse().unwrap_or(0.0)); } }
        }

        if let Some((app, e, (sx, sy), orig, is2d)) = resize.clone() {
            if let Some((cx, cy)) = drag_point {
                let sc = if is2d { 0.926 } else { 1.0 };
                g.windows.resize_window(&app, orig, e, (cx - sx) / sc, (cy - sy) / sc, is2d);
            } else {
                resize = None;
            }
        }
        if let Ok(v) = std::env::var("NEEDY_RESIZE") {

            if frame == 20 {
                let p: Vec<&str> = v.split(',').collect();
                if let (4, Some(w)) = (p.len(), g.windows.get(p[0])) {
                    let e = needy::windows::Edge { left: p[1].contains('l'), right: p[1].contains('r'), top: p[1].contains('t'), bottom: p[1].contains('b') };
                    let is2d = titles.get(p[0]).is_some_and(|a| a.is2d);
                    let orig = (w.x, w.y, w.w, w.h);
                    g.windows.resize_window(p[0], orig, e, p[2].parse().unwrap_or(0.0), p[3].parse().unwrap_or(0.0), is2d);
                }
            }
        }




        {



            let point = hover_point;
            if let Some(h) = hits.iter().find(|h| h.app == "TextEditor").filter(|_| !completed_after_out) {
                kakusinikuru_snap(&mut g.windows, h.rect, point, topmost_hover.is_some());
            }
        }


        let day_now = g.status.get(StatusType::DayIndex);
        if autosave_needed(day_now, last_saved_day) || is_key_pressed(KeyCode::F5) {
            g.desktop_history.jine.clone_from(&jine_msgs);
            g.desktop_history.tweets.clone_from(&timeline.tweets);
        }
        if autosave_needed(day_now, last_saved_day) {
            match boot_slots.save_day(&g, boot_slot, day_now as u32) {
                Ok(()) => last_saved_day = day_now,
                Err(e) => status_line = format!("ошибка автосохранения Data{boot_slot}_Day{day_now}: {e}"),
            }
        }
        if is_key_pressed(KeyCode::F5) {
            status_line = match needy::save::save_to(&g, std::path::Path::new("save.json")) { Ok(_) => "сохранено (save.json)".into(), Err(e) => format!("ошибка: {e}") };
        }
        if is_key_pressed(KeyCode::F9) {
            status_line = match needy::save::load_from(std::path::Path::new("save.json")) {
                Ok(n) => {
                    g = n; runner = Runner::new(); fx_drain_gate = None; horror_water = false;
                    reset_wrist!(g);
                    last_saved_day = g.status.get(StatusType::DayIndex);
                    jine_msgs.clear(); jine_births.clear(); jine_opts.clear(); jine_part = None; jine_scroll = 0.0;
                    tekitou = needy::jine::Tekitouhenji::new();
                    restore_history(&mut g, &mut jine_msgs, &mut jine_births, &mut jine_part, &mut timeline);
                    timeline.restore_posts(g.status.get(StatusType::DayIndex), &krep_t, &mut roll);
                    poke_state.clear(); poke_feeds.clear(); poke_fresh.clear();
                    jine_shown = None; jine_since = now_ms; jine_len = 0;
                    live_s = None; live_comments.clear();
                    fx_queue.clear(); daypass = None; yearspass = None;
                    last_day = -1; last_part = -1;
                    shader_active.clear(); shader_tween = None; shader_w = 0.0; shader_fade_out = false;
                    just_loaded = true;
                    "загружено".into()
                }
                Err(e) => format!("ошибка: {e}"),
            }
        }


        let poem_noise = draw_poem(&mut poem_show, &mut poem_queue, &mut poem_morning_pending, &mut fx_queue, &mut event_hold_until, &mut want_se, &tex, now_ms, k);


        if click_se { want_se.push("SE_poko".into()); }
        for snd in g.windows.take_sounds().into_iter().chain(g.notifications.take_sounds()) { want_se.push(snd.to_string()); }

        if !bgm_cycle.is_empty() && get_time() >= bgm_next_at {
            want_bgm = Some((bgm_cycle.remove(0), true));
            bgm_next_at = get_time() + 1.0;
        }
        if want_stop_all { audio.stop_all(); want_stop_all = false; }
        if want_stop { audio.stop(); want_stop = false; }
        for id in std::mem::take(&mut want_stop_type) { audio.stop_by_type(&id); }
        if let Some((b, lp)) = want_bgm.take() { audio.bgm(&b, lp).await; }
        for id in std::mem::take(&mut want_se) { audio.se(&id).await; }
        for id in std::mem::take(&mut want_se_looped) { audio.se_looped(&id, true).await; }

        if let Some((cx, cy)) = click {

            let on_taskbar = shell_overlay((cx, cy)) || taskbar_hit_at(&hits, (cx, cy));
            if on_taskbar || win_rects.iter().all(|(_, r, _)| !(cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)) {
                let inside = |h: &&scene::Hit| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h;
                let hit = if on_taskbar && taskbar_locked {
                    None
                } else if on_taskbar {
                    hits.iter().rev().find(|h| h.on_taskbar && inside(h) && (g.shortcuts_enabled || h.app == "Login" || h.app == "@start"))
                } else {

                    hits.iter().rev().find(|h| inside(h) && (g.shortcuts_enabled || h.app == "Login"))
                };
                if let Some(h) = hit {
                    let app = h.app.clone();
                    last_click = format!("{} → {}", h.name, app);
                    let was_open = start_open;
                    start_open = app == "@start" && !start_open;
                    if app == "@newgame" {
                        fx_drain_gate = None;
                        horror_water = false;
                        horror_water_at = None;

                        audio.stop();
                        audio.se("SE_command_execute").await;
                        g = Game::new();
                        runner = Runner::new();
                        reset_wrist!(g);
                        ending_q.clear();
                        playback = None;
                        needy = None;
                        needy_prompt = None;
                        live_s = None;
                        timeline = needy::poketter::Timeline::default();
                        jine_msgs.clear(); jine_births.clear();
                        jine_opts.clear();
                        tekitou = needy::jine::Tekitouhenji::new();
                        poke_state.clear();
                        poke_feeds.clear();
                        poke_fresh.clear();
                        daypass = None;
                        last_day = -1;
                        last_part = -1;
                        last_saved_day = -1;
                        result_view.clear();
                        result_posts = Default::default();
                        shader_active.clear();
                        shader_tween = None;
                        shader_w = 0.0;
                        shader_fade_out = false;
                        status_line = "новая игра".into();
                    } else if app == "Pills" {

                        if needy::yakujo::pills_available(&g.neta) {
                            let yami = g.status.get(StatusType::Yami);
                            for (a, need) in [("PillDypass", 0), ("PillPuron", 20), ("PillHipron", 40), ("PillHappa", 60), ("PillPsyche", 80)] {
                                if yami >= need { g.windows.new_window(a, false); }
                            }
                        } else {
                            status_line = "Pills: недоступно (Angel 5)".into();
                            toast = Some(("Таблетки: нужен другой финал (Angel 5)".into(), get_time()));
                        }
                    } else if app == "NetaChoose" && !g.neta_choose_enabled() {


                        let reason = if g.flags.kyuusi_count > 0 {
                            "стрим: перерыв"
                        } else if !g.shortcuts_enabled {
                            "стрим: сначала нажмите уведомление «дальше»"
                        } else {
                            "стрим: только ночью"
                        };
                        status_line = reason.into();
                        toast = Some((reason.into(), get_time()));
                    } else if app != "@start" && scene::shortcut_openable(&app, g.flags.ending_completed || settings.all_endings_seen()) {
                        g.windows.new_window(&app, false);
                    } else if app != "@start" {
                        let reason = format!("{}: ещё не открыто", scene::app_title(&app).unwrap_or_else(|| app.clone()));
                        status_line = reason.clone();
                        toast = Some((reason, get_time()));
                    }
                    if start_open != was_open {
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        for it in &list { if let Kind::Image { sprite: Some(sp), .. } = &it.kind { ensure_tex(&mut tex, &sp.png).await; } }
                    }
                }
            }
        }
        if let Some(app) = auto_open.take() { g.windows.new_window(&app, false); }
        frame += 1;
        if std::env::var("NEEDY_FRAME_LOG").is_ok() && frame % 30 == 0 {
            let now = get_time();
            eprintln!("FRAME_LOG f={frame} dt={:.1}ms clip={ame_clip} shader={shader_active:?}", (now - frame_t0) * 1000.0 / 30.0);
            frame_t0 = now;
        }
        if is_key_pressed(KeyCode::Escape) && !mv_shown { break; }
        let hud = format!("DAY {} part {} | followers {} stress {} love {} yami {}", g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart), g.status.get(StatusType::Follower), g.status.get(StatusType::Stress), g.status.get(StatusType::Love), g.status.get(StatusType::Yami));
        if panel_flipped { set_camera(&camera_for_rt(sw, sh, view, rt.clone())); }
        if horror_water && !water_frames.is_empty() {
            let sprite = water_frames[(anim_tick / 4) as usize % water_frames.len()].clone();
            ensure_tex(&mut tex, &sprite.png).await;
            let item = scene::Item {
                path: "EndingCover/water".into(),
                rect: SRect { x: -shell_extra, y: 0.0, w: CANVAS_W + 2.0 * shell_extra, h: CANVAS_H },
                alpha: 1.0,
                kind: Kind::Image { sprite: Some(sprite), color: [1.0, 1.0, 1.0, 0.7176471], sliced: false },
            };
            draw_items(&[item], &tex, k);
        }
        let daypass_noise = draw_calendar(&mut daypass, &mut yearspass, &mut horror_bakes, &mut g, &tex, &mut want_se, frame, k);
        if std::env::var("NEEDY_TRACE").is_ok() && frame % 30 == 0 {
            let dp = daypass.map(|(_, d, p, t0, _)| { let t = get_time() as f32 - t0; (d, p, t, needy::daypass::frame(d - 1, d, p, t).alpha) });
            eprintln!("TRACE f={frame} t={real_now:.1} day={} part={} alpha={:?} lvl={} daypass={dp:?} bank={} shader={:?} cur={:?} wins={:?} jine={} tl={} fx={} notif={}",
                g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart),
                g.flags.alpha, g.flags.alpha_level, g.windows.is_app_open("Bank"), shader_active,
                runner.current.as_ref().map(|a| (a.event.clone(), a.dialogue.as_ref().map(|d| d.len()))),
                g.windows.list().iter().map(|w| w.app.clone()).collect::<Vec<_>>(),
                jine_msgs.len(), timeline.tweets.len(), fx_queue.len(), g.notifications.len());
        }
        jine_opts = opts_now;
        jine_input = input_now;

        if g.windows.is_app_open("TextEditor") && !settings.has_image("auto_ending") { img_new.push("auto_ending".into()); }
        img_new.append(&mut timeline.new_images);
        if !img_new.is_empty() {
            let before = settings.image_history.len();

            let known = scene::picture_list();
            for i in img_new.drain(..) { if known.iter().any(|(_, f)| *f == i) { settings.add_image(&i); } }
            if settings.image_history.len() != before { let _ = settings.save(&settings_path); }
        }



        if let Some(v) = video.as_mut() {
            let (width, height) = (v.w as u32, v.h as u32);
            if let Some(f) = v.frame(get_time()) {
                video_tex.update_from_bytes(width, height, f);
                if video_inside && mv_started.is_none() {
                    let now = get_time();
                    mv_started = Some(now);
                    v.started = now;
                }
            }
            let (cw, ch) = (CANVAS_W * k, CANVAS_H * k);
            let sc = if video_inside { (cw / v.w as f32).min(ch / v.h as f32) } else { cw / v.w as f32 };
            draw_texture_ex(&video_tex, (cw - v.w as f32 * sc) / 2.0, (ch - v.h as f32 * sc) / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(v.w as f32 * sc, v.h as f32 * sc)), ..Default::default() });
        }
        if video.is_none() && video_tex.width() > 1.0 { video_tex = Texture2D::empty(); }
        #[cfg(target_os = "android")]
        if !video_inside || video.is_none() { movie_music = None; }
        if let Some(tw) = shader_tween {
            let (v, done) = tw.sample(get_time());
            shader_w = v;
            if done {
                shader_tween = None;
                if shader_fade_out { shader_active.clear(); }
                shader_fade_out = false;
            }
        }
        let audio_fx = if live_paused {
            needy::audio::AudioFx { pitch: 0.8, lowpass_cutoff: 1200.0, lowpass_q: 1.0, ..Default::default() }
        } else if wrist_red_since.is_some() && wrist_fade_since.is_none() {
            needy::audio::shader_fx(Some("WristCut"), 1.0)
        } else {
            needy::audio::shader_fx(shader_active.last().copied(), shader_w)
        };
        audio.set_shader_fx(audio_fx);


        composite(&post_fx, [&rt, post_rt2.as_ref().unwrap()], (sw, sh), &shader_active, shader_w, daypass_noise, poem_noise);

        if let Some(f) = &viewer { draw_viewer(&tex, f); }



        {
            draw_letterbox(Viewport { ox: if ADAPTIVE { 0.0 } else { view.ox }, ..view });
            let pt = cursor_at.unwrap_or_else(|| { let (mx, my) = mouse_position(); view.to_canvas(mx, my) });
            let edge = resize.as_ref().map(|r| r.1).or_else(|| edge_at(&hits, pt.0, pt.1).map(|(_, e, _)| e));
            let inside = |r: SRect| pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= r.y && pt.1 <= r.y + r.h;

            let over_clickable = if taskbar_locked && shell_overlay(pt) {
                false
            } else if task_hits.iter().any(|(_, r)| inside(*r)) {
                task_buttons_enabled && !start_open
            } else if taskbar_hit_at(&hits, pt) {
                true
            } else if shell_overlay(pt) || start_open {
                false
            } else if win_rects.iter().any(|(_, r, _)| inside(*r)) {
                win_hits.iter().rev().find(|(r, _)| inside(*r)).is_some_and(|(_, hs)| hs.iter().any(|h| inside(h.rect)))
            } else {
                hits.iter().any(|h| inside(h.rect))
            };
            let denied = live_s.as_ref().is_some_and(|s| s.uncontrollable || s.is_start_read || s.is_oiwai);


            let busy = runner.current.is_some() || !runner.queued().is_empty() || !fx_queue.is_empty() || event_hold_until > now_ms;
            let waiting = cursor_waiting(g.executing_action.is_some(), busy);
            let kind = cursor::pick(cursor::Hover { over_clickable, edge, waiting, denied });
            if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} edge={edge:?} click={over_clickable} exec={:?} busy={busy} denied={denied}", g.executing_action); }
            draw_cursor(&cursor_tex, kind, view.to_screen(pt.0, pt.1));
        }

        let mut toast_expired = false;
        if let Some((msg, t0)) = &toast {
            let age = get_time() - t0;
            if age < 2.5 {
                let alpha = (1.0 - (age / 2.5) as f32).clamp(0.0, 1.0);
                let size = 24.0 * k;
                let w = FONT.with(|f| measure_advance(msg, f.borrow().as_ref(), size));
                let pad = 16.0 * k;
                let x = view.ox + (CANVAS_W * k - (w + pad * 2.0)) / 2.0;
                let y = view.oy + 110.0 * k;
                draw_rectangle(x, y, w + pad * 2.0, size + pad, Color::new(0.16, 0.12, 0.22, 0.88 * alpha));
                text(msg, x + pad, y + size, size, Color::new(1.0, 0.96, 0.82, alpha));
            } else {
                toast_expired = true;
            }
        }
        if toast_expired {
            toast = None;
        }

        if show_hud {
            text(&hud, view.ox + 8.0, view.oy + 18.0, 16.0, RED);
            text(&status_line, view.ox + 8.0, view.oy + 38.0, 16.0, RED);
            if !last_click.is_empty() { text(&last_click, view.ox + 8.0, view.oy + 58.0, 14.0, RED); }
        }



        if g.windows.events != win_events {
            if tutorial_at_start { tips.hide_tutorial("window opened"); }
            win_events = g.windows.events;
        }
        if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
        finish_frame(&mut tex, &audio, clips.len());
        next_frame().await;
    }


    FONT.with(|c| { if let Some(f) = c.borrow_mut().take() { std::mem::forget(f); } });
    FONTS.with(|m| { for (_, f) in m.borrow_mut().drain() { std::mem::forget(f); } });
    FALLBACK_FONT.with(|c| { if let Some(f) = c.borrow_mut().take() { std::mem::forget(f); } });
    EMOJI_TEX.with(|c| { if let Some(t) = c.borrow_mut().take() { std::mem::forget(t); } });
    #[cfg(target_os = "android")]
    std::process::exit(0);
}
