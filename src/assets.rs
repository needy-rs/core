use std::collections::HashMap;
use std::sync::OnceLock;

type Aliases = HashMap<String, String>;
static ALIASES: OnceLock<Aliases> = OnceLock::new();

pub fn install(bytes: &[u8]) {
    let aliases: Aliases = serde_json::from_slice(bytes).expect("invalid assets/aliases.json");
    for (name, target) in &aliases {
        assert!(
            valid(name) && valid(target) && !aliases.contains_key(target),
            "invalid asset alias: {name}"
        );
    }
    ALIASES.set(aliases).expect("asset aliases already loaded");
}

fn valid(path: &str) -> bool {
    path.starts_with("assets/")
        && !path.contains(['\\', ':', '\0'])
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

pub fn resolve(path: &str) -> &str {
    ALIASES.get().and_then(|map| map.get(path)).map_or(path, String::as_str)
}

#[test]
fn aliases_stay_in_assets() {
    assert!(valid("assets/scene/あ.png"));
    for path in [
        "assets/../save.json",
        "assets/a\\b",
        "assets/C:/file",
        "/etc/passwd",
        "assets//file",
    ] {
        assert!(!valid(path));
    }
}
