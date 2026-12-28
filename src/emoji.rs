use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Sprite {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Default)]
pub struct EmojiMap {
    by_key: HashMap<String, Sprite>,

    by_norm: HashMap<String, Sprite>,
    max_len: usize,
    exact: EmojiTrie,
    normalized: EmojiTrie,
}

#[derive(Debug, Default)]
struct EmojiTrie {
    nodes: Vec<EmojiNode>,
}

#[derive(Debug, Default)]
struct EmojiNode {
    children: HashMap<char, usize>,
    sprite: Option<Sprite>,
}

impl EmojiTrie {
    fn from_keys(keys: &HashMap<String, Sprite>) -> Self {
        let mut trie = Self {
            nodes: vec![EmojiNode::default()],
        };
        for (key, sprite) in keys {
            let chars: Option<Vec<char>> = if key.is_empty() {
                Some(vec![])
            } else {
                key.split('-')
                    .map(|cp| {
                        let ch = char::from_u32(u32::from_str_radix(cp, 16).ok()?)?;
                        (format!("{:04x}", ch as u32) == cp).then_some(ch)
                    })
                    .collect()
            };
            let Some(chars) = chars else { continue };
            let mut node = 0;
            for ch in chars {
                node = if let Some(&next) = trie.nodes[node].children.get(&ch) {
                    next
                } else {
                    let next = trie.nodes.len();
                    trie.nodes.push(EmojiNode::default());
                    trie.nodes[node].children.insert(ch, next);
                    next
                };
            }
            trie.nodes[node].sprite = Some(*sprite);
        }
        trie
    }

    fn step(&self, node: Option<usize>, ch: char) -> Option<usize> {
        self.nodes.get(node?)?.children.get(&ch).copied()
    }

    fn sprite(&self, node: Option<usize>) -> Option<Sprite> {
        self.nodes.get(node?)?.sprite
    }
}

impl EmojiMap {
    pub fn from_json(json: &str) -> Self {
        let raw: HashMap<String, Sprite> = serde_json::from_str(json).unwrap_or_default();
        let mut map = Self::default();

        let mut rows: Vec<(String, Sprite)> = raw.into_iter().collect();
        rows.sort_by(|a, b| canonical_key(&a.0).cmp(&canonical_key(&b.0)));
        for (name, sprite) in rows {
            map.insert(name, sprite);
        }
        map.exact = EmojiTrie::from_keys(&map.by_key);
        map.normalized = EmojiTrie::from_keys(&map.by_norm);
        map
    }

    fn insert(&mut self, name: String, sprite: Sprite) {
        let key = canonical_key(&name);
        if key.is_empty() {
            return;
        }
        let len = key.split('-').count();
        self.max_len = self.max_len.max(len);
        let norm = normalize_key(&key);
        self.by_norm.entry(norm).or_insert(sprite);
        self.by_key.entry(key).or_insert(sprite);
    }

    pub fn get(&self, key: &str) -> Option<Sprite> {
        self.get_codepoints(key)
    }

    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    fn get_codepoints(&self, raw: &str) -> Option<Sprite> {
        let (mut exact, mut normalized) = (Some(0), Some(0));
        for ch in raw.chars() {
            exact = self.exact.step(exact, ch);
            if !matches!(ch, '\u{fe0e}' | '\u{fe0f}') {
                normalized = self.normalized.step(normalized, ch);
            }
            if exact.is_none() && normalized.is_none() {
                return None;
            }
        }
        self.exact.sprite(exact).or_else(|| self.normalized.sprite(normalized))
    }

