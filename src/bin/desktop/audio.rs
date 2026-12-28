use super::get_time;
use super::read_asset;
use std::collections::{HashMap, HashSet};

#[cfg(not(target_arch = "wasm32"))]
use quad_snd::{decode_samples, Samples as Decoded};
#[cfg(target_arch = "wasm32")]
type Decoded = Vec<f32>;

type DecodeJob = (Vec<u8>, std::sync::mpsc::Sender<Decoded>);

#[derive(Default)]
struct DecodeQueue {
    latest: Option<DecodeJob>,
    closed: bool,
}

pub(super) struct BgmDecoder {
    cast: Option<(String, std::sync::mpsc::Receiver<Decoded>)>,
    queue: std::sync::Arc<(std::sync::Mutex<DecodeQueue>, std::sync::Condvar)>,
}

impl BgmDecoder {
    fn new(decode: impl Fn(&[u8]) -> Result<Decoded, ()> + Send + 'static) -> Self {
        let queue = std::sync::Arc::new((std::sync::Mutex::new(DecodeQueue::default()), std::sync::Condvar::new()));
        let worker = queue.clone();
        std::thread::spawn(move || loop {
            let job = {
                let (lock, wake) = &*worker;
                let mut state = lock.lock().unwrap();
                while state.latest.is_none() && !state.closed {
                    state = wake.wait(state).unwrap();
                }
                if state.closed {
                    return;
                }
                state.latest.take().unwrap()
            };
            if let Ok(Ok(samples)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decode(&job.0))) {
                if !samples.is_empty() {
                    let _ = job.1.send(samples);
                }
            }
        });
        Self { queue, cast: None }
    }

    fn submit(&self, bytes: Vec<u8>, tx: std::sync::mpsc::Sender<Decoded>) {
        let (lock, wake) = &*self.queue;
        lock.lock().unwrap().latest = Some((bytes, tx));
        wake.notify_one();
    }

    fn cancel(&self) {
        self.queue.0.lock().unwrap().latest = None;
    }
}

impl Drop for BgmDecoder {
    fn drop(&mut self) {
        let (lock, wake) = &*self.queue;
        let mut state = lock.lock().unwrap();
        state.latest = None;
        state.closed = true;
        wake.notify_one();
    }
}

pub(super) struct Audio {
    pub(super) catalog: Vec<needy::audio::Sound>,
    pub(super) loaded: HashMap<String, quad_snd::Sound>,
    pub(super) ctx: Option<quad_snd::AudioContext>,
    pub(super) pending_bgm: Option<(String, bool, std::sync::mpsc::Receiver<Decoded>)>,
    pub(super) bgm_decoder: Option<BgmDecoder>,

    pub(super) channels: needy::audio::Channels,

    pub(super) bgm_vol: f32,
    pub(super) se_vol: f32,

    pub(super) se_last: HashMap<String, f64>,

    pub(super) looping_se: HashSet<String>,

    pub(super) keep_audio: bool,

    pub(super) fx: needy::audio::AudioFx,
}

pub(super) const SE_TTL: f64 = 35.0;

fn se_duration(id: &str) -> f64 {
    sound_pcm_bytes(id) as f64 / (44_100.0 * 2.0 * 4.0)
}

fn se_cache_anchor(duration: f64, anchor: f64, now: f64, old_pitch: f32, new_pitch: f32) -> f64 {
    let remaining = anchor + duration - now;
    if remaining <= 0.0 || old_pitch == new_pitch {
        return anchor;
    }
    let source_left = remaining * old_pitch.max(0.01) as f64;
    now + source_left / new_pitch.max(0.01) as f64 - duration
}

#[test]
fn slow_one_shot_survives_cache_eviction_across_pitch_changes() {
    let id = "SE_wind";
    let duration = se_duration(id);
    let slow = needy::audio::shader_fx(Some("Weed"), 1.0).pitch;
    let start = se_cache_anchor(duration, 0.0, 0.0, 1.0, slow);
    let mut last = HashMap::from([(id.to_owned(), start)]);
    let looping = HashSet::new();
    assert!(duration < SE_TTL && duration / slow as f64 > 75.0);
    assert!(stale_se(&last, None, &looping, 75.0).is_empty());

    let reset = se_cache_anchor(duration, start, 30.0, slow, 1.0);
    last.insert(id.to_owned(), reset);
    assert!((reset - 20.0).abs() < 0.001);
    assert!(stale_se(&last, None, &looping, 45.0).is_empty());
    assert_eq!(se_cache_anchor(duration, reset, 50.0, 1.0, slow), reset);
    assert_eq!(stale_se(&last, None, &looping, 56.0), [id]);
}

