use super::get_time;
use needy::game::Game;

fn localize_rows<'a>(
    messages: impl Iterator<Item = &'a (bool, String)>,
    lang: needy::stream::Lang,
) -> Vec<(bool, String)> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static TYPES: OnceLock<HashMap<String, String>> = OnceLock::new();
    messages
        .map(|(ame, raw)| {
            let localized = raw.strip_prefix("\u{1}stamp:").and_then(|file| {
                let types = TYPES.get_or_init(|| {
                    let table: HashMap<String, HashMap<String, String>> =
                        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/stamps.json"))).unwrap();
                    let mut types = HashMap::new();
                    for (kind, variants) in table {
                        for file in variants.into_values() {
                            types.insert(file, kind.clone());
                        }
                    }
                    types
                });
                needy::scene::stamp_file_type(types.get(file)?, lang)
            });
            (
                *ame,
                localized.map_or_else(|| raw.clone(), |file| format!("\u{1}stamp:{file}")),
            )
        })
        .collect()
}

#[test]
fn jine_view_relocalizes_stamps_without_rewriting_history() {
    use needy::stream::Lang::{Jp, Ru};
    let history = |lang| {
        vec![
            (
                false,
                format!("\u{1}stamp:{}", needy::scene::stamp_file(0, lang).unwrap()),
            ),
            (
                true,
                format!(
                    "\u{1}stamp:{}",
                    needy::scene::stamp_file_type("AmeStamp_zzz", lang).unwrap()
                ),
            ),
            (true, "\u{1}stamp:unknown.png".into()),
            (false, "ok_5.png".into()),
        ]
    };
    let saved = history(Jp);
    assert_ne!(saved, history(Ru));
    assert_eq!(localize_rows(saved.iter(), Ru), history(Ru));
    assert_eq!(localize_rows(saved.iter(), Jp), saved);
}

const JINE_PAGE: usize = 25;
const JINE_PAGE_DELAY: f64 = 0.020;
const RESTORED_BIRTH: f64 = f64::NEG_INFINITY;

fn receipt_delay(raw: &str) -> f64 {
    let seconds = match raw.strip_prefix("\u{1}line:Ending_Futaride_JINE005_Option") {
        Some("004" | "005" | "006") => 3.0,
        Some("007" | "008" | "009") => 300.0,
        _ => 1.0,
    };
    needy::scene::JINE_MSG_FADE_SEC + seconds
}

#[derive(PartialEq)]
enum Reactions {
    Hidden,
    Stamps,
    Freeform,
    Options(Vec<String>),
}

#[derive(Default)]
pub(super) struct ChatHistory {
    pub(super) fade: needy::scene::JineReactionFade,
    pub(super) show_latest: bool,
    first: Option<usize>,
    older_requested: bool,
    load_at: Option<f64>,
    opened_len: usize,
    cell_births: std::collections::BTreeMap<usize, f64>,
    reactions: Option<Reactions>,
    bottom: Option<(u64, f32)>,
}

impl ChatHistory {
    pub(super) fn load_page(
        &mut self,
        messages: &[(bool, String)],
        births: &[f64],
        now: f64,
        older: bool,
        lines: &needy::master::Table,
        images: &mut Vec<String>,
    ) -> needy::scene::JineView {
        let previous = self.first.unwrap_or(messages.len()).min(messages.len());
        self.visible_start(messages.len(), older);
        let page = self.page(messages, births, now);
        for index in self.first.unwrap_or(previous)..previous {
            let (ame, raw) = &messages[index];
            if !ame || births.get(index) != Some(&RESTORED_BIRTH) {
                continue;
            }
            if let Some(file) = raw
                .strip_prefix("\u{1}line:")
                .and_then(|id| super::endings::line_image(lines, id))
            {
                images.push(file);
            }
        }
        page
    }

