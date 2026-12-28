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
        let current = settings.lang();
        let lang = CP_LANGS.iter().position(|&l| l == current).unwrap_or(1);
        let res = RESOLUTIONS.iter().position(|&r| r == settings.resolution).unwrap_or(1);
        Cp {
            bgm: settings.bgm_volume.clamp(0, 100),
            se: settings.se_volume.clamp(0, 100),
            lang,
            res,
        }
    }
}

pub(super) const CP_LANGS: [needy::stream::Lang; 11] = [
    needy::stream::Lang::Jp,
    needy::stream::Lang::En,
    needy::stream::Lang::Cn,
    needy::stream::Lang::Ko,
    needy::stream::Lang::Tw,
    needy::stream::Lang::Vn,
    needy::stream::Lang::Fr,
    needy::stream::Lang::It,
    needy::stream::Lang::Ge,
    needy::stream::Lang::Sp,
    needy::stream::Lang::Ru,
];

pub(super) fn apply_resolution(r: &str) {
    #[cfg(target_os = "android")]
    {
        let _ = r;
        set_fullscreen(true);
    }
    #[cfg(not(target_os = "android"))]
    {
        match r {
            "FullScreen" => {
                set_fullscreen(true);
            }

            "Window" => {
                set_fullscreen(false);
                request_new_screen_size(1920.0, 1080.0);
            }
            _ => {
                set_fullscreen(false);
                request_new_screen_size(960.0, 540.0);
            }
        }
    }
}

const RESOLUTIONS: [&str; 3] = ["FullScreen", "Toubai", "Window"];

pub(super) fn res_name(i: usize) -> &'static str {
    RESOLUTIONS[i.min(2)]
}

pub(super) fn cp_action(act: &str, rect: SRect, cx: f32, cp: &mut Cp) -> Option<bool> {
    let slider = |cx: f32| {
        let inset = if rect.w == 440.0 && rect.h == 50.0 { 15.0 } else { 0.0 };
        let value = (cx - rect.x - inset) * 100.0 / (rect.w - inset).max(1.0);
        value.floor().clamp(0.0, 100.0) as i32
    };
    match act {
        "cp:bgm" => cp.bgm = slider(cx),
        "cp:se" => cp.se = slider(cx),
        "cp:ok" => return Some(true),
        "cp:cancel" => return Some(false),
        a => {
            if let Some(i) = a.strip_prefix("cp:res:").and_then(|i| i.parse::<usize>().ok()) {
                if i < RESOLUTIONS.len() {
                    cp.res = i;
                }
            }
            if let Some(i) = a.strip_prefix("cp:lang:").and_then(|i| i.parse::<usize>().ok()) {
                if i < CP_LANGS.len() {
                    cp.lang = i;
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use needy::{scene, settings::Settings};

    #[test]
    fn sliders_follow_rendered_handles_and_floor_fractional_values() {
        let mut cp = Cp::from(&Settings::default());
        let panel = scene::PanelView {
            bgm: 20,
            se: 60,
            lang: 1,
            res: 1,
        };
        let bounds = SRect {
            x: 80.0,
            y: 20.0,
            w: 680.0,
            h: 700.0,
        };
        let (items, hits) = scene::window_layout_dyn(
            &scene::prefabs(),
            "ControlPanel",
            "",
            bounds,
            &|_| None,
            &scene::Dyn {
                panel: Some(&panel),
                ..Default::default()
            },
        );
        for (act, slider, expected) in [("cp:bgm", "BGMSlider", 20), ("cp:se", "SESlider", 60)] {
            let rect = hits.iter().find(|h| h.action == act).unwrap().rect;
            let handle = items
                .iter()
                .find(|i| i.path.contains(slider) && i.path.ends_with("/Handle"))
                .unwrap()
                .rect;
            let center = handle.x + handle.w / 2.0;
            for (x, value) in [
                (rect.x - 1.0, 0),
                (center, expected),
                (center + 3.0, expected),
                (rect.x + rect.w + 1.0, 100),
            ] {
                assert_eq!(cp_action(act, rect, x, &mut cp), None);
                assert_eq!(
                    if act == "cp:bgm" { cp.bgm } else { cp.se },
                    value,
                    "{act} {rect:?} {handle:?} {x}"
                );
            }
        }
    }

    #[test]
    fn panel_choices_round_trip_and_ignore_unknown_indices() {
        let mut settings = Settings::default();
        let mut cp = Cp::from(&settings);
        let rect = SRect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 1.0,
        };
        cp_action("cp:bgm", rect, 59.9, &mut cp);
        cp_action("cp:se", rect, 80.0, &mut cp);
        assert_eq!((cp.bgm, cp.se), (59, 80));
        settings.bgm_volume = -1;
        settings.se_volume = 101;
        let loaded = Cp::from(&settings);
        assert_eq!((loaded.bgm, loaded.se), (0, 100));
        for (i, name) in ["FullScreen", "Toubai", "Window"].into_iter().enumerate() {
            cp_action(&format!("cp:res:{i}"), rect, 0.0, &mut cp);
            assert_eq!(res_name(cp.res), name);
            settings.resolution = name.into();
            assert_eq!(Cp::from(&settings).res, i);
        }
        for (i, lang) in CP_LANGS.into_iter().enumerate() {
            cp_action(&format!("cp:lang:{i}"), rect, 0.0, &mut cp);
            assert_eq!(cp.lang, i);
            settings.set_lang(lang);
            assert_eq!(Cp::from(&settings).lang, i);
        }
        cp_action("cp:res:3", rect, 0.0, &mut cp);
        cp_action("cp:lang:11", rect, 0.0, &mut cp);
        assert_eq!((cp.res, cp.lang), (2, 10));
    }
}
