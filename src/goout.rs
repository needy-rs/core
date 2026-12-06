//! Карта «おでかけ» (`Odekake.prefab`) и поездка `NgoEvent.GoOut`/`BackFromOdekake`.
//!
//! В декомпиляции открытие станции задаёт `Odekake.Awake`, а поезд и реплики после прогулки —
//! `NgoEvent.GoOut`/`BackFromOdekake` (базовый класс `Action_Odekake*`).

/// `Odekake.Awake`: `GingaStation.SetActive(active)`.
/// Станция «銀河ステーション» видна, только если сегодня `isTodayGangimari` (после передоза
/// `OkusuriDaypass*`) и в стримах уже использовалась плашка `Kaidan` 5 уровня.
pub fn ginga_visible(is_today_gangimari: bool, used_kaidan5: bool) -> bool {
    is_today_gangimari && used_kaidan5
}

/// Окно поезда `GoOut()`: `Train_Ginga` для концовки, иначе по части дня.
pub fn train_app(cmd_id: &str, day_part: i32) -> &'static str {
    if cmd_id == "OdekakeGinga" {
        "Train_Ginga"
    } else {
        match day_part {
            0 => "Train",
            1 => "Train_twilight",
            _ => "Train_night",
        }
    }
}

/// Кадры поезда из `m_PPtrCurves` клипа: `OdekakeAnimation` (день) — `odekake_train_000`/`001_1`,
/// `_evening` — `_0`, `_night` — `_1`, `_galaxy` — четыре `odekake_train_ge_*`.
pub const TRAIN_FRAMES_DAY: [&str; 2] = ["odekake_train_000.png", "odekake_train_001_1.png"];
pub const TRAIN_FRAMES_EVENING: [&str; 2] = ["odekake_train_000_0.png", "odekake_train_001_0.png"];
pub const TRAIN_FRAMES_NIGHT: [&str; 2] = ["odekake_train_000_1.png", "odekake_train_001.png"];
pub const TRAIN_FRAMES_GALAXY: [&str; 4] =
    ["odekake_train_ge_000.png", "odekake_train_ge_001.png", "odekake_train_ge_002.png", "odekake_train_ge_003.png"];

/// `Train.m_AnchoredPosition.x`: ключ 1.1666666 (443) — поезд выезжает, 3.15 — встал по центру.
const TRAIN_ENTER: f32 = 1.166_666_6;
/// `Ground (1)/Fence` и `Ground (1)/Pole`: `m_IsActive` 1→0 на 11.916667 с.
const FENCE_HIDE: f32 = 11.916_667;
/// `Line.m_IsActive` 0→1 на 13.016666 с (только клип `_galaxy`, 18 с).
const GALAXY_LINE_SHOW: f32 = 13.016_666;

