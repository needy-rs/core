//! Loading and playing sounds.

#![allow(warnings)]

mod error;

pub use error::Error;

#[cfg(target_os = "android")]
#[path = "opensles_snd.rs"]
mod snd;

#[cfg(any(target_os = "linux", target_os = "dragonfly", target_os = "freebsd"))]
#[path = "alsa_snd.rs"]
mod snd;

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "coreaudio_snd.rs"]
mod snd;

#[cfg(target_os = "windows")]
#[path = "wasapi_snd.rs"]
mod snd;

#[cfg(target_arch = "wasm32")]
#[path = "web_snd.rs"]
mod snd;

#[cfg(not(target_arch = "wasm32"))]
mod mixer;

pub use snd::AudioContext;
#[cfg(target_arch = "wasm32")]
pub use snd::{Playback, Sound};

#[cfg(not(target_arch = "wasm32"))]
pub use mixer::{decode_samples, load_samples_from_file, Mixer, Playback, Samples, Sound};

pub struct PlaySoundParams {
    pub looped: bool,
    pub volume: f32,
}

impl Default for PlaySoundParams {
    fn default() -> PlaySoundParams {
        PlaySoundParams {
            looped: false,
            volume: 1.,
        }
    }
}

/// Global effects applied to the mixed stereo output.
///
/// This mirrors the small subset of the original game's audio mixer: playback
/// pitch, a resonant lowpass, an optional highpass and a feedback echo.
#[derive(Debug, Clone, Copy)]
pub struct AudioFxParams {
    pub pitch: f32,
    pub pitch_shift: f32,
    pub lowpass_cutoff: f32,
    pub lowpass_q: f32,
    pub echo_wet: f32,
    pub echo_delay_ms: f32,
    pub echo_decay: f32,
    pub highpass_cutoff: f32,
    pub flange_dry: f32,
    pub flange_wet: f32,
    pub flange_depth: f32,
    pub flange_rate: f32,
    pub distortion: f32,
}

impl Default for AudioFxParams {
    fn default() -> Self {
        Self {
            pitch: 1.0,
            pitch_shift: 1.0,
            lowpass_cutoff: 22_000.0,
            lowpass_q: 0.707,
            echo_wet: 0.0,
            echo_delay_ms: 800.0,
            echo_decay: 0.7,
            highpass_cutoff: 0.0,
            flange_dry: 1.0,
            flange_wet: 0.0,
            flange_depth: 1.0,
            flange_rate: 0.1,
            distortion: 0.0,
        }
    }
}
