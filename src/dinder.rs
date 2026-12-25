use std::collections::VecDeque;

const SWIPE_MS: u64 = 910;

#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<String>,
    index: usize,
    
    pub shown: [String; 2],
    
    pub front_is_first: bool,
    pub chosen: bool,
    swipes: VecDeque<u64>,
    returning: bool,
    lift: Option<u64>,
}


fn shuffle(cards: &mut [String], roll: &mut dyn FnMut(u32) -> u32) {
    let n = cards.len();
    for i in 0..n {
        let j = i + roll((n - i) as u32) as usize;
        cards.swap(i, j);
    }
}

impl Deck {
    pub fn new(mut cards: Vec<String>, roll: &mut dyn FnMut(u32) -> u32) -> Option<Self> {
        if cards.len() < 3 {
            return None; 
        }
        shuffle(&mut cards, roll);
        let shown = [cards[0].clone(), cards[1].clone()];
        Some(Self { cards, index: 0, shown, front_is_first: true, chosen: false, swipes: VecDeque::new(), returning: false, lift: None })
    }

    pub fn reject_at(&mut self, now: u64) -> bool {
        if self.chosen || self.swipes.back().is_some_and(|&start| now.saturating_sub(start) < SWIPE_MS) {
            return false;
        }
        self.swipes.push_back(now);
        true
    }

    pub fn choose_at(&mut self, now: u64) {
        if !self.chosen {
            self.chosen = true;
            self.lift = Some(now);
        }
    }

    pub fn frame(&mut self, now: u64, roll: &mut dyn FnMut(u32) -> u32) -> crate::scene::DinderView {
        while let Some(&start) = self.swipes.front() {
            if now.saturating_sub(start) < SWIPE_MS { break; }
            self.prepare_next(roll);
            self.advance();
            self.swipes.pop_front();
        }
        let elapsed = self.swipes.front().map_or(0, |&start| now.saturating_sub(start));
        if elapsed >= 10 {
            self.prepare_next(roll);
        }
        self.returning = elapsed >= 810;
        let ease = |ms: u64, duration: f32| 1.0 - (1.0 - (ms as f32 / duration).min(1.0)).powi(2);
        let mut view = crate::scene::DinderView {
            front: self.front().into(), back: self.shown[1 - self.front_slot()].clone(),
            chosen: self.chosen, busy: elapsed >= 10, ..Default::default()
        };
        if let Some(start) = self.lift {
            let lifted_ms = now.saturating_sub(start);
            view.busy |= lifted_ms < 500;
            view.y = 1080.0 * ease(lifted_ms, 500.0);
        } else if self.chosen {
            view.y = 1080.0;
        }
        if self.returning {
            view.back_x = -1920.0 * (1.0 - ease(elapsed - 810, 100.0));
        } else if elapsed >= 10 {
            view.front_x = -1920.0 * ease(elapsed.saturating_sub(10), 800.0);
        }
        view
    }

    
    fn front_slot(&self) -> usize {
        usize::from(self.front_is_first == self.returning)
    }

    pub fn front(&self) -> &str {
        &self.shown[self.front_slot()]
    }

    
    pub fn nope(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        if self.chosen || !self.swipes.is_empty() {
            return false;
        }
        self.prepare_next(roll);
        self.advance();
        true
    }

    fn prepare_next(&mut self, roll: &mut dyn FnMut(u32) -> u32) {
        if self.index + 3 > self.cards.len() {
            self.index = 0;
            shuffle(&mut self.cards, roll);
        }
    }

    fn advance(&mut self) {
        let slot = if self.front_is_first { 0 } else { 1 };
        self.shown[slot] = self.cards[self.index + 2].clone();
        self.front_is_first = !self.front_is_first;
        self.index += 1;
    }

    
    pub fn like(&mut self) -> String {
        self.chosen = true;
        self.front().to_string()
    }
}


