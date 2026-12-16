
#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<String>,
    index: usize,
    
    pub shown: [String; 2],
    
    pub front_is_first: bool,
    pub chosen: bool,
    motion: Option<u64>,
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
        Some(Self { cards, index: 0, shown, front_is_first: true, chosen: false, motion: None })
    }

    pub fn reject_at(&mut self, now: u64) -> bool {
        if self.chosen || self.motion.is_some() { return false; }
        self.motion = Some(now);
        true
    }

    pub fn choose_at(&mut self, now: u64) {
        self.like();
        self.motion = Some(now);
    }

    pub fn frame(&mut self, now: u64, roll: &mut dyn FnMut(u32) -> u32) -> crate::scene::DinderView {
        let elapsed = self.motion.map_or(0, |start| now.saturating_sub(start));
        if !self.chosen && elapsed >= 910 {
            self.nope(roll);
            self.motion = None;
        }
        let ease = |ms: u64, duration: f32| 1.0 - (1.0 - (ms as f32 / duration).min(1.0)).powi(2);
        let mut view = crate::scene::DinderView {
            front: self.front().into(), back: self.shown[usize::from(self.front_is_first)].clone(),
            chosen: self.chosen, busy: self.motion.is_some(), ..Default::default()
        };
        if self.chosen {
            view.y = 1080.0 * ease(elapsed, 500.0);
        } else if view.busy && elapsed >= 810 {
            std::mem::swap(&mut view.front, &mut view.back);
            view.back_x = -1920.0 * (1.0 - ease(elapsed - 810, 100.0));
        } else if view.busy {
            view.front_x = -1920.0 * ease(elapsed.saturating_sub(10), 800.0);
        }
        view
    }

    
    pub fn front(&self) -> &str {
        &self.shown[if self.front_is_first { 0 } else { 1 }]
    }

    
    pub fn nope(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        if self.chosen {
            return false;
        }
        if self.index + 3 > self.cards.len() {
            self.index = 0;
            shuffle(&mut self.cards, roll);
        }
        let slot = if self.front_is_first { 0 } else { 1 };
        self.shown[slot] = self.cards[self.index + 2].clone();
        self.front_is_first = !self.front_is_first;
        self.index += 1;
        true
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
    fn card_files_exist() {
        let root = env!("CARGO_MANIFEST_DIR");
        let f = card_files();
        assert_eq!(f.len(), 6);
        for c in f {
            assert!(std::path::Path::new(&format!("{root}/assets/tinder/{c}")).exists(), "{c}");
        }
    }
}
