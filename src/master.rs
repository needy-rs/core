use serde_json::{Map, Value};

/// Строка любой мастер-таблицы (`Resources/master/*.asset`): поля как в оригинале (PascalCase).
#[derive(Debug, Clone)]
pub struct Row(pub Map<String, Value>);

impl Row {
    pub fn str(&self, key: &str) -> &str {
        self.0.get(key).and_then(Value::as_str).unwrap_or("")
    }
    pub fn int(&self, key: &str) -> i64 {
        self.0.get(key).and_then(Value::as_i64).unwrap_or(0)
    }
    pub fn id(&self) -> &str {
        self.str("Id")
    }
}

pub struct Table(pub Vec<Row>);

impl Table {
    fn parse(json: &str) -> Self {
        let v: Vec<Map<String, Value>> = serde_json::from_str(json).expect("bad master json");
        Table(v.into_iter().map(Row).collect())
    }
    pub fn find(&self, id: &str) -> Option<&Row> {
        self.0.iter().find(|r| r.id() == id)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

macro_rules! tables {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(pub fn $name() -> Table { Table::parse(include_str!(concat!("../data/", $file, ".json"))) })*
    };
}

tables! {
    act => "act", cmd => "cmd", egosa => "egosa", ending => "ending", krep => "krep", kitune => "kitune",
    kuso_comment => "kusocomment", line => "line", mob_comment => "mobcomment",
    system_text => "systemtext", ten_comment => "tencomment", tooltip => "tooltip",
    tweet => "tweet", yakujo => "yakujo",
}

/// Таблица `systemtext`, разобранная один раз.
pub fn system_text_cached() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(system_text)
}

/// Короткий алиас таблицы `kusocomment` (комментарии зрителей, `NgoEx.Kome`).
pub fn kusocomment_alias() -> Table {
    kuso_comment()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_sizes_match_exported_assets() {
        assert_eq!(act().len(), 40);
        assert_eq!(egosa().len(), 143);
        assert_eq!(ending().len(), 26);
        assert_eq!(krep().len(), 592);
        assert_eq!(kitune().len(), 186);
        assert_eq!(kuso_comment().len(), 2142);
        assert_eq!(line().len(), 1507);
        assert_eq!(mob_comment().len(), 243);
        assert_eq!(system_text().len(), 433);
        assert_eq!(ten_comment().len(), 988);
        assert_eq!(tooltip().len(), 36);
        assert_eq!(tweet().len(), 403);
        assert_eq!(yakujo().len(), 30);
    }

    #[test]
    fn rows_have_ids_and_text() {
        let t = tweet();
        assert!(t.0.iter().all(|r| !r.id().is_empty()));
        assert!(t.0.iter().any(|r| !r.str("OmoteBodyEn").is_empty()));
        assert!(ending().0.iter().all(|r| !r.str("EndingNameEn").is_empty()));
    }
}
