use needy::scene::{self, Rect as SRect};

#[derive(Default)]
pub(super) enum JineFinale {
    #[default]
    Idle,
    Publish(u64),
    Drain,
    Departure(u64),
    Dialog(u64),
    Done,
}

impl JineFinale {
    pub(super) fn skip_wait(&mut self, now: u64) {
        match self {
            Self::Publish(at) | Self::Departure(at) | Self::Dialog(at) => *at = now,
            Self::Idle | Self::Drain | Self::Done => {}
        }
    }

    pub(super) fn tick(
        &mut self,
        now: u64,
        game: &mut needy::game::Game,
        runner: &mut needy::runner::Runner,
        fx: &mut Vec<(u64, needy::actionfx::Fx)>,
    ) {
        use needy::actionfx::Fx;
        use needy::live::{MIDDLE, SLOW};
        if game.flags.now_ending_name.as_deref() != Some("Jine") {
            *self = Self::Idle;
            return;
        }
        match *self {
            Self::Idle => {
                runner.clear();
                game.notifications.clear_event_queue = false;
                *self = Self::Publish(now + u64::from(MIDDLE));
            }
            Self::Publish(at) if now >= at => {
                if game.tweet_queue.is_empty() {
                    *self = Self::Departure(now + u64::from(SLOW));
                } else {
                    fx.push((now, Fx::ShootTweets));
                    *self = Self::Drain;
                }
            }
            Self::Drain if game.tweet_queue.is_empty() => *self = Self::Departure(now + u64::from(SLOW)),
            Self::Departure(at) if now >= at => {
                use needy::status::StatusType::{Love, Yami};
                game.windows.new_window("Webcam", true);
                let clip = needy::webcam::action_clip(
                    needy::webcam::Action::GoOut,
                    game.status.get(Yami),
                    game.status.get(Love),
                    game.flags.is_horror,
                );
                fx.push((now, Fx::Anim(clip)));
                *self = Self::Dialog(now + u64::from(MIDDLE));
            }
            Self::Dialog(at) if now >= at => {
                if game.finish_jine_ending() {
                    *self = Self::Done;
                }
            }
            _ => {}
        }
    }
}

#[test]
fn jine_finale_click_skips_one_wait_and_never_skips_pending_posts() {
    use needy::actionfx::Fx;
    let mut game = needy::game::Game::new();
    game.midokumushi = 5;
    game.midoku_tweet();
    let mut runner = needy::runner::Runner::new();
    let mut fx = vec![];
    let mut finale = JineFinale::default();
    let mut click = |now, game: &mut needy::game::Game, fx: &mut Vec<_>| {
        finale.skip_wait(now);
        finale.tick(now, game, &mut runner, fx);
    };
    click(0, &mut game, &mut fx);
    assert!(fx.is_empty());
    click(10, &mut game, &mut fx);
    assert!(matches!(fx.pop(), Some((10, Fx::ShootTweets))));
    click(20, &mut game, &mut fx);
    assert!(fx.is_empty() && !game.tweet_queue.is_empty());
    game.shoot_all_tweets();
    click(30, &mut game, &mut fx);
    assert!(fx.is_empty());
    click(40, &mut game, &mut fx);
    assert!(matches!(fx.pop(), Some((40, Fx::Anim(_)))));
    assert!(!game.windows.is_app_open("EndingDialog"));
    click(50, &mut game, &mut fx);
    assert!(game.windows.is_app_open("EndingDialog"));
    click(60, &mut game, &mut fx);
    assert_eq!(game.achievements.iter().filter(|id| *id == "Ending_Jine").count(), 1);
    assert!(fx.is_empty());
}

pub(super) fn ending_shortcut_alpha(name: Option<&str>, forum_open: bool) -> Option<f32> {
    Some(match name? {
        "Yami" if !forum_open => 1.0,
        "Yami" | "Av" | "Healthy" | "Ntr" | "Jikka" | "Bad" | "Sukisuki" | "Stressful" | "NetShut" | "Sucide"
        | "Kyouso" | "Happy" | "Grand" | "Lust" => 0.0,
        "Normal" | "Needy" | "Ideon" | "DarkAngel" | "Yarisute" => 0.4,
        "Work" => 0.2,
        _ => return None,
    })
}

pub(super) fn completed_game() -> needy::game::Game {
    let mut game = needy::game::Game::new();
    game.flags.now_ending = true;
    game.flags.ending_completed = true;
    game.flags.now_ending_name = Some("Completed".into());
    game
}

