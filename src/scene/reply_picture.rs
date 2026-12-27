use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static RATIOS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
}

fn png_ratio(bytes: &[u8]) -> Option<f32> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
        return None;
    }
    let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
    (w > 0 && h > 0).then(|| w as f32 / h as f32)
}

#[cfg(not(target_os = "android"))]
fn load_ratio(path: &str) -> Option<f32> {
    use std::io::Read;
    let mut header = [0; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
    png_ratio(&header)
}

#[cfg(target_os = "android")]
fn load_ratio(path: &str) -> Option<f32> {
    use std::sync::{Arc, Mutex};
    let result = Arc::new(Mutex::new(None));
    let slot = result.clone();
    macroquad::miniquad::fs::load_file(path, move |data| {
        *slot.lock().unwrap() = data.ok().and_then(|bytes| png_ratio(&bytes));
    });
    let ratio = *result.lock().unwrap();
    ratio
}

pub(super) fn size(name: &str, width: f32) -> (f32, f32) {
    let ratio = RATIOS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(&ratio) = cache.get(name) {
            return ratio;
        }
        let ratio = load_ratio(crate::assets::resolve(&format!("assets/scene/pics/{name}.png"))).unwrap_or(1.0);
        cache.insert(name.to_owned(), ratio);
        ratio
    });
    let w = width.min(550.0).min(550.0 * ratio);
    (w, w / ratio)
}
