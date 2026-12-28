use super::*;

pub(crate) fn panel_text(path: &str, value: &str, rect: Rect, k: f32, color: Color) -> bool {
    let title = path.ends_with("/Header/Title");
    if title && needy::scene::sys_text("Start_Menu_Config").as_deref() != Some(value) {
        return false;
    }
    let language = path.contains("/langRoot/");
    if !language && needy::settings::current_lang() != needy::stream::Lang::Ru {
        return false;
    }
    let number = path.ends_with("Value");
    let button = path.contains("/ButtonRoot/");
    let key = "caution9";
    let px = 10;
    if language && !value.chars().all(|ch| coverage_has(key, ch)) {
        return false;
    }
    let Some(font) = FONTS.with(|m| m.borrow().get(key).cloned()) else {
        return false;
    };
    let scale = k * if number { 4.0 } else { 2.0 };
    let value = value.trim_end_matches("\\n").trim();
    let width = label_width(key, value, &font, px, scale);
    let dx = if button {
        (rect.w - width) * 0.5 - k
    } else if language {
        if path.contains("/Japanese/") {
            -10.0 * k
        } else {
            -6.0 * k
        }
    } else if path.contains("/ResRoot/") {
        if path.ends_with("/equal/Label") {
            14.0 * k
        } else if path.ends_with("/window/Label") {
            10.0 * k
        } else {
            6.0 * k
        }
    } else {
        -2.0 * k
    };
    let x = rect.x + dx;
    let baseline = if number {
        12.0
    } else if path.ends_with("/WindowSize/LanguageText") {
        0.0
    } else if path.ends_with("Text") {
        2.0
    } else {
        6.0
    };
    let y = rect.y + rect.h * 0.5 + k * baseline;
    let color = Color::new(77.0 / 255.0, 34.0 / 255.0, 205.0 / 255.0, color.a);
    draw_label(
        key,
        value,
        x.round(),
        y.round(),
        TextParams {
            font: Some(&font),
            font_size: px,
            font_scale: scale,
            color,
            ..Default::default()
        },
    );
    true
}