pub(super) fn line_image(t: &needy::master::Table, id: &str) -> Option<String> {
    t.find(id)
        .and_then(|r| needy::scene::jine_photo_file(r.str("ImageId")))
        .map(str::to_string)
}

pub(super) fn ending_images(id: &str) -> &'static [&'static str] {
    match id {
        "Ending_Ideon" => &["wikipedia", "seinarukana", "news", "futaba2", "futaba", "insta"],
        "Ending_Kyouso" => &["kyouso_ending"],
        "Ending_NetShut" => &["tweet_selfie_cho_net_disconnection"],
        _ => &[],
    }
}

pub(super) fn reveal_ideon_images(settings: &mut needy::settings::Settings) {
    for image in ending_images("Ending_Ideon") {
        settings.add_image(image);
    }
}

pub(super) fn start_sucide_cast(runner: &mut needy::runner::Runner, hits: &[scene::Hit], point: (f32, f32)) -> bool {
    if !hits.iter().any(|h| h.name == "liveend" && h.rect.contains(point)) {
        return false;
    }
    runner.enqueue("Action_HaishinStart");
    true
}

pub(super) fn kyouso_picture_done(elapsed_ms: u64, clicked: bool) -> bool {
    let slow = u64::from(needy::live::SLOW);
    elapsed_ms >= slow * 6 || clicked && elapsed_ms >= slow
}

pub(super) fn cast_tail_ms(scenario: &str) -> u32 {
    use needy::live::MIDDLE;
    match scenario {
        "Ending_kyouso_haishin" => MIDDLE * 2,
        "Netatip_Yamihaishin_Level5" => MIDDLE + 2400,
        _ => MIDDLE,
    }
}

pub(super) enum CastExit {
    Picture(&'static str),
    Finished,
    Continue,
}

pub(super) fn finish_broadcast(game: &mut needy::game::Game, scenario: Option<&str>) -> CastExit {
    needy::live::finish_scenario(game, scenario);
    game.windows.close_app("Broadcast");
    match scenario {
        Some("Ending_Sucide_haishin") => finish_cast_dialog(game, "Ending_Sucide"),
        Some("Ending_kyouso_haishin") => return CastExit::Picture(ending_images("Ending_Kyouso")[0]),
        Some("Ending_DarkAngel_haishin") => {
            if !game.achievements.iter().any(|id| id == "Ending_DarkAngel") {
                game.achievements.push("Ending_DarkAngel".into());
            }
        }
        _ => return CastExit::Continue,
    }
    CastExit::Finished
}

#[derive(Default)]
pub(super) struct HappyProbe {
    result: Option<bool>,
    pending: Option<(
        std::sync::mpsc::Receiver<(std::time::Instant, bool)>,
        std::time::Instant,
    )>,
}

impl HappyProbe {
    pub(super) fn online(&mut self, needed: bool) -> Option<bool> {
        self.poll(needed, std::time::Instant::now(), |tx| {
            if std::env::var_os("NEEDY_NO_INTERNET").is_some() {
                return;
            }
            std::thread::spawn(move || {
                let success = needy::boot::internet_ok();
                let _ = tx.send((std::time::Instant::now(), success));
            });
        })
    }

    pub(super) fn poll(
        &mut self,
        needed: bool,
        now: std::time::Instant,
        start: impl FnOnce(std::sync::mpsc::Sender<(std::time::Instant, bool)>),
    ) -> Option<bool> {
        if !needed {
            self.result = None;
            self.pending = None;
            return Some(true);
        }
        if self.result.is_some() {
            return self.result;
        }
        let (rx, deadline) = self.pending.get_or_insert_with(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            start(tx);
            (rx, now + std::time::Duration::from_secs(4))
        });
        self.result = match rx.try_recv() {
            Ok((at, success)) => Some(success && at < *deadline),
            Err(std::sync::mpsc::TryRecvError::Empty) if now < *deadline => None,
            Err(_) => Some(false),
        };
        self.result
    }
}

pub(super) fn finish_uratter(game: &mut needy::game::Game, view: &needy::uraura::View, now: f64) -> bool {
    if !view.osimai_due(now) || game.windows.is_app_open("EndingDialog") || !game.windows.is_app_open("Uratter") {
        return false;
    }
    finish_cast_dialog(game, "Ending_Happy");
    true
}

pub(super) fn finish_cast_dialog(game: &mut needy::game::Game, id: &str) {
    if !game.achievements.iter().any(|a| a == id) {
        game.achievements.push(id.into());
    }
    game.windows.new_window("EndingDialog", true);
    game.windows.uncloseable("EndingDialog");
}

