use needy::jine::FreeformPrompt;
use needy::poketter::{Timeline, TweetView};
use needy::runner::Runner;

#[derive(Default)]
pub(super) struct Chat {
    prompt: Option<FreeformPrompt>,
    due: u64,
    after: u32,
}

impl Chat {
    pub(super) fn skip_delay(&mut self, now: u64) {
        if self.due > now { self.due = now; }
    }

    pub(super) fn skip_suki(&mut self, runner: &mut Runner, input: &mut String) -> bool {
        if self.prompt != Some(FreeformPrompt::Suki10) || runner.resolve_pc(6000, None).is_none() { return false; }
        input.clear();
        self.prompt = None;
        true
    }

    pub(super) fn frame(&mut self, runner: &mut Runner, timeline: &mut Timeline, now: u64,
        send: bool, input: &mut String, sent: &mut Option<String>) -> bool {
        let Some(active) = runner.current.as_ref() else {
            *self = Self::default();
            return false;
        };
        let prompt = active.dialogue.as_ref().and_then(|d| d.pc_prompt());
        if self.prompt != prompt {
            self.prompt = prompt;
            self.due = now + prompt.map_or(0, |p| u64::from(p.open_delay_ms()));
        }
        if now < self.due { return true; }
        let Some(prompt) = prompt else { return false };
        let elapsed = now - self.due;
        let timeout = prompt.poll(elapsed, None).is_some();
        let body = (send && !timeout).then_some(input.as_str());
        if prompt == FreeformPrompt::Suki10 && !timeout {
            if send && !input.is_empty() { *sent = Some(std::mem::take(input)); }
            return false;
        }
        let Some(reply) = runner.resolve_pc(elapsed, body) else { return false };
        if let Some(text) = body {
            if reply.tweet_body {
                timeline.publish(TweetView {
                    id: "None".into(), day: Some(0), icon: String::new(), text: text.into(),
                    omote: true, image: String::new(), cmd: "None".into(), rt: 1, fav: 0, replies: vec![],
                });
            }
            *sent = Some(text.into());
        }
        input.clear();
        self.prompt = None;
        self.due = now + u64::from(reply.delay_ms);
        self.after = reply.after_ms;
        true
    }

