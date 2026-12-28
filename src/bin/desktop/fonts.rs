use super::read_asset;
use macroquad::prelude::*;
use std::collections::HashMap;

#[cfg(any(target_os = "android", target_os = "linux", test))]
#[path = "fonts/dinkie.rs"]
mod dinkie;

pub(super) struct FontCoverage {
    #[cfg(any(target_os = "android", target_os = "linux", test))]
    fixed: Option<dinkie::Atlas>,
    advances: Vec<(char, f32)>,
    missing_advance: f32,
    units_per_em: f32,
    #[cfg(any(target_os = "android", test))]
    calendar: HashMap<char, CalendarGlyph>,
}

impl FontCoverage {
    fn from_font(font: &fontdue::Font) -> Self {
        let units_per_em = font.units_per_em();
        let mut advances: Vec<_> = font
            .chars()
            .keys()
            .map(|&ch| (ch, font.metrics(ch, units_per_em).advance_width))
            .collect();
        advances.sort_unstable_by_key(|&(ch, _)| ch);
        Self {
            #[cfg(any(target_os = "android", target_os = "linux", test))]
            fixed: None,
            advances,
            missing_advance: font.metrics_indexed(0, units_per_em).advance_width,
            units_per_em,
            #[cfg(any(target_os = "android", test))]
            calendar: calendar_masks(font),
        }
    }

    fn has(&self, ch: char) -> bool {
        self.advances.binary_search_by_key(&ch, |&(ch, _)| ch).is_ok()
    }

    fn width(&self, text: &str, font_size: u16, dpi: f32) -> f32 {
        let pixels = (font_size as f32 * dpi).ceil() as u16;
        let scale = pixels as f32 / self.units_per_em;
        let mut width = 0.0;
        for ch in text.chars() {
            let advance = self
                .advances
                .binary_search_by_key(&ch, |&(ch, _)| ch)
                .map(|i| self.advances[i].1)
                .unwrap_or(self.missing_advance);
            width += scale * advance;
        }
        width / dpi
    }
}

#[cfg(any(target_os = "android", test))]
const CALENDAR_PX: f32 = 96.0;

#[cfg(any(target_os = "android", test))]
struct CalendarGlyph {
    metrics: fontdue::Metrics,
    alpha: Vec<u8>,
    #[cfg(target_os = "android")]
    texture: Option<Texture2D>,
}

#[cfg(any(target_os = "android", test))]
fn calendar_masks(font: &fontdue::Font) -> HashMap<char, CalendarGlyph> {
    let mut chars = String::from("0123456789-? ▶▲");
    for lang in super::CP_LANGS {
        if let Some(label) = needy::scene::sys_text_lang("Day", lang) {
            chars.push_str(&needy::scene::strip_rich(&label));
        }
    }
    for bake in needy::daypass::BAKES {
        chars.push_str(bake);
    }
    let mut masks = HashMap::new();
    for ch in needy::scene::normalize_spaces(&chars).chars() {
        masks.entry(ch).or_insert_with(|| {
            let (metrics, alpha) = font.rasterize(ch, CALENDAR_PX);
            CalendarGlyph {
                metrics,
                alpha,
                #[cfg(target_os = "android")]
                texture: None,
            }
        });
    }
    masks
}

#[cfg(any(target_os = "android", test))]
fn calendar_scale(size: f32, dpi: f32) -> f32 {
    (emoji_px(size) as u16 as f32 * dpi).ceil() / dpi / CALENDAR_PX
}

#[cfg(target_os = "android")]
pub(super) fn calendar_width(t: &str, _: Option<&Font>, size: f32) -> f32 {
    let t = needy::scene::normalize_spaces(t);
    let dpi = screen_dpi_scale();
    text_runs(&t, FONT_KEY.get())
        .into_iter()
        .map(|(key, run)| {
            COVERAGE.with(|fonts| {
                fonts
                    .borrow()
                    .get(face_key(key))
                    .map_or(0.0, |font| font.width(run, emoji_px(size) as u16, dpi))
            })
        })
        .sum()
}

#[cfg(target_os = "android")]
pub(super) fn calendar_text(t: &str, x: f32, y: f32, size: f32, c: Color) {
    let t = needy::scene::normalize_spaces(t);
    let dpi = screen_dpi_scale();
    let scale = calendar_scale(size, dpi);
    let mut cx = x;
    for (key, run) in text_runs(&t, FONT_KEY.get()) {
        COVERAGE.with(|fonts| {
            let mut fonts = fonts.borrow_mut();
            let Some(font) = fonts.get_mut(face_key(key)) else {
                return;
            };
            for ch in run.chars() {
                if let Some(glyph) = font.calendar.get_mut(&ch) {
                    let m = &glyph.metrics;
                    if glyph.texture.is_some() || !glyph.alpha.is_empty() {
                        let tex = glyph.texture.get_or_insert_with(|| {
                            let rgba: Vec<_> = glyph.alpha.iter().flat_map(|&a| [255, 255, 255, a]).collect();
                            let tex = Texture2D::from_rgba8(m.width as u16, m.height as u16, &rgba);
                            tex.set_filter(FilterMode::Linear);
                            glyph.alpha = Vec::new();
                            tex
                        });
                        draw_texture_ex(
                            tex,
                            cx + m.xmin as f32 * scale,
                            y - (m.height as f32 + m.ymin as f32) * scale,
                            c,
                            DrawTextureParams {
                                dest_size: Some(vec2(m.width as f32 * scale, m.height as f32 * scale)),
                                ..Default::default()
                            },
                        );
                    }
                    cx += m.advance_width * scale;
                }
            }
        });
    }
}

