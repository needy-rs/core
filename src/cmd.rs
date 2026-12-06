use serde::{Deserialize, Deserializer};

/// Некоторые локализации в `Cmd.asset` записаны числом (например `LabelGe: 18`) — принимаем как строку.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v {
        serde_json::Value::String(s) => s,
        serde_json::Value::Number(n) => n.to_string(),
        _ => String::new(),
    })
}

/// Порт `CmdMaster.Param` (только числовые поля и id, тексты — позже).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Cmd {
    pub parent_act: String,
    pub id: String,
    pub label_jp: String,
    pub label_en: String,
    pub label_cn: String,
    #[serde(deserialize_with = "text")] pub label_ko: String,
    #[serde(deserialize_with = "text")] pub label_tw: String,
    #[serde(deserialize_with = "text")] pub label_vn: String,
    #[serde(deserialize_with = "text")] pub label_fr: String,
    #[serde(deserialize_with = "text")] pub label_it: String,
    #[serde(deserialize_with = "text")] pub label_ge: String,
    #[serde(deserialize_with = "text")] pub label_sp: String,
    #[serde(deserialize_with = "text")] pub label_ru: String,
    pub desc_jp: String,
    pub desc_en: String,
    #[serde(deserialize_with = "text")] pub desc_cn: String,
    #[serde(deserialize_with = "text")] pub desc_ko: String,
    #[serde(deserialize_with = "text")] pub desc_tw: String,
    #[serde(deserialize_with = "text")] pub desc_vn: String,
    #[serde(deserialize_with = "text")] pub desc_fr: String,
    #[serde(deserialize_with = "text")] pub desc_it: String,
    #[serde(deserialize_with = "text")] pub desc_ge: String,
    #[serde(deserialize_with = "text")] pub desc_sp: String,
    #[serde(deserialize_with = "text")] pub desc_ru: String,
    #[serde(rename = "TweetID")]
    pub tweet_id: String,
    pub passing_time: i32,
    pub follower_delta: i32,
    pub attention_delta: i32,
    pub stress_delta: i32,
    pub yami_delta: i32,
    pub favor_delta: i32,
    pub okusuri_count: i32,
    pub oiroke_count: i32,
    #[serde(rename = "SNS")]
    pub sns: i32,
    pub game_count: i32,
    pub cine_phill_count: i32,
    pub shabekuri_count: i32,
    pub datespot_count: i32,
    pub harumagedo: i32,
}

const CMD_JSON: &str = include_str!("../data/cmd.json");

/// Вся таблица команд из `Resources/master/Cmd.asset`.
pub fn load_all() -> Vec<Cmd> {
    serde_json::from_str(CMD_JSON).expect("data/cmd.json invalid")
}

pub fn find<'a>(all: &'a [Cmd], id: &str) -> Option<&'a Cmd> {
    all.iter().find(|c| c.id == id)
}

/// Все команды один раз (`Cmd.asset` неизменен).
pub fn all() -> &'static [Cmd] {
    static T: std::sync::OnceLock<Vec<Cmd>> = std::sync::OnceLock::new();
    T.get_or_init(load_all)
}

impl Cmd {
    /// `NgoEx.GetCommandName(c, lang)`: подпись команды на языке игрока.
    pub fn label(&self, lang: crate::stream::Lang) -> &str {
        use crate::stream::Lang::*;
        match lang {
            Jp => &self.label_jp,
            Cn => &self.label_cn,
            Ko => &self.label_ko,
            Tw => &self.label_tw,
            Vn => &self.label_vn,
            Fr => &self.label_fr,
            It => &self.label_it,
            Ge => &self.label_ge,
            Sp => &self.label_sp,
            Ru => &self.label_ru,
            En => &self.label_en,
        }
    }

    /// `NgoEx.GetCommandDesc(c, lang)`: описание команды на языке игрока.
    pub fn desc(&self, lang: crate::stream::Lang) -> &str {
        use crate::stream::Lang::*;
        match lang {
            Jp => &self.desc_jp,
            Cn => &self.desc_cn,
            Ko => &self.desc_ko,
            Tw => &self.desc_tw,
            Vn => &self.desc_vn,
            Fr => &self.desc_fr,
            It => &self.desc_it,
            Ge => &self.desc_ge,
            Sp => &self.desc_sp,
            Ru => &self.desc_ru,
            En => &self.desc_en,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_real_master_table() {
        let all = load_all();
        assert_eq!(all.len(), 126);
        let z = find(&all, "Zatudan_1").unwrap();
        assert_eq!(z.parent_act, "Haishin");
        assert_eq!(z.label_en, "Chat & Chill 1");
        assert_eq!(z.follower_delta, 1);
        assert_eq!(z.stress_delta, 20);
        assert_eq!(z.passing_time, 1);
    }
}