/// `Ground.m_AnchoredPosition.x`: -555→0→555 за 2 с, на 12–13 с затухание до 0 (клип 13.017 с).
const GROUND_X: &[(f32, f32)] = &[
    (0.0, -555.0),
    (1.0, 0.0),
    (1.983_333_3, 555.0),
    (2.0, -555.0),
    (3.0, 0.0),
    (3.983_333_3, 555.0),
    (4.0, -555.0),
    (5.0, 0.0),
    (5.983_333, 555.0),
    (6.0, -555.0),
    (7.0, 0.0),
    (7.983_333, 555.0),
    (8.0, -555.0),
    (9.0, 0.0),
    (9.983_334, 555.0),
    (10.0, -555.0),
    (11.0, 0.0),
    (11.983_334, 555.0),
    (12.0, -555.0),
    (13.0, 0.0),
];
/// `Ground (1).m_AnchoredPosition.x`: та же кривая со сдвигом +540 (-15→540→1095).
const GROUND1_X: &[(f32, f32)] = &[
    (0.0, -15.0),
    (1.0, 540.0),
    (1.983_333_3, 1095.0),
    (2.0, -15.0),
    (3.0, 540.0),
    (3.983_333_3, 1095.0),
    (4.0, -15.0),
    (5.0, 540.0),
    (5.983_333, 1095.0),
    (6.0, -15.0),
    (7.0, 540.0),
    (7.983_333, 1095.0),
    (8.0, -15.0),
    (9.0, 540.0),
    (9.983_334, 1095.0),
    (10.0, -15.0),
    (11.0, 540.0),
    (11.983_334, 1095.0),
    (12.0, -15.0),
    (13.0, 540.0),
];
/// `Town.m_AnchoredPosition.x`: -212→-196 по 2 px за 1.5 с, после 12 с стоит.
const TOWN_X: &[(f32, f32)] = &[
    (0.0, -212.0),
    (1.5, -210.0),
    (3.0, -208.0),
    (4.5, -206.0),
    (6.0, -204.0),
    (7.5, -202.0),
    (9.0, -200.0),
    (10.5, -198.0),
    (12.0, -196.0),
];
/// `Mountain.m_AnchoredPosition.x`: 237→253; первый отрезок в клипе 237→239.07266 (тангенты куба).
const MOUNTAIN_X: &[(f32, f32)] = &[
    (0.0, 237.0),
    (1.5, 239.072_66),
    (3.0, 241.0),
    (4.5, 243.0),
    (6.0, 245.0),
    (7.5, 247.0),
    (9.0, 249.0),
    (10.5, 251.0),
    (12.0, 253.0),
];
/// `Train.m_AnchoredPosition.x`: 443 (1.1667 с) → 0 (3.15 с) → 0 (9.5 с) → -443 (11.5 с).
const TRAIN_X: &[(f32, f32)] = &[(TRAIN_ENTER, 443.0), (3.15, 0.0), (9.5, 0.0), (11.5, -443.0)];

/// `_galaxy`: `Ground.x` с доп. ключом на 7.016667 (9.406906) — сцена «проваливается» вниз.
const GALAXY_GROUND_X: &[(f32, f32)] = &[
    (0.0, -555.0),
    (1.0, 0.0),
    (1.983_333_3, 555.0),
    (2.0, -555.0),
    (3.0, 0.0),
    (3.983_333_3, 555.0),
    (4.0, -555.0),
    (5.0, 0.0),
    (5.983_333, 555.0),
    (6.0, -555.0),
    (7.0, 0.0),
    (7.016_667, 9.406_906),
    (7.983_333, 555.0),
    (8.0, -555.0),
    (9.0, 0.0),
    (9.983_334, 555.0),
    (10.0, -555.0),
    (11.0, 0.0),
    (11.983_334, 555.0),
    (12.0, -555.0),
    (13.0, 0.0),
];
const GALAXY_GROUND1_X: &[(f32, f32)] = &[
    (0.0, -15.0),
    (1.0, 540.0),
    (1.983_333_3, 1095.0),
    (2.0, -15.0),
    (3.0, 540.0),
    (3.983_333_3, 1095.0),
    (4.0, -15.0),
    (5.0, 540.0),
    (5.983_333, 1095.0),
    (6.0, -15.0),
    (7.0, 540.0),
    (7.983_333, 1095.0),
    (8.0, -15.0),
    (9.0, 540.0),
    (9.983_334, 1095.0),
    (10.0, -15.0),
    (11.0, 540.0),
    (11.983_334, 1095.0),
    (12.0, -15.0),
    (13.0, 540.0),
];
const GALAXY_TRAIN_X: &[(f32, f32)] = &[(TRAIN_ENTER, 443.0), (3.15, 0.0), (7.0, 0.0), (9.0, -443.0)];
const GALAXY_TRAIN_Y: &[(f32, f32)] = &[(0.0, -57.0), (7.0, -57.0), (7.016_667, -60.0), (10.5, -389.0)];
const GALAXY_GROUND_Y: &[(f32, f32)] = &[(0.0, 0.0), (7.0, 0.0), (7.016_667, -3.0), (10.5, -332.0)];
const GALAXY_GROUND1_Y: &[(f32, f32)] = &[(0.0, 0.0), (7.0, 0.0), (7.016_667, -3.0), (10.5, -332.0)];
const GALAXY_TOWN_Y: &[(f32, f32)] = &[(0.0, -92.0), (7.0, -92.0), (7.016_667, -95.0), (10.5, -424.0)];
const GALAXY_MOUNTAIN_Y: &[(f32, f32)] = &[(0.0, -103.0), (7.0, -103.0), (7.016_667, -106.0), (10.5, -435.0)];
const GALAXY_BG_Y: &[(f32, f32)] = &[(0.0, 178.0), (7.016_667, 178.0), (10.5, -151.0)];
const GALAXY_SHINE_X: &[(f32, f32)] = &[(0.0, -268.0), (9.75, -268.0), (13.0, -4.0), (18.0, 1.0)];
const GALAXY_SHINE_Y: &[(f32, f32)] = &[(0.0, 25.0), (9.75, -27.0), (13.0, 60.0), (18.0, 79.0)];

