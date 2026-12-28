use crate::status::StatusManager;
use crate::webcam::{self, Action};
use serde_json::Value;
use std::collections::HashMap;

pub mod after_sine;

const JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/action_events.json"));
const EVENT_OPS: &str = include_str!(concat!(env!("OUT_DIR"), "/data/event_ops.json"));

#[derive(Debug, Clone, PartialEq)]
pub enum DrainKind {
    Notifications,
    Tweets,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fx {
    AfterSine(after_sine::Step),
    ShootTweets,
    Drain(DrainKind),
    BranchState(Value),
    RandomizeAme,
    NotifyTime(i32),
    Se(String),

    Stop(String),

    StopAll,

    Anim(String),

    AnimBase(String),
    Bgm(String),

    Window(String),

    Close(String),

    Clean {
        all: bool,
    },

    Tweet(String),

    Shader {
        op: String,
        kind: String,
        weight: f32,
        dur: f32,
        ease: String,
        cond: Option<String>,
    },

    Video(String),

    Time(i32),

    SeaReturn {
        train: &'static str,
        bgm: Option<&'static str>,
    },

    Morning,
}

pub(crate) fn wait_ms(arg: &str) -> u32 {
    let a = arg.replace(' ', "");
    let (name, mul) = match a.split_once('*') {
        Some((n, m)) => (n.to_string(), m.parse::<f32>().unwrap_or(1.0)),
        None => (a.clone(), 1.0),
    };
    let base = match name.as_str() {
        "Constants.FAST" => 1100.0,
        "Constants.MIDDLE" => 2200.0,
        "Constants.SLOW" => 4400.0,
        n => n.parse::<f32>().unwrap_or(0.0),
    };
    (base * mul) as u32
}

pub const DEPARTURE_MS: u32 = 2_000;
pub const TRAIN_MS: u32 = 13_000;
pub const SEA_TRIP_MS: u32 = DEPARTURE_MS + TRAIN_MS;

fn departure_effects(train: &str, clip: String) -> [(u32, Fx); 6] {
    [
        (0, Fx::Se("SE_Odekake_zazaza".into())),
        (0, Fx::Anim(clip)),
        (DEPARTURE_MS, Fx::Close("Webcam".into())),
        (DEPARTURE_MS, Fx::Close("GoOut".into())),
        (DEPARTURE_MS, Fx::Window(train.into())),
        (DEPARTURE_MS, Fx::Bgm("BGM_Train".into())),
    ]
}

pub(crate) fn sea_trip(st: &StatusManager, horror: bool, ginga: bool) -> Vec<(u32, Fx)> {
    use crate::status::StatusType::*;
    let train = crate::goout::train_app(if ginga { "OdekakeGinga" } else { "" }, st.get(DayPart));
    let departure = webcam::action_clip(Action::GoOut, st.get(Yami), st.get(Love), horror);
    let bgm = (!ginga).then(|| crate::goout::mainloop_after_goout(st.get(DayIndex), st.get(Follower)));
    let mut out = Vec::from(departure_effects(train, departure));
    out.push((SEA_TRIP_MS, Fx::SeaReturn { train, bgm }));
    out
}

fn odekake_effects(cmd_id: &str, st: &StatusManager, horror: bool) -> Vec<(u32, Fx)> {
    use crate::status::StatusType;
    let (yami, love) = (st.get(StatusType::Yami), st.get(StatusType::Love));
    let part = st.get(StatusType::DayPart);
    let train = crate::goout::train_app(cmd_id, part);
    let mut out = Vec::new();
    if !action_skips_watch_sp(cmd_id) {
        out.push((0, Fx::Anim(webcam::action_clip(Action::WatchSp, yami, love, horror))));
    }
    if cmd_id == "OdekakeZikka" {
        out.push((0, Fx::Bgm("BGM_event_emo".into())));
    }
    out.extend(departure_effects(
        train,
        webcam::action_clip(Action::GoOut, yami, love, horror),
    ));
    out.push((SEA_TRIP_MS, Fx::Stop("BGM_Train".into())));
    out.push((SEA_TRIP_MS, Fx::Close(train.into())));
    if cmd_id == "OdekakeGinga" {
        out.push((SEA_TRIP_MS, Fx::Bgm("BGM_ending_ginga".into())));
        out.push((SEA_TRIP_MS, Fx::Window("LiveDark".into())));
    } else {
        out.push((
            SEA_TRIP_MS,
            Fx::Bgm(
                crate::goout::mainloop_after_goout(st.get(StatusType::DayIndex), st.get(StatusType::Follower)).into(),
            ),
        ));
        out.push((SEA_TRIP_MS, Fx::Window("Webcam".into())));
    }
    out
}

pub fn action_skips_watch_sp(id: &str) -> bool {
    matches!(
        id,
        "Needy"
            | "Inran"
            | "EntameGame"
            | "PlayMakeLove"
            | "PlayKimeLove"
            | "PlayIchatukuTalk"
            | "InternetYoutube"
            | "Internet2chY12"
            | "Internet2chY3"
            | "Internet2chY45"
            | "InternetDeai2"
            | "InternetPoketterF0Y12"
            | "InternetPoketterF0Y3"
            | "InternetPoketterF0Y45"
            | "InternetPoketterF1Y12"
            | "InternetPoketterF1Y3"
            | "InternetPoketterF1Y45"
            | "InternetPoketterPoem"
    ) || id.starts_with("SleepTo")
        || (id.starts_with("Odekake") && !matches!(id, "OdekakeZikka" | "OdekakeGinga"))
        || id == "HaishinStart"
}

pub fn effects(cmd_id: &str, st: &StatusManager, horror: bool, _roll: &mut dyn FnMut(u32) -> u32) -> Vec<(u32, Fx)> {
    if cmd_id.starts_with("Odekake") {
        return odekake_effects(cmd_id, st, horror);
    }
    let all: HashMap<String, Value> = serde_json::from_str(JSON).expect("data/action_events.json");
    let Some(ops) = all.get(&format!("Action_{cmd_id}")).and_then(Value::as_array) else {
        return vec![];
    };
    let (yami, love) = (
        st.get(crate::status::StatusType::Yami),
        st.get(crate::status::StatusType::Love),
    );
    let mut t = 0u32;
    let mut out = vec![];

    if !action_skips_watch_sp(cmd_id) {
        out.push((0, Fx::Anim(webcam::action_clip(Action::WatchSp, yami, love, horror))));
    }
    for o in ops {
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        match s("op") {
            "se" => out.push((t, Fx::Se(s("id").into()))),
            "stop" => out.push((t, Fx::Stop(s("id").into()))),
            "stopall" => out.push((t, Fx::StopAll)),
            "bgm" => out.push((t, Fx::Bgm(s("id").into()))),
            "wait" => {
                t += wait_ms(s("arg"));
                if cmd_id == "InternetPoketterF0Y3" && s("arg") == "Constants.MIDDLE" {
                    out.push((t, Fx::Window("EgosaResult".into())));
                }
            }

            "yusayusa" => {
                if cmd_id == "PlayKimeLove" {
                    for (at, fx) in shader_ops("Action_PlayKimeLove") {
                        if let Fx::Shader { op, dur, .. } = fx {
                            if op == "tween" {
                                t = t.max(at + (dur * 1000.0) as u32);
                            }
                        }
                    }
                }
                heart_beats(&mut out, t);
                t += 3200;
            }
            "webcam" if s("fn") == "RandomizeAmeAnimation" => out.push((t, Fx::RandomizeAme)),
            "webcam" => {
                let (clip, base) = match s("fn") {
                    "Gaming" => (Some(webcam::action_clip(Action::Gaming, yami, love, horror)), false),
                    "Movie" => (Some(webcam::action_clip(Action::Movie, yami, love, horror)), false),
                    "GoOut" => (Some(webcam::action_clip(Action::GoOut, yami, love, horror)), false),
                    "PlayAnim" | "SetBaseAnim" => {
                        let a = s("arg").trim_matches('"');

                        let clip = match a.rsplit_once("PlatformDiffAnimationKey.").map(|(_, k)| k) {
                            Some("DAYPASS") => Some("stream_ame_drag_b".to_string()),
                            Some("HAPPA") => Some("stream_ame_drag_d".to_string()),
                            Some("HIPURON") => Some("stream_ame_drag_c".to_string()),
                            Some("PSYCHE") => Some("stream_ame_drag_g".to_string()),
                            Some("PURON") => Some("stream_ame_drag_a".to_string()),
                            Some(_) => None,
                            None => a.starts_with("stream_").then(|| a.to_string()),
                        };
                        (clip, s("fn") == "SetBaseAnim")
                    }
                    _ => (None, false),
                };
                if let Some(c) = clip {
                    out.push((t, if base { Fx::AnimBase(c) } else { Fx::Anim(c) }));
                }
            }
            _ => {}
        }
    }
    if cmd_id == "Needy" {
        heart_beats(&mut out, 6000);
    }
    out
}

fn heart_beats(out: &mut Vec<(u32, Fx)>, t: u32) {
    for k in 0..8u32 {
        out.push((t + k * 400, Fx::Anim("stream_ame_h_heart".into())));
        out.push((t + 200 + k * 400, Fx::Se("SE_piyo".into())));
    }
}

pub fn duration_ms(class: &str, _st: &StatusManager, _horror: bool) -> u32 {
    if class == "Needy" {
        return 16000;
    }
    if class.starts_with("Odekake") {
        return SEA_TRIP_MS;
    }
    let all: HashMap<String, Value> = serde_json::from_str(JSON).expect("data/action_events.json");
    let Some(ops) = all.get(&format!("Action_{class}")).and_then(Value::as_array) else {
        return 0;
    };
    let mut t = 0u32;
    for o in ops {
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        match s("op") {
            "wait" => t += wait_ms(s("arg")),
            "yusayusa" => t += 3200,
            _ => {}
        }
    }

    for (_, f) in shader_ops(&format!("Action_{class}")) {
        if let Fx::Shader { op, dur, .. } = f {
            if op == "tween" {
                t += (dur * 1000.0) as u32;
            }
        }
    }
    for (ms, f) in video_ops(&format!("Action_{class}")) {
        if matches!(f, Fx::Video(_)) {
            t = t.max(ms);
        }
    }
    t
}

pub(crate) fn event_cond_ok(cond: &str, st: &StatusManager, horror: bool) -> bool {
    cond.split("&&").all(|piece| {
        let piece = piece.trim();
        if piece == "isHorror" {
            return horror;
        }
        let Some(rest) = piece.strip_prefix("stat:") else {
            return false;
        };
        let Some(pos) = rest.find(|c: char| matches!(c, '=' | '!' | '>' | '<')) else {
            return false;
        };
        let expr = &rest[pos..];
        let oplen = expr.chars().take_while(|c| matches!(c, '=' | '!' | '>' | '<')).count();
        let op = &expr[..oplen];
        let Ok(v) = expr[oplen..].trim().parse::<i32>() else {
            return false;
        };
        let Some(ty) = crate::status::StatusType::from_name(rest[..pos].trim()) else {
            return false;
        };
        let cur = st.get(ty);
        match op {
            "==" => cur == v,
            "!=" => cur != v,
            ">=" => cur >= v,
            "<=" => cur <= v,
            ">" => cur > v,
            "<" => cur < v,
            _ => false,
        }
    })
}

fn ops_to_fx(ops: &[Value], st: &StatusManager, horror: bool) -> Vec<(u32, Fx)> {
    let (yami, love) = (
        st.get(crate::status::StatusType::Yami),
        st.get(crate::status::StatusType::Love),
    );
    let mut t = 0u32;
    let mut out = vec![];
    for o in ops {
        let a = o.as_array().cloned().unwrap_or_default();
        let k = a.first().and_then(Value::as_str).unwrap_or("");
        let v = a.get(1).and_then(Value::as_str).unwrap_or("");

        let cond = if matches!(k, "stat" | "statmax") {
            a.get(3)
        } else {
            a.get(2)
        }
        .and_then(Value::as_str);
        let live = cond.is_none_or(|c| event_cond_ok(c, st, horror));
        match k {
            "jine" => t += 1250,
            "wait" => {
                if live {
                    t += wait_ms(v);
                }
            }
            "window" if live => out.push((t, Fx::Window(v.into()))),
            "close" if live => out.push((t, Fx::Close(v.into()))),
            "clean" if live => out.push((t, Fx::Clean { all: v == "CleanAll" })),
            "tweet" if live => out.push((t, Fx::Tweet(v.into()))),
            "anim" if live => out.push((t, Fx::Anim(v.into()))),
            "anim_base" if live => out.push((t, Fx::AnimBase(v.into()))),
            "se" if live => out.push((t, Fx::Se(v.into()))),
            "stop" if live => out.push((t, Fx::Stop(v.into()))),
            "stopall" if live => out.push((t, Fx::StopAll)),
            "bgm" if live => out.push((t, Fx::Bgm(v.into()))),

            "time" if live => out.push((t, Fx::Time(a.get(1).and_then(Value::as_i64).unwrap_or(1) as i32))),
            "morning" if live => out.push((t, Fx::Morning)),

            "webcam" if live && v == "GoOut" => {
                out.push((t, Fx::Anim(webcam::action_clip(Action::GoOut, yami, love, horror))))
            }
            _ => {}
        }
    }
    out
}

pub(crate) fn wishlist_post(event: &str) -> Option<&'static str> {
    match event {
        "Event_Wishlist_day2_1" => Some("Event_Wishlist_Tweet001"),
        "Event_Wishlist_day2_2" => Some("Event_Wishlist_Tweet002"),
        _ => None,
    }
}

