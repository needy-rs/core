use super::{buzz_numbers, pools, QueuedEngagement};
use crate::master::Table;

fn plain_tweet(id: &str) -> bool {
    matches!(
        id,
        "Day0_Poketter_001"
            | "Event_PV_toukou"
            | "Event_Instead_001"
            | "Event_Instead_002"
            | "Ending_bad_ura"
            | "Ending_bad_omote"
            | "Ending_Happy_Tweet001"
            | "Ending_NTR_Haisin_Tweet001"
            | "Ending_Kyouizon_ChoutenTweet001"
            | "Ending_Kyouizon_AmechanTweet001"
            | "Ending_KowaiInternet_Day2_Tweet001"
            | "Ending_KowaiInternet_Day2_Tweet002"
            | "Ending_Normal_000"
            | "Ending_Normal_001"
            | "Ending_Normal_002"
            | "Ending_ideon_kokuti1"
            | "Ending_ideon_kokuti2"
            | "Ending_ideon_kokuti3"
    ) || id.starts_with("Ending_Kenjou_Tweet")
        || id.starts_with("Ending_Yarisute_Tweet")
        || id.starts_with("Ending_AV_Tweet001")
        || id.starts_with("Ending_Yandakarisuma_Tweet")
        || id.starts_with("Ending_Normal_ChoutenTweet")
        || id.starts_with("Ending_KowaiInternet_Day4_Tweet")
}

