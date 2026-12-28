use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct Messages {
    pending: VecDeque<(String, u64)>,
    due: u64,
}

impl Messages {
    pub(super) fn schedule(&mut self, lines: Vec<String>, now: u64, hold: impl Fn(&str) -> u64) {
        self.due = now
            + if lines.first().is_some_and(|id| id.ends_with("014")) {
                1000
            } else {
                0
            };
        let mut repeats = 0;
        let zero = lines.iter().any(|id| id.ends_with("013"));
        self.pending = lines
            .into_iter()
            .map(|id| {
                let delay = match id.rsplit_once("JINE").map(|(_, suffix)| suffix) {
                    Some("008") => {
                        repeats += 1;
                        match repeats {
                            1..=4 => 500,
                            5..=8 => 300,
                            19 => hold(&id) + 4400,
                            _ => hold(&id),
                        }
                    }
                    Some("009") if zero => hold(&id) + 2200,
                    Some("009") => hold(&id) + 1100,
                    Some("010" | "011") => 4400,
                    Some("013") => hold(&id) + 4400,
                    Some("014") => hold(&id) + 1000,
                    _ => 0,
                };
                (id, delay)
            })
            .collect();
    }

    pub(super) fn next(&mut self, now: u64) -> Option<String> {
        if now < self.due {
            return None;
        }
        let (id, delay) = self.pending.pop_front()?;
        self.due = now + delay;
        Some(id)
    }

    pub(super) fn pending(&self) -> bool {
        !self.pending.is_empty()
    }
}

#[test]
fn failure_waits_for_the_last_message() {
    let mut messages = Messages::default();
    let mut lines = vec!["Ending_Kyouizon_JINE008".to_string(); 19];
    lines.extend((9..=12).map(|i| format!("Ending_Kyouizon_JINE{i:03}")));
    messages.schedule(lines, 0, |_| 100);
    let mut sent = vec![];
    for now in 0..25000 {
        if messages.next(now).is_some() {
            sent.push(now);
        }
    }
    assert_eq!(&sent[..9], &[0, 500, 1000, 1500, 2000, 2300, 2600, 2900, 3200]);
    assert_eq!(&sent[19..], &[8700, 9900, 14300, 18700]);
    assert!(!messages.pending());
}
