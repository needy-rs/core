use crate::game::Game;
use crate::master::Table;
use crate::save;
use crate::settings::Settings;
use crate::stream::{body_with, Lang};
use std::path::{Path, PathBuf};

/// Аналог `GetRequestAsync` в `Ending_Happy`: доступен ли weibo.com (TCP на 443, таймаут 4 с).
pub fn internet_ok() -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;
    "weibo.com:443"
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .is_some_and(|addr| TcpStream::connect_timeout(&addr, Duration::from_secs(4)).is_ok())
}

/// Все `EndingType` оригинала в порядке enum (без `Ending_None`).
pub const ENDING_TYPES: [&str; 26] = [
    "Ending_Completed", "Ending_Grand", "Ending_Happy", "Ending_Meta", "Ending_Normal", "Ending_Bad", "Ending_Work",
    "Ending_Needy", "Ending_Yami", "Ending_Av", "Ending_Healthy", "Ending_Lust", "Ending_Ntr", "Ending_Sukisuki",
    "Ending_Stressful", "Ending_Sucide", "Ending_Jine", "Ending_KowaiInternet", "Ending_Yarisute", "Ending_Kyouso",
    "Ending_NetShut", "Ending_Jisatu", "Ending_Jikka", "Ending_Ginga", "Ending_DarkAngel", "Ending_Ideon",
];

/// Слоты автосохранений: `Data{slot}_Day{day}.json` — по одному файлу на каждый день (`EventManager.Save(day)`).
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

    /// `SaveRelayer.IsSlotDataExists`.
    pub fn exists(&self, slot: u32, day: u32) -> bool {
        self.path(slot, day).exists()
    }

    pub fn save_day(&self, g: &Game, slot: u32, day: u32) -> std::io::Result<()> {
        save::save_to(g, &self.path(slot, day))
    }

    pub fn load_file(&self, name: &str) -> Result<Game, String> {
        save::load_from(&self.dir.join(name))
    }

    /// Дни из выпадающего списка: найденные 30..=2 по убыванию, затем всегда `Day1` (`SetChosenDayText`).
    pub fn days(&self, slot: u32) -> Vec<u32> {
        let mut v: Vec<u32> = (2..=30).rev().filter(|d| self.exists(slot, *d)).collect();
        v.push(1);
        v
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// Слот пуст (`ame`).
    Ame,
    /// В слоте есть игра (`ten`).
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
    /// «Начать новую игру» в слоте (`StartGame`, `isBackToLoad = false`).
    NewGame { slot: u32 },
    /// «Продолжить» с сохранения (`Resume`, `isBackToLoad = true`).
    Resume { slot: u32, file: String },
    Quit,
}

/// Подписи кнопок выбора дня (`SetChosenDayText`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayMenu {
    pub days: Vec<u32>,
    pub chosen: u32,
    pub icon: Icon,
    /// Кнопка «Новая игра» поверх уже существующего сохранения (`Start_Menu_Newgame01`).
    pub new_account_button: bool,
    /// Подпись основной кнопки: `Start_Menu_Newgame00` или `Start_Menu_Continue`.
    pub start_label: &'static str,
}

pub struct Boot {
    pub screen: Screen,
    slots: Slots,
    chosen_day: u32,
}

/// Результат старта (`Boot.Start`): подсказка, видимость `Data0`, автозагрузка по `adieu`.
#[derive(Debug, PartialEq, Eq)]
pub struct StartInfo {
    pub hint: bool,
    pub data0_visible: bool,
    pub auto_resume: Option<Action>,
}

/// Таймлайн загрузки: (мс от начала, событие). BIOS ~9.4 с, затем заставка.
pub fn boot_timeline(app_data_cached: bool) -> Vec<(u32, &'static str)> {
    let mut t = vec![];
    let mut at = 0u32;
    if !app_data_cached {
        at += 3000; // `Bios.alpha = 0` на 3 с, пока грузятся ассеты
    }
    t.push((at, "SE_BIOS_piko"));
    at += 1400;
    t.push((at, "SE_BIOS_HDD"));
    at += 8000; // набор «Booting Windose20....» 8 с
    t.push((at, "splash"));
    t.push((at, "SE_Boot"));
    at += 2200 + 7000 + 200; // fade-in, пауза, fade-out
    t.push((at, "login"));
    t
}

pub fn start(settings: &Settings, slots_dir: &Path) -> (Boot, StartInfo) {
    let mut info = StartInfo { hint: false, data0_visible: false, auto_resume: None };
    if settings.adieu {
        info.auto_resume = Some(Action::Resume { slot: 0, file: Slots::file_name(0, 30) });
    }
    info.hint = settings.has_seen("Ending_Grand") && settings.has_seen("Ending_Happy");
    info.data0_visible = settings.all_endings_seen();
    (Boot { screen: Screen::Caution, slots: Slots::new(slots_dir), chosen_day: 1 }, info)
}

