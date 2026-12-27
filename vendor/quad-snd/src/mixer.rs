use crate::{AudioContext, AudioFxParams, PlaySoundParams};

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc;

const SAMPLE_RATE: f32 = 44100.0;
const MAX_DELAY_SECONDS: f32 = 1.5;
const MAX_DELAY_FRAMES: usize = (SAMPLE_RATE * MAX_DELAY_SECONDS) as usize;
const FLANGE_MAX_DELAY_MS: f32 = 20.0;
const FLANGE_MAX_DELAY_FRAMES: usize = (SAMPLE_RATE * FLANGE_MAX_DELAY_MS / 1000.0) as usize + 2;

/// Topology-preserving state variable filter state (one per channel).
#[derive(Debug, Default, Clone, Copy)]
struct Svf {
    ic1: f32,
    ic2: f32,
}

impl Svf {
    fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }

    /// TPT SVF lowpass output.
    #[inline]
    fn lowpass(&mut self, x: f32, g: f32, k: f32) -> f32 {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        v2
    }

    /// TPT SVF highpass output.
    #[inline]
    fn highpass(&mut self, x: f32, g: f32, k: f32) -> f32 {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        x - k * v1 - v2
    }
}

#[derive(Debug, PartialEq)]
pub enum Samples {
    Float(Box<[f32]>),
    Vorbis(Box<[i16]>),
}

impl From<Vec<f32>> for Samples {
    fn from(data: Vec<f32>) -> Self {
        Self::Float(data.into_boxed_slice())
    }
}

