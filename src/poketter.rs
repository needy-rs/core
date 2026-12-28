use crate::master::Table;
use crate::stream::Lang;
use serde::Deserialize;

mod queue;

const KUSOREPS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/kusoreps.json"));

pub const KUSOREP_PROBABILITY: u32 = 50;

#[derive(Debug, Deserialize)]
pub struct Pools {
    pub small: Vec<String>,
    pub middle: Vec<String>,
    pub large: Vec<String>,
    pub angel: Vec<String>,
}

pub fn pools() -> Pools {
    serde_json::from_str(KUSOREPS_JSON).expect("data/kusoreps.json invalid")
}

impl Pools {
    pub fn for_tweet(&self, id: &str, followers: i32, omote: bool, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        if !omote || id == "None" {
            return Vec::new();
        }
        match id {
            "Ending_KowaiInternet_Day1_Tweet006" => {
                return (1..=4)
                    .map(|n| format!("Ending_KowaiInternet_Day1_KusoRep{n:03}"))
                    .collect();
            }
            "Ending_KowaiInternet_Day2_Tweet003" => {
                return (1..=2)
                    .map(|n| format!("Ending_KowaiInternet_Day2_KusoRep{n:03}"))
                    .chain((1..=6).map(|n| format!("KowaiInternet_Day2_Kusorep{n}")))
                    .collect();
            }
            "Ending_ideon_kokuti4" => {
                return (1..=12).map(|n| format!("Ending_Ideon_kuso{n:03}")).collect();
            }
            _ => {}
        }
        let angel = matches!(id.strip_prefix("AfterTweet_Angel"), Some("1" | "2" | "3" | "4" | "5"));
        pick_kusoreps(self, followers, angel, omote, roll)
    }
}

pub fn kusorep_allowed(omote: bool, id: &str) -> bool {
    omote && !id.starts_with("Ending_") && !id.starts_with("horror") && !id.starts_with("None")
}

fn pick<'a>(pool: &'a [String], roll: &mut dyn FnMut(u32) -> u32) -> &'a str {
    &pool[roll(pool.len() as u32) as usize % pool.len()]
}

