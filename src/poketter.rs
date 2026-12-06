use crate::master::Table;
use crate::stream::{body, Lang};
use serde::Deserialize;

const KUSOREPS_JSON: &str = include_str!("../data/kusoreps.json");
/// `PoketterManager.KUSOREPPROBABILITY`.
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

/// Порт `AddKusorepToTweet`: ответы только к «омотэ»-твитам, без `Ending_`/`horror`/`None`.
pub fn kusorep_allowed(omote: bool, id: &str) -> bool {
    omote && !id.starts_with("Ending_") && !id.starts_with("horror") && !id.starts_with("None")
}

fn pick<'a>(pool: &'a [String], roll: &mut dyn FnMut(u32) -> u32) -> &'a str {
    &pool[roll(pool.len() as u32) as usize % pool.len()]
}

/// Какие ответы (`KusoRepType`) получит твит — порт ветвления `AddQueueWithKusoreps`.
/// `after_tweet_angel` = `t` ∈ {AfterTweet_Angel1..5}.
pub fn pick_kusoreps(
    p: &Pools,
    followers: i32,
    after_tweet_angel: bool,
    omote: bool,
    roll: &mut dyn FnMut(u32) -> u32,
) -> Vec<String> {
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
        let a = pick(&p.small, roll).to_string();
        if roll(100) < KUSOREP_PROBABILITY {
            add(&a, &mut out);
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

/// Ответ (`KusoRepView2D`) под твитом: текст, автор и картинка из `krep`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplyView {
    /// `KusoRepType` — чтобы перевести текст при смене языка (`KusoRepView2D.CurrentLanguage.Subscribe`).
    pub id: String,
    pub text: String,
    pub user: String,
    pub icon: String,
    pub image: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TweetView {
    pub id: String,
    /// `IconId` твита (аватарка автора).
    #[allow(dead_code)]
    pub icon: String,
    pub text: String,
    pub omote: bool,
    /// `ImageId` твита (файл `pics/<id>.png`; `MV_thumbnail` — кнопка ролика).
    pub image: String,
    /// Команда твита (`CommandID`) для подписи даты (`NgoEx.CmdName`).
    pub cmd: String,
    /// Счётчики `BuzzPowerRT`/`BuzzPowerFav`, как в `TweetData` (`SetDataStatic`).
    pub rt: i32,
    pub fav: i32,
    pub replies: Vec<ReplyView>,
}

/// `TweetData(TweetType, isOmote, follower, ...)`: ретвиты и «лайки» по числу фолловеров.
pub fn buzz_numbers(followers: i32, fav_power: i32, rt_power: i32, roll: &mut dyn FnMut(u32) -> u32) -> (i32, i32) {
    let f = f64::from(followers);
    let fr = |roll: &mut dyn FnMut(u32) -> u32| roll(9) as i32 + 1; // Random.Range(1, 10)
    if followers > 100_000 {
        ((f * 0.00888 + 1111.0) as i32 + rt_power * fr(roll), (f * 0.13555 - 5555.0) as i32 + fav_power * fr(roll))
    } else if followers > 10_000 {
        ((f * 0.018 + 166.0) as i32 + rt_power * fr(roll), (f * 0.066 + 1333.0) as i32 + fav_power * fr(roll))
    } else if followers > 1_000 {
        ((f * 0.034 + 5.0) as i32, (f * 0.88 + 111.0) as i32)
    } else {
        let lr = (followers.max(1) as f64).log10().max(1.0);
        let lf = (followers.max(1) as f64).log10().max(0.5);
        ((lr * f64::from(rt_power)) as i32 + roll(9) as i32 + 1, (lf * f64::from(fav_power) * 2.0) as i32 + roll(9) as i32 + 1)
    }
}

/// Лента Poketter: новые твиты сверху.
#[derive(Debug, Default)]
pub struct Timeline {
    pub tweets: Vec<TweetView>,
    /// Картинки опубликованных твитов и ответов (`ImageId` = имя файла), которые игрок ещё не отметил в `Settings.imageHistory`.
    pub new_images: Vec<String>,
}

impl Timeline {
    /// Опубликовать твит команды (`tweet` по `Id`), с ответами из `krep`.
    #[allow(clippy::too_many_arguments)]
    pub fn post(&mut self, tweets: &Table, krep: &Table, tweet_id: &str, replies: &[String], omote: bool, lang: Lang, followers: i32, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        let Some(r) = tweets.find(tweet_id) else { return false };
        let text = if omote {
            let k = format!("OmoteBody{}", lang_suffix(lang));
            r.str(&k).to_string()
        } else {
            let k = format!("UraBody{}", lang_suffix(lang));
            r.str(&k).to_string()
        };
        if text.is_empty() || text == "N/A" {
            return false; // `isValidTweetData`: пустые твиты не публикуются
        }
        let img = r.str(if omote { "OmoteImageId" } else { "UraImageId" });
        let (rt, fav) = if omote {
            buzz_numbers(followers, r.int("BuzzPowerFav") as i32, r.int("BuzzPowerRT") as i32, roll)
        } else {
            (0, 0)
        };
        self.new_images.extend(std::iter::once(img).chain(replies.iter().filter_map(|id| krep.find(id)).map(|k| k.str("ImageId"))).filter(|i| !i.is_empty() && *i != "N/A").map(str::to_string));
        let replies = replies
            .iter()
            .filter_map(|id| krep.find(id).map(|r| (id, r)))
            .map(|(id, r)| ReplyView {
                id: id.clone(),
                icon: { let v = r.str("IconId"); if v.is_empty() || v == "N/A" { String::new() } else { format!("{v}.png") } },
                text: body(r, lang).to_string(),
                user: r.str("UserId").to_string(),
                image: r.str("ImageId").to_string(),
            })
            .filter(|r| !r.text.is_empty())
            .collect();
        self.tweets.insert(0, TweetView { id: tweet_id.to_string(), icon: { let v = r.str("IconId"); if v.is_empty() || v == "N/A" { String::new() } else { format!("{v}.png") } }, text, omote, image: if img == "N/A" { String::new() } else { img.to_string() }, cmd: r.str("CommandID").to_string(), rt, fav, replies });
        true
    }

    /// `PoketterCell2D.OnLanguageChanged` → `UpdateText`: тело твита и ответов заново берётся из таблиц
    /// на новом языке. Если перевода нет (`N/A`/пусто), оставляем прежний текст, чтобы лента не опустела.
    pub fn relocalize(&mut self, tweets: &Table, krep: &Table, lang: Lang) {
        for t in &mut self.tweets {
            if let Some(r) = tweets.find(&t.id) {
                let key = format!("{}Body{}", if t.omote { "Omote" } else { "Ura" }, lang_suffix(lang));
                let next = r.str(&key).to_string();
                if !next.is_empty() && next != "N/A" {
                    t.text = next;
                }
            }
            for rep in &mut t.replies {
                if let Some(r) = krep.find(&rep.id) {
                    let next = body(r, lang).to_string();
                    if !next.is_empty() {
                        rep.text = next;
                    }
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
        assert_eq!((p.small.len(), p.middle.len(), p.large.len(), p.angel.len()), (129, 132, 139, 181));
    }

    #[test]
    fn allowed_filter() {
        assert!(kusorep_allowed(true, "KusoRep001"));
        assert!(!kusorep_allowed(false, "KusoRep001"));
        assert!(!kusorep_allowed(true, "Ending_Grand001"));
        assert!(!kusorep_allowed(true, "horror01"));
    }

    #[test]
    fn follower_tiers_give_up_to_1_2_3_replies() {
        let p = pools();
        let mut seq = 0u32;
        // roll(n): индексы разные (seq), вероятность всегда «успех» (<50)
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
        // ура-аккаунт ответов не получает
        assert!(pick_kusoreps(&p, 500_000, false, false, &mut roll).is_empty());
        // вероятность провалена
        let mut fail = |n: u32| if n == 100 { 99 } else { 0 };
        assert!(pick_kusoreps(&p, 100, false, true, &mut fail).is_empty());
        // после ангельских твитов — ровно один фанатский ответ
        let r = pick_kusoreps(&p, 100, true, true, &mut roll);
        assert_eq!(r.len(), 1);
        assert!(p.angel.contains(&r[0]));
    }

    #[test]
    fn timeline_relocalizes_text_when_language_changes() {
        // `PoketterCell2D.OnLanguageChanged` → `UpdateText`: открытая лента переводится вместе с языком
        let tw = master::tweet();
        let kr = master::krep();
        let mut t = Timeline::default();
        assert!(t.post(&tw, &kr, "Tweet009", &["KusoRep001".to_string()], true, Lang::Jp, 1000, &mut |_| 0));
        let jp_body = t.tweets[0].text.clone();
        let jp_rep = t.tweets[0].replies[0].text.clone();
        assert!(jp_body.chars().any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff)));
        t.relocalize(&tw, &kr, Lang::Ru);
        let ru_body = t.tweets[0].text.clone();
        assert_ne!(ru_body, jp_body);
        assert!(ru_body.contains("кое-кто есть"), "{ru_body}");
        assert_ne!(t.tweets[0].replies[0].text, jp_rep);
        assert!(!ru_body.chars().any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff)), "{ru_body}");
        // повторный перевод на тот же язык ничего не портит
        t.relocalize(&tw, &kr, Lang::Ru);
        assert_eq!(t.tweets[0].text, ru_body);
    }

    #[test]
    fn timeline_posts_valid_tweets_with_replies() {
        let tw = master::tweet();
        let kr = master::krep();
        let mut t = Timeline::default();
        let id = tw.0.iter().find(|r| r.str("OmoteBodyEn") != "N/A" && !r.str("OmoteBodyEn").is_empty()).unwrap().id().to_string();
        let replies = vec!["KusoRep001".to_string(), "NoSuchRep".to_string()];
        assert!(t.post(&tw, &kr, &id, &replies, true, Lang::En, 1000, &mut |_| 0));
        assert_eq!(t.tweets.len(), 1);
        assert_eq!(t.tweets[0].replies.len(), 1); // неизвестный ответ отброшен
        assert!(!t.post(&tw, &kr, "NoSuchTweet", &[], true, Lang::En, 1000, &mut |_| 0));
        let na = tw.0.iter().find(|r| r.str("OmoteBodyEn") == "N/A").unwrap().id().to_string();
        assert!(!t.post(&tw, &kr, &na, &[], true, Lang::En, 1000, &mut |_| 0));
        assert_eq!(t.tweets.len(), 1);
    }
}