thread_local! {
    pub(super) static FONT: std::cell::RefCell<Option<Font>> = const { std::cell::RefCell::new(None) };
    pub(super) static FONTS: std::cell::RefCell<HashMap<&'static str, Font>> = std::cell::RefCell::new(HashMap::new());
    pub(super) static FONT_KEY: std::cell::Cell<&'static str> = const { std::cell::Cell::new("jp") };
    static LOCALE_FALLBACK: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    pub(super) static COVERAGE: std::cell::RefCell<HashMap<&'static str, FontCoverage>> =
        std::cell::RefCell::new(HashMap::new());
    pub(super) static EMOJI_TEX: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
}

pub(super) const EMOJI_PNG: &str = "EmojiData_v14_google_64.png";

pub(super) const EMOJI_CELL: f32 = 64.0;

pub(super) const EMOJI_ATLAS_SIZE: f32 = 4096.0;
pub(super) const EMOJI_ATLAS_MAX: u16 = 2048;

pub(super) fn font_key(l: needy::stream::Lang) -> &'static str {
    use needy::stream::Lang::*;

    match l {
        Ru => "caution9",
        Cn | Tw => "zh",
        Ko => "ko",
        Vn => "latin",
        _ => "jp",
    }
}

pub(super) const NICO_FONT: &str = "dinkie9";
pub(super) const MANUAL_FONT: &str = "jp";

pub(super) struct FontOverride {
    key: &'static str,
    font: Option<Font>,
    fallback: Option<&'static str>,
}

impl Drop for FontOverride {
    fn drop(&mut self) {
        FONT_KEY.set(self.key);
        FONT.with(|c| *c.borrow_mut() = self.font.take());
        LOCALE_FALLBACK.set(self.fallback);
    }
}

pub(super) fn override_font(key: &'static str) -> Option<FontOverride> {
    if key == FONT_KEY.get() {
        return None;
    }
    let font = cached_font(key)?;
    let previous = FONT_KEY.replace(key);
    Some(FontOverride {
        key: previous,
        font: FONT.with(|c| c.replace(Some(font))),
        fallback: LOCALE_FALLBACK.replace((key == "jp").then_some(previous)),
    })
}

pub(super) fn label_font_key(path: &str) -> Option<&'static str> {
    label_font_for_language(path, needy::settings::current_lang())
}

fn label_font_for_language(path: &str, lang: needy::stream::Lang) -> Option<&'static str> {
    if path.starts_with("manual/text/") {
        return Some(MANUAL_FONT);
    }
    if path.starts_with("manual/cattext/") || path.starts_with("manual/keyname/") {
        return Some("zh");
    }
    if path.contains("/App_Live_gen/") {
        return Some(
            if path.contains("/HaishinTitleInputField (TMP)/") || path.contains("/jimaku/") {
                "zh"
            } else {
                MANUAL_FONT
            },
        );
    }
    if lang == needy::stream::Lang::Ru
        && path.ends_with("/Text (TMP)")
        && path.contains("/App_ideonNico/Scroll View/Viewport/Content/rank")
    {
        return Some(NICO_FONT);
    }
    let name = path.split("/langRoot/").nth(1)?.split('/').next()?;
    Some(match name {
        "Korean" => "ko",
        "Chinese" | "Taiwan" => "zh",
        "Russia" => font_key(needy::stream::Lang::Ru),
        "Viet" => "latin",
        _ => "jp",
    })
}