fn event_ops(event: &str) -> Option<&'static Vec<Value>> {
    static OPS: std::sync::OnceLock<HashMap<String, Value>> = std::sync::OnceLock::new();
    OPS.get_or_init(|| serde_json::from_str(EVENT_OPS).expect("data/event_ops.json"))
        .get(event)
        .and_then(Value::as_array)
}

pub(crate) fn closing_stress(event: &str) -> Option<i32> {
    if !event.starts_with("Event_") {
        return None;
    }
    let ops = event_ops(event)?;
    let last = ops.last()?.as_array()?;
    if last.len() != 3 || last[0] != "stat" || last[1] != "Stress" {
        return None;
    }
    if !ops.iter().any(|op| op[0] == "jine") || ops.iter().filter(|op| op[0] == "stat").count() != 1 {
        return None;
    }
    i32::try_from(last[2].as_i64()?).ok()
}

pub const HAKKYO_RAMP_MS: u32 = 1200;

pub fn event_effects(event: &str, st: &StatusManager, horror: bool) -> Vec<(u32, Fx)> {
    if event == after_sine::EVENT {
        return after_sine::effects();
    }
    if event == crate::mail::crash_mail_submit() || matches!(event, "Scenario_Yachin" | "Event_DateHolic") {
        return vec![];
    }
    let Some(ops) = event_ops(event) else { return vec![] };
    let mut fx = ops_to_fx(ops, st, horror);
    if event == "Scenario_horror_day4_day_hakkyoed" {
        if let Some(i) = fx.iter().position(|(_, cue)| matches!(cue, Fx::Bgm(_))) {
            for (at, _) in &mut fx[i..] {
                *at += HAKKYO_RAMP_MS;
            }
            fx.insert(i, (HAKKYO_RAMP_MS, Fx::Stop("BGM_chime".into())));
        }
    }
    if event == "Scenario_horror_day2_day" {
        use crate::status::StatusType::{Love, Yami};
        let clip = webcam::action_clip(Action::WatchSp, st.get(Yami), st.get(Love), horror);
        fx.insert(fx.partition_point(|(at, _)| *at == 0), (0, Fx::Anim(clip)));
        if let Some((at, _)) = fx.last() {
            fx.push((*at + 6 * wait_ms("Constants.SLOW"), Fx::Drain(DrainKind::Tweets)));
        }
    }
    if let Some(id) = wishlist_post(event) {
        fx.retain(|(_, cue)| !matches!(cue, Fx::Tweet(name) if name == id));
    }
    if event == "Event_Rentan_Comeback" {
        fx.retain(|(_, cue)| !matches!(cue, Fx::Window(app) if app == "Webcam"));
    }
    if matches!(event, "Event_Okiru_Afternoon" | "Event_Okiru_Night") {
        fx.retain(|(_, cue)| !matches!(cue, Fx::Time(_)));
    }
    fx
}

