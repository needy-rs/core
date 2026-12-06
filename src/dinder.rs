/// Колода карточек Dinder (`TinderView`): две карточки на экране, «Nope» меняет верхнюю.
#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<String>,
    index: usize,
    /// Две видимые карточки (`_Otoko1`, `_Otoko2`).
    pub shown: [String; 2],
    /// Какая карточка сейчас сверху (`isOmote`: true — первая).
    pub front_is_first: bool,
    pub chosen: bool,
}

/// `shuffleOtoko`: для каждого `i` меняем с `i + floor(rand * (n - i))`.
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
            return None; // `otoko[index + 2]` требует минимум 3 карточки
        }
        shuffle(&mut cards, roll);
        let shown = [cards[0].clone(), cards[1].clone()];
        Some(Self { cards, index: 0, shown, front_is_first: true, chosen: false })
    }

    /// Верхняя (видимая игроку) карточка.
    pub fn front(&self) -> &str {
        &self.shown[if self.front_is_first { 0 } else { 1 }]
    }

    /// «Nope»: верхняя карточка уезжает, на её место (снизу) встаёт `cards[index + 2]`.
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

    /// «Like» (`OnChoosed`): кнопки скрыты, карточки уезжают вверх.
    pub fn like(&mut self) -> String {
        self.chosen = true;
        self.front().to_string()
    }
}

/// Файлы карточек из `assets/tinder/` (без значка `match`).
pub fn card_files() -> Vec<String> {
    let mut v: Vec<String> = ["beetle", "cameraman", "dog", "gorilla", "horse", "robot"].iter().map(|s| format!("tinder_{s}.png")).collect();
    v.sort();
    v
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
        // всегда берём последний элемент диапазона: [c0..c3] → c3 первым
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
        // верхняя c0 уехала, на её слот (первый) встала c2; сверху теперь вторая (c1)
        assert_eq!(d.shown, ["c2".to_string(), "c1".to_string()]);
        assert_eq!(d.front(), "c1");
        assert!(d.nope(&mut |_| 0));
        assert_eq!(d.shown, ["c2".to_string(), "c3".to_string()]);
        assert_eq!(d.front(), "c2");
        assert!(d.nope(&mut |_| 0)); // index=2: 2+3 <= 5 — ещё без перетасовки
        assert_eq!(d.shown[0], "c4");
        // index=3: 3+3 > 5 → индекс сбрасывается и колода тасуется (roll=0 → тот же порядок)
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
    fn card_files_exist() {
        let root = env!("CARGO_MANIFEST_DIR");
        let f = card_files();
        assert_eq!(f.len(), 6);
        for c in f {
            assert!(std::path::Path::new(&format!("{root}/assets/tinder/{c}")).exists(), "{c}");
        }
    }
}
