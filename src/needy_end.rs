use crate::game::Game;
use crate::status::StatusType;
use crate::stream::{body, Lang};
use std::sync::OnceLock;

/// `_onTimeout`/`_onDragJine` из `Ending_Needy.cs` (сторож снимается сразу после `JINE006`,
/// поэтому в живом пути до `ConsumerLongMessageAsync` они не срабатывают).
pub const TIMEOUT_MS: u64 = 60_000;
pub const TIMEOUT_LINE: &str = "Ending_Kyouizon_OiJINE2";
pub const DRAG_LINE: &str = "Ending_Kyouizon_OiJINE1";
/// Варианты мёртвой ветки `ConsumerLongMessageAsync`: строк в `Line.asset` у них нет,
/// поэтому в оригинале подписи пустые. Живой путь `LongMessageAsync` — свободный ввод.
pub const LONG_MESSAGE_OPTIONS: [&str; 5] = [
    "Ending_Kyouizon_JINE006_Option1",
    "Ending_Kyouizon_JINE006_Option2",
    "Ending_Kyouizon_JINE006_Option3",
    "Ending_Kyouizon_JINE006_Option4",
    "Ending_Kyouizon_JINE006_Option5",
];

/// Подписи мест свидания на языке игрока: `data/cmd.json` (`NgoEx.CmdName`).
#[derive(serde::Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct CmdLabels {
    id: String,
    label_jp: serde_json::Value,
    label_en: serde_json::Value,
    label_cn: serde_json::Value,
    label_ko: serde_json::Value,
    label_tw: serde_json::Value,
    label_vn: serde_json::Value,
    label_fr: serde_json::Value,
    label_it: serde_json::Value,
    label_ge: serde_json::Value,
    label_sp: serde_json::Value,
    label_ru: serde_json::Value,
}

impl Default for CmdLabels {
    fn default() -> Self {
        Self {
            id: String::new(),
            label_jp: serde_json::Value::Null,
            label_en: serde_json::Value::Null,
            label_cn: serde_json::Value::Null,
            label_ko: serde_json::Value::Null,
            label_tw: serde_json::Value::Null,
            label_vn: serde_json::Value::Null,
            label_fr: serde_json::Value::Null,
            label_it: serde_json::Value::Null,
            label_ge: serde_json::Value::Null,
            label_sp: serde_json::Value::Null,
            label_ru: serde_json::Value::Null,
        }
    }
}

impl CmdLabels {
    fn label(&self, lang: Lang) -> &str {
        let v = match lang {
            Lang::Jp => &self.label_jp,
            Lang::En => &self.label_en,
            Lang::Cn => &self.label_cn,
            Lang::Ko => &self.label_ko,
            Lang::Tw => &self.label_tw,
            Lang::Vn => &self.label_vn,
            Lang::Fr => &self.label_fr,
            Lang::It => &self.label_it,
            Lang::Ge => &self.label_ge,
            Lang::Sp => &self.label_sp,
            Lang::Ru => &self.label_ru,
        };
        v.as_str().unwrap_or("")
    }
}

fn cmd_labels() -> &'static [CmdLabels] {
    static T: OnceLock<Vec<CmdLabels>> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../data/cmd.json")).expect("data/cmd.json invalid"))
}

/// `NgoEx.CmdName(id, lang)` для подписей мест (`Odekake*`).
pub fn odekake_label(id: &str, lang: Lang) -> String {
    cmd_labels().iter().find(|c| c.id == id).map(|c| c.label(lang).to_string()).unwrap_or_default()
}