/// Поза окна `OdekakeAnimation*` в момент `t` секунд от открытия окна.
/// Поля — абсолютные `anchoredPosition` узлов, как в кривых клипа.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OdekakePose {
    pub ground_x: f32,
    pub ground1_x: f32,
    pub town_x: f32,
    pub mountain_x: f32,
    pub train_x: f32,
    pub ground_y: f32,
    pub ground1_y: f32,
    pub town_y: f32,
    pub mountain_y: f32,
    pub train_y: f32,
    pub bg_y: f32,
    pub shine_x: f32,
    pub shine_y: f32,
    /// `m_IsActive` `Fence`/`Pole`: после 11.917 с выключены.
    pub fence: bool,
    pub pole: bool,
    /// `Line`: в клипах дня включена, в `_galaxy` появляется на 13.0167 с.
    pub line: bool,
    /// Кадр `m_PPtrCurves` (`odekake_train_*`), меняется каждые 1/6 с.
    pub sprite: &'static str,
}

fn curve(keys: &[(f32, f32)], t: f32) -> f32 {
    let Some(&(t0, v0)) = keys.first() else { return 0.0 };
    if t <= t0 {
        return v0;
    }
    for w in keys.windows(2) {
        let ((ta, va), (tb, vb)) = (w[0], w[1]);
        if t <= tb {
            return if tb > ta { va + (vb - va) * (t - ta) / (tb - ta) } else { vb };
        }
    }
    keys.last().map_or(v0, |k| k.1)
}

fn train_frames(app: &str) -> Option<&'static [&'static str]> {
    match app {
        "Train" => Some(&TRAIN_FRAMES_DAY),
        "Train_twilight" => Some(&TRAIN_FRAMES_EVENING),
        "Train_night" => Some(&TRAIN_FRAMES_NIGHT),
        "Train_Ginga" => Some(&TRAIN_FRAMES_GALAXY),
        _ => None,
    }
}

/// Окно поездки (`Train*`): к нему применяются кривые `OdekakeAnimation*`.
pub fn is_train_window(app: &str) -> bool {
    train_frames(app).is_some()
}

/// `m_PPtrCurves` — шаг 1/6 с; в дневных клипах кадры `000`/`001` чередуются,
/// в `_galaxy` — цикл из четырёх `ge`-кадров, который стартует со второго.
fn train_frame_index(galaxy: bool, t: f32) -> usize {
    const STEP: f32 = 1.0 / 6.0;
    if t < TRAIN_ENTER {
        // до выезда: `000` (в дневных клипах на 1.0–1.1667 с уже `001`)
        return if !galaxy && t >= 1.0 { 1 } else { 0 };
    }
    let n = ((t - TRAIN_ENTER) / STEP).floor().max(0.0) as usize;
    if galaxy {
        (1 + n) % TRAIN_FRAMES_GALAXY.len()
    } else {
        n % 2
    }
}

