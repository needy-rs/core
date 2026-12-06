use crate::master::{Row, Table};

/// Порт `Live.GetMobCommentList`: ранг зрителей по числу подписчиков.
pub fn mob_rank(followers: i32) -> i64 {
    if followers > 100_000 {
        3
    } else if followers > 10_000 {
        2
    } else {
        1
    }
}

/// Комментарии толпы для момента стрима (`first` / `middle` / `last`): ранг игрока + общий (0).
pub fn mob_pool<'a>(mobs: &'a Table, timing: &str, followers: i32) -> Vec<&'a Row> {
    let rank = mob_rank(followers);
    mobs.0
        .iter()
        .filter(|c| c.str("timing") == timing && (c.int("Rank") == rank || c.int("Rank") == 0))
        .collect()
}

/// `Random.Range(0, Count - 1)` из оригинала: последний элемент пула не выбирается.
pub fn pick_mob<'a>(pool: &[&'a Row], roll: &mut dyn FnMut(u32) -> u32) -> Option<&'a Row> {
    if pool.is_empty() {
        return None;
    }
    let hi = (pool.len() as u32).saturating_sub(1).max(1);
    pool.get(roll(hi) as usize).copied()
}

/// Сколько комментариев вставить: `(int)Math.Max(1, log10(followers) * alphaLevel / 2)`.
pub fn comment_count(followers: i32, alpha_level: i32) -> usize {
    let v = (followers.max(1) as f64).log10() * alpha_level as f64 / 2.0;
    v.max(1.0) as usize
}

/// Твиты команды (`Tweet.CommandID`), в порядке таблицы.
pub fn tweets_for<'a>(tweets: &'a Table, command_id: &str) -> Vec<&'a Row> {
    tweets.0.iter().filter(|r| r.str("CommandID") == command_id).collect()
}

/// Текст «омотэ»-аккаунта на английском (`N/A` = пусто).
pub fn tweet_text(r: &Row) -> Option<&str> {
    let t = r.str("OmoteBodyEn");
    if t.is_empty() || t == "N/A" {
        None
    } else {
        Some(t)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Jp,
    En,
    Cn,
    Ko,
    Tw,
    Vn,
    Fr,
    It,
    Ge,
    Sp,
    Ru,
}

impl Lang {
    fn suffixes(self) -> &'static [&'static str] {
        match self {
            Lang::Jp => &["Jp", "JP"],
            Lang::En => &["En"],
            Lang::Cn => &["Cn", "Ch"],
            Lang::Ko => &["Ko"],
            Lang::Tw => &["Tw"],
            Lang::Vn => &["Vn", "VN"],
            Lang::Fr => &["Fr"],
            Lang::It => &["It"],
            Lang::Ge => &["Ge"],
            Lang::Sp => &["Sp"],
            Lang::Ru => &["Ru"],
        }
    }
}

/// Тело строки на языке: колонки в таблицах называются непоследовательно (`BodyJP`/`BodyJp`, `BodyCn`/`BodyCh`).
pub fn body(r: &Row, lang: Lang) -> &str {
    body_with(r, "Body", lang)
}

/// То же для произвольного префикса колонки (`EndingName`, `Title`, ...).
pub fn body_with<'a>(r: &'a Row, prefix: &str, lang: Lang) -> &'a str {
    for suf in lang.suffixes() {
        let v = r.str(&format!("{prefix}{suf}"));
        if !v.is_empty() {
            return v;
        }
    }
    ""
}

