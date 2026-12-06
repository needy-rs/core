use crate::events::Neta;
use crate::scene::{NetaChip, NetaView};
use crate::settings::current_lang;
use serde::Deserialize;

/// `AlphaType` в порядке enum (кроме служебных `first` и `none`).
pub const ALPHAS: [&str; 13] = [
    "Zatudan", "Gamejikkyou", "Otakutalk", "Imbouron", "Kaidan", "ASMR", "Hnahaisin", "Kaisetu", "Taiken", "Yamihaishin", "PR", "Angel", "Darkness",
];
/// `NetachipChooser.MAXCHIPSHOWING`: в скрипте по умолчанию 10, но в `App_NetaChoose.prefab`
/// сериализовано `MAXCHIPSHOWING: 12` (и в `ChipPage` ровно 12 плашек: 2 столбца × 6 строк).
/// UnityEngine берёт значение префаба, поэтому страница — 12 плашек.
pub const PER_PAGE: usize = 12;

/// Выбираемые в окне плашки: `Zatudan..Angel` (индексы 0..11). `Darkness` (12) в 12 слотов
/// `ChipPage` не попадает и в `App_NetaChoose` не выбирается — его запускают события
/// (`Status_Stress2_Night` → `Darkness`), а не `NetachipChooser`.
pub const CHOOSABLE: usize = 12;

#[derive(Debug, Clone, Deserialize)]
pub struct Row {
    pub alpha: String,
    pub level: i32,
    /// `NetaGenreJP` / `NetaNameJP` (запасной вариант, если в таблице нет перевода).
    pub genre: String,
    pub name: String,
    /// `CmdType` (`NetaTypeToData.netaGenre`): `NgoEx.CmdName(type, lang)` → `cmd.Label*`.
    #[serde(default)]
    pub genre_id: String,
    /// `TenCommentType` (`NetaTypeToData.netaName`): `NgoEx.TenTalk(id, lang)` → `tencomment.Body*`.
    #[serde(default)]
    pub name_id: String,
    /// `ActionType`, после которого открывается плашка (`getJouken`).
    #[serde(default)]
    pub jouken: String,
}

/// Таблица плашек (`data/neta.json`), разобранная один раз: `next_hints`/`page` зовутся каждый кадр.
fn all() -> &'static [Row] {
    static T: std::sync::OnceLock<Vec<Row>> = std::sync::OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../data/neta.json")).expect("data/neta.json"))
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

/// Жанр плашки на языке игрока (`NgoEx.CmdName(netaGenre, lang)`).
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

/// Название плашки на языке игрока (`NgoEx.TenTalk(netaName, lang)`).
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

/// `NetaManager.GetAlphaChipLevel`: максимальный полученный уровень плашки (0 — не получена).
pub fn chip_level(n: &Neta, alpha: &str) -> i32 {
    n.got_alpha.iter().filter(|(a, _)| *a == alpha).map(|(_, l)| *l).max().unwrap_or(0)
}

/// Число страниц (`ShowAlphaChip(page)`): по `MAXCHIPSHOWING` плашек на страницу.
pub fn page_count() -> usize {
    CHOOSABLE.div_ceil(PER_PAGE)
}

/// Порядок обхода плашек для навигации (`ShowAlphaChip`): `num3 = ceil(count / 2)`,
/// индекс `num3 * num5 + num4` — по строкам, затем по двум колонкам (сверху вниз).
pub fn nav_order(count: usize) -> Vec<usize> {
    let rows = count.div_ceil(2);
    let mut out = Vec::with_capacity(count);
    for row in 0..rows {
        for col in 0..2 {
            let i = rows * col + row;
            if i < count {
                out.push(i);
            }
        }
    }
    out
}

/// Плашки страницы `page` (`NetachipChooser.ShowAlphaChip`).
pub fn page(n: &Neta, page_no: usize) -> Vec<NetaChip> {
    let data = all();
    let mut chips = vec![];
    for i in page_no * PER_PAGE..((page_no + 1) * PER_PAGE).min(CHOOSABLE) {
        let a = ALPHAS[i];
        let lv = chip_level(n, a);
        let used = n.used_alpha.contains(&(a, lv));
        chips.push(match data.iter().find(|r| r.alpha == a && r.level == lv) {
            Some(r) if lv > 0 => NetaChip {
                alpha: a, level: lv, genre: genre_text(r), name: name_text(r),
                discovered: true, used, clickable: !used,
            },
            _ => NetaChip { alpha: a, level: lv, genre: String::new(), name: "???".to_string(), discovered: false, used, clickable: false },
        });
    }
    chips
}

