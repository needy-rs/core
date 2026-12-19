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
}

#[test]
fn morning_preserves_pending_turns() {
    let mut game = morning();
    game.pending_day_notifier = true;
    assert!(SaveData::capture(&game).restore().unwrap().moved);
    game.day_notifier_tick(true, true);
    assert!(game.awaiting_notification());
    assert!(SaveData::capture(&game).restore().unwrap().moved);
    let mut game = morning();
    game.executing_action = Some("EntameGame".into());
    assert!(SaveData::capture(&game).restore().unwrap().moved);
}