impl Boot {
    /// Кнопка «OK» на предупреждении → выбор слота.
    pub fn accept(&mut self) -> bool {
        if self.screen == Screen::Caution {
            self.screen = Screen::ChooseUser;
            return true;
        }
        false
    }

    /// «Cancel» на предупреждении закрывает игру.
    pub fn cancel(&mut self) -> Option<Action> {
        (self.screen == Screen::Caution).then_some(Action::Quit)
    }

    /// Иконки слотов 1..=3 (`WaitChooseUser`).
    pub fn slot_icons(&self) -> [Icon; 3] {
        [1, 2, 3].map(|s| if self.slots.exists(s, 1) { Icon::Ten } else { Icon::Ame })
    }

    /// Выбор слота → экран выбора дня.
    pub fn choose_slot(&mut self, slot: u32) -> Option<DayMenu> {
        if self.screen != Screen::ChooseUser || !(1..=3).contains(&slot) {
            return None;
        }
        self.screen = Screen::ChooseDay { slot };
        let days = self.slots.days(slot);
        self.chosen_day = days[0]; // `days.value == 0` — самый поздний день
        Some(self.menu(slot))
    }

    fn menu(&self, slot: u32) -> DayMenu {
        let has_game = self.slots.exists(slot, 1);
        DayMenu {
            days: self.slots.days(slot),
            chosen: self.chosen_day,
            icon: if has_game { Icon::Ten } else { Icon::Ame },
            new_account_button: has_game,
            start_label: if has_game { "Start_Menu_Continue" } else { "Start_Menu_Newgame00" },
        }
    }

    pub fn choose_day(&mut self, day: u32) -> Option<DayMenu> {
        let Screen::ChooseDay { slot } = self.screen else { return None };
        if !self.slots.days(slot).contains(&day) {
            return None;
        }
        self.chosen_day = day;
        Some(self.menu(slot))
    }

    pub fn back(&mut self) -> bool {
        if matches!(self.screen, Screen::ChooseDay { .. }) {
            self.screen = Screen::ChooseUser;
            return true;
        }
        false
    }

    /// Основная кнопка: `Day1` — новая игра, иначе продолжить с выбранного дня.
    pub fn press_start(&mut self) -> Option<Action> {
        let Screen::ChooseDay { slot } = self.screen else { return None };
        self.screen = Screen::Welcome;
        Some(if self.chosen_day == 1 {
            Action::NewGame { slot }
        } else {
            Action::Resume { slot, file: Slots::file_name(slot, self.chosen_day) }
        })
    }

    /// «Новая игра» поверх существующего сохранения.
    pub fn press_new_account(&mut self) -> Option<Action> {
        let Screen::ChooseDay { slot } = self.screen else { return None };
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

/// Галерея концовок (`ShowEnds`): все, кроме `None`, `Completed` и `NetShut`.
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
    use crate::master;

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
        assert_eq!(info, StartInfo { hint: false, data0_visible: false, auto_resume: None });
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
        assert_eq!((m.icon, m.new_account_button, m.start_label), (Icon::Ten, true, "Start_Menu_Continue"));
        assert!(b.choose_day(4).is_none());
        let m = b.choose_day(3).unwrap();
        assert_eq!(m.chosen, 3);
        assert_eq!(b.press_start(), Some(Action::Resume { slot: 1, file: "Data1_Day3.json".into() }));
        // загрузка файла работает
        assert!(slots.load_file("Data1_Day3.json").is_ok());
        // назад → выбор слота; Day1 → новая игра; кнопка «новая игра»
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
    fn start_info_from_settings_and_cancel() {
        let d = tmp("info");
        let mut s = Settings::default();
        s.add_mita_end("Ending_Grand");
        s.add_mita_end("Ending_Happy");
        let (mut b, info) = start(&s, &d);
        assert!(info.hint && !info.data0_visible);
        assert_eq!(b.cancel(), Some(Action::Quit));
        for e in ENDING_TYPES.iter().filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut") {
            s.add_mita_end(e);
        }
        s.add_mita_end("Ending_NetShut");
        assert!(start(&s, &d).1.data0_visible, "все 24 концовки открывают Data0");
        s.adieu = true;
        assert_eq!(start(&s, &d).1.auto_resume, Some(Action::Resume { slot: 0, file: "Data0_Day30.json".into() }));
        b.accept();
        assert!(b.cancel().is_none());
        std::fs::remove_dir_all(&d).ok();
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