    fn visible_indices<'a>(&self, messages: &'a [(bool, String)]) -> impl Iterator<Item = usize> + 'a {
        let first = self.first.unwrap_or(0);
        let newest = self.opened_len.saturating_sub(JINE_PAGE);
        (first..messages.len()).filter(move |&idx| {
            let kind = messages[idx].1.strip_prefix('\u{1}').and_then(|s| s.split_once(':'));
            idx >= newest || !matches!(kind, Some(("day" | "part" | "sep" | "sepline", _)))
        })
    }

    pub(super) fn page(&mut self, messages: &[(bool, String)], births: &[f64], now: f64) -> needy::scene::JineView {
        if let Some(first) = self.first {
            self.cell_births.entry(first).or_insert(now);
        }
        if std::mem::take(&mut self.older_requested) {
            self.load_at.get_or_insert(now + JINE_PAGE_DELAY);
        }
        if self.load_at.is_some_and(|deadline| now >= deadline) {
            self.load_at = None;
            self.first = self.first.map(|first| first.saturating_sub(JINE_PAGE));
            if let Some(first) = self.first {
                self.cell_births.insert(first, now);
            }
        }
        let first = self.first.unwrap_or(0);
        let receipts = self.read_receipts(messages, births, now);
        let mut page = needy::scene::JineView {
            now,
            ..Default::default()
        };
        page.msgs = localize_rows(
            self.visible_indices(messages).map(|idx| {
                let created = self
                    .cell_births
                    .range(..=idx)
                    .next_back()
                    .filter(|_| idx < self.opened_len);
                page.births.push(
                    created
                        .map(|(_, at)| *at)
                        .or_else(|| births.get(idx).copied())
                        .unwrap_or(now - 10.0),
                );
                page.read_receipts.push(receipts[idx - first]);
                &messages[idx]
            }),
            needy::settings::current_lang(),
        );
        page
    }

    pub(super) fn read_receipts(&self, messages: &[(bool, String)], births: &[f64], now: f64) -> Vec<bool> {
        let first = self.first.unwrap_or(0);
        let newest = self.opened_len.saturating_sub(JINE_PAGE);
        messages
            .iter()
            .enumerate()
            .skip(first)
            .map(|(idx, (ame, raw))| {
                !ame && idx >= newest
                    && births
                        .get(idx)
                        .map_or(idx < self.opened_len, |born| now >= born + receipt_delay(raw))
            })
            .collect()
    }

    pub(super) fn sync_reactions(
        &mut self,
        options: &[String],
        input: bool,
        stamps_hidden: bool,
        len: usize,
        completed: bool,
        now: u64,
        scroll: f32,
        limit: f32,
    ) {
        let next = if input {
            Reactions::Freeform
        } else if !options.is_empty() {
            if matches!(&self.reactions, Some(Reactions::Options(prev)) if prev == options) {
                return;
            }
            Reactions::Options(options.to_vec())
        } else if stamps_hidden {
            Reactions::Hidden
        } else {
            Reactions::Stamps
        };
        if self.reactions.is_some() && self.reactions.as_ref() != Some(&next) {
            if Self::follow_latest(len, completed, scroll, limit) {
                self.to_latest(now, scroll);
            } else {
                self.show_latest = true;
            }
        }
        self.reactions = Some(next);
    }

    pub(super) fn receive(
        &mut self,
        messages: &[(bool, String)],
        previous_len: usize,
        completed: bool,
        now: u64,
        scroll: f32,
        old_limit: f32,
        width: f32,
        content_height: f32,
    ) -> f32 {
        let first = self.first.unwrap_or(0);
        if previous_len == 0 || previous_len <= first || previous_len >= messages.len() {
            self.bottom = None;
            self.show_latest = false;
            return 0.0;
        }
        if old_limit == 0.0 && messages[previous_len..].iter().any(|(_, raw)| !Self::long_line(raw)) {
            self.to_latest(now, 0.0);
            return 0.0;
        }
        let rows = localize_rows(
            self.visible_indices(&messages[..previous_len]).map(|i| &messages[i]),
            needy::settings::current_lang(),
        );
        let previous_height = needy::scene::jine_content_height(&rows, width);
        let anchored = scroll + (content_height - previous_height).max(0.0);
        for end in previous_len + 1..=messages.len() {
            if Self::follow_new_message(&messages[..end], completed, scroll, old_limit) {
                self.to_latest(now, anchored);
            } else if !Self::long_line(&messages[end - 1].1) {
                self.show_latest = true;
            }
        }
        anchored
    }

    fn long_line(raw: &str) -> bool {
        matches!(
            raw.strip_prefix("\u{1}line:Event_LongLINE"),
            Some("001" | "002" | "003" | "004" | "005")
        )
    }

    pub(super) fn follow_new_message(messages: &[(bool, String)], completed: bool, scroll: f32, limit: f32) -> bool {
        let Some((ame, raw)) = messages.last() else { return true };
        if Self::long_line(raw) {
            return false;
        }
        !ame || Self::follow_latest(messages.len(), completed, scroll, limit)
    }

    fn follow_latest(len: usize, completed: bool, scroll: f32, limit: f32) -> bool {
        completed || len <= 20 || scroll <= limit * 0.15
    }

    pub(super) fn visible_start(&mut self, len: usize, older: bool) -> usize {
        if len < self.opened_len {
            *self = Self::default();
        }
        if self.first.is_none() {
            self.opened_len = len;
        }
        let newest = len.saturating_sub(JINE_PAGE);
        let first = self.first.get_or_insert(newest);
        *first = (*first).min(newest);
        self.older_requested = older && *first > 0 && self.load_at.is_none();
        *first
    }

    pub(super) fn to_latest(&mut self, now: u64, scroll: f32) {
        self.show_latest = false;
        self.bottom = (scroll > 0.0).then_some((now, scroll));
    }

    pub(super) fn update(&mut self, now: u64, scroll: f32, delta: f32) -> f32 {
        if delta != 0.0 {
            self.bottom = None;
            return scroll + delta;
        }
        let Some((start, from)) = self.bottom else {
            return scroll;
        };
        let elapsed = now.saturating_sub(start);
        if elapsed >= 150 {
            self.bottom = None;
            return 0.0;
        }
        let t = elapsed as f32 / 150.0;
        from * (1.0 - t * t)
    }
}