pub fn pick_kusoreps(
    p: &Pools,
    followers: i32,
    after_tweet_angel: bool,
    omote: bool,
    roll: &mut dyn FnMut(u32) -> u32,
) -> Vec<String> {
    if !omote {
        return Vec::new();
    }
    let mut out: Vec<String> = vec![];
    let add = |id: &str, out: &mut Vec<String>| {
        if kusorep_allowed(omote, id) {
            out.push(id.to_string());
        }
    };
    if after_tweet_angel {
        let a = pick(&p.angel, roll).to_string();
        add(&a, &mut out);
    } else if followers < 10_000 {
        if roll(100) < KUSOREP_PROBABILITY {
            add(pick(&p.small, roll), &mut out);
        }
    } else if followers < 100_000 {
        let a = pick(&p.middle, roll).to_string();
        let b = pick(&p.middle, roll).to_string();
        if roll(100) < KUSOREP_PROBABILITY {
            add(&a, &mut out);
        }
        if roll(100) < KUSOREP_PROBABILITY && b != a {
            add(&b, &mut out);
        }
    } else {
        let a = pick(&p.large, roll).to_string();
        let b = pick(&p.large, roll).to_string();
        let c = pick(&p.large, roll).to_string();
        if roll(100) < KUSOREP_PROBABILITY {
            add(&a, &mut out);
        }
        if roll(100) < KUSOREP_PROBABILITY && b != a {
            add(&b, &mut out);
        }
        if roll(100) < KUSOREP_PROBABILITY && c != a && c != b {
            add(&c, &mut out);
        }
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct ReplyView {
    pub id: String,
    pub text: String,
    pub user: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub image: String,
}

fn reply_icon(id: &str, roll: &mut dyn FnMut(u32) -> u32) -> String {
    let icons = &crate::scene::SUTEAKA_ICONS;
    let name = if id.is_empty() || id == "N/A" {
        icons[roll(icons.len() as u32) as usize % icons.len()]
    } else {
        id
    };
    format!("{name}.png")
}

pub fn reply_picture(id: &str) -> &str {
    if id.is_empty() || id == "N/A" {
        return "";
    }
    static PICTURES: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    PICTURES
        .get_or_init(crate::scene::picture_list)
        .iter()
        .find(|(key, file)| file == id || (id.starts_with('@') && key == id))
        .map_or("", |(_, file)| file.as_str())
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct TweetView {
    pub id: String,
    #[serde(default)]
    pub day: Option<i32>,

    #[allow(dead_code)]
    pub icon: String,
    pub text: String,
    pub omote: bool,

    pub image: String,

    pub cmd: String,

    pub rt: i32,
    pub fav: i32,
    pub replies: Vec<ReplyView>,
}

pub fn buzz_numbers(followers: i32, fav_power: i32, rt_power: i32, roll: &mut dyn FnMut(u32) -> u32) -> (i32, i32) {
    let f = f64::from(followers);
    let bound = if followers > 1000 && followers <= 10000 { 1 } else { 9 };
    let fav_roll = roll(bound) as i32 + 1;
    let rt_roll = roll(bound) as i32 + 1;
    if followers > 100_000 {
        (
            (f * 0.00888 + 1111.0 + f64::from(rt_power * rt_roll)) as i32,
            (f * 0.13555 - 5555.0 + f64::from(fav_power * fav_roll)) as i32,
        )
    } else if followers > 10_000 {
        (
            (f * 0.018 + 166.0 + f64::from(rt_power * rt_roll)) as i32,
            (f * 0.066 + 1333.0 + f64::from(fav_power * fav_roll)) as i32,
        )
    } else if followers > 1_000 {
        ((f * 0.034 + 5.0) as i32, (f * 0.88 + 111.0) as i32)
    } else {
        let log = (followers.max(1) as f32).log10();
        (
            (log.max(1.0) * rt_power as f32) as i32 + rt_roll,
            (log.max(0.5) * fav_power as f32 * 2.0) as i32 + fav_roll,
        )
    }
}

#[derive(Debug, Default)]
pub struct Timeline {
    pub tweets: Vec<TweetView>,

    pub new_images: Vec<String>,
}

pub struct Publication<'a> {
    day: i32,
    action: Option<&'a str>,
    followers: Option<i32>,
    engagement: Option<&'a QueuedEngagement>,
}

impl From<i32> for Publication<'_> {
    fn from(day: i32) -> Self {
        Self {
            day,
            action: None,
            followers: None,
            engagement: None,
        }
    }
}

impl<'a> From<(i32, &'a str)> for Publication<'a> {
    fn from((day, action): (i32, &'a str)) -> Self {
        Self {
            day,
            action: Some(action),
            followers: None,
            engagement: None,
        }
    }
}

impl<'a> From<(i32, Option<&'a str>)> for Publication<'a> {
    fn from((day, action): (i32, Option<&'a str>)) -> Self {
        Self {
            day,
            action,
            followers: None,
            engagement: None,
        }
    }
}

impl<'a> From<(i32, Option<&'a str>, Option<i32>)> for Publication<'a> {
    fn from((day, action, followers): (i32, Option<&'a str>, Option<i32>)) -> Self {
        Self {
            day,
            action,
            followers,
            engagement: None,
        }
    }
}

