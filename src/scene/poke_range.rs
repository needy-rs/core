use super::{poke_cell_height_measured, PokeTweet, POKE_CELL_W, POKE_PAGE, POKE_PAGE_STEP};

pub const POKE_GAP: f32 = 20.0;

pub fn poke_range(total: usize, page: usize) -> std::ops::Range<usize> {
    if page == usize::MAX {
        return 0..total;
    }
    let start = page.saturating_mul(POKE_PAGE_STEP).min(total.saturating_sub(POKE_PAGE));
    start..total.min(start + POKE_PAGE)
}

pub fn poke_content_height(tweets: &[PokeTweet], page: usize) -> f32 {
    poke_content_height_measured(tweets, page, POKE_CELL_W + 40.0, None)
}

pub fn poke_content_height_measured(
    tweets: &[PokeTweet],
    page: usize,
    width: f32,
    measure: Option<fn(&str, f32) -> f32>,
) -> f32 {
    let cells = &tweets[poke_range(tweets.len(), page)];
    let height = cells
        .iter()
        .map(|t| poke_cell_height_measured(t, width, measure))
        .sum::<f32>();
    height + POKE_GAP * cells.len().saturating_sub(1) as f32 + 90.0
}