pub fn has_tweet_pause(event: &str) -> bool {
    matches!(
        event,
        "Event_hukkatu" | "Event_jinsei0" | "Event_jinsei1" | "Event_jinsei2" | "Event_jinsei3" | "Event_jinsei4"
    )
}

pub fn event_duration_ms(event: &str, st: &StatusManager, horror: bool) -> u32 {
    if event == after_sine::EVENT {
        return after_sine::DURATION;
    }
    if has_tweet_pause(event) {
        return 4400;
    }
    let Some(ops) = event_ops(event) else { return 0 };
    let mut t = 0u32;
    for o in ops {
        let a = o.as_array().cloned().unwrap_or_default();
        let k = a.first().and_then(Value::as_str).unwrap_or("");
        let v = a.get(1).and_then(Value::as_str).unwrap_or("");
        let cond = if matches!(k, "stat" | "statmax") {
            a.get(3)
        } else {
            a.get(2)
        }
        .and_then(Value::as_str);
        let live = cond.is_none_or(|c| event_cond_ok(c, st, horror));
        match k {
            "jine" => t += 1250,
            "wait" if live => t += wait_ms(v),
            _ => {}
        }
    }
    if event == "Scenario_horror_day2_day" {
        t += 6 * wait_ms("Constants.SLOW") + 2 * wait_ms("Constants.MIDDLE");
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_action_plays_sound_anim_and_stops_after_slow() {
        let st = StatusManager::new();
        let mut roll = |_| 0;
        let fx = effects("EntameGame", &st, false, &mut roll);
        assert_eq!(fx.len(), 3);
        assert!(shader_ops("Action_EntameGame").is_empty());
        assert_eq!(fx[0], (0, Fx::Se("SE_gamePlay".into())));
        assert!(
            matches!(&fx[1], (0, Fx::Anim(c)) if c.starts_with("stream_ame_game")),
            "{fx:?}"
        );
        assert_eq!(fx[2], (4400, Fx::Stop("SE_gamePlay".into())));
    }

    #[test]
    fn dinder_randomizes_only_when_the_final_cue_runs() {
        let st = StatusManager::new();
        for _ in 0..2 {
            let fx = effects("InternetDeai2", &st, false, &mut |_| panic!("premature webcam roll"));
            assert_eq!(
                fx,
                [
                    (0, Fx::Anim("stream_ame_out_a".into())),
                    (2200, Fx::Se("SE_zugyaaaann".into())),
                    (3300, Fx::RandomizeAme),
                ]
            );
        }
        assert_eq!(duration_ms("InternetDeai2", &st, false), 3300);
    }

    #[test]
    fn internet_search_clips_and_egosa_window_match_action_delays() {
        let st = StatusManager::new();
        for (id, private, duration) in [
            ("Internet2chY12", false, 4400),
            ("Internet2chY3", false, 4400),
            ("Internet2chY45", false, 4400),
            ("InternetPoketterF0Y12", false, 2200),
            ("InternetPoketterF0Y3", false, 15400),
            ("InternetPoketterF0Y45", true, 2200),
            ("InternetPoketterF1Y12", false, 2200),
            ("InternetPoketterF1Y3", true, 2200),
            ("InternetPoketterF1Y45", true, 2200),
            ("InternetPoketterPoem", false, 2200),
        ] {
            let clip = if private {
                "stream_ame_egosearching_ura"
            } else {
                "stream_ame_egosearching"
            };
            let mut expected = vec![(0, Fx::Anim(clip.into()))];
            if id == "InternetPoketterF0Y3" {
                expected.push((2200, Fx::Window("EgosaResult".into())));
            }
            assert_eq!(effects(id, &st, false, &mut |_| unreachable!()), expected, "{id}");
            assert_eq!(duration_ms(id, &st, false), duration, "{id}");
        }
    }

    #[test]
    fn youtube_starts_sound_and_movie_without_a_game_stop() {
        let mut st = StatusManager::new();
        st.set(crate::status::StatusType::Love, 80);
        st.set(crate::status::StatusType::Yami, 80);
        assert_eq!(
            effects("InternetYoutube", &st, false, &mut |_| unreachable!()),
            [
                (0, Fx::Se("SE_gosogoso".into())),
                (0, Fx::Anim("stream_ame_movie_g".into())),
            ]
        );
    }

    #[test]
    fn limit_sleep_fades_after_middle_and_resets_at_action_end() {
        use crate::status::StatusType::{Love, Yami};
        let st = StatusManager::new();
        let clip = webcam::action_clip(Action::GoOut, st.get(Yami), st.get(Love), false);
        assert_eq!(
            effects("SleepToTomorrow3", &st, false, &mut |_| 0),
            vec![(0, Fx::Anim(clip))]
        );
        let end = duration_ms("SleepToTomorrow3", &st, false);
        assert_eq!(end, 4400);
        let shaders = shader_ops("Action_SleepToTomorrow3");
        assert!(
            matches!(shaders.as_slice(), [
            (2200, Fx::Shader { op, weight, .. }),
            (at, Fx::Shader { op: reset, .. }),
        ] if op == "anmaku" && *weight == 1.0 && *at == end && reset == "reset"),
            "{shaders:?}"
        );
    }

    #[test]
    fn pill_actions_use_platform_diff_animation_names() {
        let st = StatusManager::new();
        let mut roll = |_| 0;
        let anims: Vec<String> = effects("OkusuriPuronOverdoseY3", &st, false, &mut roll)
            .into_iter()
            .filter_map(|(_, f)| match f {
                Fx::Anim(c) => Some(c),
                _ => None,
            })
            .collect();
        assert!(anims.contains(&"stream_ame_drag_a".to_string()), "{anims:?}");
        let known = crate::anim::load();
        for n in [
            "stream_ame_drag_a",
            "stream_ame_drag_b",
            "stream_ame_drag_c",
            "stream_ame_drag_d",
            "stream_ame_drag_g",
        ] {
            assert!(known.contains_key(n), "{n} нет среди клипов");
        }
    }

    #[test]
    fn tweet_only_events_hold_after_posting_once() {
        let mut game = crate::game::Game::new();
        for (event, tweet) in [
            ("Event_hukkatu", "Event_hukkatu_001"),
            ("Event_jinsei0", "Tweet287"),
            ("Event_jinsei1", "Tweet288"),
            ("Event_jinsei2", "Tweet289"),
            ("Event_jinsei3", "Tweet290"),
            ("Event_jinsei4", "Tweet291"),
        ] {
            let mut runner = crate::runner::Runner::new();
            runner.enqueue(event);
            assert!(runner.start_next_pc(&mut game).unwrap().dialogue.is_none());
            assert_eq!(
                event_effects(event, &game.status, false),
                [(0, Fx::Tweet(tweet.into()))]
            );
            assert_eq!(event_duration_ms(event, &game.status, false), 4400, "{event}");
        }
        assert_eq!(event_duration_ms("Event_jinsei5", &game.status, false), 0);
    }

    #[test]
    fn event_ops_cover_windows_tweets_and_timing() {
        let st = StatusManager::new();
        let fx = event_effects("Event_jinsei1", &st, false);
        assert_eq!(fx, vec![(0, Fx::Tweet("Tweet288".into()))]);
        let h = event_effects("Scenario_horror_day2_Afterhaisin", &st, false);
        assert!(
            h.iter().any(|(_, f)| *f == Fx::Window("EgosaResult".into()))
                && h.iter().any(|(_, f)| *f == Fx::Window("Keijiban".into()))
        );
        let keijiban_t = h.iter().find(|(_, f)| *f == Fx::Window("Keijiban".into())).unwrap().0;
        let egosa_t = h
            .iter()
            .find(|(_, f)| *f == Fx::Window("EgosaResult".into()))
            .unwrap()
            .0;
        assert!(
            keijiban_t > egosa_t,
            "Keijiban открывается позже EgosaResult: {keijiban_t} > {egosa_t}"
        );
        assert!(event_effects("Nope", &st, false).is_empty());
    }

    #[test]
    fn extracted_linear_event_ops_are_applied() {
        let st = StatusManager::new();

        let fx = event_effects("Event_MV_koukai", &st, false);
        assert_eq!(fx, vec![(3 * 1250 + 1100, Fx::Tweet("Event_PV_toukou".into()))]);

        let fx = event_effects("Scenario_trauma_bimyou", &st, false);
        assert!(
            fx.iter()
                .any(|(_, f)| *f == Fx::Tweet("Scenario_trauma_iketeru_Tweet001_ura".into())),
            "{fx:?}"
        );
        assert!(
            fx.iter()
                .any(|(_, f)| *f == Fx::Tweet("Scenario_trauma_iketeru_Tweet002_ura".into())),
            "{fx:?}"
        );
        let poketter = fx.iter().find(|(_, f)| *f == Fx::Window("Poketter".into())).unwrap().0;
        assert!(poketter >= 4400, "окно после паузы: {poketter}");
    }

    #[test]
    fn horror_day2_posts_tweets_before_poketter_window() {
        let st = StatusManager::new();
        let fx = event_effects("Scenario_horror_day2_day", &st, false);
        let pos = |needle: &Fx| fx.iter().position(|(_, f)| f == needle);
        let t1 = pos(&Fx::Tweet("Ending_KowaiInternet_Day2_Tweet001".into())).expect("tweet001");
        let t2 = pos(&Fx::Tweet("Ending_KowaiInternet_Day2_Tweet002".into())).expect("tweet002");
        let win = pos(&Fx::Window("Poketter".into())).expect("Poketter");
        let t3 = pos(&Fx::Tweet("Ending_KowaiInternet_Day2_Tweet003".into())).unwrap();
        assert!(t1 < t2 && t2 < t3 && t3 < win, "{fx:?}");
        assert!(matches!(&fx[2], (0, Fx::Anim(_))));
        assert_eq!(fx[win].0, 35200);
        assert_eq!(fx.last(), Some(&(61600, Fx::Drain(DrainKind::Tweets))));
        let event = "Scenario_horror_day2_day";
        assert_eq!(event_duration_ms(event, &st, true), 66000);
        assert!(matches!(
            shader_ops(event).as_slice(),
            [(66000, Fx::Shader { op, weight, .. })] if op == "anmaku" && *weight == 0.3
        ));
    }

    #[test]
    fn dialog_does_not_play_branch_tweets_at_start() {
        let st = StatusManager::new();
        let fx = event_effects("Event_Dialog", &st, false);
        assert!(!fx.iter().any(|(_, f)| matches!(f, Fx::Tweet(_))), "{fx:?}");

        let fx = event_effects("Scenario_jikka", &st, false);
        assert!(!fx.iter().any(|(_, f)| matches!(f, Fx::Anim(_))), "{fx:?}");
    }

    #[test]
    fn jine_ops_only_pace_and_never_duplicate_dialogue() {
        let scenarios: HashMap<String, Vec<String>> =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/scenarios.json"))).unwrap();
        let ops: HashMap<String, Value> = serde_json::from_str(EVENT_OPS).unwrap();
        let st = StatusManager::new();
        let mut n = 0;
        for (ev, list) in &ops {
            let mut jine = 0;
            for o in list.as_array().into_iter().flatten() {
                if o.get(0).and_then(Value::as_str) != Some("jine") {
                    continue;
                }
                let id = o.get(1).and_then(Value::as_str).unwrap();
                assert!(
                    scenarios.get(ev).is_some_and(|s| s.iter().any(|x| x == id)),
                    "{ev}: {id} нет в scenarios.json"
                );
                jine += 1;
            }
            if jine > 0 {
                assert!(!event_effects(ev, &st, false)
                    .iter()
                    .any(|(_, f)| matches!(f, Fx::Se(t) if t.starts_with("JINE"))));
                n += 1;
            }
        }
        assert!(n > 20, "jine-пейсинг есть у {n} событий");
    }

    #[test]
    fn horror_day3_after_sine_shifts_part_after_last_effect() {
        let st = StatusManager::new();

        let fx = event_effects("Scenario_horror_day3_day_AfterSine", &st, true);
        assert!(!fx.iter().any(|(_, cue)| matches!(cue, Fx::Time(_) | Fx::Morning)));
        assert!(fx.contains(&(5630, Fx::Close("Darkness".into()))));
        assert_eq!(event_duration_ms(after_sine::EVENT, &st, true), 5630);

        let fx = event_effects("Scenario_horror_day2_Afterhaisin", &st, true);
        assert!(fx.iter().any(|(_, f)| *f == Fx::Morning), "{fx:?}");

        assert!(event_duration_ms("Scenario_horror_day2_day", &st, true) > 30_000);
        assert_eq!(event_duration_ms("Nope", &st, true), 0);
    }

    #[test]
    fn event_cond_filters_ops_by_flags_and_stats() {
        let ops: Vec<Value> = serde_json::from_str(concat!(
            r#"[["se","SE_A","isHorror"],["window","W","stat:Stress>=10"],"#,
            r#"["tweet","T","unknown"],["wait","100","isHorror"],["window","Darkness"]]"#,
        ))
        .unwrap();
        let mut st = StatusManager::new();
        st.set(crate::status::StatusType::Stress, 10);

        assert_eq!(
            ops_to_fx(&ops, &st, false),
            vec![(0, Fx::Window("W".into())), (0, Fx::Window("Darkness".into()))]
        );

        assert_eq!(
            ops_to_fx(&ops, &st, true),
            vec![
                (0, Fx::Se("SE_A".into())),
                (0, Fx::Window("W".into())),
                (100, Fx::Window("Darkness".into()))
            ]
        );

        st.set(crate::status::StatusType::Stress, 9);
        let fx = ops_to_fx(&ops, &st, true);
        assert!(!fx.iter().any(|(_, f)| *f == Fx::Window("W".into())), "{fx:?}");
        assert!(event_cond_ok("isHorror && stat:Stress>=9", &st, true));
        assert!(!event_cond_ok("isHorror && stat:Stress>=9", &st, false));
        assert!(!event_cond_ok("stat:Bogus>=1", &st, true));
    }

    #[test]
    fn unknown_or_empty_actions_have_no_effects() {
        let st = StatusManager::new();
        let mut roll = |_| 0;
        assert!(effects("Nope", &st, false, &mut roll).is_empty());
    }

    #[test]
    fn odekake_actions_run_the_goout_sequence() {
        let mut st = StatusManager::new();
        let mut roll = |_| 0;
        st.set(crate::status::StatusType::DayPart, 0);
        let fx = effects("OdekakeAsakusa", &st, false, &mut roll);
        assert_eq!(fx[0], (0, Fx::Se("SE_Odekake_zazaza".into())));
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Window(w) if w == "Webcam")));
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train")));
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Bgm(b) if b == "BGM_Train")));
        assert!(fx.iter().any(|(_, f)| *f == Fx::Close("Webcam".into())));
        assert!(fx.iter().any(|(_, f)| *f == Fx::Close("GoOut".into())));
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Close(t) if t == "Train")));

        assert!(fx
            .iter()
            .any(|(t, f)| *t == 15000 && matches!(f, Fx::Window(w) if w == "Webcam")));

        st.set(crate::status::StatusType::DayPart, 1);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll)
            .iter()
            .any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train_twilight")));
        st.set(crate::status::StatusType::DayPart, 2);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll)
            .iter()
            .any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train_night")));

        st.set(crate::status::StatusType::Follower, 100_000);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll)
            .iter()
            .any(|(t, f)| *t == 15000 && *f == Fx::Bgm("BGM_mainloop_yami".into())));
        st.set(crate::status::StatusType::DayIndex, 21);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll)
            .iter()
            .any(|(t, f)| *t == 15000 && *f == Fx::Bgm("BGM_mainloop_shuban".into())));
        st.set(crate::status::StatusType::DayIndex, 1);
        st.set(crate::status::StatusType::Follower, 1);

        assert!(effects("OdekakeGinga", &st, false, &mut roll)
            .iter()
            .any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train_Ginga")));
        assert!(effects("OdekakeGinga", &st, false, &mut roll)
            .iter()
            .any(|(_, f)| matches!(f, Fx::Window(w) if w == "LiveDark")));
    }

    #[test]
    fn outing_and_stream_watch_sp_flags_match_action_sources() {
        let mut checked = 0;
        for entry in std::fs::read_dir("decomp/ngov3").unwrap() {
            let path = entry.unwrap().path();
            let Some(id) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix("Action_"))
            else {
                continue;
            };
            if !id.starts_with("Odekake") && !id.starts_with("Haishin") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            assert!(source.contains("base.startEvent("), "{id}");
            assert_eq!(action_skips_watch_sp(id), source.contains("skipWatchSp: true"), "{id}");
            checked += 1;
        }
        assert!(checked >= 21);
    }

    #[test]
    fn special_departures_preserve_start_event_and_go_out_order() {
        let st = StatusManager::new();
        let watch = (0, Fx::Anim("stream_ame_talk_c".into()));
        let sound = (0, Fx::Se("SE_Odekake_zazaza".into()));
        let home = effects("OdekakeZikka", &st, true, &mut |_| 0);
        assert_eq!(home[0], watch);
        assert_eq!(home[1], (0, Fx::Bgm("BGM_event_emo".into())));
        assert_eq!(home[2], sound);
        assert!(home.windows(2).all(|pair| pair[0].0 <= pair[1].0));
        let ginga = effects("OdekakeGinga", &st, true, &mut |_| 0);
        assert_eq!(ginga[0], watch);
        assert_eq!(ginga[1], sound);
        assert!(!ginga.contains(&(0, Fx::Window("Webcam".into()))));
        assert_eq!(effects("HaishinDark", &st, true, &mut |_| 0)[0], watch);
    }

    #[test]
    fn waits_parse_constants_and_multipliers() {
        assert_eq!(wait_ms("Constants.SLOW"), 4400);
        assert_eq!(wait_ms("Constants.MIDDLE * 2"), 4400);
        assert_eq!(wait_ms("20"), 20);
    }

    #[test]
    fn watch_sp_pose_precedes_actions_without_skip_watchsp() {
        let st = StatusManager::new();
        let mut roll = |_| 0;
        for id in [
            "DarknessS1",
            "DarknessS2",
            "OkusuriDaypassModerate",
            "OkusuriPuronOverdoseY2",
            "OkusuriPsyche",
        ] {
            let f = effects(id, &st, false, &mut roll);
            assert_eq!(
                f.first(),
                Some(&(0, Fx::Anim("stream_ame_talk_a".into()))),
                "{id}: {f:?}"
            );
        }

        for id in [
            "EntameGame",
            "PlayMakeLove",
            "PlayKimeLove",
            "PlayIchatukuTalk",
            "InternetYoutube",
            "Internet2chY12",
            "SleepToNight1",
            "Needy",
            "Inran",
        ] {
            let f = effects(id, &st, false, &mut roll);
            assert!(
                !f.iter()
                    .any(|(_, x)| matches!(x, Fx::Anim(c) if c.starts_with("stream_ame_talk"))),
                "{id}: {f:?}"
            );
        }

        assert_eq!(
            effects("DarknessS1", &st, true, &mut roll).first(),
            Some(&(0, Fx::Anim("stream_ame_talk_c".into())))
        );
    }

    #[test]
    fn love_actions_play_yusayusa_heart_after_3400() {
        let st = StatusManager::new();
        let mut roll = |_| 0;
        let f = effects("PlayMakeLove", &st, false, &mut roll);
        assert_eq!(f[0], (0, Fx::Anim("stream_ame_out_e".into())));
        let beats: Vec<_> = f
            .iter()
            .filter_map(|(t, x)| matches!(x, Fx::Anim(id) if id == "stream_ame_h_heart").then_some(*t))
            .collect();
        assert_eq!(beats, (3400..6600).step_by(400).collect::<Vec<_>>());
        assert!(
            f.iter()
                .any(|(t, x)| *t == 3400 && *x == Fx::Anim("stream_ame_h_heart".into())),
            "{f:?}"
        );
        let piyo: Vec<u32> = f
            .iter()
            .filter_map(|(t, x)| (*x == Fx::Se("SE_piyo".into())).then_some(*t))
            .collect();
        assert_eq!(piyo, vec![3600, 4000, 4400, 4800, 5200, 5600, 6000, 6400]);
        assert_eq!(duration_ms("PlayMakeLove", &st, false), 7700);

        let f = effects("PlayKimeLove", &st, false, &mut roll);
        let starts: Vec<_> = f
            .iter()
            .filter_map(|(t, x)| matches!(x, Fx::Anim(id) if id == "stream_ame_h_heart").then_some(*t))
            .collect();
        assert_eq!(starts, (4600..11000).step_by(400).collect::<Vec<_>>());
        assert_eq!(f.last(), Some(&(10800, Fx::Se("SE_piyo".into()))));
        assert_eq!(duration_ms("PlayKimeLove", &st, false), 12100);
    }

    #[test]
    fn action_body_duration_matches_awaits() {
        let st = StatusManager::new();
        assert_eq!(duration_ms("EntameGame", &st, false), 4400);
        assert_eq!(duration_ms("InternetYoutube", &st, false), 4400);

        assert_eq!(duration_ms("OkusuriDaypassOverdoseY4", &st, false), 10000);
        assert_eq!(duration_ms("DarknessS2", &st, false), 19400);

        assert_eq!(duration_ms("OkusuriPsyche", &st, false), 27800);
        assert_eq!(duration_ms("OdekakeAsakusa", &st, false), 15000);
        assert_eq!(duration_ms("Nope", &st, false), 0);
    }
}