/// `NgoEx.TenTalk(id, lang)` / `KusoTalk`: комментарий по Id (`tencomment`/`kusocomment`).
pub fn talk<'a>(table: &'a Table, id: &str, lang: Lang) -> Option<&'a str> {
    table.find(id).map(|r| body(r, lang))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Background {
    Default,
    SilverShield,
    GoldShield,
    Kinen(i32),
    Kyouso,
    Horror,
    Happy,
    Ntr,
    Sayonara1,
    Grand,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BgState {
    pub followers: i32,
    pub day: i32,
    /// `EventManager.alpha == Angel` и его `alphaLevel`.
    pub angel_level: Option<i32>,
    pub horror: bool,
    pub ending: Option<crate::game::Ending>,
}

/// Порт `Live.bgView`: последующие условия перезаписывают предыдущие, как в оригинале.
pub fn background(s: &BgState) -> Background {
    use crate::game::Ending;
    let mut bg = Background::Default;
    if s.followers > 100_000 && s.day > 14 {
        bg = Background::SilverShield;
    }
    if s.followers > 1_000_000 && s.day > 27 {
        bg = Background::GoldShield;
    }
    if let Some(l) = s.angel_level {
        bg = Background::Kinen(l.clamp(1, 5));
    }
    if s.ending == Some(Ending::Kyouso) {
        bg = Background::Kyouso;
    }
    if s.horror && s.day >= 28 {
        bg = Background::Horror;
    }
    match s.ending {
        Some(Ending::Happy) => bg = Background::Happy,
        Some(Ending::Sucide) => bg = Background::Sayonara1,
        Some(Ending::Grand) => bg = Background::Grand,
        _ => {}
    }
    bg
}

/// Кадр idle-анимации Аме: `frame` чередуется 0/1 (у оригинала два кадра).
pub fn idle_sprite(bg: Background, frame: usize) -> &'static str {
    match (bg == Background::Horror, frame % 2) {
        (false, 0) => "stream_cho_idle_000.png",
        (false, _) => "stream_cho_idle_001.png",
        (true, 0) => "stream_cho_horror_idle_000.png",
        (true, _) => "stream_cho_horror_idle_001.png",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn rank_thresholds() {
        assert_eq!(mob_rank(1), 1);
        assert_eq!(mob_rank(10_000), 1);
        assert_eq!(mob_rank(10_001), 2);
        assert_eq!(mob_rank(100_001), 3);
    }

    #[test]
    fn pool_is_rank_plus_common_for_timing() {
        let mobs = master::mob_comment();
        let p1 = mob_pool(&mobs, "middle", 5);
        assert_eq!(p1.len(), 19 + 44); // ранг 1 + общие (0)
        let p3 = mob_pool(&mobs, "middle", 500_000);
        assert_eq!(p3.len(), 47 + 44);
        assert!(p1.iter().all(|r| r.int("Rank") == 1 || r.int("Rank") == 0));
        let first = mob_pool(&mobs, "first", 5);
        assert_eq!(first.len(), 19);
    }

    #[test]
    fn pick_never_takes_last_like_original() {
        let mobs = master::mob_comment();
        let pool = mob_pool(&mobs, "first", 5);
        let mut max_roll = |n: u32| n - 1;
        let picked = pick_mob(&pool, &mut max_roll).unwrap();
        assert_eq!(picked.id(), pool[pool.len() - 2].id());
        let mut zero = |_n: u32| 0;
        assert_eq!(pick_mob(&pool, &mut zero).unwrap().id(), pool[0].id());
        assert!(pick_mob(&[], &mut zero).is_none());
    }

    #[test]
    fn comment_count_formula() {
        assert_eq!(comment_count(1, 3), 1);
        assert_eq!(comment_count(1000, 4), 6); // 3*4/2
        assert_eq!(comment_count(1_000_000, 5), 15); // 6*5/2
    }

    #[test]
    fn tweets_by_command() {
        let t = master::tweet();
        let yt = tweets_for(&t, "InternetYoutube");
        assert_eq!(yt.len(), 19);
        assert!(yt.iter().any(|r| tweet_text(r).is_some()));
        assert!(tweets_for(&t, "NoSuch").is_empty());
    }

    #[test]
    fn talk_by_id_with_languages() {
        let ten = master::ten_comment();
        assert_eq!(talk(&ten, "Haisin_Day0_Chou001", Lang::En), Some("Here Comes KAngel!"));
        assert_eq!(talk(&ten, "Haisin_Day0_Chou001", Lang::Jp), Some("超てんちゃんがくる！"));
        assert!(!talk(&ten, "Haisin_Day0_Chou001", Lang::Ru).unwrap().is_empty());
        let kuso = master::kuso_comment();
        assert_eq!(talk(&kuso, "Day0haisin_Kuso001", Lang::En), Some("Nice cheery greeting cute"));
        assert_eq!(talk(&kuso, "nope", Lang::En), None);
        let mob = master::mob_comment();
        assert_eq!(body(mob.find("MobFirstRank1_001").unwrap(), Lang::Cn).is_empty(), false);
    }

    #[test]
    fn idle_sprites_exist_on_disk() {
        let root = env!("CARGO_MANIFEST_DIR");
        for bg in [Background::Default, Background::Horror] {
            for f in 0..2 {
                let p = format!("{root}/assets/{}", idle_sprite(bg, f));
                assert!(std::path::Path::new(&p).exists(), "{p}");
            }
        }
        assert_ne!(idle_sprite(Background::Default, 0), idle_sprite(Background::Default, 1));
        assert_ne!(idle_sprite(Background::Horror, 0), idle_sprite(Background::Default, 0));
    }

    #[test]
    fn background_priority() {
        use crate::game::Ending;
        let mut s = BgState { followers: 200_000, day: 15, ..Default::default() };
        assert_eq!(background(&s), Background::SilverShield);
        s.followers = 2_000_000;
        s.day = 28;
        assert_eq!(background(&s), Background::GoldShield);
        s.angel_level = Some(3);
        assert_eq!(background(&s), Background::Kinen(3));
        s.horror = true;
        assert_eq!(background(&s), Background::Horror);
        s.ending = Some(Ending::Grand);
        assert_eq!(background(&s), Background::Grand);
        assert_eq!(background(&BgState::default()), Background::Default);
    }
}