#[cfg(test)]
#[path = "audio_tests.rs"]
mod tests;

#[cfg(test)]
mod decoder_tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn empty_music_decode_signals_failure_and_worker_accepts_retry() {
        let decoder = BgmDecoder::new(|bytes| Ok(vec![0.5; bytes.len()].into()));
        let (tx, rx) = mpsc::channel();
        decoder.submit(Vec::new(), tx);
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );

        let (tx, rx) = mpsc::channel();
        decoder.submit(vec![1, 2], tx);
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            Decoded::from(vec![0.5, 0.5])
        );
    }

    #[test]
    fn horror_static_and_clicks_are_one_shots_even_when_loop_requested() {
        use needy::audio::StopTarget::{Bgm, Se};
        let catalog = needy::audio::catalog();
        for id in ["SE_zarazaranoise_lv2", "CLICK_Click"] {
            assert_eq!(playback_request(&catalog, id, true), Some((Se, false)));
        }
        for looped in [false, true] {
            assert_eq!(
                playback_request(&catalog, "BGM_zarazaranoise_lv2", looped),
                Some((Bgm, looped))
            );
        }
    }

    #[test]
    fn repeated_music_updates_pending_loop_without_restarting_decode() {
        let (tx, rx) = mpsc::channel();
        let mut pending = Some(("BANK_bank".to_owned(), false, rx));
        update_pending_loop(&mut pending, "BANK_bank", true);
        update_pending_loop(&mut pending, "BGM_event_emo", false);
        assert!(pending.as_ref().unwrap().1);
        update_pending_loop(&mut pending, "BANK_bank", false);
        let (_, looped, rx) = pending.unwrap();
        assert!(!looped);
        tx.send(vec![0.5].into()).unwrap();
        assert_eq!(rx.try_recv().unwrap(), Decoded::from(vec![0.5]));
    }

    #[test]
    fn playback_rejects_empty_and_unknown_mixer_categories() {
        let mut catalog = needy::audio::catalog();
        for category in ["", "VOICE"] {
            catalog[0].category = category.into();
            assert_eq!(playback_route(&catalog, &catalog[0].id), None);
        }
    }

    #[test]
    fn playback_route_uses_catalog_category_before_switching_music() {
        let catalog = needy::audio::catalog();
        for id in ["BANK_bank", "BGM_event_emo"] {
            assert_eq!(playback_route(&catalog, id), Some(needy::audio::StopTarget::Bgm));
        }
        for id in ["SE_Boot", "CLICK_Click"] {
            assert_eq!(playback_route(&catalog, id), Some(needy::audio::StopTarget::Se));
        }
        assert_eq!(playback_route(&catalog, "BGM_unknown"), None);
    }

    #[test]
    fn one_worker_decodes_only_active_and_latest_request() {
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let decoder = BgmDecoder::new(move |bytes| {
            started_tx.send(bytes[0]).unwrap();
            if bytes[0] == 0 {
                release_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            Ok(vec![bytes[0] as f32].into())
        });
        let (first_tx, first_rx) = mpsc::channel();
        decoder.submit(vec![0], first_tx);
        assert_eq!(started_rx.recv_timeout(Duration::from_secs(5)).unwrap(), 0);
        drop(first_rx);
        let mut results = Vec::new();
        for id in 1..=100 {
            let (tx, rx) = mpsc::channel();
            decoder.submit(vec![id], tx);
            results.push(rx);
        }
        assert!(started_rx.try_recv().is_err());
        for rx in &results[..99] {
            assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        }
        release_tx.send(()).unwrap();
        assert_eq!(started_rx.recv_timeout(Duration::from_secs(5)).unwrap(), 100);
        assert_eq!(
            results[99].recv_timeout(Duration::from_secs(5)).unwrap(),
            Decoded::from(vec![100.0])
        );
        assert!(started_rx.try_recv().is_err());
    }

    #[test]
    fn cancellation_removes_queued_bytes_and_drop_does_not_wait_for_decode() {
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let decoder = BgmDecoder::new(move |_| {
            started_tx.send(()).unwrap();
            release_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            Ok(vec![0.0].into())
        });
        let (tx, rx) = mpsc::channel();
        decoder.submit(vec![0], tx);
        started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        drop(rx);
        let (tx, rx) = mpsc::channel();
        decoder.submit(vec![1; 1024], tx);
        decoder.cancel();
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        assert!(decoder.queue.0.lock().unwrap().latest.is_none());
        drop(decoder);
        release_tx.send(()).unwrap();
        assert!(started_rx.recv_timeout(Duration::from_secs(5)).is_err());
    }
}

