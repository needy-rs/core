use crate::master::Table;
use crate::postfx::Ease;
use crate::stream::{body, Lang};

const SEARCH_STEP_MS: u64 = 120;
const SEARCH_OFFSETS: [(f32, f32); 5] = [(4.0, -4.0), (-4.0, 4.0), (4.0, 4.0), (-4.0, -4.0), (0.0, 0.0)];
pub const SEARCH_MS: u64 = SEARCH_STEP_MS * SEARCH_OFFSETS.len() as u64;
const SCALE_MS: u64 = 600;
const FADE_MS: u64 = 1000;

pub fn search_offset(ms: u64) -> Option<(f32, f32)> {
    (ms < SEARCH_MS).then(|| SEARCH_OFFSETS[(ms / SEARCH_STEP_MS) as usize])
}

pub fn result_scale_alpha(ms: u64) -> (f32, f32) {
    let age = ms.saturating_sub(SEARCH_MS);
    let scale = Ease::OutQuad.eval(age as f32 / SCALE_MS as f32);
    let alpha = Ease::OutQuad.eval(age.saturating_sub(SCALE_MS) as f32 / FADE_MS as f32);
    (scale, alpha)
}

pub fn random_line(t: &Table, lang: Lang, ty: &str, jouken: &str, roll: &mut dyn FnMut(u32) -> u32) -> String {
    let pool: Vec<_> =
        t.0.iter()
            .filter(|r| r.str("Type") == ty && r.str("Jouken") == jouken)
            .collect();
    if pool.is_empty() {
        return String::new();
    }
    body(pool[roll(pool.len() as u32) as usize % pool.len()], lang).to_string()
}

pub fn ordered_line(t: &Table, lang: Lang, order: usize, ty: &str, jouken: &str) -> String {
    t.0.iter()
        .filter(|r| r.str("Type") == ty && r.str("Jouken") == jouken)
        .nth(order)
        .map(|r| body(r, lang).to_string())
        .unwrap_or_default()
}

pub fn follower_rank(followers: i32) -> &'static str {
    if followers < 10_000 {
        "small"
    } else if followers < 100_000 {
        "middle"
    } else {
        "large"
    }
}

pub fn content_count(followers: i32) -> usize {
    ((followers.max(1) as f32).log10() as i32 - 4).max(1) as usize
}

pub struct EgosaCtx<'a> {
    pub followers: i32,
    pub day: i32,
    pub day_part: i32,
    pub horror: bool,

    pub last_haishin_cmd: Option<&'a str>,

    pub hint_pr5: bool,
}

