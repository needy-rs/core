use super::tests::{click_once, reload};
use super::*;

fn morning() -> Game {
    let mut game = Game::new();
    game.status.set(StatusType::DayIndex, 17);
    game.day_passing();
    game.moved = true;
    game
}

#[test]
fn day18_stale_morning_lock_in_legacy_slot() {
    let mut value = serde_json::to_value(SaveData::capture(&morning())).unwrap();
    for key in [
        "rng",
        "notifications",
        "executing_action",
        "pending_day_notifier",
    ] {
        value.as_object_mut().unwrap().remove(key);
    }
    let save: SaveData = serde_json::from_value(value).unwrap();
    let mut game = save.restore().unwrap();
    assert_eq!(game.status.get(StatusType::DayIndex), 18);
    assert_eq!(game.action_block("InternetYoutube"), None);
    game.try_action("EntameGame").unwrap();
    assert!(game.awaiting_notification());
    let id = game.notifications.list()[0].id;
    let mut resumed = reload(&game);
    assert!(resumed.notifications.take_sounds().is_empty());
    assert_eq!(resumed.notifications.len(), 1);
    assert!(resumed.try_action("EntameGame").is_err());
    click_once(&mut resumed, id, "TimePassing1");
    assert!(resumed.run_time_passing_event(1).is_empty());
    let resumed = reload(&resumed);

    let mut live = Game::new();
    live.status.set(StatusType::DayIndex, 17);
    live.day_passing();
    live.try_action("EntameGame").unwrap();
    let live_id = live.notifications.list()[0].id;
    click_once(&mut live, live_id, "TimePassing1");
    assert!(live.run_time_passing_event(1).is_empty());
    assert_eq!(
        SaveData::capture(&resumed).statuses,
        SaveData::capture(&live).statuses
    );
    assert_eq!(resumed.day_action_history, live.day_action_history);
    assert_eq!(resumed.day_action_history.len(), 1);
    assert_eq!(resumed.rng, live.rng);
    assert_eq!(resumed.status.get(StatusType::DayPart), 1);
    assert!(resumed.notifications.is_empty());
    assert_eq!(resumed.action_block("InternetYoutube"), None);
}

#[test]
fn previous_turn_timer_cannot_commit_a_staged_action_on_legacy_reload() {
    let mut game = Game::new();
    game.status.set(StatusType::DayIndex, 18);
    game.status.set(StatusType::DayPart, 0);
    game.try_action("EntameGame").unwrap();
    let id = game.notifications.list()[0].id;
    click_once(&mut game, id, "TimePassing1");
    assert!(game.run_time_passing_event(1).is_empty());
    game.tick_time_delta(1799);
    let pending = game.begin_staged_action("EntameGame", true, false).unwrap();
    let mut legacy = SaveData::capture(&game);
    legacy.notifications = None;
    assert_eq!(legacy.day_part_delta, 1);
    assert_eq!(legacy.day_part_remaining_ms, 1);
    let mut restored = legacy.restore().unwrap();
    assert!(restored.notifications.is_empty());
    restored.tick_time_delta(1);
    let mut restored = reload(&restored);
    assert_eq!(restored.status.day_part_delta, 0);
    assert!(restored.moved && !restored.commands_enabled);
    assert!(restored.notifications.is_empty());
    let rewards = restored.finish_rest_body(pending).unwrap();
    assert!(restored.finish_rest_rewards(rewards));
    restored.time_pass();
    assert_eq!(restored.notifications.len(), 1);
}

#[test]
fn morning_preserves_pending_turns() {
    let mut game = morning();
    game.pending_day_notifier = true;
    assert!(SaveData::capture(&game).restore().unwrap().moved);
    let mut legacy = SaveData::capture(&game);
    legacy.notifications = None;
    assert!(legacy.restore().unwrap().moved);
    game.day_notifier_tick(true, true);
    assert!(game.awaiting_notification());
    assert!(SaveData::capture(&game).restore().unwrap().moved);
    let mut game = morning();
    game.executing_action = Some("EntameGame".into());
    assert!(SaveData::capture(&game).restore().unwrap().moved);
    let mut legacy = SaveData::capture(&game);
    legacy.notifications = None;
    assert!(legacy.restore().unwrap().moved);
    legacy.executing_action = None;
    legacy.flags.now_ending = true;
    assert!(legacy.restore().unwrap().moved);
    legacy.flags.now_ending = false;
    legacy.flags.is_wrist_cut = true;
    legacy.flags.before_wrist_cut = true;
    assert!(legacy.restore().unwrap().moved);
}