pub(super) fn text_font_key(key: Option<&'static str>, text: &str) -> Option<&'static str> {
    key.filter(|&k| k != NICO_FONT || !text.bytes().all(|b| b.is_ascii_digit()))
}

pub(super) async fn apply_font(l: needy::stream::Lang) {
    needy::scene::clear_poke_wraps();
    let key = font_key(l);
    if !std::env::var("NEEDY_FONT_SKIP").is_ok_and(|v| v.split(',').any(|k| k == key)) {
        load_face(key).await;
    }
    let used = if FONTS.with(|m| m.borrow().contains_key(key)) {
        key
    } else {
        if key != "jp" {
            load_face("jp").await;
        }
        "jp"
    };
    let f = FONTS.with(|m| m.borrow().get(used).cloned());
    FONT.with(|c| *c.borrow_mut() = f);
    FONT_KEY.set(used);
}

#[cfg(not(target_os = "android"))]
pub(super) fn prepare_forum_input(lines: &[String], size: u16) {
    thread_local! {
        static LAST: std::cell::Cell<Option<(&'static str, u16)>> = const { std::cell::Cell::new(None) };
    }
    let primary = FONT_KEY.get();
    let px = (size as f32 * screen_dpi_scale()).ceil() as u16;
    if LAST.replace(Some((primary, px))) == Some((primary, px)) {
        return;
    }
    let mut groups = HashMap::<_, Vec<_>>::new();
    for line in lines {
        for ch in needy::scene::normalize_spaces(line).chars() {
            groups.entry(char_font_key(ch, primary)).or_default().push(ch);
        }
    }
    for (key, mut chars) in groups {
        chars.sort_unstable();
        chars.dedup();
        if let Some(font) = FONT.with(|f| font_for_char_key(key, f.borrow().as_ref(), primary)) {
            font.populate_font_cache(&chars, px);
        }
    }
}

pub(super) fn emoji_px(size: f32) -> f32 {
    size.max(6.0)
}

fn face_key(key: &'static str) -> &'static str {
    if key == NICO_FONT {
        "caution9"
    } else {
        key
    }
}

pub(super) fn coverage_has(key: &'static str, ch: char) -> bool {
    let key = face_key(key);
    let loaded = COVERAGE.with(|m| m.borrow().contains_key(key));
    if !loaded {
        if let Ok(bytes) = read_asset(font_path(key)) {
            if let Ok(font) = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()) {
                let coverage = FontCoverage::from_font(&font);
                #[cfg(any(target_os = "android", target_os = "linux", test))]
                let coverage = FontCoverage {
                    fixed: dinkie::Atlas::new(key, &font),
                    ..coverage
                };
                COVERAGE.with(|m| {
                    m.borrow_mut().insert(key, coverage);
                });
            }
        }
    }
    COVERAGE.with(|m| m.borrow().get(key).is_some_and(|coverage| coverage.has(ch)))
}

pub(super) fn measure_font_advance(t: &str, font: Option<&Font>, key: &'static str, size: f32) -> f32 {
    if font.is_some() {
        coverage_has(key, ' ');
        if let Some(width) = COVERAGE.with(|m| {
            m.borrow()
                .get(face_key(key))
                .map(|coverage| coverage.width(t, size as u16, screen_dpi_scale()))
        }) {
            return width;
        }
    }
    measure_text(t, font, size as u16, 1.0).width
}

pub(super) fn char_font_key(ch: char, primary: &'static str) -> &'static str {
    if coverage_has(primary, ch) {
        primary
    } else if primary != "jp" && coverage_has("jp", ch) {
        "jp"
    } else if let Some(key) = LOCALE_FALLBACK.get().filter(|&key| coverage_has(key, ch)) {
        key
    } else if primary == "jp" && coverage_has("latin", ch) {
        "latin"
    } else {
        primary
    }
}

fn cached_font(key: &'static str) -> Option<Font> {
    if key == "jp" {
        FALLBACK_GRACE.set(PANEL_GRACE_FRAMES);
    }
    if let Some(font) = FONTS.with(|m| m.borrow().get(key).cloned()) {
        return Some(font);
    }
    coverage_has(key, ' ');
    let bytes = read_asset(font_path(key)).ok()?;
    let mut font = load_ttf_font_from_bytes(&bytes).ok()?;
    if matches!(key, "caution9" | "dinkie7") {
        font.set_filter(FilterMode::Nearest);
    }
    FONTS.with(|m| m.borrow_mut().insert(key, font.clone()));
    Some(font)
}

pub(super) fn font_for_char_key(key: &'static str, primary: Option<&Font>, primary_key: &'static str) -> Option<Font> {
    if key == primary_key {
        primary.cloned()
    } else {
        cached_font(key)
    }
}

pub(super) fn emoji_has_text_fallback(raw: &str, primary_key: &'static str) -> bool {
    !raw.is_empty()
        && raw
            .chars()
            .all(|ch| coverage_has(primary_key, ch) || (primary_key != "jp" && coverage_has("jp", ch)))
}

pub(super) fn text_runs<'a>(text: &'a str, primary_key: &'static str) -> Vec<(&'static str, &'a str)> {
    let mut out: Vec<(&'static str, &'a str)> = vec![];
    let mut start = 0;
    let mut current: Option<&'static str> = None;
    for (i, ch) in text.char_indices() {
        let key = char_font_key(ch, primary_key);
        match current {
            Some(k) if k == key => {}
            Some(k) => {
                out.push((k, &text[start..i]));
                start = i;
                current = Some(key);
            }
            None => {
                start = i;
                current = Some(key);
            }
        }
    }
    if let Some(k) = current {
        out.push((k, &text[start..]));
    }
    out
}

pub(super) fn measure_advance(t: &str, font: Option<&Font>, size: f32) -> f32 {
    let t = needy::scene::normalize_spaces(t);
    let t = t.as_ref();
    let size = emoji_px(size);
    let primary_key = FONT_KEY.get();
    let has_atlas = EMOJI_TEX.with(|c| c.borrow().is_some());
    let mut width = 0.0;
    for seg in needy::emoji::segments(t, needy::emoji::map()) {
        let s = match seg {
            needy::emoji::Segment::Text(s) => s,
            needy::emoji::Segment::Emoji { text: raw, sprite } => {
                if !emoji_has_text_fallback(raw, primary_key) {
                    width += if has_atlas {
                        sprite.w * size / EMOJI_CELL
                    } else {
                        measure_font_advance(raw, font, primary_key, size)
                    };
                    continue;
                }
                raw
            }
        };
        for (key, run) in text_runs(s, primary_key) {
            let f = font_for_char_key(key, font, primary_key);
            let used_key = if f.is_some() { key } else { primary_key };
            width += measure_font_advance(run, f.as_ref().or(font), used_key, size);
        }
    }
    width
}

pub(super) fn measure_scene_text(t: &str, size: f32) -> f32 {
    let k = super::viewport::viewport().k;
    FONT.with(|f| measure_advance(t, f.borrow().as_ref(), (size * k).max(6.0))) / k
}

pub(super) fn emoji_source_rect(sprite: needy::emoji::Sprite, tw: f32, th: f32) -> Option<Rect> {
    if sprite.w <= 0.0
        || sprite.h <= 0.0
        || sprite.x < 0.0
        || sprite.y < 0.0
        || sprite.x + sprite.w > EMOJI_ATLAS_SIZE
        || sprite.y + sprite.h > EMOJI_ATLAS_SIZE
        || tw <= 0.0
        || th <= 0.0
    {
        return None;
    }
    let sx = sprite.x * tw / EMOJI_ATLAS_SIZE;
    let sy_scale = th / EMOJI_ATLAS_SIZE;
    let sw = sprite.w * tw / EMOJI_ATLAS_SIZE;
    let sh = sprite.h * sy_scale;

    let sy = th - (sprite.y + sprite.h) * sy_scale;
    Some(Rect::new(sx, sy, sw, sh))
}

pub(super) fn draw_emoji(sprite: needy::emoji::Sprite, x: f32, baseline: f32, size: f32, c: Color) -> bool {
    EMOJI_TEX.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else { return false };
        let Some(source) = emoji_source_rect(sprite, tex.width(), tex.height()) else {
            return false;
        };
        let scale = size / EMOJI_CELL;
        let (dw, dh) = (sprite.w * scale, sprite.h * scale);
        draw_texture_ex(
            tex,
            x,
            baseline - dh,
            Color::new(1.0, 1.0, 1.0, c.a),
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                source: Some(source),
                ..Default::default()
            },
        );
        true
    })
}