impl Samples {
    pub fn len(&self) -> usize {
        match self {
            Self::Float(data) => data.len(),
            Self::Vorbis(data) => data.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn bytes(&self) -> usize {
        match self {
            Self::Float(data) => std::mem::size_of_val(&**data),
            Self::Vorbis(data) => std::mem::size_of_val(&**data),
        }
    }

    #[inline]
    fn stereo(&self, frame: usize) -> [f32; 2] {
        let i = frame * 2;
        match self {
            Self::Float(data) => [data[i], data[i + 1]],
            Self::Vorbis(data) => [data[i] as f32 / 32768., data[i + 1] as f32 / 32768.],
        }
    }
}

pub fn decode_samples(bytes: &[u8]) -> Result<Samples, ()> {
    if bytes.starts_with(b"OggS") {
        let mut reader = audrey::Reader::new(std::io::Cursor::new(bytes)).map_err(|_| ())?;
        let desc = reader.description();
        if desc.channel_count() == 2 && desc.sample_rate() == 44100 {
            let data = reader.samples::<i16>().collect::<Result<Vec<_>, _>>().map_err(|_| ())?;
            return Ok(Samples::Vorbis(data.into_boxed_slice()));
        }
    }
    load_samples_from_file(bytes).map(Samples::from)
}

enum AudioMessage {
    AddSound(u32, Samples),
    Play(u32, u32, bool, f32),
    Stop(u32),
    StopAll(u32),
    SetVolume(u32, f32),
    SetVolumeAll(u32, f32),
    SetLoopedAll(u32, bool),
    Delete(u32),
    SetAudioFx(AudioFxParams),
}

#[derive(Debug)]
pub struct SoundState {
    sound_id: u32,
    play_id: u32,
    /// Position in frames (a frame is one stereo pair).
    position: f64,
    data: Arc<Samples>,
    looped: bool,
    volume: f32,
}

struct PitchShift {
    history: Vec<[f32; 2]>,
    write: usize,
    phase: f64,
    wet: f32,
}

impl PitchShift {
    const WINDOW: usize = 4410;

    fn new() -> Self {
        Self { history: vec![[0.0; 2]; Self::WINDOW + 2], write: 0, phase: 0.0, wet: 0.0 }
    }

    fn tap(&self, phase: f64) -> [f32; 2] {
        let delay = phase * Self::WINDOW as f64;
        let len = self.history.len();
        let i = (self.write + len - delay as usize) % len;
        let a = self.history[i];
        let b = self.history[(i + len - 1) % len];
        let t = delay.fract() as f32;
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }

    fn process(&mut self, input: [f32; 2], ratio: f32) -> [f32; 2] {
        self.history[self.write] = input;
        let mut output = input;
        let target = if ratio == 1.0 { 0.0 } else { 1.0 };
        self.wet += (target - self.wet).clamp(-1.0 / 220.0, 1.0 / 220.0);
        if self.wet > 0.0 {
            let a = self.tap(self.phase);
            let b = self.tap((self.phase + 0.5).fract());
            let t = (1.0 - (2.0 * self.phase - 1.0).abs()) as f32;
            let weight = t * t * (3.0 - 2.0 * t);
            for c in 0..2 {
                let shifted = b[c] + (a[c] - b[c]) * weight;
                output[c] += self.wet * (shifted - input[c]);
            }
            self.phase = (self.phase + (1.0 - ratio as f64) / Self::WINDOW as f64).rem_euclid(1.0);
        }
        self.write = (self.write + 1) % self.history.len();
        output
    }
}

pub struct Mixer {
    rx: mpsc::Receiver<AudioMessage>,
    sounds: HashMap<u32, Arc<Samples>>,
    mixer_state: Vec<SoundState>,
    fx: AudioFxParams,
    shifter: PitchShift,
    filter_l: Svf,
    filter_r: Svf,
    highpass_l: Svf,
    highpass_r: Svf,
    delay_buf: Vec<f32>,
    delay_write: usize,
    flange_buf: Vec<[f32; 2]>,
    flange_write: usize,
    flange_phase: f32,
}

pub struct MixerBuilder {
    rx: mpsc::Receiver<AudioMessage>,
}

pub struct MixerControl {
    tx: mpsc::Sender<AudioMessage>,
    sound_id: Cell<u32>,
    play_id: Cell<u32>,
}

pub struct Sound {
    sound_id: u32,
    pub pcm_bytes: usize,
}

impl Sound {
    pub fn from_samples(ctx: &AudioContext, samples: Vec<f32>) -> Sound {
        Self::from_decoded(ctx, samples.into())
    }

    pub fn from_decoded(ctx: &AudioContext, samples: Samples) -> Sound {
        Sound { pcm_bytes: samples.bytes(), sound_id: ctx.mixer_ctrl.load_decoded(samples) }
    }

    pub fn load(ctx: &AudioContext, data: &[u8]) -> Sound {
        Self::from_decoded(ctx, decode_samples(data).unwrap())
    }

    pub fn play(&self, ctx: &AudioContext, params: PlaySoundParams) -> Playback {
        ctx.mixer_ctrl.play(self.sound_id, params)
    }

    pub fn stop(&self, ctx: &AudioContext) {
        ctx.mixer_ctrl.stop_all(self.sound_id);
    }

    pub fn set_looped(&self, ctx: &AudioContext, looped: bool) {
        ctx.mixer_ctrl.set_looped_all(self.sound_id, looped);
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl.set_volume_all(self.sound_id, volume);
    }

    pub fn delete(&self, ctx: &AudioContext) {
        ctx.mixer_ctrl.delete(self.sound_id);
    }
}

pub struct Playback {
    play_id: u32,
}

impl Playback {
    pub fn stop(self, ctx: &AudioContext) {
        ctx.mixer_ctrl.send(AudioMessage::Stop(self.play_id));
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl
            .send(AudioMessage::SetVolume(self.play_id, volume));
    }
}

impl MixerControl {
    pub fn load(&self, data: &[u8]) -> u32 {
        self.load_decoded(decode_samples(data).unwrap())
    }

    pub fn load_samples(&self, samples: Vec<f32>) -> u32 {
        self.load_decoded(samples.into())
    }

    pub fn load_decoded(&self, samples: Samples) -> u32 {
        let sound_id = self.sound_id.get();

        self.tx
            .send(crate::mixer::AudioMessage::AddSound(sound_id, samples))
            .unwrap_or_else(|_| println!("Audio thread died"));
        self.sound_id.set(sound_id + 1);

        sound_id
    }

    pub fn play(&self, sound_id: u32, params: PlaySoundParams) -> Playback {
        let play_id = self.play_id.get();

        self.send(AudioMessage::Play(
            sound_id,
            play_id,
            params.looped,
            params.volume,
        ));

        self.play_id.set(play_id + 1);

        Playback { play_id }
    }

    pub fn stop(&self, play_id: u32) {
        self.send(AudioMessage::Stop(play_id));
    }

    pub fn stop_all(&self, sound_id: u32) {
        self.send(AudioMessage::StopAll(sound_id));
    }

    pub fn set_volume_all(&self, sound_id: u32, volume: f32) {
        self.send(AudioMessage::SetVolumeAll(sound_id, volume));
    }

    pub fn set_looped_all(&self, sound_id: u32, looped: bool) {
        self.send(AudioMessage::SetLoopedAll(sound_id, looped));
    }

    pub fn delete(&self, sound_id: u32) {
        self.send(AudioMessage::Delete(sound_id));
    }

    /// Update the global mixer effects. Cheap and safe to call every frame.
    pub fn set_audio_fx(&self, fx: AudioFxParams) {
        self.send(AudioMessage::SetAudioFx(fx));
    }

    fn send(&self, message: AudioMessage) {
        self.tx
            .send(message)
            .unwrap_or_else(|_| println!("Audio thread died"))
    }
}

impl MixerBuilder {
    pub fn build(self) -> Mixer {
        Mixer {
            rx: self.rx,
            sounds: HashMap::new(),
            mixer_state: vec![],
            fx: AudioFxParams::default(),
            shifter: PitchShift::new(),
            filter_l: Svf::default(),
            filter_r: Svf::default(),
            highpass_l: Svf::default(),
            highpass_r: Svf::default(),
            delay_buf: vec![0.0; MAX_DELAY_FRAMES * 2],
            delay_write: 0,
            flange_buf: vec![[0.0; 2]; FLANGE_MAX_DELAY_FRAMES],
            flange_write: 0,
            flange_phase: 0.0,
        }
    }
}

impl Mixer {
    pub fn new() -> (MixerBuilder, MixerControl) {
        let (tx, rx) = mpsc::channel();

        (
            MixerBuilder { rx },
            MixerControl {
                tx,
                sound_id: Cell::new(0),
                play_id: Cell::new(0),
            },
        )
    }

    fn mix_sounds(&mut self, output: &mut [f32], frames: usize) {
        let pitch = self.fx.pitch.max(0.01) as f64;
        let mut i = 0;

        while i < self.mixer_state.len() {
            let done = {
                let sound = &mut self.mixer_state[i];
                let len = sound.data.len() / 2;
                if len == 0 {
                    true
                } else {
                    let volume = sound.volume;
                    let looped = sound.looped;
                    let mut done = false;

                    for f in 0..frames {
                        if sound.position >= len as f64 {
                            if looped {
                                sound.position -= len as f64;
                            } else {
                                done = true;
                                break;
                            }
                        }

                        let idx = sound.position as usize;
                        if idx >= len {
                            if looped {
                                sound.position = 0.0;
                            } else {
                                done = true;
                                break;
                            }
                        }

                        let idx = sound.position as usize;
                        let frac = (sound.position - idx as f64) as f32;
                        let next = if idx + 1 < len {
                            idx + 1
                        } else if looped {
                            0
                        } else {
                            idx
                        };

                        let [l0, r0] = sound.data.stereo(idx);
                        let [l1, r1] = sound.data.stereo(next);

                        output[f * 2] += (l0 + (l1 - l0) * frac) * volume;
                        output[f * 2 + 1] += (r0 + (r1 - r0) * frac) * volume;

                        sound.position += pitch;
                    }

                    if !looped && sound.position >= len as f64 {
                        done = true;
                    }

                    done
                }
            };

            if done {
                self.mixer_state.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn apply_flange(&mut self, input: [f32; 2], fx: AudioFxParams) -> [f32; 2] {
        let wet = fx.flange_wet.clamp(0.0, 1.0);
        let dry = fx.flange_dry.clamp(0.0, 1.0);
        let depth = fx.flange_depth.clamp(0.0, 1.0);
        let rate = fx.flange_rate.clamp(0.0, 20.0);
        let len = self.flange_buf.len();
        self.flange_buf[self.flange_write] = input;

        let min_delay = SAMPLE_RATE * 0.25 / 1000.0;
        let span = depth * (SAMPLE_RATE * FLANGE_MAX_DELAY_MS / 1000.0 - min_delay);
        let phase = self.flange_phase;
        if wet == 0.0 && dry == 1.0 {
            self.flange_write = (self.flange_write + 1) % len;
            return input;
        }
        let delay = min_delay + (0.5 + 0.5 * phase.sin()) * span;
        let position = self.flange_write as f32 - delay;
        let base = position.floor();
        let frac = position - base;
        let i0 = (base as isize).rem_euclid(len as isize) as usize;
        let a = self.flange_buf[i0];
        let b = self.flange_buf[(i0 + 1) % len];
        let delayed_l = a[0] + (b[0] - a[0]) * frac;
        let delayed_r = a[1] + (b[1] - a[1]) * frac;
        self.flange_write = (self.flange_write + 1) % len;
        self.flange_phase = (phase + std::f32::consts::TAU * rate / SAMPLE_RATE).rem_euclid(std::f32::consts::TAU);
        [
            input[0] * dry + delayed_l * wet,
            input[1] * dry + delayed_r * wet,
        ]
    }

    fn apply_fx(&mut self, output: &mut [f32], frames: usize) {
        let fx = self.fx;

        let lp_active = fx.lowpass_cutoff > 20.0 && fx.lowpass_cutoff < SAMPLE_RATE * 0.49;
        let hp_active = fx.highpass_cutoff > 20.0 && fx.highpass_cutoff < SAMPLE_RATE * 0.49;
        let lp_g = svf_g(fx.lowpass_cutoff);
        let hp_g = svf_g(fx.highpass_cutoff);
        let lp_k = 1.0 / fx.lowpass_q.clamp(0.5, 20.0);
        // The original mixer only drives the lowpass resonance; keep the
        // highpass at a neutral Butterworth response.
        let hp_k = std::f32::consts::SQRT_2;

        let echo_wet = fx.echo_wet.clamp(0.0, 1.0);
        let echo_dry = 1.0 - echo_wet;
        let echo_decay = fx.echo_decay.clamp(0.0, 0.95);
        let delay_frames = ((fx.echo_delay_ms.clamp(1.0, MAX_DELAY_SECONDS * 1000.0)
            / 1000.0)
            * SAMPLE_RATE) as usize;
        let delay_frames = delay_frames.clamp(1, MAX_DELAY_FRAMES - 1);
        let delay_mask = self.delay_buf.len() / 2;
        let level = fx.distortion.clamp(0.0, 0.99);
        let drive = 2.0 * level / (1.0 - level);

        for f in 0..frames {
            let [mut l, mut r] = self.shifter.process([output[f * 2], output[f * 2 + 1]], fx.pitch_shift);
            if drive > 0.0 {
                let shape = |x: f32| (1.0 + drive) * x / (1.0 + drive * x.abs());
                l = shape(l);
                r = shape(r);
            }

            [l, r] = self.apply_flange([l, r], fx);

            if hp_active {
                l = self.highpass_l.highpass(l, hp_g, hp_k);
                r = self.highpass_r.highpass(r, hp_g, hp_k);
            }
            if lp_active {
                l = self.filter_l.lowpass(l, lp_g, lp_k);
                r = self.filter_r.lowpass(r, lp_g, lp_k);
            }

            let read = (self.delay_write + delay_mask - delay_frames) % delay_mask;
            let dl = self.delay_buf[read * 2];
            let dr = self.delay_buf[read * 2 + 1];

            // Feed the (filtered) dry signal into the delay line.
            self.delay_buf[self.delay_write * 2] = l + dl * echo_decay;
            self.delay_buf[self.delay_write * 2 + 1] = r + dr * echo_decay;
            self.delay_write = (self.delay_write + 1) % delay_mask;

            output[f * 2] = l * echo_dry + dl * echo_wet;
            output[f * 2 + 1] = r * echo_dry + dr * echo_wet;
        }
    }

    pub fn fill_audio_buffer(&mut self, buffer: &mut [f32], frames: usize) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                AudioMessage::AddSound(id, data) => {
                    self.sounds.insert(id, Arc::new(data));
                }
                AudioMessage::Play(sound_id, play_id, looped, volume) => {
                    if let Some(data) = self.sounds.get(&sound_id) {
                        self.mixer_state.push(SoundState {
                            sound_id,
                            play_id,
                            position: 0.0,
                            data: data.clone(),
                            looped,
                            volume,
                        });
                    }
                }
                AudioMessage::Stop(play_id) => {
                    if let Some(i) = self.mixer_state.iter().position(|s| s.play_id == play_id) {
                        self.mixer_state.swap_remove(i);
                    }
                }
                AudioMessage::StopAll(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                }
                AudioMessage::SetVolume(play_id, volume) => {
                    if let Some(sound) = self.mixer_state.iter_mut().find(|s| s.play_id == play_id)
                    {
                        sound.volume = volume;
                    }
                }
                AudioMessage::SetVolumeAll(sound_id, volume) => {
                    for sound in self
                        .mixer_state
                        .iter_mut()
                        .filter(|s| s.sound_id == sound_id)
                    {
                        sound.volume = volume;
                    }
                }
                AudioMessage::SetLoopedAll(sound_id, looped) => {
                    for sound in self.mixer_state.iter_mut().filter(|s| s.sound_id == sound_id) {
                        sound.looped = looped;
                    }
                }
                AudioMessage::Delete(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                    self.sounds.remove(&sound_id);
                }
                AudioMessage::SetAudioFx(fx) => {
                    // Dropping the echo should not let an old tail bleed into the
                    // next effect when it re-enables.
                    if fx.echo_wet <= 0.0 && self.fx.echo_wet > 0.0 {
                        self.delay_buf.fill(0.0);
                        self.delay_write = 0;
                    }
                    self.fx = fx;
                    // Large parameter jumps can leave stale filter state ringing.
                    if fx.lowpass_cutoff >= SAMPLE_RATE * 0.49 && fx.highpass_cutoff <= 20.0 {
                        self.filter_l.reset();
                        self.filter_r.reset();
                        self.highpass_l.reset();
                        self.highpass_r.reset();
                    }
                }
            }
        }

        // zeroize the buffer
        buffer.fill(0.0);

        let frames = frames.min(buffer.len() / 2);
        if frames == 0 {
            return;
        }

        self.mix_sounds(buffer, frames);
        self.apply_fx(buffer, frames);
    }
}

#[inline]
fn svf_g(cutoff: f32) -> f32 {
    (std::f32::consts::PI * cutoff.clamp(10.0, SAMPLE_RATE * 0.49) / SAMPLE_RATE).tan()
}

/// Parse ogg/wav/etc and get  resampled to 44100, 2 channel data
pub fn load_samples_from_file(bytes: &[u8]) -> Result<Vec<f32>, ()> {
    let mut audio_stream = {
        let file = std::io::Cursor::new(bytes);
        audrey::Reader::new(file).unwrap()
    };

    let description = audio_stream.description();
    let channels_count = description.channel_count();
    assert!(channels_count == 1 || channels_count == 2);

    let mut frames: Vec<f32> = Vec::with_capacity(4096);
    let mut samples_iterator = audio_stream
        .samples::<f32>()
        .map(std::result::Result::unwrap);

    // audrey's frame docs: "TODO: Should consider changing this behaviour to check the audio file's actual number of channels and automatically convert to F's number of channels while reading".
    // lets fix this TODO here
    if channels_count == 1 {
        frames.extend(samples_iterator.flat_map(|sample| [sample, sample]));
    } else if channels_count == 2 {
        frames.extend(samples_iterator);
    }

    let sample_rate = description.sample_rate();

    // stupid nearest-neighbor resampler
    if sample_rate != 44100 {
        let mut new_length = ((44100 as f32 / sample_rate as f32) * frames.len() as f32) as usize;

        // `new_length` must be an even number
        new_length -= new_length % 2;

        let mut resampled = vec![0.0; new_length];

        for (n, sample) in resampled.chunks_exact_mut(2).enumerate() {
            let ix = 2 * ((n as f32 / new_length as f32) * frames.len() as f32) as usize;
            sample[0] = frames[ix];
            sample[1] = frames[ix + 1];
        }
        return Ok(resampled);
    }

    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_vorbis_matches_float_across_loop_and_fractional_pitch() {
        let values: Vec<_> = (i16::MIN..=i16::MAX).collect();
        let floats: Vec<_> = values.iter().map(|&v| v as f32 / 32768.).collect();
        let compare = |data: Samples| {
            let (mut m, c) = mixer();
            let id = c.load_decoded(data);
            c.play(id, PlaySoundParams { looped: true, volume: 0.73 });
            m.fx.pitch = 0.75;
            let mut out = vec![0.; 100000];
            for block in out.chunks_mut(514) {
                m.fill_audio_buffer(block, block.len() / 2);
            }
            assert!(m.mixer_state[0].position < 6000.);
            out
        };
        assert_eq!(compare(Samples::Vorbis(values.into_boxed_slice())), compare(floats.into()));
    }

    #[test]
    fn local_vorbis_matches_previous_decoder_bit_for_bit() {
        let Some(path) = std::env::var_os("NEEDY_TEST_OGG") else { return };
        let bytes = std::fs::read(path).unwrap();
        let old = load_samples_from_file(&bytes).unwrap();
        let new = decode_samples(&bytes).unwrap();
        assert_eq!(old.len(), new.len());
        assert_eq!(new.bytes(), old.len() * 2);
        for (frame, pair) in old.chunks_exact(2).enumerate() {
            assert_eq!(new.stereo(frame).map(f32::to_bits), [pair[0].to_bits(), pair[1].to_bits()]);
        }
    }

    #[test]
    fn changing_loop_preserves_position_and_finishes_current_pass() {
        let (mut m, c) = mixer();
        let id = c.load_samples(ramp(4));
        c.play(id, PlaySoundParams { looped: false, volume: 1.0 });
        let mut buf = [0.0; 6];
        m.fill_audio_buffer(&mut buf, 3);
        assert_eq!(buf, [0., 0., 1., 1., 2., 2.]);
        c.set_looped_all(id, true);
        m.fill_audio_buffer(&mut buf, 3);
        assert_eq!(buf, [3., 3., 0., 0., 1., 1.]);
        assert_eq!(m.mixer_state[0].position, 2.0);
        c.set_looped_all(id, false);
        m.fill_audio_buffer(&mut buf, 3);
        assert_eq!(buf, [2., 2., 3., 3., 0., 0.]);
        assert!(m.mixer_state.is_empty());
    }

    #[test]
    fn decoded_samples_register_in_order_and_obey_stop_and_delete() {
        let (mut m, c) = mixer();
        let first = c.load_samples(vec![0.5; 16]);
        let second = c.load_samples(vec![0.25; 16]);
        assert_ne!(first, second);
        c.play(first, PlaySoundParams::default());
        c.play(second, PlaySoundParams::default());
        let mut output = [0.0; 4];
        m.fill_audio_buffer(&mut output, 2);
        assert_eq!(output, [0.75; 4]);
        c.stop_all(first);
        c.delete(first);
        m.fill_audio_buffer(&mut output, 2);
        assert_eq!(output, [0.25; 4]);
        assert!(!m.sounds.contains_key(&first));
        assert!(m.sounds.contains_key(&second));
    }

    #[test]
    fn queued_sound_keeps_decoded_sample_allocation() {
        let (mut m, c) = mixer();
        let data = ramp(1024).into_boxed_slice().into_vec();
        let allocation = data.as_ptr();
        c.send(AudioMessage::AddSound(0, data.into()));
        m.fill_audio_buffer(&mut [], 0);
        assert!(matches!(&*m.sounds[&0], Samples::Float(data) if data.as_ptr() == allocation));
    }

    fn mixer() -> (Mixer, MixerControl) {
        let (builder, control) = Mixer::new();
        (builder.build(), control)
    }

    fn ramp(frames: usize) -> Vec<f32> {
        let mut data = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            data.push(i as f32);
            data.push(i as f32);
        }
        data
    }

    #[test]
    fn hover_shifts_tone_without_extending_playback() {
        let (mut m, c) = mixer();
        let frames = SAMPLE_RATE as usize;
        let data = (0..frames).flat_map(|i| {
            let sample = (std::f32::consts::TAU * 440.0 * i as f32 / SAMPLE_RATE).sin();
            [sample, -sample]
        }).collect();
        let id = c.load_samples(data);
        c.play(id, PlaySoundParams::default());
        c.set_audio_fx(AudioFxParams {
            pitch_shift: 0.8,
            lowpass_cutoff: 1200.0,
            lowpass_q: 1.0,
            ..Default::default()
        });
        let mut output = vec![0.0; frames * 2];
        for block in output[..(frames - 1) * 2].chunks_mut(514) {
            let count = block.len() / 2;
            m.fill_audio_buffer(block, count);
        }
        assert_eq!(m.mixer_state[0].position, (frames - 1) as f64);
        m.fill_audio_buffer(&mut output[(frames - 1) * 2..], 1);
        assert!(m.mixer_state.is_empty());
        let tail = &output[frames..];
        assert!(tail.chunks_exact(2).all(|pair| (pair[0] + pair[1]).abs() < 1e-5));
        let hz = tail.windows(3).step_by(2).filter(|p| p[0] <= 0.0 && p[2] > 0.0).count() * 2;
        assert!((350..=354).contains(&hz), "{hz} Hz");
        println!("440 Hz -> {hz} Hz, source finished at {frames} frames");
    }

    #[test]
    fn fractional_pitch_advances_playback_position() {
        let (mut m, c) = mixer();
        m.sounds.insert(0, Arc::new(ramp(8).into()));
        c.play(
            0,
            PlaySoundParams {
                looped: true,
                volume: 1.0,
            },
        );
        c.set_audio_fx(AudioFxParams {
            pitch: 2.0,
            ..Default::default()
        });

        let mut buf = vec![0.0; 8 * 2];
        m.fill_audio_buffer(&mut buf, 8);

        let left: Vec<f32> = buf.chunks_exact(2).map(|f| f[0]).collect();
        assert_eq!(left, vec![0.0, 2.0, 4.0, 6.0, 0.0, 2.0, 4.0, 6.0]);
    }

    #[test]
    fn half_speed_pitch_repeats_samples() {
        let (mut m, c) = mixer();
        m.sounds.insert(0, Arc::new(ramp(8).into()));
        c.play(
            0,
            PlaySoundParams {
                looped: true,
                volume: 1.0,
            },
        );
        c.set_audio_fx(AudioFxParams {
            pitch: 0.5,
            ..Default::default()
        });

        let mut buf = vec![0.0; 8 * 2];
        m.fill_audio_buffer(&mut buf, 8);

        let left: Vec<f32> = buf.chunks_exact(2).map(|f| f[0]).collect();
        assert_eq!(left, vec![0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5]);
    }

    #[test]
    fn flange_peak_delay_does_not_wrap_to_recent_samples() {
        let (mut m, _) = mixer();
        m.flange_phase = std::f32::consts::FRAC_PI_2;
        let fx = AudioFxParams { flange_rate: 0.0, flange_wet: 1.0, flange_dry: 0.0, ..Default::default() };
        for frame in 0..=882 {
            let input = if frame == 0 { 1.0 } else { 0.0 };
            let out = m.apply_flange([input, 0.0], fx);
            assert_eq!(out[0], if frame == 882 { 1.0 } else { 0.0 });
        }
    }

    #[test]
    fn flange_modulates_both_channels_with_the_same_delay() {
        let (mut m, _) = mixer();
        let fx = AudioFxParams {
            flange_dry: 0.0,
            flange_wet: 1.0,
            flange_depth: 0.95,
            flange_rate: 0.2,
            ..Default::default()
        };
        let mut min_delay = f32::INFINITY;
        let mut max_delay = 0.0f32;
        for frame in 0..(SAMPLE_RATE / fx.flange_rate) as usize {
            let x = frame as f32;
            let [l, r] = m.apply_flange([x, -0.5 * x], fx);
            assert_eq!(r, -0.5 * l, "frame {frame}");
            if frame >= FLANGE_MAX_DELAY_FRAMES {
                let delay_ms = (x - l) * 1000.0 / SAMPLE_RATE;
                min_delay = min_delay.min(delay_ms);
                max_delay = max_delay.max(delay_ms);
            }
        }
        assert!((min_delay - 0.25).abs() < 0.001);
        assert!((max_delay - min_delay - 18.7625).abs() < 0.001);
    }

    #[test]
    fn flange_is_stereo_modulated_and_bypasses_at_zero() {
        let (mut m, _) = mixer();
        let mut buf = [0.25, -0.5];
        m.apply_fx(&mut buf, 1);
        assert_eq!(buf, [0.25, -0.5]);

        m.fx.flange_dry = 0.0;
        m.fx.flange_wet = 1.0;
        m.fx.flange_depth = 1.0;
        m.fx.flange_rate = 0.5;
        let mut impulse = vec![0.0; 2048 * 2];
        impulse[0] = 1.0;
        impulse[1] = -1.0;
        m.apply_fx(&mut impulse, 2048);
        assert!(impulse.iter().all(|sample| sample.is_finite()));
        assert!(impulse.chunks_exact(2).any(|pair| (pair[0] - pair[1]).abs() > 1e-4));
    }

    #[test]
    fn distortion_shapes_both_channels_and_bypasses_at_zero() {
        let (mut m, _) = mixer();
        let mut buf = [0.25, -0.25];
        m.apply_fx(&mut buf, 1);
        assert_eq!(buf, [0.25, -0.25]);
        m.fx.distortion = 0.5;
        m.apply_fx(&mut buf, 1);
        assert_eq!(buf, [0.5, -0.5]);
    }

    #[test]
    fn echo_repeats_the_dry_signal_after_the_delay() {
        let (mut m, c) = mixer();
        let mut data = vec![0.0; 1000 * 2];
        data[0] = 1.0;
        data[1] = 1.0;
        m.sounds.insert(0, Arc::new(data.into()));
        c.play(
            0,
            PlaySoundParams {
                looped: false,
                volume: 1.0,
            },
        );
        c.set_audio_fx(AudioFxParams {
            echo_wet: 0.5,
            echo_delay_ms: 10.0, // ~441 frames
            echo_decay: 0.5,
            ..Default::default()
        });

        let mut buf = vec![0.0; 700 * 2];
        m.fill_audio_buffer(&mut buf, 700);

        assert!((buf[0] - 0.5).abs() < 1e-6, "dry {}", buf[0]);
        assert!(buf[5 * 2].abs() < 1e-6, "before delay {}", buf[10]);
        let expected = (SAMPLE_RATE * 0.01) as usize;
        let echo = buf[(expected - 2) * 2..(expected + 3) * 2]
            .iter()
            .fold(0.0f32, |a, b| a.max(b.abs()));
        assert!((echo - 0.5).abs() < 1e-6, "echo {echo}");
    }

    #[test]
    fn lowpass_attenuates_high_frequencies() {
        let (mut m, c) = mixer();
        // Nyquist-rate square wave, 200 frames.
        let mut data = Vec::with_capacity(400);
        for i in 0..200 {
            let v = if i % 2 == 0 { 1.0 } else { -1.0 };
            data.push(v);
            data.push(v);
        }
        m.sounds.insert(0, Arc::new(data.into()));
        c.play(
            0,
            PlaySoundParams {
                looped: false,
                volume: 1.0,
            },
        );
        c.set_audio_fx(AudioFxParams {
            lowpass_cutoff: 1000.0,
            lowpass_q: 0.707,
            ..Default::default()
        });

        let mut buf = vec![0.0; 200 * 2];
        m.fill_audio_buffer(&mut buf, 200);

        let peak = buf.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        assert!(peak < 0.5, "lowpass peak {peak}");
        assert!(buf.iter().all(|s| s.is_finite()));
    }
}
