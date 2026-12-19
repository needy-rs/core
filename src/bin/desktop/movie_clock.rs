use needy::audio::{MV_BGM_DELAY_MS, MV_DURATION_MS};

#[derive(Default)]
pub(super) enum Clock {
    #[default]
    Preparing,
    Intro(u64),
    WaitingForMusic,
    Playing(u64),
}

#[derive(Debug, PartialEq)]
pub(super) enum Cue { Wait, Start, End }

impl Clock {
    pub(super) fn prepared(&self) -> bool {
        !matches!(self, Self::Preparing)
    }

    pub(super) fn first_frame(&mut self, now: u64) {
        *self = Self::Intro(now + u64::from(MV_BGM_DELAY_MS));
    }

    pub(super) fn music_started(&mut self, now: u64) {
        *self = Self::Playing(now + u64::from(MV_DURATION_MS));
    }

    pub(super) fn update(&mut self, now: u64, click: bool, stop: bool) -> Cue {
        match *self {
            Self::Intro(at) if click || now >= at => {
                *self = Self::WaitingForMusic;
                Cue::Start
            }
            Self::WaitingForMusic => Cue::Start,
            Self::Playing(at) if click || stop || now >= at => Cue::End,
            _ => Cue::Wait,
        }
    }
}

#[test]
fn intro_skip_and_stop_are_separate_inputs() {
    let mut clock = Clock::default();
    assert_eq!(clock.update(2900, true, false), Cue::Wait);
    clock.first_frame(3000);
    assert_eq!(clock.update(3500, true, false), Cue::Start);
    assert_eq!(clock.update(3600, false, false), Cue::Start);
    clock.music_started(3700);
    assert_eq!(clock.update(3701, false, false), Cue::Wait);
    assert_eq!(clock.update(3702, true, false), Cue::End);
    assert_eq!(clock.update(227699, false, false), Cue::Wait);
    assert_eq!(clock.update(227700, false, false), Cue::End);
}

#[test]
fn movie_deadlines_start_at_first_frame_and_music() {
    let mut clock = Clock::default();
    clock.first_frame(100);
    assert_eq!(clock.update(2099, false, true), Cue::Wait);
    assert_eq!(clock.update(2100, false, false), Cue::Start);
    clock.music_started(2100);
    assert_eq!(clock.update(226099, false, false), Cue::Wait);
    assert_eq!(clock.update(226100, false, false), Cue::End);
}