/// Соответствие слот страницы → (alpha, level) для `StartHaishin`.
pub fn slots(n: &Neta, page_no: usize) -> Vec<(&'static str, i32)> {
    page(n, page_no).into_iter().map(|c| (c.alpha, c.level)).collect()
}

/// `NetaManager.fetchNextActionHint`: для каждого типа следующая плашка (уровень выше использованного) и действие,
/// после которого она откроется. Уровни 3, 4, 5 требуют 10 000, 100 000, 250 000 подписчиков.
///
/// Подсказки с `getJouken == ActionType.None` (`Angel`/`PR` 1 уровня) в список не попадают: получить их действием
/// нельзя, а `CommandManager.isHinted` у настоящих кнопок такой `ActionType` не встречает.
pub fn next_hints(n: &Neta, followers: i32) -> Vec<(String, &'static str, i32)> {
    let data = all();
    let mut out = vec![];
    for a in ALPHAS {
        let used_max = n.used_alpha.iter().filter(|(t, _)| *t == a).map(|(_, l)| *l).max();
        let next = used_max.map_or(1, |l| l + 1);
        let gated = (next == 3 && followers < 10_000) || (next == 4 && followers < 100_000) || (next == 5 && followers < 250_000);
        if gated || n.got_alpha.contains(&(a, next)) {
            continue;
        }
        if let Some(r) = data.iter().find(|r| r.alpha == a && r.level == next) {
            if r.jouken.is_empty() || r.jouken == "None" {
                continue;
            }
            out.push((r.jouken.clone(), a, next));
        }
    }
    out
}

