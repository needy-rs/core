use needy::runner::Runner;

pub(super) fn apply_dinder_choice(
    deck: &mut Option<needy::dinder::Deck>,
    id: &str,
    result: Option<&needy::game::ActionResult>,
    now: u64,
) {
    if id == "InternetDeai2" && matches!(result, Some(needy::game::ActionResult::Done)) {
        if let Some(deck) = deck {
            deck.choose_at(now);
        }
    }
}

#[test]
fn dinder_cancel_keeps_cards_until_command_is_confirmed() {
    use needy::{
        dinder,
        game::{ActionResult, Game},
        status::StatusType,
    };
    let mut g = Game::new();
    g.commands_enabled = true;
    g.status.set(StatusType::DayPart, 2);
    let mut deck = dinder::Deck::new(dinder::card_files(), &mut |_| 0);
    let id = "InternetDeai2";
    for now in [0, 1000] {
        let result = g.execute_action(id);
        assert_eq!(result, Some(ActionResult::NeedsTimePassConfirm));
        apply_dinder_choice(&mut deck, id, result.as_ref(), now);
        let view = deck.as_mut().unwrap().frame(now, &mut |_| 0);
        assert!(!view.chosen && !view.busy);
        assert_eq!(view.y, 0.0);
        if now == 0 {
            assert!(deck.as_mut().unwrap().reject_at(1));
        }
    }
    assert!(g.confirm_action(id));
    apply_dinder_choice(&mut deck, id, Some(&ActionResult::Done), 2000);
    let deck = deck.as_mut().unwrap();
    assert!(deck.frame(2000, &mut |_| 0).chosen);
    assert_eq!(deck.frame(2500, &mut |_| 0).y, 1080.0);
}

pub(super) fn begin_ginga(g: &mut needy::game::Game, command: &str) {
    if command != "OdekakeGinga" {
        return;
    }
    g.flags.now_ending = true;
    g.flags.now_ending_name = Some("Ginga".into());
    g.windows.clean_all();
    g.shortcuts_enabled = false;
}

#[derive(Default)]
pub(super) struct StreamExit {
    pub(super) unread_sounds: super::status_reveal::UnreadSounds,
    reveal: Option<super::status_reveal::Reveal<()>>,
    penalty: Option<u64>,
    dispatch_at: Option<u64>,
    advance: Option<u64>,
}

impl StreamExit {
    pub(super) fn busy(&self) -> bool {
        self.dispatch_at.is_some() || self.reveal.is_some() || self.penalty.is_some() || self.advance.is_some()
    }

    pub(super) fn clean(&mut self, g: &mut needy::game::Game, now: u64) {
        if g.haishin_clean() {
            self.penalty = Some(now + u64::from(needy::live::FAST));
        }
    }

    pub(super) fn queue(&mut self, g: &mut needy::game::Game, runner: &mut Runner, now: u64) {
        runner.enqueue("Action_HaishinEnd");
        self.dispatch_at = Some(now + 1);
        self.clean(g, now);
    }

    pub(super) fn blocks_dispatch(&mut self, runner: &mut Runner, now: u64) -> bool {
        if let Some(at) = self.dispatch_at {
            let queue = runner.queued();
            if !queue.contains(&"Action_HaishinEnd") {
                self.dispatch_at = None;
            } else if queue.first() == Some(&"Action_HaishinEnd") {
                return now < at || runner.current.is_some();
            }
        }
        self.reveal.is_some() || self.advance.is_some()
    }