    pub(super) fn advanced(&mut self, runner: &Runner, now: u64, hold: &mut u64) {
        if runner.current.as_ref().is_some_and(|a| a.finished()) && self.after != 0 {
            *hold = (*hold).max(now + u64::from(std::mem::take(&mut self.after)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use needy::dialogue::Step;
    use needy::game::Game;
    use needy::status::StatusType::Stress;

    fn say(r: &mut Runner) -> Vec<String> {
        let mut ids = vec![];
        while let Some(Step::Say(line)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() {
            ids.push(line.id.clone());
            assert!(r.advance());
        }
        ids
    }

    fn start(name: &str) -> (Game, Runner, Chat, Timeline) {
        let mut g = Game::new();
        g.status.set(Stress, 50);
        let mut r = Runner::new();
        r.enqueue(name);
        r.start_next_pc(&mut g).unwrap();
        say(&mut r);
        assert_eq!(g.status.get(Stress), 50);
        (g, r, Chat::default(), Timeline::default())
    }

    #[test]
    fn suki10_accepts_messages_until_timeout_or_skip_and_finishes_once() {
        for skip in [false, true] {
            let (mut g, mut r, mut chat, mut t) = start("Event_Suki10");
            let mut input = String::new();
            assert!(!chat.frame(&mut r, &mut t, 100, false, &mut input, &mut None));
            let mut sent = None;
            input.push_str("ok");
            chat.frame(&mut r, &mut t, 6099, true, &mut input, &mut sent);
            assert_eq!(sent.as_deref(), Some("ok"));
            assert!(!r.current.as_ref().unwrap().finished());
            if skip {
                assert!(chat.skip_suki(&mut r, &mut input));
            } else {
                assert!(chat.frame(&mut r, &mut t, 6100, true, &mut "late".into(), &mut None));
            }
            assert_eq!(say(&mut r), ["Event_Suki10_JINE002"]);
            r.finish(&mut g).unwrap();
            assert_eq!(g.status.get(Stress), 49);
        }
    }

    #[test]
    fn kuro_two_inputs_then_one_selected_branch() {
        let (mut g, mut r, mut chat, mut t) = start("Event_Kurorekishi");
        for (now, first) in [(0, 2), (1200, 6)] {
            let mut sent = None;
            assert!(chat.frame(&mut r, &mut t, now, true, &mut "abc".into(), &mut sent));
            assert_eq!(sent.as_deref(), Some("abc"));
            assert!(r.resolve_pc(0, Some("again")).is_none());
            assert!(chat.frame(&mut r, &mut t, now + 1099, false, &mut String::new(), &mut None));
            assert!(!chat.frame(&mut r, &mut t, now + 1100, false, &mut String::new(), &mut None));
            assert_eq!(say(&mut r), (first..first+4).map(|i| format!("Event_Kurorekisi{i:03}")).collect::<Vec<_>>());
        }
        r.choose(&mut g, 1).unwrap();
        assert_eq!(say(&mut r), ["Event_Kurorekisi011", "Event_Kurorekisi012"]);
        r.finish(&mut g).unwrap();
        assert_eq!(g.status.get(Stress), 48);
    }

    #[test]
    fn deadline_is_exclusive_and_never_echoes_a_late_send() {
        for elapsed in [5999, 6000] {
            let (mut g, mut r, mut chat, mut t) = start("YamiHi_SukiHi_4");
            let mut sent = None;
            let mut text = "yes".to_string();
            assert!(!chat.frame(&mut r, &mut t, 100, false, &mut text, &mut sent));
            assert!(chat.frame(&mut r, &mut t, 100 + elapsed, true, &mut text, &mut sent));
            assert_eq!(sent.is_some(), elapsed < 6000);
            let ids = say(&mut r);
            if elapsed < 6000 { assert_eq!(ids, ["YamiHi_SukiHi4_002", "YamiHi_SukiHi4_003", "YamiHi_SukiHi4_004"]); }
            else { assert_eq!(ids, ["YamiHi_SukiHi4_005", "YamiHi_SukiHi4_006"]); }
            r.finish(&mut g).unwrap();
            assert_eq!(g.status.get(Stress), if elapsed < 6000 { 48 } else { 52 });
        }
    }

    #[test]
    fn other_pc_events_resolve_once() {
        for (name, id, stress) in [
            ("Event_Fetish", "Event_Fetish_JINE002", 49),
            ("Event_Haikuwoyome", "Event_Haikuwoyome_JINE002", 48),
            ("Event_Instead", "Event_Instead_JINE002", 48),
            ("StressHi_FollowHi_1", "StHi_FollowHi1_004", 49),
            ("Event_Yandeiru", "Event_Yandeiru014", 46),
        ] {
            let (mut g, mut r, mut chat, mut t) = start(name);
            if name == "Event_Yandeiru" {
                for (idx, expected, trigger, before) in [(2, "004", "004", 50), (1, "007", "009", 49), (2, "012", "013", 48)] {
                    r.choose(&mut g, idx).unwrap();
                    assert_eq!(r.current.as_ref().unwrap().branch_duration_ms(), 1100);
                    assert_eq!(g.status.get(Stress), before);
                    let mut expected_stress = before;
                    for i in 0..2 {
                        let Some(Step::Say(line)) = r.current.as_ref().unwrap().dialogue.as_ref().unwrap().current() else { panic!() };
                        if i == 0 { assert!(line.id.ends_with(expected)); }
                        if line.id.ends_with(trigger) { expected_stress -= 1; }
                        r.begin_pc_line(&mut g);
                        r.begin_pc_line(&mut g);
                        assert_eq!(g.status.get(Stress), expected_stress);
                        assert!(r.advance());
                    }
                }
            }
            let mut body = "I LOVE YOU!".to_string();
            chat.frame(&mut r, &mut t, 0, false, &mut body, &mut None);
            assert!(chat.frame(&mut r, &mut t, 2200, true, &mut body, &mut None));
            r.begin_pc_line(&mut g);
            if name == "Event_Yandeiru" { assert_eq!(g.status.get(Stress), stress); }
            assert_eq!(say(&mut r), [id]);
            let mut hold = 0;
            chat.advanced(&r, 5000, &mut hold);
            assert_eq!(hold, if name == "StressHi_FollowHi_1" { 7200 } else { 0 });
            assert_eq!(t.tweets.len(), usize::from(name == "Event_Instead"));
            r.finish(&mut g).unwrap();
            assert_eq!(g.status.get(Stress), stress, "{name}");
        }
    }
}