#[test]
fn restored_chat_recovers_photos_only_when_their_page_loads() {
    let lines = needy::master::line();
    let mut game = Game::new();
    let mut history = vec![(true, "old".to_owned()); 30];
    history[1].1 = jine_token(&lines, "LineWeekDay022", "");
    history[5].1 = jine_token(&lines, "Event_Flower_JINE001", "");
    history[6].1 = jine_token(&lines, "LineWeekDay121", "");
    history[7] = (false, jine_token(&lines, "Event_Test_JINE001", ""));
    game.desktop_history.jine = history.clone();
    let (mut messages, mut births, mut images) = (vec![], vec![], vec![]);
    restore_history(
        &mut game,
        &mut messages,
        &mut births,
        &mut None,
        &mut Default::default(),
    );
    let mut chat = ChatHistory::default();
    chat.load_page(&messages, &births, 0., true, &lines, &mut images);
    assert_eq!(images, ["hana"]);
    chat.load_page(&messages, &births, 0.019, false, &lines, &mut images);
    assert_eq!(images, ["hana"]);
    chat.load_page(&messages, &births, 0.020, false, &lines, &mut images);
    chat.load_page(&messages, &births, 0.021, false, &lines, &mut images);
    assert_eq!(images, ["hana", "juuen"]);
    assert_eq!(messages, history);
    assert!(game.notifications.is_empty());
}

#[test]
fn jine_history_fades_once_per_loaded_page_without_retiming_live_replies() {
    let mut chat = ChatHistory::default();
    let mut messages = vec![(false, "reply".to_owned()); 26];
    let mut births = vec![RESTORED_BIRTH; 26];
    chat.visible_start(26, true);
    let opened = chat.page(&messages, &births, 5.0);
    assert_eq!(opened.births, [5.0; 25]);
    assert_eq!(opened.read_receipts, [true; 25]);
    messages.push((false, "live".into()));
    births.push(5.01);
    chat.visible_start(27, false);
    for now in [5.03, 5.2, 7.0] {
        let page = chat.page(&messages, &births, now);
        assert_eq!(page.births[0], 5.03);
        assert_eq!(page.births[1..26], [5.0; 25]);
        assert_eq!(page.births[26], 5.01);
        assert_eq!(page.read_receipts[26], now >= 6.41);
        assert!(!page.read_receipts[0]);
    }
}

