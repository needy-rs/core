use crate::game::Ending;
use crate::master::Table;
use crate::stream::{body_with, Lang};
use std::collections::HashMap;

const ENDING_BGM_JSON: &str = include_str!("../data/ending_bgm.json");

/// id класса оригинала (`Ending_*`) для финальной концовки `chooseMaturo`.
pub fn class_id(e: Ending) -> &'static str {
    match e {
        Ending::Kyouso => "Ending_Kyouso",
        Ending::Grand => "Ending_Grand",
        Ending::Happy => "Ending_Happy",
        Ending::Normal => "Ending_Normal",
        Ending::Yarisute => "Ending_Yarisute",
        Ending::Needy => "Ending_Needy",
        Ending::Sucide => "Ending_Sucide",
        Ending::Work => "Ending_Work",
        Ending::Bad => "Ending_Bad",
    }
}

/// BGM каждого `Ending_*`-класса в порядке их запуска (`tools/extract_ending_bgm.py`).
pub fn bgm_table() -> HashMap<String, Vec<String>> {
    serde_json::from_str(ENDING_BGM_JSON).expect("data/ending_bgm.json invalid")
}

/// Название концовки из таблицы `ending` (`EndingNameXx`).
pub fn title(t: &Table, id: &str, lang: Lang) -> Option<String> {
    t.find(id).map(|r| body_with(r, "EndingName", lang).to_string())
}

/// Причина смерти (`EndingDialog._notionText` ← `NgoEx.ReasonTextFromEDType`).
pub fn reason(t: &Table, id: &str, lang: Lang) -> Option<String> {
    t.find(id).map(|r| body_with(r, "Reason", lang).to_string())
}

/// Музыка, с которой начинается экран концовки: первый звук, не считая `BANK_`.
pub fn first_bgm<'a>(table: &'a HashMap<String, Vec<String>>, id: &str) -> Option<&'a str> {
    table.get(id)?.iter().find(|s| s.starts_with("BGM_")).map(String::as_str)
}

/// `WindowManager.LoveOut` (`Ending_Sukisuki`): сколько раз ставится `LoveMovable`.
pub const LOVE_COUNT: usize = 200;

/// Пауза перед `i`-й плашкой (`UniTask.Delay(41 - i / 10)`), мс.
pub fn love_delay_ms(i: usize) -> u32 {
    41u32.saturating_sub(i as u32 / 10)
}

/// `LoveMovable.setRandomPosition`: `x ∈ [0, parentW − w]`, `y ∈ [h, parentH]` (`Random.Range(float)`).
/// `rx`/`ry` — равномерные доли 0..1 от генератора.
pub fn love_position(parent: (f32, f32), size: (f32, f32), rx: f32, ry: f32) -> (f32, f32) {
    let x = rx.clamp(0.0, 1.0) * (parent.0 - size.0).max(0.0);
    let y = size.1 + ry.clamp(0.0, 1.0) * (parent.1 - size.1).max(0.0);
    (x, y)
}

/// `WindowManager.DieOut`: 40 меток `DieMovable` с шагом `UniTask.Delay(20)`.
pub const DIE_COUNT: usize = 40;
/// Пауза между `DieMovable` (`DieOut`).
pub const DIE_DELAY_MS: u32 = 20;

/// `DieMovable.setRandomPosition` — та же формула, что у `LoveMovable` (`x ∈ [0, W−w]`, `y ∈ [h, H]`).
pub fn die_position(parent: (f32, f32), size: (f32, f32), rx: f32, ry: f32) -> (f32, f32) {
    love_position(parent, size, rx, ry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio, master};

    #[test]
    fn titles_from_table() {
        let t = master::ending();
        assert_eq!(title(&t, "Ending_Needy", Lang::En).unwrap(), "Needy Girl Overdose");
        assert_eq!(title(&t, "Ending_Bad", Lang::En).unwrap(), "Catastrophe");
        assert_eq!(title(&t, "Ending_Kyouso", Lang::En).unwrap(), "Welcome To My Religion");
        assert!(title(&t, "Ending_Nope", Lang::En).is_none());
    }

    #[test]
    fn every_final_ending_has_a_title_and_known_bgm() {
        let t = master::ending();
        let bgm = bgm_table();
        let sounds = audio::catalog();
        for e in [Ending::Kyouso, Ending::Grand, Ending::Happy, Ending::Normal, Ending::Yarisute, Ending::Needy, Ending::Sucide, Ending::Work, Ending::Bad] {
            let id = class_id(e);
            assert!(title(&t, id, Lang::En).is_some(), "{id}");
        }
        for (cls, ids) in &bgm {
            for s in ids {
                assert!(audio::find(&sounds, s).is_some(), "{cls}: {s}");
            }
        }
    }

    #[test]
    fn love_movable_positions_stay_inside_parent() {
        let parent = (1920.0, 1080.0);
        let size = (200.0, 40.0);
        // крайние доли генератора
        assert_eq!(love_position(parent, size, 0.0, 0.0), (0.0, 40.0));
        assert_eq!(love_position(parent, size, 1.0, 1.0), (1720.0, 1080.0));
        for (rx, ry) in [(0.13, 0.77), (0.5, 0.5), (0.999, 0.001)] {
            let (x, y) = love_position(parent, size, rx, ry);
            assert!((0.0..=parent.0 - size.0).contains(&x), "x={x}");
            assert!((size.1..=parent.1).contains(&y), "y={y}");
        }
        // родитель ниже плашки — x прижимается к нулю, y остаётся нижней границей (`h`)
        let (x, y) = love_position((100.0, 30.0), size, 0.5, 0.5);
        assert_eq!(x, 0.0);
        assert_eq!(y, size.1);
    }

    #[test]
    fn die_out_spawns_forty_labels_inside_parent() {
        // `WindowManager.DieOut`: цикл на 40 итераций, `Delay(20)` между ними
        assert_eq!(DIE_COUNT, 40);
        assert_eq!(DIE_DELAY_MS, 20);
        let parent = (1436.0, 1080.0);
        let size = (200.0, 60.0);
        for (rx, ry) in [(0.0, 0.0), (1.0, 1.0), (0.37, 0.9)] {
            let (x, y) = die_position(parent, size, rx, ry);
            assert!((0.0..=parent.0 - size.0).contains(&x), "x={x}");
            assert!((size.1..=parent.1).contains(&y), "y={y}");
        }
    }

    #[test]
    fn love_out_delays_match_original_loop() {
        assert_eq!(LOVE_COUNT, 200);
        assert_eq!(love_delay_ms(0), 41);
        assert_eq!(love_delay_ms(9), 41);
        assert_eq!(love_delay_ms(10), 40);
        assert_eq!(love_delay_ms(199), 22); // 41 - 199/10 = 41 - 19
    }
}
