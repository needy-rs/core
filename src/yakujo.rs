use crate::events::Neta;
use crate::master::Table;
use crate::stream::{body, Lang};

/// Препараты справочника (`KusuriType`, кроме заголовков `midasi`).
pub const DRUGS: [&str; 5] = ["dypass", "puron", "hyporon", "happa", "psyche"];

/// Поля карточки препарата (колонка `Content` таблицы `yakujo`).
pub const FIELDS: [&str; 5] = ["namae", "tekiryo", "kounou", "hukusayou", "memo"];

/// `YakujoView.setYamiRank`: какие препараты открыты при данном «ями» (`dypass` показан всегда).
pub fn visible_drugs(yami: i32) -> Vec<&'static str> {
    let mut v = vec!["dypass"];
    if yami >= 20 {
        v.push("puron");
    }
    if yami >= 40 {
        v.push("hyporon");
    }
    if yami >= 60 {
        v.push("happa");
    }
    if yami >= 80 {
        v.push("psyche");
    }
    v
}

/// `NgoEx.yakujo(type, content, lang)`.
pub fn entry(t: &Table, kind: &str, content: &str, lang: Lang) -> Option<String> {
    t.0.iter().find(|r| r.str("Type") == kind && r.str("Content") == content).map(|r| body(r, lang).to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub drug: &'static str,
    pub name: String,
    pub dose: String,
    pub effects: String,
    pub side_effects: String,
    pub memo: String,
}

/// Карточки открытых препаратов.
pub fn cards(t: &Table, yami: i32, lang: Lang) -> Vec<Card> {
    visible_drugs(yami)
        .into_iter()
        .map(|d| {
            let g = |f: &str| entry(t, d, f, lang).unwrap_or_default();
            Card { drug: d, name: g("namae"), dose: g("tekiryo"), effects: g("kounou"), side_effects: g("hukusayou"), memo: g("memo") }
        })
        .collect()
}

/// `Shortcut`: ярлык `Pills` блокируется, если использован `Angel` уровня 5 (подсказка `Tooltip_Angel`).
pub fn pills_available(neta: &Neta) -> bool {
    !neta.used_alpha.contains(&("Angel", 5))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn visibility_thresholds() {
        assert_eq!(visible_drugs(0), vec!["dypass"]);
        assert_eq!(visible_drugs(19), vec!["dypass"]);
        assert_eq!(visible_drugs(20), vec!["dypass", "puron"]);
        assert_eq!(visible_drugs(40), vec!["dypass", "puron", "hyporon"]);
        assert_eq!(visible_drugs(60).len(), 4);
        assert_eq!(visible_drugs(80), DRUGS.to_vec());
    }

    #[test]
    fn entries_come_from_table() {
        let t = master::yakujo();
        assert_eq!(entry(&t, "midasi", "namae", Lang::En).as_deref(), Some("Name"));
        assert_eq!(entry(&t, "puron", "namae", Lang::En).as_deref(), Some("Dylsem Pills"));
        assert_eq!(entry(&t, "psyche", "namae", Lang::En).as_deref(), Some("Magic Paper"));
        assert_eq!(entry(&t, "puron", "nope", Lang::En), None);
        // каждый препарат имеет все 5 полей на английском и японском
        for d in DRUGS {
            for f in FIELDS {
                for l in [Lang::En, Lang::Jp] {
                    assert!(entry(&t, d, f, l).is_some_and(|s| !s.is_empty()), "{d}.{f}");
                }
            }
        }
    }

    #[test]
    fn cards_follow_yami_rank() {
        let t = master::yakujo();
        let c = cards(&t, 45, Lang::En);
        assert_eq!(c.iter().map(|x| x.drug).collect::<Vec<_>>(), vec!["dypass", "puron", "hyporon"]);
        assert_eq!(c[0].name, "Depaz Pills (1mg)");
        assert_eq!(c[2].name, "Embian");
        assert_eq!(c[2].effects, "Helps you conk out");
        assert!(c.iter().all(|x| !x.memo.is_empty()));
    }

    #[test]
    fn pills_blocked_after_angel5() {
        let mut n = Neta::default();
        assert!(pills_available(&n));
        n.used_alpha.insert(("Angel", 4));
        assert!(pills_available(&n));
        n.used_alpha.insert(("Angel", 5));
        assert!(!pills_available(&n));
    }
}
