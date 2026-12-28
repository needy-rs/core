use crate::game::Game;
use crate::master::Table;
use crate::save;
use crate::settings::Settings;
use crate::stream::{body_with, Lang};
use std::path::{Path, PathBuf};

pub fn internet_ok() -> bool {
    probe_url("https://weibo.com/", std::time::Duration::from_secs(4))
}

fn probe_url(url: &str, timeout: std::time::Duration) -> bool {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .proxy(None)
        .build()
        .into();
    let Ok(mut response) = agent.get(url).call() else {
        return false;
    };
    response.status().is_success() && std::io::copy(&mut response.body_mut().as_reader(), &mut std::io::sink()).is_ok()
}

pub const ENDING_TYPES: [&str; 26] = [
    "Ending_Completed",
    "Ending_Grand",
    "Ending_Happy",
    "Ending_Meta",
    "Ending_Normal",
    "Ending_Bad",
    "Ending_Work",
    "Ending_Needy",
    "Ending_Yami",
    "Ending_Av",
    "Ending_Healthy",
    "Ending_Lust",
    "Ending_Ntr",
    "Ending_Sukisuki",
    "Ending_Stressful",
    "Ending_Sucide",
    "Ending_Jine",
    "Ending_KowaiInternet",
    "Ending_Yarisute",
    "Ending_Kyouso",
    "Ending_NetShut",
    "Ending_Jisatu",
    "Ending_Jikka",
    "Ending_Ginga",
    "Ending_DarkAngel",
    "Ending_Ideon",
];

pub struct Slots {
    dir: PathBuf,
}

impl Slots {
    pub fn new(dir: &Path) -> Self {
        Self { dir: dir.to_path_buf() }
    }

    pub fn file_name(slot: u32, day: u32) -> String {
        format!("Data{slot}_Day{day}.json")
    }

    pub fn path(&self, slot: u32, day: u32) -> PathBuf {
        self.dir.join(Self::file_name(slot, day))
    }

    pub fn exists(&self, slot: u32, day: u32) -> bool {
        self.path(slot, day).exists()
    }