    pub(super) fn dispatch(
        &mut self,
        g: &mut needy::game::Game,
        tweets: &needy::master::Table,
        now: u64,
        sounds: &mut Vec<String>,
    ) -> Result<(), String> {
        self.dispatch_at = None;
        g.dispatch_haishin_rewards(tweets)?;
        if std::env::var_os("NEEDY_CUE_LOG").is_some() {
            eprintln!("CUE stream rewards at={now}");
        }
        g.windows.new_window("Webcam", true);
        if !g.tweet_queue.is_empty() {
            g.windows.new_window("Result", true);
        }
        g.windows.touched("TaskManager");
        self.reveal = Some(super::status_reveal::Reveal::start(g, (), now, sounds));
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn finish(
        &mut self,
        g: &mut needy::game::Game,
        tweets: &needy::master::Table,
        now: u64,
        sounds: &mut Vec<String>,
    ) -> Result<(), String> {
        self.clean(g, now);
        self.dispatch(g, tweets, now, sounds)
    }

    pub(super) fn update(
        &mut self,
        g: &mut needy::game::Game,
        runner: &mut Runner,
        now: u64,
        skip: bool,
        sounds: &mut Vec<String>,
    ) {
        if self.tick(g, now, skip, sounds) && std::mem::take(&mut g.notifications.clear_event_queue) {
            runner.clear();
        }
    }

    pub(super) fn tick(&mut self, g: &mut needy::game::Game, now: u64, skip: bool, sounds: &mut Vec<String>) -> bool {
        if self.penalty.is_some_and(|due| skip || now >= due) {
            self.penalty = None;
            self.unread_sounds.begin(g, now, sounds);
            g.midoku_tweet();
        }
        if let Some(reveal) = &mut self.reveal {
            if !reveal.tick(g, now, sounds) {
                return false;
            }
            self.reveal = None;
            let count = g.notifications.len() as u64;
            if count > 0 {
                g.windows.new_window("Jine", true);
                g.notifications.sync_windows(&g.windows);
            }
            self.advance = Some(now + count * u64::from(needy::live::MIDDLE));
            if count > 0 {
                return false;
            }
        }
        if self.penalty.is_none() && self.advance.is_some_and(|due| skip || now >= due) {
            self.advance = None;
            let before = g.notifications.len();
            g.finish_haishin_rewards();
            return g.notifications.len() > before;
        }
        false
    }
}

#[test]
fn stream_time_notice_clears_earlier_events_without_erasing_its_click() {
    use needy::status::StatusType::{DayIndex, DayPart};
    let mut g = needy::game::Game::new();
    g.status.set(DayIndex, 4);
    g.status.set(DayPart, 0);
    g.start_haishin("Zatudan", 1).unwrap();
    g.stream_started();
    let mut exit = StreamExit::default();
    let mut sounds = vec![];
    let mut runner = Runner::new();
    exit.finish(&mut g, &needy::master::tweet(), 0, &mut sounds).unwrap();
    runner.enqueue("Event_CheckBGM");
    exit.update(&mut g, &mut runner, 1250, false, &mut sounds);
    assert_eq!(runner.queued(), ["Event_CheckBGM"]);
    exit.update(&mut g, &mut runner, 2050, false, &mut sounds);
    assert!(runner.queued().is_empty());
    let mut notes = std::mem::take(&mut g.notifications);
    let click = notes.click(notes.list()[0].id, &mut g).unwrap();
    g.notifications = notes;
    for event in click.events {
        runner.enqueue(&event);
    }
    exit.update(&mut g, &mut runner, 2051, false, &mut sounds);
    assert_eq!(runner.queued(), ["TimePassing1"]);
}

#[test]
fn stream_rewards_wait_for_their_turn_without_delaying_unread_reactions() {
    use needy::status::StatusType::{DayIndex, DayPart, Stress};
    let mut g = needy::game::Game::new();
    g.status.set(DayIndex, 4);
    g.status.set(DayPart, 0);
    g.start_haishin("Zatudan", 1).unwrap();
    g.stream_started();
    g.this_turn_midoku = true;
    let mut runner = Runner::new();
    let mut exit = StreamExit::default();
    let mut sounds = vec![];
    runner.enqueue("Event_CheckBGM");
    exit.queue(&mut g, &mut runner, 100);
    assert!(exit.busy() && !g.moved && !g.this_turn_midoku);
    assert_eq!(g.midokumushi, 1);
    assert!(!exit.blocks_dispatch(&mut runner, 100));
    assert!(!runner.take_haishin_end());
    assert_eq!(runner.start_next_pc(&mut g).unwrap().event, "Event_CheckBGM");
    assert!(exit.blocks_dispatch(&mut runner, 101));
    let stress = g.status.get(Stress);
    exit.tick(&mut g, 1200, false, &mut sounds);
    assert_eq!(g.status.get(Stress), stress + 4);
    assert!(g.day_action_history.is_empty());
    runner.finish(&mut g);
    assert!(!exit.blocks_dispatch(&mut runner, 1500));
    assert!(runner.take_haishin_end());
    exit.dispatch(&mut g, &needy::master::tweet(), 1500, &mut sounds)
        .unwrap();
    assert!(exit.blocks_dispatch(&mut runner, 1501));
    assert!(!runner.take_haishin_end());
    assert_eq!(g.day_action_history, ["Zatudan_1"]);
    assert_eq!(g.midokumushi, 1);
    exit.tick(&mut g, 2749, true, &mut sounds);
    assert_eq!(g.status.get(Stress), stress + 4);
    exit.tick(&mut g, 2750, false, &mut sounds);
    assert_eq!(g.status.get(Stress), stress + 24);
    exit.tick(&mut g, 3550, false, &mut sounds);
    assert_eq!(g.notifications.list()[0].kind, needy::notifications::Kind::Poketter);
    assert_eq!(exit.advance, Some(5750));
    exit.tick(&mut g, 5749, false, &mut sounds);
    assert!(exit.busy() && !g.awaiting_notification());
    exit.tick(&mut g, 5750, false, &mut sounds);
    assert!(!exit.busy() && g.awaiting_notification());
}

#[test]
fn fifth_unread_cancels_stream_rewards_still_in_the_queue() {
    let mut g = needy::game::Game::new();
    g.start_haishin("Zatudan", 1).unwrap();
    g.stream_started();
    g.this_turn_midoku = true;
    g.midokumushi = 4;
    let mut runner = Runner::new();
    let mut exit = StreamExit::default();
    exit.queue(&mut g, &mut runner, 100);
    exit.tick(&mut g, 101, true, &mut vec![]);
    assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jine"));
    super::endings::JineFinale::default().tick(101, &mut g, &mut runner, &mut vec![]);
    assert!(!exit.blocks_dispatch(&mut runner, 101));
    assert!(!runner.take_haishin_end() && !exit.busy());
    assert!(g.day_action_history.is_empty() && !g.awaiting_notification());
}

#[test]
fn stream_reward_queue_waits_one_millisecond_and_respects_cancellation() {
    let mut g = needy::game::Game::new();
    let mut runner = Runner::new();
    let mut exit = StreamExit::default();
    exit.queue(&mut g, &mut runner, 100);
    assert!(exit.blocks_dispatch(&mut runner, 100));
    assert!(!exit.blocks_dispatch(&mut runner, 101));
    runner.clear();
    assert!(!exit.blocks_dispatch(&mut runner, 102));
    assert!(!exit.busy() && g.day_action_history.is_empty());
}

#[test]
fn stream_exit_keeps_previews_when_ending_dialog_blocks_jine_restore() {
    use needy::status::StatusType::{DayIndex, DayPart};
    let mut g = needy::game::Game::new();
    g.status.set(DayIndex, 4);
    g.status.set(DayPart, 0);
    g.start_haishin("Zatudan", 1).unwrap();
    g.stream_started();
    g.windows.new_window("TaskManager", false);
    g.windows.close_app("Webcam");
    g.windows.close_app("Result");
    g.windows.take_sounds();
    let mut exit = StreamExit::default();
    let mut sounds = vec![];
    exit.finish(&mut g, &needy::master::tweet(), 0, &mut sounds).unwrap();
    assert!(g.windows.is_app_open("Webcam") && g.windows.is_app_open("Result"));
    assert_eq!(g.windows.take_sounds().iter().filter(|&&s| s == "SE_kari").count(), 2);
    exit.tick(&mut g, 1250, false, &mut sounds);
    g.windows.new_window("Jine", false);
    g.windows.minimize("Jine");
    g.windows.new_window("EndingDialog", false);
    let mut notes = std::mem::take(&mut g.notifications);
    notes.on_jine_message(&mut g, false, "blocked");
    g.notifications = notes;
    let id = g.notifications.list()[0].id;
    g.windows.take_sounds();
    exit.tick(&mut g, 2050, false, &mut sounds);
    assert_eq!(exit.advance, Some(4250));
    assert!(!g.windows.is_app_open("Jine"));
    assert_eq!(g.notifications.list().first().map(|n| n.id), Some(id));
    assert!(g.windows.take_sounds().is_empty());
    g.windows.close("EndingDialog");
    g.windows.touched("Jine");
    g.notifications.sync_windows(&g.windows);
    assert!(g.notifications.is_empty());
}

#[test]
fn prepared_day18_stream_exit_matches_unity_preview_waits() {
    use needy::status::StatusType::{DayIndex, DayPart, Follower, Love, Stress, Yami};
    let tweets = needy::master::tweet();
    for previews in [0, 2] {
        let mut g = needy::game::Game::new();
        for (ty, value) in [
            (DayIndex, 18),
            (DayPart, 0),
            (Follower, 1001),
            (Stress, 15),
            (Love, 40),
            (Yami, 15),
        ] {
            g.status.set(ty, value);
        }
        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        g.this_turn_midoku = previews > 0;
        let mut notes = std::mem::take(&mut g.notifications);
        for _ in 0..previews {
            notes.on_jine_message(&mut g, false, "qa");
        }
        g.notifications = notes;
        let mut runner = Runner::new();
        let mut exit = StreamExit::default();
        let mut sounds = vec![];
        exit.queue(&mut g, &mut runner, 0);
        assert!(exit.blocks_dispatch(&mut runner, 0));
        assert!(!exit.blocks_dispatch(&mut runner, 33));
        assert!(runner.take_haishin_end());
        exit.dispatch(&mut g, &tweets, 33, &mut sounds).unwrap();
        assert_eq!(sounds, ["SE_renewal"]);
        let mut opened = None;
        let mut notice = None;
        for ms in 34..8000 {
            exit.update(&mut g, &mut runner, ms, false, &mut sounds);
            if ms == 1099 {
                assert_eq!(g.status.get(Love), 40);
            }
            if ms == 1100 {
                assert_eq!(g.status.get(Love), if previews == 0 { 40 } else { 35 });
            }
            if g.windows.is_app_open("Jine") {
                opened.get_or_insert(ms);
            }
            if g.awaiting_notification() {
                notice = Some(ms);
                break;
            }
        }
        assert_eq!(opened, (previews > 0).then_some(2883));
        assert_eq!(notice, Some(2883 + 2200 * previews));
    }
}

#[test]
fn stream_notification_delay_counts_jine_previews_before_dismissal() {
    use needy::status::StatusType::{DayIndex, DayPart};
    let tweets = needy::master::tweet();
    for (ignored, skip) in [(0, false), (0, true), (4, false)] {
        let mut g = needy::game::Game::new();
        g.status.set(DayIndex, 4);
        g.status.set(DayPart, 0);
        g.midokumushi = ignored;
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "unread");
        g.notifications = notes;
        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        let mut exit = StreamExit::default();
        let mut sounds = vec![];
        exit.finish(&mut g, &tweets, 0, &mut sounds).unwrap();
        exit.tick(&mut g, 1100, false, &mut sounds);
        exit.tick(&mut g, 1250, false, &mut sounds);
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "first");
        notes.on_jine_message(&mut g, false, "second");
        g.notifications = notes;
        assert_eq!(g.notifications.len(), 2);
        g.windows.take_sounds();
        exit.tick(&mut g, 2050, skip, &mut sounds);
        assert!(g.windows.is_app_open("Jine") && g.notifications.is_empty());
        assert_eq!(g.windows.take_sounds(), ["SE_kari"]);
        assert!(exit.busy() && g.moved);
        if !skip {
            exit.tick(&mut g, 6449, false, &mut sounds);
            assert!(exit.busy() && g.moved && !g.awaiting_notification());
        }
        exit.tick(&mut g, if skip { 2051 } else { 6450 }, skip, &mut sounds);
        assert!(!exit.busy() && !g.moved);
        assert_eq!(g.awaiting_notification(), ignored != 4);
    }
}

