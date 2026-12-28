use std::collections::VecDeque;

const DELAY_MS: u64 = 10;
const RETURN_MS: u64 = DELAY_MS + 800;
const SWIPE_MS: u64 = RETURN_MS + 100;

fn ease(ms: u64, duration: f32) -> f32 {
    1.0 - (1.0 - (ms as f32 / duration).min(1.0)).powi(2)
}

#[derive(Debug, Clone)]
struct SwipeGroup {
    first: u64,
    taps: VecDeque<u64>,
    slot: Option<usize>,
}

impl SwipeGroup {
    fn locked(&self, now: u64) -> bool {
        (DELAY_MS..SWIPE_MS).contains(&now.saturating_sub(self.first))
    }

    fn position(&self, now: u64) -> f32 {
        let mut start = self.first;
        let mut x = 0.0;
        for &tap in &self.taps {
            if now.saturating_sub(tap) < DELAY_MS {
                break;
            }
            x += (-1920.0 - x) * ease(tap - start, 800.0);
            start = tap;
        }
        let age = now - start;
        if age >= RETURN_MS {
            -1920.0 * (1.0 - ease(age - RETURN_MS, 100.0))
        } else {
            x + (-1920.0 - x) * ease(age - DELAY_MS, 800.0)
        }
    }
}

