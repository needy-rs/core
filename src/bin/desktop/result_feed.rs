use super::PokeFeed;
use needy::{poketter::TweetView, scene};

pub(super) fn running(game: &needy::game::Game, feed: Option<&PokeFeed>, now: f64) -> bool {
    game.windows.get("Result").is_some_and(|w| w.state != needy::windows::State::Closed)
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
        &mut self, app: &str, entries: &[(String, bool)], posts: &[TweetView],
        now: f64, mut clicked: bool, resume: bool, frame: u64,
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
        if resume { self.queue.resume(now); }
        let front = self.queue.front()?;
        let post = posts.iter().find(|t| t.id == front.0 && t.omote == front.1);
        let show = scene::poke_cell_show_duration(post.map_or(0, |t| scene::poke_text_len(&t.text)));
        let key = self.queue.tick(now, clicked, show)?;
        self.births.insert(key.clone(), now);
        self.active = Some(key.clone());
        if std::env::var("NEEDY_CUE_LOG").is_ok() {
            let (id, omote) = &key;
            let n = post.map_or(0, |t| t.replies.len());
            let first_reply = if n > 0 { now + f64::from(show) + f64::from(scene::POKE_REPLY_DELAY_S) } else { f64::NAN };
            eprintln!("POKE {app} spawn {id} omote={omote} f={frame} t={now:.2} show={show:.2} replies={n} first_reply={first_reply:.2} queue {}", self.queue.len());
        }
        Some(key)
    }
}