#[test]
fn stream_penalty_and_rewards_clamp_in_time_order_after_a_long_frame() {
    use needy::status::StatusType::*;
    let mut g = needy::game::Game::new();
    g.status.set(DayIndex, 4);
    g.status.set(DayPart, 0);
    g.status.set(Stress, 97);
    g.status.set(Love, 2);
    let mut notes = std::mem::take(&mut g.notifications);
    notes.on_jine_message(&mut g, false, "unread");
    g.notifications = notes;
    g.start_haishin("Zatudan", 1).unwrap();
    g.stream_started();
    let mut sounds = vec![];
    let mut exit = StreamExit::default();
    exit.finish(&mut g, &needy::master::tweet(), 0, &mut sounds).unwrap();
    exit.tick(&mut g, 1250, false, &mut sounds);
    assert_eq!((g.status.get(Stress), g.status.get(Love)), (100, 0));
    assert_eq!(sounds, ["SE_renewal", "SE_renewal", "SE_renewal", "SE_stress_up_lv3"]);
    assert!(!g.awaiting_notification());
    exit.tick(&mut g, 2050, false, &mut sounds);
    assert!(g.awaiting_notification());
    assert_eq!(g.midokumushi, 1);
}

#[test]
fn stream_unread_delay_skip_and_cleanup() {
    use needy::status::StatusType::{DayIndex, DayPart, Love, Stress};
    let tweets = needy::master::tweet();
    for (count, clean, skip) in [(0, false, false), (4, false, true), (0, true, true)] {
        let mut g = needy::game::Game::new();
        g.status.set(DayIndex, 4);
        g.status.set(DayPart, 0);
        g.status.set(needy::status::StatusType::Follower, 1000);
        g.midokumushi = count;
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "Event_Hairstyle_JINE001");
        g.notifications = notes;
        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        let mut exit = StreamExit::default();
        let mut sounds = vec![];
        if clean {
            exit.clean(&mut g, 100);
            assert!(g.day_action_history.is_empty());
        } else {
            exit.finish(&mut g, &tweets, 100, &mut sounds).unwrap();
            assert_eq!(sounds, ["SE_renewal"]);
        }
        let stats = |g: &needy::game::Game| (g.status.get(Stress), g.status.get(Love));
        let (stress, love) = stats(&g);
        exit.tick(&mut g, 1199, false, &mut sounds);
        assert_eq!(stats(&g), (stress, love));
        assert!(exit.busy() && !g.awaiting_notification());
        assert_eq!(g.midokumushi, count + 1);
        assert!(!g.this_turn_midoku);
        assert_eq!(g.moved, !clean);
        exit.tick(&mut g, if skip { 1199 } else { 1200 }, skip, &mut sounds);
        assert_eq!(stats(&g), (stress + 4, love - 5));
        assert!(!g.awaiting_notification());
        exit.tick(&mut g, 1350, false, &mut sounds);
        if !clean {
            assert_eq!(sounds, ["SE_renewal", "SE_renewal", "SE_renewal", "SE_status_up"]);
            assert_eq!(stats(&g), (stress + 4, love - 5));
        }
        exit.tick(&mut g, 6000, false, &mut sounds);
        if !clean {
            assert_eq!(sounds[4..], ["SE_stress_up_lv3"]);
            exit.tick(&mut g, 6799, true, &mut sounds);
            assert!(exit.busy() && g.moved);
            assert!(!g.awaiting_notification());
            exit.tick(&mut g, 6800, false, &mut sounds);
        }
        assert!(!exit.busy());
        assert!(!g.moved);
        assert_eq!(g.status.get(Stress), stress + if clean { 4 } else { 24 });
        assert_eq!(g.awaiting_notification(), !clean && count != 4);
        assert_eq!(g.flags.now_ending_name.as_deref(), (count == 4).then_some("Jine"));
        assert_eq!(
            g.tweet_queue
                .iter()
                .filter(|t| t.0.starts_with("Tweet_Midokumushi"))
                .count(),
            1
        );
    }
}