pub(super) fn text(t: &str, x: f32, y: f32, size: f32, c: Color) {
    let t = needy::scene::normalize_spaces(t);
    let t = t.as_ref();
    FONT.with(|f| {
        let f = f.borrow();
        let font = f.as_ref();
        let size = emoji_px(size);
        let primary_key = FONT_KEY.get();
        let mut cx = x;
        for seg in needy::emoji::segments(t, needy::emoji::map()) {
            match seg {
                needy::emoji::Segment::Text(s) => {
                    for (key, run) in text_runs(s, primary_key) {
                        cx += draw_run(key, run, cx, y, font, size as u16, c);
                    }
                }
                needy::emoji::Segment::Emoji { text: raw, sprite } => {
                    if emoji_has_text_fallback(raw, primary_key) {
                        for (key, run) in text_runs(raw, primary_key) {
                            cx += draw_run(key, run, cx, y, font, size as u16, c);
                        }
                    } else if !draw_emoji(sprite, cx, y, size, c) {
                        cx += draw_run(primary_key, raw, cx, y, font, size as u16, c);
                    } else {
                        cx += sprite.w * size / EMOJI_CELL;
                    }
                }
            }
        }
    });
}

fn draw_run(key: &'static str, run: &str, x: f32, y: f32, font: Option<&Font>, font_size: u16, color: Color) -> f32 {
    let selected = font_for_char_key(key, font, FONT_KEY.get());
    let used = if selected.is_some() { key } else { FONT_KEY.get() };
    draw_label(
        used,
        run,
        x,
        y,
        TextParams {
            font: selected.as_ref().or(font),
            font_size,
            color,
            ..Default::default()
        },
    )
}

pub(super) fn label_width(key: &'static str, value: &str, font: &Font, px: u16, scale: f32) -> f32 {
    #[cfg(any(target_os = "android", target_os = "linux", test))]
    if let Some(width) = dinkie::render(key, value, px, scale, None) {
        return width;
    }
    #[cfg(not(any(target_os = "android", target_os = "linux", test)))]
    let _ = key;
    measure_text(value, Some(font), px, scale).width
}

fn fixed_width(key: &'static str, value: &str, px: u16, scale: f32) -> Option<f32> {
    #[cfg(any(target_os = "android", target_os = "linux", test))]
    return dinkie::render(key, value, px, scale, None);
    #[cfg(not(any(target_os = "android", target_os = "linux", test)))]
    {
        let _ = (key, value, px, scale);
        None
    }
}

pub(super) fn caution_font(key: &'static str, value: &str) -> Option<Option<Font>> {
    #[cfg(target_os = "android")]
    if key == "dinkie7" {
        if !COVERAGE.with(|m| m.borrow().contains_key(key)) {
            return None;
        }
    } else if !FONTS.with(|m| m.borrow().contains_key(key)) {
        return None;
    }
    if key == "dinkie7" && fixed_width(key, value, 8, 1.0).is_some() {
        return Some(None);
    }
    cached_font(key).map(Some)
}

