use super::{Session, Step, FAST};

#[derive(Default, Debug, Clone)]
pub(super) struct CueClock {
    deadline: u64,
    pub(super) caption: bool,
    pub(super) skip_after_caption: bool,
    waiting: bool,
    pub(super) hovering: bool,
}

impl Session {
    pub(super) fn clear_hover(&mut self) {
        if self.clock.hovering {
            self.clock.hovering = false;
            self.base_speed = self.start_speed;
        }
    }

    pub fn schedule_cue(&mut self, now: u64, step: &Step) {
        let yields = matches!(step.outs.as_slice(), [super::Out::Comment(_)]);
        self.clock.caption = step.typing.is_some() || yields;
        let duration = match step.typing {
            Some(t) => t.duration_ms() + FAST / 8,
            None if yields || self.queue.is_empty() => 0,
            None => step.delay_ms,
        };
        self.clock.deadline = now + u64::from(duration);
    }

    pub fn cue_ready(&mut self, now: u64, hovering: bool, paused: bool) -> bool {
        let hovering = hovering && self.active_reaction() && !self.delete_blocked;
        let clock = &mut self.clock;
        if clock.hovering != hovering {
            clock.hovering = hovering;
            self.base_speed = if hovering { 3500 } else { self.start_speed };
        }
        if now < clock.deadline {
            return false;
        }
        if std::mem::take(&mut clock.skip_after_caption) {
            self.queue.pop_front();
            clock.caption = false;
        }
        if self.queue.is_empty() {
            self.clear_hover();
            return true;
        }
        if clock.caption {
            clock.caption = false;
            clock.deadline = now + self.base_speed as u64;
            return false;
        }
        if hovering || paused {
            clock.waiting = true;
            return false;
        }
        if std::mem::take(&mut clock.waiting) {
            clock.deadline = now + self.base_speed as u64;
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{live, master, stream::Lang};

    #[test]
    fn direct_comment_actions_restore_speed_without_moving_the_pending_deadline() {
        let scenarios = live::scenarios();
        let ten = master::ten_comment();
        let kuso = master::kuso_comment();
        let mobs = master::mob_comment();
        let mut s = Session::new_lang("Netatip_Zatudan_Level1", &scenarios, &ten, "Zatudan", 1, Lang::Ru).unwrap();
        let mut status = live::StatusManager::new();
        for kind in [live::CommentKind::Deletable, live::CommentKind::Pickable] {
            let (id, step) = loop {
                let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
                if let [live::Out::Comment(c)] = step.outs.as_slice() {
                    if c.kind() == kind {
                        break (c.id, step);
                    }
                }
            };
            s.schedule_cue(0, &step);
            assert!(!s.cue_ready(16, false, false));
            let due = 16 + u64::from(step.delay_ms);
            assert_ne!(s.base_speed, s.start_speed);
            if kind == live::CommentKind::Pickable {
                assert!(!s.delete_comment(id, &mut status));
            } else {
                assert!(!s.pick_comment(id));
            }
            assert_eq!(s.base_speed as u32, step.delay_ms);
            if kind == live::CommentKind::Pickable {
                assert!(s.pick_comment(id));
            } else {
                assert!(s.delete_comment(id, &mut status));
            }
            assert!(!s.cue_ready(due - 1, false, false));
            assert!(!s.cue_ready(due, false, true));
            assert!(!s.cue_ready(due + 1, false, false));
            assert_eq!(s.clock.deadline, due + 1 + s.start_speed as u64);
        }
    }

    #[test]
    fn comment_yield_samples_hover_before_delay_and_rechecks_pause_on_resume() {
        let ten = master::ten_comment();
        let kuso = master::kuso_comment();
        let mobs = master::mob_comment();
        let mut s = Session::new_lang(
            "Netatip_Zatudan_Level1",
            &live::scenarios(),
            &ten,
            "Zatudan",
            1,
            Lang::Ru,
        )
        .unwrap();
        let next = |s: &mut Session| s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        next(&mut s);
        let comment = next(&mut s);
        s.schedule_cue(0, &comment);
        assert!(!s.cue_ready(16, true, false));
        assert_eq!(s.clock.deadline, 3516);
        s.set_speed(2);
        assert!(!s.cue_ready(3515, false, false));
        assert!(!s.cue_ready(3516, false, true));
        assert!(!s.cue_ready(3600, false, false));
        assert_eq!(s.clock.deadline, 3900);
        assert!(!s.cue_ready(3900, true, true));
        s.set_speed(1);
        assert!(!s.cue_ready(4000, false, true));
        assert!(!s.cue_ready(4100, false, false));
        assert!(!s.cue_ready(5099, false, false));
        assert!(s.cue_ready(5100, false, false));
    }

    #[test]
    fn rainbow_comments_wait_a_frame_after_yield_even_at_zero_delay() {
        let ten = master::ten_comment();
        let kuso = master::kuso_comment();
        let mobs = master::mob_comment();
        let mut s = Session::new_lang(
            "Netatip_Zatudan_Level1",
            &live::scenarios(),
            &ten,
            "Zatudan",
            1,
            Lang::Ru,
        )
        .unwrap();
        s.queue.clear();
        s.add_mob("rainbow", 1000, &mobs, &mut |_| 0);
        let mut now = 0;
        for i in 0..7 {
            let step = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
            assert_eq!(step.delay_ms, 0);
            s.schedule_cue(now, &step);
            now += 16;
            assert_eq!(s.cue_ready(now, false, false), i == 6);
            if i == 0 {
                assert!(!s.cue_ready(now + 16, false, true));
                assert!(!s.cue_ready(now + 32, false, false));
                now += 32;
            }
            if i < 6 {
                now += 16;
                assert!(s.cue_ready(now, false, false));
            }
        }
    }

    #[test]
    fn skip_before_comment_yield_finishes_consumes_replacement_sound() {
        let ten = master::ten_comment();
        let kuso = master::kuso_comment();
        let mobs = master::mob_comment();
        let mut s = Session::new_lang(
            "Netatip_Zatudan_Level1",
            &live::scenarios(),
            &ten,
            "Zatudan",
            1,
            Lang::Ru,
        )
        .unwrap();
        s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        let comment = s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        s.schedule_cue(0, &comment);
        s.skip();
        assert!(s.cue_ready(16, false, false));
        assert!(s.finished());
    }

    #[test]
    fn skip_during_caption_consumes_piyo_but_between_cues_plays_it() {
        let scenarios = live::scenarios();
        let ten = master::ten_comment();
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        let next = |s: &mut Session| s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0);
        for during_caption in [true, false] {
            let mut s = Session::new_lang("Netatip_Zatudan_Level1", &scenarios, &ten, "Zatudan", 1, Lang::Ru).unwrap();
            let caption = next(&mut s).unwrap();
            s.schedule_cue(0, &caption);
            let end = u64::from(caption.typing.unwrap().duration_ms() + FAST / 8);
            if during_caption {
                s.skip();
                s.skip();
                assert!(!s.cue_ready(end - 1, false, false));
                assert!(s.cue_ready(end, false, false));
                assert!(next(&mut s).is_none());
            } else {
                assert!(!s.cue_ready(end, false, false));
                let deadline = end + s.base_speed as u64;
                s.skip();
                assert!(!s.cue_ready(deadline - 1, false, false));
                assert!(s.cue_ready(deadline, false, false));
                assert!(matches!(
                    next(&mut s).unwrap().outs.as_slice(),
                    [live::Out::Sound { id, looped: false }] if id == "SE_piyo"
                ));
            }
            assert!(s.finished());
        }
    }

    #[test]
    fn inactive_and_horror_comment_hover_does_not_hold_pending_cues() {
        let scenarios = live::scenarios();
        let ten = master::ten_comment();
        for mode in 0..4 {
            let mut s = Session::new_lang("Netatip_Zatudan_Level1", &scenarios, &ten, "Zatudan", 1, Lang::Ru).unwrap();
            assert!(!s.queue.is_empty());
            s.is_start_read = mode == 0;
            s.is_oiwai = mode == 1;
            s.uncontrollable = mode == 2;
            s.delete_blocked = mode == 3;
            assert!(s.cue_ready(0, true, false));
            assert!(!s.cue_ready(0, true, true));
        }
    }

    #[test]
    fn empty_read_panel_clears_hover_and_blocks_new_reactions() {
        let ten = master::ten_comment();
        let mut s = Session::new_lang(
            "Netatip_Zatudan_Level1",
            &live::scenarios(),
            &ten,
            "Zatudan",
            1,
            Lang::Ru,
        )
        .unwrap();
        s.clock.deadline = 100;
        assert!(!s.cue_ready(50, true, false));
        assert!(s.clock.hovering);
        let pending = s.remaining();
        s.read_comments(&ten, &mut |_| panic!());
        assert!(!s.clock.hovering);
        assert_eq!(s.remaining(), pending);
        assert!(!s.active_reaction());
        assert!(s.cue_ready(100, true, false));
    }

    #[test]
    fn final_cue_waits_only_for_caption_playback() {
        let ten = master::ten_comment();
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        let scenarios = live::scenarios();
        let session = || Session::new_lang("Netatip_Zatudan_Level1", &scenarios, &ten, "Zatudan", 1, Lang::Ru).unwrap();
        let mut s = session();
        let next = |s: &mut Session| s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
        s.queue.truncate(2);
        let mut caption_only = session();
        caption_only.queue.truncate(1);
        let caption = next(&mut caption_only);
        caption_only.schedule_cue(100, &caption);
        let end = 100 + u64::from(caption.typing.unwrap().duration_ms() + FAST / 8);
        assert!(!caption_only.cue_ready(end - 1, true, false));
        assert!(caption_only.cue_ready(end, true, false));
        assert!(!caption_only.clock.hovering);
        assert_eq!(caption_only.base_speed, caption_only.start_speed);

        next(&mut s);
        let comment = next(&mut s);
        assert!(comment.delay_ms > 0);
        s.schedule_cue(5000, &comment);
        assert!(s.cue_ready(5001, true, true));
        assert!(!s.clock.hovering);
    }

    #[test]
    fn late_caption_completion_still_starts_a_full_inter_cue_delay() {
        let ten = master::ten_comment();
        let mut s = Session::new_lang(
            "Netatip_Zatudan_Level1",
            &live::scenarios(),
            &ten,
            "Zatudan",
            1,
            Lang::Ru,
        )
        .unwrap();
        s.set_speed(2);
        let caption = s
            .play_one(
                1000,
                &ten,
                &master::kusocomment_alias(),
                &master::mob_comment(),
                &mut |_| 0,
            )
            .unwrap();
        s.schedule_cue(0, &caption);
        let resumed = u64::from(caption.typing.unwrap().duration_ms() + FAST / 8) + 500;
        assert!(!s.cue_ready(resumed, false, false));
        assert!(!s.cue_ready(resumed + 299, false, false));
        assert!(s.cue_ready(resumed + 300, false, false));
    }

    #[test]
    fn zatudan_russian_trace_across_speeds() {
        let scenarios = live::scenarios();
        let ten = master::ten_comment();
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        for (speed, base, typing, comment) in [
            (0, 3000, 3300, 3638),
            (1, 1000, 1320, 1207),
            (2, 300, 1320, 357),
            (3, 2728, 1320, 3298),
        ] {
            let mut s = Session::new_lang("Netatip_Zatudan_Level1", &scenarios, &ten, "Zatudan", 1, Lang::Ru).unwrap();
            s.set_speed(speed);
            let next = |s: &mut Session| s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
            let caption = next(&mut s);
            assert_eq!(caption.typing.unwrap().duration_ms() as u64, typing);
            s.schedule_cue(0, &caption);
            assert!(!s.cue_ready(typing + 137, false, false));
            let first = typing + 137 + base;
            assert!(!s.cue_ready(first - 1, false, false));
            assert!(s.cue_ready(first, false, false));
            let step = next(&mut s);
            s.schedule_cue(first, &step);
            assert!(!s.cue_ready(first + 16, false, false));
            let second = first + 16 + comment;
            assert!(!s.cue_ready(first + 17, true, false));
            assert!(!s.cue_ready(second - 1, false, false));
            assert!(s.cue_ready(second, false, false));
            let step = next(&mut s);
            s.schedule_cue(second, &step);
            assert!(!s.cue_ready(second + 16, false, false));
            let due = second + 16 + (base / 14) * 9;
            assert!(!s.cue_ready(due, true, false));
            assert!(!s.cue_ready(due + 500, false, false));
            let resumed = due + 500 + base;
            assert!(!s.cue_ready(resumed - 1, false, false));
            assert!(s.cue_ready(resumed, false, false));
            println!(
                "speed={speed} typing={typing} first={first} second={second} pause={due} resume={} next={resumed}",
                due + 500
            );
        }
    }
}