pub(super) fn orphaned_overnight_posts(g: &needy::game::Game, runner: &Runner) -> bool {
    g.pending_day_notifier
        && !g.flags.now_ending
        && !g.in_night_bonus
        && runner.current.is_none()
        && runner.queued().is_empty()
        && !g.tweet_queue.is_empty()
        && !g.windows.is_app_open("Result")
        && !g
            .notifications
            .list()
            .iter()
            .any(|n| n.kind == needy::notifications::Kind::Poketter)
}

#[test]
fn day22_topstreamer_recovers_unreachable_posts_after_last_line() {
    use needy::status::StatusType::{DayIndex, DayPart, Follower};
    let mut g = needy::game::Game::new();
    g.status.set(DayIndex, 22);
    g.status.set(DayPart, 2);
    g.status.set(Follower, 1_099_250);
    let mut runner = Runner::new();
    for event in g.run_time_passing_event(1) {
        runner.enqueue(&event);
    }
    assert!(g.pending_day_notifier);
    let mut last = String::new();
    while runner.start_next_pc(&mut g).is_some() {
        while let Some(step) = runner
            .current
            .as_ref()
            .and_then(|a| a.dialogue.as_ref())
            .and_then(|d| d.current())
        {
            let needy::dialogue::Step::Say(line) = step else {
                panic!("unexpected prompt")
            };
            last = line.id.clone();
            runner.advance();
        }
        runner.finish(&mut g).unwrap();
    }
    assert_eq!(last, "Scenario_topstreamer_yadakenjoikeike_LINE005");
    g.tweet_queue.push(("Tweet180".into(), true, 22));
    g.day_notifier_tick(true, false);
    assert!(!g.awaiting_notification());
    assert!(orphaned_overnight_posts(&g, &runner));
    assert_eq!(g.shoot_all_tweets().len(), 1);
    g.day_notifier_tick(true, true);
    g.day_notifier_tick(true, true);
    assert_eq!(g.notifications.list().len(), 1);
    let mut notes = std::mem::take(&mut g.notifications);
    let id = notes.list()[0].id;
    let click = notes.click(id, &mut g).unwrap();
    g.notifications = notes;
    assert_eq!(click.events, ["DayPassing"]);
    runner.enqueue(&click.events[0]);
    runner.start_next_pc(&mut g).unwrap();
    runner.finish(&mut g).unwrap();
    assert_eq!((g.status.get(DayIndex), g.status.get(DayPart)), (23, 0));
}

