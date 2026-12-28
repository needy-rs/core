use super::*;

pub(crate) fn shell_text(path: &str, value: &str, rect: Rect, k: f32, color: Color) -> bool {
    use needy::stream::Lang;
    let lang = needy::settings::current_lang();
    if !matches!(lang, Lang::Ru | Lang::En) {
        return false;
    }
    let shortcut = path.contains("/ShortCutParent/") && path.ends_with("/Text (TMP)");
    let task = path.contains("/TaskBarParent/") && path.ends_with("/Title");
    let menu = path.contains("/StartMenu/") && path.ends_with("/ButtonText");
    let button = path.ends_with("/StartButton/Text (TMP)") || path.ends_with("/DayButton/Text (TMP)");
    if !(shortcut || task || menu || button) {
        return false;
    }
    let key = if lang == Lang::En && !shortcut {
        "jp"
    } else {
        "caution9"
    };
    let px = 10;
    let Some(font) = FONTS.with(|m| m.borrow().get(key).cloned()) else {
        return false;
    };
    let scale = 2.0 * k;
    let width = label_width(key, value, &font, px, scale);
    if width > rect.w {
        return false;
    }
    let x = if task || menu {
        rect.x
    } else {
        rect.x + (rect.w - width) * 0.5
    };
    let y = rect.y + rect.h * 0.5 + if shortcut { 3.0 } else { 6.0 } * k;
    let x = if shortcut { (x - k).round() } else { x.round() };
    draw_label(
        key,
        value,
        x,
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