pub fn shader_cond_ok(cond: Option<&str>, alpha: Option<&str>) -> bool {
    match cond {
        None => true,
        Some("Darkness") => alpha == Some("Darkness"),
        Some(_) => false,
    }
}

const SHADER_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/shader_ops.json"));

pub fn shader_ops(class: &str) -> Vec<(u32, Fx)> {
    if class == "Event_Hairstyle" || class == after_sine::EVENT {
        return vec![];
    }
    let all: HashMap<String, Vec<Value>> = serde_json::from_str(SHADER_JSON).unwrap_or_default();
    let Some(ops) = all.get(class) else { return vec![] };
    let branch_tail = if class == "Scenario_horror_day4_day_hakkyoed" {
        ops.iter()
            .position(|o| {
                o.get("op").and_then(Value::as_str) == Some("set")
                    && o.get("kind").and_then(Value::as_str) == Some("Psyche")
            })
            .unwrap_or(ops.len())
    } else {
        ops.len()
    };
    ops.iter()
        .take(branch_tail)
        .filter_map(|o| {
            let t = o.get("t")?.as_u64()? as u32;
            let op = o.get("op")?.as_str()?.to_string();
            let kind = o.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
            let weight = o.get("to").and_then(Value::as_f64).unwrap_or(0.0) as f32;
            let dur = o.get("dur").and_then(Value::as_f64).unwrap_or(0.0) as f32;
            let ease = o.get("ease").and_then(Value::as_str).unwrap_or("Linear").to_string();
            let cond = o.get("cond").and_then(Value::as_str).map(str::to_string);
            Some((
                t,
                Fx::Shader {
                    op,
                    kind,
                    weight,
                    dur,
                    ease,
                    cond,
                },
            ))
        })
        .collect()
}