const WINDOW_SOUNDS: &[&str] = &[
    "SE_kari",
    "SE_window_close",
    "SE_pirodown",
    "SE_command_execute",
    #[cfg(not(target_os = "android"))]
    "SE_poko",
];

#[test]
fn window_sounds_include_pointer_click_and_survive_idle_eviction() {
    assert_eq!(WINDOW_SOUNDS.contains(&"SE_poko"), cfg!(not(target_os = "android")));
    let total: usize = WINDOW_SOUNDS.iter().map(|id| sound_pcm_bytes(id)).sum();
    assert!(total > 0 && total < 1280 * 1024);
    let mut last = HashMap::from([("SE_other".to_owned(), 0.0)]);
    for &id in WINDOW_SOUNDS {
        assert!(sound_pcm_bytes(id) > 0);
        last.insert(id.to_owned(), 0.0);
    }
    assert_eq!(stale_se(&last, None, &HashSet::new(), SE_TTL + 1.0), ["SE_other"]);
}

pub(super) fn stale_se(
    se_last: &HashMap<String, f64>,
    bgm: Option<&str>,
    looping: &HashSet<String>,
    now: f64,
) -> Vec<String> {
    let mut stale: Vec<String> = se_last
        .iter()
        .filter(|(k, t)| {
            now - **t > SE_TTL
                && bgm != Some(k.as_str())
                && !looping.contains(k.as_str())
                && !WINDOW_SOUNDS.contains(&k.as_str())
        })
        .map(|(k, _)| k.clone())
        .collect();
    stale.sort();
    stale
}

pub(super) fn fx_params(fx: needy::audio::AudioFx) -> quad_snd::AudioFxParams {
    quad_snd::AudioFxParams {
        pitch: fx.pitch,
        pitch_shift: fx.pitch_shift,
        lowpass_cutoff: fx.lowpass_cutoff,
        lowpass_q: fx.lowpass_q,
        echo_wet: fx.echo_wet,
        echo_delay_ms: fx.echo_delay_ms,
        echo_decay: fx.echo_decay,
        highpass_cutoff: fx.highpass_cutoff,
        flange_dry: fx.flange_dry,
        flange_wet: fx.flange_wet,
        flange_depth: fx.flange_depth,
        flange_rate: fx.flange_rate,
        distortion: fx.distortion,
    }
}

fn playback_request(
    catalog: &[needy::audio::Sound],
    id: &str,
    looped: bool,
) -> Option<(needy::audio::StopTarget, bool)> {
    let route = playback_route(catalog, id)?;
    Some((route, looped && route == needy::audio::StopTarget::Bgm))
}

fn playback_route(catalog: &[needy::audio::Sound], id: &str) -> Option<needy::audio::StopTarget> {
    let sound = needy::audio::find(catalog, id)?;
    (sound.is_bgm() || sound.category.contains("CLICK") || sound.category.contains("SE"))
        .then(|| needy::audio::stop_target(&sound.category))
}

fn update_pending_loop(
    pending: &mut Option<(String, bool, std::sync::mpsc::Receiver<Decoded>)>,
    id: &str,
    looped: bool,
) {
    if let Some((track, flag, _)) = pending {
        if track == id {
            *flag = looped;
        }
    }
}