pub(super) enum ResultWait {
    Opening(u64),
    Reading(u64),
    Finished,
}

impl ResultWait {
    pub(super) fn new(now: u64, has_posts: bool) -> Self {
        if has_posts {
            Self::Opening(now + u64::from(needy::live::MIDDLE))
        } else {
            Self::Finished
        }
    }

    pub(super) fn ready(&mut self, now: u64, click: bool, remaining: usize) -> bool {
        use needy::live::{MIDDLE, SLOW};
        match *self {
            Self::Opening(due) if click || now >= due => {
                let delay = u64::from(MIDDLE) + remaining as u64 * u64::from(SLOW);
                *self = Self::Reading(now + delay);
                if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                    eprintln!("RESULT reading at={now} remaining={remaining} delay={delay}");
                }
            }
            Self::Reading(due) if click || now >= due => {
                *self = Self::Finished;
                if std::env::var_os("NEEDY_CUE_LOG").is_some() {
                    eprintln!("RESULT finished at={now} due={due}");
                }
            }
            _ => {}
        }
        matches!(self, Self::Finished) && remaining == 0
    }
}

#[test]
fn result_wait_samples_the_queue_after_opening_and_consumes_one_click_per_wait() {
    assert!(ResultWait::new(0, false).ready(0, false, 0));
    for remaining in 0..=2 {
        let mut wait = ResultWait::new(100, true);
        assert!(!wait.ready(2299, false, 2));
        assert!(!wait.ready(2300, false, remaining));
        let due = 4500 + remaining as u64 * 4400;
        assert!(!wait.ready(due - 1, false, 0));
        assert!(wait.ready(due, false, 0));
    }
    let mut wait = ResultWait::new(100, true);
    assert!(!wait.ready(110, true, 1));
    assert!(!wait.ready(120, false, 0));
    assert!(wait.ready(130, true, 0));
    let mut busy = ResultWait::new(0, true);
    assert!(!busy.ready(1, true, 1));
    assert!(!busy.ready(2, true, 1));
    assert!(busy.ready(3, false, 0));
}