#[test]
fn paged_jine_skips_only_old_separators_and_keeps_receipt_indices() {
    let mut chat = ChatHistory::default();
    let mut messages = vec![(false, "text".to_string()); 30];
    for (i, kind) in ["day", "part", "sep", "sepline"].iter().enumerate() {
        messages[i].1 = format!("\u{1}{kind}:1");
    }
    messages[5] = (true, "\u{1}day:2".into());
    let births: Vec<_> = (0..30).map(f64::from).collect();
    chat.visible_start(30, false);
    chat.visible_start(30, true);
    assert_eq!(chat.page(&messages, &births, 30.0).msgs.len(), 25);
    let page = chat.page(&messages, &births, 31.0);
    assert_eq!(page.msgs, messages[4..]);
    assert_eq!(page.births[0], 31.0);
    assert_eq!(page.births[1..], [30.0; 25]);
    assert_eq!(page.read_receipts[..3], [false, false, true]);
    assert_eq!(page.read_receipts.len(), 26);
}

#[test]
fn jine_live_receipts_wait_for_each_fade_and_message_delay() {
    let mut chat = ChatHistory::default();
    chat.visible_start(0, false);
    let mut messages = vec![
        (false, "hello".into()),
        (false, "\u{1}stamp:ok.png".into()),
        (false, "Ending_Futaride_JINE005_Option009".into()),
        (false, "\u{1}line:Ending_Futaride_JINE005_Option003".into()),
    ];
    for i in 4..=9 {
        messages.push((false, format!("\u{1}line:Ending_Futaride_JINE005_Option{i:03}")));
    }
    messages.push((true, "incoming".into()));
    let births: Vec<_> = (0..messages.len()).map(|i| i as f64).collect();
    chat.visible_start(messages.len(), false);
    for (idx, delay) in [1.4, 1.4, 1.4, 1.4, 3.4, 3.4, 3.4, 300.4, 300.4, 300.4]
        .into_iter()
        .enumerate()
    {
        let deadline = births[idx] + delay;
        assert!(!chat.read_receipts(&messages, &births, deadline - 0.001)[idx]);
        assert!(chat.read_receipts(&messages, &births, deadline)[idx]);
    }
    assert!(!chat.read_receipts(&messages, &births, 500.0)[10]);
}

#[test]
fn jine_restored_receipts_distinguish_newest_paged_and_live_rows() {
    let mut chat = ChatHistory::default();
    let row = (false, "\u{1}line:Ending_Futaride_JINE005_Option009".to_owned());
    let mut messages = vec![row.clone(); 30];
    let mut births = vec![RESTORED_BIRTH; 30];
    assert_eq!(chat.visible_start(30, false), 5);
    assert_eq!(chat.read_receipts(&messages, &births, 0.0), vec![true; 25]);
    messages.push(row);
    births.push(1.0);
    assert_eq!(chat.visible_start(31, true), 5);
    chat.page(&messages, &births, 0.9);
    chat.page(&messages, &births, 1.0);
    let read = chat.read_receipts(&messages, &births, 1.0);
    assert_eq!(&read[..5], &[false; 5]);
    assert_eq!(&read[5..30], &[true; 25]);
    assert!(!read[30]);
    let later = chat.read_receipts(&messages, &births, 500.0);
    assert_eq!(&later[..5], &[false; 5]);
    assert!(later[30]);
    let mut reopened = ChatHistory::default();
    reopened.visible_start(31, false);
    let page = reopened.page(&messages, &births, 1.0);
    assert_eq!(&page.read_receipts[..24], &[true; 24]);
    assert!(!page.read_receipts[24]);
    assert!(reopened.page(&messages, &births, 301.4).read_receipts[24]);
}

#[test]
fn jine_paging_during_live_delay_never_starts_an_old_receipt() {
    let mut chat = ChatHistory::default();
    let reply = (false, "reply".to_owned());
    let mut messages = vec![reply.clone(); 26];
    let mut births = vec![RESTORED_BIRTH; 26];
    chat.visible_start(26, true);
    assert_eq!(chat.page(&messages, &births, 0.0).read_receipts, vec![true; 25]);
    messages.push(reply);
    births.push(0.01);
    chat.visible_start(27, false);
    for (now, live_read) in [(0.02, false), (1.405, false), (1.415, true), (600.0, true)] {
        let page = chat.page(&messages, &births, now);
        assert!(!page.read_receipts[0]);
        assert_eq!(page.read_receipts[1..26], [true; 25]);
        assert_eq!(page.read_receipts[26], live_read);
    }
}