impl QueuedEngagement {
    pub fn capture(tweets: &Table, id: &str, followers: i32, roll: &mut dyn FnMut(u32) -> u32) -> Option<Self> {
        if id == "None" {
            return None;
        }
        let row = tweets.find(id)?;
        if id.starts_with("Scenario_trauma_iketeru_Tweet") && id.ends_with("_ura") {
            return Some(Self::default());
        }
        let (rt, fav) = buzz_numbers(
            followers,
            row.int("BuzzPowerFav") as i32,
            row.int("BuzzPowerRT") as i32,
            roll,
        );
        let replies = if plain_tweet(id) {
            Vec::new()
        } else if id == "Ending_KowaiInternet_Day2_Tweet003" {
            (1..=2)
                .map(|n| format!("Ending_KowaiInternet_Day2_KusoRep{n:03}"))
                .chain((1..=6).map(|n| format!("KowaiInternet_Day2_Kusorep{n}")))
                .collect()
        } else if id == "Ending_ideon_kokuti4" {
            (1..=12).map(|n| format!("Ending_Ideon_kuso{n:03}")).collect()
        } else {
            static POOLS: std::sync::OnceLock<super::Pools> = std::sync::OnceLock::new();
            POOLS.get_or_init(pools).for_tweet(id, followers, true, roll)
        };
        Some(Self { rt, fav, replies })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use crate::status::StatusType;

    #[test]
    fn queued_engagement_draws_counts_before_reply_selection_in_every_tier() {
        let tweets = crate::master::tweet();
        let p = pools();
        for (followers, expected) in [
            (999, vec![9, 9, 100, p.small.len() as u32]),
            (1001, vec![1, 1, 100, p.small.len() as u32]),
            (
                10000,
                vec![1, 1, p.middle.len() as u32, p.middle.len() as u32, 100, 100],
            ),
            (
                10001,
                vec![9, 9, p.middle.len() as u32, p.middle.len() as u32, 100, 100],
            ),
            (
                100000,
                vec![
                    9,
                    9,
                    p.large.len() as u32,
                    p.large.len() as u32,
                    p.large.len() as u32,
                    100,
                    100,
                    100,
                ],
            ),
        ] {
            let mut bounds = Vec::new();
            let engagement = QueuedEngagement::capture(&tweets, "Tweet009", followers, &mut |n| {
                bounds.push(n);
                0
            })
            .unwrap();
            assert_eq!(bounds, expected, "{followers}");
            assert_eq!(engagement.replies.len(), 1);
        }
        let mut bounds = Vec::new();
        let angel = QueuedEngagement::capture(&tweets, "AfterTweet_Angel1", 100, &mut |n| {
            bounds.push(n);
            0
        })
        .unwrap();
        assert_eq!(bounds, [9, 9, p.angel.len() as u32]);
        assert_eq!(angel.replies, [p.angel[0].clone()]);
    }

    #[test]
    fn queued_engagement_keeps_plain_and_explicit_reply_draws_distinct() {
        let tweets = crate::master::tweet();
        for (id, count) in [
            ("Day0_Poketter_001", 0),
            ("Ending_KowaiInternet_Day1_Tweet006", 4),
            ("Ending_KowaiInternet_Day2_Tweet003", 8),
            ("Ending_ideon_kokuti4", 12),
        ] {
            let mut bounds = Vec::new();
            let engagement = QueuedEngagement::capture(&tweets, id, 100, &mut |n| {
                bounds.push(n);
                0
            })
            .unwrap();
            assert_eq!(bounds, [9, 9], "{id}");
            assert_eq!(engagement.replies.len(), count, "{id}");
        }
        for id in ["None", "NoSuchTweet"] {
            assert!(QueuedEngagement::capture(&tweets, id, 100, &mut |_| panic!("invalid tweet draw")).is_none());
        }
        let private = QueuedEngagement::capture(&tweets, "Scenario_trauma_iketeru_Tweet001_ura", 100, &mut |_| {
            panic!("explicit private AddTweet must not draw")
        })
        .unwrap();
        assert_eq!(private, QueuedEngagement::default());
    }

    #[test]
    fn queued_engagement_draws_public_constructor_even_for_private_only_variant() {
        let tweets = crate::master::tweet();
        let id = "Tweet_Midokumushi001";
        assert_eq!(crate::tweetfetch::valid_variants(&tweets, id), [false]);
        let mut game = Game::new();
        game.rng = 12345;
        let mut expected = Game::new();
        expected.rng = game.rng;
        QueuedEngagement::capture(&tweets, id, game.status.get(StatusType::Follower), &mut |n| {
            expected.roll(n)
        });
        game.add_tweet(&tweets, id);
        assert_eq!(game.tweet_rng, Some(expected.rng));
        assert_eq!(game.rng, 12345);
        assert_eq!(game.queued_tweet_engagement(0), Some(&QueuedEngagement::default()));
    }

    #[test]
    fn queued_engagement_consumes_source_order_draws_without_changing_gameplay_rng() {
        let tweets = crate::master::tweet();
        let mut game = Game::new();
        game.rng = 12345;
        game.status.set(StatusType::Follower, 100_000);
        let mut expected = Game::new();
        expected.rng = game.rng;
        let p = pools();
        for bound in [
            9,
            9,
            p.large.len() as u32,
            p.large.len() as u32,
            p.large.len() as u32,
            100,
            100,
            100,
        ] {
            expected.roll(bound);
        }
        game.add_tweet(&tweets, "Tweet009");
        assert_eq!(game.tweet_rng, Some(expected.rng));
        assert_eq!(game.rng, 12345);
        expected.rng = 12345;
        assert_eq!(game.roll(1000), expected.roll(1000));
        let engagement = game.queued_tweet_engagement(0).cloned();
        game.status.set(StatusType::Follower, 500_000);
        game.roll(1000);
        assert_eq!(game.queued_tweet_engagement(0), engagement.as_ref());
    }

    #[test]
    fn queued_engagement_remains_aligned_after_legacy_insert_and_removal() {
        let tweets = crate::master::tweet();
        let mut game = Game::new();
        game.tweet_queue.push(("Tweet009".into(), true, 1));
        game.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        assert!(game.queued_tweet_engagement(0).is_none());
        let expected = game.queued_tweet_engagement(1).cloned();
        assert!(expected.is_some());
        game.remove_queued_tweet(0);
        assert_eq!(game.queued_tweet_engagement(0), expected.as_ref());
        let drained = game.shoot_all_tweets_with_engagement();
        assert_eq!(drained[0].5, expected);
        assert_eq!(drained[1].5, Some(QueuedEngagement::default()));
        assert!(game.queued_tweet_engagement(0).is_none());
        game.add_tweet(&tweets, "Tweet009");
        assert!(game.queued_tweet_engagement(0).is_some());
    }

    #[test]
    fn plain_tweet_policy_covers_local_direct_addtweet_calls() {
        let mut checked = 0;
        for entry in std::fs::read_dir("decomp/ngov3").unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if path.extension().is_none_or(|e| e != "cs") || name.starts_with("Test_") {
                continue;
            }
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                let Some(call) = line.split(".AddTweet(TweetType.").nth(1) else {
                    continue;
                };
                let id = call.split([',', ')']).next().unwrap();
                assert!(
                    plain_tweet(id) || call.contains("isOmote: false"),
                    "{}: {id}",
                    path.display()
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 56);
    }
}