#[cfg(test)]
mod cast_tests {
    use super::*;

    #[test]
    fn sucide_night_shortcut_starts_only_when_visible() {
        let mut roots = scene::main_scene();
        scene::set_alpha(&mut roots, "ShortCutParent", 0.0);
        scene::set_active(&mut roots, "liveend", true);
        let hits = scene::shortcuts_ex(&roots, false);
        let r = hits.iter().find(|h| h.name == "liveend").unwrap().rect;
        let point = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mut runner = needy::runner::Runner::new();
        let mut game = needy::game::Game::new();
        game.flags.now_ending = true;
        game.flags.now_ending_name = Some("Sucide".into());
        assert!(start_sucide_cast(&mut runner, &hits, point));
        assert!(runner.start_ending_bank(&mut game));
        assert!(game.windows.is_app_open("Bank"));
        scene::set_active(&mut roots, "liveend", false);
        assert!(!start_sucide_cast(
            &mut runner,
            &scene::shortcuts_ex(&roots, false),
            point
        ));
    }

    #[test]
    fn kyouso_picture_has_unskippable_intro_and_timeout() {
        let slow = u64::from(needy::live::SLOW);
        assert!(!kyouso_picture_done(slow - 1, true));
        assert!(kyouso_picture_done(slow, true));
        assert!(!kyouso_picture_done(6 * slow - 1, false));
        assert!(kyouso_picture_done(6 * slow, false));
        assert!(scene::picture_list()
            .iter()
            .any(|(_, file)| *file == ending_images("Ending_Kyouso")[0]));
    }
}

pub(super) struct EndingScreenState {
    pub(super) id: String,

    pub(super) jisatu: bool,
    pub(super) t0: f64,
    pub(super) clicked: Option<f64>,
}

impl EndingScreenState {
    pub(super) fn begin_exit(&mut self, now: f64) -> bool {
        if self.clicked.is_some() {
            return false;
        }
        self.clicked = Some(now);
        true
    }

    pub(super) fn exit_to_bios(&self, now: f64, unlocked: &[i32]) -> Option<bool> {
        if self.jisatu || now < self.clicked? + 1.4 {
            return None;
        }
        Some(unlocked.iter().collect::<std::collections::HashSet<_>>().len() == 30)
    }
}

#[test]
fn ending_first_click_starts_one_delay_and_counts_distinct_zips() {
    let mut scr = EndingScreenState {
        id: "Ending_Normal".into(),
        jisatu: false,
        t0: 0.0,
        clicked: None,
    };
    let mut zips: Vec<_> = (1..30).collect();
    zips.push(1);
    assert_eq!(scr.exit_to_bios(0.0, &zips), None);
    assert!(scr.begin_exit(0.1));
    assert!(!scr.begin_exit(0.8));
    assert_eq!(scr.exit_to_bios(1.499, &zips), None);
    assert_eq!(scr.exit_to_bios(1.5, &zips), Some(false));
    zips.push(30);
    assert_eq!(scr.exit_to_bios(1.5, &zips), Some(true));
    scr.jisatu = true;
    assert_eq!(scr.exit_to_bios(3.0, &zips), None);
}

pub(super) fn submit_ending(game: &mut needy::game::Game, settings: &mut needy::settings::Settings) -> Option<String> {
    if !game.windows.is_app_open("EndingDialog") {
        return None;
    }
    let id = ending_full_id(game.flags.now_ending_name.as_deref()?);
    Some(record_ending(game, settings, id))
}

pub(super) fn record_ending(
    game: &mut needy::game::Game,
    settings: &mut needy::settings::Settings,
    id: String,
) -> String {
    game.windows.clean_all();
    settings.add_mita_end(&id);
    id
}

pub(super) fn finish_meta(game: &mut needy::game::Game, scene: &needy::ending_script::MetaScene) -> bool {
    if !scene.finished {
        return false;
    }
    if !game.achievements.iter().any(|a| a == "Ending_Meta") {
        game.achievements.push("Ending_Meta".into());
    }
    true
}

pub(super) fn completed_day_event(
    game: &mut needy::game::Game,
    last_day: i32,
    day: i32,
    resuming: bool,
) -> Option<String> {
    if !game.flags.ending_completed || last_day == day || resuming || !(2..=22).contains(&day) && day != 30 {
        return None;
    }
    match game.day_event() {
        needy::events::DayEvent::Event(id) => Some(id),
        _ => None,
    }
}

pub(super) fn can_start_event(game: &needy::game::Game, playback_active: bool, screen_active: bool) -> bool {
    !playback_active && !screen_active && !game.windows.is_app_open("EndingDialog")
}

