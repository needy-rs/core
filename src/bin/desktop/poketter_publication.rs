use needy::master::Table;
use needy::poketter::{Pools, QueuedEngagement, Timeline};
use needy::stream::Lang;
use needy::{game::Game, scene, status::StatusType};

#[derive(Default)]
pub(super) struct Publication {
    next_ms: Option<u64>,
    reading_ms: u64,
    hold_ms: u64,
    result_pending: usize,
}

impl Publication {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn loading(&self) -> bool {
        self.next_ms.is_some()
    }

    pub(super) fn start(&mut self, game: &Game, now_ms: u64) {
        if !game.windows.is_app_open("Poketter") {
            return;
        }
        self.result_pending = 0;
        self.schedule(game, now_ms);
    }

    fn schedule(&mut self, game: &Game, now_ms: u64) {
        if game.tweet_queue.is_empty() {
            self.next_ms = None;
        } else if !self.loading() {
            self.next_ms = Some(self.hold_ms.max(now_ms) + (scene::POKE_SPAWN_S * 1000.0).round() as u64);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn advance(
        &mut self,
        game: &mut Game,
        feed: &mut super::PokeFeed,
        result_running: bool,
        now_ms: u64,
        clicked: bool,
        timeline: &mut Timeline,
        result: &Timeline,
        tweets: &Table,
        replies: &Table,
        pools: &Pools,
        lang: Lang,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> bool {
        let retry = game.notifications.take_poketter_retry();
        let open = game.windows.is_app_open("Poketter");
        let minimized = game
            .windows
            .get("Poketter")
            .is_some_and(|w| w.state == needy::windows::State::Minimized);
        if !(open || minimized && (self.loading() || now_ms < self.hold_ms)) {
            self.clear();
            return false;
        }
        if result_running {
            self.clear();
            self.result_pending = game.tweet_queue.len();
            return false;
        }
        if game.tweet_queue.is_empty() {
            self.next_ms = None;
        }
        let waiting = self.next_ms;
        if !open {
            self.schedule(game, now_ms);
        } else if !game.windows.is_app_open("Result") || retry || game.tweet_queue.len() > self.result_pending {
            self.start(game, now_ms);
        } else {
            self.result_pending = game.tweet_queue.len();
        }
        if now_ms < self.hold_ms {
            if clicked && now_ms >= self.reading_ms {
                if let Some(key) = &feed.active {
                    *feed.reading_skips.entry(key.clone()).or_default() += (self.hold_ms - now_ms) as f32 / 1000.0;
                }
                self.next_ms = self.next_ms.map(|ms| ms.saturating_sub(self.hold_ms - now_ms));
                self.hold_ms = now_ms;
            }
            return false;
        }
        let Some(deadline) = waiting else { return false };
        if !clicked && now_ms < deadline {
            return false;
        }
        self.next_ms = None;
        let (id, public, day) = game.tweet_queue[0].clone();
        let action = game.queued_tweet_action(0);
        let engagement = game.queued_tweet_engagement(0);
        let before = timeline.tweets.len();
        let followers = game
            .queued_tweet_followers(0)
            .unwrap_or(game.status.get(StatusType::Follower));
        publish_preview(
            timeline, result, tweets, replies, pools, &id, public, day, action, followers, engagement, lang, roll,
        );
        game.publish_queued_tweet(0);
        if timeline.tweets.len() == before {
            self.schedule(game, now_ms);
            return false;
        }
        let len = scene::poke_text_len(&timeline.tweets[0].text);
        self.reading_ms = now_ms + (scene::poke_cell_show_duration(0) * 1000.0).round() as u64;
        self.hold_ms = now_ms + (scene::poke_cell_show_duration(len) * 1000.0).round() as u64;
        self.schedule(game, now_ms);
        let key = (id, public);
        feed.static_ids.remove(&key);
        feed.reading_skips.remove(&key);
        feed.births.insert(key.clone(), now_ms as f64 / 1000.0);
        feed.active = Some(key);
        true
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn publish_preview(
    timeline: &mut Timeline,
    result: &Timeline,
    tweets: &Table,
    replies: &Table,
    pools: &Pools,
    id: &str,
    public: bool,
    day: i32,
    action: Option<&str>,
    followers: i32,
    engagement: Option<&QueuedEngagement>,
    lang: Lang,
    roll: &mut dyn FnMut(u32) -> u32,
) {
    if let Some(post) = result.tweets.iter().find(|t| {
        t.id == id
            && t.omote == public
            && t.day == Some(needy::poketter::publication_day(id, day))
            && action.is_none_or(|cmd| t.cmd == if cmd == "None" { "" } else { cmd })
            && engagement
                .is_none_or(|e| t.rt == e.rt && t.fav == e.fav && t.replies.iter().map(|r| &r.id).eq(e.replies.iter()))
    }) {
        timeline.publish(post.clone());
    } else {
        post_queued(
            timeline, tweets, replies, pools, id, public, day, action, followers, engagement, lang, roll,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn post_queued(
    timeline: &mut Timeline,
    tweets: &Table,
    replies: &Table,
    pools: &Pools,
    id: &str,
    public: bool,
    day: i32,
    action: Option<&str>,
    followers: i32,
    engagement: Option<&QueuedEngagement>,
    lang: Lang,
    roll: &mut dyn FnMut(u32) -> u32,
) {
    let selected = if engagement.is_some() {
        Vec::new()
    } else {
        pools.for_tweet(id, followers, public, roll)
    };
    timeline.post_on(
        (day, action, Some(followers), engagement),
        tweets,
        replies,
        id,
        &selected,
        public,
        lang,
        followers,
        roll,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_click_waits_for_fast_and_publishes_one_variant_per_spawn() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let first = g.tweet_queue[0].clone();
        let second = g.tweet_queue[1].clone();
        let mut notes = std::mem::take(&mut g.notifications);
        let id = notes.list()[0].id;
        assert!(notes.click(id, &mut g).unwrap().shoot_tweets);
        g.notifications = notes;
        let mut state = Publication::default();
        state.start(&g, 100);
        let mut feed = super::super::PokeFeed::default();
        let mut timeline = Timeline::default();
        let mut step = |g: &mut Game, ms, clicked| {
            state.advance(
                g,
                &mut feed,
                false,
                ms,
                clicked,
                &mut timeline,
                &Timeline::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0,
            )
        };
        assert!(!step(&mut g, 1199, false));
        assert!(g.tweet_history.is_empty());
        assert!(step(&mut g, 1200, false));
        assert_eq!(g.tweet_queue, [second.clone()]);
        assert!(!step(&mut g, 1201, true));
        assert!(!step(&mut g, 2500, true));
        assert!(step(&mut g, 2501, true));
        assert!(!step(&mut g, 9000, false));
        assert_eq!(g.tweet_history, [first.0]);
        assert!(g.tweet_queue.is_empty() && !state.loading());
        assert_eq!(timeline.tweets.len(), 2);
        assert_eq!(
            (timeline.tweets[0].omote, timeline.tweets[1].omote),
            (second.1, first.1)
        );
        assert_eq!(feed.births.len(), 2);
    }

    #[test]
    fn both_windows_retry_respects_result_ownership_and_minimized_poketter() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        for mode in ["idle", "running", "minimized"] {
            let mut g = Game::new();
            g.status.set(StatusType::DayIndex, 3);
            g.windows.new_window("Poketter", false);
            g.windows.new_window("Result", false);
            g.add_tweet(&tweets, "Tweet_Midokumushi001");
            assert!(g.windows.is_app_active("Poketter") && g.notifications.is_empty());
            if mode == "minimized" {
                g.windows.minimize("Poketter");
            }
            let mut state = Publication::default();
            let mut feed = super::super::PokeFeed::default();
            let mut timeline = Timeline::default();
            let mut step = |state: &mut Publication, g: &mut Game, ms, click| {
                state.advance(
                    g,
                    &mut feed,
                    mode == "running",
                    ms,
                    click,
                    &mut timeline,
                    &Timeline::default(),
                    &tweets,
                    &replies,
                    &pools,
                    Lang::Jp,
                    &mut |_| 0,
                )
            };
            g.tick_time_delta(1199);
            assert!(!step(&mut state, &mut g, 1199, false));
            assert_eq!(state.loading(), mode == "idle");
            g.tick_time_delta(1);
            assert!(!step(&mut state, &mut g, 1200, false));
            assert_eq!(state.loading(), mode == "idle");
            assert!(!step(&mut state, &mut g, 2298, false));
            assert_eq!(step(&mut state, &mut g, 2299, false), mode == "idle");
            assert_eq!(g.tweet_queue.is_empty(), mode == "idle");
            assert_eq!(timeline.tweets.len(), usize::from(mode == "idle"));
        }
    }

    #[test]
    fn result_releasing_queue_before_retry_waits_for_retry_then_fast() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let mut state = Publication::default();
        let mut feed = super::super::PokeFeed::default();
        let mut timeline = Timeline::default();
        let mut step = |g: &mut Game, ms, running, click| {
            state.advance(
                g,
                &mut feed,
                running,
                ms,
                click,
                &mut timeline,
                &Timeline::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0,
            )
        };
        assert!(!step(&mut g, 0, true, false));
        g.publish_queued_tweet(0);
        g.tick_time_delta(1199);
        assert!(!step(&mut g, 1199, false, false));
        g.tick_time_delta(1);
        assert!(!step(&mut g, 1200, false, true));
        assert!(!step(&mut g, 2299, false, false));
        assert!(step(&mut g, 2300, false, false));
        assert!(g.tweet_queue.is_empty());
        assert_eq!(timeline.tweets.len(), 1);
        assert!(!timeline.tweets[0].omote);
    }

    #[test]
    fn minimizing_during_fast_keeps_the_running_batch() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.windows.new_window("Poketter", false);
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let mut state = Publication::default();
        state.start(&g, 0);
        g.windows.minimize("Poketter");
        let mut feed = super::super::PokeFeed::default();
        let mut timeline = Timeline::default();
        let mut step = |ms| {
            state.advance(
                &mut g,
                &mut feed,
                false,
                ms,
                false,
                &mut timeline,
                &Timeline::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0,
            )
        };
        assert!(!step(1099));
        assert!(step(1100));
        assert!(step(10000));
        assert!(g.tweet_queue.is_empty());
        assert_eq!(timeline.tweets.len(), 2);
    }

    #[test]
    fn idle_result_allows_fast_spawn_before_retry_and_retry_does_not_skip_reading() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let mut state = Publication::default();
        let mut feed = super::super::PokeFeed::default();
        let mut timeline = Timeline::default();
        let mut step = |g: &mut Game, ms, click| {
            state.advance(
                g,
                &mut feed,
                false,
                ms,
                click,
                &mut timeline,
                &Timeline::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0,
            )
        };
        assert!(!step(&mut g, 0, true));
        assert!(!step(&mut g, 1099, false));
        assert!(step(&mut g, 1100, false));
        g.tick_time_delta(1200);
        assert!(!step(&mut g, 1200, true));
        assert!(!g.notifications.take_poketter_retry());
        assert_eq!(g.tweet_queue.len(), 1);
        assert!(step(&mut g, 10000, false));
        assert!(g.tweet_queue.is_empty());
        assert_eq!(timeline.tweets.len(), 2);
    }

    #[test]
    fn result_removing_the_front_does_not_restart_poketter_fast_wait() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let second = g.tweet_queue[1].clone();
        let mut state = Publication::default();
        let mut feed = super::super::PokeFeed::default();
        let mut timeline = Timeline::default();
        let mut step = |g: &mut Game, ms| {
            state.advance(
                g,
                &mut feed,
                false,
                ms,
                false,
                &mut timeline,
                &Timeline::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0,
            )
        };
        g.tick_time_delta(1200);
        assert!(!step(&mut g, 1200));
        g.publish_queued_tweet(0);
        assert!(!step(&mut g, 2299));
        assert!(step(&mut g, 2300));
        assert!(g.tweet_queue.is_empty());
        assert_eq!(timeline.tweets.len(), 1);
        assert_eq!(timeline.tweets[0].omote, second.1);
    }

    #[test]
    fn repeated_result_posts_keep_distinct_engagement_when_drained() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut game = Game::new();
        game.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let (id, public, day) = game.tweet_queue[0].clone();
        let original = game.queued_tweet_engagement(0).unwrap().clone();
        let mut repeated = original.clone();
        repeated.fav += 1;
        repeated.replies.clear();
        let mut preview = Timeline::default();
        post_queued(
            &mut preview,
            &tweets,
            &replies,
            &pools,
            &id,
            public,
            day,
            None,
            100,
            Some(&original),
            Lang::Jp,
            &mut |_| 0,
        );
        let mut timeline = Timeline::default();
        for engagement in [&original, &repeated] {
            publish_preview(
                &mut timeline,
                &preview,
                &tweets,
                &replies,
                &pools,
                &id,
                public,
                day,
                None,
                100,
                Some(engagement),
                Lang::Jp,
                &mut |_| 0,
            );
        }
        assert_eq!(timeline.tweets.len(), 2);
        assert_eq!(timeline.tweets[1], preview.tweets[0]);
        assert_eq!(timeline.tweets[0].fav, repeated.fav);
        assert!(timeline.tweets[0].replies.is_empty());
    }

    #[test]
    fn poketter_rejects_stale_result_preview_for_requeued_post() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.windows.new_window("Poketter", false);
        g.status.set(StatusType::DayIndex, 4);
        g.executing_action = Some("EntameGame".into());
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let (id, public, day) = g.tweet_queue[0].clone();
        let engagement = g.queued_tweet_engagement(0).unwrap().clone();
        let mut result = Timeline::default();
        post_queued(
            &mut result,
            &tweets,
            &replies,
            &pools,
            &id,
            public,
            day,
            g.queued_tweet_action(0),
            100,
            Some(&engagement),
            Lang::Jp,
            &mut |_| 0,
        );
        let current = result.tweets[0].clone();
        for change in ["day", "action", "counts", "replies", "unchanged"] {
            let mut game = needy::save::SaveData::capture(&g).restore().unwrap();
            game.windows.new_window("Poketter", false);
            let mut preview = current.clone();
            match change {
                "day" => preview.day = Some(3),
                "action" => preview.cmd.clear(),
                "counts" => preview.fav += 1,
                "replies" => preview.replies.clear(),
                _ => preview.replies[0].icon = "preview.png".into(),
            }
            result.tweets[0] = preview;
            let mut state = Publication::default();
            let mut timeline = Timeline::default();
            state.start(&game, 0);
            assert!(state.advance(
                &mut game,
                &mut Default::default(),
                false,
                1100,
                false,
                &mut timeline,
                &result,
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0
            ));
            let expected = if change == "unchanged" {
                &result.tweets[0]
            } else {
                &current
            };
            assert_eq!(&timeline.tweets[0], expected, "{change}");
        }
    }

    #[test]
    fn missing_queue_row_keeps_next_spawn_alive_until_queue_is_drained() {
        let tweets = needy::master::tweet();
        let replies = needy::master::krep();
        let pools = needy::poketter::pools();
        let mut g = Game::new();
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        g.tweet_queue.push(("missing".into(), true, 3));
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let mut state = Publication::default();
        state.start(&g, 0);
        let mut feed = super::super::PokeFeed::default();
        let mut timeline = Timeline::default();
        let mut step = |g: &mut Game, ms| {
            state.advance(
                g,
                &mut feed,
                false,
                ms,
                false,
                &mut timeline,
                &Timeline::default(),
                &tweets,
                &replies,
                &pools,
                Lang::Jp,
                &mut |_| 0,
            )
        };
        assert!(!step(&mut g, 1100));
        assert!(!step(&mut g, 2199));
        assert!(step(&mut g, 2200));
        g.shoot_all_tweets();
        assert!(!step(&mut g, 10000));
        assert!(!state.loading());
        assert_eq!(timeline.tweets.len(), 1);
    }

    #[test]
    fn queued_publication_after_reload_uses_queue_time_values_in_both_accounts() {
        let (tweets, mut replies) = (needy::master::tweet(), needy::master::krep());
        for row in &mut replies.0 {
            row.0.insert("IconId".into(), "fixed_icon".into());
        }
        let mut game = needy::game::Game::new();
        game.status.set(needy::status::StatusType::Follower, 100_000);
        game.status.set(needy::status::StatusType::DayIndex, 4);
        game.executing_action = Some("EntameGame".into());
        game.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        let expected = game.queued_tweet_engagement(0).cloned().unwrap();
        let json = serde_json::to_string(&needy::save::SaveData::capture(&game)).unwrap();
        let saved: needy::save::SaveData = serde_json::from_str(&json).unwrap();
        let mut resumed = saved.restore().unwrap();
        resumed.status.set(needy::status::StatusType::Follower, 500_000);
        resumed.executing_action = Some("SleepToTomorrow".into());
        let mut timeline = Timeline::default();
        for (id, public, day, action, followers, engagement) in resumed.shoot_all_tweets_with_engagement() {
            post_queued(
                &mut timeline,
                &tweets,
                &replies,
                &needy::poketter::pools(),
                &id,
                public,
                day,
                action.as_deref(),
                followers.unwrap(),
                engagement.as_ref(),
                Lang::Ru,
                &mut |_| panic!("reload publication rerolled queued data"),
            );
        }
        assert_eq!(timeline.tweets.len(), 2);
        let public = timeline.tweets.iter().find(|t| t.omote).unwrap();
        assert_eq!((public.rt, public.fav), (expected.rt, expected.fav));
        assert_eq!(
            public.replies.iter().map(|r| &r.id).collect::<Vec<_>>(),
            expected.replies.iter().collect::<Vec<_>>()
        );
        for tweet in &timeline.tweets {
            assert_eq!(tweet.day, Some(4));
            assert_eq!(tweet.cmd, "EntameGame");
        }
        let private = timeline.tweets.iter().find(|t| !t.omote).unwrap();
        assert_eq!((private.rt, private.fav), (0, 0));
        assert!(private.replies.is_empty());
        assert!(resumed.shoot_all_tweets_with_engagement().is_empty());
    }

    #[test]
    fn queued_publication_reuses_counts_and_replies_but_draws_missing_avatar_at_display() {
        let tweets = needy::master::tweet();
        let mut replies = needy::master::krep();
        let row = replies.0.iter_mut().find(|r| r.id() == "KusoRep001").unwrap();
        row.0.insert("IconId".into(), "N/A".into());
        let engagement = QueuedEngagement {
            rt: 123,
            fav: 456,
            replies: vec!["KusoRep001".into()],
        };
        let mut timeline = Timeline::default();
        let mut bounds = Vec::new();
        post_queued(
            &mut timeline,
            &tweets,
            &replies,
            &needy::poketter::pools(),
            "Tweet009",
            true,
            4,
            Some("EntameGame"),
            500_000,
            Some(&engagement),
            Lang::Ru,
            &mut |n| {
                bounds.push(n);
                0
            },
        );
        assert_eq!(bounds, [32]);
        let post = &timeline.tweets[0];
        assert_eq!((post.rt, post.fav, post.day), (123, 456, Some(4)));
        assert_eq!(post.cmd, "EntameGame");
        assert_eq!(post.replies[0].id, "KusoRep001");
        assert_eq!(post.replies[0].icon, "icon_kusoripu_black.png");
        let mut published = Timeline::default();
        published.publish(post.clone());
        assert_eq!(published.tweets, timeline.tweets);
    }

    #[test]
    fn queued_publication_legacy_fallback_and_private_snapshot_stay_distinct() {
        let (tweets, replies) = (needy::master::tweet(), needy::master::krep());
        let pools = needy::poketter::pools();
        let mut timeline = Timeline::default();
        let mut bounds = Vec::new();
        post_queued(
            &mut timeline,
            &tweets,
            &replies,
            &pools,
            "Tweet009",
            true,
            4,
            None,
            100,
            None,
            Lang::Jp,
            &mut |n| {
                bounds.push(n);
                if n == 100 {
                    99
                } else {
                    0
                }
            },
        );
        assert_eq!(bounds, [100, 9, 9]);
        assert!(timeline.tweets[0].replies.is_empty());
        let engagement = QueuedEngagement::default();
        post_queued(
            &mut timeline,
            &tweets,
            &replies,
            &pools,
            "AfterTweet_Zatudan2_2",
            false,
            5,
            Some("None"),
            500_000,
            Some(&engagement),
            Lang::Jp,
            &mut |_| panic!("private snapshot draw"),
        );
        assert_eq!((timeline.tweets[0].rt, timeline.tweets[0].fav), (0, 0));
        assert!(timeline.tweets[0].replies.is_empty());
    }
}
