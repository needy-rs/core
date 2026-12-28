use super::PokeFeed;
use needy::{game::Game, poketter::Timeline};
use needy::{poketter::TweetView, scene};

#[derive(Default)]
pub(super) struct ResultView {
    pub entries: Vec<(String, bool)>,
    pub posts: Timeline,
    pending: Vec<Option<(String, bool)>>,
    serial: usize,
}

impl ResultView {
    pub fn reconcile(&mut self, game: &Game, feed: &mut PokeFeed) {
        if self.pending.len() > game.tweet_queue.len() {
            self.discard_pending(Some(feed));
        }
    }

    pub fn discard_pending(&mut self, feed: Option<&mut PokeFeed>) {
        if self.pending.is_empty() {
            return;
        }
        let count = self.pending.drain(..).flatten().count();
        self.entries.drain(..count);
        self.posts.tweets.drain(..count);
        if let Some(feed) = feed {
            feed.queue.clear();
        }
    }

    pub fn prepare(&mut self, game: &Game, mut build: impl FnMut(usize, &mut Timeline)) {
        for index in self.pending.len()..game.tweet_queue.len() {
            let before = self.posts.tweets.len();
            build(index, &mut self.posts);
            self.serial += 1;
            let key = (self.serial.to_string(), game.tweet_queue[index].1);
            if self.posts.tweets.len() > before {
                self.entries.insert(0, key.clone());
                self.pending.push(Some(key));
            } else {
                self.pending.push(None);
            }
        }
    }

    pub fn advance(
        &mut self,
        game: &mut Game,
        feed: &mut PokeFeed,
        timeline: &mut Timeline,
        sounds: &mut Vec<String>,
        now: f64,
        clicked: bool,
        frame: u64,
    ) -> Option<(String, bool)> {
        while self.pending.first() == Some(&None) {
            self.pending.remove(0);
            game.publish_queued_tweet(0);
        }
        let key = feed.advance_cells("Result", &self.entries, &self.posts.tweets, now, clicked, false, frame)?;
        let index = self.entries.iter().position(|k| k == &key)?;
        let post = &self.posts.tweets[index];
        let pending = self.pending.remove(0);
        debug_assert_eq!(pending.as_ref(), Some(&key));
        timeline.publish(post.clone());
        game.publish_queued_tweet(0);
        sounds.push("SE_tweet_load".into());
        Some((post.id.clone(), post.omote))
    }
}

#[test]
fn first_daypass_overdose_publishes_private_tweet187_in_result_after_taps() {
    use needy::{master, status::StatusType, stream::Lang, tweetfetch};
    let action = "OkusuriDaypassOverdoseY1";
    let tweets = master::tweet();
    let mut game = Game::new();
    game.status.set(StatusType::DayIndex, 2);
    game.status.set(StatusType::DayPart, 0);
    let body = game.begin_staged_action(action, false, false).unwrap();
    let choices = tweetfetch::fetch_available(&tweets, "Kusuri_shohou_od", "success", 0);
    let pick = choices.iter().position(|row| row.id() == "Tweet187").unwrap();
    let id = game.command_tweet(&tweets, action, &mut |_| pick as u32).unwrap();
    assert_eq!(id, "Tweet187");
    game.add_tweet(&tweets, &id);
    let _rewards = game.finish_rest_body(body).unwrap();
    assert!(game.windows.is_app_open("Result"));
    assert_eq!(game.tweet_queue, [(id.clone(), false, 2)]);
    assert_eq!(game.queued_tweet_action(0), Some(action));

    let mut view = ResultView::default();
    let mut feed = PokeFeed::default();
    let mut timeline = Timeline::default();
    let mut sounds = vec![];
    view.prepare(&game, |i, posts| {
        let (id, public, day) = &game.tweet_queue[i];
        super::poketter_publication::post_queued(
            posts,
            &tweets,
            &master::krep(),
            &needy::poketter::pools(),
            id,
            *public,
            *day,
            game.queued_tweet_action(i),
            game.queued_tweet_followers(i).unwrap(),
            game.queued_tweet_engagement(i),
            Lang::Ru,
            &mut |_| 0,
        );
    });
    assert_eq!(
        view.advance(&mut game, &mut feed, &mut timeline, &mut sounds, 0., true, 0),
        Some((id, false))
    );
    assert!(game.tweet_queue.is_empty());
    assert_eq!(game.tweet_history, ["Tweet187"]);
    assert_eq!(timeline.tweets.len(), 1);
    assert_eq!(timeline.tweets[0].day, Some(2));
    let now = f64::from(scene::poke_cell_show_duration(0)) + 0.001;
    for (frame, time) in [(1, 0.01), (2, now)] {
        assert!(view
            .advance(&mut game, &mut feed, &mut timeline, &mut sounds, time, true, frame)
            .is_none());
    }
    assert!(game.windows.is_app_open("Result"));
    assert_eq!(view.posts.tweets, timeline.tweets);
    assert_eq!(view.entries.len(), 1);
    let key = &view.entries[0];
    assert!(!key.1);
    let cell = super::pictures::feed_post(&view.posts.tweets[0], String::new());
    assert!(!cell.text.trim().is_empty());
    let age = (now - feed.births[key]) as f32 + feed.reading_skips[key];
    assert_eq!(scene::poke_cell_show(age), (1., 1.));
    assert_eq!(sounds, ["SE_tweet_load"]);
}