pub(super) fn draw_label(key: &'static str, value: &str, x: f32, y: f32, params: TextParams<'_>) -> f32 {
    #[cfg(any(target_os = "android", target_os = "linux", test))]
    if params.font.is_some() || key == "dinkie7" {
        if let Some(width) = dinkie::render(
            key,
            value,
            params.font_size,
            params.font_scale,
            Some((x, y, params.color)),
        ) {
            return width;
        }
    }
    #[cfg(not(any(target_os = "android", target_os = "linux", test)))]
    let _ = key;
    let advance = measure_text(value, params.font, params.font_size, params.font_scale).width;
    draw_text_ex(value, x, y, params);
    advance
}

pub(super) fn wrap_measured(text: &str, max_w: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    needy::emoji::wrap_text(text, max_w, measure)
}

pub(super) fn font_path(key: &str) -> &'static str {
    match key {
        "jp" => "assets/font/PixelMplus10-Regular.ttf",
        "zh" => "assets/font/zpix.ttf",
        "dinkie7" => "assets/font/DinkieBitmap-7px_0.ttf",
        NICO_FONT | "caution9" => "assets/font/DinkieBitmap-9px_0.ttf",
        "ko" => "assets/font/NotoSansKR-Medium.otf",
        _ => "assets/font/LiberationSans.ttf",
    }
}

pub(super) async fn ensure_font(key: &'static str) {
    if matches!(key, "jp" | "zh" | "ko" | "latin" | NICO_FONT) {
        return;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    if key == "dinkie7" {
        coverage_has(key, ' ');
        return;
    }
    load_face(key).await;
}

async fn load_face(key: &'static str) {
    if FONTS.with(|m| m.borrow().contains_key(key)) {
        return;
    }
    let caution = matches!(key, "dinkie7" | "caution9");
    if key != "dinkie7" {
        coverage_has(key, ' ');
    }
    if let Ok(mut f) = load_ttf_font(needy::assets::resolve(font_path(key))).await {
        if caution {
            f.set_filter(FilterMode::Nearest);
        }
        FONTS.with(|m| m.borrow_mut().insert(key, f));
    }
}

pub(super) fn caution_text(path: &str, value: &str, rect: Rect, k: f32, color: Color) -> bool {
    let header = path.ends_with("/Header/Title");
    let body = path.ends_with("/Text (TMP) (1)");
    let button = path.ends_with("/ButtonText");
    let key = if header { "dinkie7" } else { "caution9" };
    let px = if header { 8 } else { 10 };
    let size = if header {
        16.0
    } else if body {
        18.0
    } else {
        20.0
    } * k;
    let scale = size / px as f32;
    let spacing = size
        * if header {
            0.06
        } else if body {
            -0.01
        } else {
            0.0
        };
    let value = value.replace("\\n", "\n");
    let Some(font) = caution_font(key, &value) else {
        return false;
    };
    let width = |s: &str| {
        let advance = match &font {
            Some(f) => label_width(key, s, f, px, scale),
            None => fixed_width(key, s, px, scale).unwrap_or_default(),
        };
        advance + spacing * s.chars().count() as f32
    };
    let lines = if body {
        wrap_measured(&value, rect.w, &width)
    } else {
        vec![value]
    };
    let base = rect.y
        + if header || button {
            rect.h * 0.5 + size * 0.3
        } else if body {
            size * 0.8
        } else {
            size * 0.75
        };
    for (i, line) in lines.iter().enumerate() {
        let mut x = rect.x + if button { (rect.w - width(line)) * 0.5 - k } else { 0.0 };
        let y = base + i as f32 * size * 1.35;
        for ch in line.chars() {
            let mut buf = [0; 4];
            let s: &str = ch.encode_utf8(&mut buf);
            let (dx, dy) = if body { (x, y) } else { (x.round(), y.round()) };
            draw_label(
                key,
                s,
                dx,
                dy,
                TextParams {
                    font: font.as_ref(),
                    font_size: px,
                    font_scale: scale,
                    color,
                    ..Default::default()
                },
            );
            x += width(s);
        }
    }
    true
}

pub(super) fn emoji_atlas_max() -> u16 {
    std::env::var("NEEDY_EMOJI_ATLAS")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .map(|v| v.clamp(256, EMOJI_ATLAS_SIZE as u16))
        .unwrap_or(EMOJI_ATLAS_MAX)
}

pub(super) fn halve_rgba(src: &Image) -> Image {
    let w = src.width as usize / 2;
    let h = src.height as usize / 2;
    let sw = src.width as usize;
    let mut bytes = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (mut sa, mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32, 0u32);
            for (dy, dx) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let i = (((y * 2 + dy) * sw + x * 2 + dx) * 4) as usize;
                let a = src.bytes[i + 3] as u32;
                sa += a;
                sr += src.bytes[i] as u32 * a;
                sg += src.bytes[i + 1] as u32 * a;
                sb += src.bytes[i + 2] as u32 * a;
            }
            let o = (y * w + x) * 4;
            if sa > 0 {
                bytes[o] = (sr / sa) as u8;
                bytes[o + 1] = (sg / sa) as u8;
                bytes[o + 2] = (sb / sa) as u8;
            }
            bytes[o + 3] = ((sa + 2) / 4) as u8;
        }
    }
    Image {
        bytes,
        width: w as u16,
        height: h as u16,
    }
}

