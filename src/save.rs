use crate::events::{Alpha, EventFlags};
use crate::game::Game;
use crate::status::StatusType;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopHistory {
    pub jine: Vec<(bool, String)>,
    pub tweets: Vec<crate::poketter::TweetView>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct StatusSave {
    name: String,
    current: i32,
    max: i32,
    #[serde(default)]
    min: Option<i32>,
    #[serde(default)]
    disp_as_percent: Option<bool>,
    todays_delta: i32,
}

fn flags_compat<'de, D>(d: D) -> Result<EventFlags, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = serde_json::Value::deserialize(d)?;
    let mut base = serde_json::to_value(EventFlags::default()).map_err(serde::de::Error::custom)?;
    let saved = v
        .as_object()
        .ok_or_else(|| serde::de::Error::custom("flags: ожидался объект"))?;
    if let Some(base) = base.as_object_mut() {
        for (k, val) in saved {
            base.insert(k.clone(), val.clone());
        }
    }
    serde_json::from_value(base).map_err(serde::de::Error::custom)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SaveData {
    version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    quick_slot: Option<u32>,
    statuses: Vec<StatusSave>,
    #[serde(default)]
    day_part_delta: i32,
    #[serde(default)]
    day_part_remaining_ms: u64,
    #[serde(default)]
    is_today_gangimari: bool,
    #[serde(default)]
    is_today_haishined: bool,
    #[serde(default, deserialize_with = "flags_compat")]
    flags: EventFlags,
    got_alpha: Vec<(String, i32)>,
    used_alpha: Vec<(String, i32)>,
    #[serde(default)]
    in_night_bonus: bool,
    #[serde(default)]
    is_gedatsu: Option<bool>,
    #[serde(default)]
    has_angel5: bool,
    #[serde(default)]
    moved: bool,
    #[serde(default)]
    rng: Option<u64>,
    #[serde(default, alias = "loop")]
    loop_count: Option<i32>,
    #[serde(default)]
    this_turn_midoku: bool,
    #[serde(default)]
    pending_day_notifier: bool,
    #[serde(default)]
    executing_action: Option<String>,
    #[serde(default)]
    shortcuts_enabled: Option<bool>,
    #[serde(default)]
    commands_enabled: Option<bool>,
    #[serde(default)]
    notifications: Option<crate::notifications::SavedNotifications>,
    #[serde(default)]
    day_action_history: Vec<String>,
    #[serde(default)]
    events_history: Vec<String>,
    #[serde(default)]
    tweet_history: Option<Vec<String>>,
    #[serde(default)]
    first_date: Option<String>,
    #[serde(default)]
    trauma: Option<u32>,
    #[serde(default)]
    kitune_jien: String,
    #[serde(default)]
    achievements: Vec<String>,
    #[serde(default)]
    command_achievements: std::collections::BTreeSet<String>,
    #[serde(default)]
    jine_confirmation: bool,
    #[serde(default)]
    jine_webcam: bool,
    #[serde(default)]
    midokumushi: i32,
    #[serde(default)]
    tweet_queue: Vec<(String, bool)>,
    #[serde(default)]
    tweet_days: Vec<i32>,
    #[serde(default)]
    tweet_actions: Vec<Option<String>>,
    #[serde(default)]
    tweet_followers: Vec<Option<i32>>,
    #[serde(default)]
    tweet_engagement: Vec<Option<crate::poketter::QueuedEngagement>>,
    #[serde(default)]
    tweet_rng: Option<u64>,
    #[serde(default)]
    desktop_history: DesktopHistory,
}

const VERSION: u32 = 1;

#[cfg(test)]
mod morning_tests;

fn sorted(set: &std::collections::HashSet<Alpha>) -> Vec<(String, i32)> {
    let mut v: Vec<_> = set.iter().map(|(t, l)| (t.to_string(), *l)).collect();
    v.sort();
    v
}

fn alpha_from(v: &[(String, i32)]) -> std::collections::HashSet<Alpha> {
    v.iter()
        .map(|(name, level)| {
            let topic = crate::neta::ALPHAS
                .into_iter()
                .find(|&topic| topic == name)
                .unwrap_or_else(|| Box::leak(name.clone().into_boxed_str()));
            (topic, *level)
        })
        .collect()
}

impl SaveData {
    pub fn capture(g: &Game) -> Self {
        let jine_confirmation =
            g.flags.now_ending_name.as_deref() == Some("Jine") && g.windows.is_app_open("EndingDialog");
        Self {
            version: VERSION,
            quick_slot: None,
            day_part_delta: g.status.day_part_delta,
            day_part_remaining_ms: g.status.day_part_remaining_ms,
            is_today_gangimari: g.status.is_today_gangimari,
            is_today_haishined: g.status.is_today_haishined,
            statuses: g
                .status
                .statuses
                .iter()
                .map(|s| StatusSave {
                    name: format!("{:?}", s.ty),
                    current: s.current,
                    max: s.max,
                    min: Some(s.min),
                    disp_as_percent: Some(s.disp_as_percent),
                    todays_delta: s.todays_delta,
                })
                .collect(),
            flags: g.flags.clone(),
            got_alpha: sorted(&g.neta.got_alpha),
            used_alpha: sorted(&g.neta.used_alpha),
            in_night_bonus: g.in_night_bonus,
            is_gedatsu: Some(g.is_gedatsu),
            has_angel5: g.neta.used_alpha.contains(&("Angel", 5)),
            moved: g.moved,
            rng: Some(g.rng),
            loop_count: Some(g.loop_count),
            this_turn_midoku: g.this_turn_midoku,
            pending_day_notifier: g.pending_day_notifier,
            executing_action: g.executing_action.clone(),
            shortcuts_enabled: Some(g.shortcuts_enabled),
            commands_enabled: Some(g.commands_enabled),
            notifications: Some(g.notifications.capture(&g.windows)),
            day_action_history: g.day_action_history.clone(),
            events_history: g.events_history.clone(),
            tweet_history: Some(g.tweet_history.clone()),
            first_date: g.first_date.clone(),
            trauma: g.trauma,
            kitune_jien: g.kitune_jien.clone(),
            achievements: g.achievements.clone(),
            command_achievements: g.command_achievements.clone(),
            jine_confirmation,
            jine_webcam: jine_confirmation && g.windows.is_app_open("Webcam"),
            midokumushi: g.midokumushi,
            tweet_queue: g
                .tweet_queue
                .iter()
                .map(|(id, public, _)| (id.clone(), *public))
                .collect(),
            tweet_days: g.tweet_queue.iter().map(|q| q.2).collect(),
            tweet_actions: (0..g.tweet_queue.len())
                .map(|index| g.queued_tweet_action(index).map(str::to_owned))
                .collect(),
            tweet_followers: (0..g.tweet_queue.len())
                .map(|index| g.queued_tweet_followers(index))
                .collect(),
            tweet_engagement: (0..g.tweet_queue.len())
                .map(|index| g.queued_tweet_engagement(index).cloned())
                .collect(),
            tweet_rng: g.tweet_rng,
            desktop_history: g.desktop_history.clone(),
        }
    }

    pub fn restore(&self) -> Result<Game, String> {
        if self.version != VERSION {
            return Err(format!("неподдерживаемая версия сохранения: {}", self.version));
        }
        if !self.statuses.iter().any(|s| s.name == "DayIndex") {
            return Err("в сохранении нет DayIndex".to_string());
        }
        let mut g = Game::new();
        for s in &self.statuses {
            let st = g
                .status
                .statuses
                .iter_mut()
                .find(|x| format!("{:?}", x.ty) == s.name)
                .ok_or_else(|| format!("неизвестный статус: {}", s.name))?;
            st.current = s.current;
            st.max = s.max;
            st.min = s.min.unwrap_or(st.min);
            st.disp_as_percent = s.disp_as_percent.unwrap_or(st.disp_as_percent);
            st.todays_delta = s.todays_delta;
        }
        g.status.is_today_gangimari = self.is_today_gangimari;
        g.status.day_part_delta = self.day_part_delta;
        g.status.day_part_remaining_ms = self.day_part_remaining_ms;
        g.status.is_today_haishined = self.is_today_haishined;
        g.flags = self.flags.clone();
        if g.flags.is_horror
            && matches!(g.status.get(StatusType::DayIndex), 27..=29)
            && !g.flags.now_ending
            && g.flags.now_ending_name.is_none()
        {
            g.flags.now_ending_name = Some("KowaiInternet".into());
        }
        g.neta.got_alpha = alpha_from(&self.got_alpha);
        if self.notifications.is_none() {
            g.neta.got_alpha.insert(("Zatudan", 1));
        }
        g.neta.used_alpha = alpha_from(&self.used_alpha);
        g.in_night_bonus = self.in_night_bonus;
        g.is_gedatsu = self.is_gedatsu.unwrap_or(g.flags.is_gedatsu);
        g.flags.is_gedatsu = g.is_gedatsu;
        g.has_angel5 = g.neta.used_alpha.contains(&("Angel", 5));

        g.rng = self.rng.unwrap_or(g.rng);
        g.loop_count = self.loop_count.unwrap_or(g.loop_count);
        g.this_turn_midoku = self.this_turn_midoku;
        g.pending_day_notifier = self.pending_day_notifier;
        g.executing_action = self.executing_action.clone();
        g.shortcuts_enabled = self.shortcuts_enabled.unwrap_or(g.executing_action.is_none());
        g.commands_enabled = self.commands_enabled.unwrap_or(g.executing_action.is_none());
        if let Some(notifications) = &self.notifications {
            g.notifications = notifications.restore();
        } else if self.day_part_delta > 0
            && self.day_part_remaining_ms == 0
            && !g.pending_day_notifier
            && !g.wrist_event_pending()
            && g.executing_action
                .as_deref()
                .and_then(|id| crate::cmd::find(&g.cmds, id))
                .is_some_and(|cmd| cmd.passing_time == self.day_part_delta)
        {
            g.time_pass();
            g.notifications.take_sounds();
        }
        g.day_action_history = self.day_action_history.clone();
        g.events_history = self.events_history.clone();
        g.tweet_history = self.tweet_history.clone().unwrap_or_else(|| {
            self.desktop_history
                .tweets
                .iter()
                .rev()
                .map(|post| post.id.clone())
                .collect()
        });
        g.first_date = self.first_date.clone();
        g.trauma = self.trauma;
        g.kitune_jien = self.kitune_jien.clone();
        g.achievements = self.achievements.clone();
        g.command_achievements = self.command_achievements.clone();
        g.midokumushi = self.midokumushi;
        let day = g.status.get(StatusType::DayIndex);
        let legacy_idle_morning = self.notifications.is_none()
            && day > 1
            && g.status.get(StatusType::DayPart) == 0
            && g.executing_action.is_none()
            && !g.pending_day_notifier
            && !g.flags.now_ending
            && !g.wrist_event_pending();
        g.moved = self.moved && !legacy_idle_morning;
        g.tweet_queue = self
            .tweet_queue
            .iter()
            .enumerate()
            .map(|(i, (id, public))| {
                let posted = self.tweet_days.get(i).copied().unwrap_or(day);
                (id.clone(), *public, crate::poketter::publication_day(id, posted))
            })
            .collect();
        g.tweet_actions = (0..g.tweet_queue.len())
            .map(|index| self.tweet_actions.get(index).cloned().flatten())
            .collect();
        g.tweet_followers = (0..g.tweet_queue.len())
            .map(|index| self.tweet_followers.get(index).copied().flatten())
            .collect();
        g.tweet_engagement = (0..g.tweet_queue.len())
            .map(|index| self.tweet_engagement.get(index).cloned().flatten())
            .collect();
        g.tweet_rng = self.tweet_rng;
        if self.notifications.is_none() && !g.tweet_queue.is_empty() {
            let count = g.tweet_queue.len();
            let mut notes = std::mem::take(&mut g.notifications);
            notes.on_tweet_queued(&mut g, count, crate::master::system_text_cached(), false);
            notes.take_sounds();
            g.notifications = notes;
        }
        g.desktop_history = self.desktop_history.clone();
        if self.jine_confirmation && g.flags.now_ending_name.as_deref() == Some("Jine") {
            if self.jine_webcam {
                g.windows.new_window("Webcam", false);
            }
            g.windows.new_window("EndingDialog", false);
            g.windows.uncloseable("EndingDialog");
        }
        if g.wrist_event_pending() {
            g.shortcuts_enabled = false;
            g.windows.new_window("Darkness", false);
            g.windows.uncloseable("Darkness");
        }
        let _ = StatusType::DayIndex;
        g.capture_hint_followers();
        Ok(g)
    }
}

pub fn save_to(g: &Game, path: &Path) -> std::io::Result<()> {
    write_save(&SaveData::capture(g), path)
}

fn validate_slot(slot: u32) -> std::io::Result<()> {
    if slot > 3 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("недопустимый слот быстрого сохранения: {slot}"),
        ));
    }
    Ok(())
}