pub fn card_files() -> Vec<String> {
    ["dog", "beetle", "cameraman", "gorilla", "horse", "robot"]
        .iter()
        .map(|s| format!("tinder_{s}.png"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("c{i}")).collect()
    }

    #[test]
    fn needs_three_cards() {
        assert!(Deck::new(cards(2), &mut |_| 0).is_none());
        assert!(Deck::new(cards(3), &mut |_| 0).is_some());
    }

    #[test]
    fn shuffle_with_zero_rolls_is_identity_and_max_rolls_reverse_pairs() {
        let d = Deck::new(cards(4), &mut |_| 0).unwrap();
        assert_eq!(d.cards, cards(4));
        assert_eq!(d.shown, ["c0".to_string(), "c1".to_string()]);
        assert_eq!(d.front(), "c0");
        
        let d = Deck::new(cards(4), &mut |n| n - 1).unwrap();
        assert_eq!(d.cards[0], "c3");
        let mut sorted = d.cards.clone();
        sorted.sort();
        assert_eq!(sorted, cards(4), "перетасовка — перестановка");
    }

    #[test]
    fn nope_cycles_cards_and_reshuffles_at_end() {
        let mut d = Deck::new(cards(5), &mut |_| 0).unwrap();
        assert_eq!(d.front(), "c0");
        assert!(d.nope(&mut |_| 0));
        
        assert_eq!(d.shown, ["c2".to_string(), "c1".to_string()]);
        assert_eq!(d.front(), "c1");
        assert!(d.nope(&mut |_| 0));
        assert_eq!(d.shown, ["c2".to_string(), "c3".to_string()]);
        assert_eq!(d.front(), "c2");
        assert!(d.nope(&mut |_| 0)); 
        assert_eq!(d.shown[0], "c4");
        
        assert!(d.nope(&mut |_| 0));
        assert_eq!(d.index, 1);
        assert_eq!(d.shown[1], "c2");
    }

    #[test]
    fn like_locks_the_deck() {
        let mut d = Deck::new(cards(4), &mut |_| 0).unwrap();
        let picked = d.like();
        assert_eq!(picked, "c0");
        assert!(d.chosen);
        let view = d.frame(0, &mut |_| panic!());
        assert!(view.chosen && !view.busy);
        assert_eq!(view.y, 1080.0);
        assert!(!d.nope(&mut |_| 0), "после выбора листать нельзя");
    }

    #[test]
    fn zero_rolls_preserve_app_deai_prefab_order() {
        let mut d = Deck::new(card_files(), &mut |_| 0).unwrap();
        assert_eq!(d.front(), "tinder_dog.png");
        for name in ["beetle", "cameraman", "gorilla", "horse", "robot"] {
            assert!(d.nope(&mut |_| 0));
            assert_eq!(d.front(), format!("tinder_{name}.png"));
        }
    }

    #[test]
    fn like_picks_visible_card_during_return_on_either_layer() {
        for offset in 0..2 {
            let mut deck = Deck::new(card_files(), &mut |_| 0).unwrap();
            if offset == 1 { assert!(deck.nope(&mut |_| 0)); }
            assert!(deck.reject_at(0));
            assert_eq!(deck.frame(809, &mut |_| 0).front, deck.cards[offset]);
            let view = deck.frame(810, &mut |_| 0);
            assert_eq!(view.front, deck.cards[offset + 1]);
            assert_eq!(deck.like(), view.front);
        }
    }

    #[test]
    fn like_during_nope_preserves_both_tweens_until_reentry() {
        let mut d = Deck::new(cards(4), &mut |_| 0).unwrap();
        assert!(d.reject_at(100));
        d.choose_at(260);
        let v = d.frame(510, &mut |_| 0);
        assert!(v.chosen && !d.reject_at(510));
        assert_eq!((v.front_x, v.y), (-1440.0, 810.0));
        let v = d.frame(960, &mut |_| 0);
        assert_eq!(v.front, "c1");
        assert_eq!((v.back_x, v.y), (-480.0, 1080.0));
        let v = d.frame(1010, &mut |_| 0);
        assert_eq!((v.back.as_str(), v.back_x), ("c2", 0.0));
        let mut reopened = Deck::new(cards(4), &mut |_| 0).unwrap();
        let v = reopened.frame(1020, &mut |_| 0);
        assert!(!v.chosen && !v.busy);
        assert_eq!((v.front.as_str(), v.y), ("c0", 0.0));
    }

    #[test]
    fn finished_lift_keeps_match_without_extending_swipe_lock() {
        for swipe in [false, true] {
            let mut deck = Deck::new(cards(4), &mut |_| 0).unwrap();
            if swipe { assert!(deck.reject_at(0)); }
            deck.choose_at(100);
            assert!(deck.frame(599, &mut |_| 0).busy);
            let lifted = deck.frame(600, &mut |_| 0);
            assert_eq!(lifted.busy, swipe);
            assert_eq!(lifted.y, 1080.0);
            if swipe { assert!(deck.frame(909, &mut |_| 0).busy); }
            let settled = deck.frame(910, &mut |_| 0);
            assert!(settled.chosen && !settled.busy);
            assert_eq!(settled.y, 1080.0);
            assert!(!deck.reject_at(911));
        }
    }

    #[test]
    fn nope_button_locks_with_motion_and_unlocks_on_return() {
        let mut d = Deck::new(cards(4), &mut |_| 0).unwrap();
        assert!(d.reject_at(100));
        for now in [100, 109] {
            let view = d.frame(now, &mut |_| 0);
            assert!(!view.busy);
            assert_eq!(view.front_x, 0.0);
        }
        assert!(d.frame(110, &mut |_| 0).busy);
        assert!(!d.reject_at(110));
        assert!(d.frame(1009, &mut |_| 0).busy);
        assert!(!d.frame(1010, &mut |_| 0).busy);
        assert!(d.reject_at(1010));
        assert!(!d.frame(1019, &mut |_| 0).busy);
        assert!(d.frame(1020, &mut |_| 0).busy);
    }

    #[test]
    fn next_rejection_can_arrive_before_the_return_frame() {
        let mut deck = Deck::new(cards(3), &mut |_| 0).unwrap();
        assert!(deck.reject_at(100));
        assert!(deck.frame(1009, &mut |_| panic!()).busy);
        assert!(!deck.reject_at(1009));
        assert!(deck.reject_at(1010));
        assert!(!deck.reject_at(1011));
        let view = deck.frame(1019, &mut |_| panic!());
        assert_eq!((view.front.as_str(), view.back.as_str()), ("c1", "c2"));
        assert!(!view.busy);
        assert!(deck.frame(1020, &mut |n| n - 1).busy);
        assert_eq!(deck.frame(1420, &mut |_| panic!()).front_x, -1440.0);
        let view = deck.frame(1920, &mut |_| panic!());
        assert_eq!((view.front.as_str(), view.back.as_str()), ("c2", "c1"));
        assert!(!view.busy);
    }

    #[test]
    fn reshuffle_starts_after_delay_but_sprite_waits_for_return() {
        let mut d = Deck::new(cards(3), &mut |_| 0).unwrap();
        assert!(d.nope(&mut |_| 0));
        assert!(d.reject_at(0));
        d.frame(9, &mut |_| panic!());
        d.frame(10, &mut |n| if n == 3 { 2 } else { 0 });
        assert_eq!(d.cards[2], "c0");
        assert_eq!(d.frame(909, &mut |_| panic!()).back, "c1");
        let v = d.frame(910, &mut |_| panic!());
        assert!(!v.busy);
        assert_eq!(v.back, "c0");
        assert_eq!(d.front(), "c2");
    }

    #[test]
    fn dinder_layers_and_motion_follow_prefab() {
        use crate::scene::{prefabs, window_layout_dyn, Dyn, Rect};
        let p = prefabs();
        let mut deck = Deck::new(cards(4), &mut |_| 0).unwrap();
        assert!(deck.reject_at(0));
        let view = deck.frame(410, &mut |_| 0);
        assert_eq!(view.front_x, -1440.);
        let r = Rect { x: 0., y: 0., w: 500., h: 535. };
        let (items, _) = window_layout_dyn(&p, "Dinder", "", r, &|_| None, &Dyn { dinder: Some(&view), ..Default::default() });
        let layer = |name: &str| items.iter().position(|i| i.path.ends_with(name)).unwrap();
        assert!(layer("Matching") < layer("otoko2"));
        assert!(layer("otoko2") < layer("otoko1"));
        for name in ["Matching", "otoko2", "otoko1", "Nope"] {
            assert_eq!(items[layer(name)].alpha, 1.);
        }
        assert_eq!(items[layer("Nope")].sprite().unwrap().png, "BaseButtonDisabled_0.png");
        deck.choose_at(610);
        let returning = deck.frame(860, &mut |_| 0);
        assert_eq!((returning.front_x, returning.back_x, returning.y), (0., -480., 810.));
        assert_eq!(returning.back, view.front);
    }

    #[test]
    fn consecutive_rejections_keep_square_cover_and_button_order() {
        use crate::scene::{prefabs, window_layout_dyn, nakami_rect, Dyn, Rect};
        let p = prefabs();
        for (w, h) in [(500., 535.), (1436., 535.), (500., 1030.), (1436., 1030.)] {
            let rect = Rect { x: 25., y: 30., w, h };
            let area = nakami_rect(&p, "Dinder", rect).unwrap();
            let side = (area.w.max(area.h) / 240.).ceil() * 240.;
            let mut deck = Deck::new(card_files(), &mut |_| 0).unwrap();
            for start in [0, 910] {
                assert!(deck.reject_at(start));
                for elapsed in [0, 10, 410, 810, 909, 910] {
                    let view = deck.frame(start + elapsed, &mut |_| 0);
                    let (items, hits) = window_layout_dyn(&p, "Dinder", "", rect, &|_| None, &Dyn { dinder: Some(&view), ..Default::default() });
                    for (name, offset) in [("Matching", 0.), ("otoko1", view.front_x), ("otoko2", view.back_x)] {
                        let r = items.iter().find(|i| i.path.ends_with(name)).unwrap().rect;
                        assert_eq!((r.w, r.h), (side, side));
                        assert!((r.x + side / 2. - area.x - area.w / 2. - offset).abs() < 0.01);
                    }
                    assert_eq!(hits.iter().any(|h| h.action == "dinder:nope"), !(10..910).contains(&elapsed));
                    assert!(hits.iter().any(|h| h.action == "dinder:like"));
                }
            }
            assert_eq!(deck.front(), "tinder_cameraman.png");
        }
    }

    #[test]
    fn card_files_exist() {
        let root = env!("CARGO_MANIFEST_DIR");
        let f = card_files();
        assert_eq!(f.len(), 6);
        for c in f {
            assert!(std::path::Path::new(&format!("{root}/assets/tinder/{c}")).exists(), "{c}");
        }
    }
}
