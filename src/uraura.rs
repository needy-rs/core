use crate::master::Table;
use crate::stream::Lang;

pub const TWEET_FADE: f32 = 2.2;

pub const TWEETS_TOTAL: f32 = 5.0 * TWEET_FADE;

pub const HINT_HALF: f32 = 1.0;

pub const MIDDLE_SECS: f32 = 2.2;

pub const OSIMAI_AT: f32 = 2.0 * MIDDLE_SECS;

pub const MIDDLE_MS: u32 = 2200;

pub const CONTENT_Y_SHIFT: f32 = -39.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Texts {
    pub follow: String,

    pub follow_request: String,

    pub account: String,

    pub follower_label: String,

    pub followers: [String; 3],

    pub tweets: [String; 5],
}

fn sys(t: &Table, id: &str, lang: Lang) -> String {
    let Some(r) = t.find(id) else { return String::new() };
    for l in [lang, Lang::En, Lang::Jp] {
        let s = crate::stream::body(r, l);
        if !s.is_empty() && s != "N/A" {
            return s.to_string();
        }
    }
    String::new()
}

impl Texts {
    pub fn new(t: &Table, lang: Lang) -> Texts {
        let f = |id: &str| sys(t, id, lang);
        let follower_label = if matches!(lang, Lang::Jp) {
            "フォロワー".to_string()
        } else {
            f("Status_Follower")
        };
        Texts {
            follow: f("ZZZ_Ending_Happy_Follow"),
            follow_request: f("ZZZ_Ending_Happy_FollowRequest"),
            account: f("Account_Ura_Name"),
            follower_label,
            followers: [
                f("Ending_Happy_Follower3"),
                f("Ending_Happy_Follower2"),
                f("Ending_Happy_Follower1"),
            ],
            tweets: [
                f("Ending_Happy_UrauraTweet001"),
                f("Ending_Happy_UrauraTweet002"),
                f("Ending_Happy_UrauraTweet003"),
                f("Ending_Happy_UrauraTweet004"),
                f("Ending_Happy_UrauraTweet005"),
            ],
        }
    }
}

fn in_out_quad(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x < 0.5 {
        2.0 * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(2) / 2.0
    }
}