pub fn save_quick(g: &Game, slot: u32, path: &Path) -> std::io::Result<()> {
    validate_slot(slot)?;
    let mut data = SaveData::capture(g);
    data.quick_slot = Some(slot);
    write_save(&data, path)
}

fn write_save(data: &SaveData, path: &Path) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let json = serde_json::to_string_pretty(data).map_err(std::io::Error::other)?;
    std::fs::write(path, json)
}

pub fn load_from(path: &Path) -> Result<Game, String> {
    read_save(path)?.restore()
}

pub fn load_quick(path: &Path) -> Result<(Game, Option<u32>), String> {
    let data = read_save(path)?;
    if let Some(slot) = data.quick_slot {
        validate_slot(slot).map_err(|e| e.to_string())?;
    }
    Ok((data.restore()?, data.quick_slot))
}

fn read_save(path: &Path) -> Result<SaveData, String> {
    let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&txt).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::StatusType::*;

    #[test]
    fn restore_refreshes_action_hints_and_freezes_followers_until_next_part() {
        let mut game = Game::new();
        game.status.set(Follower, 9_999);
        for level in 1..3 {
            game.neta.got_alpha.insert(("Gamejikkyou", level));
            game.neta.used_alpha.insert(("Gamejikkyou", level));
        }
        let has_hint = |g: &Game| g.action_hints().iter().any(|(_, a, l)| *a == "Gamejikkyou" && *l == 3);
        let mut loaded = SaveData::capture(&game).restore().unwrap();
        assert!(!has_hint(&loaded));
        loaded.status.set(Follower, 10_000);
        assert!(!has_hint(&loaded));
        let reloaded = SaveData::capture(&loaded).restore().unwrap();
        assert!(has_hint(&reloaded));
    }

    #[test]
    fn quick_slot_roundtrip_and_legacy_save() {
        let path = std::env::temp_dir().join(format!("needy_quick_{}.json", std::process::id()));
        let mut game = Game::new();
        game.rng = 123456;
        for slot in 0..=3 {
            save_quick(&game, slot, &path).unwrap();
            let (loaded, source) = load_quick(&path).unwrap();
            assert_eq!(source, Some(slot));
            assert_eq!(loaded.rng, game.rng);
        }
        save_to(&load_from(&path).unwrap(), &path).unwrap();
        let json = std::fs::read_to_string(&path).unwrap();
        assert!(!json.contains("\"quick_slot\""));
        let (legacy, source) = load_quick(&path).unwrap();
        assert_eq!(source, None);
        assert_eq!(legacy.rng, game.rng);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn quick_slot_rejects_invalid_values_without_overwriting() {
        let path = std::env::temp_dir().join(format!("needy_bad_quick_{}.json", std::process::id()));
        let game = Game::new();
        save_quick(&game, 2, &path).unwrap();
        let original = std::fs::read_to_string(&path).unwrap();
        for slot in [4, u32::MAX] {
            let error = save_quick(&game, slot, &path).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        }
        let mut json: serde_json::Value = serde_json::from_str(&original).unwrap();
        for slot in [-1_i64, 4, i64::MAX] {
            json["quick_slot"] = slot.into();
            std::fs::write(&path, json.to_string()).unwrap();
            assert!(load_quick(&path).is_err());
        }
        std::fs::remove_file(path).unwrap();
    }

    pub(super) fn reload(g: &Game) -> Game {
        let json = serde_json::to_string(&SaveData::capture(g)).unwrap();
        serde_json::from_str::<SaveData>(&json).unwrap().restore().unwrap()
    }

    #[test]
    fn reload_keeps_jine_confirmation_until_submitted() {
        let mut live = Game::new();
        live.flags.now_ending_name = Some("Jine".into());
        let mut resumed = reload(&live);
        assert!(!resumed.windows.is_app_open("EndingDialog"));
        assert!(live.finish_jine_ending());
        assert!(resumed.finish_jine_ending());
        resumed = reload(&reload(&resumed));
        assert!(!live.finish_jine_ending());
        assert!(!resumed.finish_jine_ending());
        assert_eq!(resumed.achievements, live.achievements);
        for app in ["EndingDialog", "Webcam"] {
            assert_eq!(
                resumed.windows.get(app).map(|w| w.closeable),
                live.windows.get(app).map(|w| w.closeable)
            );
        }
        assert!(resumed.windows.take_sounds().is_empty());
        resumed.windows.close_app("Webcam");
        resumed = reload(&resumed);
        assert!(!resumed.windows.is_app_open("Webcam"));
        assert!(resumed.windows.is_app_open("EndingDialog"));
        resumed.windows.clean_all();
        assert!(!reload(&resumed).windows.is_app_open("EndingDialog"));
    }

    #[test]
    fn repeated_reload_reuses_topic_names_across_unlocks_and_history() {
        let mut game = Game::new();
        for topic in crate::neta::ALPHAS {
            game.neta.got_alpha.insert((topic, 2));
            game.neta.used_alpha.insert((topic, 1));
        }
        let first = reload(&game);
        let second = reload(&first);
        assert_eq!(second.neta.got_alpha, game.neta.got_alpha);
        assert_eq!(second.neta.used_alpha, game.neta.used_alpha);
        for topic in crate::neta::ALPHAS {
            let unlocked = first.neta.got_alpha.get(&(topic, 2)).unwrap().0;
            let used = second.neta.used_alpha.get(&(topic, 1)).unwrap().0;
            assert!(std::ptr::eq(unlocked, used), "{topic}");
        }
    }

    #[test]
    fn reload_preserves_status_minimum_and_percent_display() {
        let mut game = Game::new();
        let status = &mut game.status.statuses[0];
        let defaults = (status.min, status.disp_as_percent);
        status.min -= 1;
        status.disp_as_percent = !status.disp_as_percent;
        let restored = reload(&game);
        let status = &restored.status.statuses[0];
        assert_eq!((status.min, status.disp_as_percent), (defaults.0 - 1, !defaults.1));

        let mut legacy = serde_json::to_value(SaveData::capture(&game)).unwrap();
        let row = legacy["statuses"][0].as_object_mut().unwrap();
        row.remove("min");
        row.remove("disp_as_percent");
        let data: SaveData = serde_json::from_value(legacy).unwrap();
        let restored = data.restore().unwrap();
        let status = &restored.status.statuses[0];
        assert_eq!((status.min, status.disp_as_percent), defaults);
    }

    #[test]
    fn reload_preserves_remaining_day_part_delta_time() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.time_delta(1);
        assert!(g.advance_event_time(1).is_empty());
        g.tick_time_delta(700);
        let mut restored = reload(&g);
        restored.tick_time_delta(1099);
        assert_eq!(restored.status.day_part_delta, 1);
        restored.tick_time_delta(1);
        assert_eq!(restored.status.day_part_delta, 0);
        assert_eq!(restored.status.get(StatusType::DayPart), 1);
    }

    #[test]
    fn closed_before_sync_capture_excludes_expired_notices() {
        let mut game = Game::new();
        game.status.set(StatusType::DayIndex, 3);
        let mut notes = std::mem::take(&mut game.notifications);
        notes.on_jine_message(&mut game, false, "old");
        notes.add_uraura("keep");
        notes.on_tweet_queued(&mut game, 1, crate::master::system_text_cached(), true);
        game.notifications = notes;
        for app in ["Jine", "Poketter"] {
            game.windows.new_window(app, false).unwrap();
            let epoch = game.windows.events;
            assert!(game.windows.store_window_in_storage(app));
            assert_eq!(game.windows.events, epoch);
        }
        let mut restored = reload(&game);
        assert_eq!(restored.notifications.len(), 1);
        assert_eq!(restored.notifications.list()[0].id, game.notifications.list()[1].id);
        restored.notifications.add_uraura("next");
        assert!(restored.notifications.list()[1].id > game.notifications.list()[2].id);
    }

    #[test]
    fn reload_preserves_first_poketter_retry_until_consumed() {
        let mut game = Game::new();
        game.status.set(StatusType::DayIndex, 3);
        game.windows.new_window("Poketter", false);
        game.windows.new_window("Result", false);
        let tweets = crate::master::tweet();
        game.add_tweet(&tweets, "Tweet_Midokumushi001");
        game.tick_time_delta(800);
        game.add_tweet(&tweets, "Tweet_Midokumushi002");
        let mut restored = reload(&game);
        assert_eq!(restored.tweet_queue, game.tweet_queue);
        restored.tick_time_delta(399);
        assert!(!restored.notifications.take_poketter_retry());
        restored.tick_time_delta(1);
        restored = reload(&restored);
        assert!(restored.notifications.take_poketter_retry());
        assert!(!reload(&restored).notifications.take_poketter_retry());

        let mut legacy = serde_json::to_value(SaveData::capture(&game)).unwrap();
        legacy["notifications"]
            .as_object_mut()
            .unwrap()
            .remove("poketter_retry_ms");
        let mut old = serde_json::from_value::<SaveData>(legacy).unwrap().restore().unwrap();
        old.tick_time_delta(1200);
        assert!(!old.notifications.take_poketter_retry());
        assert_eq!(old.tweet_queue, game.tweet_queue);
    }

    #[test]
    fn legacy_queue_recovers_one_silent_notice_without_reviving_dismissed_notices() {
        let mut game = Game::new();
        game.status.set(StatusType::DayIndex, 4);
        game.add_tweet(&crate::master::tweet(), "AfterTweet_Zatudan2_2");
        let mut legacy = SaveData::capture(&game);
        legacy.notifications = None;
        let mut restored = legacy.restore().unwrap();
        assert_eq!(restored.notifications.len(), 1);
        assert_eq!(restored.notifications.list()[0].text, game.notifications.list()[0].text);
        assert!(restored.notifications.take_sounds().is_empty());
        restored = reload(&restored);
        assert_eq!(restored.notifications.len(), 1);
        restored.notifications.clean();
        restored = reload(&restored);
        assert!(restored.notifications.is_empty());
        assert_eq!(restored.shoot_all_tweets(), game.shoot_all_tweets());
        legacy.executing_action = Some("EntameGame".into());
        assert!(legacy.restore().unwrap().notifications.is_empty());
    }

    #[test]
    fn queued_posts_keep_dates_and_publish_once_across_reloads() {
        let tweets = crate::master::tweet();
        let mut game = Game::new();
        game.status.set(StatusType::DayIndex, 4);
        game.add_tweet(&tweets, "Tweet_Midokumushi001");
        game.status.set(StatusType::DayIndex, 5);
        game.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        assert_eq!(game.tweet_queue.len(), 3);
        assert_ne!(game.tweet_queue[1].1, game.tweet_queue[2].1);
        let mut resumed = reload(&game);
        assert_eq!(resumed.notifications.len(), 1);
        assert_eq!(resumed.notifications.list()[0].text, game.notifications.list()[0].text);
        let published = resumed.shoot_all_tweets();
        assert_eq!(published, game.shoot_all_tweets());
        assert_eq!(published.iter().map(|post| post.2).collect::<Vec<_>>(), [4, 5, 5]);
        let mut after = reload(&resumed);
        assert!(after.notifications.is_empty());
        assert!(after.shoot_all_tweets().is_empty());
        assert_eq!(after.tweet_history, ["Tweet_Midokumushi001", "AfterTweet_Zatudan2_2"]);
    }

    #[test]
    fn queued_tweet_followers_survive_reload_without_using_current_followers() {
        let tweets = crate::master::tweet();
        let mut game = Game::new();
        game.status.set(StatusType::Follower, 9_999);
        game.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        game.status.set(StatusType::Follower, 100_000);
        game.add_tweet(&tweets, "Tweet_Midokumushi001");
        game.status.set(StatusType::Follower, 500_000);
        let mut resumed = reload(&reload(&game));
        assert_eq!(
            (0..3).map(|i| resumed.queued_tweet_followers(i)).collect::<Vec<_>>(),
            [Some(9_999), Some(9_999), Some(100_000)]
        );
        assert_eq!(
            resumed.shoot_all_tweets_with_metadata(),
            game.shoot_all_tweets_with_metadata()
        );
        assert!(reload(&resumed).shoot_all_tweets_with_metadata().is_empty());
    }

    #[test]
    fn queued_engagement_and_next_rng_survive_repeated_reload() {
        let mut game = Game::new();
        game.rng = 12345;
        game.status.set(StatusType::Follower, 100_000);
        game.add_tweet(&crate::master::tweet(), "AfterTweet_Zatudan2_2");
        let mut resumed = reload(&reload(&game));
        assert_eq!(resumed.tweet_rng, game.tweet_rng);
        assert_eq!(resumed.roll(10000), game.roll(10000));
        assert_eq!(
            resumed.shoot_all_tweets_with_engagement(),
            game.shoot_all_tweets_with_engagement()
        );
        assert!(resumed.tweet_engagement.is_empty());
        assert!(reload(&resumed).shoot_all_tweets_with_engagement().is_empty());
        for next in ["Tweet009", "AfterTweet_Angel1"] {
            resumed.add_tweet(&crate::master::tweet(), next);
            game.add_tweet(&crate::master::tweet(), next);
        }
        assert_eq!(resumed.tweet_rng, game.tweet_rng);
        assert_eq!(
            resumed.shoot_all_tweets_with_engagement(),
            game.shoot_all_tweets_with_engagement()
        );
    }

    #[test]
    fn legacy_and_partial_queued_engagement_stay_unknown_without_rng_draws() {
        let mut game = Game::new();
        game.add_tweet(&crate::master::tweet(), "AfterTweet_Zatudan2_2");
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        let public = json["tweet_engagement"][0].clone();
        assert!(json["tweet_queue"]
            .as_array()
            .unwrap()
            .iter()
            .all(|q| q.as_array().unwrap().len() == 2));
        for partial in [None, Some(serde_json::json!([public]))] {
            json.as_object_mut().unwrap().remove("tweet_engagement");
            json.as_object_mut().unwrap().remove("tweet_rng");
            if let Some(value) = &partial {
                json["tweet_engagement"] = value.clone();
            }
            let data: SaveData = serde_json::from_value(json.clone()).unwrap();
            let restored = reload(&data.restore().unwrap());
            assert_eq!(restored.rng, game.rng);
            assert_eq!(restored.tweet_rng, None);
            assert_eq!(restored.queued_tweet_engagement(0).is_some(), partial.is_some());
            assert!(restored.queued_tweet_engagement(1).is_none());
        }
    }

    #[test]
    fn legacy_and_partial_tweet_followers_remain_unknown_and_keep_pair_format() {
        let mut game = Game::new();
        game.add_tweet(&crate::master::tweet(), "AfterTweet_Zatudan2_2");
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        assert!(json["tweet_queue"]
            .as_array()
            .unwrap()
            .iter()
            .all(|post| post.as_array().unwrap().len() == 2));
        json.as_object_mut().unwrap().remove("tweet_followers");
        let legacy: SaveData = serde_json::from_value(json.clone()).unwrap();
        let mut restored = reload(&legacy.restore().unwrap());
        assert!(restored
            .shoot_all_tweets_with_metadata()
            .iter()
            .all(|post| post.4.is_none()));
        json["tweet_followers"] = serde_json::json!([0]);
        let partial: SaveData = serde_json::from_value(json).unwrap();
        let mut restored = reload(&partial.restore().unwrap());
        assert_eq!(
            restored
                .shoot_all_tweets_with_metadata()
                .iter()
                .map(|post| post.4)
                .collect::<Vec<_>>(),
            [Some(0), None]
        );
    }

    #[test]
    fn queued_tweet_actions_survive_reload_without_using_the_current_action() {
        let tweets = crate::master::tweet();
        let mut game = Game::new();
        game.executing_action = Some("EntameGame".into());
        game.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        game.executing_action = None;
        game.add_tweet(&tweets, "Tweet_Midokumushi001");
        game.executing_action = Some("SleepToTomorrow".into());
        let mut resumed = reload(&game);
        assert_eq!(resumed.queued_tweet_action(0), Some("EntameGame"));
        assert_eq!(resumed.queued_tweet_action(1), Some("EntameGame"));
        assert_eq!(resumed.queued_tweet_action(2), Some("None"));
        assert_eq!(
            resumed.shoot_all_tweets_with_actions(),
            game.shoot_all_tweets_with_actions()
        );
        assert!(reload(&resumed).shoot_all_tweets_with_actions().is_empty());
    }

    #[test]
    fn legacy_queued_tweet_actions_remain_unknown_and_keep_pair_format() {
        let mut game = Game::new();
        game.executing_action = Some("EntameGame".into());
        game.add_tweet(&crate::master::tweet(), "AfterTweet_Zatudan2_2");
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        assert!(json["tweet_queue"]
            .as_array()
            .unwrap()
            .iter()
            .all(|post| post.as_array().unwrap().len() == 2));
        json.as_object_mut().unwrap().remove("tweet_actions");
        let legacy: SaveData = serde_json::from_value(json).unwrap();
        let mut restored = reload(&legacy.restore().unwrap());
        assert_eq!(restored.executing_action.as_deref(), Some("EntameGame"));
        assert!(restored
            .shoot_all_tweets_with_actions()
            .iter()
            .all(|post| post.3.is_none()));
    }

    #[test]
    fn missing_tweet_history_still_excludes_published_posts_after_reload() {
        let tweets = crate::master::tweet();
        let rows = crate::tweetfetch::fetch_available(&tweets, "InternetYoutube", "success", 1);
        let mut timeline = crate::poketter::Timeline::default();
        let replies = crate::master::krep();
        for row in &rows[..2] {
            let public = crate::tweetfetch::valid_variants(&tweets, row.id())[0];
            assert!(timeline.post(
                &tweets,
                &replies,
                row.id(),
                &[],
                public,
                crate::stream::Lang::En,
                100,
                &mut |_| 0
            ));
        }
        let mut game = Game::new();
        game.desktop_history.tweets = timeline.tweets;
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        json.as_object_mut().unwrap().remove("tweet_history");
        let save: SaveData = serde_json::from_value(json).unwrap();
        let restored = reload(&save.restore().unwrap());
        let next = crate::tweetfetch::choose(&rows, &restored.tweet_history, &mut |_| 0).unwrap();
        assert_eq!(next.id(), rows[2].id());
        assert_eq!(restored.tweet_history, [rows[0].id(), rows[1].id()]);
    }

    #[test]
    fn restored_timeline_uses_current_language_without_rerolling_posts() {
        use crate::{master, poketter::Timeline, stream::Lang};
        let mut game = Game::new();
        let mut timeline = Timeline::default();
        let tweets = master::tweet();
        let replies = master::krep();
        assert!(timeline.post_on(
            4,
            &tweets,
            &replies,
            "Tweet009",
            &["KusoRep001".into()],
            true,
            Lang::Jp,
            1000,
            &mut |_| 0
        ));
        game.desktop_history.tweets = timeline.tweets;
        let before = &game.desktop_history.tweets[0];
        let mut restored = Timeline {
            tweets: reload(&game).desktop_history.tweets,
            ..Default::default()
        };
        restored.restore_localized(12, &tweets, &replies, Lang::Ru, &mut |_| panic!("unexpected reroll"));
        let after = &restored.tweets[0];
        assert_ne!(before.text, after.text);
        assert_ne!(before.replies[0].text, after.replies[0].text);
        assert_eq!(before.replies[0].icon, after.replies[0].icon);
        assert_eq!((after.day, after.rt, after.fav), (Some(4), before.rt, before.fav));
        restored.restore_localized(12, &tweets, &replies, Lang::Jp, &mut |_| panic!("unexpected reroll"));
        assert_eq!(restored.tweets[0].text, before.text);
    }

    pub(super) fn click_once(g: &mut Game, id: u32, event: &str) {
        let mut notes = std::mem::take(&mut g.notifications);
        assert_eq!(notes.click(id, g).unwrap().events, [event]);
        assert!(notes.click(id, g).is_none());
        g.notifications = notes;
    }

    #[test]
    fn legacy_committed_action_recovers_one_silent_time_click_and_timer() {
        let mut live = Game::new();
        live.status.set(DayIndex, 18);
        live.status.set(DayPart, 0);
        live.try_action("EntameGame").unwrap();
        let mut json = serde_json::to_value(SaveData::capture(&live)).unwrap();
        for field in [
            "notifications",
            "commands_enabled",
            "shortcuts_enabled",
            "day_part_remaining_ms",
        ] {
            json.as_object_mut().unwrap().remove(field);
        }
        let mut loaded = serde_json::from_value::<SaveData>(json).unwrap().restore().unwrap();
        assert!(loaded.notifications.take_sounds().is_empty());
        assert!(loaded.moved && !loaded.commands_enabled && !loaded.shortcuts_enabled);
        loaded = reload(&loaded);
        assert_eq!(loaded.notifications.len(), 1);
        for game in [&mut live, &mut loaded] {
            let id = game.notifications.list()[0].id;
            click_once(game, id, "TimePassing1");
            assert!(game.run_time_passing_event(1).is_empty());
            game.tick_time_delta(1799);
        }
        loaded = reload(&loaded);
        assert_eq!(loaded.status.day_part_delta, 1);
        assert_eq!(loaded.status.get(DayPart), 1);
        assert!(loaded.commands_enabled && loaded.shortcuts_enabled);
        assert_eq!(SaveData::capture(&loaded).statuses, SaveData::capture(&live).statuses);
        assert_eq!(loaded.rng, live.rng);
        loaded.tick_time_delta(1);
        assert_eq!(loaded.status.day_part_delta, 0);
        assert!(loaded.notifications.is_empty());
    }

    #[test]
    fn missing_notices_do_not_advance_uncommitted_or_ending_actions() {
        let mut game = Game::new();
        game.status.set(DayIndex, 18);
        let pending = game.begin_staged_action("EntameGame", true, false).unwrap();
        let mut legacy = SaveData::capture(&game);
        legacy.notifications = None;
        assert!(!legacy.restore().unwrap().awaiting_notification());
        let rewards = game.finish_rest_body(pending).unwrap();
        assert!(game.finish_rest_rewards(rewards));
        assert!(!reload(&game).awaiting_notification());
        game.flags.now_ending = true;
        let mut legacy = SaveData::capture(&game);
        legacy.notifications = None;
        assert!(!legacy.restore().unwrap().awaiting_notification());
    }

    #[test]
    fn reload_keeps_night_stream_locked_until_time_click() {
        let mut game = Game::new();
        game.status.set(DayIndex, 4);
        game.status.set(DayPart, 2);
        assert!(game.neta_choose_enabled());
        assert!(game.confirm_action("EntameGame"));
        assert!(game.awaiting_notification());
        assert!(!game.neta_choose_enabled() && !game.commands_enabled);
        let loaded = reload(&reload(&game));
        assert_eq!(loaded.neta_choose_enabled(), game.neta_choose_enabled());
        assert_eq!(loaded.commands_enabled, game.commands_enabled);
        let mut legacy = SaveData::capture(&game);
        legacy.shortcuts_enabled = None;
        legacy.commands_enabled = None;
        let loaded = legacy.restore().unwrap();
        assert!(!loaded.neta_choose_enabled() && !loaded.commands_enabled);
    }

    #[test]
    fn reload_time_click_continues_same_turn_and_rng_once() {
        let mut game = Game::new();
        game.status.set(DayIndex, 4);
        game.status.set(DayPart, 0);
        game.roll(100);
        game.try_action("EntameGame").unwrap();
        game.notifications.add_uraura("second");
        let id = game.notifications.list()[0].id;
        let mut loaded = reload(&game);
        assert!(loaded.moved && loaded.awaiting_notification());
        assert!(loaded.executing_action.is_some());
        assert_eq!(loaded.executing_action, game.executing_action);
        assert_eq!(loaded.notifications.len(), 2);
        assert_eq!(loaded.notifications.list()[1].text, "second");
        assert!(loaded.notifications.list()[0].icon.is_some());
        assert!(loaded.notifications.take_sounds().is_empty());
        click_once(&mut game, id, "TimePassing1");
        click_once(&mut loaded, id, "TimePassing1");
        assert_eq!(loaded.run_time_passing_event(1), game.run_time_passing_event(1));
        assert_eq!(loaded.roll(u32::MAX), game.roll(u32::MAX));
        let resumed = reload(&loaded);
        assert_eq!(resumed.status.get(DayPart), 1);
        assert!(resumed.commands_enabled && resumed.shortcuts_enabled);
        assert!(!resumed.moved && resumed.executing_action.is_none());
        assert!(resumed.notifications.is_empty());
    }

    #[test]
    fn reload_before_and_after_day_notifier_does_not_duplicate_it() {
        let mut g = Game::new();
        g.this_turn_midoku = true;
        g.pending_day_notifier = true;
        g.notifications.add_uraura("old");
        let old_id = g.notifications.list()[0].id;
        g.notifications.clean();
        let mut g = reload(&g);
        assert!(g.this_turn_midoku);
        g.day_notifier_tick(false, true);
        assert!(g.notifications.is_empty());
        g.day_notifier_tick(true, true);
        let id = g.notifications.list()[0].id;
        assert!(id > old_id);
        let mut g = reload(&g);
        g.day_notifier_tick(true, true);
        assert_eq!(g.notifications.len(), 1);
        click_once(&mut g, id, "DayPassing");
        let mut g = reload(&g);
        g.day_notifier_tick(true, true);
        assert!(g.notifications.is_empty());
    }

    #[test]
    fn mid_day_reload_preserves_command_variant_and_stream_streak_until_morning() {
        let mut game = Game::new();
        game.status.set(DayPart, 0);
        game.execute_action("OkusuriDaypassOverdoseY1").unwrap();
        game.stream_started();
        let mut loaded = SaveData::capture(&game).restore().unwrap();
        for g in [&mut loaded, &mut game] {
            let action = crate::commands::choose_command("PlayMakeLove", &g.status, g.status.is_today_gangimari);
            assert_eq!(action.as_deref(), Some("PlayKimeLove"));
            g.next_morning(&mut |_| 0);
            assert_eq!(g.status.get(RenzokuHaishinCount), 1);
            assert!(!g.status.is_today_gangimari && !g.status.is_today_haishined);
            g.next_morning(&mut |_| 0);
            assert_eq!(g.status.get(RenzokuHaishinCount), 0);
        }
    }

    #[test]
    fn angel5_history_overrides_stale_save_flag() {
        let mut g = Game::new();
        g.status.set(Follower, 1_000_000);
        g.status.set(Love, 80);
        g.status.set(Yami, 80);
        let mut save = SaveData::capture(&g);
        save.has_angel5 = true;
        let restored = save.restore().unwrap();
        assert!(!restored.has_angel5);
        assert_eq!(restored.choose_ending(), crate::game::Ending::Happy);
        save.has_angel5 = false;
        save.used_alpha.push(("Angel".into(), 5));
        let restored = save.restore().unwrap();
        assert!(restored.has_angel5);
        assert_eq!(restored.choose_ending(), crate::game::Ending::Grand);
    }

    #[test]
    fn save_roundtrip_keeps_everything() {
        let mut g = Game::new();
        g.execute_action("Zatudan_1");
        g.status.set(Follower, 12345);
        g.status.set_max(Stress, 120);
        g.flags.is_wrist_cut = true;
        g.flags.wishlist = 2;
        g.neta.got_alpha.insert(("Angel", 1));
        g.neta.used_alpha.insert(("PR", 1));
        g.neta.used_alpha.insert(("Angel", 5));
        g.has_angel5 = true;
        g.day_action_history.push("X_1".into());
        g.events_history.push("Event_Sea".into());
        g.tweet_history.push("Tweet019".into());
        g.first_date = Some("OdekakeShibuya".into());
        g.trauma = Some(3);
        g.desktop_history.jine.push((true, "\u{1}part:2".into()));
        let mut timeline = crate::poketter::Timeline::default();
        assert!(timeline.post(
            &crate::master::tweet(),
            &crate::master::krep(),
            "Tweet019",
            &[],
            true,
            crate::stream::Lang::En,
            12345,
            &mut |_| 0
        ));
        g.desktop_history.tweets = timeline.tweets;
        let path = std::env::temp_dir().join("needy_save_test.json");
        save_to(&g, &path).unwrap();
        let r = load_from(&path).unwrap();
        assert_eq!(r.desktop_history, g.desktop_history);
        for (a, b) in g.status.statuses.iter().zip(&r.status.statuses) {
            assert_eq!(
                (a.ty, a.current, a.max, a.todays_delta),
                (b.ty, b.current, b.max, b.todays_delta)
            );
        }
        assert_eq!(r.status.get(Follower), 12345);
        assert_eq!(r.status.get_max(Stress), 120);
        assert!(r.flags.is_wrist_cut && r.flags.wishlist == 2);
        assert!(r.neta.got_alpha.contains(&("Angel", 1)));
        assert!(r.neta.used_alpha.contains(&("PR", 1)));

        assert!(r.has_angel5 && r.moved == g.moved);
        assert_eq!(r.day_action_history, g.day_action_history);
        assert_eq!(r.events_history, vec!["Event_Sea".to_string()]);
        assert_eq!(r.tweet_history, vec!["Tweet019".to_string()]);
        assert_eq!((r.first_date.as_deref(), r.trauma), (Some("OdekakeShibuya"), Some(3)));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn day_and_part_survive_roundtrip() {
        let mut g = Game::new();
        g.status.set(DayIndex, 23);
        g.status.set(DayPart, 0);
        g.moved = true;
        let path = std::env::temp_dir().join(format!("needy_save_day23_{}.json", std::process::id()));
        save_to(&g, &path).unwrap();
        let mut r = load_from(&path).unwrap();
        std::fs::remove_file(path).ok();
        assert_eq!((r.status.get(DayIndex), r.status.get(DayPart)), (23, 0));
        assert!(r.moved, "moved восстанавливается, а не сбрасывается");
        assert_ne!(
            r.day_event(),
            crate::events::DayEvent::Event("Scenario_loop1_day1_day".into()),
            "загрузка 23-го дня не начинает сценарий первого дня"
        );
    }

    #[test]
    fn pending_wrist_event_restores_required_window_and_lock() {
        let mut g = Game::new();
        g.flags.is_wrist_cut = true;
        g.flags.before_wrist_cut = true;
        let r = SaveData::capture(&g).restore().unwrap();
        assert!(r.wrist_event_pending());
        assert!(!r.shortcuts_enabled);
        assert!(r.windows.is_app_open("Darkness"));
    }

    #[test]
    fn completed_wrist_event_does_not_restore_window_or_lock() {
        let mut g = Game::new();
        g.flags.is_wrist_cut = true;
        g.flags.before_wrist_cut = false;
        let r = SaveData::capture(&g).restore().unwrap();
        assert!(!r.wrist_event_pending());
        assert!(r.shortcuts_enabled);
        assert!(!r.windows.is_app_open("Darkness"));
        assert!(!Game::new().wrist_event_pending());
    }

    #[test]
    fn horror_legacy_save_recovers_cast_name_only_after_day_26() {
        for day in 26..=30 {
            for horror in [false, true] {
                let mut g = Game::new();
                g.status.set(DayIndex, day);
                g.flags.is_horror = horror;
                let loaded = SaveData::capture(&g).restore().unwrap();
                let expected = (horror && (27..=29).contains(&day)).then_some("KowaiInternet");
                assert_eq!(loaded.flags.now_ending_name.as_deref(), expected);
                assert!(!loaded.flags.now_ending);
                g.flags.now_ending_name = Some("Jine".into());
                let loaded = SaveData::capture(&g).restore().unwrap();
                assert_eq!(loaded.flags.now_ending_name.as_deref(), Some("Jine"));
            }
        }
    }

    #[test]
    fn restored_loop_selects_the_correct_day_one_broadcast() {
        let mut game = Game::new();
        game.loop_count = 2;
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        let all = crate::live::scenarios();
        for (field, expected) in [
            ("loop_count", "Netatip_Zatudan_Level1"),
            ("loop", "Netatip_Zatudan_Level1"),
            ("", "Haishin_Day0"),
        ] {
            if field == "loop" {
                json["loop"] = json.as_object_mut().unwrap().remove("loop_count").unwrap();
            }
            if field.is_empty() {
                json.as_object_mut().unwrap().remove("loop");
            }
            let restored = serde_json::from_value::<SaveData>(json.clone())
                .unwrap()
                .restore()
                .unwrap();
            let ctx = crate::live::StreamCtx {
                day: restored.status.get(crate::status::StatusType::DayIndex),
                loop_count: restored.loop_count,
                now_ending: None,
                is_gedatsu: false,
                is_horror: false,
                alpha: "Zatudan",
                level: 1,
            };
            assert_eq!(crate::live::choose_scenario(&ctx, &all).as_deref(), Some(expected));
        }
    }

    #[test]
    fn legacy_save_without_optional_fields_loads() {
        let g = Game::new();
        let mut v = serde_json::to_value(SaveData::capture(&g)).unwrap();
        let obj = v.as_object_mut().unwrap();
        obj.remove("is_today_gangimari");
        obj.remove("is_today_haishined");
        for k in [
            "in_night_bonus",
            "is_gedatsu",
            "has_angel5",
            "moved",
            "tweet_queue",
            "achievements",
            "midokumushi",
            "day_action_history",
            "events_history",
            "tweet_history",
            "first_date",
            "trauma",
            "rng",
            "this_turn_midoku",
            "pending_day_notifier",
            "executing_action",
            "notifications",
        ] {
            obj.remove(k);
        }
        let flags = obj.get_mut("flags").unwrap().as_object_mut().unwrap();
        flags.remove("kyuusi_count");
        flags.remove("psyche_count");
        let d: SaveData = serde_json::from_value(v).unwrap();
        let r = d.restore().unwrap();
        assert!(!r.status.is_today_gangimari && !r.status.is_today_haishined);
        assert_eq!(r.status.get(DayIndex), 1);
    }

    #[test]
    fn legacy_gedatsu_flag_preserves_kyouso_on_resume() {
        let mut game = Game::new();
        game.is_gedatsu = true;
        game.flags.is_gedatsu = true;
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        json.as_object_mut().unwrap().remove("is_gedatsu");
        let legacy: SaveData = serde_json::from_value(json.clone()).unwrap();
        let loaded = legacy.restore().unwrap();
        assert_eq!(loaded.choose_ending(), crate::game::Ending::Kyouso);
        assert!(loaded.flags.is_gedatsu);

        json["is_gedatsu"] = false.into();
        let current: SaveData = serde_json::from_value(json).unwrap();
        let loaded = current.restore().unwrap();
        assert!(!loaded.is_gedatsu && !loaded.flags.is_gedatsu);
    }

    #[test]
    fn malformed_flags_cannot_silently_reset_progress() {
        let mut game = Game::new();
        game.flags.is_horror = true;
        let mut json = serde_json::to_value(SaveData::capture(&game)).unwrap();
        json["flags"] = serde_json::json!({"is_horror": true});
        let partial: SaveData = serde_json::from_value(json.clone()).unwrap();
        assert!(partial.restore().unwrap().flags.is_horror);
        for invalid in [serde_json::Value::Null, serde_json::json!([]), serde_json::json!(false)] {
            json["flags"] = invalid;
            let err = serde_json::from_value::<SaveData>(json.clone()).unwrap_err();
            assert!(err.to_string().contains("flags"));
        }
    }

    #[test]
    fn rejects_bad_version_and_status() {
        let g = Game::new();
        let mut d = SaveData::capture(&g);
        d.version = 99;
        assert!(d.restore().is_err());
        let mut d = SaveData::capture(&g);
        d.statuses[0].name = "Bogus".into();
        assert!(d.restore().unwrap_err().contains("Bogus"));
        let mut d = SaveData::capture(&g);
        d.statuses.clear();
        assert!(
            d.restore().unwrap_err().contains("DayIndex"),
            "сейв без дня не должен молча начинать первый день"
        );
    }

    #[test]
    fn reload_preserves_saved_topics_without_granting_a_chip() {
        let mut game = Game::new();
        game.neta.got_alpha.clear();
        game.neta.got_alpha.insert(("Angel", 1));
        assert_eq!(reload(&game).neta.got_alpha, game.neta.got_alpha);
    }

    #[test]
    fn old_saves_without_starting_chip_get_zatudan_level1() {
        let g = Game::new();
        let mut d = SaveData::capture(&g);
        d.got_alpha.clear();
        d.notifications = None;
        assert!(d.restore().unwrap().neta.got_alpha.contains(&("Zatudan", 1)));
    }
}
