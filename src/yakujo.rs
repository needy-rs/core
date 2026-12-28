use crate::events::Neta;
use crate::master::Table;
use crate::stream::{body, Lang};

pub const DRUGS: [&str; 5] = ["dypass", "puron", "hyporon", "happa", "psyche"];

pub const FIELDS: [&str; 5] = ["namae", "tekiryo", "kounou", "hukusayou", "memo"];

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

pub fn entry(t: &Table, kind: &str, content: &str, lang: Lang) -> Option<String> {
    t.0.iter()
        .find(|r| r.str("Type") == kind && r.str("Content") == content)
        .map(|r| body(r, lang).to_string())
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

pub fn cards(t: &Table, yami: i32, lang: Lang) -> Vec<Card> {
    visible_drugs(yami)
        .into_iter()
        .map(|d| {
            let g = |f: &str| entry(t, d, f, lang).unwrap_or_default();
            Card {
                drug: d,
                name: g("namae"),
                dose: g("tekiryo"),
                effects: g("kounou"),
                side_effects: g("hukusayou"),
                memo: g("memo"),
            }
        })
        .collect()
}

pub fn pills_available(neta: &Neta) -> bool {
    !neta.used_alpha.contains(&("Angel", 5))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn visibility_and_shortcut_actions_share_yami_thresholds() {
        let actions = [
            "OkusuriDaypassModerate",
            "OkusuriDaypassOverdose",
            "OkusuriPuronModerate",
            "OkusuriPuronOverdose",
            "OkusuriHipuronModerate",
            "OkusuriHiPuronOverdose",
            "OkusuriHappa",
            "OkusuriPsyche",
        ];
        for (range, drugs, unlocked) in [
            (0..=19, 1, 2),
            (20..=39, 2, 4),
            (40..=59, 3, 6),
            (60..=79, 4, 7),
            (80..=100, 5, 8),
        ] {
            for yami in range {
                assert_eq!(visible_drugs(yami), &DRUGS[..drugs], "Yami {yami}");
                assert_eq!(
                    crate::neta::shortcut_actions("okusuri", yami),
                    &actions[..unlocked],
                    "Yami {yami}"
                );
            }
        }
    }

    #[test]
    fn entries_come_from_table() {
        let t = master::yakujo();
        assert_eq!(entry(&t, "midasi", "namae", Lang::En).as_deref(), Some("Name"));
        assert_eq!(entry(&t, "puron", "namae", Lang::En).as_deref(), Some("Dylsem Pills"));
        assert_eq!(entry(&t, "psyche", "namae", Lang::En).as_deref(), Some("Magic Paper"));
        assert_eq!(entry(&t, "puron", "nope", Lang::En), None);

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
        assert_eq!(
            c.iter().map(|x| x.drug).collect::<Vec<_>>(),
            vec!["dypass", "puron", "hyporon"]
        );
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
        n.got_alpha.insert(("Angel", 5));
        n.used_alpha.insert(("Angel", 6));
        n.used_alpha.insert(("Hnahaisin", 5));
        assert!(pills_available(&n));
        n.used_alpha.insert(("Angel", 5));
        assert!(!pills_available(&n));
    }
}
