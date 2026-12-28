use super::super::{calendar, fonts};
use macroquad::prelude::*;
use needy::stream::Lang;

pub(super) fn label(value: &str, x: f32, baseline: f32, size: f32, small: bool, color: Color) -> bool {
    if !matches!(needy::settings::current_lang(), Lang::Ru | Lang::En)
        || !value
            .chars()
            .all(|c| c.is_ascii_graphic() || c == ' ' || ('А'..='я').contains(&c) || matches!(c, 'ё' | 'Ё'))
    {
        return false;
    }
    let (key, px) = if small { ("dinkie7", 8) } else { ("caution9", 10) };
    let Some(font) = fonts::caution_font(key, value) else {
        return false;
    };
    fonts::draw_label(
        key,
        value,
        x.round(),
        baseline.round(),
        TextParams {
            font: font.as_ref(),
            font_size: px,
            font_scale: size / px as f32,
            color,
            ..Default::default()
        },
    );
    true
}

fn digits(path: &str, value: &str, rect: Rect, size: f32) -> Option<(f32, f32)> {
    let half = value.chars().count() as f32 * size * 0.5;
    let center = if path.ends_with("/Follower/Moji/Value") || path.ends_with("/Moji/MaxStatus") {
        rect.x + half
    } else if path.ends_with("/Moji/Value") {
        rect.x + rect.w - half
    } else {
        return None;
    };
    let baseline = if path.ends_with("/Follower/Moji/Value") {
        rect.y + rect.h + size * 0.4
    } else {
        (rect.y + rect.h).floor() + 0.25
    };
    Some((center, baseline))
}

pub(super) fn status(path: &str, value: &str, rect: Rect, size: f32, color: Color) -> bool {
    if path.ends_with("/Moji/Label") {
        return label(value, rect.x, rect.y + size * 0.75, size, true, color);
    }
    let Some((center, baseline)) = digits(path, value, rect, size) else {
        return false;
    };
    calendar::draw_digits(value, center, baseline, size, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follower_count_overflows_to_the_right_at_full_size() {
        let rect = Rect::new(677.0, 48.8125, 36.0, 12.0);
        let path = "/Follower/Moji/Value";
        assert_eq!(digits(path, "1001", rect, 20.0).unwrap().0, 717.0);
        assert_eq!(digits(path, "1000000", rect, 20.0).unwrap().0, 747.0);
    }

    #[test]
    fn status_rows_share_the_same_pixel_phase() {
        for (bottom, expected) in [(96.4375, 96.25), (132.0625, 132.25), (167.6875, 167.25)] {
            let rect = Rect::new(678.0, bottom - 12.0, 36.0, 12.0);
            assert_eq!(digits("/Stress/Moji/Value", "15", rect, 12.0).unwrap().1, expected);
        }
    }

    #[test]
    fn status_values_end_where_the_maximum_starts() {
        let rect = Rect::new(677.0, 84.4375, 36.0, 12.0);
        for value in ["1", "15", "100"] {
            let (center, _) = digits("/Stress/Moji/Value", value, rect, 12.0).unwrap();
            assert_eq!(center + value.len() as f32 * 6.0, 713.0);
        }
        let max = Rect::new(713.0, 88.4375, 48.0, 8.0);
        assert_eq!(digits("/Stress/Moji/MaxStatus", "/100", max, 8.0).unwrap().0, 729.0);
        assert!(digits("/Stress/Moji/Label", "Stress", rect, 8.0).is_none());
    }
}