fn out_quad(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

pub fn hint_alpha(elapsed: f32) -> f32 {
    if elapsed <= 0.0 {
        return 0.0;
    }
    let p = elapsed % (2.0 * HINT_HALF);
    if p < HINT_HALF {
        in_out_quad(p / HINT_HALF)
    } else {
        in_out_quad((2.0 * HINT_HALF - p) / HINT_HALF)
    }
}

pub fn active_tweets(t: f32) -> usize {
    let n = (t / TWEET_FADE).floor() as i64 + 1;
    n.clamp(0, 5) as usize
}

pub fn tweet_alpha(i: usize, t: f32) -> f32 {
    let start = i as f32 * TWEET_FADE;
    if t < start {
        0.0
    } else {
        out_quad((t - start) / TWEET_FADE)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    pub opened_at: f64,

    pub account_click: Option<f64>,

    pub follow_click: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub hint: f32,

    pub followers: bool,

    pub tweets: bool,

    pub tweet: [f32; 5],

    pub blocked: f32,

    pub can_follow: bool,
}

impl View {
    pub fn open(now: f64) -> View {
        View {
            opened_at: now,
            ..Default::default()
        }
    }

    pub fn click_account(&mut self, now: f64) {
        self.account_click = Some(now);
    }

    pub fn click_follow(&mut self, now: f64) {
        if self.follow_click.is_none() {
            self.follow_click = Some(now);
        }
    }

    pub fn sequence_t(&self, now: f64) -> Option<f32> {
        self.account_click.map(|t0| (now - t0).max(0.0) as f32)
    }

    pub fn follow_t(&self, now: f64) -> Option<f32> {
        self.follow_click.map(|t0| (now - t0).max(0.0) as f32)
    }

    pub fn blocked_visible(&self, now: f64) -> bool {
        self.follow_t(now).is_some_and(|t| t >= MIDDLE_SECS)
    }

    pub fn osimai_due(&self, now: f64) -> bool {
        self.follow_t(now).is_some_and(|t| t >= OSIMAI_AT)
    }

    pub fn frame(&self, now: f64) -> Frame {
        let started = self.account_click.is_some();
        let t = self.sequence_t(now).unwrap_or(0.0);
        let active = active_tweets(t);
        let mut tweet = [0.0; 5];
        if started {
            for (i, a) in tweet.iter_mut().enumerate().take(active) {
                *a = tweet_alpha(i, t);
            }
        }
        Frame {
            hint: if started {
                0.0
            } else {
                hint_alpha((now - self.opened_at).max(0.0) as f32)
            },
            followers: !started,
            tweets: started,
            tweet,
            blocked: if self.blocked_visible(now) { 1.0 } else { 0.0 },
            can_follow: started && self.follow_click.is_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn texts_come_from_tables() {
        let t = master::system_text();
        let ru = Texts::new(&t, Lang::Ru);
        assert_eq!(ru.follow, "Подписаться");
        assert_eq!(ru.follow_request, "Отправить запрос на подписку");
        assert_eq!(ru.account, "💙 амэ 💙 🔑 @raincandy_U");

        assert_eq!(ru.follower_label, "Подписчики");
        assert_eq!(ru.followers[0], "MUUU@muuu_news");
        assert_eq!(ru.followers[2], "зазакулисье@fmPf1KVp6");
        assert!(ru.tweets[0].contains("гемушке"), "{:?}", ru.tweets[0]);
        assert!(ru.tweets[4].contains("отношения"), "{:?}", ru.tweets[4]);
        let jp = Texts::new(&t, Lang::Jp);
        assert_eq!(jp.follower_label, "フォロワー");
        assert_eq!(jp.followers, ["MUUU@muuu_news", "友子@zPty1m5oy", "闇@fmPf1KVp6"]);

        let mut set: Vec<&String> = ru.tweets.iter().collect();
        set.sort();
        set.dedup();
        assert_eq!(set.len(), 5, "{:?}", ru.tweets);
        assert!(jp.tweets.iter().all(|s| !s.is_empty()));
    }

    #[test]
    fn hint_pulses_yoyo_in_out_quad() {
        assert_eq!(hint_alpha(0.0), 0.0);
        assert!((hint_alpha(0.5) - 0.5).abs() < 1e-5, "{}", hint_alpha(0.5));
        assert!((hint_alpha(1.0) - 1.0).abs() < 1e-5);
        assert!((hint_alpha(1.5) - 0.5).abs() < 1e-5);
        assert!(hint_alpha(1.99) < 0.01, "yoyo возвращается к 0");
        assert!((hint_alpha(2.5) - 0.5).abs() < 1e-5, "следующий цикл");

        assert!(hint_alpha(0.1) < 0.05, "{}", hint_alpha(0.1));
    }

    #[test]
    fn tweets_reveal_every_2_2_seconds() {
        assert_eq!(active_tweets(0.0), 1, "первый твит включается сразу");
        assert_eq!(active_tweets(2.19), 1);
        assert_eq!(active_tweets(2.2), 2);
        assert_eq!(active_tweets(4.4), 3);
        assert_eq!(active_tweets(6.6), 4);
        assert_eq!(active_tweets(8.8), 5);
        assert_eq!(active_tweets(100.0), 5);

        assert!((tweet_alpha(0, 2.2) - 1.0).abs() < 1e-5);
        assert_eq!(tweet_alpha(1, 2.2), 0.0);

        assert!((tweet_alpha(0, 1.1) - 0.75).abs() < 1e-5, "{}", tweet_alpha(0, 1.1));
        assert_eq!(tweet_alpha(0, 0.0), 0.0);
        assert_eq!(tweet_alpha(4, TWEETS_TOTAL - 0.01), tweet_alpha(4, 8.8 + 2.2 - 0.01));
    }

    #[test]
    fn click_sequence_hides_followers_and_shows_tweets() {
        let mut v = View::open(10.0);
        let f = v.frame(10.0);
        assert!(f.followers && !f.tweets && !f.can_follow, "исходный экран — подписчики");
        v.click_account(10.0);
        let f = v.frame(10.0);
        assert!(!f.followers && f.tweets, "клик по `_uraUraAccount`");
        assert_eq!(f.tweet, [0.0; 5], "все твиты погашены");
        let f = v.frame(10.0 + TWEETS_TOTAL as f64);
        assert_eq!(f.tweet, [1.0; 5], "к концу все пять проявлены");

        v.click_account(30.0);
        assert_eq!(v.frame(30.0).tweet, [0.0; 5]);
    }

    #[test]
    fn follow_request_blocks_then_osimai() {
        let mut v = View::open(0.0);
        v.click_account(1.0);
        v.click_follow(1.0);
        assert!(!v.blocked_visible(3.19), "до второго MIDDLE блокировки нет");
        assert!(v.blocked_visible(3.2));
        assert!(!v.osimai_due(5.39));
        assert!(v.osimai_due(5.4), "osimai после двух MIDDLE");
        assert!(!v.frame(1.0).can_follow, "кнопка больше не активна");

        v.click_follow(2.0);
        assert!(v.blocked_visible(3.2));
    }
}
