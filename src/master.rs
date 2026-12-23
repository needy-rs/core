use serde_json::{Map, Value};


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

pub struct Table(pub Vec<Row>, std::collections::HashMap<String, usize>);

impl Table {
    fn parse(json: &str) -> Self {
        let v: Vec<Map<String, Value>> = serde_json::from_str(json).expect("bad master json");
        let rows: Vec<_> = v.into_iter().map(Row).collect();
        let mut ids = std::collections::HashMap::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            ids.entry(row.id().to_owned()).or_insert(index);
        }
        Table(rows, ids)
    }
    pub fn find(&self, id: &str) -> Option<&Row> {
        self.1.get(id).map(|&index| &self.0[index])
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
        $(pub fn $name() -> Table { Table::parse(include_str!(concat!(env!("OUT_DIR"), "/data/", $file, ".json"))) })*
    };
}

tables! {
    act => "act", cmd => "cmd", egosa => "egosa", ending => "ending", krep => "krep", kitune => "kitune",
    kuso_comment => "kusocomment", line => "line", mob_comment => "mobcomment",
    system_text => "systemtext", ten_comment => "tencomment", tooltip => "tooltip",
    tweet => "tweet", yakujo => "yakujo",
}


pub fn act_cached() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(act)
}

pub fn system_text_cached() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(system_text)
}


pub fn kusocomment_alias() -> Table {
    kuso_comment()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_and_boolean_localizations_preserve_their_spelling() {
        let system = system_text();
        for label in ["On", "Off"] {
            let row = system.find(&format!("System_Vibration{label}")).unwrap();
            for lang in ["Jp", "En", "Cn", "Ko", "Tw", "It"] {
                assert_eq!(row.str(&format!("Body{lang}")), label);
            }
        }
        let cancel = system.find("Ending_Yami_Dialog_Cancel").unwrap();
        for column in ["BodyEn", "BodyIt", "BodySp"] {
            assert_eq!(cancel.str(column), "No");
        }
        assert_eq!(cmd().find("PlayMakeLove").unwrap().str("LabelGe"), "18");
        assert_eq!(kitune().find("Kitune_Normal1_2").unwrap().str("BodyKo"), "22222222");
        assert_eq!(mob_comment().find("MobFirstRank2_005").unwrap().str("BodyVn"), "222");
        let comments = kuso_comment();
        let row = comments.find("Kaidan5_Kuso016").unwrap();
        assert_eq!(row.str("BodyJP"), "88888888");
        assert_eq!(row.str("BodyCn"), "88888888");
        assert_eq!(comments.find("ASMR5_Kuso008").unwrap().str("BodySp"), "NO");
    }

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
