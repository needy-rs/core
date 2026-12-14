use std::io::Read;

pub struct Index {
    pub w: usize,
    pub h: usize,
    pub fps: f32,
    pub offsets: Vec<i64>,
}

impl Index {
    pub fn read(mut input: impl Read, length: i64) -> Option<Self> {
        let mut header = [0; 24];
        input.read_exact(&mut header).ok()?;
        if &header[..4] != b"MJ01" {
            return None;
        }
        let word = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap());
        let w = word(&header[4..8]) as usize;
        let h = word(&header[8..12]) as usize;
        let fps = word(&header[12..16]) as f32 / word(&header[16..20]) as f32;
        let n = word(&header[20..]) as usize;
        if !(1..=960).contains(&w)
            || !(1..=960).contains(&h)
            || !(fps > 0.0 && fps <= 60.0)
            || !(1..=20000).contains(&n)
        {
            return None;
        }
        let mut sizes = vec![0; n * 4];
        input.read_exact(&mut sizes).ok()?;
        let mut pos = (header.len() + sizes.len()) as i64;
        let mut offsets = Vec::with_capacity(n + 1);
        offsets.push(pos);
        for bytes in sizes.chunks_exact(4) {
            let size = word(bytes);
            if !(1..=2_097_152).contains(&size) {
                return None;
            }
            pos += i64::from(size);
            offsets.push(pos);
        }
        (pos == length).then_some(Self { w, h, fps, offsets })
    }

    pub fn target(&self, shown: i64, elapsed: f64) -> Option<i64> {
        let last = self.offsets.len() as i64 - 2;
        let want = if shown < 0 {
            0
        } else {
            ((elapsed * self.fps as f64) as i64).min(last)
        };
        (want > shown).then_some(want)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexed_frames_follow_clock_and_hold_last() {
        let mut bytes = b"MJ01".to_vec();
        for value in [360u32, 202, 24, 1, 4, 3, 5, 7, 8] {
            bytes.extend(value.to_le_bytes());
        }
        let index = Index::read(&bytes[..], 63).unwrap();
        assert_eq!((index.w, index.h), (360, 202));
        assert_eq!(index.offsets, [40, 43, 48, 55, 63]);
        assert_eq!(index.target(-1, 0.3), Some(0));
        assert_eq!(index.target(0, 0.04), None);
        assert_eq!(index.target(0, 0.1), Some(2));
        assert_eq!(index.target(2, 20.0), Some(3));
        assert_eq!(index.target(3, 21.0), None);
        assert!(Index::read(&bytes[..], 62).is_none());
        assert!(Index::read(&bytes[..39], 63).is_none());
        bytes[20..24].fill(255);
        assert!(Index::read(&bytes[..], 63).is_none());
    }
}
