use std::collections::HashMap;

mod freeform;
pub use freeform::{FreeformPrompt, FreeformReply};

pub const AMERESPONSEPERCENTAGE: u32 = 20;

pub const AMERESPONSESEC: f64 = 0.4;

pub const THROTTLE_SEC: f64 = 1.5;

pub const RENDASURUNA_SEC: f64 = 1.0;

pub const RENDA_THRESHOLD: u32 = 4;

const AMESTAMPS: [&str; 8] = [
    "AmeStamp_ame",
    "AmeStamp_aseru",
    "AmeStamp_imajudori",
    "AmeStamp_kanzennakyuutai",
    "AmeStamp_kawaikunai",
    "AmeStamp_kiitenai",
    "AmeStamp_toketeiru",
    "AmeStamp_zzz",
];

const RENDASURUNA: [&str; 3] = ["renda_add1", "renda_add2", "renda_add3"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    Line(&'static str),

    Stamp(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct Ctx {
    pub now_ending: bool,

    pub moved: bool,

    pub stress: i32,

    pub last_is_player_stamp: bool,
}

fn reply_key(kind: &str) -> &'static str {
    match kind {
        "OK" => "OK",
        "Saikouka" => "Saikouka",
        "Pien" => "Pien",
        "Waritodoudemoii" => "Waritodoudemoii",
        "Gomen" => "Gomen",
        "Bujisibou" => "Bujisibou",
        "Love" => "Love",
        _ => "sorena",
    }
}

fn lines(ids: &[&'static str]) -> Vec<Reply> {
    ids.iter().copied().map(Reply::Line).collect()
}

fn stamps(ids: &[&'static str]) -> Vec<Reply> {
    ids.iter().copied().map(Reply::Stamp).collect()
}

fn base_pool(key: &str) -> Vec<Reply> {
    match key {
        "OK" => {
            let mut v = lines(&[
                "Jine_Reply_ok_1",
                "Jine_Reply_ok_2",
                "Jine_Reply_ok_3",
                "Jine_Reply_ok_4",
                "Jine_Reply_ok_5",
                "Jine_Reply_ok_6",
                "Jine_Reply_ok_7",
                "ok_add1",
                "ok_add2",
                "ok_add3",
            ]);
            v.extend(stamps(&["OK", "Saikouka", "Love"]));
            v
        }
        "Saikouka" => {
            let mut v = lines(&[
                "Jine_Reply_saikouka_1",
                "Jine_Reply_saikouka_2",
                "Jine_Reply_saikouka_3",
                "Jine_Reply_saikouka_4",
                "Jine_Reply_saikouka_5",
                "Jine_Reply_saikouka_6",
                "Jine_Reply_saikouka_7",
                "saikouka_add1",
                "saikouka_add2",
                "saikouka_add3",
            ]);
            v.extend(stamps(&["OK", "Saikouka", "Love"]));
            v
        }
        "Pien" => {
            let mut v = lines(&[
                "Jine_Reply_pien_1",
                "Jine_Reply_pien_2",
                "Jine_Reply_pien_3",
                "Jine_Reply_pien_4",
                "Jine_Reply_pien_5",
                "Jine_Reply_pien_6",
                "Jine_Reply_pien_7",
                "pien_add1",
                "pien_add2",
                "pien_add3",
            ]);
            v.extend(stamps(&["Bujisibou", "Gomen", "Pien"]));
            v
        }
        "Waritodoudemoii" => {
            let mut v = lines(&[
                "Jine_Reply_doudemoii_1",
                "Jine_Reply_doudemoii_2",
                "Jine_Reply_doudemoii_3",
                "Jine_Reply_doudemoii_4",
                "Jine_Reply_doudemoii_5",
                "Jine_Reply_doudemoii_6",
                "Jine_Reply_doudemoii_7",
                "doudemoii_add1",
                "doudemoii_add2",
                "doudemoii_add3",
            ]);
            v.extend(stamps(&["Sorena", "Waritodoudemoii"]));
            v
        }
        "Gomen" => {
            let mut v = lines(&[
                "Jine_Reply_gomen_1",
                "Jine_Reply_gomen_2",
                "Jine_Reply_gomen_3",
                "Jine_Reply_gomen_4",
                "Jine_Reply_gomen_5",
                "Jine_Reply_gomen_6",
                "Jine_Reply_gomen_7",
                "gomen_add1",
                "gomen_add2",
                "gomen_add3",
            ]);
            v.extend(stamps(&["Bujisibou", "Gomen", "Pien"]));
            v
        }
        "Bujisibou" => {
            let mut v = lines(&[
                "Jine_Reply_sibou_1",
                "Jine_Reply_sibou_2",
                "Jine_Reply_sibou_3",
                "Jine_Reply_sibou_4",
                "Jine_Reply_sibou_5",
                "Jine_Reply_sibou_6",
                "Jine_Reply_sibou_7",
                "dead_add1",
                "dead_add2",
                "dead_add3",
            ]);
            v.extend(stamps(&["Bujisibou", "Gomen", "Pien"]));
            v
        }
        "Love" => {
            let mut v = lines(&[
                "Jine_Reply_love_1",
                "Jine_Reply_love_2",
                "Jine_Reply_love_3",
                "Jine_Reply_love_4",
                "Jine_Reply_love_5",
                "Jine_Reply_love_6",
                "Jine_Reply_love_7",
                "love_add1",
                "love_add2",
                "love_add3",
            ]);
            v.extend(stamps(&["Sorena", "Saikouka", "Love"]));
            v
        }
        _ => {
            let mut v = lines(&[
                "Jine_Reply_sorena_1",
                "Jine_Reply_sorena_2",
                "Jine_Reply_sorena_3",
                "Jine_Reply_sorena_4",
                "Jine_Reply_sorena_5",
                "Jine_Reply_sorena_6",
                "sorena_add1",
                "sorena_add2",
                "sorena_add3",
            ]);
            v.extend(stamps(&["Sorena", "Waritodoudemoii"]));
            v
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Pending {
    Reply(&'static str),

    Renda,
}

#[derive(Debug, Default)]
pub struct Tekitouhenji {
    button_lang: Option<crate::stream::Lang>,
    unlock_ms: [u64; crate::scene::USER_STAMPS.len()],

    count: u32,

    last: Option<f64>,

    kind: &'static str,

    pending: Vec<(f64, Pending)>,

    pools: HashMap<&'static str, Vec<Reply>>,
}

fn deadline_reached(now: f64, due: f64) -> bool {
    due - now <= f64::EPSILON * due.abs()
}

impl Tekitouhenji {
    fn sync_buttons(&mut self) {
        let lang = crate::settings::current_lang();
        if self.button_lang != Some(lang) {
            self.button_lang = Some(lang);
            self.unlock_ms.fill(0);
        }
    }

    pub fn try_stamp(&mut self, index: usize, now_ms: u64, now: f64) -> bool {
        self.sync_buttons();
        let Some(unlock) = self.unlock_ms.get_mut(index) else {
            return false;
        };
        if now_ms < *unlock {
            return false;
        }
        *unlock = now_ms.saturating_add(500);
        self.on_stamp(now, crate::scene::USER_STAMPS[index]);
        true
    }

    pub fn new() -> Self {
        Self {
            kind: "sorena",
            ..Default::default()
        }
    }

    pub fn on_stamp(&mut self, now: f64, kind: &'static str) {
        self.count += 1;
        self.last = Some(now);
        self.kind = kind;
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    pub fn tick(&mut self, now: f64, ctx: &Ctx, mut rng: impl FnMut(u32) -> u32) -> Vec<Reply> {
        self.sync_buttons();
        if let Some(t) = self.last {
            if deadline_reached(now, t + THROTTLE_SEC) {
                let counter = self.count;
                self.count = 0;
                self.last = None;

                if !ctx.now_ending
                    && !ctx.moved
                    && ctx.stress < 80
                    && counter < RENDA_THRESHOLD
                    && ctx.last_is_player_stamp
                    && rng(100) > AMERESPONSEPERCENTAGE
                {
                    let key = reply_key(self.kind);
                    let pool = self.pools.entry(key).or_insert_with(|| base_pool(key));

                    pool.extend(stamps(&AMESTAMPS));
                    self.pending.push((now + AMERESPONSESEC, Pending::Reply(key)));
                }

                if !ctx.now_ending && ctx.stress < 80 && counter >= RENDA_THRESHOLD {
                    self.pending.push((now + RENDASURUNA_SEC, Pending::Renda));
                }
            }
        }
        let mut out = Vec::new();
        let mut rest = Vec::with_capacity(self.pending.len());
        for (due, p) in self.pending.drain(..) {
            if !deadline_reached(now, due) {
                rest.push((due, p));
                continue;
            }
            match p {
                Pending::Reply(key) => {
                    let pool = self.pools.get(key).expect("пул создан при планировании");
                    let i = rng(pool.len() as u32) as usize;
                    out.push(pool[i]);
                }
                Pending::Renda => {
                    let i = rng(RENDASURUNA.len() as u32) as usize;
                    out.push(Reply::Line(RENDASURUNA[i]));
                }
            }
        }
        self.pending = rest;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_ctx() -> Ctx {
        Ctx {
            now_ending: false,
            moved: false,
            stress: 0,
            last_is_player_stamp: true,
        }
    }

    fn mid(n: u32) -> u32 {
        n / 2
    }

    #[test]
    fn language_rebuild_unlocks_buttons_and_preserves_sticker_burst() {
        use crate::settings::select_lang;
        use crate::stream::Lang;

        let mut t = Tekitouhenji::new();
        select_lang(Lang::Jp);
        assert!(t.try_stamp(0, 0, 0.0));
        assert!(t.try_stamp(1, 50, 0.05));
        select_lang(Lang::En);
        assert!(t.tick(0.1, &ok_ctx(), mid).is_empty());
        select_lang(Lang::Jp);
        assert!(t.try_stamp(0, 150, 0.15));
        assert!(!t.try_stamp(0, 160, 0.16));
        select_lang(Lang::En);
        assert!(t.try_stamp(0, 200, 0.2));
        assert!(t.tick(1.7, &ok_ctx(), |_| unreachable!()).is_empty());
        select_lang(Lang::Jp);
        assert_eq!(t.tick(2.7, &ok_ctx(), |_| 0), [Reply::Line("renda_add1")]);
    }

    #[test]
    fn interruption_blocks_only_replies_still_waiting_for_throttle() {
        let mut t = Tekitouhenji::new();
        t.on_stamp(0.0, "OK");
        assert!(t.tick(1.5, &ok_ctx(), mid).is_empty());
        t.on_stamp(1.6, "Love");
        let interrupted = Ctx {
            last_is_player_stamp: false,
            ..ok_ctx()
        };
        assert_eq!(t.tick(1.9, &interrupted, |_| 0), [Reply::Line("Jine_Reply_ok_1")]);
        assert!(t.tick(3.1, &interrupted, |_| unreachable!()).is_empty());
        assert!(t.tick(3.5, &ok_ctx(), |_| unreachable!()).is_empty());
        assert_eq!(t.pending(), 0);
    }

    #[test]
    fn alternating_buttons_can_trigger_renda_without_waiting_for_unlock() {
        let mut t = Tekitouhenji::new();
        assert!(!t.try_stamp(8, 0, 0.0));
        assert!(t.try_stamp(0, 0, 0.0));
        assert!(t.try_stamp(1, 100, 0.1));
        assert!(!t.try_stamp(0, 499, 0.499));
        assert!(t.try_stamp(0, 500, 0.5));
        assert!(t.try_stamp(2, 600, 0.6));
        assert!(t.tick(2.1, &ok_ctx(), |_| unreachable!()).is_empty());
        assert_eq!(t.tick(3.1, &ok_ctx(), |_| 0), [Reply::Line("renda_add1")]);
    }

    #[test]
    fn stamp_reply_fires_at_exact_400ms_boundary() {
        let mut t = Tekitouhenji::new();
        for start in [2_u64, 3002] {
            let seconds = |ms: u64| (start + ms) as f64 / 1000.0;
            t.on_stamp(seconds(0), "OK");
            assert!(t.tick(seconds(1500), &ok_ctx(), mid).is_empty());
            assert_eq!(t.pending(), 1);
            assert!(t.tick(seconds(1899), &ok_ctx(), mid).is_empty());
            assert_eq!(t.tick(seconds(1900), &ok_ctx(), mid).len(), 1);
            assert_eq!(t.pending(), 0);
        }
    }

    #[test]
    fn single_stamp_replies_after_throttle_and_400ms() {
        let mut t = Tekitouhenji::new();
        t.on_stamp(0.0, "OK");
        assert_eq!(t.tick(1.49, &ok_ctx(), mid), vec![], "throttle ещё капает");

        assert!(t.tick(1.5, &ok_ctx(), mid).is_empty());
        assert_eq!(t.pending(), 1);
        assert!(t.tick(1.89, &ok_ctx(), mid).is_empty());
        let out = t.tick(1.9, &ok_ctx(), mid);
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(t.pending() == 0);

        assert!(matches!(out[0], Reply::Line(_) | Reply::Stamp(_)));
    }

    #[test]
    fn late_throttle_check_starts_full_delay_and_latches_conditions() {
        for (count, delay) in [(3, 0.4), (4, 1.0)] {
            let mut t = Tekitouhenji::new();
            for i in 0..count {
                t.on_stamp(i as f64 * 0.5, "OK");
            }
            let ctx = Ctx { stress: 79, ..ok_ctx() };
            assert!(t
                .tick(6.0, &ctx, |n| {
                    assert_eq!(count, 3);
                    assert_eq!(n, 100);
                    21
                })
                .is_empty());
            let blocked = Ctx {
                now_ending: true,
                stress: 80,
                ..ctx
            };
            assert!(t.tick(6.0 + delay - 0.001, &blocked, |_| unreachable!()).is_empty());
            assert_eq!(t.tick(6.0 + delay, &blocked, mid).len(), 1);
            assert_eq!(t.pending(), 0);
        }
    }

    #[test]
    fn pool_starts_with_specific_items_then_grows_by_amestamps() {
        let mut t = Tekitouhenji::new();

        let mut last_idx = |n: u32| if n == 100 { 50 } else { n - 1 };
        t.on_stamp(0.0, "Love");
        t.tick(1.5, &ok_ctx(), &mut last_idx);
        let out = t.tick(1.9, &ok_ctx(), &mut last_idx);
        assert_eq!(out, vec![Reply::Stamp("AmeStamp_zzz")], "последний — amestamp");

        assert_eq!(t.pools["Love"].len(), 21);

        t.on_stamp(10.0, "Love");
        t.tick(11.5, &ok_ctx(), &mut last_idx);
        let out = t.tick(11.9, &ok_ctx(), &mut last_idx);
        assert_eq!(out, vec![Reply::Stamp("AmeStamp_zzz")]);
        assert_eq!(t.pools["Love"].len(), 29);
    }

    #[test]
    fn four_in_a_row_gives_rendasuruna_after_one_second() {
        let mut t = Tekitouhenji::new();
        for at in [0.0, 0.5, 1.0, 1.5] {
            t.on_stamp(at, "Pien");
        }

        assert!(t.tick(3.0, &ok_ctx(), mid).is_empty());
        assert_eq!(t.pending(), 1);
        assert!(t.tick(3.99, &ok_ctx(), mid).is_empty());
        let out = t.tick(4.0, &ok_ctx(), mid);
        assert_eq!(out.len(), 1);
        let Reply::Line(id) = out[0] else { panic!("{out:?}") };
        assert!(RENDASURUNA.contains(&id), "{id}");

        assert!(!t.pools.contains_key("Pien"));
    }

    #[test]
    fn counter_is_per_burst_not_whole_game() {
        let mut t = Tekitouhenji::new();

        for at in [0.0, 0.2, 0.4] {
            t.on_stamp(at, "OK");
        }
        t.tick(1.9, &ok_ctx(), mid);
        assert_eq!(t.count, 0, "Scan пересоздан после срабатывания");

        for at in [3.0, 3.2, 3.4] {
            t.on_stamp(at, "OK");
        }
        t.tick(5.0, &ok_ctx(), mid);
        let out = t.tick(5.4, &ok_ctx(), mid);
        assert_eq!(out.len(), 1, "ответ на серию из 3, а не rendasuruna");
        assert!(matches!(out[0], Reply::Line(_) | Reply::Stamp(_)));
    }

    #[test]
    fn chance_gate_does_not_reply_without_rng_pass() {
        let mut t = Tekitouhenji::new();
        t.on_stamp(0.0, "OK");
        let mut twenty = |_: u32| 20;
        t.tick(1.5, &ok_ctx(), &mut twenty);
        assert!(t.tick(2.0, &ok_ctx(), &mut twenty).is_empty());
        assert_eq!(t.pending(), 0);
    }

    #[test]
    fn conditions_block_reply_but_rendasuruna_ignores_moved_and_last() {
        let mut base = Tekitouhenji::new();
        for at in [0.0, 0.5, 1.0, 1.5] {
            base.on_stamp(at, "OK");
        }

        let ctx = Ctx {
            now_ending: false,
            moved: true,
            stress: 0,
            last_is_player_stamp: false,
        };
        base.tick(3.0, &ctx, mid);
        assert_eq!(base.tick(4.0, &ctx, mid).len(), 1);

        for ctx in [
            Ctx {
                now_ending: true,
                ..ok_ctx()
            },
            Ctx {
                moved: true,
                ..ok_ctx()
            },
            Ctx { stress: 80, ..ok_ctx() },
            Ctx {
                last_is_player_stamp: false,
                ..ok_ctx()
            },
        ] {
            let mut t = Tekitouhenji::new();
            t.on_stamp(0.0, "OK");
            t.tick(1.5, &ctx, mid);
            assert!(t.tick(2.0, &ctx, mid).is_empty(), "{ctx:?}");
        }

        for ctx in [
            Ctx {
                now_ending: true,
                ..ok_ctx()
            },
            Ctx {
                stress: 100,
                ..ok_ctx()
            },
        ] {
            let mut t = Tekitouhenji::new();
            for at in [0.0, 0.2, 0.4, 0.6] {
                t.on_stamp(at, "OK");
            }
            t.tick(2.2, &ctx, mid);
            assert!(t.tick(3.2, &ctx, mid).is_empty(), "{ctx:?}");
        }
    }

    #[test]
    fn stamp_type_selects_pool_and_default_is_sorena() {
        for (kind, key) in [
            ("OK", "OK"),
            ("Saikouka", "Saikouka"),
            ("Pien", "Pien"),
            ("Waritodoudemoii", "Waritodoudemoii"),
            ("Gomen", "Gomen"),
            ("Bujisibou", "Bujisibou"),
            ("Love", "Love"),
            ("Sorena", "sorena"),
            ("AmeStamp_zzz", "sorena"),
        ] {
            assert_eq!(reply_key(kind), key, "{kind}");
        }
        let sorena = base_pool("sorena");
        assert!(sorena.contains(&Reply::Line("Jine_Reply_sorena_1")));
        assert!(
            !sorena.contains(&Reply::Stamp("AmeStamp_zzz")),
            "amestamps добавляются при вызове, не в базе"
        );
    }

    #[test]
    fn all_reply_ids_exist_in_line_master() {
        let line = crate::master::line();
        for key in [
            "OK",
            "Saikouka",
            "Pien",
            "Waritodoudemoii",
            "Gomen",
            "Bujisibou",
            "Love",
            "sorena",
        ] {
            for r in base_pool(key).iter().filter_map(|r| match r {
                Reply::Line(id) => Some(*id),
                _ => None,
            }) {
                assert!(line.find(r).is_some(), "{key}: {r} нет в line");
            }
        }
        for id in RENDASURUNA {
            assert!(line.find(id).is_some(), "{id} нет в line");
        }
    }

    #[test]
    fn all_stamp_types_have_sprites() {
        let json: serde_json::Value =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/stamps.json"))).unwrap();
        let names: Vec<&str> = AMESTAMPS
            .iter()
            .copied()
            .chain([
                "OK",
                "Saikouka",
                "Love",
                "Sorena",
                "Waritodoudemoii",
                "Bujisibou",
                "Gomen",
                "Pien",
            ])
            .collect();
        for n in names {
            assert!(json.get(n).is_some(), "нет StampType {n}");
        }
    }
}