/// Состояние концовки `Ending_Needy` («экзамен» на память игрока).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// До наступления ночи (`DayPart == 3`).
    WaitNight,
    NightChoice,
    Date { answer: String },
    SexCount,
    /// `answer` — индекс верного варианта (`list.IndexOf(trauma)`, `None` = -1).
    Longline { answer: Option<usize> },
    LongMessage,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prompt {
    /// Выбор: id реплик-вариантов (`JineType`) или готовые подписи (`Odekake*`).
    Options(Vec<String>),
    /// Свободный текст (`StartMessage`).
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// `AliveRoute` — открывается `AsobuNeedy`.
    Alive,
    /// `DieByNeedyEvent`; `focused` — короткая версия `GetNeedieList(true)`
    /// (`MadeLoveCounter == 0`: JINE009/JINE013, затем JINE010/011/012).
    Dead { focused: bool },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Step {
    /// id реплик чата в порядке добавления.
    pub lines: Vec<String>,
    pub prompt: Option<Prompt>,
    pub outcome: Option<Outcome>,
}

pub struct NeedyEnding {
    pub phase: Phase,
    options: Vec<String>,
    /// Язык на момент старта (`Settings.CurrentLanguage` в оригинале читается в момент вопроса).
    lang: Lang,
}

fn l(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

fn opts(prefix: &str, n: usize, pad: usize) -> Vec<String> {
    (1..=n).map(|i| format!("{prefix}{i:0pad$}")).collect()
}

impl NeedyEnding {
    /// `startEvent`: `nowEnding = Needy`, сообщения перед концовкой; ждём ночь.
    pub fn start(g: &mut Game) -> (Self, Step) {
        g.flags.now_ending = true;
        g.flags.now_ending_name = Some("Needy".into());
        g.notifications.add_maturo_lang(crate::settings::current_lang());
        let lines = (0..=4).map(|i| format!("Jine_BeforeEnding_Needy{i:03}")).collect();
        (Self { phase: Phase::WaitNight, options: vec![], lang: crate::settings::current_lang() }, Step { lines, ..Default::default() })
    }

    /// Подписка на `DayPart == 3`: ночью начинается «экзамен».
    pub fn on_day_part(&mut self, g: &Game) -> Option<Step> {
        if self.phase != Phase::WaitNight || g.status.get(StatusType::DayPart) != 3 {
            return None;
        }
        self.phase = Phase::NightChoice;
        self.options = opts("Jine_BeforeEnding_Needy004_Option", 3, 3);
        Some(Step { lines: l(&["Ending_Kyouizon_JINE001"]), prompt: Some(Prompt::Options(self.options.clone())), outcome: None })
    }

    /// Ответ игрока выбором (индекс варианта из `prompt`).
    pub fn choose(&mut self, g: &Game, idx: usize, roll: &mut dyn FnMut(u32) -> u32) -> Option<Step> {
        if idx >= self.options.len() {
            return None;
        }
        match self.phase.clone() {
            Phase::NightChoice => Some(self.date_place(g, roll)),
            Phase::Date { answer } => {
                let picked = self.options[idx].clone();
                if picked == answer {
                    Some(self.sex_count(&[]))
                } else {
                    let mut s = Step::default();
                    // `answerTitle` пуст или это «実家» — сначала JINE014, потом смерть
                    if answer.is_empty() || answer == odekake_zikka_label(self.lang) {
                        s.lines.push("Ending_Kyouizon_JINE014".into());
                    }
                    Some(self.die(s, false))
                }
            }
            Phase::SexCount => {
                let count = g.status.get(StatusType::MadeLoveCounter);
                if count == idx as i32 + 1 {
                    Some(self.longline(g))
                } else if count == 0 {
                    let s = Step { lines: l(&["Ending_Kyouizon_JINE009", "Ending_Kyouizon_JINE013"]), ..Default::default() };
                    Some(self.die(s, true))
                } else {
                    Some(self.die(Step::default(), false))
                }
            }
            Phase::Longline { answer } => {
                if Some(idx) == answer {
                    Some(self.long_message())
                } else {
                    Some(self.die(Step::default(), false))
                }
            }
            _ => None,
        }
    }

    /// Ответ свободным текстом (`LongMessageAsync`):
    /// `n.Length >= 100` (UTF-16, как `string.Length`) и упоминание Аме
    /// (`あめ`/`Ame`/`糖糖`/`아메`/`Tooltip_Ame` на языке игрока).
    pub fn text(&mut self, _g: &Game, msg: &str) -> Option<Step> {
        if self.phase != Phase::LongMessage {
            return None;
        }
        let long = msg.encode_utf16().count() >= 100;
        let ame = crate::master::system_text_cached()
            .find("Tooltip_Ame")
            .map(|r| body(r, self.lang).to_string())
            .unwrap_or_default();
        let has_ame = ["あめ", "Ame", "糖糖", "아메"].iter().any(|k| msg.contains(k))
            || (!ame.is_empty() && msg.contains(&ame));
        // `checkNotCopyAndPaste` в исходнике всегда `true` (заглушка)
        if long && has_ame {
            self.phase = Phase::Finished;
            Some(Step { lines: l(&["Ending_Kyouizon_JINE007"]), prompt: None, outcome: Some(Outcome::Alive) })
        } else {
            Some(self.die(Step::default(), false))
        }
    }

    /// Потеря фокуса окна (`OnUnFocusedGameAsync`). В оригинале сторож ставится перед
    /// `AddJineHistory(JINE006)` и **сразу снимается** (`tokenSource.Cancel()`), поэтому
    /// во время ввода свободного ответа потеря фокуса уже ничего не делает.
    pub fn focus_lost(&mut self) -> Option<Step> {
        None
    }

    fn date_place(&mut self, g: &Game, roll: &mut dyn FnMut(u32) -> u32) -> Step {
        // `eventContinue1`: JINE002 приходит до вопроса о месте.
        let Some(first) = g.first_date.clone() else {
            return self.sex_count(&["Ending_Kyouizon_JINE002"]);
        };
        // `GetOdekakeResponseList`: 3 случайных места (без первого) + настоящее, по алфавиту
        let mut others: Vec<&crate::cmd::Cmd> = g.cmds.iter().filter(|c| c.id.starts_with("Odekake") && c.id != first).collect();
        let mut labels: Vec<String> = vec![];
        for _ in 0..3 {
            let i = roll(others.len() as u32) as usize % others.len();
            labels.push(odekake_label(&others.remove(i).id, self.lang));
        }
        let answer = odekake_label(&first, self.lang);
        labels.push(answer.clone());
        labels.sort();
        self.options = labels.clone();
        self.phase = Phase::Date { answer };
        Step { lines: l(&["Ending_Kyouizon_JINE002", "Ending_Kyouizon_JINE003"]), prompt: Some(Prompt::Options(labels)), outcome: None }
    }

    /// `OnSexCountAsync`: JINE004 и 5 вариантов; `prefix` — реплики, пришедшие до него.
    fn sex_count(&mut self, prefix: &[&str]) -> Step {
        self.phase = Phase::SexCount;
        self.options = opts("Ending_Kyouizon_JINE004_Option", 5, 0);
        let mut lines = l(prefix);
        lines.push("Ending_Kyouizon_JINE004".into());
        Step { lines, prompt: Some(Prompt::Options(self.options.clone())), outcome: None }
    }

    fn longline(&mut self, g: &Game) -> Step {
        let Some(t) = g.trauma else {
            return self.long_message();
        };
        // `list.IndexOf(trauma)`: вне 1..=5 -> -1, и тогда любой вариант смертелен.
        let answer = if (1..=5).contains(&t) { Some((t - 1) as usize) } else { None };
        self.phase = Phase::Longline { answer };
        self.options = opts("Ending_Kyouizon_JINE005_Option", 5, 0);
        Step { lines: l(&["Ending_Kyouizon_JINE005"]), prompt: Some(Prompt::Options(self.options.clone())), outcome: None }
    }

    fn long_message(&mut self) -> Step {
        self.phase = Phase::LongMessage;
        self.options.clear();
        Step { lines: l(&["Ending_Kyouizon_JINE006"]), prompt: Some(Prompt::Text), outcome: None }
    }

    /// `DieByNeedyEvent`: лавина JINE008 (или короткая версия при `focused`) и финальная анимация.
    fn die(&mut self, mut s: Step, focused: bool) -> Step {
        self.phase = Phase::Finished;
        if focused {
            s.lines.extend(l(&["Ending_Kyouizon_JINE010", "Ending_Kyouizon_JINE011", "Ending_Kyouizon_JINE012"]));
        } else {
            s.lines.extend(std::iter::repeat_n("Ending_Kyouizon_JINE008".to_string(), 19));
            s.lines.extend(l(&["Ending_Kyouizon_JINE009", "Ending_Kyouizon_JINE010", "Ending_Kyouizon_JINE011", "Ending_Kyouizon_JINE012"]));
        }
        s.outcome = Some(Outcome::Dead { focused });
        s
    }
}

fn odekake_zikka_label(lang: Lang) -> String {
    odekake_label("OdekakeZikka", lang)
}

/// Текст реплики по id из таблицы `line`.
pub fn line_text(lines: &crate::master::Table, id: &str, lang: Lang) -> String {
    lines.find(id).map(|r| body(r, lang).to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    fn night(g: &mut Game) -> (NeedyEnding, Step) {
        g.status.set(StatusType::DayPart, 2);
        let (mut e, s0) = NeedyEnding::start(g);
        assert_eq!(s0.lines.len(), 5);
        assert!(g.flags.now_ending && g.flags.now_ending_name.as_deref() == Some("Needy"));
        assert!(e.on_day_part(g).is_none(), "ночь ещё не наступила");
        g.status.set(StatusType::DayPart, 3);
        let s = e.on_day_part(g).unwrap();
        (e, s)
    }

    #[test]
    fn all_lines_exist_in_table() {
        let t = master::line();
        let mut g = Game::new();
        g.first_date = Some("OdekakeShibuya".into());
        g.trauma = Some(2);
        let mut all: Vec<String> = vec![];
        let (mut e, s0) = NeedyEnding::start(&mut g);
        all.extend(s0.lines);
        g.status.set(StatusType::DayPart, 3);
        let s = e.on_day_part(&g).unwrap();
        all.extend(s.lines);
        if let Some(Prompt::Options(o)) = s.prompt { all.extend(o); }
        for step in [e.choose(&g, 0, &mut |_| 0).unwrap()] {
            all.extend(step.lines);
        }
        let d = e.choose(&g, 0, &mut |_| 0);
        let _ = d;
        all.extend(opts("Ending_Kyouizon_JINE004_Option", 5, 0));
        all.extend(opts("Ending_Kyouizon_JINE005_Option", 5, 0));
        all.extend(["Ending_Kyouizon_JINE006", "Ending_Kyouizon_JINE007", "Ending_Kyouizon_JINE008", "Ending_Kyouizon_JINE013", "Ending_Kyouizon_JINE014"].map(String::from));
        for id in all {
            if id.contains("Option") && !id.starts_with("Ending_") && !id.starts_with("Jine_") { continue; }
            if id.starts_with("Ending_") || id.starts_with("Jine_") {
                assert!(t.find(&id).is_some(), "нет реплики {id}");
            }
        }
    }

    #[test]
    fn full_alive_route() {
        let mut g = Game::new();
        g.first_date = Some("OdekakeShibuya".into());
        g.trauma = Some(3);
        g.status.set(StatusType::MadeLoveCounter, 4);
        let (mut e, s) = night(&mut g);
        let lang = e.lang;
        assert_eq!(s.lines, vec!["Ending_Kyouizon_JINE001"]);
        assert_eq!(s.prompt, Some(Prompt::Options(opts("Jine_BeforeEnding_Needy004_Option", 3, 3))));
        // любой из 3 вариантов ведёт к вопросу про первое свидание
        let s = e.choose(&g, 1, &mut |_| 0).unwrap();
        let Some(Prompt::Options(places)) = s.prompt else { panic!() };
        assert_eq!(places.len(), 4);
        assert!(places.windows(2).all(|w| w[0] <= w[1]), "отсортировано");
        let shibuya = odekake_label("OdekakeShibuya", lang);
        let idx = places.iter().position(|p| *p == shibuya).unwrap();
        let s = e.choose(&g, idx, &mut |_| 0).unwrap();
        assert_eq!(s.lines, vec!["Ending_Kyouizon_JINE004"]);
        // MadeLoveCounter = 4 -> верный вариант №4 (индекс 3)
        let s = e.choose(&g, 3, &mut |_| 0).unwrap();
        assert_eq!(s.lines, vec!["Ending_Kyouizon_JINE005"]);
        // травма 3 -> верный вариант с индексом 2
        let s = e.choose(&g, 2, &mut |_| 0).unwrap();
        assert_eq!(s.prompt, Some(Prompt::Text));
        let msg = format!("Ame {}", "x".repeat(100));
        let s = e.text(&g, &msg).unwrap();
        assert_eq!(s.outcome, Some(Outcome::Alive));
        assert_eq!(e.phase, Phase::Finished);
    }

    #[test]
    fn wrong_answers_kill() {
        let mut g = Game::new();
        g.first_date = Some("OdekakeShibuya".into());
        g.trauma = Some(3);
        g.status.set(StatusType::MadeLoveCounter, 4);
        let lang = crate::settings::current_lang();
        // неверное место
        let (mut e, _) = night(&mut g);
        let s = e.choose(&g, 0, &mut |_| 0).unwrap();
        let Some(Prompt::Options(places)) = s.prompt else { panic!() };
        let shibuya = odekake_label("OdekakeShibuya", lang);
        let wrong = places.iter().position(|p| *p != shibuya).unwrap();
        let s = e.choose(&g, wrong, &mut |_| 0).unwrap();
        assert_eq!(s.outcome, Some(Outcome::Dead { focused: false }));
        assert_eq!(s.lines.iter().filter(|x| *x == "Ending_Kyouizon_JINE008").count(), 19);
        assert!(!s.lines.contains(&"Ending_Kyouizon_JINE014".to_string()));
        // неверное число раз при 0 — особая смерть
        let mut g2 = Game::new();
        let (mut e, _) = night(&mut g2);
        let s = e.choose(&g2, 0, &mut |_| 0).unwrap(); // нет первого свидания -> сразу «сколько раз»
        assert_eq!(s.lines, vec!["Ending_Kyouizon_JINE002", "Ending_Kyouizon_JINE004"]);
        let s = e.choose(&g2, 2, &mut |_| 0).unwrap();
        assert_eq!(s.outcome, Some(Outcome::Dead { focused: true }));
        assert_eq!(&s.lines[..2], ["Ending_Kyouizon_JINE009", "Ending_Kyouizon_JINE013"]);
        assert_eq!(s.lines.len(), 5);
        // неверная травма: место и число верны, а вариант травмы — нет
        let (mut e, _) = night(&mut g);
        let s = e.choose(&g, 0, &mut |_| 0).unwrap();
        let Some(Prompt::Options(places)) = s.prompt else { panic!() };
        let ok = places.iter().position(|p| *p == shibuya).unwrap();
        e.choose(&g, ok, &mut |_| 0).unwrap();
        let s = e.choose(&g, 3, &mut |_| 0).unwrap();
        assert_eq!(s.lines, vec!["Ending_Kyouizon_JINE005"]);
        let s = e.choose(&g, 0, &mut |_| 0).unwrap(); // верный индекс = 2
        assert_eq!(s.outcome, Some(Outcome::Dead { focused: false }));
        assert_eq!(e.phase, Phase::Finished);
    }

    #[test]
    fn zikka_first_date_wrong_adds_extra_message_and_text_rules() {
        let mut g = Game::new();
        g.first_date = Some("OdekakeZikka".into());
        let (mut e, _) = night(&mut g);
        let lang = e.lang;
        let s = e.choose(&g, 0, &mut |_| 0).unwrap();
        let Some(Prompt::Options(places)) = s.prompt else { panic!() };
        let zikka = odekake_label("OdekakeZikka", lang);
        let wrong = places.iter().position(|p| *p != zikka).unwrap();
        let s = e.choose(&g, wrong, &mut |_| 0).unwrap();
        assert_eq!(s.lines[0], "Ending_Kyouizon_JINE014");
        // текстовые правила
        let mut g = Game::new();
        g.status.set(StatusType::MadeLoveCounter, 1);
        let (mut e, _) = night(&mut g);
        e.choose(&g, 0, &mut |_| 0).unwrap(); // нет first_date -> счётчик
        e.choose(&g, 0, &mut |_| 0).unwrap(); // верно (1) -> нет травмы -> длинное сообщение
        assert_eq!(e.phase, Phase::LongMessage);
        assert!(e.clone_phase_dead_on_short(&g));
        let mut e2 = NeedyEnding { phase: Phase::LongMessage, options: vec![], lang };
        assert!(e2.focus_lost().is_none(), "сторож фокуса снят сразу после JINE006");
        let mut e3 = NeedyEnding { phase: Phase::LongMessage, options: vec![], lang };
        assert!(e3.text(&g, &"x".repeat(200)).unwrap().outcome == Some(Outcome::Dead { focused: false }), "нет упоминания Аме");
        let mut e4 = NeedyEnding { phase: Phase::LongMessage, options: vec![], lang };
        assert!(e4.text(&g, "Ame short").unwrap().outcome == Some(Outcome::Dead { focused: false }), "короткое");
    }

    #[test]
    fn text_rules_use_utf16_and_localized_ame() {
        let lang = Lang::Ru;
        let mut e = NeedyEnding { phase: Phase::LongMessage, options: vec![], lang };
        // «Амэ» (Tooltip_Ame на русском) засчитывается как упоминание
        let msg = format!("Амэ {}", "я".repeat(96)); // 100 UTF-16 единиц
        assert_eq!(msg.encode_utf16().count(), 100);
        assert_eq!(e.text(&Game::new(), &msg).unwrap().outcome, Some(Outcome::Alive));
        // 99 символов — мало
        let mut e = NeedyEnding { phase: Phase::LongMessage, options: vec![], lang };
        let msg = format!("Амэ {}", "я".repeat(95));
        assert_eq!(msg.encode_utf16().count(), 99);
        assert_eq!(e.text(&Game::new(), &msg).unwrap().outcome, Some(Outcome::Dead { focused: false }));
        // эмодзи занимают 2 единицы UTF-16, как `string.Length` в C#
        let mut e = NeedyEnding { phase: Phase::LongMessage, options: vec![], lang };
        let msg = format!("Амэ {}", "🩷".repeat(48)); // 4 + 1 + 96 = 101
        assert!(msg.encode_utf16().count() >= 100 && msg.chars().count() < 100);
        assert_eq!(e.text(&Game::new(), &msg).unwrap().outcome, Some(Outcome::Alive));
    }

    #[test]
    fn longline_trauma_out_of_range_always_dies() {
        let mut g = Game::new();
        g.trauma = Some(6);
        g.status.set(StatusType::MadeLoveCounter, 1);
        let (mut e, _) = night(&mut g);
        e.choose(&g, 0, &mut |_| 0).unwrap(); // нет first_date -> счётчик
        let s = e.choose(&g, 0, &mut |_| 0).unwrap(); // верное число -> Longline
        assert_eq!(s.lines, vec!["Ending_Kyouizon_JINE005"]);
        assert!(matches!(e.phase, Phase::Longline { answer: None }));
        for i in 0..5 {
            let mut c = NeedyEnding { phase: e.phase.clone(), options: e.options.clone(), lang: e.lang };
            assert_eq!(c.choose(&g, i, &mut |_| 0).unwrap().outcome, Some(Outcome::Dead { focused: false }), "вариант {i}");
        }
    }

    #[test]
    fn timeout_and_drag_lines_exist_and_jine006_options_are_empty() {
        let t = master::line();
        assert!(t.find(TIMEOUT_LINE).is_some());
        assert!(t.find(DRAG_LINE).is_some());
        assert_eq!(TIMEOUT_MS, 60_000);
        // `Ending_Kyouizon_JINE006_Option1..5` в `Line.asset` отсутствуют — в оригинале они пустые
        // (это мёртвая ветка `ConsumerLongMessageAsync`).
        for i in 1..=5 {
            assert!(t.find(&format!("Ending_Kyouizon_JINE006_Option{i}")).is_none());
        }
        assert_eq!(LONG_MESSAGE_OPTIONS.len(), 5);
    }

    #[test]
    fn odekake_labels_switch_with_language() {
        let jp = odekake_label("OdekakeShibuya", Lang::Jp);
        let en = odekake_label("OdekakeShibuya", Lang::En);
        let ru = odekake_label("OdekakeShibuya", Lang::Ru);
        assert!(!jp.is_empty() && !en.is_empty() && !ru.is_empty());
        assert_ne!(jp, en);
        assert_ne!(en, ru);
    }

    impl NeedyEnding {
        fn clone_phase_dead_on_short(&self, g: &Game) -> bool {
            let mut c = NeedyEnding { phase: self.phase.clone(), options: self.options.clone(), lang: self.lang };
            c.text(g, "Ame").unwrap().outcome == Some(Outcome::Dead { focused: false })
        }
    }

    #[test]
    fn trauma_hook_in_runner_sets_random_trauma() {
        let mut g = Game::new();
        let mut r = crate::runner::Runner::new();
        r.enqueue("Event_LongLine");
        r.start_next(&mut g);
        let t = g.trauma.unwrap();
        assert!((1..=5).contains(&t));
    }
}
