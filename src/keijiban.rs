use crate::master::{Row, Table};
use crate::stream::{body, Lang};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Res {
    pub handle: String,
    pub no: i64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thread {
    pub title: String,
    pub replies: Vec<Res>,
    pub input: String,

    pub read_only: bool,
}

#[derive(Clone, Copy)]
pub struct PostScroll {
    started: u64,
    from: f32,
}

impl PostScroll {
    pub fn new(started: u64, from: f32) -> Self {
        Self { started, from }
    }

    pub fn frame(self, now: u64) -> (f32, f32) {
        let elapsed = now.saturating_sub(self.started).min(4000);
        (self.from, elapsed as f32 / 4000.0)
    }
}

pub fn thread_rank(f: i32) -> &'static str {
    if f > 500_000 {
        if f > 1_000_000 {
            "Legend3"
        } else if f > 750_000 {
            "Legend2"
        } else {
            "Legend1"
        }
    } else if f > 100_000 {
        if f > 400_000 {
            "Angel3"
        } else if f > 200_000 {
            "Angel2"
        } else {
            "Angel1"
        }
    } else if f > 10_000 {
        if f > 80_000 {
            "Shuueki3"
        } else if f > 40_000 {
            "Shuueki2"
        } else {
            "Shuueki1"
        }
    } else if f > 5_000 {
        "Normal3"
    } else if f > 2_000 {
        "Normal2"
    } else {
        "Normal1"
    }
}

pub struct Ctx<'a> {
    pub followers: i32,
    pub day: i32,
    pub day_part: i32,
    pub horror: bool,

    pub ending: Option<&'a str>,

    pub jien: &'a str,
}

fn text_of(kitune: &Table, id: &str, lang: Lang) -> String {
    kitune.find(id).map(|r| body(r, lang).to_string()).unwrap_or_default()
}

fn replies_for(kitune: &Table, rank: &str, sys: &Table, lang: Lang) -> Vec<Res> {
    let handle = sys
        .find("Kitsune_Handle")
        .map(|r| body(r, lang).to_string())
        .unwrap_or_default();
    kitune
        .0
        .iter()
        .filter(|r: &&Row| r.str("FollowerRank") == rank)
        .map(|r| Res {
            handle: handle.clone(),
            no: r.int("ResNumber"),
            text: text_of(kitune, r.id(), lang),
        })
        .collect()
}

fn select_thread(c: &Ctx, num: i32) -> Option<(&'static str, bool)> {
    let rank = match c.ending {
        Some("Yami") => "Charisma",
        Some("Ideon") => "Ideon",
        _ if !c.horror => return Some((thread_rank(c.followers), false)),
        _ => match (c.day, num) {
            (26, _) if c.day_part == 0 => "Horror_Day2_BeforeHaishin",
            (26, _) => "Horror_Day2_AfterHaishin",
            (27, -1) => return None,
            (27, 0) => "Horror_Day3_first",
            (27, 1) => "Horror_Day3_second",
            (27, _) => "Horror_Day3_third",
            _ => "",
        },
    };
    Some((rank, true))
}

pub fn update_contents(c: &Ctx, num: i32, sys: &Table, kitune: &Table, lang: Lang) -> Option<Thread> {
    let mut thread = Thread {
        title: String::new(),
        replies: Vec::new(),
        input: jien_text(kitune, lang),
        read_only: false,
    };
    thread.refresh(c, num, sys, kitune, lang).then_some(thread)
}

impl Thread {
    pub fn refresh(&mut self, c: &Ctx, num: i32, sys: &Table, kitune: &Table, lang: Lang) -> bool {
        let Some((rank, read_only)) = select_thread(c, num) else {
            return false;
        };
        let id = format!("Suretai_{}", rank.trim_end_matches(['1', '2', '3']));
        self.title = text_of(sys, &id, lang);
        self.read_only |= read_only;
        self.replies.extend(replies_for(kitune, rank, sys, lang));
        if !c.jien.is_empty() {
            let handle = text_of(sys, "Kitsune_Handle", lang);
            self.replies.push(Res {
                handle,
                no: 11,
                text: c.jien.to_string(),
            });
        }
        true
    }

    pub fn submit_jien(&mut self, sys: &Table, kitune: &Table, lang: Lang, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        if self.read_only {
            return false;
        }
        self.replies.push(jien(sys, kitune, lang, roll));
        self.input.clear();
        true
    }
}