pub fn page_with_icons(
    t: &Table,
    lang: Lang,
    c: &EgosaCtx,
    roll: &mut dyn FnMut(u32) -> u32,
) -> (Vec<String>, Vec<String>) {
    use crate::scene::SUTEAKA_ICONS;

    let mut out = vec![];
    let mut icons = Vec::new();
    let mut add = |ty: &str, condition: &str, order: Option<usize>| {
        let mut line = match order {
            Some(i) => ordered_line(t, lang, i, ty, condition),
            None => random_line(t, lang, ty, condition, roll),
        };
        if line == "N/A" {
            line.clear();
        }
        out.push(line);
        let icon = SUTEAKA_ICONS[roll(SUTEAKA_ICONS.len() as u32) as usize];
        icons.push(format!("{icon}.png"));
    };
    if !c.horror || c.day == 25 {
        if let Some(cmd) = c.last_haishin_cmd.filter(|cmd| cmd.contains('_')) {
            add("haisin", cmd, None);
        }
    }
    if c.horror {
        let (group, count) = match c.day {
            25 => ("horrorday1", 2),
            26 if c.day_part == 0 => ("horrorday2Before", 10),
            26 => ("horrorday2Afterr", 8),
            _ => return (out, icons),
        };
        for i in 0..count {
            add("horror", group, Some(i));
        }
    } else {
        add("follower", follower_rank(c.followers), None);
        for _ in 0..content_count(c.followers) {
            add("random", "random", None);
        }
        if c.hint_pr5 {
            add("NetaGet_PR5", "NetaGet_PR5", None);
        }
    }
    out.reverse();
    icons.reverse();
    (out, icons)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    fn ctx(f: i32) -> EgosaCtx<'static> {
        EgosaCtx {
            followers: f,
            day: 5,
            day_part: 0,
            horror: false,
            last_haishin_cmd: None,
            hint_pr5: false,
        }
    }

    #[test]
    fn egosa_search_moves_every_120_ms_then_hides() {
        for (start, pos) in [
            (0, (4., -4.)),
            (120, (-4., 4.)),
            (240, (4., 4.)),
            (360, (-4., -4.)),
            (480, (0., 0.)),
        ] {
            assert_eq!(search_offset(start), Some(pos));
            assert_eq!(search_offset(start + 119), Some(pos));
        }
        assert_eq!(search_offset(600), None);
    }

    #[test]
    fn egosa_results_scale_then_fade_out_quad() {
        assert_eq!(result_scale_alpha(599), (0.0, 0.0));
        assert_eq!(result_scale_alpha(600), (0.0, 0.0));
        assert_eq!(result_scale_alpha(900), (0.75, 0.0));
        let (scale, alpha) = result_scale_alpha(1199);
        assert!(scale < 1.0);
        assert_eq!(alpha, 0.0);
        assert_eq!(result_scale_alpha(1200), (1.0, 0.0));
        assert!(result_scale_alpha(1201).1 > 0.0);
        assert_eq!(result_scale_alpha(1700), (1.0, 0.75));
        assert!(result_scale_alpha(2199).1 < 1.0);
        assert_eq!(result_scale_alpha(2200), (1.0, 1.0));
        assert_eq!(result_scale_alpha(3000), (1.0, 1.0));
    }

    #[test]
    fn counts_and_ranks() {
        assert_eq!(content_count(1), 1);
        assert_eq!(content_count(99_999), 1);
        assert_eq!(content_count(100_000), 1);
        assert_eq!(content_count(999_999), 1);
        assert_eq!(content_count(1_000_000), 2);

        assert_eq!(content_count(9_999_999), 3);
        assert_eq!(follower_rank(9_999), "small");
        assert_eq!(follower_rank(10_000), "middle");
        assert_eq!(follower_rank(100_000), "large");
    }

    #[test]
    fn egosa_rank_boundaries_select_exported_pools_before_icon_draws() {
        let t = master::egosa();
        for (followers, rank, size) in [
            (9_999, "small", 3),
            (10_000, "middle", 8),
            (99_999, "middle", 8),
            (100_000, "large", 4),
        ] {
            let mut bounds = vec![];
            let (rows, icons) = page_with_icons(&t, Lang::En, &ctx(followers), &mut |n| {
                bounds.push(n);
                n - 1
            });
            assert_eq!(bounds, [size, 32, 23, 32]);
            assert_eq!(icons, ["icon_kusoripu32.png"; 2]);
            let last = t.0.iter().rfind(|r| r.str("Jouken") == rank).unwrap();
            assert_eq!(rows[1], body(last, Lang::En));
        }
    }

    #[test]
    fn egosa_filters_require_both_keys_even_for_existing_conditions() {
        let t = master::egosa();
        for (ty, condition) in [("random", "small"), ("follower", "random"), ("haisin", "zatudan_1")] {
            assert_eq!(random_line(&t, Lang::En, ty, condition, &mut |_| panic!()), "");
            assert_eq!(ordered_line(&t, Lang::En, 0, ty, condition), "");
        }
    }

    #[test]
    fn egosa_pairs_each_candidate_with_its_icon_before_the_next_draw() {
        let t = master::egosa();
        let mut c = ctx(1_000_000);
        c.last_haishin_cmd = Some("Hnahaisin_5");
        c.hint_pr5 = true;
        let mut draws = [
            (1, 0),
            (32, 4),
            (4, 3),
            (32, 5),
            (23, 22),
            (32, 6),
            (23, 0),
            (32, 7),
            (1, 0),
            (32, 8),
        ]
        .into_iter();
        let (rows, icons) = page_with_icons(&t, Lang::En, &c, &mut |n| {
            let (bound, value) = draws.next().unwrap();
            assert_eq!(n, bound);
            value
        });
        assert_eq!(draws.next(), None);
        assert_eq!(
            rows,
            [
                ordered_line(&t, Lang::En, 0, "NetaGet_PR5", "NetaGet_PR5"),
                ordered_line(&t, Lang::En, 0, "random", "random"),
                ordered_line(&t, Lang::En, 22, "random", "random"),
                ordered_line(&t, Lang::En, 3, "follower", "large"),
                String::new(),
            ]
        );
        assert_eq!(
            icons,
            [
                "icon_kusoripu9.png",
                "icon_kusoripu8.png",
                "icon_kusoripu_yellow.png",
                "icon_kusoripu_purple.png",
                "icon_kusoripu_pink.png",
            ]
        );
    }

    #[test]
    fn egosa_horror_gates_history_and_hint_and_only_rolls_icons_for_ordered_rows() {
        let t = master::egosa();
        let mut c = ctx(1_000_000);
        c.horror = true;
        c.hint_pr5 = true;
        c.last_haishin_cmd = Some("Zatudan_1");
        for (day, part, count) in [(25, 0, 3), (26, 0, 10), (26, 2, 8), (27, 0, 0)] {
            c.day = day;
            c.day_part = part;
            let mut bounds = vec![];
            let (rows, icons) = page_with_icons(&t, Lang::Ru, &c, &mut |n| {
                bounds.push(n);
                0
            });
            assert_eq!((rows.len(), icons.len()), (count, count));
            if day == 25 {
                assert_eq!(bounds.remove(0), 1);
                assert_eq!(rows[2], ordered_line(&t, Lang::Ru, 0, "haisin", "Zatudan_1"));
            }
            assert_eq!(bounds, vec![32; count]);
        }
    }

    #[test]
    fn egosa_history_requires_underscore_and_missing_group_keeps_only_icon() {
        let t = master::egosa();
        let mut c = ctx(500);
        for horror in [false, true] {
            c.horror = horror;
            c.day = 25;
            c.last_haishin_cmd = Some("Sleep");
            let (rows, icons) = page_with_icons(&t, Lang::En, &c, &mut |_| 0);
            assert_eq!((rows.len(), icons.len()), (2, 2));
            c.last_haishin_cmd = Some("Missing_1");
            let mut first = None;
            let (rows, icons) = page_with_icons(&t, Lang::En, &c, &mut |n| {
                first.get_or_insert(n);
                0
            });
            assert_eq!(first, Some(32));
            assert_eq!((rows.len(), icons.len()), (3, 3));
            assert!(rows[2].is_empty());
        }
    }

    #[test]
    fn normal_page_layout() {
        let t = master::egosa();
        let mut roll = |_n: u32| 0;
        let (p, _) = page_with_icons(&t, Lang::En, &ctx(500), &mut roll);
        assert_eq!(p.len(), 2);
        assert!(p.iter().all(|s| !s.is_empty()));
        let mut c = ctx(5_000_000);
        c.last_haishin_cmd = Some("Zatudan_1");
        c.hint_pr5 = true;
        let (p, _) = page_with_icons(&t, Lang::En, &c, &mut roll);
        assert_eq!(p.len(), 1 + 1 + 2 + 1);
        assert_eq!(p[0], ordered_line(&t, Lang::En, 0, "NetaGet_PR5", "NetaGet_PR5"));
        assert_eq!(p[4], ordered_line(&t, Lang::En, 0, "haisin", "Zatudan_1"));
    }

    #[test]
    fn reopening_search_rerolls_filtered_results_without_carrying_over_hint() {
        let t = master::egosa();
        let mut c = ctx(10_000);
        c.hint_pr5 = true;
        let (first, first_icons) = page_with_icons(&t, Lang::Ru, &c, &mut |_| 0);
        assert_eq!(first_icons, ["icon_kusoripu_black.png"; 3]);
        assert_eq!(first[0], ordered_line(&t, Lang::Ru, 0, "NetaGet_PR5", "NetaGet_PR5"));
        c.hint_pr5 = false;
        let (next, next_icons) = page_with_icons(&t, Lang::Ru, &c, &mut |n| n - 1);
        assert_eq!(next_icons, ["icon_kusoripu32.png"; 2]);
        assert_eq!(next.len(), 2);
        for (i, ty, condition) in [(1, "follower", "middle"), (0, "random", "random")] {
            let last =
                t.0.iter()
                    .rfind(|r| r.str("Type") == ty && r.str("Jouken") == condition)
                    .unwrap();
            assert_eq!(next[i], body(last, Lang::Ru));
        }
        assert_ne!(first[1], next[0]);
    }

    #[test]
    fn egosa_hidden_body_keeps_icon_row() {
        let t = master::egosa();
        let mut c = ctx(1000);
        for cmd in ["Hnahaisin_5", "Yamihaishin_5"] {
            assert_eq!(ordered_line(&t, Lang::En, 0, "haisin", cmd), "N/A");
            c.last_haishin_cmd = Some(cmd);
            let (rows, icons) = page_with_icons(&t, Lang::En, &c, &mut |_| 0);
            assert_eq!(icons, ["icon_kusoripu_black.png"; 3]);
            assert_eq!(rows.len(), 3);
            assert!(rows[2].is_empty());
        }
    }

    #[test]
    fn egosa_horror_grid_places_last_created_row_first() {
        let t = master::egosa();
        let mut c = ctx(1000);
        c.horror = true;
        c.day = 26;
        for (part, group, count) in [(0, "horrorday2Before", 10), (1, "horrorday2Afterr", 8)] {
            c.day_part = part;
            let mut draws = 0;
            let (rows, icons) = page_with_icons(&t, Lang::Ru, &c, &mut |n| {
                assert_eq!(n, 32);
                draws += 1;
                0
            });
            assert_eq!((draws, icons.len()), (count, count));
            let expected: Vec<_> = (0..count)
                .rev()
                .map(|i| ordered_line(&t, Lang::Ru, i, "horror", group))
                .collect();
            assert_eq!(rows, expected);
        }
    }

    #[test]
    fn horror_pages_use_group_sizes() {
        let t = master::egosa();
        let mut roll = |_n: u32| 0;
        let mut c = ctx(1000);
        c.horror = true;
        c.day = 26;
        let (p, _) = page_with_icons(&t, Lang::En, &c, &mut roll);
        assert_eq!(p.len(), 10);
        assert!(p.iter().all(|s| !s.is_empty()));
        c.day_part = 1;
        let (p, _) = page_with_icons(&t, Lang::En, &c, &mut roll);
        assert_eq!(p.len(), 8);
        assert!(p.iter().all(|s| !s.is_empty()));
        c.day = 25;
        assert_eq!(page_with_icons(&t, Lang::En, &c, &mut roll).0.len(), 2);
        c.day = 27;
        assert!(page_with_icons(&t, Lang::En, &c, &mut roll).0.is_empty());
    }

    #[test]
    fn missing_group_is_empty_string() {
        let t = master::egosa();
        let mut roll = |_n: u32| 0;
        assert_eq!(random_line(&t, Lang::En, "nope", "nope", &mut roll), "");
        assert_eq!(ordered_line(&t, Lang::En, 99, "horror", "horrorday1"), "");
    }
}