pub(super) fn result_queue_stalled(game: &needy::game::Game) -> bool {
    !game.tweet_queue.is_empty() && !game.windows.is_app_open("Result")
}

#[test]
fn staged_action_waits_for_repeated_posts_until_result_closes() {
    let mut game = needy::game::Game::new();
    let post = ("Tweet180".to_owned(), true, 18);
    game.tweet_queue.push(post.clone());
    game.windows.new_window("Result", false);
    assert!(!result_queue_stalled(&game));
    game.windows.minimize("Result");
    assert!(result_queue_stalled(&game));
    game.windows.touched("Result");
    game.tweet_queue.push(post);
    assert!(!result_queue_stalled(&game));
    game.windows.close_app("Result");
    assert!(result_queue_stalled(&game));
    assert_eq!(game.shoot_all_tweets().len(), 2);
    assert!(!result_queue_stalled(&game));
}

pub(super) fn open_broadcast(g: &mut needy::game::Game) {
    g.windows.close_app("Login");
    g.windows.new_window("Broadcast", false);
    g.windows.uncloseable("Broadcast");
    g.windows.unmovable("Broadcast");
}

pub(super) fn enq(r: &mut Runner, q: &mut Vec<String>, n: &str) {
    if n == "Ending_Needy" || (n.starts_with("Ending_") && needy::ending_script::Playback::start(n).is_some()) {
        q.push(n.to_string());
    } else {
        r.enqueue(n);
    }
}