#[cfg(test)]
mod shader_tests {
    use super::*;

    #[test]
    fn hairstyle_leaves_shaders_to_the_selected_branch() {
        assert!(shader_ops("Event_Hairstyle").is_empty());
        assert!(!shader_ops("Action_InternetDeai2").is_empty());
        assert!(shader_ops("Event_Hairstyle").is_empty());
    }

    #[test]
    fn horror_day4_hakkyo_waits_for_go_crazy_before_switching_audio_and_pose() {
        let fx = event_effects("Scenario_horror_day4_day_hakkyoed", &StatusManager::new(), true);
        assert_eq!(
            fx,
            [
                (0, Fx::Close("Hakkyo".into())),
                (0, Fx::AnimBase("stream_ame_craziness".into())),
                (1200, Fx::Stop("BGM_chime".into())),
                (1200, Fx::Bgm("BGM_horrornoise_A".into())),
                (1200, Fx::AnimBase("stream_ame_idle_happy_d".into())),
            ]
        );
    }

    #[test]
    fn horror_invert_volume_is_separate_from_the_main_camera_shader() {
        for (day, kind, weight) in [(4, "horror", 0.13), (5, "SatujinNoise", 0.02)] {
            let class = format!("Scenario_horror_day{day}_day");
            let source = std::fs::read_to_string(format!("decomp/ngov3/{class}.cs")).unwrap();
            assert!(source.contains("Find(\"InvertVolume\").GetComponent<Volume>().enabled = true"));
            let startup: Vec<_> = shader_ops(&class).into_iter().filter(|(at, _)| *at == 0).collect();
            assert_eq!(startup.len(), 2);
            assert_eq!(op(&startup[0].1).1, kind);
            assert_eq!(op(&startup[1].1).2, weight);
        }
    }

