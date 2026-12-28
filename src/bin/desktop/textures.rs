use super::get_time;
use super::{
    audio::{sound_pcm_bytes, Audio},
    fonts::{EMOJI_TEX, FONTS},
};
use macroquad::prelude::*;
use needy::scene;
use std::collections::{HashMap, HashSet};

pub(super) const TEX_MAX_COUNT: usize = 256;
pub(super) const TEX_MAX_BYTES: usize = 96 * 1024 * 1024;
const RETRY_FRAMES: u64 = 120;

pub(super) struct TexCache {
    pub(super) map: HashMap<String, Option<Texture2D>>,

    pub(super) last_used: HashMap<String, u64>,

    pub(super) sizes: HashMap<String, usize>,
    failed_at: HashMap<String, u64>,
    pub(super) bytes: usize,
    pub(super) frame: u64,
}

impl std::ops::Deref for TexCache {
    type Target = HashMap<String, Option<Texture2D>>;
    fn deref(&self) -> &Self::Target {
        &self.map
    }
}
impl std::ops::DerefMut for TexCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl TexCache {
    pub(super) fn new() -> Self {
        Self {
            map: HashMap::new(),
            last_used: HashMap::new(),
            sizes: HashMap::new(),
            failed_at: HashMap::new(),
            bytes: 0,
            frame: 0,
        }
    }

    pub(super) fn tick(&mut self) -> u64 {
        self.frame += 1;
        self.frame
    }

    pub(super) fn touch(&mut self, png: &str) {
        if let Some(v) = self.last_used.get_mut(png) {
            *v = self.frame;
        }
    }

    pub(super) fn put(&mut self, png: String, t: Option<Texture2D>) {
        let bytes = t
            .as_ref()
            .map(|t| t.width() as usize * t.height() as usize * 4)
            .unwrap_or(0);
        self.insert_sized(png, t, bytes);
    }

    fn needs_load(&self, png: &str) -> bool {
        match self.failed_at.get(png) {
            Some(frame) => self.frame.saturating_sub(*frame) >= RETRY_FRAMES,
            None => !self.map.contains_key(png),
        }
    }

    pub(super) fn insert_sized(&mut self, png: String, t: Option<Texture2D>, bytes: usize) {
        if t.is_none() && bytes == 0 {
            self.failed_at.insert(png.clone(), self.frame);
        } else {
            self.failed_at.remove(&png);
        }
        if let Some(old) = self.sizes.insert(png.clone(), bytes) {
            self.bytes = self.bytes.saturating_sub(old);
        }
        self.bytes += bytes;
        self.map.insert(png.clone(), t);
        self.last_used.insert(png, self.frame);
    }

    pub(super) fn remove(&mut self, png: &str) {
        if let Some(b) = self.sizes.remove(png) {
            self.bytes = self.bytes.saturating_sub(b);
        }
        self.map.remove(png);
        self.last_used.remove(png);
        self.failed_at.remove(png);
    }

    pub(super) fn total_bytes(&self) -> usize {
        self.bytes
    }
    pub(super) fn len(&self) -> usize {
        self.map.len()
    }

    pub(super) fn evict_plan(&self, used: &HashSet<String>, pinned: &HashSet<String>) -> Vec<String> {
        let mut plan = Vec::new();
        let mut keep_bytes = self.bytes;
        let mut keep_count = self.map.len();
        if keep_count > TEX_MAX_COUNT || keep_bytes > TEX_MAX_BYTES {
            let mut rest: Vec<_> = self
                .last_used
                .iter()
                .filter(|(k, _)| !used.contains(*k) && !pinned.contains(*k))
                .map(|(k, v)| (k, *v))
                .collect();
            rest.sort_by_key(|(_, v)| *v);
            for (k, _) in rest {
                if keep_count <= TEX_MAX_COUNT && keep_bytes <= TEX_MAX_BYTES {
                    break;
                }
                let bytes = self.sizes[k];
                if keep_count <= TEX_MAX_COUNT && bytes == 0 {
                    continue;
                }
                keep_bytes = keep_bytes.saturating_sub(bytes);
                keep_count = keep_count.saturating_sub(1);
                plan.push(k.clone());
            }
        }
        plan
    }

    pub(super) fn finish_frame(&mut self, used: HashSet<String>, pinned: &HashSet<String>) -> usize {
        for png in &used {
            self.touch(png);
        }
        let plan = self.evict_plan(&used, pinned);
        for k in &plan {
            self.remove(k);
        }
        self.tick();
        plan.len()
    }
}

pub(super) fn scene_asset_path(png: &str) -> String {
    #[cfg(target_os = "android")]
    let png = png.strip_prefix("../tex/").unwrap_or(png);
    match png.strip_prefix("../") {
        Some(rest) => format!("assets/{rest}"),
        None => format!("assets/scene/{png}"),
    }
}