    fn longest(&self, raw: &str) -> Option<(usize, Sprite)> {
        let (mut exact, mut normalized) = (Some(0), Some(0));
        let mut found = None;
        for (offset, ch) in raw.char_indices().take(self.max_len) {
            exact = self.exact.step(exact, ch);
            if !matches!(ch, '\u{fe0e}' | '\u{fe0f}') {
                normalized = self.normalized.step(normalized, ch);
            }
            if exact.is_none() && normalized.is_none() {
                break;
            }
            if let Some(sprite) = self.exact.sprite(exact).or_else(|| self.normalized.sprite(normalized)) {
                found = Some((offset + ch.len_utf8(), sprite));
            }
        }
        found
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment<'a> {
    Text(&'a str),
    Emoji { text: &'a str, sprite: Sprite },
}

pub fn map() -> &'static EmojiMap {
    static MAP: OnceLock<EmojiMap> = OnceLock::new();
    MAP.get_or_init(|| EmojiMap::from_json(include_str!(concat!(env!("OUT_DIR"), "/data/emoji.json"))))
}

pub fn segments<'a>(text: &'a str, map: &EmojiMap) -> Vec<Segment<'a>> {
    let mut out = Vec::new();
    let mut text_start = 0;
    let mut i = 0;
    while i < text.len() {
        if let Some((len, sprite)) = map.longest(&text[i..]) {
            let start = i;
            let end = i + len;
            if start > text_start {
                out.push(Segment::Text(&text[text_start..start]));
            }
            out.push(Segment::Emoji {
                text: &text[start..end],
                sprite,
            });
            text_start = end;
            i = end;
        } else {
            i += text[i..].chars().next().unwrap().len_utf8();
        }
    }
    if text_start < text.len() {
        out.push(Segment::Text(&text[text_start..]));
    }
    out
}

