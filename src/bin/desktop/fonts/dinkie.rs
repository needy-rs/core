use super::*;

const SIDE: usize = 256;

struct Glyph {
    source: Rect,
    metrics: fontdue::Metrics,
}

pub(super) struct Atlas {
    glyphs: HashMap<char, Glyph>,
    rgba: Vec<u8>,
    texture: Option<Texture2D>,
    px: f32,
}

impl Atlas {
    pub(super) fn new(key: &str, font: &fontdue::Font) -> Option<Self> {
        let px = match key {
            "caution9" => 10.0,
            "dinkie7" => 8.0,
            _ => return None,
        };
        let mut glyphs = HashMap::new();
        let mut rgba = vec![0; SIDE * SIDE * 4];
        let (mut x, mut y, mut row) = (1, 1, 0);
        for ch in (' '..='~').chain('А'..='я').chain("Ёё—–…«»№ “”‘’•×♥★☆♪".chars()) {
            if !font.chars().contains_key(&ch) {
                continue;
            }
            let (metrics, alpha) = font.rasterize(ch, px);
            let (w, h) = (metrics.width, metrics.height);
            if x + w >= SIDE {
                x = 1;
                y += row + 2;
                row = 0;
            }
            if x + w >= SIDE || y + h >= SIDE {
                return None;
            }
            for (i, a) in alpha.into_iter().enumerate() {
                let offset = ((y + i / w) * SIDE + x + i % w) * 4;
                rgba[offset..offset + 4].copy_from_slice(&[255, 255, 255, a]);
            }
            let source = Rect::new(x as f32, y as f32, w as f32, h as f32);
            glyphs.insert(ch, Glyph { source, metrics });
            row = row.max(h);
            x += w + 2;
        }
        Some(Self {
            glyphs,
            rgba,
            texture: None,
            px,
        })
    }

    fn layout(&self, value: &str, scale: f32, mut emit: impl FnMut(Rect, Rect)) -> Option<f32> {
        if !value.chars().all(|ch| self.glyphs.contains_key(&ch)) {
            return None;
        }
        let mut x = 0.0;
        for ch in value.chars() {
            let glyph = &self.glyphs[&ch];
            let m = &glyph.metrics;
            if m.width > 0 && m.height > 0 {
                emit(
                    glyph.source,
                    Rect::new(
                        x + m.xmin as f32 * scale,
                        -(m.height as f32 + m.ymin as f32) * scale,
                        m.width as f32 * scale,
                        m.height as f32 * scale,
                    ),
                );
            }
            x += m.advance_width * scale;
        }
        Some(x)
    }
}

pub(super) fn render(
    key: &'static str,
    value: &str,
    size: u16,
    scale: f32,
    draw: Option<(f32, f32, Color)>,
) -> Option<f32> {
    if !matches!(key, "caution9" | "dinkie7") {
        return None;
    }
    coverage_has(key, ' ');
    COVERAGE.with(|fonts| {
        let mut fonts = fonts.borrow_mut();
        let atlas = fonts.get_mut(key)?.fixed.as_mut()?;
        let dpi = screen_dpi_scale();
        let scale = scale * (size as f32 * dpi).ceil() / dpi / atlas.px;
        let Some((x, y, color)) = draw else {
            return atlas.layout(value, scale, |_, _| {});
        };
        if atlas.texture.is_none() {
            let tex = Texture2D::from_rgba8(SIDE as u16, SIDE as u16, &atlas.rgba);
            tex.set_filter(FilterMode::Nearest);
            atlas.texture = Some(tex);
            atlas.rgba = Vec::new();
        }
        let tex = atlas.texture.as_ref()?;
        atlas.layout(value, scale, |source, dest| {
            draw_texture_ex(
                tex,
                x + dest.x,
                y + dest.y,
                color,
                DrawTextureParams {
                    source: Some(source),
                    dest_size: Some(vec2(dest.w, dest.h)),
                    ..Default::default()
                },
            );
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_masks_and_shortcut_positions_survive_mixed_sizes() {
        for key in ["caution9", "dinkie7"] {
            let bytes = read_asset(font_path(key)).unwrap();
            let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap();
            let atlas = Atlas::new(key, &font).unwrap();
            let coverage = FontCoverage::from_font(&font);
            assert_eq!(atlas.rgba.len(), 256 * 256 * 4);
            for ch in (' '..='~').chain('А'..='я').chain(['Ё', 'ё']) {
                let r = atlas.glyphs[&ch].source;
                let (_, alpha) = font.rasterize(ch, atlas.px);
                for (i, a) in alpha.into_iter().enumerate() {
                    let offset = (r.y as usize + i / r.w as usize) * SIDE + r.x as usize + i % r.w as usize;
                    assert_eq!(atlas.rgba[4 * offset + 3], a, "{key} {ch}");
                }
            }
            let shortcuts = || {
                let mut quads = Vec::new();
                atlas
                    .layout("Стрим Досуг Сон Интернет Прогулка", 2.0, |s, d| quads.push((s, d)))
                    .unwrap();
                quads
            };
            let initial = shortcuts();
            for size in 6..=96 {
                for dpi in [1.0_f32, 1.25, 2.75] {
                    let scale = (size as f32 * dpi).ceil() / dpi / atlas.px;
                    let line = "Ёжик 123 ABC ёжик";
                    let width = atlas.layout(line, scale, |_, _| {}).unwrap();
                    assert!((width - coverage.width(line, size, dpi)).abs() < 0.001);
                }
            }
            assert!(atlas.layout("Стрим\u{10ffff}", 1.0, |_, _| panic!()).is_none());
            assert_eq!(initial, shortcuts());
        }
    }
}