#[test]
fn jine_reopening_resets_scroll_but_keeps_live_read_deadlines() {
    let mut messages = vec![(true, "old".to_owned()); 50];
    let mut births = vec![RESTORED_BIRTH; 50];
    let mut chat = ChatHistory::default();
    chat.visible_start(50, true);
    chat.page(&messages, &births, 0.0);
    assert_eq!(chat.page(&messages, &births, 0.020).msgs.len(), 50);
    for raw in [
        "reply",
        "\u{1}line:Ending_Futaride_JINE005_Option004",
        "\u{1}line:Ending_Futaride_JINE005_Option007",
    ] {
        messages.push((false, raw.into()));
        births.push(10.0);
    }
    chat.visible_start(53, false);
    assert_eq!(&chat.page(&messages, &births, 10.4).read_receipts[50..], &[false; 3]);
    for (now, expected) in [
        (11.399, [false, false, false]),
        (11.4, [true, false, false]),
        (13.4, [true, true, false]),
        (310.4, [true, true, true]),
    ] {
        let mut reopened = ChatHistory::default();
        assert_eq!(reopened.visible_start(53, false), 28);
        let page = reopened.page(&messages, &births, now);
        assert_eq!(&page.read_receipts[22..], &expected);
        assert_eq!(
            reopened.receive(&messages, 0, false, 0, 800.0, 900.0, 400.0, 2000.0),
            0.0
        );
        assert!(!reopened.show_latest);
    }
}

#[test]
fn jine_reaction_changes_follow_once_without_forcing_distant_history() {
    let mut chat = ChatHistory::default();
    chat.sync_reactions(&[], false, false, 21, false, 0, 60.0, 100.0);
    assert!(!chat.show_latest);
    let options = ["option".to_string()];
    chat.sync_reactions(&options, false, false, 21, false, 100, 16.0, 100.0);
    assert!(chat.show_latest);
    chat.to_latest(120, 0.0);
    chat.sync_reactions(&options, false, false, 21, false, 130, 60.0, 100.0);
    assert!(!chat.show_latest);
    chat.sync_reactions(&["next".into()], false, false, 21, false, 150, 15.0, 100.0);
    assert_eq!(chat.update(225, 15.0, 0.0), 11.25);
    chat.sync_reactions(&[], true, false, 21, true, 300, 60.0, 100.0);
    chat.sync_reactions(&[], true, false, 21, true, 375, 45.0, 100.0);
    assert_eq!(chat.update(450, 45.0, 0.0), 0.0);
    chat.sync_reactions(&[], false, true, 21, false, 500, 60.0, 100.0);
    assert!(chat.show_latest);
    chat.sync_reactions(&[], false, false, 20, false, 600, 60.0, 100.0);
    assert!(!chat.show_latest);
    assert_eq!(chat.update(750, 60.0, 0.0), 0.0);
}

#[test]
fn jine_batched_delivery_keeps_scroll_and_latest_button_in_order() {
    let mut chat = ChatHistory::default();
    let mut messages = vec![(true, "old".to_owned()); 19];
    chat.visible_start(19, false);
    messages.push((true, "\u{1}part:1".into()));
    messages.push((true, "incoming".into()));
    let height = needy::scene::jine_content_height(&messages, 400.0);
    let start = chat.receive(&messages, 19, false, 100, 500.0, 1000.0, 400.0, height);
    assert!(chat.show_latest);
    assert_eq!(chat.update(175, start, 0.0), start * 0.75);

    messages.push((true, "incoming".into()));
    messages.push((false, "reply".into()));
    messages.push((true, "\u{1}line:Event_LongLINE001".into()));
    let height = needy::scene::jine_content_height(&messages, 400.0);
    let start = chat.receive(&messages, 21, false, 200, 500.0, 1000.0, 400.0, height);
    assert!(!chat.show_latest);
    assert_eq!(chat.update(350, start, 0.0), 0.0);
}

