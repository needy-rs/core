use macroquad::prelude::get_time;
use std::collections::{HashMap, HashSet};
use super::read_asset;

pub(super) struct Audio {
    pub(super) catalog: Vec<needy::audio::Sound>,
    pub(super) loaded: HashMap<String, quad_snd::Sound>,
    pub(super) ctx: Option<quad_snd::AudioContext>,

    pub(super) channels: needy::audio::Channels,

    pub(super) bgm_vol: f32,
    pub(super) se_vol: f32,

    pub(super) se_last: HashMap<String, f64>,

    pub(super) looping_se: HashSet<String>,

    pub(super) keep_audio: bool,


    pub(super) fx: needy::audio::AudioFx,
}

pub(super) const SE_TTL: f64 = 35.0;

pub(super) fn stale_se(se_last: &HashMap<String, f64>, bgm: Option<&str>, looping: &HashSet<String>, now: f64) -> Vec<String> {
    let mut stale: Vec<String> = se_last
        .iter()
        .filter(|(k, t)| now - **t > SE_TTL && bgm != Some(k.as_str()) && !looping.contains(k.as_str()))
        .map(|(k, _)| k.clone())
        .collect();
    stale.sort();
    stale
}

pub(super) fn fx_params(fx: needy::audio::AudioFx) -> quad_snd::AudioFxParams {
    quad_snd::AudioFxParams {
        pitch: fx.pitch,
        lowpass_cutoff: fx.lowpass_cutoff,
        lowpass_q: fx.lowpass_q,
        echo_wet: fx.echo_wet,
        echo_delay_ms: fx.echo_delay_ms,
        echo_decay: fx.echo_decay,
        highpass_cutoff: fx.highpass_cutoff,
    }
}

impl Audio {
    pub(super) fn ensure_ctx(&mut self) -> &quad_snd::AudioContext {
        if self.ctx.is_none() {
            let ctx = quad_snd::AudioContext::new();
            ctx.set_audio_fx(fx_params(self.fx));
            self.ctx = Some(ctx);
        }
        self.ctx.as_ref().unwrap()
    }

