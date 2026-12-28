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
            if clock.update(ms, skip && ms >= cue, false) == Cue::Start {
                break;
            }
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
        println!(
            "cue={cue} ms frame={} pts={pts:.1} ms play={start:.1} ms signal={:.1} ms (PCM offset {frames} frames)",
            video.shown,
            start + frames as f64 / 44.1
        );
        assert!((start - pts).abs() <= 1000.0 / video.fps as f64);
        assert!((start - cue as f64).abs() <= 1000.0 / video.fps as f64);
        assert_eq!(frames, 0);
    }
}

#[cfg(all(test, not(target_os = "android")))]
#[test]
#[ignore = "decodes the complete local movie twice; run in release mode"]
fn decoded_movie_full_timeline() {
    use std::time::{Duration, Instant};
    let path = "assets/videos/INTERNETOVERDOSE.m4v";
    let probe = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "packet=pts_time",
            "-of",
            "csv=p=0",
            path,
        ])
        .output()
        .unwrap();
    assert!(probe.status.success());
    let mut pts: Vec<f64> = std::str::from_utf8(&probe.stdout)
        .unwrap()
        .lines()
        .map(|s| s.parse().unwrap())
        .collect();
    pts.sort_by(f64::total_cmp);
    assert_eq!(pts.len(), 6683);
    let pcm = prepare_music(std::fs::read("assets/audio/InternetOverdose.ogg").unwrap())
        .recv_timeout(Duration::from_secs(30))
        .unwrap();
    let rate = 44100usize;
    let mut block = [0.0; 512];
    for cue in [2000usize, 500] {
        let mut video = needy::video::Video::open(path, 960, 0.0).unwrap();
        let (builder, control) = quad_snd::Mixer::new();
        let mut mixer = builder.build();
        let id = control.load_samples(pcm.clone());
        let mut clock = Clock::default();
        let mut cursor = 0;
        let mut started = false;
        let mut max_error = 0.0f64;
        let end = cue + 224000;
        for frame in 0..=end * 30 / 1000 {
            let seconds = frame as f64 / 30.0;
            let now_ms = (frame * 1000 / 30) as u64;
            if frame < pts.len() {
                let timeout = Instant::now() + Duration::from_secs(10);
                while video.frame(seconds).is_none() {
                    assert!(Instant::now() < timeout, "decoder stalled at {frame}");
                    std::thread::sleep(Duration::from_micros(250));
                }
                assert_eq!(video.shown, frame as i64);
            } else {
                assert!(video.frame(seconds).is_none());
                assert_eq!(video.shown, 6682);
            }
            if frame == 0 {
                clock.first_frame(0);
            }
            let target = (frame * rate / 30).saturating_sub(cue * rate / 1000);
            while cursor < target {
                let count = (target - cursor).min(block.len() / 2);
                mixer.fill_audio_buffer(&mut block, count);
                for (i, sample) in block[..count * 2].iter().enumerate() {
                    let expected = pcm.get(cursor * 2 + i).copied().unwrap_or_default();
                    assert_eq!(*sample, expected, "cue={cue} frame={frame} sample={cursor}");
                }
                cursor += count;
            }
            match clock.update(now_ms, cue == 500 && now_ms == 500, false) {
                Cue::Start => {
                    assert_eq!(now_ms, cue as u64);
                    control.play(id, quad_snd::PlaySoundParams::default());
                    clock.music_started(now_ms);
                    started = true;
                }
                Cue::End => assert_eq!(now_ms, end as u64),
                Cue::Wait => assert!(now_ms < end as u64),
            }
            if started && frame < pts.len() && cursor < pcm.len() / 2 {
                let error = (pts[video.shown as usize] - cue as f64 / 1000.0 - cursor as f64 / rate as f64).abs();
                max_error = max_error.max(error);
                assert!(error < 1.0 / rate as f64);
            }
            if matches!(frame, 900 | 1800 | 3600 | 5400 | 6600 | 6682) {
                println!(
                    "cue={cue} frame={frame} pts={:.6} pcm_frames={}",
                    pts[frame],
                    cursor.min(pcm.len() / 2)
                );
            }
        }
        assert!(started && cursor >= pcm.len() / 2);
        println!(
            "cue={cue} end={end} audio_frames={} max_error_us={:.3}",
            pcm.len() / 2,
            max_error * 1e6
        );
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
pub(super) enum Cue {
    Wait,
    Start,
    End,
}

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
