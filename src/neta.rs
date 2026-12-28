use crate::events::Neta;
use crate::scene::{NetaChip, NetaView};
use crate::settings::current_lang;
use serde::Deserialize;

pub const ALPHAS: [&str; 13] = [
    "Zatudan",
    "Gamejikkyou",
    "Otakutalk",
    "Imbouron",
    "Kaidan",
    "ASMR",
    "Hnahaisin",
    "Kaisetu",
    "Taiken",
    "Yamihaishin",
    "PR",
    "Angel",
    "Darkness",
];

pub const PER_PAGE: usize = 12;

pub const CHOOSABLE: usize = 12;

#[derive(Debug, Clone, Deserialize)]
pub struct Row {
    pub alpha: String,
    pub level: i32,

    pub genre: String,
    pub name: String,

    #[serde(default)]
    pub genre_id: String,

    #[serde(default)]
    pub name_id: String,

    #[serde(default)]
    pub jouken: String,
}

fn all() -> &'static [Row] {
    static T: std::sync::OnceLock<Vec<Row>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/neta.json"))).expect("data/neta.json")
    })
}

pub fn rows() -> Vec<Row> {
    all().to_vec()
}

fn cmd_table() -> &'static crate::master::Table {
    static T: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    T.get_or_init(crate::master::cmd)
}

fn ten_table() -> &'static crate::master::Table {
    static T: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    T.get_or_init(crate::master::ten_comment)
}