#[test]
fn repeated_result_cells_spawn_once_each_with_separate_metadata_and_reading_times() {
    use needy::{master, status::StatusType, stream::Lang};
    let tweets = master::tweet();
    let replies = master::krep();
    let pools = needy::poketter::pools();
    let mut game = Game::new();
    game.windows.new_window("Result", false);
    let id = "AfterTweet_Zatudan2_2";
    for followers in [100, 500_000] {
        game.status.set(StatusType::Follower, followers);
        game.add_tweet(&tweets, id);
        let private = game.tweet_queue.iter().position(|q| !q.1).unwrap();
        game.remove_queued_tweet(private);
    }
    assert_eq!(game.tweet_queue.len(), 2);
    let mut view = ResultView::default();
    let mut feed = PokeFeed::default();
    let mut timeline = Timeline::default();
    let mut sounds = vec![];
    view.prepare(&game, |i, posts| {
        let (id, public, day) = &game.tweet_queue[i];
        super::poketter_publication::post_queued(
            posts,
            &tweets,
            &replies,
            &pools,
            id,
            *public,
            *day,
            game.queued_tweet_action(i),
            game.queued_tweet_followers(i).unwrap(),
            game.queued_tweet_engagement(i),
            Lang::Jp,
            &mut |_| 0,
        );
    });
    let first = view.entries[1].clone();
    let second = view.entries[0].clone();
    assert_ne!(first, second);
    assert_ne!(view.posts.tweets[0].fav, view.posts.tweets[1].fav);
    let fast = f64::from(scene::POKE_SPAWN_S);
    assert!(view
        .advance(&mut game, &mut feed, &mut timeline, &mut sounds, 0., false, 0)
        .is_none());
    game.windows.minimize("Result");
    assert!(view
        .advance(&mut game, &mut feed, &mut timeline, &mut sounds, fast, false, 1)
        .is_some());
    assert_eq!(timeline.tweets, view.posts.tweets[1..]);
    assert!(!feed.births.contains_key(&second));
    view.prepare(&game, |_, _| panic!("recreated pending preview"));
    let skip = fast + f64::from(scene::poke_cell_show_duration(0)) + 0.001;
    assert!(view
        .advance(&mut game, &mut feed, &mut timeline, &mut sounds, skip, true, 2)
        .is_none());
    assert!(feed.reading_skips[&first] > 0.);
    game.windows.touched("Result");
    assert!(view
        .advance(&mut game, &mut feed, &mut timeline, &mut sounds, skip + fast, false, 3)
        .is_some());
    assert_eq!(feed.births[&first], fast);
    assert_eq!(feed.births[&second], skip + fast);
    assert!(!feed.reading_skips.contains_key(&second));
    assert_eq!(timeline.tweets, view.posts.tweets);
    assert!(game.tweet_queue.is_empty());
    assert!(view
        .advance(&mut game, &mut feed, &mut timeline, &mut sounds, 100., false, 4)
        .is_none());
    assert_eq!(sounds, ["SE_tweet_load", "SE_tweet_load"]);
}