#[test]
fn latest_button_requires_delivery_while_reading_older_messages() {
    let mut chat = ChatHistory::default();
    let mut messages = vec![(true, "old".to_owned()); 25];
    chat.visible_start(messages.len(), false);
    chat.update(100, 0.0, 500.0);
    assert!(!chat.show_latest);
    messages.push((true, "\u{1}line:Event_LongLINE001".into()));
    chat.receive(&messages, 25, false, 200, 500.0, 1000.0, 400.0, 2000.0);
    assert!(!chat.show_latest);
    messages.push((true, "new".into()));
    chat.receive(&messages, 26, false, 300, 500.0, 1000.0, 400.0, 2100.0);
    assert!(chat.show_latest);
    chat.to_latest(400, 500.0);
    assert!(!chat.show_latest);
}

#[test]
fn chat_history_opens_at_latest_even_for_longline() {
    let messages = vec![(true, "\u{1}line:Event_LongLINE001".into()); 70];
    let mut chat = ChatHistory::default();
    assert_eq!(chat.visible_start(messages.len(), false), 45);
    assert_eq!(chat.receive(&messages, 0, false, 10, 0.0, 0.0, 400.0, 2000.0), 0.0);
}

#[test]
fn chat_history_follow_animates_from_the_previous_viewport() {
    let mut chat = ChatHistory::default();
    let mut messages = vec![(true, "old".into()); 25];
    chat.visible_start(25, false);
    let height = |rows: &[(bool, String)]| needy::scene::jine_content_height(rows, 400.0);
    let old = height(&messages);
    messages.push((true, "\u{1}part:1".into()));
    messages.push((true, "new".into()));
    let total = height(&messages);
    let start = chat.receive(&messages, 25, false, 100, 0.0, old - 300.0, 400.0, total);
    assert_eq!(start, total - old);
    assert!(start > 0.0);
    assert_eq!(chat.update(175, start, 0.0), start * 0.75);
    assert_eq!(chat.update(250, start, 0.0), 0.0);
    assert!(!chat.show_latest);

    messages.push((false, "reply".into()));
    let next = height(&messages);
    let start = chat.receive(&messages, 27, false, 300, 500.0, total - 300.0, 400.0, next);
    assert_eq!(start, 500.0 + (next - total));
    assert_eq!(chat.update(300, start, 20.0), start + 20.0);
    assert_eq!(chat.update(450, start + 20.0, 0.0), start + 20.0);
}

#[test]
fn chat_history_page_and_delivery_preserve_only_appended_height() {
    let mut messages = vec![(true, "hello".into()); 70];
    let mut chat = ChatHistory::default();
    chat.visible_start(70, false);
    messages[21].1 = "\u{1}day:4".into();
    chat.visible_start(70, true);
    chat.page(&messages, &[], 0.0);
    messages.push((true, "new".into()));
    chat.visible_start(71, false);
    let page = chat.page(&messages, &[], 0.020);
    assert_eq!(page.msgs.len(), 50);
    let height = |end| needy::scene::jine_content_height(&page.msgs[..end], 400.0);
    let scroll = chat.receive(&messages, 70, false, 100, 800.0, 800.0, 400.0, height(50));
    assert!(scroll > 800.0);
    assert_eq!(scroll, 800.0 + (height(50) - height(49)));
    assert_eq!(chat.update(100, scroll, 40.0), scroll + 40.0);
    messages[69].0 = false;
    chat.receive(&messages, 69, false, 150, scroll, 900.0, 400.0, 3000.0);
    assert_eq!(chat.update(300, scroll, 0.0), 0.0);
}

#[test]
fn jine_longline_preserves_position_even_near_bottom() {
    let mut messages = vec![(true, String::new()); 20];
    let follow = ChatHistory::follow_new_message;
    assert!(follow(&messages, false, 90.0, 100.0));
    for i in 1..=5 {
        messages.push((true, format!("\u{1}line:Event_LongLINE{i:03}")));
        assert!(!follow(&messages, false, 0.0, 100.0));
    }
    messages.push((true, "\u{1}line:Event_LongLINE006".into()));
    assert!(follow(&messages, false, 15.0, 100.0));
    assert!(!follow(&messages, false, 16.0, 100.0));
    assert!(follow(&messages, true, 90.0, 100.0));
    messages.push((false, "\u{1}stamp:ok.png".into()));
    assert!(follow(&messages, false, 90.0, 100.0));
}

