use needy::scene::{self, PokeTweet, POKE_PAGE, POKE_PAGE_STEP};

#[derive(Default)]
pub(super) struct PagingState {
    pub scroll: f32,
    pub page: usize,
    pending: Option<(f64, usize)>,
}

impl PagingState {
    pub fn update(&mut self, now: f64, delta: f32, tweets: &[PokeTweet], view: scene::Rect,
                  measure: Option<fn(&str, f32) -> f32>, publishing: bool) -> Option<bool> {
        let last = tweets.len().saturating_sub(POKE_PAGE).div_ceil(POKE_PAGE_STEP);
        self.page = self.page.min(last);
        if let Some((until, next)) = self.pending {
            let next = next.min(last);
            if next != self.page && now < until { return Some(next > self.page); }
            let start = |page| scene::poke_range(tweets.len(), page).start;
            let (a, b) = (start(self.page), start(next));
            let shift = tweets[a.min(b)..a.max(b)].iter()
                .map(|t| scene::poke_cell_height_measured(t, view.w, measure) + 18.0).sum::<f32>();
            self.scroll += if a < b { -shift } else { shift };
            self.page = next;
            self.pending = None;
        }
        let height = scene::poke_content_height_measured(tweets, self.page, view.w, measure);
        let max = (height + if publishing { 58.0 } else { 0.0 } - view.h).max(0.0);
        self.scroll = (self.scroll - delta).clamp(0.0, max);
        let next = if delta < 0.0 && self.scroll >= max * 0.99 && self.page < last {
            self.scroll = max;
            self.page + 1
        } else if delta > 0.0 && self.scroll <= max * 0.01 && self.page > 0 {
            self.scroll = 0.0;
            self.page - 1
        } else { return None };
        self.pending = Some((now + 0.020, next));
        Some(next > self.page)
    }
}

#[test]
fn paging_waits_then_preserves_the_visible_post_in_both_directions() {
    let mut state = PagingState::default();
    let mut tweets = vec![PokeTweet::default(); 65];
    tweets[0].text = "long ".repeat(90);
    let view = scene::Rect { x: 0., y: 0., w: 710., h: 410. };
    let mut step = |now, delta, count| {
        let loading = state.update(now, delta, &tweets[..count], view, None, false);
        (state.page, state.scroll, loading)
    };
    let first = step(0., -50000., 65);
    assert_eq!(first.2, Some(true));
    assert_eq!(step(0.019, -100., 65), first);
    let second = step(0.020, 0., 65);
    assert_eq!((second.0, second.2), (1, None));
    assert!(second.1 > 0. && second.1 < first.1);
    assert_eq!(step(1., 0., 65), second);
    assert_eq!(step(2., -50000., 65).2, Some(true));
    assert_eq!(step(2.03, 0., 65).0, 2);
    assert_eq!(step(3., -50000., 65).2, None);
    assert_eq!(step(4., 50000., 65), (2, 0., Some(false)));
    let back = step(4.03, 0., 65);
    assert_eq!(back.0, 1);
    assert!(back.1 > 0.);
    assert_eq!(step(5., 50000., 65).2, Some(false));
    assert_eq!(step(5.01, 0., 0), (0, 0., None));
}