impl Audio {
    pub(super) fn preload_cast(&mut self, id: &str) {
        if self.channels.bgm.as_deref() != Some("BANK_bank")
            || self.pending_bgm.is_some()
            || self.loaded.contains_key(id)
        {
            return;
        }
        let Some(decoder) = self.bgm_decoder.as_mut() else {
            return;
        };
        if decoder.cast.is_some() {
            return;
        }
        let Some(sound) = needy::audio::find(&self.catalog, id) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        decoder.cast = Some((id.to_owned(), rx));
        if let Ok(bytes) = read_asset(&needy::audio::path(sound)) {
            decoder.submit(bytes, tx);
            if std::env::var_os("NEEDY_AUDIO_LOG").is_some() {
                eprintln!("AUDIO preload cast {id}");
            }
        }
    }

    fn take_cast(&mut self, id: &str) -> Option<std::sync::mpsc::Receiver<Decoded>> {
        let (track, rx) = self.bgm_decoder.as_mut()?.cast.take()?;
        (track == id).then_some(rx)
    }

    fn playback_gain(&self, id: &str) -> f32 {
        needy::audio::find(&self.catalog, id).map_or(0.0, |sound| sound.playback_gain(self.bgm_vol, self.se_vol))
    }

    fn cancel_bgm_decode(&mut self) {
        self.pending_bgm = None;
        if let Some(decoder) = &mut self.bgm_decoder {
            decoder.cast = None;
            decoder.cancel();
        }
    }
    pub(super) fn ensure_ctx(&mut self) -> &quad_snd::AudioContext {
        if self.ctx.is_none() {
            let ctx = quad_snd::AudioContext::new();
            #[cfg(target_os = "android")]
            super::lifecycle::register(&ctx);
            ctx.set_audio_fx(fx_params(self.fx));
            self.ctx = Some(ctx);
        }
        self.ctx.as_ref().unwrap()
    }

    fn release(&mut self, id: &str) {
        self.se_last.remove(id);
        self.looping_se.remove(id);
        if self.keep_audio || WINDOW_SOUNDS.contains(&id) {
            if let (Some(ctx), Some(sound)) = (&self.ctx, self.loaded.get(id)) {
                sound.stop(ctx);
            }
        } else if let (Some(ctx), Some(sound)) = (&self.ctx, self.loaded.remove(id)) {
            sound.stop(ctx);
            sound.delete(ctx);
        }
    }

    pub(super) async fn preload_window_sounds(&mut self) {
        for id in WINDOW_SOUNDS {
            self.load(id).await;
        }
    }