#[test]
fn chat_history_pages_back_and_allows_interrupting_scroll() {
    let mut chat = ChatHistory::default();
    let messages: Vec<_> = (0..68).map(|i| (true, i.to_string())).collect();
    assert_eq!(chat.visible_start(67, false), 42);
    assert_eq!(chat.visible_start(68, false), 42);
    chat.visible_start(68, true);
    assert_eq!(chat.page(&messages, &[], 0.0).msgs, messages[42..]);
    chat.visible_start(68, true);
    assert_eq!(chat.page(&messages, &[], 0.019).msgs, messages[42..]);
    assert_eq!(chat.page(&messages, &[], 0.020).msgs, messages[17..]);
    assert_eq!(chat.update(20, 400.0, 0.0), 400.0);
    chat.visible_start(68, true);
    chat.page(&messages, &[], 0.025);
    assert_eq!(chat.page(&messages, &[], 0.046).msgs, messages);
    assert_eq!(chat.visible_start(68, true), 0);
    chat.to_latest(50, 400.0);
    assert_eq!(chat.update(125, 400.0, 0.0), 300.0);
    assert_eq!(chat.update(130, 300.0, 20.0), 320.0);
    assert_eq!(chat.update(250, 320.0, 0.0), 320.0);
    chat.to_latest(250, 320.0);
    assert_eq!(chat.update(400, 320.0, 0.0), 0.0);
}

#[test]
fn jine_replacing_history_cancels_loading_and_repairs_birth_indices() {
    let mut chat = ChatHistory::default();
    let mut messages = vec![(false, "old".to_owned()); 60];
    chat.visible_start(60, true);
    chat.page(&messages, &[], 0.0);
    messages.truncate(30);
    chat.visible_start(30, false);
    let mut births = vec![RESTORED_BIRTH; 29];
    let page = chat.page(&messages, &births, 1.0);
    assert_eq!(page.msgs.len(), 25);
    assert_eq!(page.births.len(), 25);
    assert_eq!(page.births, [1.0; 25]);
    assert_eq!(page.read_receipts, vec![true; 25]);
    let mut game = Game::new();
    let mut part = Some(1);
    for now in [2.0, 3.0] {
        push_jine_msg_at(
            &mut game,
            &mut messages,
            &mut births,
            &mut part,
            1,
            false,
            "new".into(),
            now,
        );
        assert_eq!(births.len(), messages.len());
        assert_eq!(births.last(), Some(&now));
        births.push(99.0);
    }
    let page = chat.page(&messages, &births, 3.5);
    assert_eq!(&page.births[25..], &[2.0, 3.0]);
    assert_eq!(&page.read_receipts[25..], &[true, false]);
}

pub(super) fn restore_history(
    game: &mut Game,
    messages: &mut Vec<(bool, String)>,
    births: &mut Vec<f64>,
    part: &mut Option<i32>,
    timeline: &mut needy::poketter::Timeline,
) {
    let history = std::mem::take(&mut game.desktop_history);
    game.notifications
        .localize_restored(needy::settings::current_lang(), game.tweet_queue.len());
    *messages = history.jine;
    births.clear();
    births.resize(messages.len(), RESTORED_BIRTH);
    *part = restored_part(messages);
    *timeline = needy::poketter::Timeline {
        tweets: history.tweets,
        ..Default::default()
    };
}

fn restored_part(messages: &[(bool, String)]) -> Option<i32> {
    messages
        .iter()
        .rev()
        .find_map(|(_, text)| {
            text.strip_prefix('\u{1}')?
                .split_once(':')
                .and_then(|(kind, value)| matches!(kind, "part" | "day").then_some((kind, value)))
        })
        .and_then(|(kind, value)| if kind == "part" { value.parse().ok() } else { None })
}