    #[test]
    fn horror_day4_startup_preserves_initial_shader_and_excludes_branch_tail() {
        let fx = shader_ops("Scenario_horror_day4_day_hakkyoed");
        assert_eq!(fx.len(), 4);
        assert!(fx
            .iter()
            .any(|(t, f)| *t == 0 && matches!(f, Fx::Shader { kind, .. } if kind == "GoCrazy")));
        assert!(fx
            .iter()
            .any(|(t, f)| *t == 1200 && matches!(f, Fx::Shader { op, dur, .. } if op == "calm" && *dur == 16.0)));
        assert!(!fx
            .iter()
            .any(|(_, f)| matches!(f, Fx::Shader { kind, .. } if kind == "Psyche")));
    }

    fn op(s: &Fx) -> (&str, &str, f32, f32, &str) {
        match s {
            Fx::Shader {
                op,
                kind,
                weight,
                dur,
                ease,
                ..
            } => (op, kind, *weight, *dur, ease),
            _ => panic!("не Shader: {s:?}"),
        }
    }

    #[test]
    fn pill_schedule_has_exact_dotween_in_expo_and_calm_reset() {
        let v = shader_ops("Action_OkusuriDaypassOverdoseY2");
        assert_eq!(op(&v[0].1), ("set", "OD", 0.0, 0.0, "Linear"));
        assert_eq!(v[0].0, 6600, "MIDDLE+SLOW до SetShader");
        assert_eq!(op(&v[1].1), ("tween", "", 0.8, 1.2, "InExpo"));
        assert_eq!(v[1].0, 6600);
        let (o, _, _, _, _) = op(&v[2].1);
        assert_eq!(o, "calm");
        assert_eq!(v[2].0, 10000, "6600 + 1200 (tween) + 2200 (MIDDLE)");
    }

