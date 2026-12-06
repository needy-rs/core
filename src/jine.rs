//! `EventTekitouhenji` (`decomp/ngov3/EventTekitouhenji.cs`): авто-ответы Аме на стикеры игрока.
//!
//! Оригинал — две одинаковые Rx-подписки на `JineManager.OnChangeHistory`:
//! `Where(responseType == Stamp && user == pi).Scan(0, +1).Throttle(1.5s).FirstOrDefault().RepeatUntilDestroy()`.
//! `FirstOrDefault` + `RepeatUntilDestroy` пересоздают `Scan` после каждого срабатывания, поэтому счётчик —
//! это число стикеров **в текущей серии** (пауза между ними меньше 1.5 с), а не за всю игру.
//!
//! Подписка №1: `nowEnding == None && !Moved && Stress < 80 && counter < 4 && last == стикер игрока &&
//! Random.Range(0,100) > 20` → через 400 мс `AddJineHistory` случайного элемента пула по последнему
//! `StampType` (+ 8 `amestamps`).
//! Подписка №2: `nowEnding == None && Stress < 80 && counter >= 4` → через 1000 мс `rendasuruna`.
//!
//! В C# пул — статический `List<JineData>`, к которому каждый вызов делает `AddRange(amestamps)`, то есть
//! список растёт с каждым ответом. Порт повторяет это поведение (влияет на распределение).
//!
//! Модуль не знает ни про окно, ни про тексты: он отдаёт [`Reply`], а слой `desktop` кладёт их в историю JINE.

use std::collections::HashMap;

/// `AMERESPONSEPERCENTAGE = 20`: ответ не отправляется при `Random.Range(0,100) <= 20`.
pub const AMERESPONSEPERCENTAGE: u32 = 20;
/// `AMERESPONSEMILLISECOND = 400` — пауза перед ответом.
pub const AMERESPONSESEC: f64 = 0.4;
/// `Throttle(TimeSpan.FromSeconds(1.5))`.
pub const THROTTLE_SEC: f64 = 1.5;
/// `await UniTask.Delay(1000)` перед `rendasuruna`.
pub const RENDASURUNA_SEC: f64 = 1.0;
/// Порог «подряд»: при `counter >= 4` отвечает подписка №2, подписка №1 молчит.
pub const RENDA_THRESHOLD: u32 = 4;

/// Стикеры Аме (`amestamps`), которые оригинал добавляет в любой выбранный пул.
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

/// `rendasuruna`.
const RENDASURUNA: [&str; 3] = ["renda_add1", "renda_add2", "renda_add3"];