pub(super) async fn ensure_tex(tex: &mut TexCache, png: &str) {
    if png == "__solid" {
        return;
    }
    if !tex.needs_load(png) {
        tex.touch(png);
        return;
    }
    if std::env::var("NEEDY_TEX_LOG").is_ok() {
        eprintln!("TEX load {png} t={:.3}", get_time());
    }
    let t = load_texture(needy::assets::resolve(&scene_asset_path(png)))
        .await
        .ok()
        .map(|t| {
            t.set_filter(FilterMode::Nearest);
            t
        });
    tex.put(png.to_string(), t);
}

pub(super) async fn ensure_window_assets(items: &[scene::Item], tex: &mut TexCache) {
    let mut fonts = Vec::new();
    for item in items {
        if let Some(sp) = item.sprite() {
            ensure_tex(tex, &sp.png).await;
        } else if matches!(item.kind, scene::Kind::Text { .. }) {
            if let Some(key) = super::fonts::label_font_key(&item.path) {
                if !fonts.contains(&key) {
                    fonts.push(key);
                }
            }
        }
    }
    if !fonts.is_empty() {
        super::fonts::panel_fonts_used();
    }
    for key in fonts {
        super::fonts::ensure_font(key).await;
    }
}

pub(super) async fn ensure_item_tex(items: &[scene::Item], tex: &mut TexCache) {
    for it in items {
        if let Some(sp) = it.sprite() {
            ensure_tex(tex, &sp.png).await;
        }
    }
}

pub(super) fn pinned_textures() -> HashSet<String> {
    let mut p: HashSet<String> = needy::notifications::TEXTURES.iter().map(|s| s.to_string()).collect();
    p.insert("icon_pinkheart.png".into());

    p
}

pub(super) fn read_vm_rss_kb() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines().find_map(|l| {
        l.strip_prefix("VmRSS:")
            .and_then(|r| r.split_whitespace().next()?.parse().ok())
    })
}

pub(super) fn mem_log(tex: &TexCache, audio: &Audio, clips: usize) {
    let Ok(v) = std::env::var("NEEDY_MEM_LOG") else { return };
    let interval: f64 = v.parse().unwrap_or(2.0_f64).max(0.25);
    let now = get_time();
    let last = MEM_LAST.with(|c| c.get());
    if last.is_finite() && now - last < interval {
        return;
    }
    MEM_LAST.with(|c| c.set(now));
    let rss = read_vm_rss_kb().map(|kb| kb as f64 / 1024.0).unwrap_or(f64::NAN);
    #[cfg(not(target_arch = "wasm32"))]
    let audio_bytes: usize = audio.loaded.values().map(|s| s.pcm_bytes).sum();
    #[cfg(target_arch = "wasm32")]
    let audio_bytes: usize = audio.loaded.keys().map(|k| sound_pcm_bytes(k)).sum();
    let bgm = audio
        .loaded
        .keys()
        .filter(|k| sound_pcm_bytes(k) > 8 * 1024 * 1024)
        .count();
    let emoji_bytes = EMOJI_TEX.with(|t| {
        t.borrow()
            .as_ref()
            .map_or(0, |t| t.width() as usize * t.height() as usize * 4)
    });
    let fonts = FONTS.with(|m| m.borrow().len());
    let managed_tex = macroquad::telemetry::textures_count();
    eprintln!(
        "MEM t={now:.1} rss={rss:.1}MB tex={} ({:.1}MB) audio={} ({:.1}MB, big={bgm}) \
         emoji={:.1}MB fonts={fonts} clips={clips} managed_tex={managed_tex}",
        tex.len(),
        tex.total_bytes() as f64 / 1048576.0,
        audio.loaded.len(),
        audio_bytes as f64 / 1048576.0,
        emoji_bytes as f64 / 1048576.0,
    );
}

