//! Концовка `Ending_Happy` и приложение `Uratter` (`EndingHappyUraUra`/`EndingUraUraTweets`/
//! `EndingUraUraFollowers`): подписи из таблиц, пульсация подсказки, последовательность твитов
//! (5 × fade 2.2 с) и блокировка после запроса на подписку.
//!
//! Оригинал (`decomp/ngov3/EndingHappyUraUra.cs`) вешает DOTween-последовательности на клики:
//! * `_uraUraHint.DOFade(1, 1).SetLoops(-1, Yoyo).SetEase(InOutQuad)` — «балун» мигает;
//! * клик по `_uraUraAccount` (кнопка на узле `Hint`) прячет `Followers`, показывает `Tweets`
//!   и по очереди активирует/проявляет `UrauraTweetView (4)` … `UrauraTweetView` (низ → верх);
//! * клик по `_followRequest`: `SE_piporo`, 2.2 с, `SE_Error` + `_blocked.alpha = 1`, 2.2 с,
//!   `NotificationManager.osimai()` и достижение `Ending_Happy`.
//!
//! Тексты в выгрузке лежат не в `EndingTextMaster` (ассета нет), а в `systemtext.json`
//! (`NgoEx.EndingTextFromType` в данных порта соответствует тем же Id).
use crate::master::Table;
use crate::stream::Lang;

/// `_tweetN.DOFade(1f, 2.2f)` — DOTween по умолчанию `OutQuad`.
pub const TWEET_FADE: f32 = 2.2;
/// Пять твитов: 5 × 2.2 с.
pub const TWEETS_TOTAL: f32 = 5.0 * TWEET_FADE;
/// `_uraUraHint.DOFade(1f, 1f).SetLoops(-1, Yoyo)` — половина цикла.
pub const HINT_HALF: f32 = 1.0;
/// `Constants.MIDDLE` между звуками запроса на подписку.
pub const MIDDLE_SECS: f32 = 2.2;
/// Момент `osimai`/достижения после клика по кнопке подписки (2 × MIDDLE).
pub const OSIMAI_AT: f32 = 2.0 * MIDDLE_SECS;
/// `Constants.MIDDLE` в миллисекундах (`AchivementStatsUpdater`/`NotificationManager`).
pub const MIDDLE_MS: u32 = 2200;
/// Сдвиг содержимого `App_uraura` по Y на холсте окна: панели префаба — 650 px, а `Nakami`
/// рамки `WindowBase` — 616 px (`sizeDelta −64`), поэтому верхняя строка аккаунта/кнопка
/// `_followRequest` (`y = +703` от низа панели) уезжает за маску и под шапку. Сдвигаем корни
/// на 39 px вниз — строка встаёт ровно под шапку, снизу панели остаётся пустое место.
pub const CONTENT_Y_SHIFT: f32 = -39.0;

/// Подписи экрана (на языке игрока).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Texts {
    /// `_followButtonLabel` на экране подписчиков — `ZZZ_Ending_Happy_Follow`.
    pub follow: String,
    /// `_followButtonLabel` на экране твитов — `ZZZ_Ending_Happy_FollowRequest`.
    pub follow_request: String,
    /// `_ameUser` — `Account_Ura_Name`.
    pub account: String,
    /// `_followerLabel` — `フォロワー` (JP) либо `Status_Follower`.
    pub follower_label: String,
    /// `_follower1..3` / `_urauraUser1..5` — `Ending_Happy_Follower3/2/1`.
    pub followers: [String; 3],
    /// `_urauraTweet1..5` — `Ending_Happy_UrauraTweet001..005`.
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
    /// Тексты `OnLanguageUpdated` обоих компонентов (JP-особенность `followerLabel` сохранена).
    pub fn new(t: &Table, lang: Lang) -> Texts {
        let f = |id: &str| sys(t, id, lang);
        let follower_label = if matches!(lang, Lang::Jp) { "フォロワー".to_string() } else { f("Status_Follower") };
        Texts {
            follow: f("ZZZ_Ending_Happy_Follow"),
            follow_request: f("ZZZ_Ending_Happy_FollowRequest"),
            account: f("Account_Ura_Name"),
            follower_label,
            followers: [f("Ending_Happy_Follower3"), f("Ending_Happy_Follower2"), f("Ending_Happy_Follower1")],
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

/// `_uraUraHint` alpha: `InOutQuad` 0→1 за 1 с, yoyo бесконечно (`SetLoops(-1, Yoyo)`).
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

/// Сколько из пяти твитов уже включено (`SetActive(true)`): `tweet1` — в момент клика,
/// каждый следующий — через 2.2 с.
pub fn active_tweets(t: f32) -> usize {
    let n = (t / TWEET_FADE).floor() as i64 + 1;
    n.clamp(0, 5) as usize
}

/// Alpha одного твита (`DOFade(1, 2.2)`, `OutQuad`).
pub fn tweet_alpha(i: usize, t: f32) -> f32 {
    let start = i as f32 * TWEET_FADE;
    if t < start {
        0.0
    } else {
        out_quad((t - start) / TWEET_FADE)
    }
}

/// Состояние экрана `Uratter` (клики + время их нажатия).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    /// `Awake`: с этого момента идёт пульсация `_uraUraHint`.
    pub opened_at: f64,
    /// Клик по `_uraUraAccount`: запуск `sequence.Play()` (может запускаться повторно — DOTween
    /// `Restart`).
    pub account_click: Option<f64>,
    /// Клик по `_followRequest`.
    pub follow_click: Option<f64>,
}

/// Кадр экрана `Uratter` для отрисовки (`scene::window_layout_dyn`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// `_uraUraHint.alpha`.
    pub hint: f32,
    /// `_followers.active`.
    pub followers: bool,
    /// `_tweets.active`.
    pub tweets: bool,
    /// `_tweet1..5.alpha` (индекс 0 — `UrauraTweetView (4)`, он внизу списка).
    pub tweet: [f32; 5],
    /// `_blocked.alpha`.
    pub blocked: f32,
    /// Кнопка подписки доступна (ещё не нажата).
    pub can_follow: bool,
}