impl<'a> From<(i32, Option<&'a str>, Option<i32>, Option<&'a QueuedEngagement>)> for Publication<'a> {
    fn from(
        (day, action, followers, engagement): (i32, Option<&'a str>, Option<i32>, Option<&'a QueuedEngagement>),
    ) -> Self {
        Self {
            day,
            action,
            followers,
            engagement,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct QueuedEngagement {
    pub rt: i32,
    pub fav: i32,
    pub replies: Vec<String>,
}

pub type QueuedPublication = (String, bool, i32, Option<String>, Option<i32>, Option<QueuedEngagement>);

pub fn publication_day(id: &str, day: i32) -> i32 {
    if id == "Day0_Poketter_001" {
        1
    } else {
        day
    }
}

fn reply_body(row: &crate::master::Row, lang: Lang) -> &str {
    if row.str("BodyJp") == "N/A" {
        return "";
    }
    row.str(&format!("Body{}", lang_suffix(lang)))
}

fn tweet_body(row: &crate::master::Row, omote: bool, lang: Lang) -> &str {
    if omote && matches!(lang, Lang::Ko) {
        return row.str("OtomeBodyKo");
    }
    row.str(&format!(
        "{}Body{}",
        if omote { "Omote" } else { "Ura" },
        lang_suffix(lang)
    ))
}

impl Timeline {
    pub fn restore_localized(
        &mut self,
        day: i32,
        tweets: &Table,
        krep: &Table,
        lang: Lang,
        roll: &mut dyn FnMut(u32) -> u32,
    ) {
        self.restore_posts(day, krep, roll);
        self.relocalize(tweets, krep, lang);
    }

    pub fn restore_posts(&mut self, day: i32, krep: &Table, roll: &mut dyn FnMut(u32) -> u32) {
        for tweet in &mut self.tweets {
            tweet.day = Some(publication_day(&tweet.id, tweet.day.unwrap_or(day)));
            if !tweet.image.is_empty() && tweet.image != "N/A" {
                self.new_images.push(tweet.image.clone());
            }
            if !tweet.omote {
                tweet.rt = 0;
                tweet.fav = 0;
                tweet.replies.clear();
            }
            for reply in &mut tweet.replies {
                let row = krep.find(&reply.id);
                if reply.icon.is_empty() || reply.icon == "N/A" {
                    reply.icon = reply_icon(row.map_or("", |r| r.str("IconId")), roll);
                }
                if reply.image.is_empty() || reply.image == "N/A" {
                    reply.image = row.map_or("", |r| r.str("ImageId")).to_string();
                }
                reply.image = reply_picture(&reply.image).to_string();
                if !reply.image.is_empty() {
                    self.new_images.push(reply.image.clone());
                }
            }
        }
    }

    pub fn publish(&mut self, tweet: TweetView) {
        self.new_images.extend(
            std::iter::once(&tweet.image)
                .chain(tweet.replies.iter().map(|r| &r.image))
                .filter(|i| !i.is_empty())
                .cloned(),
        );
        self.tweets.insert(0, tweet);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn post_on<'a>(
        &mut self,
        publication: impl Into<Publication<'a>>,
        tweets: &Table,
        krep: &Table,
        tweet_id: &str,
        replies: &[String],
        omote: bool,
        lang: Lang,
        followers: i32,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> bool {
        let Publication {
            day,
            action,
            followers: queued_followers,
            engagement,
        } = publication.into();
        let followers = queued_followers.unwrap_or(followers);
        let replies = engagement.map_or(replies, |e| e.replies.as_slice());
        if !self.post_with_engagement(
            tweets, krep, tweet_id, replies, omote, lang, followers, engagement, roll,
        ) {
            return false;
        }
        self.tweets[0].day = Some(publication_day(tweet_id, day));
        if let Some(action) = action {
            self.tweets[0].cmd = if action == "None" {
                String::new()
            } else {
                action.to_owned()
            };
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    pub fn post(
        &mut self,
        tweets: &Table,
        krep: &Table,
        tweet_id: &str,
        replies: &[String],
        omote: bool,
        lang: Lang,
        followers: i32,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> bool {
        self.post_with_engagement(tweets, krep, tweet_id, replies, omote, lang, followers, None, roll)
    }

    #[allow(clippy::too_many_arguments)]
    fn post_with_engagement(
        &mut self,
        tweets: &Table,
        krep: &Table,
        tweet_id: &str,
        replies: &[String],
        omote: bool,
        lang: Lang,
        followers: i32,
        engagement: Option<&QueuedEngagement>,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> bool {
        if tweet_id == "None" {
            return false;
        }
        let Some(r) = tweets.find(tweet_id) else { return false };
        let img = r.str(if omote { "OmoteImageId" } else { "UraImageId" });
        let no_body = matches!(tweet_body(r, omote, Lang::Jp), "" | "N/A");
        if no_body && (!omote || matches!(img, "" | "N/A")) {
            return false;
        }
        let text = tweet_body(r, omote, lang).to_string();
        let (rt, fav) = if omote {
            engagement.map_or_else(
                || {
                    buzz_numbers(
                        followers,
                        r.int("BuzzPowerFav") as i32,
                        r.int("BuzzPowerRT") as i32,
                        roll,
                    )
                },
                |e| (e.rt, e.fav),
            )
        } else {
            (0, 0)
        };
        let replies = if omote { replies } else { &[] };
        let replies = replies
            .iter()
            .filter_map(|id| krep.find(id).map(|r| (id, r)))
            .map(|(id, r)| ReplyView {
                id: id.clone(),
                icon: reply_icon(r.str("IconId"), roll),
                text: reply_body(r, lang).to_string(),
                user: r.str("UserId").to_string(),
                image: reply_picture(r.str("ImageId")).to_string(),
            })
            .collect();
        self.publish(TweetView {
            day: None,
            id: tweet_id.to_string(),
            icon: {
                let v = r.str("IconId");
                if v.is_empty() || v == "N/A" {
                    String::new()
                } else {
                    format!("{v}.png")
                }
            },
            text,
            omote,
            image: if img == "N/A" { String::new() } else { img.to_string() },
            cmd: r.str("CommandID").to_string(),
            rt,
            fav,
            replies,
        });
        true
    }

    pub fn relocalize(&mut self, tweets: &Table, krep: &Table, lang: Lang) {
        for t in &mut self.tweets {
            if let Some(r) = tweets.find(&t.id) {
                t.text = tweet_body(r, t.omote, lang).to_string();
            }
            for rep in &mut t.replies {
                if let Some(r) = krep.find(&rep.id) {
                    rep.text = reply_body(r, lang).to_string();
                }
            }
        }
    }
}

fn lang_suffix(l: Lang) -> &'static str {
    match l {
        Lang::Jp => "Jp",
        Lang::En => "En",
        Lang::Cn => "Cn",
        Lang::Ko => "Ko",
        Lang::Tw => "Tw",
        Lang::Vn => "Vn",
        Lang::Fr => "Fr",
        Lang::It => "It",
        Lang::Ge => "Ge",
        Lang::Sp => "Sp",
        Lang::Ru => "Ru",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn legacy_scripted_replies_match_captured_order_without_pool_draws() {
        let (tw, kr) = (master::tweet(), master::krep());
        let p = pools();
        for (id, count) in [
            ("Ending_KowaiInternet_Day1_Tweet006", 4),
            ("Ending_KowaiInternet_Day2_Tweet003", 8),
            ("Ending_ideon_kokuti4", 12),
        ] {
            let captured = QueuedEngagement::capture(&tw, id, 100_000, &mut |_| 0).unwrap();
            let mut no_draw = |_| panic!("unexpected pool draw for {id}");
            assert!(p.for_tweet(id, 100_000, false, &mut no_draw).is_empty());
            let ids = p.for_tweet(id, 100_000, true, &mut no_draw);
            assert_eq!(ids, captured.replies);
            let mut tl = Timeline::default();
            assert!(tl.post_on(26, &tw, &kr, id, &ids, true, Lang::Ru, 100_000, &mut |_| 0));
            let replies = &tl.tweets[0].replies;
            assert_eq!(replies.len(), count);
            assert!(replies.iter().map(|r| &r.id).eq(ids.iter()));
        }
    }

    #[test]
    fn missing_post_translation_preserves_account_and_reply_language_on_reload() {
        let (mut tw, kr) = (master::tweet(), master::krep());
        let row = tw.0.iter_mut().find(|r| r.id() == "Tweet009").unwrap();
        row.0.insert("OmoteBodyRu".into(), "".into());
        row.0.insert("UraBodyRu".into(), "N/A".into());
        let mut tl = Timeline::default();
        for public in [true, false] {
            assert!(tl.post_on(
                7,
                &tw,
                &kr,
                "Tweet009",
                &["KusoRep001".into()],
                public,
                Lang::Ru,
                100,
                &mut |_| 0
            ));
        }
        assert_eq!(tl.tweets[0].text, "N/A");
        assert!(tl.tweets[0].replies.is_empty());
        assert!(tl.tweets[1].text.is_empty());
        assert_eq!(
            tl.tweets[1].replies[0].text,
            kr.find("KusoRep001").unwrap().str("BodyRu")
        );
        let expected = tl.tweets.clone();
        tl.relocalize(&tw, &kr, Lang::En);
        assert_ne!(tl.tweets, expected);
        tl.restore_localized(8, &tw, &kr, Lang::Ru, &mut |_| panic!("avatar rerolled"));
        assert_eq!(tl.tweets, expected);
    }

    #[test]
    fn queued_publication_uses_captured_followers_and_legacy_fallback() {
        let (tw, kr) = (master::tweet(), master::krep());
        let row = tw.find("Tweet009").unwrap();
        for captured in [Some(0), Some(9_999), Some(10_000), Some(100_000), None] {
            let mut timeline = Timeline::default();
            let followers = captured.unwrap_or(500_000);
            let expected = buzz_numbers(
                followers,
                row.int("BuzzPowerFav") as i32,
                row.int("BuzzPowerRT") as i32,
                &mut |_| 0,
            );
            assert!(timeline.post_on(
                (4, Some("EntameGame"), captured),
                &tw,
                &kr,
                "Tweet009",
                &[],
                true,
                Lang::Jp,
                500_000,
                &mut |_| 0
            ));
            let post = &timeline.tweets[0];
            assert_eq!((post.rt, post.fav), expected);
            assert_eq!(post.day, Some(4));
            assert_eq!(post.cmd, "EntameGame");
        }
        let mut timeline = Timeline::default();
        assert!(timeline.post_on(
            (4, None, Some(500_000)),
            &tw,
            &kr,
            "AfterTweet_Zatudan2_2",
            &[],
            false,
            Lang::Jp,
            100,
            &mut |_| panic!("private post must not roll engagement")
        ));
        assert_eq!((timeline.tweets[0].rt, timeline.tweets[0].fav), (0, 0));
    }

    #[test]
    fn japanese_placeholder_hides_translated_reply_body() {
        let mut row = master::Row(Default::default());
        row.0.insert("BodyEn".into(), "translation".into());
        row.0.insert("BodyJp".into(), "N/A".into());
        assert_eq!(reply_body(&row, Lang::En), "");
        assert_eq!(reply_body(&row, Lang::Jp), "");
        row.0.insert("BodyJp".into(), "".into());
        assert_eq!(reply_body(&row, Lang::En), "translation");
    }

    #[test]
    fn none_tweet_skips_posting_and_replies_without_consuming_rng() {
        let p = pools();
        let (tw, kr) = (master::tweet(), master::krep());
        let mut timeline = Timeline::default();
        let mut roll = |_| panic!("unexpected roll for TweetType.None");
        for followers in [9_999, 10_000, 100_000] {
            let replies = p.for_tweet("None", followers, true, &mut roll);
            assert!(replies.is_empty());
            assert!(!timeline.post_on(1, &tw, &kr, "None", &replies, true, Lang::Jp, followers, &mut roll));
        }
        assert!(timeline.tweets.is_empty());
    }

    #[test]
    fn angel_pool_is_guaranteed_only_for_public_levels_one_to_five() {
        let p = pools();
        let mut roll = |n| if n == 100 { 99 } else { 0 };
        for level in 1..=5 {
            let id = format!("AfterTweet_Angel{level}");
            assert_eq!(p.for_tweet(&id, 100, true, &mut roll), [p.angel[0].clone()]);
            assert!(p.for_tweet(&id, 100, false, &mut roll).is_empty());
        }
        for id in ["AfterTweet_Angel6", "AfterTweet_Angel10", "Tweet009"] {
            assert!(p.for_tweet(id, 100, true, &mut roll).is_empty());
        }
    }

    #[test]
    fn publication_action_overrides_selection_and_survives_reload() {
        let mut tl = Timeline::default();
        let tw = master::tweet();
        let kr = master::krep();
        let row = crate::tweetfetch::fetch_available(&tw, "InternetYoutube", "success", 1)[0];
        for action in ["SleepToNight1", "None"] {
            assert!(tl.post_on((7, action), &tw, &kr, row.id(), &[], true, Lang::Jp, 100, &mut |_| 0));
        }
        let mut saved: Vec<TweetView> = serde_json::from_value(serde_json::to_value(&tl.tweets).unwrap()).unwrap();
        tl.tweets = std::mem::take(&mut saved);
        tl.restore_localized(12, &tw, &kr, Lang::Ru, &mut |_| 0);
        assert_eq!(tl.tweets[0].cmd, "");
        assert_eq!(tl.tweets[1].cmd, "SleepToNight1");
        assert_eq!(tl.tweets[1].day, Some(7));
    }

    #[test]
    fn queued_publication_distinguishes_idle_from_legacy_unknown_action() {
        let tweets = master::tweet();
        let replies = master::krep();
        let mut timeline = Timeline::default();
        for action in [Some("EntameGame"), Some("None"), None] {
            assert!(timeline.post_on(
                (4, action),
                &tweets,
                &replies,
                "Tweet009",
                &[],
                true,
                Lang::Jp,
                100,
                &mut |_| 0
            ));
            let expected = action
                .map(|a| if a == "None" { "" } else { a })
                .unwrap_or_else(|| tweets.find("Tweet009").unwrap().str("CommandID"));
            assert_eq!(timeline.tweets[0].cmd, expected);
            assert_eq!(timeline.tweets[0].day, Some(4));
        }
    }

    #[test]
    fn tutorial_selfie_keeps_day_one_on_late_display_and_legacy_load() {
        let mut tl = Timeline::default();
        let kr = master::krep();
        assert!(tl.post_on(
            6,
            &master::tweet(),
            &kr,
            "Day0_Poketter_001",
            &[],
            true,
            Lang::Ru,
            8000,
            &mut |_| 0
        ));
        assert_eq!(tl.tweets[0].day, Some(1));
        for saved in [None, Some(6)] {
            tl.tweets[0].day = saved;
            tl.restore_posts(12, &kr, &mut |_| 0);
            assert_eq!(tl.tweets[0].day, Some(1));
        }
    }

    #[test]
    fn reply_files_and_avatars_survive_legacy_import_and_relocalization() {
        let tw = master::tweet();
        let kr = master::krep();
        let mut tl = Timeline::default();
        let ids = ["KusoRep001".into(), "BoshuuRep001".into(), "BoshuuRep098".into()];
        assert!(tl.post_on(7, &tw, &kr, "Tweet009", &ids, true, Lang::En, 1000, &mut |_| 0));
        let file = "'@_cab8d9_'";
        let replies = &tl.tweets[0].replies;
        assert_eq!(replies[1].image, file);
        assert!(replies[2].image.is_empty() && !replies[2].text.is_empty());
        assert!(tl.new_images.iter().any(|v| v == file));
        let mut legacy = serde_json::to_value(&tl.tweets[0]).unwrap();
        legacy.as_object_mut().unwrap().remove("day");
        legacy["replies"][0].as_object_mut().unwrap().remove("icon");
        legacy["replies"][1]["image"] = "@_cab8d9_".into();
        tl.tweets[0].replies[1].image = "N/A".into();
        tl.tweets.push(serde_json::from_value(legacy).unwrap());
        tl.new_images.clear();
        tl.restore_posts(12, &kr, &mut |_| 1);
        assert_eq!(tl.new_images, [file, file]);
        assert_ne!(tl.tweets[0].replies[0].icon, tl.tweets[1].replies[0].icon);
        let saved = tl.tweets.clone();
        tl.tweets = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
        tl.restore_posts(30, &kr, &mut |_| panic!("avatar rerolled"));
        tl.relocalize(&tw, &kr, Lang::Ru);
        assert_eq!((tl.tweets[0].day, tl.tweets[1].day), (Some(7), Some(12)));
        assert_eq!(tl.tweets[1].replies[0].icon, saved[1].replies[0].icon);
        assert_eq!(tl.tweets[1].replies[1].image, file);
    }

    #[test]
    fn buzz_rolls_favorites_before_retweets_in_each_tier() {
        for (followers, expected) in [
            (1000, (18, 13)),
            (1001, (39, 991)),
            (10000, (345, 8911)),
            (10001, (373, 1995)),
            (100001, (2026, 8002)),
        ] {
            let mut bounds = Vec::new();
            let result = buzz_numbers(followers, 2, 3, &mut |n| {
                bounds.push(n);
                if bounds.len() == 1 {
                    0
                } else {
                    n - 1
                }
            });
            assert_eq!(result, expected, "{followers}");
            assert_eq!(
                bounds,
                if (1001..=10000).contains(&followers) {
                    [1, 1]
                } else {
                    [9, 9]
                }
            );
        }
    }

    #[test]
    fn image_only_grand_post_survives_restore_with_original_day() {
        let (tw, kr) = (master::tweet(), master::krep());
        let mut tl = Timeline::default();
        let id = "Ending_Grand_ChoutenTweet009";
        assert!(tl.post_on(30, &tw, &kr, id, &[], true, Lang::Ru, 1000, &mut |_| 0));
        assert!(!tl.post_on(30, &tw, &kr, id, &[], false, Lang::Ru, 1000, &mut |_| panic!()));
        assert_eq!(tl.new_images, ["tweet_selfie_cho_grand_end_006"]);
        tl.new_images.clear();
        tl.restore_posts(31, &kr, &mut |_| panic!());
        assert_eq!(tl.new_images, ["tweet_selfie_cho_grand_end_006"]);
        assert_eq!(tl.tweets[0].day, Some(30));
        assert!(tl.tweets[0].text.is_empty());
    }

    #[test]
    fn restore_clears_stale_private_counts_and_preserves_public_counts() {
        let (tw, kr) = (master::tweet(), master::krep());
        let mut tl = Timeline::default();
        for public in [true, false] {
            assert!(tl.post_on(7, &tw, &kr, "Tweet009", &[], public, Lang::Jp, 100, &mut |_| 0));
            tl.tweets[0].rt = 12;
            tl.tweets[0].fav = 34;
        }
        tl.restore_posts(8, &kr, &mut |_| panic!());
        assert_eq!((tl.tweets[0].rt, tl.tweets[0].fav), (0, 0));
        assert_eq!((tl.tweets[1].rt, tl.tweets[1].fav), (12, 34));
    }

    #[test]
    fn korean_public_and_private_posts_use_distinct_columns_and_reply_rules() {
        let (tw, kr) = (master::tweet(), master::krep());
        let mut tl = Timeline::default();
        let row = tw.find("Tweet009").unwrap();
        let replies = ["KusoRep001".into()];
        assert!(tl.post_on(7, &tw, &kr, row.id(), &replies, true, Lang::Ko, 100, &mut |_| 0));
        assert_eq!(tl.tweets[0].text, row.str("OtomeBodyKo"));
        assert_eq!(tl.tweets[0].replies.len(), 1);
        assert!(pools().for_tweet(row.id(), 100000, false, &mut |_| panic!()).is_empty());
        assert!(tl.post_on(7, &tw, &kr, row.id(), &replies, false, Lang::Ko, 100, &mut |_| panic!()));
        assert!(tl.tweets[0].replies.is_empty());
        tl.relocalize(&tw, &kr, Lang::En);
        tl.relocalize(&tw, &kr, Lang::Ko);
        assert_eq!(tl.tweets[0].text, row.str("UraBodyKo"));
        assert_eq!(tl.tweets[1].text, row.str("OtomeBodyKo"));
    }

    #[test]
    fn posting_tweet_with_photo_reports_its_image() {
        let tweets = master::tweet();
        let krep = master::krep();
        let mut tl = Timeline::default();
        assert!(tl.post(&tweets, &krep, "Tweet049", &[], true, Lang::Jp, 1000, &mut |_| 0));
        assert_eq!(tl.new_images, vec!["yakiniku".to_string()]);
    }

    #[test]
    fn pools_match_ngoex_lists() {
        let p = pools();
        assert_eq!(
            (p.small.len(), p.middle.len(), p.large.len(), p.angel.len()),
            (129, 132, 139, 181)
        );
    }

    #[test]
    fn allowed_filter() {
        assert!(kusorep_allowed(true, "KusoRep001"));
        assert!(!kusorep_allowed(false, "KusoRep001"));
        assert!(!kusorep_allowed(true, "Ending_Grand001"));
        assert!(!kusorep_allowed(true, "horror01"));
    }

    #[test]
    fn small_account_rolls_probability_before_selecting_a_reply() {
        let p = pools();
        for chance in [49, 50] {
            let mut draws = vec![];
            let replies = p.for_tweet("Tweet049", 9999, true, &mut |limit| {
                draws.push(limit);
                if draws.len() == 1 {
                    chance
                } else {
                    0
                }
            });
            if chance == 49 {
                assert_eq!(draws, [100, p.small.len() as u32]);
                assert_eq!(replies, [p.small[0].clone()]);
            } else {
                assert_eq!(draws, [100]);
                assert!(replies.is_empty());
            }
        }
    }

    #[test]
    fn follower_tiers_give_up_to_1_2_3_replies() {
        let p = pools();
        let mut seq = 0u32;

        let mut roll = |n: u32| {
            if n == 100 {
                0
            } else {
                seq += 1;
                seq % n
            }
        };
        assert_eq!(pick_kusoreps(&p, 100, false, true, &mut roll).len(), 1);
        assert_eq!(pick_kusoreps(&p, 50_000, false, true, &mut roll).len(), 2);
        assert_eq!(pick_kusoreps(&p, 500_000, false, true, &mut roll).len(), 3);

        assert!(pick_kusoreps(&p, 500_000, false, false, &mut roll).is_empty());

        let mut fail = |n: u32| if n == 100 { 99 } else { 0 };
        assert!(pick_kusoreps(&p, 100, false, true, &mut fail).is_empty());

        let r = pick_kusoreps(&p, 100, true, true, &mut roll);
        assert_eq!(r.len(), 1);
        assert!(p.angel.contains(&r[0]));
    }

    #[test]
    fn timeline_relocalizes_text_when_language_changes() {
        let tw = master::tweet();
        let kr = master::krep();
        let mut t = Timeline::default();
        assert!(t.post(
            &tw,
            &kr,
            "Tweet009",
            &["KusoRep001".to_string()],
            true,
            Lang::Jp,
            1000,
            &mut |_| 0
        ));
        let jp_body = t.tweets[0].text.clone();
        let jp_rep = t.tweets[0].replies[0].text.clone();
        assert!(jp_body
            .chars()
            .any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff)));
        t.relocalize(&tw, &kr, Lang::Ru);
        let ru_body = t.tweets[0].text.clone();
        assert_ne!(ru_body, jp_body);
        assert!(ru_body.contains("кое-кто есть"), "{ru_body}");
        assert_ne!(t.tweets[0].replies[0].text, jp_rep);
        assert!(
            !ru_body
                .chars()
                .any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff)),
            "{ru_body}"
        );

        t.relocalize(&tw, &kr, Lang::Ru);
        assert_eq!(t.tweets[0].text, ru_body);
    }

    #[test]
    fn empty_translation_keeps_reply_without_showing_another_language() {
        let tw = master::tweet();
        let mut kr = master::krep();
        let row = kr.0.iter_mut().find(|r| r.id() == "KusoRep001").unwrap();
        row.0.insert("BodyRu".into(), "".into());
        let mut tl = Timeline::default();
        assert!(tl.post(
            &tw,
            &kr,
            "Tweet009",
            &["KusoRep001".into()],
            true,
            Lang::Ru,
            1000,
            &mut |_| 0
        ));
        assert!(tl.tweets[0].replies[0].text.is_empty());
        tl.relocalize(&tw, &kr, Lang::En);
        assert!(!tl.tweets[0].replies[0].text.is_empty());
        tl.relocalize(&tw, &kr, Lang::Ru);
        assert!(tl.tweets[0].replies[0].text.is_empty());
    }

    #[test]
    fn timeline_posts_valid_tweets_with_replies() {
        let tw = master::tweet();
        let kr = master::krep();
        let mut t = Timeline::default();
        let id =
            tw.0.iter()
                .find(|r| r.str("OmoteBodyEn") != "N/A" && !r.str("OmoteBodyEn").is_empty())
                .unwrap()
                .id()
                .to_string();
        let replies = vec!["KusoRep001".to_string(), "NoSuchRep".to_string()];
        assert!(t.post(&tw, &kr, &id, &replies, true, Lang::En, 1000, &mut |_| 0));
        assert_eq!(t.tweets.len(), 1);
        assert_eq!(t.tweets[0].replies.len(), 1);
        assert!(!t.post(&tw, &kr, "NoSuchTweet", &[], true, Lang::En, 1000, &mut |_| 0));
        let na =
            tw.0.iter()
                .find(|r| r.str("OmoteBodyEn") == "N/A")
                .unwrap()
                .id()
                .to_string();
        assert!(!t.post(&tw, &kr, &na, &[], true, Lang::En, 1000, &mut |_| 0));
        assert_eq!(t.tweets.len(), 1);
    }
}