/// Кривые клипа `OdekakeAnimation*` окна `app` в момент `t` (секунды от открытия).
/// `None` — окно не поездка.
pub fn odekake_pose(app: &str, t: f32) -> Option<OdekakePose> {
    let frames = train_frames(app)?;
    let t = t.max(0.0);
    let galaxy = app == "Train_Ginga";
    let sprite = frames[train_frame_index(galaxy, t)];
    Some(if galaxy {
        OdekakePose {
            ground_x: curve(GALAXY_GROUND_X, t),
            ground1_x: curve(GALAXY_GROUND1_X, t),
            town_x: curve(TOWN_X, t),
            mountain_x: curve(MOUNTAIN_X, t),
            train_x: curve(GALAXY_TRAIN_X, t),
            ground_y: curve(GALAXY_GROUND_Y, t),
            ground1_y: curve(GALAXY_GROUND1_Y, t),
            town_y: curve(GALAXY_TOWN_Y, t),
            mountain_y: curve(GALAXY_MOUNTAIN_Y, t),
            train_y: curve(GALAXY_TRAIN_Y, t),
            bg_y: curve(GALAXY_BG_Y, t),
            shine_x: curve(GALAXY_SHINE_X, t),
            shine_y: curve(GALAXY_SHINE_Y, t),
            fence: t < FENCE_HIDE,
            // в `_galaxy` `Pole.m_IsActive` = 0 с первого кадра
            pole: false,
            line: t >= GALAXY_LINE_SHOW,
            sprite,
        }
    } else {
        OdekakePose {
            ground_x: curve(GROUND_X, t),
            ground1_x: curve(GROUND1_X, t),
            town_x: curve(TOWN_X, t),
            mountain_x: curve(MOUNTAIN_X, t),
            train_x: curve(TRAIN_X, t),
            ground_y: 0.0,
            ground1_y: 0.0,
            town_y: -92.0,
            mountain_y: -103.0,
            train_y: -80.0,
            bg_y: 178.0,
            shine_x: 0.0,
            shine_y: 0.0,
            fence: t < FENCE_HIDE,
            pole: t < FENCE_HIDE,
            line: true,
            sprite,
        }
    })
}

/// `NgoEvent.GoOut`: после поезда возвращает основной трек по подписчикам и дню.
/// Порядок проверок как в источнике: `Follower` 10 000/100 000, затем `DayIndex` 11/20.
pub fn mainloop_after_goout(day: i32, follower: i32) -> &'static str {
    let mut id = "BGM_mainloop_kenjo";
    if follower >= 10_000 {
        id = "BGM_mainloop_normal";
    }
    if follower >= 100_000 {
        id = "BGM_mainloop_yami";
    }
    if day >= 11 {
        id = "BGM_mainloop_middle";
    }
    if day >= 20 {
        id = "BGM_mainloop_shuban";
    }
    id
}