    #[test]
    fn y5_od2_uses_low_target_weight() {
        let v = shader_ops("Action_OkusuriPuronOverdoseY5");
        assert_eq!(op(&v[1].1).2, 0.2);
        assert_eq!(op(&v[1].1).4, "InExpo");
    }

    #[test]
    fn anmaku_weight_is_0_8s_out_quad() {
        let v = shader_ops("Action_InternetDeai2");
        assert_eq!(v.iter().map(|(t, _)| *t).collect::<Vec<_>>(), [2200, 3300]);
        assert_eq!(op(&v[0].1), ("anmaku", "", 1.0, 0.8, "OutQuad"));
        assert_eq!(op(&v[1].1).0, "reset");
    }

    #[test]
    fn go_crazy_is_instant_then_calm() {
        let v = shader_ops("Action_DarknessS2");
        assert_eq!(op(&v[0].1).0, "set");
        assert_eq!(op(&v[0].1).1, "GoCrazy");
        assert_eq!(v[1].0, 19400);
        assert_eq!(op(&v[1].1).0, "calm");
        assert_eq!(op(&v[1].1).3, 16.0);
    }

    #[test]
    fn haishin_start_invert_is_conditional_on_darkness() {
        let v = shader_ops("Action_HaishinStart");

        assert_eq!(v.len(), 2, "{v:?}");
        assert!(matches!(
            &v[0].1,
            Fx::Shader { op, kind, cond: Some(c), .. } if op == "set" && kind == "Invert" && c == "Darkness"
        ));
        assert_eq!(v[0].0, 0);
        assert!(
            matches!(&v[1].1, Fx::Shader { op, weight: 1.0, cond: Some(c), .. } if op == "weight" && c == "Darkness")
        );
        assert_eq!(v[1].0, 0);

        assert!(
            !v.iter()
                .any(|(_, f)| matches!(f, Fx::Shader { op, .. } if op == "calm")),
            "{v:?}"
        );

        assert!(!shader_cond_ok(Some("Darkness"), None));
        assert!(!shader_cond_ok(Some("Darkness"), Some("Zatudan")));
        assert!(shader_cond_ok(Some("Darkness"), Some("Darkness")));
        assert!(shader_cond_ok(None, None));
    }

