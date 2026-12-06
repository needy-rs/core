//! Эффекты событий `Action_*` (звук, анимация вебкамеры, паузы), извлечённые из декомпилированных классов.
use crate::status::StatusManager;
use crate::webcam::{self, Action};
use serde_json::Value;
use std::collections::HashMap;

const JSON: &str = include_str!("../data/action_events.json");
const EVENT_OPS: &str = include_str!("../data/event_ops.json");

#[derive(Debug, Clone, PartialEq)]
pub enum Fx {
    Se(String),
    /// Остановка звука (`StopByType`).
    Stop(String),
    /// Полная остановка (`StopAll`).
    StopAll,
    /// Разовый клип вебкамеры для Аме (`PlayAnim`/`GoOut`/`Gaming`/...): после ближайшего
    /// JINE или `ResetAnim` возвращается `AnimBase` (`WebCamManager.PlayCurrentAnim`).
    Anim(String),
    /// `WebCamManager.SetBaseAnim`/`RandomizeAmeAnimation`: новый `baseAnim` и текущий клип.
    AnimBase(String),
    Bgm(String),
    /// `WindowManager.NewWindow`.
    Window(String),
    /// `CloseApp`.
    Close(String),
    /// `CleanOnCommand` / `CleanAll`.
    Clean { all: bool },
    /// `PoketterManager.AddQueueWithKusoreps(TweetType.X)`.
    Tweet(String),
    /// `PostEffectManager`: `set` (тип), `tween` (вес 0→to за dur с Ease), `weight` (мгновенно),
    /// `anmaku` (0→to за dur), `calm` (16 с Linear до 0), `reset` (мгновенно). `cond` — условие из источника.
    Shader { op: String, kind: String, weight: f32, dur: f32, ease: String, cond: Option<String> },
    /// `VideoPlayer` главной камеры: файл из `Videos/` (пусто — остановить); `Psyche` берёт случайный из 32.
    Video(String),
    /// `StatusManager.timePassing(n)`: сдвиг `DayPart` на `n` (с переходом на следующее утро).
    Time(i32),
    /// `StatusManager.timePassingToNextMorning()`: сразу `DayPassing`.
    Morning,
}

/// Значение `Constants.*` и чисел в `DelaySkippable(...)`, мс.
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

/// `NgoEvent.GoOut()` (`EventManager.cs`/`NgoEvent.cs:116-170`) для `Action_Odekake*`: этих шагов нет
/// в `data/action_events.json` (helper базового класса), поэтому собираем по источнику:
/// `SE_Odekake_zazaza` + клип `GoOut`, `Webcam`, через 2 с `CloseApp(Webcam/GoOut)` и `Train*` + `BGM_Train`,
/// через 13 с поезд закрывается; затем `NewWindow(Webcam)` и `BackFromOdekake`.
fn odekake_effects(cmd_id: &str, st: &StatusManager, horror: bool) -> Vec<(u32, Fx)> {
    use crate::status::StatusType;
    let (yami, love) = (st.get(StatusType::Yami), st.get(StatusType::Love));
    let part = st.get(StatusType::DayPart);
    let train = crate::goout::train_app(cmd_id, part);
    let mut out = vec![
        (0, Fx::Se("SE_Odekake_zazaza".into())),
        (0, Fx::Anim(webcam::action_clip(Action::GoOut, yami, love, horror))),
        (0, Fx::Window("Webcam".into())),
        // `await DelaySkippable(2000); CloseApp(Webcam); CloseApp(GoOut);`
        (2000, Fx::Close("Webcam".into())),
        (2000, Fx::Close("GoOut".into())),
        (2000, Fx::Window(train.into())),
        (2000, Fx::Bgm("BGM_Train".into())),
        // `await UniTask.Delay(13000)` (клик по экрану тоже закрывает поезд; порт ждёт таймер)
        (15000, Fx::Stop("BGM_Train".into())),
        (15000, Fx::Close(train.into())),
    ];
    if cmd_id == "OdekakeGinga" {
        // `Action_OdekakeGinga`: после `GoOut()` — `BGM_ending_ginga` и окно `LiveDark`
        out.push((15000, Fx::Bgm("BGM_ending_ginga".into())));
        out.push((15000, Fx::Window("LiveDark".into())));
    } else {
        // `GoOut()` возвращает основной трек (подписчики/день), затем `NewWindow(Webcam)`;
        // `BackFromOdekake()` (JINE) и `StartStamp()` добавляет `desktop`.
        out.push((15000, Fx::Bgm(crate::goout::mainloop_after_goout(st.get(StatusType::DayIndex), st.get(StatusType::Follower)).into())));
        out.push((15000, Fx::Window("Webcam".into())));
    }
    if cmd_id == "OdekakeZikka" {
        out.push((0, Fx::Bgm("BGM_event_emo".into())));
    }
    out
}