pub(super) fn downscale_image_to_cap(mut img: Image, cap: u16) -> Image {
    while (img.width > cap || img.height > cap) && img.width % 2 == 0 && img.height % 2 == 0 {
        img = halve_rgba(&img);
    }
    img
}

pub(super) async fn ensure_emoji_tex() {
    if EMOJI_TEX.with(|t| t.borrow().is_some()) {
        return;
    }
    let Ok(img) = load_image(needy::assets::resolve(&format!("assets/scene/{EMOJI_PNG}"))).await else {
        return;
    };
    let (ow, oh) = (img.width, img.height);
    let img = downscale_image_to_cap(img, emoji_atlas_max());
    if std::env::var("NEEDY_TEX_LOG").is_ok() {
        eprintln!(
            "TEX emoji atlas {ow}x{oh} -> {}x{} ({:.1}MB)",
            img.width,
            img.height,
            img.width as f64 * img.height as f64 * 4.0 / 1048576.0
        );
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    EMOJI_TEX.with(|c| *c.borrow_mut() = Some(t));
}

const PANEL_GRACE_FRAMES: u16 = 600;

thread_local! {
    static FALLBACK_GRACE: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
    static PANEL_GRACE: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
    static PANEL_PRELOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
const PANEL_KEYS: [&str; 5] = ["jp", "latin", "zh", "ko", "caution9"];

#[cfg(not(target_os = "android"))]
pub(super) async fn preload_panel_fonts() {
    for key in ["caution9", "dinkie7"] {
        ensure_font(key).await;
    }
    PANEL_PRELOADED.set(true);
}

pub(super) fn panel_fonts_used() {
    PANEL_GRACE.set(PANEL_GRACE_FRAMES);
}

fn panel_fonts_warm() -> bool {
    let remaining = PANEL_GRACE.get();
    if remaining == 0 {
        return false;
    }
    PANEL_GRACE.set(remaining - 1);
    true
}

fn active_font(key: &str, primary: &str) -> bool {
    let pinned = matches!(key, "caution9" | "dinkie7");
    key == primary || (primary == "jp" && key == "latin") || (PANEL_PRELOADED.get() && pinned)
}

pub(super) fn retain_current_font() {
    if panel_fonts_warm() {
        return;
    }
    let keep = FONT_KEY.get();
    let fallback = FALLBACK_GRACE.get();
    FALLBACK_GRACE.set(fallback.saturating_sub(1));
    FONTS.with(|m| {
        m.borrow_mut()
            .retain(|k, _| (*k == "jp" && fallback > 0) || active_font(k, keep))
    });
    COVERAGE.with(|m| m.borrow_mut().retain(|k, _| *k == "jp" || active_font(k, keep)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nico_and_caution_share_metrics_in_both_load_orders() {
        for keys in [[NICO_FONT, "caution9"], ["caution9", NICO_FONT]] {
            COVERAGE.with(|m| m.borrow_mut().clear());
            for key in keys {
                assert!(coverage_has(key, 'Я'));
            }
            COVERAGE.with(|m| {
                assert_eq!(m.borrow().len(), 1);
                assert!(m.borrow()["caution9"].fixed.is_some());
            });
        }
    }

    #[test]
    fn manual_input_uses_pixelmplus_for_both_locales() {
        use needy::stream::Lang;
        for lang in [Lang::Ru, Lang::Jp] {
            for path in ["manual/text/0", "manual/text/1/1"] {
                assert_eq!(label_font_for_language(path, lang), Some("jp"));
            }
            assert_eq!(label_font_for_language("manual/caption", lang), None);
        }
        for ch in ['А', '界'] {
            assert!(coverage_has(MANUAL_FONT, ch));
        }
    }

    #[test]
    fn nico_russian_headlines_fit_their_visible_width() {
        use needy::{scene, stream::Lang, windows};

        let prefabs = scene::prefabs();
        let app = &windows::app_data()["Ideon_nico"];
        let bounds = scene::Rect {
            x: 0.,
            y: 0.,
            w: app.w,
            h: app.h,
        };
        let items = scene::window_layout_dyn(
            &prefabs,
            "Ideon_nico",
            "",
            bounds,
            &|_| None,
            &scene::Dyn {
                win_kind: Some(windows::WinKind::Compact),
                ..Default::default()
            },
        )
        .0;
        let views = scene::clip_views(&items);
        let expected = [270.0, 892.8, 442.8, 572.4, 403.2];
        let mut count = 0;
        for item in &items {
            let scene::Kind::Text { text, size, align, .. } = &item.kind else {
                continue;
            };
            let key = |lang, t: &str| text_font_key(label_font_for_language(&item.path, lang), t);
            if *size != 36.0 {
                assert_eq!(key(Lang::Ru, text), None);
                continue;
            }
            let id = format!("Ideon_nico_res{}", count + 1);
            let ru = scene::sys_text_lang(&id, Lang::Ru).unwrap();
            for lang in [Lang::Jp, Lang::Ko, Lang::Cn, Lang::En] {
                assert_eq!(key(lang, &ru), None);
            }
            assert_eq!(key(Lang::Ru, &ru), Some(NICO_FONT));
            assert_ne!(align & 16, 0);
            assert!(ru.chars().all(|ch| coverage_has(NICO_FONT, ch)));
            let clip = scene::clip_for(&views, &item.path).unwrap();
            assert!(item.rect.x >= clip.x);
            let visible = item.rect.w.min(clip.x + clip.w - item.rect.x);
            for px in [18, 36] {
                let width = COVERAGE.with(|m| m.borrow()[face_key(NICO_FONT)].width(&ru, px, 1.0));
                let scale = px as f32 / size;
                assert!((width - expected[count] * scale).abs() < 0.01, "{id}: {width}");
                assert!(width <= visible * scale, "{id}: {width}");
            }
            count += 1;
        }
        assert_eq!(count, expected.len());
    }

    #[test]
    fn successive_gaming_streams_reuse_glyph_metrics_across_scale_changes() {
        use needy::stream::{body, Lang};

        let comments = needy::master::kuso_comment();
        let captions = needy::master::ten_comment();
        let primary = font_key(Lang::Fr);
        FONT_KEY.set(primary);
        panel_fonts_used();
        assert!(coverage_has(primary, 'A'));
        assert!(coverage_has("latin", '—'));
        assert!(coverage_has("zh", 'A'));
        let storage = || {
            COVERAGE.with(|m| {
                let fonts = m.borrow();
                [primary, "latin"].map(|key| {
                    let font = &fonts[key];
                    (
                        font.advances.as_ptr(),
                        font.advances.capacity(),
                        font.calendar.capacity(),
                    )
                })
            })
        };
        let initial = storage();
        for (prefix, count) in [("Gamejikkyou3_", 35), ("Gamejikkyou4_", 47)] {
            let lines: Vec<_> = comments
                .0
                .iter()
                .chain(&captions.0)
                .filter(|row| row.id().starts_with(prefix))
                .map(|row| needy::scene::strip_rich(body(row, Lang::Fr)))
                .collect();
            assert_eq!(lines.len(), count);
            let measure = |size, dpi| {
                let mut widths = Vec::new();
                let mut used_latin = false;
                for line in &lines {
                    let normalized = needy::scene::normalize_spaces(line);
                    let runs = text_runs(&normalized, primary);
                    let mut width = 0.0;
                    for (key, run) in runs {
                        used_latin |= key == "latin";
                        COVERAGE.with(|m| {
                            let fonts = m.borrow();
                            let font = &fonts[key];
                            for ch in run.chars().filter(|ch| ch.is_alphabetic()) {
                                assert!(font.has(ch), "{key}: {ch}");
                            }
                            width += font.width(run, size, dpi);
                        });
                    }
                    assert!(width > 0.0);
                    widths.push(width);
                }
                assert_eq!(used_latin, prefix == "Gamejikkyou4_");
                widths
            };
            let original = measure(24, 1.0);
            for frame in 0..=PANEL_GRACE_FRAMES {
                retain_current_font();
                if frame % 20 == 0 {
                    assert_eq!(storage(), initial);
                    let size = 12 + frame / 20;
                    let dpi = 1.25;
                    let scaled = measure(size, dpi);
                    let ratio = (size as f32 * dpi).ceil() / dpi / 24.0;
                    for (width, base) in scaled.iter().zip(&original) {
                        assert!((width / base - ratio).abs() < 0.0001);
                    }
                }
            }
            assert_eq!(COVERAGE.with(|m| m.borrow().len()), 2);
            assert_eq!(measure(24, 1.0), original);
        }
    }

    #[test]
    fn gaming_comments_keep_primary_and_fallback_after_panel_expiry() {
        use needy::stream::{body, Lang};
        let comments = needy::master::kuso_comment();
        let captions = needy::master::ten_comment();
        for (lang, row, expected) in [
            (Lang::Fr, comments.find("Gamejikkyou4_Kuso013").unwrap(), "latin"),
            (Lang::Ru, captions.find("Gamejikkyou3_Chou003").unwrap(), "caution9"),
        ] {
            let key = font_key(lang);
            FONT_KEY.set(key);
            let line = body(row, lang);
            assert!(line.contains('—'));
            panel_fonts_used();
            for _ in 0..2 {
                for _ in 0..=PANEL_GRACE_FRAMES {
                    retain_current_font();
                }
                let runs = text_runs(line, key);
                assert!(runs.iter().any(|&(k, run)| k == expected && run.contains('—')));
                assert!(coverage_has(expected, '—'));
                retain_current_font();
                assert!(active_font(expected, key));
                assert!(COVERAGE.with(|m| m.borrow().contains_key(expected)));
            }
        }
        assert!(!COVERAGE.with(|m| m.borrow().contains_key("latin")));
    }

    #[test]
    fn panel_reopen_renews_font_grace_then_releases_unused_metrics() {
        let key = "ko";
        assert!(coverage_has(key, 'A'));
        panel_fonts_used();
        for _ in 0..PANEL_GRACE_FRAMES {
            retain_current_font();
        }
        panel_fonts_used();
        for _ in 0..PANEL_GRACE_FRAMES {
            retain_current_font();
        }
        assert!(COVERAGE.with(|m| m.borrow().contains_key(key)));
        retain_current_font();
        assert!(!COVERAGE.with(|m| m.borrow().contains_key(key)));
    }

    #[test]
    fn preloaded_panel_fonts_survive_idle_without_pinning_other_faces() {
        PANEL_PRELOADED.set(true);
        panel_fonts_used();
        for _ in 0..=PANEL_GRACE_FRAMES {
            retain_current_font();
        }
        for key in ["jp", "ko", "latin"] {
            assert!(!active_font(key, "zh"));
        }
        assert!(active_font("zh", "zh"));
        assert!(active_font("dinkie7", "zh"));
        assert!(active_font("caution9", "zh"));
        assert!(!active_font(NICO_FONT, "zh"));
        PANEL_PRELOADED.set(false);
    }

    #[test]
    fn panel_language_labels_have_visible_glyphs_in_the_selected_fonts() {
        use needy::scene;
        let prefabs = scene::prefabs();
        let panel = scene::PanelView {
            bgm: 60,
            se: 80,
            lang: 10,
            res: 2,
        };
        let bounds = scene::Rect {
            x: 0.0,
            y: 0.0,
            w: 680.0,
            h: 700.0,
        };
        let (items, _) = scene::window_layout_dyn(
            &prefabs,
            "ControlPanel",
            "",
            bounds,
            &|_| None,
            &scene::Dyn {
                panel: Some(&panel),
                ..Default::default()
            },
        );
        let mut count = 0;
        for item in &items {
            let scene::Kind::Text { text, .. } = &item.kind else {
                continue;
            };
            let Some(key) = label_font_key(&item.path) else {
                continue;
            };
            assert!(PANEL_KEYS.contains(&key));
            count += 1;
            assert!(!text.is_empty());
            for ch in text.chars().filter(|ch| !ch.is_whitespace()) {
                assert!(coverage_has(char_font_key(ch, key), ch), "{key}: {ch} in {text}");
            }
            if text == "한국어" {
                assert_eq!(key, "ko");
            }
        }
        assert_eq!(count, 11);
    }

    #[test]
    fn calendar_masks_preserve_advances_at_physical_sizes() {
        for key in ["jp", "zh", "ko", "latin"] {
            let bytes = read_asset(font_path(key)).unwrap();
            let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap();
            let coverage = FontCoverage::from_font(&font);
            let masks = &coverage.calendar;
            for ch in "0123456789? ▶▲"
                .chars()
                .chain(needy::daypass::BAKES.iter().flat_map(|s| s.chars()))
            {
                assert!(masks.contains_key(&ch));
            }
            assert!(masks.values().map(|g| g.alpha.len()).sum::<usize>() < 1024 * 1024);
            for (&ch, glyph) in masks {
                assert_eq!(glyph.alpha.len(), glyph.metrics.width * glyph.metrics.height);
                for dpi in [1.0, 1.25, 2.0, 3.5] {
                    for size in [28.0, 60.5, 90.0, 170.0, 246.8] {
                        let width = coverage.width(&ch.to_string(), size as u16, dpi);
                        let drawn = glyph.metrics.advance_width * calendar_scale(size, dpi);
                        assert!((width - drawn).abs() < 0.001, "{key} {ch} {width} {drawn}");
                    }
                }
            }
        }
    }

    #[test]
    fn compact_advances_match_fontdue_at_integer_sizes_and_fractional_dpi() {
        for key in ["jp", "zh", "ko", "latin"] {
            let bytes = read_asset(font_path(key)).unwrap();
            let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap();
            let coverage = FontCoverage::from_font(&font);
            let text: String = coverage
                .advances
                .iter()
                .map(|&(ch, _)| ch)
                .chain(['\0', '\u{10ffff}'])
                .collect();
            for dpi in [1.0, 1.25, 1.5, 2.0] {
                for size in [6, 7, 13, 24, 37, 64] {
                    let pixels = (size as f32 * dpi).ceil() as u16;
                    let mut expected = 0.0;
                    for ch in text.chars() {
                        expected += font.metrics(ch, pixels as f32).advance_width;
                    }
                    expected /= dpi;
                    assert_eq!(
                        coverage.width(&text, size, dpi).to_bits(),
                        expected.to_bits(),
                        "{key} {size} {dpi}"
                    );
                }
            }
            for ch in "AV ▶Ж漢한💙\u{10ffff}".chars() {
                for size in [6, 13, 24, 37] {
                    let (metrics, _) = font.rasterize(ch, size as f32);
                    assert_eq!(
                        coverage.width(&ch.to_string(), size, 1.0),
                        metrics.advance_width,
                        "{key} {ch} {size}"
                    );
                }
            }
        }
    }
}

#[path = "fonts/panel.rs"]
mod panel;
pub(super) use panel::panel_text;

#[path = "fonts/shell.rs"]
mod shell;
pub(super) use shell::shell_text;