pub fn wrap_text(text: &str, max_w: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.lines() {
        if para.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut line = String::new();
        let mut line_w = 0.0f32;
        for seg in segments(para, map()) {
            match seg {
                Segment::Text(s) => {
                    for c in s.chars() {
                        let mut buf = [0u8; 4];
                        push_unit(
                            &mut out,
                            &mut line,
                            &mut line_w,
                            c.encode_utf8(&mut buf),
                            max_w,
                            measure,
                            c == ' ',
                        );
                    }
                }
                Segment::Emoji { text: e, .. } => {
                    push_unit(&mut out, &mut line, &mut line_w, e, max_w, measure, false);
                }
            }
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    out
}

fn push_unit(
    out: &mut Vec<String>,
    line: &mut String,
    line_w: &mut f32,
    unit: &str,
    max_w: f32,
    measure: &dyn Fn(&str) -> f32,
    is_space: bool,
) {
    let cw = measure(unit);
    while !line.is_empty() && *line_w + cw > max_w {
        if is_space {
            out.push(line.trim_end_matches(' ').to_string());
            line.clear();
            *line_w = 0.0;
            return;
        }
        if let Some(i) = line.rfind(' ') {
            let rest = line.split_off(i + 1);
            out.push(line.trim_end().to_string());
            *line = rest;
            *line_w = measure(line);
        } else {
            out.push(std::mem::take(line));
            *line_w = 0.0;
        }
    }
    if line.is_empty() && is_space {
        return;
    }
    line.push_str(unit);
    *line_w += cw;
}

fn canonical_key(name: &str) -> String {
    name.trim().trim_matches(|c| c == '"' || c == '\'').to_ascii_lowercase()
}

fn normalize_key(key: &str) -> String {
    key.split('-')
        .filter(|cp| *cp != "fe0f" && *cp != "fe0e")
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference_get(map: &EmojiMap, raw: &str) -> Option<Sprite> {
        let key = raw
            .chars()
            .map(|ch| format!("{:04x}", ch as u32))
            .collect::<Vec<_>>()
            .join("-");
        map.by_key
            .get(&key)
            .or_else(|| map.by_norm.get(&normalize_key(&key)))
            .copied()
    }

    fn reference_segments<'a>(text: &'a str, map: &EmojiMap) -> Vec<Segment<'a>> {
        let chars: Vec<_> = text.char_indices().collect();
        let mut out = vec![];
        let mut text_start = 0;
        let mut i = 0;
        while i < chars.len() {
            let found = (1..=map.max_len.min(chars.len() - i)).rev().find_map(|n| {
                let end = chars.get(i + n).map_or(text.len(), |&(offset, _)| offset);
                reference_get(map, &text[chars[i].0..end]).map(|sprite| (n, end, sprite))
            });
            if let Some((n, end, sprite)) = found {
                let start = chars[i].0;
                if start > text_start {
                    out.push(Segment::Text(&text[text_start..start]));
                }
                out.push(Segment::Emoji {
                    text: &text[start..end],
                    sprite,
                });
                text_start = end;
                i += n;
            } else {
                i += 1;
            }
        }
        if text_start < text.len() {
            out.push(Segment::Text(&text[text_start..]));
        }
        out
    }

    #[test]
    fn trie_matches_reference_for_exported_keys_and_variations() {
        let map = map();
        for key in map.by_key.keys() {
            let raw: Option<String> = key
                .split('-')
                .map(|cp| char::from_u32(u32::from_str_radix(cp, 16).ok()?))
                .collect();
            let Some(raw) = raw else { continue };
            let stripped: String = raw
                .chars()
                .filter(|ch| !matches!(ch, '\u{fe0e}' | '\u{fe0f}'))
                .collect();
            for text in [
                raw.clone(),
                stripped,
                format!("\u{fe0e}{raw}\u{fe0f}\u{fe0f}"),
                format!("x{raw}\u{200d}\u{10ffff}💙!"),
            ] {
                assert_eq!(map.get(&text), reference_get(map, &text), "{key}: {text:?}");
                assert_eq!(segments(&text, map), reference_segments(&text, map), "{key}: {text:?}");
            }
        }
    }

    #[test]
    fn trie_preserves_exact_priority_unknown_sequences_and_length_limit() {
        let map = EmojiMap::from_json(
            r#"{
            "2764": {"x":1,"y":0,"w":1,"h":1},
            "2764-fe0f": {"x":2,"y":0,"w":1,"h":1},
            "fe0e": {"x":3,"y":0,"w":1,"h":1},
            "1f468-200d-1f469": {"x":4,"y":0,"w":1,"h":1},
            "00002764": {"x":5,"y":0,"w":1,"h":1}
        }"#,
        );
        assert_eq!(map.get("❤").unwrap().x, 1.0);
        assert_eq!(map.get("❤️").unwrap().x, 2.0);
        for text in [
            "",
            "plain Ж漢",
            "❤\u{fe0e}\u{fe0f}\u{fe0e}",
            "\u{fe0f}\u{fe0e}",
            "👨‍👩‍👧",
            "❤\u{200d}\u{10ffff}",
        ] {
            assert_eq!(map.get(text), reference_get(&map, text), "{text:?}");
            assert_eq!(segments(text, &map), reference_segments(text, &map), "{text:?}");
        }
        let empty = EmojiMap::default();
        assert_eq!(segments("❤", &empty), vec![Segment::Text("❤")]);
        assert_eq!(empty.get(""), None);
    }

    fn sample() -> EmojiMap {
        EmojiMap::from_json(
            r#"{
                "1f499": {"x": 10, "y": 20, "w": 64, "h": 64},
                "1f511": {"x": 30, "y": 40, "w": 64, "h": 64},
                "2764-fe0f": {"x": 50, "y": 60, "w": 64, "h": 64},
                "1f468-200d-1f469-200d-1f467": {"x": 70, "y": 80, "w": 64, "h": 64},
                "1f3c3-200d-2640-fe0f": {"x": 90, "y": 100, "w": 64, "h": 64}
            }"#,
        )
    }

    #[test]
    fn json_mapping_reads_sprite_rects() {
        let map = sample();
        assert_eq!(map.len(), 5);
        assert_eq!(
            map.get("💙"),
            Some(Sprite {
                x: 10.0,
                y: 20.0,
                w: 64.0,
                h: 64.0
            })
        );
        assert_eq!(
            map.get("🔑"),
            Some(Sprite {
                x: 30.0,
                y: 40.0,
                w: 64.0,
                h: 64.0
            })
        );
    }

    #[test]
    fn variation_selectors_are_optional() {
        let map = sample();
        assert_eq!(map.get("❤"), map.get("❤️"), "без fe0f должен находиться вариант с fe0f");
        assert_eq!(
            map.get("🏃‍♀"),
            map.get("🏃‍♀️"),
            "fe0f необязателен и в ZWJ-последовательности"
        );
        assert_eq!(map.get("💙️"), map.get("💙"), "лишний fe0f не мешает базовому эмодзи");
    }

    #[test]
    fn segments_keep_plain_text_and_emoji() {
        let map = sample();
        let got = segments("💙 амэ 💙 🔑", &map);
        assert_eq!(
            got,
            vec![
                Segment::Emoji {
                    text: "💙",
                    sprite: Sprite {
                        x: 10.0,
                        y: 20.0,
                        w: 64.0,
                        h: 64.0
                    }
                },
                Segment::Text(" амэ "),
                Segment::Emoji {
                    text: "💙",
                    sprite: Sprite {
                        x: 10.0,
                        y: 20.0,
                        w: 64.0,
                        h: 64.0
                    }
                },
                Segment::Text(" "),
                Segment::Emoji {
                    text: "🔑",
                    sprite: Sprite {
                        x: 30.0,
                        y: 40.0,
                        w: 64.0,
                        h: 64.0
                    }
                },
            ]
        );
    }

    #[test]
    fn longest_zwj_match_wins() {
        let map = sample();
        let got = segments("👨‍👩‍👧!", &map);
        assert_eq!(
            got,
            vec![
                Segment::Emoji {
                    text: "👨‍👩‍👧",
                    sprite: Sprite {
                        x: 70.0,
                        y: 80.0,
                        w: 64.0,
                        h: 64.0
                    },
                },
                Segment::Text("!"),
            ]
        );
    }

    #[test]
    fn plain_base_emoji_matches_longer_key() {
        let map = sample();
        assert_eq!(
            segments("❤x", &map),
            vec![
                Segment::Emoji {
                    text: "❤",
                    sprite: Sprite {
                        x: 50.0,
                        y: 60.0,
                        w: 64.0,
                        h: 64.0
                    }
                },
                Segment::Text("x"),
            ]
        );
    }

    #[test]
    fn wrapping_breaks_at_overflowing_space_after_exact_fit() {
        let measure = |s: &str| s.chars().count() as f32;
        assert_eq!(wrap_text("a b c", 3.0, &measure), ["a b", "c"]);
    }

    #[test]
    fn wrapping_rechecks_wide_emoji_after_word_break() {
        let measure = |s: &str| if s == "💙" { 4.0 } else { s.chars().count() as f32 };
        assert_eq!(wrap_text("a bb💙", 5.0, &measure), ["a", "bb", "💙"]);
    }

    #[test]
    fn wrapping_counts_emoji_as_one_unit() {
        let map = sample();
        let measure = |s: &str| match map.get(s) {
            Some(_) => 10.0,
            None => s.chars().count() as f32 * 5.0,
        };
        let lines = wrap_text("💙💙💙", 20.0, &measure);
        assert_eq!(lines, vec!["💙💙", "💙"]);
    }

    #[test]
    fn bundled_map_has_real_emoji() {
        let map = map();
        assert!(map.get("💙").is_some(), "нет 1f499 в data/emoji.json");
        assert!(map.get("🔑").is_some(), "нет 1f511 в data/emoji.json");
        let emoji = segments("💙 амэ 💙 🔑", map)
            .iter()
            .filter(|s| matches!(s, Segment::Emoji { .. }))
            .count();
        assert_eq!(emoji, 3, "два сердца и ключ должны стать спрайтами");
    }
}