/// `Shortcut.actionList` из префабов (`Window2DTestScene`): какие действия дают ярлыку значок `Hint`
/// (`Shortcut.AddHint` → `isHinted`). У `Pills` список зависит от `Yami` (`setPillsActionList`).
pub fn shortcut_actions(name: &str, yami: i32) -> &'static [&'static str] {
    const ASOBU: [&str; 3] = ["PlayIchatuku", "PlayMakeLove", "EntameGame"];
    const SLEEP: [&str; 3] = ["SleepToTwilight", "SleepToNight", "SleepToTomorrow"];
    const INTERNET: [&str; 5] = ["InternetPoketter", "Internet2ch", "InternetYoutube", "InternetDeai", "InternetPoketterEgosa"];
    const GOOUT: [&str; 18] = [
        "OdekakeNakano", "OdekakeHarajuku", "OdekakeAkihabara", "OdekakeShibuya", "OdekakeIkebukuro", "OdekakeUeno",
        "OdekakeJinbocho", "OdekakeShimokitazawa", "OdekakeKichijoji", "OdekakeGisneyland", "OdekakeHikarigaokaPark",
        "OdekakeAsakusa", "OdekakeShinjuku", "OdekakeToyosu", "OdekakeOdaiba", "OdekakeIchigaya", "OdekakeZikka",
        "OdekakeHospital",
    ];
    const PILLS_0: [&str; 2] = ["OkusuriDaypassModerate", "OkusuriDaypassOverdose"];
    const PILLS_20: [&str; 4] = ["OkusuriDaypassModerate", "OkusuriDaypassOverdose", "OkusuriPuronModerate", "OkusuriPuronOverdose"];
    const PILLS_40: [&str; 6] = [
        "OkusuriDaypassModerate", "OkusuriDaypassOverdose", "OkusuriPuronModerate", "OkusuriPuronOverdose",
        "OkusuriHipuronModerate", "OkusuriHiPuronOverdose",
    ];
    const PILLS_60: [&str; 7] = [
        "OkusuriDaypassModerate", "OkusuriDaypassOverdose", "OkusuriPuronModerate", "OkusuriPuronOverdose",
        "OkusuriHipuronModerate", "OkusuriHiPuronOverdose", "OkusuriHappa",
    ];
    const PILLS_80: [&str; 8] = [
        "OkusuriDaypassModerate", "OkusuriDaypassOverdose", "OkusuriPuronModerate", "OkusuriPuronOverdose",
        "OkusuriHipuronModerate", "OkusuriHiPuronOverdose", "OkusuriHappa", "OkusuriPsyche",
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

/// `Shortcut.AddHint`: значок `Hint` у ярлыка виден, если подсказка есть у одного из его действий.
pub fn shortcut_hinted(name: &str, hints: &[String], yami: i32) -> bool {
    let actions = shortcut_actions(name, yami);
    hints.iter().any(|h| actions.contains(&h.as_str()))
}

/// Открытая плашка для карточки получения (`NetaChipAlpha.ShowType(type, level, isDiscovered: true)`).
pub fn discovered_chip(alpha: &str, level: i32) -> Option<NetaChip> {
    let data = all();
    let r = data.iter().find(|r| r.alpha.as_str() == alpha && r.level == level)?;
    let alpha = ALPHAS.iter().find(|x| **x == alpha).copied()?;
    Some(NetaChip { alpha, level, genre: genre_text(r), name: name_text(r), discovered: true, used: false, clickable: false })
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
        // `NetaManager` стартует с полученной `Zatudan` 1 — она уже открыта, остальные скрыты
        let mut n = Neta::default();
        let chips = page(&n, 0);
        assert_eq!(chips.len(), PER_PAGE);
        assert_eq!(chips[0].alpha, "Zatudan");
        assert!(chips[0].discovered && chips[0].clickable, "стартовая плашка открыта");
        assert!(chips[1..].iter().all(|c| c.name == "???" && c.genre.is_empty() && !c.discovered && !c.clickable), "остальное не получено");
        assert!(chips[1..].iter().all(|c| c.sprite() == "netachip_alpha_unknown_0.png"), "неоткрытая — серый фон");
        n.got_alpha.insert(("Zatudan", 2));
        let chips = page(&n, 0);
        assert_eq!(chips[0].level, 2, "берётся максимальный уровень");
        let row = rows().into_iter().find(|r| r.alpha == "Zatudan" && r.level == 2).unwrap();
        assert_eq!(chips[0].genre, genre_text(&row));
        assert_eq!(chips[0].name, name_text(&row));
        assert!(chips[0].discovered && chips[0].clickable);
        assert_eq!(chips[0].sprite(), "netachip_002_0.png");
        n.used_alpha.insert(("Zatudan", 2));
        let chips = page(&n, 0);
        assert!(!chips[0].clickable, "использованная плашка некликабельна");
        assert!(chips[0].discovered && !chips[0].genre.is_empty(), "но текст остаётся");
        assert_eq!(chips[0].sprite(), "netachip_002_0.png");
        assert_eq!(page_count(), 1, "12 слотов ChipPage = одна страница (Darkness не выбирается)");
        assert!(page(&n, 1).is_empty(), "второй страницы нет");
    }

    #[test]
    fn nav_order_goes_down_columns() {
        // `ShowAlphaChip`: num3 = ceil(count / 2), индекс num3 * num5 + num4
        assert_eq!(nav_order(10), vec![0, 5, 1, 6, 2, 7, 3, 8, 4, 9]);
        assert_eq!(nav_order(3), vec![0, 2, 1]);
        assert_eq!(nav_order(1), vec![0]);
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
        // карточка показывает даже тот уровень, который ещё не получен (`ShowType(..., isDiscovered: true)`)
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
    fn hints_unlock_first_chips_by_action() {
        let n = Neta::default();
        let h = next_hints(&n, 1);
        // `Zatudan` 1 уже получена, поэтому не подсказывается
        assert!(h.iter().all(|(_, a, _)| *a != "Zatudan"), "{h:?}");
        assert!(h.iter().any(|(act, a, l)| *a == "Imbouron" && *l == 1 && act == "InternetPoketter"), "{h:?}");
        assert!(h.iter().all(|(_, _, l)| *l == 1), "уровень 3+ закрыт подписчиками: {h:?}");
        // никаких `None`: подсказки Angel/PR 1 уровня не могут открыться действием
        assert!(h.iter().all(|(act, _, _)| act != "None" && !act.is_empty()), "{h:?}");
        let mut n2 = Neta::default();
        n2.used_alpha.insert(("Zatudan", 1));
        n2.used_alpha.insert(("Zatudan", 2));
        assert!(next_hints(&n2, 1).iter().all(|(_, a, _)| *a != "Zatudan"), "3-й уровень Zatudan ждёт 10 000");
        assert!(next_hints(&n2, 10_000).iter().any(|(_, a, l)| *a == "Zatudan" && *l == 3));
    }

    #[test]
    fn used_chip_is_not_offered_again() {
        // плашка получена и уже показана в стриме: подсказка переходит на следующий уровень
        let mut n = Neta::default();
        n.used_alpha.insert(("Zatudan", 1));
        let h = next_hints(&n, 1_000);
        assert!(!h.iter().any(|(_, a, l)| *a == "Zatudan" && *l == 1), "использованная не предлагается: {h:?}");
        let z = h.iter().find(|(_, a, _)| *a == "Zatudan").expect("есть следующий уровень");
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
        // «Колесники»: список действий растёт с `Yami` (`setPillsActionList`)
        let psyche = vec!["OkusuriPsyche".to_string()];
        assert!(!shortcut_hinted("okusuri", &psyche, 79));
        assert!(shortcut_hinted("okusuri", &psyche, 80));
        assert!(shortcut_hinted("okusuri", &["OkusuriDaypassOverdose".to_string()], 0));
    }

    #[test]
    fn shortcut_badges_hidden_without_hints() {
        // `Shortcut.AddHint`: пустой `CommandManager.hints` гасит `Hint` у всех ярлыков, включая «Интернет»
        for name in ["Live", "asobu", "neru", "internet", "Odekake", "okusuri", "himitu", "LoginShortCut"] {
            assert!(!shortcut_hinted(name, &[], 0), "{name}: без подсказок значка нет");
            assert!(!shortcut_hinted(name, &[], 80), "{name}: и при Yami 80");
        }
    }

    #[test]
    fn every_shortcut_matches_only_its_own_actions() {
        // действия из `Shortcut.actionList` префабов (`WindowUITestScene`)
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
        // высокий Yami добавляет в список «Колесников» `OkusuriPsyche`/`OkusuriHappa`
        assert!(shortcut_hinted("okusuri", &["OkusuriHappa".to_string()], 60));
        assert!(shortcut_hinted("okusuri", &["OkusuriPsyche".to_string()], 80));
        assert!(!shortcut_hinted("okusuri", &["OkusuriPsyche".to_string()], 60));
    }

    #[test]
    fn all_obtained_ideas_leave_no_hints() {
        // все плашки таблицы получены и показаны в стримах: `fetchNextActionHint` пуст,
        // значит и `Shortcut.Hint` («!») не должен гореть ни у одного ярлыка
        let mut n = Neta::default();
        for r in rows() {
            n.got_alpha.insert((ALPHAS.iter().find(|a| **a == r.alpha).copied().unwrap_or("Zatudan"), r.level));
            n.used_alpha.insert((ALPHAS.iter().find(|a| **a == r.alpha).copied().unwrap_or("Zatudan"), r.level));
        }
        let h = next_hints(&n, 9_999_999);
        assert!(h.is_empty(), "лишние подсказки: {h:?}");
        let actions: Vec<String> = h.into_iter().map(|x| x.0).collect();
        for name in ["Live", "asobu", "neru", "internet", "Odekake", "okusuri"] {
            assert!(!shortcut_hinted(name, &actions, 80), "{name}: значок при пустых подсказках");
        }
    }

    #[test]
    fn internet_deai_hint_needs_asmr_and_taiken_levels() {
        // `InternetDeai` (лайк в Dinder) — единственное интернет-действие, чья подсказка
        // появляется уже на поздних уровнях: ASMR 5 и Taiken 4
        let mut n = Neta::default();
        for l in 1..=4 { n.got_alpha.insert(("ASMR", l)); n.used_alpha.insert(("ASMR", l)); }
        for l in 1..=3 { n.got_alpha.insert(("Taiken", l)); n.used_alpha.insert(("Taiken", l)); }
        let h = next_hints(&n, 500_000);
        assert!(h.iter().any(|(act, a, l)| act == "InternetDeai" && *a == "ASMR" && *l == 5), "{h:?}");
        assert!(h.iter().any(|(act, a, l)| act == "InternetDeai" && *a == "Taiken" && *l == 4), "{h:?}");
        // после получения ASMR 5 подсказка по ASMR снимается
        n.got_alpha.insert(("ASMR", 5));
        let h = next_hints(&n, 500_000);
        assert!(!h.iter().any(|(_, a, l)| *a == "ASMR" && *l == 5), "{h:?}");
        assert!(h.iter().any(|(act, a, l)| act == "InternetDeai" && *a == "Taiken" && *l == 4), "{h:?}");
    }

    #[test]
    fn every_alpha_has_level_one_data() {
        let d = rows();
        for a in ALPHAS {
            assert!(d.iter().any(|r| r.alpha == a), "{a}");
        }
    }
}