#[test]
fn restored_part_survives_event_separators_but_stops_at_a_new_day() {
    let mut game = Game::new();
    let mut messages = vec![(true, "\u{1}day:4".into())];
    let mut births = vec![0.0];
    for (part, now) in [(0, 1.0), (0, 2.0), (2, 3.0), (2, 4.0)] {
        let mut tag = restored_part(&messages);
        push_jine_msg_at(
            &mut game,
            &mut messages,
            &mut births,
            &mut tag,
            part,
            false,
            "reply".into(),
            now,
        );
        if now == 1.0 {
            messages.push((true, "\u{1}sepline:event".into()));
            births.push(1.5);
        }
        if now == 3.0 {
            messages.push((true, "\u{1}day:5".into()));
            births.push(3.5);
        }
    }
    let markers: Vec<_> = messages
        .iter()
        .zip(&births)
        .filter_map(|((_, raw), &at)| raw.strip_prefix("\u{1}part:").map(|part| (part, at)))
        .collect();
    assert_eq!(markers, [("0", 1.0), ("2", 3.0), ("2", 4.0)]);
    assert_eq!(births.len(), messages.len());
}

pub(super) fn jine_notify_text(raw: &str) -> Option<String> {
    let text = if let Some(id) = raw.strip_prefix("\u{1}line:") {
        needy::scene::jine_line_text_lang(id, needy::settings::current_lang())
    } else if raw.starts_with('\u{1}') {
        return None;
    } else {
        raw.to_string()
    };
    let text = needy::scene::strip_rich(&text);
    (!text.trim().is_empty()).then_some(text)
}

pub(super) fn push_jine_msg(
    g: &mut Game,
    msgs: &mut Vec<(bool, String)>,
    births: &mut Vec<f64>,
    part_tag: &mut Option<i32>,
    part: i32,
    from_ame: bool,
    text: String,
) {
    push_jine_msg_at(g, msgs, births, part_tag, part, from_ame, text, get_time());
}

pub(super) fn push_jine_msg_at(
    g: &mut Game,
    msgs: &mut Vec<(bool, String)>,
    births: &mut Vec<f64>,
    part_tag: &mut Option<i32>,
    part: i32,
    from_ame: bool,
    text: String,
    now: f64,
) {
    births.resize(msgs.len(), RESTORED_BIRTH);
    if *part_tag != Some(part) {
        msgs.push((true, format!("\u{1}part:{part}")));
        births.push(now);
        *part_tag = Some(part);
    }
    let note = from_ame.then(|| jine_notify_text(&text)).flatten();
    msgs.push((from_ame, text));
    births.push(now);
    if let Some(note) = note {
        let mut n = std::mem::take(&mut g.notifications);
        n.on_jine_message(g, false, &note);
        g.notifications = n;
    }
}

pub(super) fn jine_token(t: &needy::master::Table, id: &str, fallback: &str) -> String {
    if t.find(id).is_some() {
        format!("\u{1}line:{id}")
    } else {
        fallback.to_string()
    }
}

pub(super) fn jine_hold_ms(text: &str, lang: needy::stream::Lang) -> u32 {
    use needy::stream::Lang::*;
    let per = match lang {
        Jp => 180,
        Cn | Ko | Tw => 200,
        _ => 120,
    };
    text.encode_utf16().count() as u32 * per
}

pub(super) fn jine_delay_ms(raw: &str, lang: needy::stream::Lang) -> u32 {
    use needy::stream::Lang::*;
    if let Some(id) = raw.strip_prefix("\u{1}line:") {
        let source = match lang {
            Jp => Jp,
            Cn | Ko | Tw => Cn,
            _ => En,
        };
        jine_hold_ms(&needy::scene::jine_line_text_lang(id, source), lang)
    } else {
        jine_hold_ms(raw, lang)
    }
}

pub(super) fn jine_click_skips(click: bool, ui_click: bool) -> bool {
    click && !ui_click
}

pub(super) fn reset_jine_conversation(
    msgs: &mut Vec<(bool, String)>,
    births: &mut Vec<f64>,
    opts: &mut Vec<String>,
    part: &mut Option<i32>,
    scroll: &mut f32,
) {
    msgs.clear();
    births.clear();
    opts.clear();
    *part = None;
    *scroll = 0.0;
}