impl View {
    pub fn open(now: f64) -> View {
        View { opened_at: now, ..Default::default() }
    }

    /// `_uraUraAccount.OnClickAsObservable().Subscribe(_ => sequence.Play())`.
    pub fn click_account(&mut self, now: f64) {
        self.account_click = Some(now);
    }

    /// `_followRequest.OnClickAsObservable()`: повторный клик в оригинале перезапускает цепочку
    /// (подписки не снимаются), поэтому фиксируем первый.
    pub fn click_follow(&mut self, now: f64) {
        if self.follow_click.is_none() {
            self.follow_click = Some(now);
        }
    }

    /// Секунд с клика по аккаунту (`None` — последовательность не запущена).
    pub fn sequence_t(&self, now: f64) -> Option<f32> {
        self.account_click.map(|t0| (now - t0).max(0.0) as f32)
    }

    /// Секунд с клика по кнопке подписки.
    pub fn follow_t(&self, now: f64) -> Option<f32> {
        self.follow_click.map(|t0| (now - t0).max(0.0) as f32)
    }

    /// `_blocked.alpha = 1f` наступает на втором `MIDDLE` (2.2 с).
    pub fn blocked_visible(&self, now: f64) -> bool {
        self.follow_t(now).is_some_and(|t| t >= MIDDLE_SECS)
    }

    /// `SingletonMonoBehaviour<NotificationManager>.Instance.osimai()` + `UpdateStats("Ending_Happy")`.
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
            hint: if started { 0.0 } else { hint_alpha((now - self.opened_at).max(0.0) as f32) },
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
        // `followerLabel`: JP — «フォロワー», остальные — `Status_Follower`
        assert_eq!(ru.follower_label, "Подписчики");
        assert_eq!(ru.followers[0], "MUUU@muuu_news"); // `_follower1`
        assert_eq!(ru.followers[2], "зазакулисье@fmPf1KVp6"); // `_follower3` = `Follower1`
        assert!(ru.tweets[0].contains("гемушке"), "{:?}", ru.tweets[0]);
        assert!(ru.tweets[4].contains("отношения"), "{:?}", ru.tweets[4]);
        let jp = Texts::new(&t, Lang::Jp);
        assert_eq!(jp.follower_label, "フォロワー");
        assert_eq!(jp.followers, ["MUUU@muuu_news", "友子@zPty1m5oy", "闇@fmPf1KVp6"]);
        // все пять твитов на месте и различаются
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
        // InOutQuad медленно стартует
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
        // первый твит полностью проявлен к 2.2 с, второй только начал
        assert!((tweet_alpha(0, 2.2) - 1.0).abs() < 1e-5);
        assert_eq!(tweet_alpha(1, 2.2), 0.0);
        // OutQuad: половина пути — 0.75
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
        // повторный клик перезапускает последовательность (`sequence.Play()`)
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
        // повторный клик не перезапускает отсчёт
        v.click_follow(2.0);
        assert!(v.blocked_visible(3.2));
    }
}