/// `NgoEvent.startEvent(cancellationToken, skipWatchSp: true)` в `Action_*` или полное отсутствие
/// вызова базового `startEvent` (`Action_Needy`/`Action_Inran`): поза «разговора»
/// (`WebCamManager.WatchSp`) перед телом действия не включается. `Odekake*`/`Haishin*` в порте
/// идут своими ветками (`odekake_effects`, стрим), поэтому здесь они не участвуют.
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
        || id.starts_with("Odekake")
        || id.starts_with("Haishin")
}

/// Эффекты `Action_{cmd_id}`: список (задержка от начала в мс, эффект). Неизвестное событие — пустой список.
pub fn effects(cmd_id: &str, st: &StatusManager, horror: bool, roll: &mut dyn FnMut(u32) -> u32) -> Vec<(u32, Fx)> {
    if cmd_id.starts_with("Odekake") {
        return odekake_effects(cmd_id, st, horror);
    }
    let all: HashMap<String, Value> = serde_json::from_str(JSON).expect("data/action_events.json");
    let Some(ops) = all.get(&format!("Action_{cmd_id}")).and_then(Value::as_array) else { return vec![] };
    let (yami, love) = (st.get(crate::status::StatusType::Yami), st.get(crate::status::StatusType::Love));
    let mut t = 0u32;
    let mut out = vec![];
    // `NgoEvent.startEvent` → `WebCamManager.WatchSp()`: Аме смотрит на игрока, пока идёт действие
    // (у `skipWatchSp`-классов позу сразу задаёт `Gaming`/`Movie`/`GoOut`/`PlayAnim`)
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
            "wait" => t += wait_ms(s("arg")),
            // `App_Webcam.Yusayusa`: `PlayAnim("stream_ame_h_heart")`, 8 петель по 0.4 с (тряска окна)
            // и `SE_piyo` в начале второй фазы каждой петли; `await` в `Action_*`
            "yusayusa" => {
                out.push((t, Fx::Anim("stream_ame_h_heart".into())));
                for k in 0..8u32 {
                    out.push((t + 200 + k * 400, Fx::Se("SE_piyo".into())));
                }
                t += 3200;
            }
            "webcam" => {
                // `SetBaseAnim`/`RandomizeAmeAnimation` меняют `baseAnim`, остальные — разовый клип
                let (clip, base) = match s("fn") {
                    "Gaming" => (Some(webcam::action_clip(Action::Gaming, yami, love, horror)), false),
                    "Movie" => (Some(webcam::action_clip(Action::Movie, yami, love, horror)), false),
                    "GoOut" => (Some(webcam::action_clip(Action::GoOut, yami, love, horror)), false),
                    "RandomizeAmeAnimation" => (Some(webcam::randomize(st, horror, roll)), true),
                    "PlayAnim" | "SetBaseAnim" => {
                        let a = s("arg").trim_matches('"');
                        // литерал имени клипа или ключ `PlatformDiffAnimationMaster` (версия Steam)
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
    out
}

/// Длительность тела `Action_*` в мс: сумма `wait`/`yusayusa` и ожидаемых `DOTween.To`/видео.
/// `ExecuteActionConfirmed` показывает `Result` и ставит `TimePass` только после `endEvent()`,
/// поэтому порт откладывает окно твитов и уведомление времени на это время.
pub fn duration_ms(class: &str, _st: &StatusManager, _horror: bool) -> u32 {
    if class.starts_with("Odekake") {
        return 15000;
    }
    let all: HashMap<String, Value> = serde_json::from_str(JSON).expect("data/action_events.json");
    let Some(ops) = all.get(&format!("Action_{class}")).and_then(Value::as_array) else { return 0 };
    let mut t = 0u32;
    for o in ops {
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        match s("op") {
            "wait" => t += wait_ms(s("arg")),
            "yusayusa" => t += 3200,
            _ => {}
        }
    }
    // `await DOTween.To(...)` в теле действия (OD/Psyche/Weed/Otona) добавляет время к сумме пауз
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

/// `cond` у op события (`["window", "Bank", "isHorror"]`, у `stat`/`statmax` — четвёртым элементом):
/// `isHorror` и сравнение стата (`stat:Stress>=10`), допускается конъюнкция через `&&`.
/// Неизвестное условие считаем невыполненным (как `branch_cond_ok` в раннере).
pub(crate) fn event_cond_ok(cond: &str, st: &StatusManager, horror: bool) -> bool {
    cond.split("&&").all(|piece| {
        let piece = piece.trim();
        if piece == "isHorror" {
            return horror;
        }
        let Some(rest) = piece.strip_prefix("stat:") else { return false };
        let Some(pos) = rest.find(|c: char| matches!(c, '=' | '!' | '>' | '<')) else { return false };
        let expr = &rest[pos..];
        let oplen = expr.chars().take_while(|c| matches!(c, '=' | '!' | '>' | '<')).count();
        let op = &expr[..oplen];
        let Ok(v) = expr[oplen..].trim().parse::<i32>() else { return false };
        let Some(ty) = crate::status::StatusType::from_name(rest[..pos].trim()) else { return false };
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

/// Ops события → эффекты со сдвигом от старта. `jine` двигают время на 1250 мс (реплики уже в
/// `data/scenarios.json`), `wait` — паузы; `time`/`morning` становятся отложенными `Fx::Time`/`Fx::Morning`
/// (иначе хоррор-сценарии завершаются раньше, чем сдвигают часть дня), `stat`/`ending`/`notify`
/// применяются другими данными (`data/effects.json`, `data/event_meta.json`, ветви) и здесь пропускаются.
fn ops_to_fx(ops: &[Value], st: &StatusManager, horror: bool) -> Vec<(u32, Fx)> {
    let (yami, love) = (st.get(crate::status::StatusType::Yami), st.get(crate::status::StatusType::Love));
    let mut t = 0u32;
    let mut out = vec![];
    for o in ops {
        let a = o.as_array().cloned().unwrap_or_default();
        let k = a.first().and_then(Value::as_str).unwrap_or("");
        let v = a.get(1).and_then(Value::as_str).unwrap_or("");
        // у `stat`/`statmax` третий элемент — дельта, `cond` идёт четвёртым
        let cond = if matches!(k, "stat" | "statmax") { a.get(3) } else { a.get(2) }.and_then(Value::as_str);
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
            // `StatusManager.timePassing(n)` / `timePassingToNextMorning()`: сдвиг части дня в момент op
            "time" if live => out.push((t, Fx::Time(a.get(1).and_then(Value::as_i64).unwrap_or(1) as i32))),
            "morning" if live => out.push((t, Fx::Morning)),
            // `WebCamManager.GoOut()` / `NgoEvent.GoOut()` — клип «на улице»
            "webcam" if live && v == "GoOut" => out.push((t, Fx::Anim(webcam::action_clip(Action::GoOut, yami, love, horror)))),
            _ => {}
        }
    }
    out
}

/// Побочные действия обычного события (`NgoEvent.startEvent`): окна, твиты, звук, анимации — со сдвигом по времени.
/// Реплики JINE считаются по 1250 мс (набор текста), паузы — по значениям `Delay`.
pub fn event_effects(event: &str, st: &StatusManager, horror: bool) -> Vec<(u32, Fx)> {
    let all: HashMap<String, Value> = serde_json::from_str(EVENT_OPS).expect("data/event_ops.json");
    let Some(ops) = all.get(event).and_then(Value::as_array) else { return vec![] };
    ops_to_fx(ops, st, horror)
}

/// Длительность линейной части события (`NgoEvent.startEvent` без диалога): сумма `jine` (1250 мс)
/// и `wait`. Нужна, чтобы `endEvent()`/`event_meta.next` не срабатывали раньше последнего эффекта —
/// иначе хоррор-день 27 запускает стрим до `timePassing(2)` и `Action_HaishinStart`.
pub fn event_duration_ms(event: &str, st: &StatusManager, horror: bool) -> u32 {
    let all: HashMap<String, Value> = serde_json::from_str(EVENT_OPS).expect("data/event_ops.json");
    let Some(ops) = all.get(event).and_then(Value::as_array) else { return 0 };
    let mut t = 0u32;
    for o in ops {
        let a = o.as_array().cloned().unwrap_or_default();
        let k = a.first().and_then(Value::as_str).unwrap_or("");
        let v = a.get(1).and_then(Value::as_str).unwrap_or("");
        let cond = if matches!(k, "stat" | "statmax") { a.get(3) } else { a.get(2) }.and_then(Value::as_str);
        let live = cond.is_none_or(|c| event_cond_ok(c, st, horror));
        match k {
            "jine" => t += 1250,
            "wait" if live => t += wait_ms(v),
            _ => {}
        }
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
        assert_eq!(fx[0], (0, Fx::Se("SE_gamePlay".into())));
        assert!(matches!(&fx[1], (0, Fx::Anim(c)) if c.starts_with("stream_ame_game")), "{fx:?}");
        assert_eq!(fx[2], (4400, Fx::Stop("SE_gamePlay".into())));
    }

    #[test]
    fn pill_actions_use_platform_diff_animation_names() {
        let st = StatusManager::new();
        let mut roll = |_| 0;
        let anims: Vec<String> = effects("OkusuriPuronOverdoseY3", &st, false, &mut roll).into_iter().filter_map(|(_, f)| match f { Fx::Anim(c) => Some(c), _ => None }).collect();
        assert!(anims.contains(&"stream_ame_drag_a".to_string()), "{anims:?}");
        let known = crate::anim::load();
        for n in ["stream_ame_drag_a", "stream_ame_drag_b", "stream_ame_drag_c", "stream_ame_drag_d", "stream_ame_drag_g"] {
            assert!(known.contains_key(n), "{n} нет среди клипов");
        }
    }

    #[test]
    fn event_ops_cover_windows_tweets_and_timing() {
        let st = StatusManager::new();
        let fx = event_effects("Event_jinsei1", &st, false);
        assert_eq!(fx, vec![(0, Fx::Tweet("Tweet288".into()))]);
        let h = event_effects("Scenario_horror_day2_Afterhaisin", &st, false);
        assert!(h.iter().any(|(_, f)| *f == Fx::Window("EgosaResult".into())) && h.iter().any(|(_, f)| *f == Fx::Window("Keijiban".into())));
        let keijiban_t = h.iter().find(|(_, f)| *f == Fx::Window("Keijiban".into())).unwrap().0;
        let egosa_t = h.iter().find(|(_, f)| *f == Fx::Window("EgosaResult".into())).unwrap().0;
        assert!(keijiban_t > egosa_t, "Keijiban открывается позже EgosaResult: {keijiban_t} > {egosa_t}");
        assert!(event_effects("Nope", &st, false).is_empty());
    }

    #[test]
    fn extracted_linear_event_ops_are_applied() {
        let st = StatusManager::new();
        // `Event_MV_koukai`: три реплики (пейсинг), пауза FAST, затем `AddTweet(Event_PV_toukou)`
        let fx = event_effects("Event_MV_koukai", &st, false);
        assert_eq!(fx, vec![(3 * 1250 + 1100, Fx::Tweet("Event_PV_toukou".into()))]);
        // `Scenario_trauma_bimyou`: два твита в `_ura` и окно Poketter после паузы SLOW
        let fx = event_effects("Scenario_trauma_bimyou", &st, false);
        assert!(fx.iter().any(|(_, f)| *f == Fx::Tweet("Scenario_trauma_iketeru_Tweet001_ura".into())), "{fx:?}");
        assert!(fx.iter().any(|(_, f)| *f == Fx::Tweet("Scenario_trauma_iketeru_Tweet002_ura".into())), "{fx:?}");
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
        assert!(t1 < t2 && t2 < win, "{fx:?}");
    }

    #[test]
    fn dialog_does_not_play_branch_tweets_at_start() {
        // `Event_Dialog` выбирает твит по `point` в `lastTweet()`, а не играет все три сразу
        let st = StatusManager::new();
        let fx = event_effects("Event_Dialog", &st, false);
        assert!(!fx.iter().any(|(_, f)| matches!(f, Fx::Tweet(_))), "{fx:?}");
        // `Scenario_jikka`: анимация `positive` — в ветви выбора, не в линейной части
        let fx = event_effects("Scenario_jikka", &st, false);
        assert!(!fx.iter().any(|(_, f)| matches!(f, Fx::Anim(_))), "{fx:?}");
    }

    #[test]
    fn jine_ops_only_pace_and_never_duplicate_dialogue() {
        // каждая `jine`-op из event_ops.json есть в сценарии события (она только двигает время)
        let scenarios: HashMap<String, Vec<String>> = serde_json::from_str(include_str!("../data/scenarios.json")).unwrap();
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
                assert!(scenarios.get(ev).is_some_and(|s| s.iter().any(|x| x == id)), "{ev}: {id} нет в scenarios.json");
                jine += 1;
            }
            if jine > 0 {
                // ни одна реплика не становится эффектом: только сдвиг времени
                assert!(!event_effects(ev, &st, false).iter().any(|(_, f)| matches!(f, Fx::Se(t) if t.starts_with("JINE"))));
                n += 1;
            }
        }
        assert!(n > 20, "jine-пейсинг есть у {n} событий");
    }

    #[test]
    fn horror_day3_after_sine_shifts_part_after_last_effect() {
        let st = StatusManager::new();
        // `Scenario_horror_day3_day_AfterSine`: `timePassing(2)` после пауз 1000+1000+800+400
        let fx = event_effects("Scenario_horror_day3_day_AfterSine", &st, true);
        assert_eq!(fx.last(), Some(&(30 + 1000 + 1000 + 800 + 400, Fx::Time(2))), "{fx:?}");
        assert_eq!(event_duration_ms("Scenario_horror_day3_day_AfterSine", &st, true), 3230);
        // `Scenario_horror_day2_Afterhaisin`: конец дня — `timePassingToNextMorning()`
        let fx = event_effects("Scenario_horror_day2_Afterhaisin", &st, true);
        assert!(fx.iter().any(|(_, f)| *f == Fx::Morning), "{fx:?}");
        // длительность — сумма пауз и реплик (`jine` — 1250 мс)
        assert!(event_duration_ms("Scenario_horror_day2_day", &st, true) > 30_000);
        assert_eq!(event_duration_ms("Nope", &st, true), 0);
    }

    #[test]
    fn event_cond_filters_ops_by_flags_and_stats() {
        let ops: Vec<Value> = serde_json::from_str(
            r#"[["se","SE_A","isHorror"],["window","W","stat:Stress>=10"],["tweet","T","unknown"],["wait","100","isHorror"],["window","Darkness"]]"#,
        )
        .unwrap();
        let mut st = StatusManager::new();
        st.set(crate::status::StatusType::Stress, 10);
        // без isHorror: SE и пауза пропущены, окно по статусу и безусловное — на нуле
        assert_eq!(ops_to_fx(&ops, &st, false), vec![(0, Fx::Window("W".into())), (0, Fx::Window("Darkness".into()))]);
        // с isHorror: SE и окно W на нуле, пауза 100 мс, затем безусловное окно
        assert_eq!(
            ops_to_fx(&ops, &st, true),
            vec![(0, Fx::Se("SE_A".into())), (0, Fx::Window("W".into())), (100, Fx::Window("Darkness".into()))]
        );
        // статус ниже порога — окно W не открывается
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

    /// `NgoEvent.GoOut()` + `Action_OdekakeAsakusa`: клик по «おでかけ» не молчит —
    /// звук отъезда, клип веб-камеры, поезд по времени суток и возврат веб-камеры.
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
        // поздно возвращается веб-камера (`BackFromOdekake` после поезда)
        assert!(fx.iter().any(|(t, f)| *t == 15000 && matches!(f, Fx::Window(w) if w == "Webcam")));
        // поезд утром/вечером/ночью — разные окна
        st.set(crate::status::StatusType::DayPart, 1);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll).iter().any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train_twilight")));
        st.set(crate::status::StatusType::DayPart, 2);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll).iter().any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train_night")));
        // `GoOut()`: после поезда — основной трек по подписчикам/дню (`NgoEvent.GoOut`)
        st.set(crate::status::StatusType::Follower, 100_000);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll).iter().any(|(t, f)| *t == 15000 && *f == Fx::Bgm("BGM_mainloop_yami".into())));
        st.set(crate::status::StatusType::DayIndex, 21);
        assert!(effects("OdekakeShibuya", &st, false, &mut roll).iter().any(|(t, f)| *t == 15000 && *f == Fx::Bgm("BGM_mainloop_shuban".into())));
        st.set(crate::status::StatusType::DayIndex, 1);
        st.set(crate::status::StatusType::Follower, 1);
        // `Action_OdekakeGinga` использует `Train_Ginga` и `LiveDark`
        assert!(effects("OdekakeGinga", &st, false, &mut roll).iter().any(|(_, f)| matches!(f, Fx::Window(w) if w == "Train_Ginga")));
        assert!(effects("OdekakeGinga", &st, false, &mut roll).iter().any(|(_, f)| matches!(f, Fx::Window(w) if w == "LiveDark")));
    }

    #[test]
    fn waits_parse_constants_and_multipliers() {
        assert_eq!(wait_ms("Constants.SLOW"), 4400);
        assert_eq!(wait_ms("Constants.MIDDLE * 2"), 4400);
        assert_eq!(wait_ms("20"), 20);
    }

    #[test]
    fn watch_sp_pose_precedes_actions_without_skip_watchsp() {
        // `base.startEvent(cancellationToken)` (без `skipWatchSp`) → `WebCamManager.WatchSp()`
        let st = StatusManager::new();
        let mut roll = |_| 0;
        for id in ["DarknessS1", "DarknessS2", "OkusuriDaypassModerate", "OkusuriPuronOverdoseY2", "OkusuriPsyche"] {
            let f = effects(id, &st, false, &mut roll);
            assert_eq!(f.first(), Some(&(0, Fx::Anim("stream_ame_talk_a".into()))), "{id}: {f:?}");
        }
        // `skipWatchSp: true` (или базовый `startEvent` не вызывается) — поза действия сразу
        for id in ["EntameGame", "PlayMakeLove", "PlayKimeLove", "PlayIchatukuTalk", "InternetYoutube", "Internet2chY12", "SleepToNight1", "Needy", "Inran"] {
            let f = effects(id, &st, false, &mut roll);
            assert!(!f.iter().any(|(_, x)| matches!(x, Fx::Anim(c) if c.starts_with("stream_ame_talk"))), "{id}: {f:?}");
        }
        // хоррор: `WatchSp` отдаёт `stream_ame_talk_c` (`WebCamManager.WatchSp`)
        assert_eq!(effects("DarknessS1", &st, true, &mut roll).first(), Some(&(0, Fx::Anim("stream_ame_talk_c".into()))));
    }

    #[test]
    fn love_actions_play_yusayusa_heart_after_3400() {
        // `Action_PlayMakeLove`: PlayAnim("stream_ame_out_e") → `UniTask.Delay(3400)` → `Yusayusa()`
        // (`stream_ame_h_heart` + 8×`SE_piyo`), затем `DelaySkippable(FAST)`.
        let st = StatusManager::new();
        let mut roll = |_| 0;
        let f = effects("PlayMakeLove", &st, false, &mut roll);
        assert_eq!(f[0], (0, Fx::Anim("stream_ame_out_e".into())));
        assert!(f.iter().any(|(t, x)| *t == 3400 && *x == Fx::Anim("stream_ame_h_heart".into())), "{f:?}");
        let piyo: Vec<u32> = f.iter().filter_map(|(t, x)| (*x == Fx::Se("SE_piyo".into())).then_some(*t)).collect();
        assert_eq!(piyo, vec![3600, 4000, 4400, 4800, 5200, 5600, 6000, 6400]);
        assert_eq!(duration_ms("PlayMakeLove", &st, false), 7700);
        // `Action_PlayKimeLove`: два `Yusayusa()`, ResetShaderCalmly на 11000, тело до 12100
        let f = effects("PlayKimeLove", &st, false, &mut roll);
        assert_eq!(f.iter().filter(|(_, x)| *x == Fx::Anim("stream_ame_h_heart".into())).count(), 2);
        assert_eq!(duration_ms("PlayKimeLove", &st, false), 12100);
    }

    #[test]
    fn action_body_duration_matches_awaits() {
        let st = StatusManager::new();
        assert_eq!(duration_ms("EntameGame", &st, false), 4400);
        assert_eq!(duration_ms("InternetYoutube", &st, false), 4400);
        // `MIDDLE + SLOW + await tween 1.2 + MIDDLE`
        assert_eq!(duration_ms("OkusuriDaypassOverdoseY4", &st, false), 10000);
        assert_eq!(duration_ms("DarknessS2", &st, false), 19400);
        // `... + 3000 + 17000` у `OkusuriPsyche` (tween 1.2 с тоже `await`)
        assert_eq!(duration_ms("OkusuriPsyche", &st, false), 27800);
        assert_eq!(duration_ms("OdekakeAsakusa", &st, false), 15000);
        assert_eq!(duration_ms("Nope", &st, false), 0);
    }
}