    pub fn save_day(&self, g: &Game, slot: u32, day: u32) -> std::io::Result<()> {
        save::save_to(g, &self.path(slot, day))?;
        let mut future = Vec::new();
        for later in day.saturating_add(1)..=30 {
            let path = self.path(slot, later);
            if !path.try_exists()? {
                break;
            }
            future.push(path);
        }
        for path in future.into_iter().rev() {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn load_file(&self, name: &str) -> Result<Game, String> {
        let mut game = save::load_from(&self.dir.join(name))?;
        repair_intro_snapshot(&mut game);
        Ok(game)
    }

    pub fn days(&self, slot: u32) -> Vec<u32> {
        let mut v: Vec<u32> = (2..=30).rev().filter(|d| self.exists(slot, *d)).collect();
        v.push(1);
        v
    }
}

fn repair_intro_snapshot(game: &mut Game) {
    use crate::status::StatusType::{DayIndex, DayPart};
    if game.status.get(DayIndex) != 1
        || game.status.get(DayPart) != 2
        || game.flags.now_ending
        || game.flags.is_horror
        || !game.day_action_history.is_empty()
        || game.events_history != ["Scenario_loop1_day0_night"]
        || !game.notifications.list().iter().all(|n| n.app == "Jine")
    {
        return;
    }
    let intro = [
        "\u{1}day:1",
        "\u{1}part:2",
        "\u{1}line:Day0_JINE001",
        "\u{1}line:Event_Password_JINE001",
    ];
    let rows = &game.desktop_history.jine;
    if rows.len() <= intro.len() && rows.iter().zip(intro).all(|((ame, text), token)| *ame && text == token) {
        game.desktop_history.jine.clear();
        game.events_history.clear();
        game.notifications.clean();
    }
}

#[test]
fn first_night_slot_replays_intro_once_without_erasing_later_history() {
    use crate::status::StatusType::{DayIndex, DayPart};
    let mut game = Game::new();
    assert_eq!((game.status.get(DayIndex), game.status.get(DayPart)), (1, 2));
    game.events_history.push("Scenario_loop1_day0_night".into());
    game.desktop_history.jine = ["\u{1}day:1", "\u{1}part:2", "\u{1}line:Day0_JINE001"]
        .map(|s| (true, s.into()))
        .to_vec();
    let mut notes = std::mem::take(&mut game.notifications);
    notes.on_jine_message(&mut game, false, "intro");
    game.notifications = notes;
    let mut loaded = save::SaveData::capture(&game).restore().unwrap();
    repair_intro_snapshot(&mut loaded);
    assert!(loaded.desktop_history.jine.is_empty() && loaded.notifications.is_empty());
    assert!(loaded.events_history.is_empty());
    assert_eq!(
        loaded.enter_night_with_history(0, &mut |_| 0),
        ["Scenario_loop1_day0_night"]
    );
    game.desktop_history.jine.push((false, "reply".into()));
    repair_intro_snapshot(&mut game);
    assert_eq!(game.desktop_history.jine.len(), 4);
    assert_eq!(game.notifications.len(), 1);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Ame,

    Ten,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Caution,
    ChooseUser,
    ChooseDay { slot: u32 },
    Welcome,
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    NewGame { slot: u32 },

    Resume { slot: u32, file: String },
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayMenu {
    pub days: Vec<u32>,
    pub chosen: u32,
    pub icon: Icon,

    pub new_account_button: bool,

    pub start_label: &'static str,
}

pub struct Boot {
    pub screen: Screen,
    slots: Slots,
    chosen_day: u32,
    day_index: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct StartInfo {
    pub hint: bool,
    pub data0_visible: bool,
    pub auto_resume: Option<Action>,
}

const BIOS_HDD_MS: u32 = 1400;
const BIOS_TEXT_MS: u32 = 8000;

pub fn bios_text(elapsed_ms: u32) -> &'static str {
    const INITIAL: &str = "Booting Windose20";
    const TARGET: &str = "Booting Windose20.............................";
    let elapsed = elapsed_ms.saturating_sub(BIOS_HDD_MS).min(BIOS_TEXT_MS);
    let t = elapsed as f32 / BIOS_TEXT_MS as f32;
    let revealed = (TARGET.len() as f32 * t * (2.0 - t)).round_ties_even() as usize;
    &TARGET[..revealed.max(INITIAL.len())]
}

pub const SPLASH_MS: u32 = 2200 + 7000 + 200;

pub fn splash_alpha(elapsed_ms: u32) -> f32 {
    let ease = crate::postfx::Ease::OutQuad;
    match elapsed_ms {
        0..2200 => ease.eval(elapsed_ms as f32 / 2200.0),
        2200..9200 => 1.0,
        9200..SPLASH_MS => 1.0 - ease.eval((elapsed_ms - 9200) as f32 / 200.0),
        _ => 0.0,
    }
}

pub const COLD_BOOT_MS: u32 = 3000;

pub fn boot_sequence_done(stage: u8, elapsed: u32, clicked: bool, loaded: bool) -> bool {
    match stage {
        0 => elapsed >= BIOS_HDD_MS + BIOS_TEXT_MS || (clicked && loaded),
        1 => loaded && (elapsed >= SPLASH_MS || clicked),
        _ => false,
    }
}

#[test]
fn boot_click_requires_loaded_assets_and_splash_waits_for_completion() {
    for stage in [0, 1] {
        assert!(!boot_sequence_done(stage, 9399, true, false));
        assert!(!boot_sequence_done(stage, 9399, false, true));
        assert!(boot_sequence_done(stage, 0, true, true));
        assert!(boot_sequence_done(stage, 9400, false, true));
    }
    assert!(boot_sequence_done(0, 9400, false, false));
    assert!(!boot_sequence_done(1, 9400, false, false));
    assert!(!boot_sequence_done(2, 10000, true, true));
}

pub fn boot_timeline(app_data_cached: bool) -> Vec<(u32, &'static str)> {
    let mut t = vec![];
    let mut at = 0u32;
    if !app_data_cached {
        at += COLD_BOOT_MS;
    }
    t.push((at, "SE_BIOS_piko"));
    at += BIOS_HDD_MS;
    t.push((at, "SE_BIOS_HDD"));
    at += BIOS_TEXT_MS;
    t.push((at, "splash"));
    t.push((at, "SE_Boot"));
    at += SPLASH_MS;
    t.push((at, "login"));
    t
}

pub fn start(settings: &Settings, slots_dir: &Path) -> (Boot, StartInfo) {
    let mut info = StartInfo {
        hint: false,
        data0_visible: false,
        auto_resume: None,
    };
    if settings.adieu {
        info.auto_resume = Some(Action::Resume {
            slot: 0,
            file: Slots::file_name(0, 30),
        });
    }
    info.hint = settings.has_seen("Ending_Grand") && settings.has_seen("Ending_Happy");
    info.data0_visible = settings.all_endings_seen();
    (
        Boot {
            screen: Screen::Caution,
            slots: Slots::new(slots_dir),
            chosen_day: 1,
            day_index: 0,
        },
        info,
    )
}

impl Boot {
    pub fn accept(&mut self) -> bool {
        if self.screen == Screen::Caution {
            self.screen = Screen::ChooseUser;
            return true;
        }
        false
    }

    pub fn cancel(&mut self) -> Option<Action> {
        (self.screen == Screen::Caution).then_some(Action::Quit)
    }

    pub fn slot_icons(&self) -> [Icon; 3] {
        [1, 2, 3].map(|s| if self.slots.exists(s, 1) { Icon::Ten } else { Icon::Ame })
    }

    pub fn choose_slot(&mut self, slot: u32) -> Option<DayMenu> {
        if self.screen != Screen::ChooseUser || !(1..=3).contains(&slot) {
            return None;
        }
        self.screen = Screen::ChooseDay { slot };
        let days = self.slots.days(slot);
        if self.day_index >= days.len() {
            self.day_index = 0;
        }
        Some(self.menu(slot, days))
    }

    fn menu(&mut self, slot: u32, days: Vec<u32>) -> DayMenu {
        self.chosen_day = days[self.day_index];
        let has_game = self.slots.exists(slot, 1);
        DayMenu {
            days,
            chosen: self.chosen_day,
            icon: if has_game { Icon::Ten } else { Icon::Ame },
            new_account_button: has_game,
            start_label: if has_game {
                "Start_Menu_Continue"
            } else {
                "Start_Menu_Newgame00"
            },
        }
    }

    pub fn choose_day(&mut self, day: u32) -> Option<DayMenu> {
        let Screen::ChooseDay { slot } = self.screen else {
            return None;
        };
        let days = self.slots.days(slot);
        self.day_index = days.iter().position(|&d| d == day)?;
        Some(self.menu(slot, days))
    }

    pub fn back(&mut self) -> bool {
        if matches!(self.screen, Screen::ChooseDay { .. }) {
            self.screen = Screen::ChooseUser;
            return true;
        }
        false
    }

    pub fn press_start(&mut self) -> Option<Action> {
        let Screen::ChooseDay { slot } = self.screen else {
            return None;
        };
        self.screen = Screen::Welcome;
        Some(if self.chosen_day == 1 {
            Action::NewGame { slot }
        } else {
            Action::Resume {
                slot,
                file: Slots::file_name(slot, self.chosen_day),
            }
        })
    }

    pub fn press_new_account(&mut self) -> Option<Action> {
        let Screen::ChooseDay { slot } = self.screen else {
            return None;
        };
        if !self.slots.exists(slot, 1) {
            return None;
        }
        self.screen = Screen::Welcome;
        Some(Action::NewGame { slot })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryEntry {
    pub id: String,
    pub name: String,
    pub jisseki: String,
    pub achieved: bool,
}

pub fn ending_gallery(settings: &Settings, endings: &Table, lang: Lang) -> Vec<GalleryEntry> {
    ENDING_TYPES
        .iter()
        .filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut")
        .filter_map(|id| {
            let r = endings.find(id)?;
            Some(GalleryEntry {
                id: id.to_string(),
                name: body_with(r, "EndingName", lang).to_string(),
                jisseki: body_with(r, "Jisseki", lang).to_string(),
                achieved: settings.has_seen(id),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_requires_complete_success_before_deadline() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;
        use std::time::Duration;
        for (status, body, stall, expected) in [
            (200, "ok", false, true),
            (503, "ok", false, false),
            (200, "o", false, false),
            (200, "o", true, false),
        ] {
            let server = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/", server.local_addr().unwrap());
            let worker = std::thread::spawn(move || {
                let (mut stream, _) = server.accept().unwrap();
                let mut lines = BufReader::new(&stream).lines();
                assert_eq!(lines.next().unwrap().unwrap(), "GET / HTTP/1.1");
                for line in lines {
                    if line.unwrap().is_empty() {
                        break;
                    }
                }
                write!(stream, "HTTP/1.1 {status} Test\r\nContent-Length: 2\r\n\r\n{body}").unwrap();
                if stall {
                    std::thread::sleep(Duration::from_millis(350));
                    let _ = stream.write_all(b"k");
                }
            });
            let result = probe_url(&url, Duration::from_millis(if stall { 150 } else { 2000 }));
            worker.join().unwrap();
            assert_eq!(result, expected, "{status} {body} stall={stall}");
        }
    }

    #[test]
    fn saving_an_older_day_prunes_only_consecutive_days_in_that_slot() {
        let dir = std::env::temp_dir().join(format!("needy-prune-{}", std::process::id()));
        let slots = Slots::new(&dir);
        let game = Game::new();
        for (slot, day) in [(1, 2), (1, 3), (1, 5), (2, 2)] {
            save::save_to(&game, &slots.path(slot, day)).unwrap();
        }
        slots.save_day(&game, 1, 1).unwrap();
        assert!(slots.exists(1, 1));
        assert!(!slots.exists(1, 2));
        assert!(!slots.exists(1, 3));
        assert!(slots.exists(1, 5));
        assert!(slots.exists(2, 2));
        for (slot, day) in [(1, 1), (1, 5), (2, 2)] {
            std::fs::remove_file(slots.path(slot, day)).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
    use crate::master;

    #[test]
    fn ordinary_stream_route_matches_after_switching_slots_and_resuming() {
        use crate::status::StatusType::*;

        let dir = tmp("stream_route");
        let slots = Slots::new(&dir);
        let tweets = master::tweet();
        let mut game = Game::new();
        slots.save_day(&game, 1, 1).unwrap();
        game.after_tutorial_stream(&tweets);
        let mut timeline = crate::poketter::Timeline::default();
        for (id, public, day) in game.shoot_all_tweets() {
            assert!(timeline.post_on(
                day,
                &tweets,
                &master::krep(),
                &id,
                &[],
                public,
                Lang::En,
                game.status.get(Follower),
                &mut |_| 0
            ));
        }
        assert!(!timeline.tweets.is_empty());
        game.desktop_history.tweets = timeline.tweets;
        game.desktop_history.jine = vec![(true, "hello".into()), (false, "ok".into())];
        game.events_history.push("Scenario_loop1_day1_day".into());
        game.status.set(DayPart, 2);
        game.start_haishin("Zatudan", 1).unwrap();
        game.stream_started();
        game.end_haishin(&tweets, &mut |_| 0).unwrap();
        assert!(!game.tweet_queue.is_empty());
        game.run_time_passing_event(1);
        game.day_passing();
        assert!(!game.get_hinted_chip("Internet2ch").is_empty());
        game.flags.wishlist = 2;
        game.flags.psyche_count = 1;
        game.flags.kyuusi_count = 1;
        game.midokumushi = 2;
        slots.save_day(&game, 1, 2).unwrap();

        let mut other = Game::new();
        other.day_passing();
        slots.save_day(&other, 2, 2).unwrap();
        let snapshot = |g: &Game| serde_json::to_value(save::SaveData::capture(g)).unwrap();
        let load = |slot| slots.load_file(&Slots::file_name(slot, 2)).unwrap();
        assert_eq!(snapshot(&load(2)), snapshot(&other));
        let mut resumed = load(1);
        assert_eq!(snapshot(&resumed), snapshot(&game));
        assert!(resumed.neta.used_alpha.contains(&("Zatudan", 1)));
        assert!(resumed.neta.got_alpha.contains(&("Zatudan", 2)));
        assert_eq!(resumed.shoot_all_tweets(), game.shoot_all_tweets());
        assert_eq!(resumed.day_event(), game.day_event());
        for g in [&mut game, &mut resumed] {
            assert_eq!(g.status.get(DayIndex), 2);
            assert_eq!(g.status.get(RenzokuHaishinCount), 1);
            assert!(g.run_time_passing_event(3).iter().any(|e| e == "Event_hukkatu"));
            g.day_notifier_tick(true, true);
            g.day_passing();
            assert_eq!(g.day_event(), crate::events::DayEvent::Event("Scenario_Yachin".into()));
            assert_eq!(g.status.get(RenzokuHaishinCount), 0);
        }
        assert_eq!(snapshot(&resumed), snapshot(&game));
        assert_eq!(snapshot(&load(2)), snapshot(&other));
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("needy_boot_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn fresh_install_flow_to_new_game() {
        let d = tmp("fresh");
        let (mut b, info) = start(&Settings::default(), &d);
        assert_eq!(
            info,
            StartInfo {
                hint: false,
                data0_visible: false,
                auto_resume: None
            }
        );
        assert_eq!(b.screen, Screen::Caution);
        assert!(b.choose_slot(1).is_none(), "нельзя пропустить предупреждение");
        assert!(b.accept());
        assert_eq!(b.slot_icons(), [Icon::Ame; 3]);
        let m = b.choose_slot(2).unwrap();
        assert_eq!(m.days, vec![1]);
        assert_eq!((m.new_account_button, m.start_label), (false, "Start_Menu_Newgame00"));
        assert!(b.press_new_account().is_none());
        assert_eq!(b.press_start(), Some(Action::NewGame { slot: 2 }));
        assert_eq!(b.screen, Screen::Welcome);
        assert!(b.choose_slot(9).is_none());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn existing_saves_continue_and_new_account() {
        let d = tmp("saves");
        let slots = Slots::new(&d);
        let g = Game::new();
        for day in [1, 3, 5] {
            slots.save_day(&g, 1, day).unwrap();
        }
        slots.save_day(&g, 3, 1).unwrap();
        let (mut b, _) = start(&Settings::default(), &d);
        b.accept();
        assert_eq!(b.slot_icons(), [Icon::Ten, Icon::Ame, Icon::Ten]);
        let m = b.choose_slot(1).unwrap();
        assert_eq!(m.days, vec![5, 3, 1]);
        assert_eq!(m.chosen, 5, "по умолчанию — самый поздний день");
        assert_eq!(
            (m.icon, m.new_account_button, m.start_label),
            (Icon::Ten, true, "Start_Menu_Continue")
        );
        assert!(b.choose_day(4).is_none());
        let m = b.choose_day(3).unwrap();
        assert_eq!(m.chosen, 3);
        assert_eq!(
            b.press_start(),
            Some(Action::Resume {
                slot: 1,
                file: "Data1_Day3.json".into()
            })
        );

        assert!(slots.load_file("Data1_Day3.json").is_ok());

        let mut b2 = start(&Settings::default(), &d).0;
        b2.accept();
        b2.choose_slot(1);
        assert!(b2.back() && b2.screen == Screen::ChooseUser);
        b2.choose_slot(1);
        b2.choose_day(1);
        assert_eq!(b2.press_start(), Some(Action::NewGame { slot: 1 }));
        let mut b3 = start(&Settings::default(), &d).0;
        b3.accept();
        b3.choose_slot(3);
        assert_eq!(b3.press_new_account(), Some(Action::NewGame { slot: 3 }));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn back_preserves_dropdown_row_across_slots_when_available() {
        let dir = tmp("dropdown_row");
        for (slot, day) in [(1, 30), (1, 7), (2, 12), (2, 4)] {
            std::fs::write(dir.join(Slots::file_name(slot, day)), []).unwrap();
        }
        let (mut boot, _) = start(&Settings::default(), &dir);
        assert!(boot.accept());
        assert_eq!(boot.choose_slot(1).unwrap().chosen, 30);
        assert_eq!(boot.choose_day(7).unwrap().chosen, 7);
        assert!(boot.choose_day(8).is_none());
        for (slot, expected) in [(1, 7), (2, 4), (3, 1), (2, 12)] {
            assert!(boot.back());
            assert_eq!(boot.choose_slot(slot).unwrap().chosen, expected);
        }
        assert_eq!(
            boot.press_start(),
            Some(Action::Resume {
                slot: 2,
                file: Slots::file_name(2, 12)
            })
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn start_info_from_settings_and_cancel() {
        let d = tmp("info");
        let mut s = Settings::default();
        s.add_mita_end("Ending_Grand");
        s.add_mita_end("Ending_Happy");
        let (mut b, info) = start(&s, &d);
        assert!(info.hint && !info.data0_visible);
        assert_eq!(b.cancel(), Some(Action::Quit));
        for e in ENDING_TYPES
            .iter()
            .filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut")
        {
            s.add_mita_end(e);
        }
        s.add_mita_end("Ending_NetShut");
        assert!(start(&s, &d).1.data0_visible, "все 24 концовки открывают Data0");
        s.adieu = true;
        assert_eq!(
            start(&s, &d).1.auto_resume,
            Some(Action::Resume {
                slot: 0,
                file: "Data0_Day30.json".into()
            })
        );
        b.accept();
        assert!(b.cancel().is_none());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn bios_text_reveals_the_target_over_the_existing_label() {
        let initial = "Booting Windose20";
        assert_eq!(bios_text(0), initial);
        assert_eq!(bios_text(1400), initial);
        assert_eq!(bios_text(2400), initial);
        assert_eq!(bios_text(5400), format!("{initial}{}", ".".repeat(17)));
        assert_eq!(bios_text(9400), format!("{initial}{}", ".".repeat(29)));
        assert_eq!(bios_text(u32::MAX), bios_text(9400));
    }

    #[test]
    fn splash_fades_follow_exported_easing_and_hold() {
        let settings =
            std::fs::read_to_string("assets_export/ExportedProject/Assets/Resources/DOTweenSettings.asset").unwrap();
        assert!(settings.lines().any(|line| line.trim() == "defaultEaseType: 6"));
        assert_eq!(splash_alpha(0), 0.0);
        assert_eq!(splash_alpha(1100), 0.75);
        assert_eq!(splash_alpha(2200), 1.0);
        assert_eq!(splash_alpha(9200), 1.0);
        assert_eq!(splash_alpha(9300), 0.25);
        assert_eq!(splash_alpha(9400), 0.0);
        assert_eq!(splash_alpha(u32::MAX), 0.0);
    }

    #[test]
    fn boot_timeline_durations() {
        let t = boot_timeline(true);
        assert_eq!(t.first(), Some(&(0, "SE_BIOS_piko")));
        assert_eq!(t.last(), Some(&(1400 + 8000 + 2200 + 7000 + 200, "login")));
        assert_eq!(boot_timeline(false)[0].0, 3000);
    }

    #[test]
    fn gallery_has_24_entries_with_achievement_flags() {
        let mut s = Settings::default();
        s.add_mita_end("Ending_Needy");
        let g = ending_gallery(&s, &master::ending(), Lang::En);
        assert_eq!(g.len(), 24);
        assert!(g.iter().all(|e| !e.name.is_empty() && !e.jisseki.is_empty()));
        let needy = g.iter().find(|e| e.id == "Ending_Needy").unwrap();
        assert!(needy.achieved && needy.name == "Needy Girl Overdose");
        assert_eq!(g.iter().filter(|e| e.achieved).count(), 1);
        assert!(!g.iter().any(|e| e.id == "Ending_Completed" || e.id == "Ending_NetShut"));
        assert_eq!(ENDING_TYPES.len(), 26);
    }
}
