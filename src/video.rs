#[cfg(target_os = "android")]
mod android;
#[cfg(any(test, target_os = "android"))]
mod movie;
#[cfg(any(test, target_os = "android"))]
mod packed;
#[cfg(target_os = "android")]
pub use android::{probe, Video};

#[cfg(not(target_os = "android"))]
pub use desktop::{probe, Video};

#[cfg(not(target_os = "android"))]
mod desktop {
    use std::io::Read;
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc::{sync_channel, Receiver};

    pub struct Video {
        child: Child,
        rx: Receiver<Vec<u8>>,
        pub w: usize,
        pub h: usize,
        pub fps: f32,
        pub started: f64,

        pub shown: i64,
        last: Vec<u8>,
    }

    pub fn probe(path: &str) -> Option<(usize, usize, f32)> {
        let out = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=width,height,r_frame_rate",
                "-of",
                "csv=p=0",
                path,
            ])
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&out.stdout);
        let mut it = s.trim().split(',');
        let w = it.next()?.parse().ok()?;
        let h = it.next()?.parse().ok()?;
        let (a, b) = it.next()?.split_once('/')?;
        Some((w, h, a.parse::<f32>().ok()? / b.parse::<f32>().ok()?.max(1.0)))
    }

    fn frame_index(now: f64, started: f64, fps: f32) -> i64 {
        let frames = (now - started).max(0.0) * f64::from(fps);
        let tolerance = 2.0 * f64::EPSILON * now.abs().max(started.abs()) * f64::from(fps);
        (frames + tolerance).floor() as i64
    }

    impl Video {
        pub fn open(path: &str, max_w: usize, now: f64) -> Option<Self> {
            let (w0, h0, fps) = probe(path)?;
            let (w, h) = if w0 > max_w {
                (max_w, (h0 * max_w / w0) & !1)
            } else {
                (w0, h0)
            };
            let mut child = Command::new("ffmpeg")
                .args([
                    "-v",
                    "quiet",
                    "-i",
                    path,
                    "-vf",
                    &format!("scale={w}:{h}"),
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                    "-",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .stdin(Stdio::null())
                .spawn()
                .ok()?;
            let mut out = child.stdout.take()?;
            let (tx, rx) = sync_channel::<Vec<u8>>(8);
            std::thread::spawn(move || loop {
                let mut buf = vec![0u8; w * h * 4];
                if out.read_exact(&mut buf).is_err() || tx.send(buf).is_err() {
                    break;
                }
            });
            Some(Self {
                child,
                rx,
                w,
                h,
                fps,
                started: now,
                shown: -1,
                last: vec![],
            })
        }

        pub fn frame(&mut self, now: f64) -> Option<&[u8]> {
            let want = frame_index(now, self.started, self.fps);
            let mut got = false;
            while self.shown < want {
                match self.rx.try_recv() {
                    Ok(f) => {
                        self.last = f;
                        self.shown += 1;
                        got = true;
                    }
                    Err(_) => break,
                }
            }
            got.then_some(self.last.as_slice())
        }

        pub fn finished(&mut self) -> bool {
            matches!(self.child.try_wait(), Ok(Some(_))) && self.rx.try_recv().is_err()
        }
    }

    impl Drop for Video {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn movie_frame_boundaries_do_not_round_down_or_advance_early() {
            for start in [0.0, 1000.0, 86400.0] {
                for frame in 1..6683 {
                    let at = start + frame as f64 / 30.0;
                    assert_eq!(frame_index(at, start, 30.0), frame);
                    assert_eq!(frame_index(at - 0.000001, start, 30.0), frame - 1);
                }
            }
        }

        #[test]
        fn plays_psyche_clip_frames() {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets_export/ExportedProject/Assets/Resources/videos/psyche1.m4v"
            );
            let Some((w, h, fps)) = probe(path) else { return };
            assert_eq!((w, h, fps as u32), (360, 202, 30));
            let v = Video::open(path, 1280, 0.0).expect("ffmpeg");
            let f =
                v.rx.recv_timeout(std::time::Duration::from_secs(10))
                    .expect("первый кадр ffmpeg");
            assert_eq!(f.len(), 360 * 202 * 4);
            assert!(f.iter().any(|b| *b != 0), "кадр не чёрный");
        }
    }
}