/// Условие из исходника (`cond` у `shader_ops`): `Action_HaishinStart` включает `Invert` и гасит его
/// только при `EventManager.alpha == AlphaType.Darkness`. Неизвестное условие считаем невыполненным.
pub fn shader_cond_ok(cond: Option<&str>, alpha: Option<&str>) -> bool {
    match cond {
        None => true,
        Some("Darkness") => alpha == Some("Darkness"),
        Some(_) => false,
    }
}

const SHADER_JSON: &str = include_str!("../data/shader_ops.json");

/// Вызовы `PostEffectManager` класса события (`Action_*`, `Ending_*`, ...): (задержка мс, эффект).
pub fn shader_ops(class: &str) -> Vec<(u32, Fx)> {
    let all: HashMap<String, Vec<Value>> = serde_json::from_str(SHADER_JSON).unwrap_or_default();
    let Some(ops) = all.get(class) else { return vec![] };
    ops.iter()
        .filter_map(|o| {
            let t = o.get("t")?.as_u64()? as u32;
            let op = o.get("op")?.as_str()?.to_string();
            let kind = o.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
            let weight = o.get("to").and_then(Value::as_f64).unwrap_or(0.0) as f32;
            let dur = o.get("dur").and_then(Value::as_f64).unwrap_or(0.0) as f32;
            let ease = o.get("ease").and_then(Value::as_str).unwrap_or("Linear").to_string();
            let cond = o.get("cond").and_then(Value::as_str).map(str::to_string);
            Some((t, Fx::Shader { op, kind, weight, dur, ease, cond }))
        })
        .collect()
}

