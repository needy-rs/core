use super::{Session, Step, FAST};

#[derive(Default, Debug, Clone)]
pub(super) struct CueClock {
    deadline: u64,
    caption: bool,
    waiting: bool,
    hovering: bool,
}

impl Session {
    pub fn schedule_cue(&mut self, now: u64, step: &Step) {
        self.clock.caption = step.typing.is_some();
        let duration = step.typing.map_or(step.delay_ms, |t| t.duration_ms() + FAST / 8);
        self.clock.deadline = now + u64::from(duration);
    }

    pub fn cue_ready(&mut self, now: u64, hovering: bool, paused: bool) -> bool {
        let clock = &mut self.clock;
        if clock.hovering != hovering {
            clock.hovering = hovering;
            self.base_speed = if hovering { 3500 } else { self.start_speed };
        }
        if now < clock.deadline { return false; }
        if self.queue.is_empty() { return true; }
        if clock.caption {
            clock.caption = false;
            clock.deadline += self.base_speed as u64;
            if now < clock.deadline { return false; }
        }
        if hovering || paused {
            clock.waiting = true;
            return false;
        }
        if std::mem::take(&mut clock.waiting) {
            clock.deadline = now + self.base_speed as u64;
        }
        now >= clock.deadline
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{live, master, stream::Lang};

    #[test]
    fn zatudan_russian_trace_across_speeds() {
        let scenarios = live::scenarios();
        let ten = master::ten_comment();
        let kuso = master::kusocomment_alias();
        let mobs = master::mob_comment();
        for (speed, base, typing, comment) in [(0, 3000, 3300, 3638), (1, 1000, 1320, 1207), (2, 300, 1320, 357), (3, 2728, 1320, 3298)] {
            let mut s = Session::new_lang("Netatip_Zatudan_Level1", &scenarios, &ten, "Zatudan", 1, Lang::Ru).unwrap();
            s.set_speed(speed);
            let next = |s: &mut Session| s.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0).unwrap();
            let caption = next(&mut s);
            assert_eq!(caption.typing.unwrap().duration_ms() as u64, typing);
            s.schedule_cue(0, &caption);
            let first = typing + 137 + base;
            assert!(!s.cue_ready(first - 1, false, false));
            assert!(s.cue_ready(first, false, false));
            let step = next(&mut s);
            s.schedule_cue(first, &step);
            let second = first + comment;
            assert!(!s.cue_ready(first + 1, true, false));
            assert!(!s.cue_ready(second - 1, false, false));
            assert!(s.cue_ready(second, false, false));
            let step = next(&mut s);
            s.schedule_cue(second, &step);
            let due = second + (base / 14) * 9;
            assert!(!s.cue_ready(due, true, false));
            assert!(!s.cue_ready(due + 500, false, false));
            let resumed = due + 500 + base;
            assert!(!s.cue_ready(resumed - 1, false, false));
            assert!(s.cue_ready(resumed, false, false));
            println!("speed={speed} typing={typing} first={first} second={second} pause={due} resume={} next={resumed}", due + 500);
        }
    }
}
