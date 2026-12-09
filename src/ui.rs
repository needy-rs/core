
pub type Rect = (f32, f32, f32, f32);

pub fn inside(r: Rect, mx: f32, my: f32) -> bool {
    mx >= r.0 && mx <= r.0 + r.2 && my >= r.1 && my <= r.1 + r.3
}


pub fn blocked(blockers: &[Rect], mx: f32, my: f32) -> bool {
    blockers.iter().any(|r| inside(*r, mx, my))
}


pub fn wrap(text: &str, max_chars: usize) -> Vec<String> {
    let mut out = vec![];
    for para in text.lines() {
        let mut line = String::new();
        for w in para.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > max_chars {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    out
}


fn is_wide(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F       
        | 0x2E80..=0x303F     
        | 0x3040..=0x30FF     
        | 0x3130..=0x318F     
        | 0x3400..=0x4DBF     
        | 0x4E00..=0x9FFF     
        | 0xA960..=0xA97F     
        | 0xAC00..=0xD7AF     
        | 0xF900..=0xFAFF     
        | 0xFE30..=0xFE4F     
        | 0xFF00..=0xFF60     
        | 0xFFE0..=0xFFE6     
        | 0x1F300..=0x1FAFF   
        | 0x20000..=0x3FFFD   
    )
}


pub fn char_w(c: char) -> f32 {
    if is_wide(c) { 1.0 } else { 0.58 }
}


pub fn text_width(s: &str, size: f32) -> f32 {
    s.chars().map(char_w).sum::<f32>() * size
}


/// Верх блока строк внутри ректа текста.
///
/// `row`: 0 — верх (valign 256), 1 — середина (512), 2 — низ (1024/2048).
/// Повторяет раскладку `Kind::Text` в `desktop`: блок `lines * line_h`
/// выравнивается внутри ректа, поэтому для мультистрочного комментария
/// с ректом во весь слот верх блока совпадает с верхом слота.
pub fn text_block_top(rect_y: f32, rect_h: f32, line_h: f32, lines: usize, row: i32) -> f32 {
    if rect_h <= 1.0 {
        rect_y
    } else {
        let total = lines as f32 * line_h;
        match row {
            0 => rect_y,
            1 => rect_y + (rect_h - total) / 2.0,
            _ => rect_y + rect_h - total,
        }
    }
}

pub fn wrap_px(text: &str, max_px: f32, size: f32) -> Vec<String> {
    let mut out = vec![];
    for para in text.lines() {
        
        let before = out.len();
        let mut line = String::new();
        let mut w = 0.0;
        for c in para.chars() {
            let cw = char_w(c) * size;
            if w + cw > max_px && !line.is_empty() {
                
                if let Some(i) = line.rfind(' ').filter(|_| c != ' ') {
                    let rest = line.split_off(i + 1);
                    out.push(line.trim_end().to_string());
                    line = rest;
                    w = text_width(&line, size);
                } else {
                    out.push(std::mem::take(&mut line));
                    w = 0.0;
                }
            }
            if line.is_empty() && c == ' ' {
                continue;
            }
            line.push(c);
            w += cw;
        }
        if !line.is_empty() {
            out.push(line);
        }
        if out.len() == before {
            out.push(String::new());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_px_keeps_blank_lines() {
        assert_eq!(wrap_px("a\n\n\nb", 100.0, 10.0), vec!["a", "", "", "b"]);
    }

    #[test]
    fn wrap_px_cuts_japanese_and_keeps_words() {
        let jp = "あ".repeat(30);
        let lines = wrap_px(&jp, 100.0, 10.0);
        assert!(lines.iter().all(|l| text_width(l, 10.0) <= 100.0), "{lines:?}");
        assert_eq!(lines.concat(), jp);
        let en = wrap_px("hello brave new world", 80.0, 10.0);
        assert!(en.iter().all(|l| text_width(l, 10.0) <= 80.0) && en.len() >= 2, "{en:?}");
        assert!(en.iter().all(|l| !l.starts_with(' ') && !l.ends_with(' ')));
    }


    #[test]
    fn char_width_splits_wide_and_narrow_scripts() {
        
        for c in ['あ', 'ア', '漢', '한', 'Ａ', '😀'] {
            assert_eq!(char_w(c), 1.0, "{c:?}");
        }
        for c in ['A', 'z', 'с', 'Я', 'é', ' ', '…'] {
            assert_eq!(char_w(c), 0.58, "{c:?}");
        }
        
        assert_eq!(crate::live::slot_height("с каких небес лол", false), 30.0);
    }

    #[test]
    fn upper_window_blocks_clicks_beneath() {
        let upper = [(430.0, 60.0, 300.0, 380.0)];
        assert!(blocked(&upper, 500.0, 200.0), "кнопка под окном Dinder не нажимается");
        assert!(blocked(&upper, 430.0, 60.0) && blocked(&upper, 730.0, 440.0), "границы включены");
        assert!(!blocked(&upper, 800.0, 200.0), "справа от окна — клик проходит");
        assert!(!blocked(&[], 500.0, 200.0));
        
        let two = [(0.0, 0.0, 10.0, 10.0), (100.0, 100.0, 50.0, 50.0)];
        assert!(blocked(&two, 120.0, 120.0) && !blocked(&two, 50.0, 50.0));
    }

    #[test]
    fn wraps_long_paragraphs() {
        let t = "This is Saito from XY Creations. As per our last phone call, your rent is still outstanding";
        let w = wrap(t, 40);
        assert!(w.iter().all(|l| l.chars().count() <= 40), "{w:?}");
        assert_eq!(w.join(" "), t);
        assert_eq!(wrap("a\n\nb", 10), vec!["a", "b"]);
        assert_eq!(wrap("supercalifragilistic", 5), vec!["supercalifragilistic"]);
    }
}