#[cfg(test)]
mod shader_tests {
    use super::*;

    fn op(s: &Fx) -> (&str, &str, f32, f32, &str) {
        match s {
            Fx::Shader { op, kind, weight, dur, ease, .. } => (op, kind, *weight, *dur, ease),
            _ => panic!("не Shader: {s:?}"),
        }
    }

    #[test]
    fn pill_schedule_has_exact_dotween_in_expo_and_calm_reset() {
        // Action_OkusuriDaypassOverdoseY2: SetShader(OD), затем DOTween 0→0.8 за 1.2 с InExpo,
        // затем Delay(MIDDLE) и ResetShaderCalmly(16 с).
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
        // `SetShader`/`SetShaderWeight(1)` из начала `startEvent`; ветка Yamihaishin (2200 мс) не
        // выполняется для Darkness, поэтому эффект ставится сразу.
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(matches!(&v[0].1, Fx::Shader { op, kind, cond: Some(c), .. } if op == "set" && kind == "Invert" && c == "Darkness"));
        assert_eq!(v[0].0, 0);
        assert!(matches!(&v[1].1, Fx::Shader { op, weight: 1.0, cond: Some(c), .. } if op == "weight" && c == "Darkness"));
        assert_eq!(v[1].0, 0);
        // `ResetShaderCalmly` здесь не по расписанию: порт запускает его в `startCast` (закрытие банка),
        // поэтому линейного парсера с суммой обеих веток seed (9000 + 15000) больше нет.
        assert!(!v.iter().any(|(_, f)| matches!(f, Fx::Shader { op, .. } if op == "calm")), "{v:?}");
        // условие проверяется перед применением: без Darkness инверсия не включается
        assert!(!shader_cond_ok(Some("Darkness"), None));
        assert!(!shader_cond_ok(Some("Darkness"), Some("Zatudan")));
        assert!(shader_cond_ok(Some("Darkness"), Some("Darkness")));
        assert!(shader_cond_ok(None, None));
    }