pub fn genre_text(r: &Row) -> String {
    let lang = current_lang();
    if !r.genre_id.is_empty() {
        if let Some(row) = cmd_table().find(&r.genre_id) {
            let t = crate::stream::body_with(row, "Label", lang);
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    r.genre.clone()
}

pub fn name_text(r: &Row) -> String {
    let lang = current_lang();
    if !r.name_id.is_empty() {
        if let Some(row) = ten_table().find(&r.name_id) {
            let t = crate::stream::body(row, lang);
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    r.name.clone()
}

pub fn chip_level(n: &Neta, alpha: &str) -> i32 {
    n.got_alpha
        .iter()
        .filter(|(a, _)| *a == alpha)
        .map(|(_, l)| *l)
        .max()
        .unwrap_or(0)
}

pub fn page_count() -> usize {
    CHOOSABLE.div_ceil(PER_PAGE)
}

pub fn nav_order(count: usize) -> Vec<usize> {
    let rows = count / 2;
    (0..rows).flat_map(|row| [row, rows + row]).collect()
}

pub fn page(n: &Neta, page_no: usize) -> Vec<NetaChip> {
    let data = all();
    let mut chips = vec![];
    for i in page_no * PER_PAGE..((page_no + 1) * PER_PAGE).min(CHOOSABLE) {
        let a = ALPHAS[i];
        let lv = chip_level(n, a);
        let used = n.used_alpha.contains(&(a, lv));
        chips.push(match data.iter().find(|r| r.alpha == a && r.level == lv) {
            Some(r) if lv > 0 => NetaChip {
                alpha: a,
                level: lv,
                genre: genre_text(r),
                name: name_text(r),
                discovered: true,
                used,
                clickable: !used,
            },
            _ => NetaChip {
                alpha: a,
                level: lv,
                genre: String::new(),
                name: "???".to_string(),
                discovered: false,
                used,
                clickable: false,
            },
        });
    }
    chips
}

pub fn slots(n: &Neta, page_no: usize) -> Vec<(&'static str, i32)> {
    page(n, page_no)
        .into_iter()
        .filter(|c| c.clickable)
        .map(|c| (c.alpha, c.level))
        .collect()
}

pub fn next_hints(n: &Neta, followers: i32) -> Vec<(String, &'static str, i32)> {
    let data = all();
    let mut out = vec![];
    for a in ALPHAS {
        let used_max = n.used_alpha.iter().filter(|(t, _)| *t == a).map(|(_, l)| *l).max();
        let next = used_max.map_or(1, |l| l + 1);
        let gated = (next == 3 && followers < 10_000)
            || (next == 4 && followers < 100_000)
            || (next == 5 && followers < 250_000);
        if gated || n.got_alpha.contains(&(a, next)) {
            continue;
        }
        if let Some(r) = data.iter().find(|r| r.alpha == a && r.level == next) {
            if r.jouken.is_empty() {
                continue;
            }
            out.push((r.jouken.clone(), a, next));
        }
    }
    out
}

pub fn shortcut_actions(name: &str, yami: i32) -> &'static [&'static str] {
    const ASOBU: [&str; 3] = ["PlayIchatuku", "PlayMakeLove", "EntameGame"];
    const SLEEP: [&str; 3] = ["SleepToTwilight", "SleepToNight", "SleepToTomorrow"];
    const INTERNET: [&str; 5] = [
        "InternetPoketter",
        "Internet2ch",
        "InternetYoutube",
        "InternetDeai",
        "InternetPoketterEgosa",
    ];
    const GOOUT: [&str; 18] = [
        "OdekakeNakano",
        "OdekakeHarajuku",
        "OdekakeAkihabara",
        "OdekakeShibuya",
        "OdekakeIkebukuro",
        "OdekakeUeno",
        "OdekakeJinbocho",
        "OdekakeShimokitazawa",
        "OdekakeKichijoji",
        "OdekakeGisneyland",
        "OdekakeHikarigaokaPark",
        "OdekakeAsakusa",
        "OdekakeShinjuku",
        "OdekakeToyosu",
        "OdekakeOdaiba",
        "OdekakeIchigaya",
        "OdekakeZikka",
        "OdekakeHospital",
    ];
    const PILLS_0: [&str; 2] = ["OkusuriDaypassModerate", "OkusuriDaypassOverdose"];
    const PILLS_20: [&str; 4] = [
        "OkusuriDaypassModerate",
        "OkusuriDaypassOverdose",
        "OkusuriPuronModerate",
        "OkusuriPuronOverdose",
    ];
    const PILLS_40: [&str; 6] = [
        "OkusuriDaypassModerate",
        "OkusuriDaypassOverdose",
        "OkusuriPuronModerate",
        "OkusuriPuronOverdose",
        "OkusuriHipuronModerate",
        "OkusuriHiPuronOverdose",
    ];
    const PILLS_60: [&str; 7] = [
        "OkusuriDaypassModerate",
        "OkusuriDaypassOverdose",
        "OkusuriPuronModerate",
        "OkusuriPuronOverdose",
        "OkusuriHipuronModerate",
        "OkusuriHiPuronOverdose",
        "OkusuriHappa",
    ];
    const PILLS_80: [&str; 8] = [
        "OkusuriDaypassModerate",
        "OkusuriDaypassOverdose",
        "OkusuriPuronModerate",
        "OkusuriPuronOverdose",
        "OkusuriHipuronModerate",
        "OkusuriHiPuronOverdose",
        "OkusuriHappa",
        "OkusuriPsyche",
    ];
    match name {
        "Live" => &["Haishin"],
        "asobu" => &ASOBU,
        "neru" => &SLEEP,
        "internet" => &INTERNET,
        "Odekake" => &GOOUT,
        "okusuri" => {
            if yami >= 80 {
                &PILLS_80
            } else if yami >= 60 {
                &PILLS_60
            } else if yami >= 40 {
                &PILLS_40
            } else if yami >= 20 {
                &PILLS_20
            } else {
                &PILLS_0
            }
        }
        _ => &[],
    }
}

pub fn shortcut_hinted(name: &str, hints: &[String], yami: i32) -> bool {
    let actions = shortcut_actions(name, yami);
    hints.iter().any(|h| actions.contains(&h.as_str()))
}

pub fn discovered_chip(alpha: &str, level: i32) -> Option<NetaChip> {
    let data = all();
    let r = data.iter().find(|r| r.alpha.as_str() == alpha && r.level == level)?;
    let alpha = ALPHAS.iter().find(|x| **x == alpha).copied()?;
    Some(NetaChip {
        alpha,
        level,
        genre: genre_text(r),
        name: name_text(r),
        discovered: true,
        used: false,
        clickable: false,
    })
}

pub fn view(n: &Neta, page_no: usize, chosen: Option<(&str, i32)>) -> NetaView {
    NetaView {
        chips: page(n, page_no),
        chosen: chosen.and_then(|(a, l)| discovered_chip(a, l)),
        page: page_no.min(page_count().saturating_sub(1)),
        pages: page_count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chips_follow_got_and_used() {
        let mut n = Neta::default();
        let chips = page(&n, 0);
        assert_eq!(chips.len(), PER_PAGE);
        assert_eq!(chips[0].alpha, "Zatudan");
        assert!(chips[0].discovered && chips[0].clickable, "стартовая плашка открыта");
        assert!(
            chips[1..]
                .iter()
                .all(|c| c.name == "???" && c.genre.is_empty() && !c.discovered && !c.clickable),
            "остальное не получено"
        );
        assert!(
            chips[1..].iter().all(|c| c.sprite() == "netachip_alpha_unknown_0.png"),
            "неоткрытая — серый фон"
        );
        n.got_alpha.insert(("Zatudan", 2));
        let chips = page(&n, 0);
        assert_eq!(chips[0].level, 2, "берётся максимальный уровень");
        let row = rows()
            .into_iter()
            .find(|r| r.alpha == "Zatudan" && r.level == 2)
            .unwrap();
        assert_eq!(chips[0].genre, genre_text(&row));
        assert_eq!(chips[0].name, name_text(&row));
        assert!(chips[0].discovered && chips[0].clickable);
        assert_eq!(chips[0].sprite(), "netachip_002_0.png");
        n.used_alpha.insert(("Zatudan", 2));
        let chips = page(&n, 0);
        assert!(!chips[0].clickable, "использованная плашка некликабельна");
        assert!(chips[0].discovered && !chips[0].genre.is_empty(), "но текст остаётся");
        assert_eq!(chips[0].sprite(), "netachip_002_0.png");
        assert_eq!(
            page_count(),
            1,
            "12 слотов ChipPage = одна страница (Darkness не выбирается)"
        );
        assert!(page(&n, 1).is_empty(), "второй страницы нет");
    }

    #[test]
    fn nav_order_goes_down_columns() {
        assert_eq!(nav_order(PER_PAGE), vec![0, 6, 1, 7, 2, 8, 3, 9, 4, 10, 5, 11]);
        assert_eq!(nav_order(10), vec![0, 5, 1, 6, 2, 7, 3, 8, 4, 9]);
        assert_eq!(nav_order(3), vec![0, 1]);
        assert!(nav_order(1).is_empty());
    }

    #[test]
    fn chooser_accepts_only_unused_top_levels_on_the_visible_page() {
        let mut n = Neta::default();
        assert_eq!(slots(&n, 0), [("Zatudan", 1)]);
        n.got_alpha.extend([("Angel", 0), ("Darkness", 1), ("Zatudan", 2)]);
        n.used_alpha.insert(("Zatudan", 2));
        assert!(slots(&n, 0).is_empty());
        assert!(slots(&n, 1).is_empty());
        n.got_alpha.extend([("Angel", 1), ("Zatudan", 3)]);
        assert_eq!(slots(&n, 0), [("Zatudan", 3), ("Angel", 1)]);
    }

    #[test]
    fn darkness_advances_hints_outside_the_chooser() {
        let mut n = Neta::default();
        let hint = |n: &Neta| next_hints(n, 0).into_iter().find(|(_, a, _)| *a == "Darkness");
        for level in 1..=2 {
            assert_eq!(hint(&n), Some(("Darkness".into(), "Darkness", level)));
            n.got_alpha.insert(("Darkness", level));
            assert_eq!(hint(&n), None);
            assert!(page(&n, 0).iter().all(|c| c.alpha != "Darkness"));
            n.used_alpha.insert(("Darkness", level));
        }
        assert_eq!(hint(&n), None);
    }

    #[test]
    fn discovered_chip_matches_table_row() {
        let c = discovered_chip("Imbouron", 1).expect("плашка есть в data/neta.json");
        assert_eq!((c.alpha, c.level), ("Imbouron", 1));
        assert!(c.discovered && !c.used && !c.clickable);
        assert!(!c.genre.is_empty() && !c.name.is_empty());
        assert_eq!(c.sprite(), "netachip_001_0.png");
        assert!(discovered_chip("Imbouron", 99).is_none());
        assert!(discovered_chip("Nope", 1).is_none());

        assert!(discovered_chip("Angel", 6).is_some());
    }

    #[test]
    fn angel_chip_uses_level_five_sprite() {
        let mut n = Neta::default();
        n.got_alpha.insert(("Angel", 1));
        let page = page(&n, 0);
        let angel = page.iter().find(|c| c.alpha == "Angel").unwrap();
        assert!(angel.discovered);
        assert_eq!(angel.sprite(), "netachip_005_0.png");
        assert_eq!(angel.level, 1, "уровень из GetAlphaChipLevel");
    }

    #[test]
    fn imbouron_six_keeps_the_unnamed_psyche_hint() {
        let mut n = Neta::default();
        let hint = |n: &Neta, followers| next_hints(n, followers).into_iter().find(|(_, a, _)| *a == "Imbouron");
        for (used, threshold) in [(3, 100_000), (4, 250_000)] {
            n.used_alpha.insert(("Imbouron", used));
            assert_eq!(hint(&n, threshold - 1), None);
            assert_eq!(
                hint(&n, threshold),
                Some(("OkusuriPsyche".into(), "Imbouron", used + 1))
            );
        }
        n.used_alpha.insert(("Imbouron", 5));
        assert_eq!(hint(&n, 386_632), Some(("OkusuriPsyche".into(), "Imbouron", 6)));
        n.got_alpha.insert(("Imbouron", 6));
        assert_eq!(hint(&n, 386_632), None);
    }

    #[test]
    fn hints_unlock_first_chips_by_action() {
        let n = Neta::default();
        let h = next_hints(&n, 1);

        assert!(h.iter().all(|(_, a, _)| *a != "Zatudan"), "{h:?}");
        assert!(
            h.iter()
                .any(|(act, a, l)| *a == "Imbouron" && *l == 1 && act == "InternetPoketter"),
            "{h:?}"
        );
        assert!(
            h.iter().all(|(_, _, l)| *l == 1),
            "уровень 3+ закрыт подписчиками: {h:?}"
        );

        let passive: Vec<_> = h
            .iter()
            .filter(|(act, _, _)| act == "None")
            .map(|(_, a, l)| (*a, *l))
            .collect();
        assert_eq!(passive, [("PR", 1), ("Angel", 1)]);
        for name in ["Live", "asobu", "neru", "internet", "Odekake", "okusuri"] {
            assert!(!shortcut_hinted(name, &["None".into()], 80));
        }
        let mut n2 = Neta::default();
        n2.used_alpha.insert(("Zatudan", 1));
        n2.used_alpha.insert(("Zatudan", 2));
        assert!(
            next_hints(&n2, 1).iter().all(|(_, a, _)| *a != "Zatudan"),
            "3-й уровень Zatudan ждёт 10 000"
        );
        assert!(next_hints(&n2, 10_000)
            .iter()
            .any(|(_, a, l)| *a == "Zatudan" && *l == 3));
    }

    #[test]
    fn used_chip_is_not_offered_again() {
        let mut n = Neta::default();
        n.used_alpha.insert(("Zatudan", 1));
        let h = next_hints(&n, 1_000);
        assert!(
            !h.iter().any(|(_, a, l)| *a == "Zatudan" && *l == 1),
            "использованная не предлагается: {h:?}"
        );
        let z = h
            .iter()
            .find(|(_, a, _)| *a == "Zatudan")
            .expect("есть следующий уровень");
        assert_eq!((z.1, z.2, z.0.as_str()), ("Zatudan", 2, "Internet2ch"));
    }

    #[test]
    fn shortcut_badges_follow_hinted_actions() {
        let hints = vec!["InternetPoketter".to_string()];
        assert!(shortcut_hinted("internet", &hints, 0), "Интернет получает значок");
        assert!(!shortcut_hinted("Live", &hints, 0), "у Live подсказки нет — значка нет");
        assert!(!shortcut_hinted("neru", &hints, 0));
        assert!(!shortcut_hinted("asobu", &hints, 0));
        assert!(!shortcut_hinted("Odekake", &hints, 0));
        assert!(!shortcut_hinted("okusuri", &hints, 0));
        assert!(!shortcut_hinted("himitu", &hints, 0), "у «ひみつのこと.txt» значка нет");

        let psyche = vec!["OkusuriPsyche".to_string()];
        assert!(!shortcut_hinted("okusuri", &psyche, 79));
        assert!(shortcut_hinted("okusuri", &psyche, 80));
        assert!(shortcut_hinted("okusuri", &["OkusuriDaypassOverdose".to_string()], 0));
    }

    #[test]
    fn shortcut_badges_hidden_without_hints() {
        for name in [
            "Live",
            "asobu",
            "neru",
            "internet",
            "Odekake",
            "okusuri",
            "himitu",
            "LoginShortCut",
        ] {
            assert!(!shortcut_hinted(name, &[], 0), "{name}: без подсказок значка нет");
            assert!(!shortcut_hinted(name, &[], 80), "{name}: и при Yami 80");
        }
    }

    #[test]
    fn every_shortcut_matches_only_its_own_actions() {
        let cases = [
            ("Live", "Haishin", "InternetPoketter"),
            ("asobu", "EntameGame", "InternetYoutube"),
            ("neru", "SleepToTomorrow", "PlayIchatuku"),
            ("internet", "InternetPoketter", "Haishin"),
            ("internet", "InternetDeai", "EntameGame"),
            ("Odekake", "OdekakeHarajuku", "Internet2ch"),
            ("okusuri", "OkusuriDaypassModerate", "OdekakeNakano"),
        ];
        for (name, own, other) in cases {
            assert!(shortcut_hinted(name, &[own.to_string()], 0), "{name} ← {own}");
            assert!(!shortcut_hinted(name, &[other.to_string()], 0), "{name} ↛ {other}");
        }

        assert!(shortcut_hinted("okusuri", &["OkusuriHappa".to_string()], 60));
        assert!(shortcut_hinted("okusuri", &["OkusuriPsyche".to_string()], 80));
        assert!(!shortcut_hinted("okusuri", &["OkusuriPsyche".to_string()], 60));
    }

    #[test]
    fn all_obtained_ideas_leave_no_hints() {
        let mut n = Neta::default();
        for r in rows() {
            n.got_alpha.insert((
                ALPHAS.iter().find(|a| **a == r.alpha).copied().unwrap_or("Zatudan"),
                r.level,
            ));
            n.used_alpha.insert((
                ALPHAS.iter().find(|a| **a == r.alpha).copied().unwrap_or("Zatudan"),
                r.level,
            ));
        }
        let h = next_hints(&n, 9_999_999);
        assert!(h.is_empty(), "лишние подсказки: {h:?}");
        let actions: Vec<String> = h.into_iter().map(|x| x.0).collect();
        for name in ["Live", "asobu", "neru", "internet", "Odekake", "okusuri"] {
            assert!(
                !shortcut_hinted(name, &actions, 80),
                "{name}: значок при пустых подсказках"
            );
        }
    }

    #[test]
    fn internet_deai_hint_needs_asmr_and_taiken_levels() {
        let mut n = Neta::default();
        for l in 1..=4 {
            n.got_alpha.insert(("ASMR", l));
            n.used_alpha.insert(("ASMR", l));
        }
        for l in 1..=3 {
            n.got_alpha.insert(("Taiken", l));
            n.used_alpha.insert(("Taiken", l));
        }
        let h = next_hints(&n, 500_000);
        assert!(
            h.iter()
                .any(|(act, a, l)| act == "InternetDeai" && *a == "ASMR" && *l == 5),
            "{h:?}"
        );
        assert!(
            h.iter()
                .any(|(act, a, l)| act == "InternetDeai" && *a == "Taiken" && *l == 4),
            "{h:?}"
        );

        n.got_alpha.insert(("ASMR", 5));
        let h = next_hints(&n, 500_000);
        assert!(!h.iter().any(|(_, a, l)| *a == "ASMR" && *l == 5), "{h:?}");
        assert!(
            h.iter()
                .any(|(act, a, l)| act == "InternetDeai" && *a == "Taiken" && *l == 4),
            "{h:?}"
        );
    }

    #[test]
    fn every_alpha_has_level_one_data() {
        let d = rows();
        for a in ALPHAS {
            assert!(d.iter().any(|r| r.alpha == a), "{a}");
        }
    }
}