/// Элемент ответа: либо реплика `JineType`, либо стикер Аме `StampType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// Идентификатор строки `line` (`Jine_Reply_*`, `*_add*`).
    Line(&'static str),
    /// Имя `StampType` из `data/stamps.json`.
    Stamp(&'static str),
}

/// Снимок состояния игры на момент истечения throttle — условия обеих подписок.
#[derive(Debug, Clone, Copy)]
pub struct Ctx {
    /// `EventManager.nowEnding != EndingType.Ending_None`.
    pub now_ending: bool,
    /// `StatusManager.Moved`.
    pub moved: bool,
    /// `StatusManager.GetStatus(StatusType.Stress)`.
    pub stress: i32,
    /// `JineManager.history.Last()` — стикер игрока (`responseType == Stamp && user == pi`).
    pub last_is_player_stamp: bool,
}

/// Пул ответов по последнему `StampType` игрока (`switch` из `EventTekitouhenji`).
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

/// Базовый список без `amestamps` (их оригинал добавляет при каждом срабатывании).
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

/// Что ждёт своей задержки.
#[derive(Debug, Clone, Copy)]
enum Pending {
    /// Случайный элемент пула `key` (выбор — через 400 мс).
    Reply(&'static str),
    /// `rendasuruna` (через 1000 мс).
    Renda,
}

/// Состояние `EventTekitouhenji` для одного окна JINE.
#[derive(Debug, Default)]
pub struct Tekitouhenji {
    /// `Scan` текущей серии: стикеры после последнего срабатывания throttle.
    count: u32,
    /// Время последнего стикера игрока (момент, когда throttle ещё капает).
    last: Option<f64>,
    /// `lastStamp` — тип последнего стикера игрока.
    kind: &'static str,
    /// Запланированные ответы: (время отправки, что отправить).
    pending: Vec<(f64, Pending)>,
    /// Растущие пулы (порт `rawdatas.AddRange(amestamps)`).
    pools: HashMap<&'static str, Vec<Reply>>,
}

impl Tekitouhenji {
    pub fn new() -> Self {
        Self { kind: "sorena", ..Default::default() }
    }

    /// Стикер игрока (`JineView2D` + `OnChangeHistory`): [`kind`] — имя `StampType`
    /// (индекс `USER_STAMPS`, например `"OK"`).
    pub fn on_stamp(&mut self, now: f64, kind: &'static str) {
        self.count += 1;
        self.last = Some(now);
        self.kind = kind;
    }

    /// Сколько ответов ждёт задержки (для стенда/тестов).
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Тик раз в кадр: истечение throttle, планирование и выдача готовых ответов.
    /// `rng(n)` — `Random.Range(0, n)`; в C# между планированием и выбором проходит задержка,
    /// поэтому оба вызова идут здесь же, но выбор — из уже выросшего пула (как живой `List`).
    pub fn tick(&mut self, now: f64, ctx: &Ctx, mut rng: impl FnMut(u32) -> u32) -> Vec<Reply> {
        // `Throttle(1.5s)` истёк — серия закрыта, обе подписки получают одно и то же `counter`
        if let Some(t) = self.last {
            if now - t >= THROTTLE_SEC {
                let counter = self.count;
                self.count = 0;
                self.last = None;
                // подписка №1: авто-ответ на одиночный/недлинный ряд стикеров
                if !ctx.now_ending
                    && !ctx.moved
                    && ctx.stress < 80
                    && counter < RENDA_THRESHOLD
                    && ctx.last_is_player_stamp
                    && rng(100) > AMERESPONSEPERCENTAGE
                {
                    let key = reply_key(self.kind);
                    let pool = self.pools.entry(key).or_insert_with(|| base_pool(key));
                    // `rawdatas.AddRange(amestamps)` — список живёт между ответами и растёт
                    pool.extend(stamps(&AMESTAMPS));
                    self.pending.push((now + AMERESPONSESEC, Pending::Reply(key)));
                }
                // подписка №2: «не спамь стикерами»
                if !ctx.now_ending && ctx.stress < 80 && counter >= RENDA_THRESHOLD {
                    self.pending.push((now + RENDASURUNA_SEC, Pending::Renda));
                }
            }
        }
        let mut out = Vec::new();
        let mut rest = Vec::with_capacity(self.pending.len());
        for (due, p) in self.pending.drain(..) {
            if due > now {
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
        Ctx { now_ending: false, moved: false, stress: 0, last_is_player_stamp: true }
    }

    /// `Random.Range(0,n)` → `n/2` (для проверки шанса `100/2 = 50 > 20`).
    fn mid(n: u32) -> u32 {
        n / 2
    }

    #[test]
    fn single_stamp_replies_after_throttle_and_400ms() {
        let mut t = Tekitouhenji::new();
        t.on_stamp(0.0, "OK");
        assert_eq!(t.tick(1.49, &ok_ctx(), mid), vec![], "throttle ещё капает");
        // 1.5 с — throttle истёк, ответ запланирован на +400 мс
        assert!(t.tick(1.5, &ok_ctx(), mid).is_empty());
        assert_eq!(t.pending(), 1);
        assert!(t.tick(1.89, &ok_ctx(), mid).is_empty());
        let out = t.tick(1.9, &ok_ctx(), mid);
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(t.pending() == 0);
        // пул `ok` + 8 `amestamps`: специфичные строки/стикеры и amestamps
        assert!(matches!(out[0], Reply::Line(_) | Reply::Stamp(_)));
    }

    #[test]
    fn pool_starts_with_specific_items_then_grows_by_amestamps() {
        let mut t = Tekitouhenji::new();
        // rng(100) = 50 → ответ; выбор из пула: `rng(n)` вернёт `n-1` → последний элемент
        let mut last_idx = |n: u32| if n == 100 { 50 } else { n - 1 };
        t.on_stamp(0.0, "Love");
        t.tick(1.5, &ok_ctx(), &mut last_idx);
        let out = t.tick(1.9, &ok_ctx(), &mut last_idx);
        assert_eq!(out, vec![Reply::Stamp("AmeStamp_zzz")], "последний — amestamp");
        // базовый пул `love`: 7+3 строк + 3 стикера = 13, после AddRange — 21
        assert_eq!(t.pools["Love"].len(), 21);
        // второй ответ снова добавляет 8 amestamps (список в C# живёт между вызовами)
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
        // 1.5 с после последнего: counter = 4 → подписка №1 молчит, №2 планирует rendasuruna
        assert!(t.tick(3.0, &ok_ctx(), mid).is_empty());
        assert_eq!(t.pending(), 1);
        assert!(t.tick(3.99, &ok_ctx(), mid).is_empty());
        let out = t.tick(4.0, &ok_ctx(), mid);
        assert_eq!(out.len(), 1);
        let Reply::Line(id) = out[0] else { panic!("{out:?}") };
        assert!(RENDASURUNA.contains(&id), "{id}");
        // пул `pien` не рос: `AddRange(amestamps)` делает только подписка №1
        assert!(!t.pools.contains_key("Pien"));
    }

    #[test]
    fn counter_is_per_burst_not_whole_game() {
        let mut t = Tekitouhenji::new();
        // три стикера → обычный ответ
        for at in [0.0, 0.2, 0.4] {
            t.on_stamp(at, "OK");
        }
        t.tick(1.9, &ok_ctx(), mid);
        assert_eq!(t.count, 0, "Scan пересоздан после срабатывания");
        // ещё три стикера — снова серия 3, а не 6: rendasuruna не будет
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
        t.tick(1.5, &ok_ctx(), &mut twenty); // 20 > 20 == false
        assert!(t.tick(2.0, &ok_ctx(), &mut twenty).is_empty());
        assert_eq!(t.pending(), 0);
    }

    #[test]
    fn conditions_block_reply_but_rendasuruna_ignores_moved_and_last() {
        let mut base = Tekitouhenji::new();
        for at in [0.0, 0.5, 1.0, 1.5] {
            base.on_stamp(at, "OK");
        }
        // `Moved` не мешает подписке №2; `last` тоже не проверяется
        let ctx = Ctx { now_ending: false, moved: true, stress: 0, last_is_player_stamp: false };
        base.tick(3.0, &ctx, mid);
        assert_eq!(base.tick(4.0, &ctx, mid).len(), 1);

        // подписка №1: каждый из стоп-факторов глушит ответ
        for ctx in [
            Ctx { now_ending: true, ..ok_ctx() },
            Ctx { moved: true, ..ok_ctx() },
            Ctx { stress: 80, ..ok_ctx() },
            Ctx { last_is_player_stamp: false, ..ok_ctx() },
        ] {
            let mut t = Tekitouhenji::new();
            t.on_stamp(0.0, "OK");
            t.tick(1.5, &ctx, mid);
            assert!(t.tick(2.0, &ctx, mid).is_empty(), "{ctx:?}");
        }
        // rendasuruna тоже не срабатывает при концовке/стрессе
        for ctx in [Ctx { now_ending: true, ..ok_ctx() }, Ctx { stress: 100, ..ok_ctx() }] {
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
        assert!(!sorena.contains(&Reply::Stamp("AmeStamp_zzz")), "amestamps добавляются при вызове, не в базе");
    }

    #[test]
    fn all_reply_ids_exist_in_line_master() {
        let line = crate::master::line();
        for key in ["OK", "Saikouka", "Pien", "Waritodoudemoii", "Gomen", "Bujisibou", "Love", "sorena"] {
            for r in base_pool(key).iter().filter_map(|r| match r { Reply::Line(id) => Some(*id), _ => None }) {
                assert!(line.find(r).is_some(), "{key}: {r} нет в line");
            }
        }
        for id in RENDASURUNA {
            assert!(line.find(id).is_some(), "{id} нет в line");
        }
    }

    #[test]
    fn all_stamp_types_have_sprites() {
        let json: serde_json::Value = serde_json::from_str(include_str!("../data/stamps.json")).unwrap();
        let names: Vec<&str> = AMESTAMPS.iter().copied().chain(["OK", "Saikouka", "Love", "Sorena", "Waritodoudemoii", "Bujisibou", "Gomen", "Pien"]).collect();
        for n in names {
            assert!(json.get(n).is_some(), "нет StampType {n}");
        }
    }
}