    #[test]
    fn wrist_day_darkness_window_timing_matches_jine_pacing() {
        // `Status_Stress1_Day`: 4×JINE (порт считает 1250 мс на реплику, как и диалог) + SLOW 4400 мс.
        // Для RU реальная длина реплик 5040 мс (120 мс/знак) → 9440; в порте 9400 (разница 40 мс).
        let st = StatusManager::new();
        let fx = event_effects("Status_Stress1_Day", &st, false);
        assert!(fx.iter().any(|(_, f)| *f == Fx::AnimBase("stream_ame_craziness".into())), "SetBaseAnim → AnimBase: {fx:?}");
        let t = fx.iter().find(|(_, f)| *f == Fx::Window("Darkness".into())).expect("окно Darkness").0;
        assert_eq!(t, 4 * 1250 + 4400);
    }

    #[test]
    fn set_base_anim_is_separate_from_one_shot_play_anim() {
        // `Event_Dialog`: `SetBaseAnim("stream_ame_idle_anxiety_e")` → AnimBase
        let st = StatusManager::new();
        let fx = event_effects("Event_Dialog", &st, false);
        assert!(fx.iter().any(|(_, f)| *f == Fx::AnimBase("stream_ame_idle_anxiety_e".into())), "{fx:?}");
        // ветви Event_Hairstyle: `SetBaseAnim` в data/event_branches.json (проверяется в runner),
        // а `Action_PlayIchatukuTalk` — тоже AnimBase
        let mut roll = |_| 0;
        let fx = effects("PlayIchatukuTalk", &st, false, &mut roll);
        assert!(fx.iter().any(|(_, f)| *f == Fx::AnimBase("stream_ame_smile".into())), "{fx:?}");
        // `RandomizeAmeAnimation` меняет baseAnim (`Action_InternetDeai2`)
        let fx = effects("InternetDeai2", &st, false, &mut roll);
        assert!(fx.iter().any(|(_, f)| matches!(f, Fx::AnimBase(_))), "{fx:?}");
        // `GoOut` — разовый Anim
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

/// Видео действий: `Action_OkusuriPsyche` запускает случайный `Psyche1..32` через `Delay(MIDDLE)+Delay(SLOW)+нарастание 1.2 с`
/// и гасит его через `3000 + 17000` мс (`eizo.enabled = false`).
pub fn video_ops(class: &str) -> Vec<(u32, Fx)> {
    match class {
        "Action_OkusuriPsyche" => vec![(7800, Fx::Video("Psyche".into())), (27800, Fx::Video(String::new()))],
        _ => vec![],
    }
}