    pub(super) fn unload(&mut self, id: &str) {
        if let Some(s) = self.loaded.remove(id) {
            if let Some(ctx) = &self.ctx {
                s.stop(ctx);
                s.delete(ctx);
            }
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
                    if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO load failed {id} ({path}): {e}"); }
                    return None;
                }
            };
            let ctx = self.ensure_ctx();
            let snd = quad_snd::Sound::load(ctx, &bytes);
            self.loaded.insert(id.to_string(), snd);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO loaded {id} ({file})"); }
        }
        self.loaded.get(id)
    }

    pub(super) async fn se(&mut self, id: &str) {
        self.se_looped(id, false).await;
    }

    pub(super) async fn se_looped(&mut self, id: &str, looped: bool) {

        let vol = needy::audio::find(&self.catalog, id)
            .map_or(needy::audio::mixer_gain("SE_REGULAR"), |s| s.volume())
            * self.se_vol;
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO se {id} vol {vol} loop {looped}"); }
        self.channels.play_se(id);
        if looped { self.looping_se.insert(id.to_string()); }
        if self.load(id).await.is_some() {
            if let (Some(ctx), Some(s)) = (self.ctx.as_ref(), self.loaded.get(id)) {
                s.play(ctx, quad_snd::PlaySoundParams { looped, volume: vol });
            }
        }
        let now = get_time();
        self.se_last.insert(id.to_string(), now);
        self.evict_se(now);
    }

    pub(super) async fn enter_ending_screen(&mut self) {
        let (stop_all, se) = needy::audio::ending_screen_audio();
        if stop_all { self.stop_all(); }
        self.se(se).await;
    }

    pub(super) fn evict_se(&mut self, now: f64) {
        if self.keep_audio { return; }
        for id in stale_se(&self.se_last, self.channels.bgm.as_deref(), &self.looping_se, now) {
            self.unload(&id);
            self.se_last.remove(&id);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO evict se {id}"); }
        }
    }

    pub(super) async fn bgm(&mut self, id: &str, looped: bool) {
        let previous = match self.channels.switch_bgm(id) {
            needy::audio::BgmUpdate::Unchanged => return,
            needy::audio::BgmUpdate::Switched { previous } => previous,
        };

        let volume = needy::audio::find(&self.catalog, id)
            .map_or(needy::audio::mixer_gain("BGM_REGULAR"), |s| s.volume())
            * self.bgm_vol;

        if let Some(old) = previous {
            if self.keep_audio {
                if let Some(s) = self.loaded.get(&old) {
                    if let Some(ctx) = &self.ctx { s.stop(ctx); }
                }
            } else {
                self.unload(&old);
            }
            self.se_last.remove(&old);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop bgm {old} (unloaded)"); }
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO bgm {id} vol {volume} loop {looped}"); }
        if self.load(id).await.is_some() {
            if let (Some(ctx), Some(s)) = (self.ctx.as_ref(), self.loaded.get(id)) {
                s.play(ctx, quad_snd::PlaySoundParams { looped, volume });
            }
        }
    }

    pub(super) fn set_volumes(&mut self, bgm: f32, se: f32) {
        self.bgm_vol = bgm;
        self.se_vol = se;

        let bgm_id = self.channels.bgm.clone();
        if let Some(ctx) = &self.ctx {
            if let Some(id) = bgm_id.as_ref() {
                let cat = needy::audio::find(&self.catalog, id).map_or(needy::audio::mixer_gain("BGM_REGULAR"), |s| s.volume());
                if let Some(s) = self.loaded.get(id) { s.set_volume(ctx, bgm * cat); }
            }

            for (id, s) in &self.loaded {
                if Some(id) == bgm_id.as_ref() { continue; }
                let cat = needy::audio::find(&self.catalog, id).map_or(needy::audio::mixer_gain("SE_REGULAR"), |x| x.volume());
                s.set_volume(ctx, se * cat);
            }
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO volumes bgm {bgm:.3} se {se:.3}"); }
    }



    pub(super) fn set_shader_fx(&mut self, fx: needy::audio::AudioFx) {
        if fx == self.fx { return; }
        self.fx = fx;
        if let Some(ctx) = &self.ctx {
            ctx.set_audio_fx(fx_params(fx));
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() {
            eprintln!("AUDIO fx pitch={:.3} lowpass={:.0} q={:.2} echo={:.2}/{:.0}ms/decay={:.2} highpass={:.0}",
                fx.pitch, fx.lowpass_cutoff, fx.lowpass_q, fx.echo_wet, fx.echo_delay_ms, fx.echo_decay, fx.highpass_cutoff);
        }
    }

    pub(super) fn stop(&mut self) {
        if let Some(old) = self.channels.stop_bgm() {
            if self.keep_audio {
                if let Some(s) = self.loaded.get(&old) {
                    if let Some(ctx) = &self.ctx { s.stop(ctx); }
                }
            } else {
                self.unload(&old);
            }
            self.se_last.remove(&old);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop bgm {old} (unloaded)"); }
        }
    }

    pub(super) fn stop_by_type(&mut self, id: &str) {
        let category = needy::audio::find(&self.catalog, id).map_or("", |s| s.category.as_str());
        if self.channels.stop_by_type(id, category) {
            if needy::audio::stop_target(category) == needy::audio::StopTarget::Bgm && !self.keep_audio {
                self.unload(id);
                self.se_last.remove(id);
            } else if let Some(s) = self.loaded.get(id) {
                if let Some(ctx) = &self.ctx { s.stop(ctx); }
            }
            self.looping_se.remove(id);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop-type {id}"); }
        }
    }

    pub(super) fn stop_all(&mut self) {
        self.channels.stop_all();
        if let Some(ctx) = &self.ctx {
            for s in self.loaded.values() { s.stop(ctx); }
        }

        if !self.keep_audio {
            let ids: Vec<String> = self.loaded.keys().cloned().collect();
            for id in ids { self.unload(&id); }
        }
        self.se_last.clear();
        self.looping_se.clear();
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop-all (unloaded)"); }
    }
}

pub(super) fn sound_pcm_bytes(id: &str) -> usize {
    thread_local! {
        static TABLE: std::cell::OnceCell<HashMap<String, usize>> = const { std::cell::OnceCell::new() };
    }
    TABLE.with(|t| {
        let m = t.get_or_init(|| serde_json::from_str(include_str!("../../../data/sound_pcm.json")).unwrap_or_default());
        *m.get(id).unwrap_or(&0)
    })
}