#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<String>,
    index: usize,

    pub shown: [String; 2],

    pub front_is_first: bool,
    pub chosen: bool,
    swipes: VecDeque<SwipeGroup>,
    front_slot: usize,
    lift: Option<(u64, f32)>,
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
        Some(Self {
            cards,
            index: 0,
            shown,
            front_is_first: true,
            chosen: false,
            swipes: VecDeque::new(),
            front_slot: 0,
            lift: None,
        })
    }

    pub fn reject_at(&mut self, now: u64) -> bool {
        if self.chosen {
            return false;
        }
        if let Some(group) = self.swipes.back_mut() {
            if group.locked(now) {
                return false;
            }
            if now.saturating_sub(group.first) < DELAY_MS {
                group.taps.push_back(now);
                return true;
            }
        }
        self.swipes.push_back(SwipeGroup {
            first: now,
            taps: VecDeque::from([now]),
            slot: None,
        });
        true
    }

    pub fn choose_at(&mut self, now: u64) {
        self.lift = Some((now, self.height(now)));
        self.chosen = true;
    }

    fn height(&self, now: u64) -> f32 {
        match self.lift {
            Some((start, y)) => y + (1080.0 - y) * ease(now.saturating_sub(start), 500.0),
            None if self.chosen => 1080.0,
            None => 0.0,
        }
    }

    pub fn frame(&mut self, now: u64, roll: &mut dyn FnMut(u32) -> u32) -> crate::scene::DinderView {
        let mut front_x = 0.0;
        let mut back_x = 0.0;
        while let Some(mut group) = self.swipes.pop_front() {
            let elapsed = now.saturating_sub(group.first);
            if elapsed < DELAY_MS {
                self.swipes.push_front(group);
                break;
            }
            let slot = *group.slot.get_or_insert_with(|| {
                self.prepare_next(roll);
                usize::from(!self.front_is_first)
            });
            if elapsed >= RETURN_MS {
                self.front_slot = 1 - slot;
            }
            while group
                .taps
                .front()
                .is_some_and(|&tap| now.saturating_sub(tap) >= SWIPE_MS)
            {
                if self.index + 2 < self.cards.len() {
                    self.advance(slot);
                }
                group.taps.pop_front();
            }
            if group.taps.is_empty() {
                continue;
            }
            let x = group.position(now);
            if slot == self.front_slot {
                front_x = x;
            } else {
                back_x = x;
            }
            self.swipes.push_front(group);
            break;
        }
        crate::scene::DinderView {
            front: self.front().into(),
            back: self.shown[1 - self.front_slot].clone(),
            chosen: self.chosen,
            front_x,
            back_x,
            y: self.height(now),
            busy: self.swipes.front().is_some_and(|group| group.locked(now))
                || self.lift.is_some_and(|(start, _)| now.saturating_sub(start) < 500),
        }
    }

    pub fn front(&self) -> &str {
        &self.shown[self.front_slot]
    }

    pub fn nope(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        if self.chosen || !self.swipes.is_empty() {
            return false;
        }
        self.prepare_next(roll);
        self.advance(usize::from(!self.front_is_first));
        true
    }

    fn prepare_next(&mut self, roll: &mut dyn FnMut(u32) -> u32) {
        if self.index + 3 > self.cards.len() {
            self.index = 0;
            shuffle(&mut self.cards, roll);
        }
    }

    fn advance(&mut self, slot: usize) {
        self.front_slot = 1 - slot;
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
            if offset == 1 {
                assert!(deck.nope(&mut |_| 0));
            }
            assert!(deck.reject_at(0));
            assert_eq!(deck.frame(809, &mut |_| 0).front, deck.cards[offset]);
            let view = deck.frame(810, &mut |_| 0);
            assert_eq!(view.front, deck.cards[offset + 1]);
            assert_eq!(deck.like(), view.front);
        }
    }

    #[test]
    fn day_ten_replays_two_rapid_pairs_and_accepts_once() {
        let mut deck = Deck::new(cards(6), &mut |_| 0).unwrap();
        assert!(deck.reject_at(512));
        assert!(deck.frame(625, &mut |_| 0).busy);
        assert!(!deck.reject_at(625));
        assert_eq!(deck.frame(2409, &mut |_| 0).front, "c1");
        assert!(deck.reject_at(2409));
        assert!(deck.frame(2517, &mut |_| 0).busy);
        assert!(!deck.reject_at(2517));
        deck.choose_at(2630);
        assert!(!deck.reject_at(2741));
        let matched = deck.frame(2848, &mut |_| 0);
        assert!(matched.chosen && matched.y > 0.0);
        let end = deck.frame(4000, &mut |_| 0);
        assert_eq!(end.front, "c2");
        assert!(end.chosen);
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
            if swipe {
                assert!(deck.reject_at(0));
            }
            deck.choose_at(100);
            assert!(deck.frame(599, &mut |_| 0).busy);
            let lifted = deck.frame(600, &mut |_| 0);
            assert_eq!(lifted.busy, swipe);
            assert_eq!(lifted.y, 1080.0);
            if swipe {
                assert!(deck.frame(909, &mut |_| 0).busy);
            }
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
        assert!(!deck.reject_at(1020));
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
    fn rapid_nope_taps_share_a_layer_and_unlock_on_first_completion() {
        for offset in 0..2 {
            let mut deck = Deck::new(cards(6), &mut |_| 0).unwrap();
            if offset == 1 {
                assert!(deck.nope(&mut |_| 0));
            }
            assert!(deck.reject_at(0));
            assert!(deck.reject_at(9));
            assert!(!deck.reject_at(10));
            assert!(deck.frame(10, &mut |_| panic!()).busy);
            let before = deck.frame(18, &mut |_| panic!()).front_x;
            assert!(deck.frame(19, &mut |_| panic!()).front_x < before);
            assert_eq!(deck.frame(810, &mut |_| panic!()).front, deck.cards[offset + 1]);
            assert!(!deck.reject_at(909));
            assert!(deck.reject_at(910));
            let first = deck.frame(910, &mut |_| panic!());
            assert!(!first.busy && first.back_x < 0.0);
            assert_eq!(first.back, deck.cards[offset + 2]);
            let second = deck.frame(919, &mut |_| panic!());
            assert!(!second.busy);
            assert_eq!(second.front, deck.cards[offset + 1]);
            assert_eq!(second.back, deck.cards[offset + 3]);
            assert!(deck.frame(920, &mut |_| panic!()).busy);
            assert_eq!(deck.frame(1820, &mut |_| panic!()).back, deck.cards[offset + 4]);
        }
    }

    #[test]
    fn consecutive_rapid_rejections_use_the_layer_after_all_pending_returns() {
        for taps in [1, 2, 3] {
            for render_returns in [false, true] {
                let mut deck = Deck::new(cards(8), &mut |_| 0).unwrap();
                let frame = |deck: &mut Deck, now| deck.frame(now, &mut |_| panic!());
                for &now in &[0, 5, 9][..taps] {
                    assert!(deck.reject_at(now));
                }
                assert!(frame(&mut deck, 909).busy);
                assert!(!deck.reject_at(909));
                for now in [910, 919] {
                    if render_returns {
                        assert!(!frame(&mut deck, now).busy);
                    }
                    assert!(deck.reject_at(now));
                }
                assert!(!deck.reject_at(920));
                let moving = frame(&mut deck, 1330);
                assert!(moving.busy);
                assert_eq!(moving.front, "c1");
                assert_eq!(moving.back, deck.cards[taps + 1]);
                let next = if taps % 2 == 1 {
                    assert!(moving.front_x < 0.0 && moving.back_x == 0.0);
                    &moving.back
                } else {
                    assert!(moving.back_x < 0.0 && moving.front_x == 0.0);
                    &moving.front
                };
                for (now, index) in [(1820, taps + 2), (1829, taps + 3)] {
                    let view = frame(&mut deck, now);
                    assert!(!view.busy);
                    assert_eq!(&view.front, next);
                    assert_eq!(view.back, deck.cards[index]);
                }
            }
        }
    }

    #[test]
    fn rapid_returns_at_deck_end_keep_last_sprite_until_next_swipe() {
        for gap in [0, 9] {
            let mut deck = Deck::new(card_files(), &mut |_| 0).unwrap();
            for _ in 0..3 {
                assert!(deck.nope(&mut |_| panic!()));
            }
            assert!(deck.reject_at(0));
            assert!(deck.reject_at(gap));
            assert!(deck.frame(909, &mut |_| panic!()).busy);
            let view = deck.frame(910 + gap, &mut |_| panic!());
            assert!(!view.busy);
            assert_eq!(view.front, deck.cards[4]);
            assert_eq!(view.back, deck.cards[5]);
            assert_eq!(deck.index, 4);
            assert!(deck.front_is_first);
            assert!(deck.reject_at(920));
            deck.frame(929, &mut |_| panic!());
            assert!(deck.frame(930, &mut |n| n - 1).busy);
            assert_eq!(deck.index, 0);
            let next = deck.frame(1830, &mut |_| panic!());
            assert_eq!(next.front, view.back);
            assert_eq!(next.back, deck.cards[2]);
        }
    }

    #[test]
    fn repeated_choice_lifts_from_current_height() {
        let mut deck = Deck::new(cards(4), &mut |_| 0).unwrap();
        deck.choose_at(0);
        deck.choose_at(250);
        assert_eq!(deck.frame(250, &mut |_| panic!()).y, 810.0);
        assert_eq!(deck.frame(500, &mut |_| panic!()).y, 1012.5);
        assert!(deck.frame(749, &mut |_| panic!()).busy);
        assert!(!deck.frame(750, &mut |_| panic!()).busy);
        deck.choose_at(800);
        assert_eq!(deck.frame(800, &mut |_| panic!()).y, 1080.0);
        assert!(!deck.reject_at(800));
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
        let r = Rect {
            x: 0.,
            y: 0.,
            w: 500.,
            h: 535.,
        };
        let (items, _) = window_layout_dyn(
            &p,
            "Dinder",
            "",
            r,
            &|_| None,
            &Dyn {
                dinder: Some(&view),
                ..Default::default()
            },
        );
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
        use crate::scene::{nakami_rect, prefabs, window_layout_dyn, Dyn, Rect};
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
                    let (items, hits) = window_layout_dyn(
                        &p,
                        "Dinder",
                        "",
                        rect,
                        &|_| None,
                        &Dyn {
                            dinder: Some(&view),
                            ..Default::default()
                        },
                    );
                    for (name, offset) in [("Matching", 0.), ("otoko1", view.front_x), ("otoko2", view.back_x)] {
                        let r = items.iter().find(|i| i.path.ends_with(name)).unwrap().rect;
                        assert_eq!((r.w, r.h), (side, side));
                        assert!((r.x + side / 2. - area.x - area.w / 2. - offset).abs() < 0.01);
                    }
                    assert_eq!(
                        hits.iter().any(|h| h.action == "dinder:nope"),
                        !(10..910).contains(&elapsed)
                    );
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
            assert!(
                std::path::Path::new(&format!("{root}/assets/tinder/{c}")).exists(),
                "{c}"
            );
        }
    }
}