pub(super) fn action_block_text(b: needy::game::ActionBlock) -> String {
    use needy::game::ActionBlock::*;
    match b {
        Invisible => "Это действие сейчас недоступно".into(),
        Ending => "Идёт концовка".into(),
        AwaitingTimePass => "Сначала нажмите уведомление «дальше»".into(),
        Moved => "Действие уже выполняется".into(),
        UnknownCommand => "Нет такой команды".into(),
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum ActionWait {
    #[default]
    Timed,
    Single,
    Game,
    Egosa,
}

impl ActionWait {
    pub(super) fn for_command(id: &str) -> Self {
        match id {
            "InternetPoketterF0Y3" => Self::Egosa,
            "EntameGame" => Self::Game,
            "InternetYoutube"
            | "Internet2chY12"
            | "Internet2chY3"
            | "Internet2chY45"
            | "InternetPoketterF0Y12"
            | "InternetPoketterF0Y45"
            | "InternetPoketterF1Y12"
            | "InternetPoketterF1Y3"
            | "InternetPoketterF1Y45"
            | "InternetPoketterPoem"
            | "DarknessS1"
            | "OkusuriDaypassModerate"
            | "OkusuriPuronModerate"
            | "PlayIchatukuTalk" => Self::Single,
            _ => Self::Timed,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct ActionPost {
    pub(super) due: u64,
    pub(super) wait: ActionWait,
    pub(super) tweet: String,
    pub(super) hinted: Vec<String>,
    pub(super) timepass: bool,

    pub(super) ending: Option<String>,

    pub(super) love_step: bool,
}

impl ActionPost {
    pub(super) fn tick_wait(&mut self, queue: &mut [(u64, needy::actionfx::Fx)], now: u64, click: bool) -> bool {
        use needy::actionfx::Fx;
        match self.wait {
            ActionWait::Timed => return false,
            ActionWait::Single | ActionWait::Game => {
                if !click {
                    return false;
                }
                if self.wait == ActionWait::Game {
                    if let Some((at, _)) = queue
                        .iter_mut()
                        .find(|(at, fx)| *at == self.due && matches!(fx, Fx::Stop(id) if id == "SE_gamePlay"))
                    {
                        *at = now;
                    }
                }
                self.due = now;
                return true;
            }
            ActionWait::Egosa => {}
        }
        if let Some((at, _)) = queue
            .iter_mut()
            .find(|(_, fx)| matches!(fx, Fx::Window(app) if app == "EgosaResult"))
        {
            if !click && now < *at {
                return false;
            }
            self.due = now + self.due.saturating_sub(*at);
            *at = now;
        } else if click {
            self.due = now;
        }
        click
    }
}

#[test]
fn action_post_single_wait_skips_on_click_and_keeps_unrelated_effects() {
    use needy::actionfx::{duration_ms, effects, Fx};
    let st = needy::status::StatusManager::new();
    for (duration, commands) in [
        (
            4400,
            &[
                "InternetYoutube",
                "EntameGame",
                "Internet2chY12",
                "Internet2chY3",
                "Internet2chY45",
            ][..],
        ),
        (
            2200,
            &[
                "InternetPoketterF0Y12",
                "InternetPoketterF0Y45",
                "InternetPoketterF1Y12",
                "InternetPoketterF1Y3",
                "InternetPoketterF1Y45",
                "InternetPoketterPoem",
                "DarknessS1",
                "OkusuriDaypassModerate",
                "OkusuriPuronModerate",
                "PlayIchatukuTalk",
            ][..],
        ),
    ] {
        for &id in commands {
            assert_eq!(duration_ms(id, &st, false), duration, "{id}");
            let due = 100 + u64::from(duration);
            let mut post = ActionPost {
                due,
                wait: ActionWait::for_command(id),
                ..Default::default()
            };
            let mut queue: Vec<_> = effects(id, &st, false, &mut |_| unreachable!())
                .into_iter()
                .map(|(at, fx)| (100 + u64::from(at), fx))
                .collect();
            let stop = Fx::Stop("SE_gamePlay".into());
            if id == "EntameGame" {
                assert!(queue.contains(&(due, stop.clone())));
            }
            queue.push((due + 1, stop.clone()));
            queue.push((due, Fx::StopAll));
            let mut expected = queue.clone();
            if id == "EntameGame" {
                expected.iter_mut().find(|(_, fx)| *fx == stop).unwrap().0 = 200;
            }
            assert!(!post.tick_wait(&mut queue, 150, false));
            assert_eq!(post.due, due);
            assert!(post.tick_wait(&mut queue, 200, true), "{id}");
            assert_eq!(post.due, 200);
            assert_eq!(queue, expected, "{id}");
        }
    }
}

#[test]
fn action_post_does_not_skip_complex_actions() {
    for id in [
        "InternetDeai2",
        "SleepToNight1",
        "DarknessS2",
        "PlayMakeLove",
        "OkusuriPuronOverdoseY3",
        "Inran",
    ] {
        let mut post = ActionPost {
            due: 5000,
            wait: ActionWait::for_command(id),
            ..Default::default()
        };
        assert!(!post.tick_wait(&mut [], 200, true), "{id}");
        assert_eq!(post.due, 5000);
    }
}

#[test]
fn egosa_click_skips_one_wait_even_before_search_animation_finishes() {
    use needy::actionfx::{duration_ms, effects, Fx};
    let id = "InternetPoketterF0Y3";
    let st = needy::status::StatusManager::new();
    let mut queue: Vec<_> = effects(id, &st, false, &mut |_| unreachable!())
        .into_iter()
        .map(|(at, fx)| (100 + u64::from(at), fx))
        .collect();
    let mut post = ActionPost {
        wait: ActionWait::for_command(id),
        due: 100 + u64::from(duration_ms(id, &st, false)),
        ..Default::default()
    };
    assert!(!post.tick_wait(&mut queue, 150, false));
    assert_eq!(post.due, 15500);
    assert!(post.tick_wait(&mut queue, 200, true));
    assert_eq!(queue[0].0, 100);
    assert_eq!(queue[1], (200, Fx::Window("EgosaResult".into())));
    assert_eq!(post.due, 13400);
    queue.clear();
    assert!(!post.tick_wait(&mut queue, 210, false));
    assert_eq!(post.due, 13400);
    assert!(post.tick_wait(&mut queue, 220, true));
    assert_eq!(post.due, 220);
}

#[test]
fn egosa_second_wait_starts_when_window_opens_even_on_slow_frames() {
    use needy::actionfx::Fx;
    for now in [2200, 16000] {
        let mut queue = [(2200, Fx::Window("EgosaResult".into()))];
        let mut post = ActionPost {
            due: 15400,
            ..Default::default()
        };
        assert!(!post.tick_wait(&mut queue, 100, true));
        assert_eq!((queue[0].0, post.due), (2200, 15400));
        post.wait = ActionWait::Egosa;
        assert!(post.tick_wait(&mut queue, now, true));
        assert_eq!(post.due, now + 13200);
        assert!(!post.tick_wait(&mut [], now + 13199, false));
        assert_eq!(post.due, now + 13200);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NadeTask {
    pub(super) id: String,
    pub(super) seen: u32,
    pub(super) need: u32,
}

impl NadeTask {
    pub(super) fn ready(id: &str, due: u64, now: u64, click: bool, g: &mut needy::game::Game) -> Option<Self> {
        if now < due && (!click || due - now >= u64::from(needy::live::FAST)) {
            return None;
        }
        g.windows.new_window("Webcam", true);
        g.windows.uncloseable("Webcam");
        Some(Self::new(id))
    }

    pub(super) fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            seen: 0,
            need: 3,
        }
    }

    pub(super) fn nade(&mut self) -> bool {
        if self.seen >= self.need {
            return false;
        }
        self.seen += 1;
        self.seen >= self.need
    }
}

#[test]
fn nade_wait_can_be_skipped_before_counting_three_pats() {
    for (id, click) in [("PlayIchatukuKizu", true), ("PlayIchatukuIchatuku", false)] {
        let mut g = needy::game::Game::new();
        let body = g.begin_staged_action(id, true, false).unwrap();
        assert!(!g.commands_enabled && !g.shortcuts_enabled);
        g.windows.close_app("Webcam");
        assert!(NadeTask::ready(id, 1100, 0, true, &mut g).is_none());
        assert!(NadeTask::ready(id, 1100, 1099, false, &mut g).is_none());
        assert!(!g.windows.is_app_open("Webcam"));
        let mut task = NadeTask::ready(id, 1100, if click { 1099 } else { 1100 }, click, &mut g).unwrap();
        assert!(!g.windows.get("Webcam").unwrap().closeable);
        assert_eq!(task.seen, 0);
        assert_eq!(
            [task.nade(), task.nade(), task.nade(), task.nade()],
            [false, false, true, false]
        );
        let love = g.status.get(needy::status::StatusType::Love);
        let rewards = g.finish_rest_body(body).unwrap();
        assert_eq!(g.status.get(needy::status::StatusType::Love), love);
        assert!(g.apply_staged_rewards(rewards));
        assert!(g.status.get(needy::status::StatusType::Love) > love);
        assert_eq!(g.day_action_history, [id]);
    }
}

pub(super) fn tutorial_holds_turn(event: &str) -> bool {
    matches!(
        event,
        "Scenario_loop1_day0_night"
            | "Scenario_loop1_day0_night_AfterLogin"
            | "Scenario_loop1_day0_night_AfterHaisin"
            | "Scenario_loop1_day1_day"
    )
}

pub(super) fn is_love_action(id: &str) -> bool {
    matches!(id, "PlayMakeLove" | "PlayKimeLove")
}

pub(super) fn stages_rewards(id: &str, love_count: i32) -> bool {
    id != "OdekakeGinga" && !(is_love_action(id) && love_count >= 6)
}

#[test]
fn ordinary_commands_wait_for_rewards_without_unread_messages() {
    use needy::status::StatusType::*;
    for id in [
        "InternetYoutube",
        "EntameGame",
        "InternetDeai2",
        "OkusuriPsyche",
        "PlayIchatukuTalk",
    ] {
        let mut g = needy::game::Game::new();
        g.status.set(DayIndex, 2);
        g.status.set(DayPart, 0);
        assert!(stages_rewards(id, 6));
        let body = g.begin_staged_action(id, false, false).unwrap();
        assert!(!g.this_turn_midoku && !g.awaiting_notification());
        let rewards = g.finish_rest_body(body).unwrap();
        assert!(!g.awaiting_notification());
        assert!(g.finish_rest_rewards(rewards));
        assert!(!g.awaiting_notification());
        g.finish_action_turn();
        assert!(g.awaiting_notification());
    }
    for id in ["PlayMakeLove", "PlayKimeLove"] {
        assert!(stages_rewards(id, 5));
        assert!(!stages_rewards(id, 6));
    }
    assert!(!stages_rewards("OdekakeGinga", 0));
}

pub(super) fn is_nade_action(id: &str) -> bool {
    matches!(id, "PlayIchatukuIchatuku" | "PlayIchatukuKizu")
}

pub(super) fn is_badtrip_od(id: &str) -> bool {
    matches!(
        id,
        "OkusuriDaypassOverdoseY1" | "OkusuriPuronOverdoseY2" | "OkusuriHiPuronOverdoseY3"
    )
}