pub(super) fn ending_is_direct(name: &str) -> bool {
    matches!(name, "Meta" | "Needy" | "DarkAngel" | "Jisatu")
}

pub(super) fn needs_fallback_dialog(name: &str) -> bool {
    !matches!(
        name,
        "Lust" | "Jine" | "Ideon" | "KowaiInternet" | "Grand" | "Sucide" | "Kyouso"
    )
}

pub(super) fn ending_full_id(name: &str) -> String {
    if name.starts_with("Ending_") {
        name.to_string()
    } else {
        format!("Ending_{name}")
    }
}

pub(super) fn set_text_at_path(nodes: &mut [scene::Node], target: &str, text: &str) -> bool {
    fn walk(nodes: &mut [scene::Node], path: &str, target: &str, text: &str) -> bool {
        for n in nodes {
            let p = if path.is_empty() {
                n.name.clone()
            } else {
                format!("{path}/{}", n.name)
            };
            let mut hit = false;
            if p == target {
                if let Some(t) = n.tmp.as_mut() {
                    t.text = text.to_string();
                    hit = true;
                } else if let Some(t) = n.text.as_mut() {
                    t.text = text.to_string();
                    hit = true;
                }
            }
            if walk(&mut n.children, &p, target, text) {
                hit = true;
            }
            if hit {
                return true;
            }
        }
        false
    }
    walk(nodes, "", target, text)
}

pub(super) fn set_rect_at_path(nodes: &mut [scene::Node], target: &str, pos: [f32; 2], size: [f32; 2]) -> bool {
    fn walk(nodes: &mut [scene::Node], path: &str, target: &str, pos: [f32; 2], size: [f32; 2]) -> bool {
        for n in nodes {
            let p = if path.is_empty() {
                n.name.clone()
            } else {
                format!("{path}/{}", n.name)
            };
            if p == target {
                n.xf.pos = Some(pos);
                n.xf.size = Some(size);
                n.xf.amin = Some([0.5, 0.5]);
                n.xf.amax = Some([0.5, 0.5]);
                n.xf.pivot = Some([0.5, 0.5]);
                return true;
            }
            if walk(&mut n.children, &p, target, pos, size) {
                return true;
            }
        }
        false
    }
    walk(nodes, "", target, pos, size)
}

pub(super) fn meta_prepare_scene(roots: &mut [scene::Node]) {
    fn paint(nodes: &mut [scene::Node], name: &str) {
        for n in nodes {
            if n.name == name {
                if let Some(img) = n.image.as_mut() {
                    img.color = [0.0, 0.0, 0.0, 1.0];
                }
            }
            paint(&mut n.children, name);
        }
    }
    paint(roots, "MainPanel");
    for name in [
        "Taskbar",
        "ShortCutParent",
        "HakkyoShortCutParent",
        "LoginShortCut",
        "Obi",
    ] {
        scene::set_active(roots, name, false);
    }
}

pub(super) fn meta_sync_scene(roots: &mut [scene::Node], m: &needy::ending_script::MetaScene, scale: f32) {
    scene::set_active(roots, "jimaku", true);
    scene::set_active(roots, "chotenchanbody", m.body);
    scene::set_active(roots, "meta", m.hand);
    scene::set_scale(roots, "chotenchanbody", scale, scale);
    set_rect_at_path(
        roots,
        "Main Camera/MainCanvas/MainPanel/EndingCover/jimaku/jimakuText",
        [0.0, -40.0],
        [900.0, 120.0],
    );
    set_text_at_path(
        roots,
        "Main Camera/MainCanvas/MainPanel/EndingCover/jimaku/jimakuText",
        &m.visible_text(),
    );
    let (b1, b2) = m.buttons();
    scene::set_active(roots, "Button1", b1.is_some());
    scene::set_active(roots, "Button2", b2.is_some());
    if let Some(l) = b1 {
        set_text_at_path(roots, "stack/MetaCanvas/Meta/Metacover/Button1/ButtonText", l);
    }
    if let Some(l) = b2 {
        set_text_at_path(roots, "stack/MetaCanvas/Meta/Metacover/Button2/ButtonText", l);
    }
}

pub(super) fn meta_button_rects(roots: &[scene::Node]) -> (Option<SRect>, Option<SRect>) {
    let mc = scene::draw_list(roots, Some("MetaCanvas"));
    let find = |name: &str| {
        mc.iter()
            .find(|i| i.path.ends_with(&format!("/{name}")))
            .map(|i| i.rect)
    };
    (find("Button1"), find("Button2"))
}