/// `BackFromOdekake`: `UnityEngine.Random.Range(0, 5)` → одна из пяти реплик `HangOut_LINE00N`.
pub fn back_jine(roll: u32) -> &'static str {
    match roll % 5 {
        0 => "HangOut_LINE002",
        1 => "HangOut_LINE003",
        2 => "HangOut_LINE004",
        3 => "HangOut_LINE005",
        _ => "HangOut_LINE001",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ginga_station_needs_gangimari_and_kaidan5() {
        assert!(!ginga_visible(false, false));
        assert!(!ginga_visible(false, true));
        assert!(!ginga_visible(true, false));
        assert!(ginga_visible(true, true));
    }

    #[test]
    fn train_window_follows_day_part_and_ending() {
        assert_eq!(train_app("OdekakeShibuya", 0), "Train");
        assert_eq!(train_app("OdekakeShibuya", 1), "Train_twilight");
        assert_eq!(train_app("OdekakeShibuya", 2), "Train_night");
        assert_eq!(train_app("OdekakeGinga", 2), "Train_Ginga");
    }

    #[test]
    fn mainloop_bgm_matches_goout_source_order() {
        assert_eq!(mainloop_after_goout(1, 1), "BGM_mainloop_kenjo");
        assert_eq!(mainloop_after_goout(1, 10_000), "BGM_mainloop_normal");
        assert_eq!(mainloop_after_goout(1, 100_000), "BGM_mainloop_yami");
        assert_eq!(mainloop_after_goout(11, 1), "BGM_mainloop_middle");
        assert_eq!(mainloop_after_goout(20, 1), "BGM_mainloop_shuban");
        assert_eq!(mainloop_after_goout(20, 100_000), "BGM_mainloop_shuban");
        for (d, f) in [(1, 1), (11, 10_000), (20, 100_000)] {
            assert!(crate::audio::find(&crate::audio::catalog(), mainloop_after_goout(d, f)).is_some(), "{d}/{f}");
        }
    }

    #[test]
    fn back_from_odekake_picks_all_five_lines() {
        let got: Vec<&str> = (0..5).map(back_jine).collect();
        assert_eq!(got, ["HangOut_LINE002", "HangOut_LINE003", "HangOut_LINE004", "HangOut_LINE005", "HangOut_LINE001"]);
        // `Random.Range(0, 5)` никогда не даёт 5
        assert_eq!(back_jine(5), "HangOut_LINE002");
        for id in got {
            assert!(crate::master::line().find(id).is_some(), "нет реплики {id}");
        }
    }

    #[test]
    fn odekake_ground_curves_match_clip_keys() {
        // `Ground.x`: -555→0→555 за 2 с (ключи 0/1/1.983333/2), `Ground (1)` — та же кривая +540
        for app in ["Train", "Train_twilight", "Train_night"] {
            let pose = |t: f32| odekake_pose(app, t).unwrap();
            let near = |got: f32, want: f32| assert!((got - want).abs() < 0.01, "{app}: {got} != {want}");
            near(pose(0.0).ground_x, -555.0);
            near(pose(0.5).ground_x, -277.5);
            near(pose(1.0).ground_x, 0.0);
            near(pose(1.5).ground_x, 555.0 * 0.5 / 0.983_333_3);
            near(pose(2.0).ground_x, -555.0);
            near(pose(4.0).ground_x, -555.0);
            // вторая плитка сдвинута на 540: -15→540→1095
            near(pose(0.0).ground1_x, -15.0);
            near(pose(1.0).ground1_x, 540.0);
            near(pose(1.5).ground1_x, 540.0 + 555.0 * 0.5 / 0.983_333_3);
            near(pose(2.0).ground1_x, -15.0);
            // после 12 с клип затухает: `Ground` 0, `Ground (1)` 540
            near(pose(12.5).ground_x, -277.5);
            near(pose(13.0).ground_x, 0.0);
            near(pose(13.0).ground1_x, 540.0);
            // фон (город/горы) едет медленно и к 12 с замирает
            near(pose(0.0).town_x, -212.0);
            near(pose(6.0).town_x, -204.0);
            near(pose(12.0).town_x, -196.0);
            near(pose(20.0).town_x, -196.0);
            near(pose(0.0).mountain_x, 237.0);
            near(pose(12.0).mountain_x, 253.0);
        }
    }

    #[test]
    fn odekake_train_enters_waits_and_leaves() {
        let pose = |t: f32| odekake_pose("Train", t).unwrap();
        // `Train.x`: 443 (1.1667) → 0 (3.15) → 0 (9.5) → -443 (11.5)
        assert!((pose(0.0).train_x - 443.0).abs() < 0.01, "за правым краем окна");
        assert!((pose(TRAIN_ENTER).train_x - 443.0).abs() < 0.01);
        assert!((pose(2.0).train_x - 443.0 * (1.0 - (2.0 - TRAIN_ENTER) / (3.15 - TRAIN_ENTER))).abs() < 0.05);
        assert!(pose(3.2).train_x.abs() < 0.01, "поезд встал по центру");
        assert!(pose(9.4).train_x.abs() < 0.01);
        assert!((pose(11.5).train_x + 443.0).abs() < 0.01);
        assert!((pose(12.0).train_x + 443.0).abs() < 0.01, "после клипа поезд за кадром");
        // окно 524 px, спрайт 330 px: поезд виден, пока |x| < 524/2 + 330/2
        let visible = |x: f32| x.abs() < 262.0 + 165.0;
        assert!(!visible(pose(0.0).train_x), "в начале окна его ещё нет");
        assert!(visible(pose(3.2).train_x) && visible(pose(5.0).train_x) && visible(pose(9.4).train_x));
        assert!(!visible(pose(11.5).train_x), "уехал за левый край");
        // в `_galaxy` поезд уходит раньше и опускается сценой
        let gin = |t: f32| odekake_pose("Train_Ginga", t).unwrap();
        assert!(gin(7.0).train_x.abs() < 0.01);
        assert!((gin(9.0).train_x + 443.0).abs() < 0.01);
        assert!(gin(9.0).train_y < gin(7.0).train_y, "Y-кривая опускает поезд");
    }

    #[test]
    fn odekake_train_sprite_switches_every_sixth_second() {
        // дневной клип: `odekake_train_000` / `odekake_train_001_1`, шаг 1/6 с
        let day = |t: f32| odekake_pose("Train", t).unwrap().sprite;
        assert_eq!(day(0.5), TRAIN_FRAMES_DAY[0]);
        assert_eq!(day(1.05), TRAIN_FRAMES_DAY[1]);
        assert_eq!(day(1.2), TRAIN_FRAMES_DAY[0]);
        assert_eq!(day(1.4), TRAIN_FRAMES_DAY[1]);
        assert_eq!(day(1.55), TRAIN_FRAMES_DAY[0]);
        // вечер/ночь — свои файлы
        assert_eq!(odekake_pose("Train_twilight", 1.2).unwrap().sprite, TRAIN_FRAMES_EVENING[0]);
        assert_eq!(odekake_pose("Train_night", 1.4).unwrap().sprite, TRAIN_FRAMES_NIGHT[1]);
        // `_galaxy`: четыре `ge`-кадра, цикл стартует с `ge_001` на 1.1667 с
        let gin = |t: f32| odekake_pose("Train_Ginga", t).unwrap().sprite;
        assert_eq!(gin(0.5), TRAIN_FRAMES_GALAXY[0]);
        assert_eq!(gin(1.2), TRAIN_FRAMES_GALAXY[1]);
        assert_eq!(gin(1.35), TRAIN_FRAMES_GALAXY[2]);
        assert_eq!(gin(1.52), TRAIN_FRAMES_GALAXY[3]);
        assert_eq!(gin(1.7), TRAIN_FRAMES_GALAXY[0]);
        // все файлы лежат в `assets/scene` (иначе `ensure_tex` нарисует пустоту)
        for f in TRAIN_FRAMES_DAY.iter().chain(TRAIN_FRAMES_EVENING.iter()).chain(TRAIN_FRAMES_NIGHT.iter()).chain(TRAIN_FRAMES_GALAXY.iter()) {
            assert!(std::path::Path::new("assets/scene").join(f).is_file(), "нет {f}");
        }
    }

    #[test]
    fn odekake_fence_and_pole_hide_at_11_917() {
        let p = |t: f32| odekake_pose("Train", t).unwrap();
        assert!(p(0.0).fence && p(0.0).pole);
        assert!(p(11.9).fence && p(11.9).pole);
        assert!(!p(12.0).fence && !p(12.0).pole, "`m_IsActive` 1→0 на 11.916667");
        // `_galaxy`: `Pole` выключен с первого кадра, `Line` появляется на 13.0167
        let gin = |t: f32| odekake_pose("Train_Ginga", t).unwrap();
        assert!(gin(0.0).fence);
        assert!(!gin(0.0).pole);
        assert!(!gin(13.0).line);
        assert!(gin(13.1).line);
        // остальные окна: `Line` в клипе не анимируется и видна
        assert!(p(0.0).line);
        assert!(!is_train_window("GoOut"));
        assert!(is_train_window("Train_Ginga"));
    }
}
