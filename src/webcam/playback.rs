use crate::anim::Clip;
use std::collections::HashMap;

pub struct Playback {
    pub current: String,
    pub started: f32,
    pub base: String,
}

impl Playback {
    pub fn new(base: String, now: f32) -> Self {
        Self {
            current: base.clone(),
            started: now,
            base,
        }
    }

    pub fn play(&mut self, clips: &HashMap<String, Clip>, name: &str, now: f32) {
        let Some(clip) = clips.get(name) else { return };
        if self.current != name || !clip.looped {
            name.clone_into(&mut self.current);
            self.started = now;
        }
    }

    pub fn set_base(&mut self, clips: &HashMap<String, Clip>, name: String, now: f32) {
        if clips.contains_key(&name) {
            self.play(clips, &name, now);
            self.base = name;
        }
    }

    pub fn reset(&mut self, clips: &HashMap<String, Clip>, now: f32) {
        self.play(clips, &self.base.clone(), now);
    }

    pub fn tick(&mut self, clips: &HashMap<String, Clip>, now: f32) {
        if let Some(next) = super::after_clip_ends(&self.current) {
            if clips
                .get(&self.current)
                .is_some_and(|clip| now >= self.started + clip.stop)
            {
                self.play(clips, next, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::{StatusManager, StatusType};

    #[test]
    fn randomized_base_survives_temporary_faces_and_repeated_loops_keep_phase() {
        let clips = crate::anim::load();
        let mut st = StatusManager::new();
        st.set(StatusType::Stress, 60);
        st.set(StatusType::Love, 80);
        st.set(StatusType::Yami, 80);
        let mut p = Playback::new("stream_ame_idle".into(), 0.0);
        p.set_base(&clips, crate::webcam::randomize(&st, false, &mut |_| 1), 1.0);
        assert_eq!(p.current, "stream_ame_idle_anxiety_g");
        let face = crate::webcam::happy(80, 80);
        p.play(&clips, face, 2.0);
        p.play(&clips, face, 2.5);
        assert_eq!(p.current, face);
        assert_eq!(p.started, 2.0);
        p.reset(&clips, 3.0);
        assert_eq!(p.current, "stream_ame_idle_anxiety_g");
        assert_eq!(p.started, 3.0);
    }

    #[test]
    fn replacing_base_during_interrupt_discards_old_spinner_transition() {
        let clips = crate::anim::load();
        let intro = "stream_ame_handspinner1";
        let idle = "stream_ame_idle_normal_a";
        let mut p = Playback::new(intro.into(), 0.0);
        p.play(&clips, "stream_ame_talk_c", 0.25);
        p.set_base(&clips, idle.into(), 0.5);
        p.tick(&clips, clips[intro].stop);
        assert_eq!(p.current, idle);
        assert_eq!(p.started, 0.5);
        p.play(&clips, "stream_ame_smile", 2.0);
        assert_eq!(p.current, "stream_ame_smile");
        p.reset(&clips, 3.0);
        assert_eq!(p.current, idle);
        assert_eq!(p.started, 3.0);
    }

    #[test]
    fn repeated_talk_restarts_and_holds_until_explicit_reset() {
        let clips = crate::anim::load();
        let talk = "stream_ame_talk_c";
        let mut p = Playback::new("stream_ame_idle".into(), 0.0);
        p.play(&clips, talk, 1.0);
        p.play(&clips, talk, 1.5);
        p.tick(&clips, 2.0 + clips[talk].stop);
        assert_eq!(p.current, talk);
        assert_eq!(p.started, 1.5);
        p.reset(&clips, 4.0);
        assert_eq!(p.current, "stream_ame_idle");
        assert_eq!(p.started, 4.0);
    }

    #[test]
    fn interrupted_spinner_restarts_from_zero_when_restored() {
        let clips = crate::anim::load();
        let intro = "stream_ame_handspinner1";
        let mut p = Playback::new(intro.into(), 0.0);
        let end = clips[intro].stop;
        p.play(&clips, "stream_ame_talk_c", end - 0.01);
        p.tick(&clips, end);
        assert_eq!(p.current, "stream_ame_talk_c");
        p.reset(&clips, 2.0);
        p.tick(&clips, 2.0 + 70.0 / 60.0);
        assert_eq!(p.current, intro);
        assert_eq!(clips[intro].frame_at(70.0 / 60.0), "stream_ame_handspinner_007.png");
        p.tick(&clips, 2.0 + end);
        assert_eq!(p.current, "stream_ame_handspinner2");
    }

    #[test]
    fn spinner_restarts_and_transitions_only_after_latest_intro() {
        let clips = crate::anim::load();
        let intro = "stream_ame_handspinner1";
        let mut p = Playback::new(intro.into(), 0.0);
        p.play(&clips, intro, 1.0);
        let end = 1.0 + clips[intro].stop;
        p.tick(&clips, end - 0.001);
        assert_eq!(p.current, intro);
        p.tick(&clips, end);
        assert_eq!(p.current, "stream_ame_handspinner2");
        assert_eq!(p.started, end);
        p.reset(&clips, 4.0);
        assert_eq!(p.current, intro);
        p.play(&clips, "stream_ame_talk_c", 4.5);
        p.tick(&clips, 8.0);
        assert_eq!(p.current, "stream_ame_talk_c");
    }
}
