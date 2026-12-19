use needy::audio::{MV_BGM_DELAY_MS, MV_DURATION_MS};

pub(super) fn prepare_music(bytes: Vec<u8>) -> std::sync::mpsc::Receiver<Vec<f32>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        if let Ok(samples) = quad_snd::load_samples_from_file(&bytes) {
            let _ = tx.send(samples);
        }
    });
    rx
}

#[cfg(all(test, not(target_os = "android")))]
#[test]
#[ignore = "requires local MV assets and ffmpeg; run in release mode"]
fn decoded_movie_onset() {
    use std::time::{Duration, Instant};
    for skip in [false, true] {
        let mut video = needy::video::Video::open("assets/videos/INTERNETOVERDOSE.m4v", 960, 0.0).unwrap();
        let (builder, control) = quad_snd::Mixer::new();
        let mut mixer = builder.build();
        let mut clock = Clock::default();
        let prepare = Instant::now();
        let music = prepare_music(std::fs::read("assets/audio/InternetOverdose.ogg").unwrap());
        let id = control.load_samples(music.recv_timeout(Duration::from_secs(30)).unwrap());
        while video.frame(0.0).is_none() {
            assert!(prepare.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(video.shown, 0);
        let origin = Instant::now();
        clock.first_frame(0);
        let cue = if skip { 500 } else { 2000 };
        loop {
            let elapsed = origin.elapsed();
            video.frame(elapsed.as_secs_f64());
            let ms = elapsed.as_millis() as u64;
            if clock.update(ms, skip && ms >= cue, false) == Cue::Start { break; }
            std::thread::sleep(Duration::from_millis(1));
        }
        control.play(id, quad_snd::PlaySoundParams::default());
        let start = origin.elapsed().as_secs_f64() * 1000.0;
        let mut samples = [0.0; 512];
        let mut frames = 0;
        loop {
            mixer.fill_audio_buffer(&mut samples, 256);
            if let Some(i) = samples.iter().position(|v| v.abs() > 0.001) {
                frames += i / 2;
                break;
            }
            frames += 256;
            assert!(frames < 44100 * 10);
        }
        let pts = video.shown as f64 * 1000.0 / video.fps as f64;
        println!("cue={cue} ms frame={} pts={pts:.1} ms play={start:.1} ms signal={:.1} ms (PCM offset {frames} frames)", video.shown, start + frames as f64 / 44.1);
        assert!((start - pts).abs() <= 1000.0 / video.fps as f64);
        assert!((start - cue as f64).abs() <= 1000.0 / video.fps as f64);
        assert_eq!(frames, 0);
    }
}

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
