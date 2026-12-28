use super::*;
use std::sync::mpsc;

#[test]
fn comment_hover_keeps_the_master_rate() {
    let hover = fx_params(needy::audio::comment_hover_fx());
    assert_eq!((hover.pitch, hover.pitch_shift), (1.0, 0.8));
    assert_eq!((hover.lowpass_cutoff, hover.lowpass_q), (1200.0, 1.0));
    let reset = fx_params(needy::audio::AudioFx::default());
    assert_eq!((reset.pitch, reset.pitch_shift), (1.0, 1.0));
    for (name, rate, shift) in [
        ("Weed", 2.0 / 3.0, 1.0),
        ("Psyche", 1.5, 2.0),
        ("WristCut", 0.55, 1.5),
        ("GoCrazy", 1.05, 2.0),
        ("Kyouizon", 1.05, 2.0),
    ] {
        let fx = fx_params(needy::audio::shader_fx(Some(name), 0.5));
        assert!((fx.pitch - rate).abs() < 1e-6, "{name}");
        assert_eq!(fx.pitch_shift, shift, "{name}");
    }
}

fn audio() -> Audio {
    Audio {
        catalog: needy::audio::catalog(),
        loaded: HashMap::new(),
        ctx: None,
        pending_bgm: None,
        bgm_decoder: None,
        channels: needy::audio::Channels::default(),
        bgm_vol: 0.6,
        se_vol: 0.8,
        se_last: HashMap::new(),
        looping_se: HashSet::new(),
        keep_audio: false,
        fx: needy::audio::AudioFx::default(),
    }
}

fn pending(a: &mut Audio, id: &str, looped: bool) -> mpsc::Sender<Decoded> {
    let (tx, rx) = mpsc::channel();
    a.channels.switch_bgm(id);
    a.pending_bgm = Some((id.into(), looped, rx));
    tx
}

#[test]
fn bank_preload_waits_for_bank_decode_and_survives_only_the_matching_handoff() {
    let mut a = audio();
    let id = needy::audio::start_cast_bgm(18, 1001);
    a.bgm_decoder = Some(BgmDecoder::new(|bytes| {
        assert!(!bytes.is_empty());
        Ok(vec![0.25, 0.5].into())
    }));
    let tx = pending(&mut a, "BANK_bank", false);
    a.preload_cast(id);
    assert!(a.bgm_decoder.as_ref().unwrap().cast.is_none());
    tx.send(vec![0.5].into()).unwrap();
    a.finish_bgm();
    a.preload_cast(id);
    a.evict_se(10.0);
    assert_eq!(a.channels.bgm.as_deref(), Some("BANK_bank"));
    assert!(a.pending_bgm.is_none());
    a.stop_before(Some(id));
    let rx = a.take_cast(id).unwrap();
    assert_eq!(
        rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap(),
        Decoded::from(vec![0.25, 0.5])
    );
    assert!(a.take_cast(id).is_none());
}

#[test]
fn bank_preload_is_discarded_on_stop_or_replacement() {
    let mut a = audio();
    a.bgm_decoder = Some(BgmDecoder::new(|_| Err(())));
    for op in 0..4 {
        a.channels.switch_bgm("BANK_bank");
        let (tx, rx) = mpsc::channel();
        a.bgm_decoder.as_mut().unwrap().cast = Some(("BGM_mainloop_middle".into(), rx));
        match op {
            0 => a.stop(),
            1 => a.stop_before(Some("BGM_mainloop_kenjo")),
            2 => a.stop_by_type("BANK_bank"),
            _ => a.stop_all(),
        }
        assert!(tx.send(vec![0.5].into()).is_err());
        a.stop();
    }
}

#[test]
fn failed_decode_allows_retry_without_clearing_replacement_music() {
    let mut a = audio();
    drop(pending(&mut a, "BGM_Train", true));
    a.finish_bgm();
    assert_eq!(
        a.channels.switch_bgm("BGM_Train"),
        needy::audio::BgmUpdate::Switched { previous: None }
    );
    drop(pending(&mut a, "BGM_Train", true));
    a.channels.switch_bgm("BANK_bank");
    a.finish_bgm();
    assert_eq!(a.channels.bgm.as_deref(), Some("BANK_bank"));
}

#[test]
fn stopping_a_mixer_source_cancels_only_its_pending_music() {
    let mut a = audio();
    let tx = pending(&mut a, "BGM_event_emo", true);
    for id in ["BANK_bank", "BGM_mainloop_kenjo", "SE_chime", "unknown"] {
        a.stop_by_type(id);
        assert_eq!(a.channels.bgm.as_deref(), Some("BGM_event_emo"));
        assert!(a.pending_bgm.is_some());
    }
    a.stop_by_type("BGM_Train");
    assert!(a.channels.bgm.is_none());
    assert!(a.pending_bgm.is_none());
    assert!(tx.send(vec![0.5; 2].into()).is_err());
    let _next = pending(&mut a, "BANK_bank", false);
    a.stop_by_type("BGM_Train");
    assert_eq!(a.channels.bgm.as_deref(), Some("BANK_bank"));
}