pub(super) fn finish_frame(tex: &mut TexCache, audio: &Audio, clips: usize) {
    super::input::discard_text();
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    trim_after_loading(tex.frame, audio.pending_bgm.is_some());
    let used = USED_TEX.with(|u| u.take());

    if std::env::var("NEEDY_TEX_KEEP").is_ok() {
        tex.tick();
        mem_log(tex, audio, clips);
        return;
    }
    static PINNED: std::sync::LazyLock<HashSet<String>> = std::sync::LazyLock::new(pinned_textures);
    let evicted = tex.finish_frame(used, &PINNED);
    if evicted > 0 && std::env::var("NEEDY_TEX_LOG").is_ok() {
        eprintln!(
            "TEX evict {evicted} t={:.3} left={} ({:.1}MB)",
            get_time(),
            tex.len(),
            tex.total_bytes() as f64 / 1048576.0
        );
    }
    mem_log(tex, audio, clips);
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn trim_after_loading(frame: u64, decoding: bool) {
    thread_local! {
        static LAST: std::cell::Cell<(usize, bool, u64)> = const { std::cell::Cell::new((0, false, 0)) };
    }
    let count = FONTS.with(|m| m.borrow().len());
    let (previous, pending, changed) = LAST.get();
    if count != previous || pending != decoding {
        LAST.set((count, decoding, frame));
    } else if !decoding && frame == changed + 8 {
        extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        unsafe {
            malloc_trim(0);
        }
    }
}

thread_local! {
    pub(super) static USED_TEX: std::cell::RefCell<HashSet<String>> = std::cell::RefCell::new(HashSet::new());
    pub(super) static MEM_LAST: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NEG_INFINITY) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternating_windows_keep_small_sprites_until_byte_pressure() {
        let mut cache = TexCache::new();
        let mut loads = 0;
        for frame in 0..20 {
            let mut used = HashSet::new();
            for n in 0..96 {
                let key = format!("{}-{n}", frame % 2);
                if cache.needs_load(&key) {
                    loads += 1;
                    cache.insert_sized(key.clone(), None, 64 * 64 * 4);
                }
                used.insert(key);
            }
            cache.finish_frame(used, &HashSet::new());
        }
        assert_eq!(loads, 192);
        cache.insert_sized("large".into(), None, TEX_MAX_BYTES);
        assert_eq!(
            cache.finish_frame(HashSet::from(["large".into()]), &HashSet::new()),
            192
        );
        assert_eq!(cache.total_bytes(), TEX_MAX_BYTES);
    }

    #[test]
    fn visible_failure_retries_without_resetting_backoff_on_draw() {
        let mut cache = TexCache::new();
        assert!(cache.needs_load("panel"));
        cache.put("panel".into(), None);
        for _ in 0..RETRY_FRAMES {
            assert!(!cache.needs_load("panel"));
            cache.touch("panel");
            cache.finish_frame(HashSet::from(["panel".into()]), &HashSet::new());
        }
        assert!(cache.needs_load("panel"));
        cache.put("panel".into(), None);
        assert!(!cache.needs_load("panel"));
        cache.insert_sized("panel".into(), None, 1024);
        cache.frame += RETRY_FRAMES;
        assert!(!cache.needs_load("panel"));
        assert_eq!(cache.total_bytes(), 1024);
    }

    #[test]
    fn byte_pressure_preserves_failed_load_backoff_until_count_eviction() {
        let mut cache = TexCache::new();
        cache.put("missing".into(), None);
        cache.tick();
        cache.insert_sized("large".into(), None, TEX_MAX_BYTES + 1);
        assert_eq!(cache.finish_frame(HashSet::new(), &HashSet::new()), 1);
        assert!(!cache.needs_load("missing"));
        assert_eq!(cache.total_bytes(), 0);
        for n in 0..TEX_MAX_COUNT {
            cache.insert_sized(n.to_string(), None, 4);
        }
        assert_eq!(cache.finish_frame(HashSet::new(), &HashSet::new()), 1);
        assert!(cache.needs_load("missing"));
    }

    #[test]
    fn newly_loaded_pose_is_newer_than_previous_draw_under_byte_pressure() {
        let mut cache = TexCache::new();
        cache.insert_sized("previous".into(), None, 1024);
        cache.finish_frame(HashSet::from(["previous".into()]), &HashSet::new());
        cache.insert_sized("next".into(), None, TEX_MAX_BYTES);
        assert!(cache.last_used["previous"] < cache.last_used["next"]);
        assert_eq!(cache.finish_frame(HashSet::new(), &HashSet::new()), 1);
        assert!(!cache.needs_load("next"));
    }

    #[test]
    fn retouched_pose_outlives_previous_draw_under_count_pressure() {
        let mut cache = TexCache::new();
        cache.insert_sized("next".into(), None, 1024);
        cache.insert_sized("previous".into(), None, 1024);
        cache.finish_frame(HashSet::from(["previous".into()]), &HashSet::new());
        cache.touch("next");
        let mut used = HashSet::new();
        for n in 0..TEX_MAX_COUNT - 1 {
            cache.insert_sized(n.to_string(), None, 4);
            used.insert(n.to_string());
        }
        assert!(cache.last_used["previous"] < cache.last_used["next"]);
        assert_eq!(cache.finish_frame(used, &HashSet::new()), 1);
        assert!(cache.needs_load("previous"));
    }

    #[test]
    fn animation_frame_survives_between_poses() {
        let mut cache = TexCache::new();
        cache.insert_sized("pose".into(), None, 1024);
        for _ in 0..600 {
            cache.finish_frame(HashSet::new(), &HashSet::new());
        }
        assert!(cache.map.contains_key("pose"));
    }

    #[test]
    fn budget_evicts_inactive_animation_frames() {
        let mut cache = TexCache::new();
        cache.insert_sized("old".into(), None, TEX_MAX_BYTES);
        cache.tick();
        cache.insert_sized("current".into(), None, 1024);
        let used = HashSet::from(["current".to_string()]);
        assert_eq!(cache.evict_plan(&used, &HashSet::new()), vec!["old"]);
    }

    #[test]
    fn train_frames_are_not_permanently_pinned() {
        let pinned = pinned_textures();
        for frame in needy::goout::TRAIN_FRAMES_DAY {
            assert!(!pinned.contains(frame));
        }
    }
}
