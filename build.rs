use std::{env, fs, path::PathBuf};

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("data");
    fs::create_dir_all(&output).unwrap();
    println!("cargo:rerun-if-changed=data");
    let mut inputs: Vec<_> = fs::read_dir("data")
        .expect("generate local game data with `docker compose run --rm bootstrap` first")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json") && path.is_file())
        .collect();
    inputs.sort();
    for entry in fs::read_dir(&output).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() && !PathBuf::from("data").join(path.file_name().unwrap()).is_file() {
            fs::remove_file(path).unwrap();
        }
    }
    for path in inputs {
        let bytes = fs::read(&path).unwrap();
        let mut value: serde_json::Value =
            serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        value.sort_all_objects();
        let canonical = serde_json::to_vec(&value).unwrap();
        let target = output.join(path.file_name().unwrap());
        if fs::read(&target).ok().as_ref() != Some(&canonical) {
            fs::write(target, canonical).unwrap();
        }
    }
}