#[test]
fn drag_release_stops_the_whole_regular_source_before_the_next_cue() {
    for keep in [false, true] {
        let mut a = audio();
        a.keep_audio = keep;
        a.channels.switch_bgm("BGM_mainloop_kenjo");
        for id in [
            "SE_Boot",
            "SE_gamePlay",
            "SE_pill_guiiin",
            "CLICK_Click",
            "SE_zarazaranoise_lv2",
        ] {
            a.channels.play_se(id);
            a.se_last.insert(id.into(), 0.0);
        }
        a.looping_se.insert("SE_zarazaranoise_lv2".into());
        a.stop_by_type("SE_pill_guiiin");
        a.stop_by_type("SE_pill_guiiin");
        assert_eq!(a.channels.se, ["SE_Boot", "CLICK_Click"]);
        assert!(a.looping_se.is_empty());
        assert_eq!(a.se_last.len(), 2);
        a.channels.play_se("SE_poko");
        a.stop_by_type("SE_gagagagaga");
        assert_eq!(a.channels.se, ["CLICK_Click", "SE_poko"]);
        assert_eq!(a.channels.bgm.as_deref(), Some("BGM_mainloop_kenjo"));
        a.stop_all();
        assert_eq!(a.channels.bgm, None);
        assert!(a.channels.se.is_empty());
        assert_eq!(
            a.channels.switch_bgm("BGM_mainloop_kenjo"),
            needy::audio::BgmUpdate::Unchanged
        );
        assert!(a.se_last.is_empty());
    }
}

#[test]
fn group_stop_releases_cached_cues_after_the_estimated_finish() {
    for keep in [false, true] {
        let mut a = audio();
        a.keep_audio = keep;
        for id in ["SE_gamePlay", "SE_pill_guiiin", "CLICK_Click"] {
            a.channels.play_se(id);
            a.se_last.insert(id.into(), 0.0);
        }
        let now = SE_TTL - 1.0;
        a.evict_se(now);
        assert!(a.channels.se.is_empty());
        assert_eq!(a.se_last.len(), 3);
        a.stop_by_type("SE_gamePlay");
        assert_eq!(a.se_last, HashMap::from([("CLICK_Click".into(), 0.0)]));
        a.stop_by_type("CLICK_Click");
        assert!(a.se_last.is_empty());
    }
}

#[test]
fn ttl_releases_the_channel_together_with_the_cached_sound() {
    let mut a = audio();
    for (id, t) in [("unknown_a", 0.0), ("unknown_b", 0.5)] {
        a.channels.play_se(id);
        a.se_last.insert(id.into(), t);
    }
    a.evict_se(SE_TTL + 0.25);
    assert_eq!(a.channels.se, ["unknown_b"]);
    a.channels.play_se("unknown_a");
    assert_eq!(a.channels.se, ["unknown_b", "unknown_a"]);
}

#[test]
fn one_shots_finish_before_cache_eviction_even_for_preloaded_cues() {
    let mut a = audio();
    for id in ["SE_gamePlay", "SE_kari", "CLICK_Click"] {
        a.channels.play_se(id);
        a.se_last.insert(id.into(), 0.0);
    }
    a.evict_se(se_duration("SE_kari").max(se_duration("CLICK_Click")));
    assert_eq!(a.channels.se, ["SE_gamePlay"]);
    assert_eq!(a.se_last.len(), 3);
    a.evict_se(se_duration("SE_gamePlay"));
    assert!(a.channels.se.is_empty());
    a.evict_se(SE_TTL + 1.0);
    assert_eq!(a.se_last.len(), 1);
    assert!(a.se_last.contains_key("SE_kari"));
}

#[test]
fn repeated_one_shot_uses_latest_finish_and_frozen_clock_preserves_remaining_time() {
    let mut a = audio();
    let id = "SE_gamePlay";
    let duration = se_duration(id);
    for start in [0.0, 2.0] {
        a.channels.play_se(id);
        a.se_last.insert(id.into(), start);
        a.evict_se(start);
    }
    let anchor = se_cache_anchor(duration, 2.0, 4.0, 1.0, 0.5);
    a.se_last.insert(id.into(), anchor);
    for _ in 0..3 {
        a.evict_se(duration + 2.0);
        assert_eq!(a.channels.se, [id]);
    }
    a.evict_se(anchor + duration);
    assert!(a.channels.se.is_empty());
    a.channels.play_se("SE_gamePlay");
    a.se_last.insert(id.into(), anchor + duration);
    a.stop_by_type("SE_pill_guiiin");
    assert!(a.channels.se.is_empty());
    assert!(a.se_last.is_empty());
}
