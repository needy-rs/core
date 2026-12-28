use std::sync::{Condvar, Mutex};

pub const WIDTH: usize = 960;
pub const HEIGHT: usize = 720;

#[derive(Default)]
struct Queue {
    session: i32,
    ready: Option<(i64, Vec<u8>)>,
    spare: Vec<u8>,
    ended: bool,
    target_us: i64,
}

static QUEUE: (Mutex<Queue>, Condvar) = (
    Mutex::new(Queue {
        session: 0,
        ready: None,
        spare: Vec::new(),
        ended: false,
        target_us: 0,
    }),
    Condvar::new(),
);

pub struct Movie(i32);

impl Movie {
    pub fn start() -> Self {
        let mut q = QUEUE.0.lock().unwrap();
        let session = q.session.wrapping_add(1);
        *q = Queue {
            session,
            ..Default::default()
        };
        QUEUE.1.notify_all();
        Self(session)
    }

    pub fn id(&self) -> i32 {
        self.0
    }

    pub fn take(&self, elapsed: f64, rgba: &mut Vec<u8>) -> bool {
        let mut q = QUEUE.0.lock().unwrap();
        if q.session != self.0 {
            return false;
        }
        if !rgba.is_empty() {
            q.target_us = (elapsed * 1_000_000.0) as i64;
        }
        if q.ready
            .as_ref()
            .is_some_and(|(pts, _)| rgba.is_empty() || *pts <= q.target_us)
        {
            let (_, frame) = q.ready.take().unwrap();
            q.spare = std::mem::replace(rgba, frame);
            QUEUE.1.notify_one();
            return true;
        }
        false
    }

    pub fn finished(&self) -> bool {
        let q = QUEUE.0.lock().unwrap();
        q.session != self.0 || q.ended && q.ready.is_none()
    }
}

impl Drop for Movie {
    fn drop(&mut self) {
        let mut q = QUEUE.0.lock().unwrap();
        if q.session == self.0 {
            *q = Queue {
                session: self.0.wrapping_add(1),
                ..Default::default()
            };
            QUEUE.1.notify_all();
        }
    }
}

pub fn end(session: i32) {
    let mut q = QUEUE.0.lock().unwrap();
    if q.session == session {
        q.ended = true;
    }
}

pub fn submit(session: i32, pts: i64, planes: [(&[u8], usize, usize); 3]) -> bool {
    let mut frame = {
        let mut q = QUEUE.0.lock().unwrap();
        while q.session == session && q.ready.is_some() {
            q = QUEUE.1.wait(q).unwrap();
        }
        if q.session != session {
            return false;
        }
        if pts.saturating_add(33_334) < q.target_us {
            return true;
        }
        std::mem::take(&mut q.spare)
    };
    for (i, &(data, row, pixel)) in planes.iter().enumerate() {
        let scale = if i == 0 { 1 } else { 2 };
        if !(1..=8192).contains(&row)
            || !(1..=4).contains(&pixel)
            || (HEIGHT / scale - 1) * row + (WIDTH / scale - 1) * pixel >= data.len()
        {
            return false;
        }
    }
    let [(y, ys, yp), (u, us, up), (v, vs, vp)] = planes;
    frame.resize(WIDTH * HEIGHT * 4, 0);
    let byte = |x: i32| ((x + 128) >> 8).clamp(0, 255) as u8;
    for (j, row) in frame.chunks_exact_mut(WIDTH * 4).enumerate() {
        for (i, rgba) in row.chunks_exact_mut(4).enumerate() {
            let l = 298 * (i32::from(y[j * ys + i * yp]) - 16);
            let a = i32::from(u[j / 2 * us + i / 2 * up]) - 128;
            let b = i32::from(v[j / 2 * vs + i / 2 * vp]) - 128;
            rgba.copy_from_slice(&[byte(l + 409 * b), byte(l - 100 * a - 208 * b), byte(l + 516 * a), 255]);
        }
    }
    let mut q = QUEUE.0.lock().unwrap();
    if q.session != session {
        return false;
    }
    q.ready = Some((pts, frame));
    true
}

#[test]
fn padded_planes_and_cancelled_movie() {
    let movie = Movie::start();
    let mut luma = vec![16; 1024 * HEIGHT];
    luma[1024] = 235;
    let uv = vec![128; 1024 * HEIGHT / 2];
    let planes = [(&luma[..], 1024, 1), (&uv[..], 1024, 2), (&uv[1..], 1024, 2)];
    assert!(submit(movie.id(), 0, planes));
    let mut frame = vec![];
    assert!(movie.take(0.0, &mut frame));
    assert_eq!(&frame[..4], &[0, 0, 0, 255]);
    assert_eq!(&frame[WIDTH * 4..WIDTH * 4 + 4], &[255; 4]);
    assert!(submit(movie.id(), 50000, planes));
    assert!(!movie.take(0.04, &mut frame));
    assert!(movie.take(0.2, &mut frame));
    assert!(submit(movie.id(), 83333, planes));
    assert!(!movie.take(0.2, &mut frame));
    assert!(submit(movie.id(), 199999, planes));
    assert!(movie.take(0.2, &mut frame));
    let next = Movie::start();
    end(movie.id());
    assert!(!submit(movie.id(), 100000, planes));
    assert!(!next.finished());
    end(next.id());
    assert!(next.finished());
}