pub(super) fn running(game: &needy::game::Game, feed: Option<&PokeFeed>, now: f64) -> bool {
    game.windows
        .get("Result")
        .is_some_and(|w| w.state != needy::windows::State::Closed)
        && feed.is_some_and(|feed| feed.queue.running(now))
}

#[test]
fn minimized_result_keeps_fast_and_reading_deadlines_without_replaying() {
    let mut game = needy::game::Game::new();
    game.windows.new_window("Result", false);
    let mut feed = PokeFeed::default();
    let entries = [("post".to_owned(), false), ("post".to_owned(), true)];
    let step = |feed: &mut PokeFeed, now| feed.advance_cells("Result", &entries, &[], now, false, false, 0);
    assert!(step(&mut feed, 0.0).is_none());
    game.windows.minimize("Result");
    let fast = f64::from(scene::POKE_SPAWN_S);
    assert!(running(&game, Some(&feed), fast));
    assert!(step(&mut feed, fast - 0.001).is_none());
    assert_eq!(step(&mut feed, fast), Some(entries[1].clone()));
    let next = fast + f64::from(scene::poke_cell_show_duration(0)) + fast;
    game.windows.touched("Result");
    assert!(step(&mut feed, next - 0.001).is_none());
    game.windows.minimize("Result");
    assert_eq!(step(&mut feed, next), Some(entries[0].clone()));
    assert!(running(&game, Some(&feed), next));
    assert!(!running(&game, Some(&feed), next + 10.0));
    game.windows.touched("Result");
    assert!(step(&mut feed, next + 10.0).is_none());
    assert_eq!(feed.births.len(), 2);
    game.windows.close_app("Result");
    assert!(!running(&game, Some(&feed), next));
}

impl PokeFeed {
    pub(super) fn advance_cells(
        &mut self,
        app: &str,
        entries: &[(String, bool)],
        posts: &[TweetView],
        now: f64,
        mut clicked: bool,
        resume: bool,
        frame: u64,
    ) -> Option<(String, bool)> {
        if clicked {
            let skipped = self.queue.skip_reading(now);
            if skipped > 0.0 {
                if let Some(key) = &self.active {
                    *self.reading_skips.entry(key.clone()).or_default() += skipped;
                }
                clicked = false;
            }
        }
        for key in entries.iter().rev() {
            if !self.static_ids.contains(key) && !self.births.contains_key(key) && !self.queue.contains(key) {
                self.queue.push(key.clone(), now);
            }
        }
        if resume {
            self.queue.resume(now);
        }
        let front = self.queue.front()?;
        let post = entries.iter().position(|key| key == front).and_then(|i| posts.get(i));
        let show = scene::poke_cell_show_duration(post.map_or(0, |t| scene::poke_text_len(&t.text)));
        let key = self.queue.tick(now, clicked, show)?;
        self.births.insert(key.clone(), now);
        self.active = Some(key.clone());
        if std::env::var("NEEDY_CUE_LOG").is_ok() {
            let (id, omote) = &key;
            let id = post.map_or(id.as_str(), |t| t.id.as_str());
            let n = post.map_or(0, |t| t.replies.len());
            let first_reply = if n > 0 {
                now + f64::from(show) + f64::from(scene::POKE_REPLY_DELAY_S)
            } else {
                f64::NAN
            };
            eprintln!(
                "POKE {app} spawn {id} omote={omote} f={frame} t={now:.2} show={show:.2} \
                 replies={n} first_reply={first_reply:.2} queue {}",
                self.queue.len()
            );
        }
        Some(key)
    }
}