fn jien_text(kitune: &Table, lang: Lang) -> String {
    let mut text = text_of(kitune, "Kitune_Ending_Charisma_12", lang);
    text.push_str(include_str!("../data/jien.txt"));
    text
}

pub fn jien(sys: &Table, kitune: &Table, lang: Lang, roll: &mut dyn FnMut(u32) -> u32) -> Res {
    let handle = sys
        .find("Kitsune_Handle")
        .map(|r| body(r, lang).to_string())
        .unwrap_or_default();
    Res {
        handle,
        no: roll(900) as i64 + 11,
        text: jien_text(kitune, lang),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    fn ctx(f: i32) -> Ctx<'static> {
        Ctx {
            followers: f,
            day: 5,
            day_part: 0,
            horror: false,
            ending: None,
            jien: "",
        }
    }

    #[test]
    fn post_scroll_keeps_its_origin_and_restarts_from_the_new_position() {
        let scroll = PostScroll::new(100, 120.0);
        assert_eq!(scroll.frame(99), (120.0, 0.0));
        assert_eq!(scroll.frame(2100), (120.0, 0.5));
        assert!(scroll.frame(4099).1 < 1.0);
        assert_eq!(scroll.frame(4100), (120.0, 1.0));
        assert_eq!(scroll.frame(5000), (120.0, 1.0));
        let next = PostScroll::new(5100, 380.0);
        assert_eq!(next.frame(5100), (380.0, 0.0));
        assert_eq!(next.frame(7100), (380.0, 0.5));
    }

    #[test]
    fn rank_thresholds() {
        let cases = [
            (1, "Normal1"),
            (2000, "Normal1"),
            (2001, "Normal2"),
            (5001, "Normal3"),
            (10_000, "Normal3"),
            (10_001, "Shuueki1"),
            (40_001, "Shuueki2"),
            (80_001, "Shuueki3"),
            (100_001, "Angel1"),
            (200_001, "Angel2"),
            (400_001, "Angel3"),
            (500_001, "Legend1"),
            (750_001, "Legend2"),
            (1_000_001, "Legend3"),
        ];
        for (f, r) in cases {
            assert_eq!(thread_rank(f), r, "{f}");
        }
    }

    #[test]
    fn normal_thread_title_and_ten_replies() {
        let (sys, k) = (master::system_text(), master::kitune());
        let t = update_contents(&ctx(1000), -1, &sys, &k, Lang::En).unwrap();
        assert_eq!(t.title, "Anyone here know KAngel?");
        assert!(!t.read_only);
        assert_eq!(t.replies.len(), 10);
        assert_eq!(
            t.replies.iter().map(|r| r.no).collect::<Vec<_>>(),
            (1..=10).collect::<Vec<i64>>()
        );
        assert!(t.replies.iter().all(|r| r.handle == "Anonymous" && !r.text.is_empty()));

        let l = update_contents(&ctx(2_000_000), -1, &sys, &k, Lang::En).unwrap();
        assert_eq!(l.title, "Bow down to our internet angel");
        assert_ne!(l.replies[0].text, t.replies[0].text);
    }

    #[test]
    fn jien_reply_added_as_number_11() {
        let (sys, k) = (master::system_text(), master::kitune());
        let mut c = ctx(1000);
        c.jien = "лиса была здесь";
        let t = update_contents(&c, -1, &sys, &k, Lang::En).unwrap();
        assert_eq!(t.replies.len(), 11);
        assert_eq!((t.replies[10].no, t.replies[10].text.as_str()), (11, "лиса была здесь"));
    }

    #[test]
    fn endings_and_horror_threads_are_read_only() {
        let (sys, k) = (master::system_text(), master::kitune());
        let mut c = ctx(1000);
        c.ending = Some("Yami");
        let t = update_contents(&c, -1, &sys, &k, Lang::En).unwrap();
        assert_eq!(
            (t.title.as_str(), t.replies.len(), t.read_only),
            ("Anyone here remember KAngel?", 21, true)
        );
        c.ending = Some("Ideon");
        let t = update_contents(&c, -1, &sys, &k, Lang::En).unwrap();
        assert_eq!((t.replies.len(), t.read_only), (10, true));
        assert!(t.title.contains("World's Top Streamer"));
        let mut h = Ctx {
            followers: 1000,
            day: 26,
            day_part: 0,
            horror: true,
            ending: None,
            jien: "",
        };
        let before = update_contents(&h, -1, &sys, &k, Lang::En).unwrap();
        assert!(before.title.contains("pukes on ca"));
        h.day_part = 1;
        let after = update_contents(&h, -1, &sys, &k, Lang::En).unwrap();
        assert!(after.title.contains("in-toilet"));
        h.day = 27;
        assert!(update_contents(&h, -1, &sys, &k, Lang::En).is_none());
        for (n, title) in [
            (0, "Ok honest opinions about puKAngel?"),
            (1, "OMGkawaiiAngel"),
            (2, "Favorite KAngel moments?"),
            (7, "Favorite KAngel moments?"),
        ] {
            let t = update_contents(&h, n, &sys, &k, Lang::En).unwrap();
            assert_eq!(t.title, title);
            assert_eq!(t.replies.len(), 5);
        }
    }

    #[test]
    fn posting_clears_input_until_reopen_and_preserves_event_reply() {
        let (sys, k) = (master::system_text(), master::kitune());
        let mut c = ctx(1000);
        c.jien = "event";
        let open = |c: &Ctx| update_contents(c, -1, &sys, &k, Lang::Ru).unwrap();
        let mut t = open(&c);
        let initial = t.clone();
        assert!(t.submit_jien(&sys, &k, Lang::Ru, &mut |_| 42));
        assert_eq!(t.replies[11].no, 53);
        assert_eq!(t.replies[11].text, initial.input);
        assert!(t.input.is_empty());
        assert_eq!(open(&c), initial);
        c.horror = true;
        c.day = 26;
        let mut locked = open(&c);
        assert!(!locked.submit_jien(&sys, &k, Lang::Ru, &mut |_| unreachable!()));
        assert_eq!(locked, open(&c));
    }

    #[test]
    fn refresh_appends_without_resetting_posted_input_or_reopening_controls() {
        let (sys, k) = (master::system_text(), master::kitune());
        let mut c = ctx(2000);
        let mut t = update_contents(&c, -1, &sys, &k, Lang::En).unwrap();
        for draw in [0, 899] {
            assert!(t.submit_jien(&sys, &k, Lang::En, &mut |n| {
                assert_eq!(n, 900);
                draw
            }));
        }
        assert_eq!((t.replies[10].no, t.replies[11].no), (11, 910));
        let posted = t.clone();
        c.horror = true;
        c.day = 27;
        c.jien = "event";
        assert!(!t.refresh(&c, -1, &sys, &k, Lang::Ru));
        assert_eq!(t, posted);
        assert!(t.refresh(&c, 1, &sys, &k, Lang::Ru));
        let mini = update_contents(&c, 1, &sys, &k, Lang::Ru).unwrap();
        assert_eq!(t.title, mini.title);
        assert_eq!(t.replies[..12], posted.replies);
        assert_eq!(t.replies[12..], mini.replies);
        assert_eq!(t.replies.last().unwrap().text, "event");
        assert!(t.input.is_empty() && t.read_only);
        c.horror = false;
        c.followers += 1;
        assert!(t.refresh(&c, -1, &sys, &k, Lang::En));
        assert!(t.read_only && t.input.is_empty());
        let reopened = update_contents(&c, -1, &sys, &k, Lang::En).unwrap();
        assert!(!reopened.read_only && !reopened.input.is_empty());
        assert_eq!(t.replies[18..], reopened.replies);
    }

    #[test]
    fn jien_number_range_and_text() {
        let (sys, k) = (master::system_text(), master::kitune());
        let lo = jien(&sys, &k, Lang::En, &mut |_| 0);
        let hi = jien(&sys, &k, Lang::En, &mut |n| n - 1);
        assert_eq!((lo.no, hi.no), (11, 910));
        let (caption, art) = lo.text.split_once('\n').unwrap();
        assert_eq!(caption, k.find("Kitune_Ending_Charisma_12").unwrap().str("BodyEn"));
        assert_eq!(art.lines().count(), 26);
        assert!(!art.contains('\r'));
        assert_eq!(lo.handle, "Anonymous");
        let ru = jien(&sys, &k, Lang::Ru, &mut |_| 0);
        let (translated, same_art) = ru.text.split_once('\n').unwrap();
        assert_eq!(translated, k.find("Kitune_Ending_Charisma_12").unwrap().str("BodyRu"));
        assert_eq!(same_art, art);
    }
}