    pub(super) async fn load(&mut self, id: &str) -> Option<&quad_snd::Sound> {
        if !self.loaded.contains_key(id) {
            let (file, path) = {
                let sd = needy::audio::find(&self.catalog, id)?;
                (sd.file.clone(), needy::audio::path(sd))
            };
            let bytes = match read_asset(&path) {
                Ok(bytes) => bytes,
                Err(e) => {
                    if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                        eprintln!("AUDIO load failed {id} ({path}): {e}");
                    }
                    return None;
                }
            };
            let ctx = self.ensure_ctx();
            let snd = quad_snd::Sound::load(ctx, &bytes);
            self.loaded.insert(id.to_string(), snd);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                eprintln!("AUDIO loaded {id} ({file})");
            }
        }
        self.loaded.get(id)
    }

    pub(super) async fn se(&mut self, id: &str) {
        self.se_looped(id, false).await;
    }

    pub(super) async fn se_looped(&mut self, id: &str, looped: bool) {
        self.play(id, looped).await;
    }

    pub(super) async fn bgm(&mut self, id: &str, looped: bool) {
        self.play(id, looped).await;
    }

    async fn play(&mut self, id: &str, looped: bool) {
        match playback_request(&self.catalog, id, looped) {
            Some((needy::audio::StopTarget::Bgm, looped)) => self.play_music(id, looped).await,
            Some((needy::audio::StopTarget::Se, looped)) => self.play_effect(id, looped).await,
            None => {}
        }
    }

    async fn play_effect(&mut self, id: &str, looped: bool) {
        let vol = self.playback_gain(id);
        self.load(id).await;
        let (Some(ctx), Some(s)) = (&self.ctx, self.loaded.get(id)) else {
            return;
        };
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
            eprintln!("AUDIO se {id} vol {vol} loop {looped}");
        }
        s.play(ctx, quad_snd::PlaySoundParams { looped, volume: vol });
        self.channels.play_se(id);
        let now = get_time();
        let anchor = se_cache_anchor(se_duration(id), now, now, 1.0, self.fx.pitch);
        self.se_last.insert(id.to_string(), anchor);
        self.evict_se(now);
    }

    pub(super) async fn enter_ending_screen(&mut self) {
        let (stop_all, se) = needy::audio::ending_screen_audio();
        if stop_all {
            self.stop_all();
        }
        self.se(se).await;
    }

    pub(super) fn evict_se(&mut self, now: f64) {
        self.finish_bgm();
        self.channels.se.retain(|id| {
            let Some(anchor) = self.se_last.get(id) else {
                return true;
            };
            let duration = se_duration(id);
            self.looping_se.contains(id) || duration == 0.0 || now < anchor + duration
        });
        for id in stale_se(&self.se_last, self.channels.bgm.as_deref(), &self.looping_se, now) {
            self.channels.stop_se(&id);
            self.release(&id);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                eprintln!("AUDIO evict se {id}");
            }
        }
    }

    async fn play_music(&mut self, id: &str, looped: bool) {
        let previous = match self.channels.switch_bgm(id) {
            needy::audio::BgmUpdate::Unchanged => {
                update_pending_loop(&mut self.pending_bgm, id, looped);
                if let (Some(ctx), Some(sound)) = (&self.ctx, self.loaded.get(id)) {
                    sound.set_looped(ctx, looped);
                }
                return;
            }
            needy::audio::BgmUpdate::Switched { previous } => previous,
        };
        let cast = self.take_cast(id);
        if cast.is_none() {
            self.cancel_bgm_decode();
        }

        let volume = self.playback_gain(id);

        if let Some(old) = previous {
            self.release(&old);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                eprintln!("AUDIO stop bgm {old}");
            }
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
            eprintln!("AUDIO bgm {id} vol {volume} loop {looped}");
        }
        if id == "BGM_InternetOverdose" {
            if self.load(id).await.is_some() {
                if let (Some(ctx), Some(s)) = (self.ctx.as_ref(), self.loaded.get(id)) {
                    s.play(ctx, quad_snd::PlaySoundParams { looped, volume });
                }
            } else {
                self.channels.stop_bgm();
            }
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.load(id).await.is_some() {
                if let (Some(ctx), Some(s)) = (self.ctx.as_ref(), self.loaded.get(id)) {
                    s.play(ctx, quad_snd::PlaySoundParams { looped, volume });
                }
            } else {
                self.channels.stop_bgm();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(rx) = cast {
                self.pending_bgm = Some((id.to_owned(), looped, rx));
                self.finish_bgm();
                if self.channels.bgm.is_some() {
                    return;
                }
                self.channels.switch_bgm(id);
            }
            if let (Some(ctx), Some(s)) = (self.ctx.as_ref(), self.loaded.get(id)) {
                s.play(ctx, quad_snd::PlaySoundParams { looped, volume });
                return;
            }
            let Some(sd) = needy::audio::find(&self.catalog, id) else {
                self.channels.stop_bgm();
                return;
            };
            let path = needy::audio::path(sd);
            let bytes = match read_asset(&path) {
                Ok(bytes) => bytes,
                Err(e) => {
                    self.channels.stop_bgm();
                    if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                        eprintln!("AUDIO load failed {id} ({path}): {e}");
                    }
                    return;
                }
            };
            self.ensure_ctx();
            let (tx, rx) = std::sync::mpsc::channel();
            let decoder = self.bgm_decoder.get_or_insert_with(|| BgmDecoder::new(decode_samples));
            decoder.submit(bytes, tx);
            self.pending_bgm = Some((id.to_string(), looped, rx));
        }
    }

    fn finish_bgm(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some((id, looped, rx)) = self.pending_bgm.as_ref() else {
                return;
            };
            let samples = match rx.try_recv() {
                Ok(samples) => samples,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    if self.channels.bgm.as_deref() == Some(id.as_str()) {
                        self.channels.stop_bgm();
                    }
                    self.pending_bgm = None;
                    return;
                }
            };
            if self.channels.bgm.as_deref() == Some(id.as_str()) {
                let volume = self.playback_gain(id);
                if let Some(ctx) = self.ctx.as_ref() {
                    let sound = quad_snd::Sound::from_decoded(ctx, samples);
                    sound.play(
                        ctx,
                        quad_snd::PlaySoundParams {
                            looped: *looped,
                            volume,
                        },
                    );
                    self.loaded.insert(id.clone(), sound);
                    if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                        eprintln!("AUDIO decoded bgm {id}");
                    }
                }
            }
            self.pending_bgm = None;
        }
    }

    pub(super) fn set_volumes(&mut self, bgm: f32, se: f32) {
        self.bgm_vol = bgm;
        self.se_vol = se;

        if let Some(ctx) = &self.ctx {
            for (id, s) in &self.loaded {
                s.set_volume(ctx, self.playback_gain(id));
            }
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
            eprintln!("AUDIO volumes bgm {bgm:.3} se {se:.3}");
        }
    }

    pub(super) fn set_shader_fx(&mut self, fx: needy::audio::AudioFx) {
        if fx == self.fx {
            return;
        }
        if self.fx.pitch != fx.pitch && !self.se_last.is_empty() {
            let now = get_time();
            for (id, anchor) in &mut self.se_last {
                *anchor = se_cache_anchor(se_duration(id), *anchor, now, self.fx.pitch, fx.pitch);
            }
        }
        self.fx = fx;
        if let Some(ctx) = &self.ctx {
            ctx.set_audio_fx(fx_params(fx));
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
            eprintln!(
                "AUDIO fx pitch={:.3} shift={:.3} lowpass={:.0} q={:.2} echo={:.2}/{:.0}ms/decay={:.2} highpass={:.0}",
                fx.pitch,
                fx.pitch_shift,
                fx.lowpass_cutoff,
                fx.lowpass_q,
                fx.echo_wet,
                fx.echo_delay_ms,
                fx.echo_decay,
                fx.highpass_cutoff
            );
        }
    }

    pub(super) fn stop(&mut self) {
        self.stop_before(None);
    }

    pub(super) fn stop_before(&mut self, next: Option<&str>) {
        let handoff = self.channels.bgm.as_deref() == Some("BANK_bank")
            && self
                .bgm_decoder
                .as_ref()
                .and_then(|d| d.cast.as_ref())
                .is_some_and(|(track, _)| Some(track.as_str()) == next);
        if !handoff {
            self.cancel_bgm_decode();
        }
        if let Some(old) = self.channels.stop_bgm() {
            self.release(&old);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                eprintln!("AUDIO stop bgm {old}");
            }
        }
    }

    pub(super) fn stop_by_type(&mut self, id: &str) {
        for playing in self.channels.stop_by_type(id, &self.catalog) {
            if playing == "BANK_bank"
                || self
                    .pending_bgm
                    .as_ref()
                    .is_some_and(|(pending, _, _)| pending == &playing)
            {
                self.cancel_bgm_decode();
            }
            self.release(&playing);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
                eprintln!("AUDIO stop-type {id} stopped {playing}");
            }
        }
        let Some(target) = needy::audio::find(&self.catalog, id) else {
            return;
        };
        if target.is_bgm() {
            return;
        }
        let cached: Vec<_> = self
            .catalog
            .iter()
            .filter(|sound| sound.category == target.category && self.se_last.contains_key(&sound.id))
            .map(|sound| sound.id.clone())
            .collect();
        for cue in cached {
            self.release(&cue);
        }
    }

    pub(super) fn stop_all(&mut self) {
        self.cancel_bgm_decode();
        self.channels.stop_all();
        if let Some(ctx) = &self.ctx {
            for (id, s) in &self.loaded {
                s.stop(ctx);
                if !self.keep_audio && !WINDOW_SOUNDS.contains(&id.as_str()) {
                    s.delete(ctx);
                }
            }
        }
        if !self.keep_audio {
            self.loaded.retain(|id, _| WINDOW_SOUNDS.contains(&id.as_str()));
        }
        self.se_last.clear();
        self.looping_se.clear();
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
            eprintln!("AUDIO stop-all");
        }
    }
}

pub(super) fn sound_pcm_bytes(id: &str) -> usize {
    thread_local! {
        static TABLE: std::cell::OnceCell<HashMap<String, usize>> = const { std::cell::OnceCell::new() };
    }
    TABLE.with(|t| {
        let m = t.get_or_init(|| {
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/sound_pcm.json"))).unwrap_or_default()
        });
        *m.get(id).unwrap_or(&0)
    })
}
