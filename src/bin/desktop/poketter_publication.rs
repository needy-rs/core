use needy::master::Table;
use needy::poketter::{Pools, QueuedEngagement, Timeline};
use needy::stream::Lang;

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
    let selected = if engagement.is_some() { Vec::new() } else { pools.for_tweet(id, followers, public, roll) };
    timeline.post_on((day, action, Some(followers), engagement), tweets, replies, id, &selected, public, lang, followers, roll);
}

#[cfg(test)]
mod tests {
    use super::*;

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
            post_queued(&mut timeline, &tweets, &replies, &needy::poketter::pools(), &id, public, day,
                action.as_deref(), followers.unwrap(), engagement.as_ref(), Lang::Ru,
                &mut |_| panic!("reload publication rerolled queued data"));
        }
        assert_eq!(timeline.tweets.len(), 2);
        let public = timeline.tweets.iter().find(|t| t.omote).unwrap();
        assert_eq!((public.rt, public.fav), (expected.rt, expected.fav));
        assert_eq!(public.replies.iter().map(|r| &r.id).collect::<Vec<_>>(), expected.replies.iter().collect::<Vec<_>>());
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
        let engagement = QueuedEngagement { rt: 123, fav: 456, replies: vec!["KusoRep001".into()] };
        let mut timeline = Timeline::default();
        let mut bounds = Vec::new();
        post_queued(&mut timeline, &tweets, &replies, &needy::poketter::pools(), "Tweet009", true, 4,
            Some("EntameGame"), 500_000, Some(&engagement), Lang::Ru, &mut |n| { bounds.push(n); 0 });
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
        post_queued(&mut timeline, &tweets, &replies, &pools, "Tweet009", true, 4, None, 100,
            None, Lang::Jp, &mut |n| { bounds.push(n); if n == 100 { 99 } else { 0 } });
        assert_eq!(bounds, [100, 9, 9]);
        assert!(timeline.tweets[0].replies.is_empty());
        let engagement = QueuedEngagement::default();
        post_queued(&mut timeline, &tweets, &replies, &pools, "AfterTweet_Zatudan2_2", false, 5,
            Some("None"), 500_000, Some(&engagement), Lang::Jp, &mut |_| panic!("private snapshot draw"));
        assert_eq!((timeline.tweets[0].rt, timeline.tweets[0].fav), (0, 0));
        assert!(timeline.tweets[0].replies.is_empty());
    }
}