    #[test]
    fn wrist_day_darkness_window_timing_matches_jine_pacing() {
        let st = StatusManager::new();
        let fx = event_effects("Status_Stress1_Day", &st, false);
        assert!(
            fx.iter()
                .any(|(_, f)| *f == Fx::AnimBase("stream_ame_craziness".into())),
            "SetBaseAnim → AnimBase: {fx:?}"
        );
        let t = fx
            .iter()
            .find(|(_, f)| *f == Fx::Window("Darkness".into()))
            .expect("окно Darkness")
            .0;
        assert_eq!(t, 4 * 1250 + 4400);
    }

    #[test]
    fn set_base_anim_is_separate_from_one_shot_play_anim() {
        let st = StatusManager::new();
        let fx = event_effects("Event_Dialog", &st, false);
        assert!(
            fx.iter()
                .any(|(_, f)| *f == Fx::AnimBase("stream_ame_idle_anxiety_e".into())),
            "{fx:?}"
        );

        let mut roll = |_| 0;
        let fx = effects("PlayIchatukuTalk", &st, false, &mut roll);
        assert!(
            fx.iter().any(|(_, f)| *f == Fx::AnimBase("stream_ame_smile".into())),
            "{fx:?}"
        );

        let fx = effects("SleepToNight1", &st, false, &mut roll);
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::Anim(_))), "{fx:?}");
    }

    #[test]
    fn overdose_action_sets_then_resets_shader() {
        let v = shader_ops("Action_OkusuriPuronOverdoseY2");
        assert!(matches!(&v[0].1, Fx::Shader { op, kind, .. } if op == "set" && kind == "OD2"));
        assert!(shader_ops("Nope").is_empty());
    }
}

pub fn video_ops(class: &str) -> Vec<(u32, Fx)> {
    match class {
        "Action_OkusuriPsyche" => vec![(7800, Fx::Video("Psyche".into())), (27800, Fx::Video(String::new()))],
        _ => vec![],
    }
}
