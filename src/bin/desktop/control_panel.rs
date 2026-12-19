use macroquad::prelude::*;
use needy::scene::Rect as SRect;

#[derive(Clone)]
pub(super) struct Cp {
    pub(super) bgm: i32,
    pub(super) se: i32,
    pub(super) lang: usize,
    pub(super) res: usize,
}

impl Cp {
    pub(super) fn from(settings: &needy::settings::Settings) -> Self {
        let lang = [needy::stream::Lang::Jp, needy::stream::Lang::En, needy::stream::Lang::Cn, needy::stream::Lang::Ko, needy::stream::Lang::Tw, needy::stream::Lang::Vn, needy::stream::Lang::Fr, needy::stream::Lang::It, needy::stream::Lang::Ge, needy::stream::Lang::Sp, needy::stream::Lang::Ru]
            .iter().position(|l| *l == settings.lang()).unwrap_or(1);
        let res = match settings.resolution.as_str() { "FullScreen" => 0, "Window" => 2, _ => 1 };
        Cp { bgm: settings.bgm_volume, se: settings.se_volume, lang, res }
    }
}

pub(super) const CP_LANGS: [needy::stream::Lang; 11] = [needy::stream::Lang::Jp, needy::stream::Lang::En, needy::stream::Lang::Cn, needy::stream::Lang::Ko, needy::stream::Lang::Tw, needy::stream::Lang::Vn, needy::stream::Lang::Fr, needy::stream::Lang::It, needy::stream::Lang::Ge, needy::stream::Lang::Sp, needy::stream::Lang::Ru];




pub(super) fn apply_resolution(r: &str) {
    #[cfg(target_os = "android")]
    {
        let _ = r;
        set_fullscreen(true);
    }
    #[cfg(not(target_os = "android"))]
    {
        match r {
            "FullScreen" => { set_fullscreen(true); }


            "Window" => { set_fullscreen(false); request_new_screen_size(1920.0, 1080.0); }
            _ => { set_fullscreen(false); request_new_screen_size(960.0, 540.0); }
        }
    }
}

pub(super) fn res_name(i: usize) -> &'static str { ["FullScreen", "Toubai", "Window"][i.min(2)] }

pub(super) fn cp_action(act: &str, rect: SRect, cx: f32, cp: &mut Cp) -> Option<bool> {
    let slider = |cx: f32| (((cx - rect.x) / rect.w.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as i32;
    match act {
        "cp:bgm" => cp.bgm = slider(cx),
        "cp:se" => cp.se = slider(cx),
        "cp:ok" => return Some(true),
        "cp:cancel" => return Some(false),
        a => {
            if let Some(i) = a.strip_prefix("cp:res:").and_then(|i| i.parse::<usize>().ok()) { if i < 3 { cp.res = i; } }
            if let Some(i) = a.strip_prefix("cp:lang:").and_then(|i| i.parse().ok()) { cp.lang = i; }
        }
    }
    None
}
