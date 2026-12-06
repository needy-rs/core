use crate::cmd::{self, Cmd};
use crate::events::{self, DayEvent, EventFlags, Neta};
use crate::status::{StatusManager, StatusType};

/// Порт ветвлений `EventManager.chooseMaturo` (финальная концовка по статам).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Kyouso,
    Grand,
    Happy,
    Normal,
    Yarisute,
    Needy,
    Sucide,
    Work,
    Bad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionResult {
    /// Действие выполнено сразу.
    Done,
    /// Не хватает времени суток — оригинал открывает `TimePassDialog`.
    NeedsTimePassConfirm,
}

/// Порт `ActionStatus` (`ActionButton.SetStatus`): видимость и доступность кнопки действия.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionStatus {
    /// `ActionStatus.Invisible`: кнопка не ловит клик (`blocksRaycasts = false`).
    Invisible,
    /// `ActionStatus.Yada`: кнопка видна, но `_button.interactable = false`.
    Yada,
    /// `ActionStatus.Executable`.
    Executable,
}

/// Почему клик по действию сейчас не выполняется (`EventManager.ExecuteAction` молчит).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionBlock {
    /// `SetStatus` скрыл кнопку: `SleepToTwilight` после дня, `SleepToNight` после вечера.
    Invisible,
    /// Идёт концовка: `CommandManager.disableAllCommands()`.
    Ending,
    /// Клик по действию, пока висит уведомление «идти дальше» (`addTimePassingNotifier`).
    AwaitingTimePass,
    /// Уже ходили: `StatusManager.Moved == true` до `TimePassing{n}`.
    Moved,
    /// `CommandManager.ChooseCommand` вернул `CmdType.Error` (нет команды в таблице).
    UnknownCommand,
}

#[derive(Debug)]
pub struct Game {
    pub status: StatusManager,
    pub cmds: Vec<Cmd>,
    pub in_night_bonus: bool,
    pub is_gedatsu: bool,
    pub has_angel5: bool,
    pub moved: bool,
    pub flags: EventFlags,
    pub neta: Neta,
    /// `EventManager.dayActionHistory` (копится всю игру).
    pub day_action_history: Vec<String>,
    /// `EventManager.eventsHistory`.
    pub events_history: Vec<String>,
    /// `PoketterManager.history`: id уже опубликованных твитов.
    pub tweet_history: Vec<String>,
    /// `EventManager.FirstDate`: id первой команды `Odekake*`.
    pub first_date: Option<String>,
    /// `EventManager.Trauma`: номер 1..5 реплики `Event_LongLINE00N`, выпавшей при `Event_LongLine`.
    pub trauma: Option<u32>,
    /// Полученные достижения (`AchievementStatsUpdater.UpdateStats`).
    pub achievements: Vec<String>,
    /// `WindowManager`: открытые окна приложений.
    pub windows: crate::windows::Windows,
    /// `NotificationManager`: уведомления (время, конец дня, JINE, твиты).
    pub notifications: crate::notifications::Notifications,
    /// `EventManager.executingAction`: id выполняемой команды (`None` = `CmdType.None`).
    pub executing_action: Option<String>,
    /// Утром были сюжетные события: уведомление «завтра» появится, когда очередь опустеет.
    pub pending_day_notifier: bool,
    /// `EventManager.midokumushi`: сколько раз игрок игнорировал уведомления (5 → `Ending_Jine`).
    pub midokumushi: i32,
    /// `isThisTurnMidokuMushi`.
    pub this_turn_midoku: bool,
    /// `PoketterManager._tweetQueue`: твиты, ждущие показа в окне `Result`/Poketter (id, омотэ?).
    pub tweet_queue: Vec<(String, bool)>,
    /// `EventManager.SetShortcutState` (`ShortCutParent`): ярлыки стола кликаются.
    /// `StartHaishin` выключает их (`SetShortcutState(false, 0.2f)`), событие `TimePassing{n}` — включает.
    pub shortcuts_enabled: bool,
    rng: u64,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

/// `NgoEvent.tweetFromTip(alpha, level)`: твиты «после стрима» (`AfterTweet_*`).
/// У `Hnahaisin` 5 и `Yamihaishin` 5 своих твитов нет — там сразу концовка (`Ending_Av`/`Ending_Yami`).
const AFTER_TWEETS: &[(&str, i32, &[&str])] = &[
    ("Zatudan", 1, &["AfterTweet_Zatudan1"]),
    ("Zatudan", 2, &["AfterTweet_Zatudan2_1", "AfterTweet_Zatudan2_2"]),
    ("Zatudan", 3, &["AfterTweet_Zatudan3"]),
    ("Zatudan", 4, &["AfterTweet_Zatudan4"]),
    ("Zatudan", 5, &["AfterTweet_Zatudan5"]),
    ("ASMR", 1, &["AfterTweet_ASMR1"]),
    ("ASMR", 2, &["AfterTweet_ASMR2"]),
    ("ASMR", 3, &["AfterTweet_ASMR3"]),
    ("ASMR", 4, &["AfterTweet_ASMR4"]),
    ("ASMR", 5, &["AfterTweet_ASMR5"]),
    ("Kaisetu", 1, &["AfterTweet_Kaisetu1"]),
    ("Kaisetu", 2, &["AfterTweet_Kaisetu2"]),
    ("Kaisetu", 3, &["AfterTweet_Kaisetu3"]),
    ("Kaisetu", 4, &["AfterTweet_Kaisetu4"]),
    ("Kaisetu", 5, &["AfterTweet_Kaisetu5"]),
    ("Hnahaisin", 1, &["AfterTweet_Hnahaisin1_1", "AfterTweet_Hnahaisin1_2"]),
    ("Hnahaisin", 2, &["AfterTweet_Hnahaisin2"]),
    ("Hnahaisin", 3, &["AfterTweet_Hnahaisin3"]),
    ("Hnahaisin", 4, &["AfterTweet_Hnahaisin4"]),
    ("Yamihaishin", 1, &["AfterTweet_Yamihaisin1"]),
    ("Yamihaishin", 2, &["AfterTweet_Yamihaisin2"]),
    ("Yamihaishin", 3, &["AfterTweet_Yamihaisin3"]),
    ("Yamihaishin", 4, &["AfterTweet_Yamihaisin4"]),
    ("Gamejikkyou", 1, &["AfterTweet_Gamejikkyou1"]),
    ("Gamejikkyou", 2, &["AfterTweet_Gamejikkyou2"]),
    ("Gamejikkyou", 3, &["AfterTweet_Gamejikkyou3"]),
    ("Gamejikkyou", 4, &["AfterTweet_Gamejikkyou4"]),
    ("Gamejikkyou", 5, &["AfterTweet_Gamejikkyou5"]),
    ("Imbouron", 1, &["AfterTweet_Imbouron1"]),
    ("Imbouron", 2, &["AfterTweet_Imbouron2"]),
    ("Imbouron", 3, &["AfterTweet_Imbouron3"]),
    ("Imbouron", 4, &["AfterTweet_Imbouron4"]),
    ("Imbouron", 5, &["AfterTweet_Imbouron5"]),
    ("Kaidan", 1, &["AfterTweet_Kaidan1"]),
    ("Kaidan", 2, &["AfterTweet_Kaidan2"]),
    ("Kaidan", 3, &["AfterTweet_Kaidan3"]),
    ("Kaidan", 4, &["AfterTweet_Kaidan4"]),
    ("Kaidan", 5, &["AfterTweet_Kaidan5"]),
    ("Taiken", 1, &["AfterTweet_Taiken1"]),
    ("Taiken", 2, &["AfterTweet_Taiken2"]),
    ("Taiken", 3, &["AfterTweet_Taiken3"]),
    ("Taiken", 4, &["AfterTweet_Taiken4"]),
    ("Taiken", 5, &["AfterTweet_Taiken5"]),
    ("PR", 1, &["AfterTweet_PR1"]),
    ("PR", 2, &["AfterTweet_PR2"]),
    ("PR", 3, &["AfterTweet_PR3"]),
    ("PR", 4, &["AfterTweet_PR4"]),
    ("PR", 5, &["AfterTweet_PR5"]),
    ("Otakutalk", 1, &["AfterTweet_Otakutalk1"]),
    ("Otakutalk", 2, &["AfterTweet_Otakutalk2"]),
    ("Otakutalk", 3, &["AfterTweet_Otakutalk3_1", "AfterTweet_Otakutalk3_2"]),
    ("Otakutalk", 4, &["AfterTweet_Otakutalk4"]),
    ("Otakutalk", 5, &["AfterTweet_Otakutalk5"]),
    ("Darkness", 1, &["AfterTweet_Darkness1"]),
    ("Darkness", 2, &["AfterTweet_Darkness2"]),
    ("Angel", 1, &["AfterTweet_Angel1"]),
    ("Angel", 2, &["AfterTweet_Angel2"]),
    ("Angel", 3, &["AfterTweet_Angel3"]),
    ("Angel", 4, &["AfterTweet_Angel4"]),
    ("Angel", 5, &["AfterTweet_Angel5"]),
    ("Angel", 6, &["AfterTweet_Angel6"]),
];

pub fn after_tweets(alpha: &str, level: i32) -> Vec<&'static str> {
    AFTER_TWEETS
        .iter()
        .filter(|(a, l, _)| *a == alpha && *l == level)
        .flat_map(|(_, _, ids)| ids.iter().copied())
        .collect()
}

impl Game {
    pub fn new() -> Self {
        Self {
            status: StatusManager::new(),
            cmds: cmd::load_all(),
            in_night_bonus: false,
            is_gedatsu: false,
            has_angel5: false,
            moved: false,
            flags: EventFlags::default(),
            // `NetaManager` начинает игру с одной плашкой: `GotAlpha = [(Zatudan, 1)]`
            neta: {
                let mut n = Neta::default();
                n.got_alpha.insert(("Zatudan", 1));
                n
            },
            day_action_history: vec![],
            events_history: vec![],
            tweet_history: vec![],
            first_date: None,
            trauma: None,
            achievements: vec![],
            windows: crate::windows::Windows::new(),
            notifications: crate::notifications::Notifications::new(),
            executing_action: None,
            pending_day_notifier: false,
            midokumushi: 0,
            this_turn_midoku: false,
            tweet_queue: vec![],
            shortcuts_enabled: true,
            rng: 0x9E37_79B9_7F4A_7C15,
        }
    }

    /// Порт `EventManager.ExecuteAction`: проверка, влезает ли действие в текущую часть дня.
    pub fn execute_action(&mut self, id: &str) -> Option<ActionResult> {
        if self.moved || self.awaiting_notification() {
            return None;
        }
        let c = cmd::find(&self.cmds, id)?.clone();
        match self.action_fits(&c.id) {
            Some(true) => {
                self.execute_confirmed(&c);
                Some(ActionResult::Done)
            }
            Some(false) => Some(ActionResult::NeedsTimePassConfirm),
            None => None,
        }
    }

    /// `EventManager.ExecuteAction` без выполнения: `PassingTime + DayPart <= 2` (или `Haishin`/ночной бонус).
    pub fn action_fits(&self, id: &str) -> Option<bool> {
        let c = cmd::find(&self.cmds, id)?;
        Some(
            self.in_night_bonus
                || c.parent_act == "Haishin"
                || c.passing_time + self.status.get(StatusType::DayPart) <= 2,
        )
    }

    /// `ExecuteActionConfirmed` до `ApplyStatus`: занять ход и очистить уведомления, не применяя
    /// дельту/время. Нужен `NadeNade` (`Action_PlayIchatuku*`): сначала 3 поглаживания, потом статы.
    pub fn begin_nade_action(&mut self, id: &str) -> bool {
        if self.moved || self.awaiting_notification() {
            return false;
        }
        let Some(c) = cmd::find(&self.cmds, id).cloned() else { return false };
        self.moved = true;
        self.executing_action = Some(c.id.clone());
        self.day_action_history.push(c.id.clone());
        self.this_turn_midoku = !self.notifications.is_empty();
        self.notifications.clean();
        true
    }

    /// Хвост `ExecuteActionConfirmed` после `NadeNade`: `ApplyStatus` → `DeltaToStatus` → `TimePass`.
    pub fn finish_nade_action(&mut self) -> Option<ActionResult> {
        let id = self.executing_action.clone()?;
        let c = cmd::find(&self.cmds, &id)?.clone();
        self.status.apply_cmd(&c, self.has_angel5);
        self.status.delta_to_status();
        if crate::commands::sets_gangimari(&c.id) {
            self.status.is_today_gangimari = true;
        }
        if self.this_turn_midoku {
            self.midokumushi += 1;
            self.midoku_tweet();
        }
        self.this_turn_midoku = false;
        self.time_pass();
        Some(ActionResult::Done)
    }

    /// Порт `ActionButton.SetStatus`: «невидимые» кнопки сна и блокировка команд, пока `Moved`
    /// (в оригинале это `CommandManager.disableAllCommands()` → `ActionStatus.Yada`).
    pub fn action_status(&self, action: &str) -> ActionStatus {
        let part = self.status.get(StatusType::DayPart);
        // `ActionButton.SetStatus`: SleepToTwilight скрыт после полудня, SleepToNight — после сумерек.
        if (action == "SleepToTwilight" && part > 0) || (action == "SleepToNight" && part > 1) {
            return ActionStatus::Invisible;
        }
        if self.flags.now_ending || self.moved || self.awaiting_notification() {
            return ActionStatus::Yada;
        }
        ActionStatus::Executable
    }

    /// Причина, по которой `EventManager.ExecuteAction` ничего не сделает (для UI, а не молчания).
    pub fn action_block(&self, action: &str) -> Option<ActionBlock> {
        if self.action_status(action) == ActionStatus::Invisible {
            return Some(ActionBlock::Invisible);
        }
        if self.flags.now_ending {
            return Some(ActionBlock::Ending);
        }
        if self.awaiting_notification() {
            return Some(ActionBlock::AwaitingTimePass);
        }
        if self.moved {
            return Some(ActionBlock::Moved);
        }
        None
    }

    /// Действия, которые сейчас `Yada`/`Invisible`: их кнопки в окнах рисуются погашенными
    /// (`ActionButton.SetStatus`), а `Invisible` ещё и не попадают в `ActionHit`.
    pub fn blocked_actions(&self) -> Vec<String> {
        crate::master::act()
            .0
            .iter()
            .filter(|r| self.action_status(r.id()) != ActionStatus::Executable)
            .map(|r| r.id().to_string())
            .collect()
    }

    /// Подмножество `blocked_actions` для `ActionStatus.Invisible` (`SleepToTwilight`/`SleepToNight`).
    pub fn hidden_actions(&self) -> Vec<String> {
        crate::master::act()
            .0
            .iter()
            .filter(|r| self.action_status(r.id()) == ActionStatus::Invisible)
            .map(|r| r.id().to_string())
            .collect()
    }

    /// Клик по действию (`ActionType`) с понятной причиной отказа. В отличие от [`Self::execute_action`],
    /// сам выбирает команду (`CommandManager.ChooseCommand`) и различает `TimePassDialog` от блокировки.
    pub fn try_action(&mut self, action: &str) -> Result<ActionResult, ActionBlock> {
        if let Some(b) = self.action_block(action) {
            return Err(b);
        }
        let id = crate::commands::choose_command(action, &self.status, self.status.is_today_gangimari)
            .ok_or(ActionBlock::UnknownCommand)?;
        self.execute_action(&id).ok_or(ActionBlock::Moved)
    }

    /// Подтверждение времени в `TimePassDialog` — выполняем без проверки.
    pub fn confirm_action(&mut self, id: &str) -> bool {
        if self.moved || self.awaiting_notification() {
            return false;
        }
        match cmd::find(&self.cmds, id).cloned() {
            Some(c) => {
                self.execute_confirmed(&c);
                true
            }
            None => false,
        }
    }

    fn execute_confirmed(&mut self, c: &Cmd) {
        self.execute_confirmed_with(c, false);
    }

    fn execute_confirmed_with(&mut self, c: &Cmd, event_command: bool) {
        self.moved = true;
        self.executing_action = Some(c.id.clone());
        if c.id.starts_with("Odekake") && self.first_date.is_none() {
            self.first_date = Some(c.id.clone());
        }
        self.day_action_history.push(c.id.clone());
        // непрочитанные уведомления на момент нового действия = «мидоку-муши» (до их очистки)
        self.this_turn_midoku = !self.notifications.is_empty() && !event_command;
        self.notifications.clean();
        // `WindowManager.CleanOnCommand(ac == Internet2ch, ac == InternetDeai)`: рабочее окно
        // (Asobu/Pills/Internet/...) закрывается, веб-камера и диспетчер остаются — действие видно.
        self.windows.clean_on_command(c.parent_act == "Internet2ch", c.parent_act == "InternetDeai");
        // после `Action_*`-события: ApplyStatus → DeltaToStatus → TimePass (уведомление); время не сдвигается
        self.status.apply_cmd(c, self.has_angel5);
        self.status.delta_to_status();
        // `Action_Okusuri*Overdose`/`Psyche`/`Happa`: `isTodayGangimari = true` (станция `Ginga` в «おでかけ»)
        if crate::commands::sets_gangimari(&c.id) {
            self.status.is_today_gangimari = true;
        }
        if self.this_turn_midoku {
            self.midokumushi += 1;
            self.midoku_tweet();
            if self.midokumushi >= 5 {
                return; // `Ending_Jine`: время дальше не идёт
            }
        }
        self.this_turn_midoku = false;
        self.time_pass();
    }

    /// Принудительная команда события (`isEventCommand: true`): мидоку-муши не считается.
    pub fn execute_event_command(&mut self, id: &str) -> bool {
        let Some(c) = cmd::find(&self.cmds, id).cloned() else { return false };
        self.execute_confirmed_with(&c, true);
        true
    }

    /// `EventManager.getHintedChip`: после действия `action` (имя `ActionType`) открывается плашка ネタ, если оно
    /// совпало с подсказкой. Возвращает события (`SetJineSeparator`, `ChipGet_{тип}_{уровень}`, `ChipGet_Show`).
    pub fn get_hinted_chip(&mut self, action: &str) -> Vec<String> {
        let hints = crate::neta::next_hints(&self.neta, self.status.get(StatusType::Follower));
        let Some((_, alpha, level)) = hints.into_iter().find(|(a, _, _)| a == action) else { return vec![] };
        self.neta.got_alpha.insert((alpha, level));
        vec!["SetJineSeparator".into(), format!("ChipGet_{alpha}_{level}"), "ChipGet_Show".into()]
    }

    /// `EventManager.getChip`: выдать плашку сценарию (`Scenario_Angel*`/`Scenario_PR*`) и поставить в очередь
    /// `SetJineSeparator`, `ChipGet_{тип}_{уровень}`, `ChipGet_Show` и `BlurWatchingSp` (событие рандомизации
    /// базовой анимации вебкамеры). `getHintedChip` подсказок в оригинале `BlurWatchingSp` не ставит.
    pub fn get_chip(&mut self, alpha: &'static str, level: i32) -> Vec<String> {
        self.neta.got_alpha.insert((alpha, level));
        vec!["SetJineSeparator".into(), format!("ChipGet_{alpha}_{level}"), "ChipGet_Show".into(), "BlurWatchingSp".into()]
    }

    /// Добавить твит в очередь показа: валидные варианты (омотэ/ура), уведомление Poketter.
    pub fn add_tweet(&mut self, tweets: &crate::master::Table, id: &str) {
        for omote in crate::tweetfetch::valid_variants(tweets, id) {
            self.tweet_queue.push((id.to_string(), omote));
            let len = self.tweet_queue.len();
            let mut notes = std::mem::take(&mut self.notifications);
            let lang = notes.lang.unwrap_or(crate::stream::Lang::Jp);
            notes.on_tweet_queued_lang(self, len, crate::master::system_text_cached(), lang);
            self.notifications = notes;
        }
    }

    /// `shootTweetAll`: очередь уходит в историю Poketter; уведомление «новые твиты» исчезает.
    pub fn shoot_all_tweets(&mut self) -> Vec<(String, bool)> {
        let q = std::mem::take(&mut self.tweet_queue);
        for (id, _) in &q {
            if !self.tweet_history.contains(id) {
                self.tweet_history.push(id.clone());
            }
        }
        self.notifications.on_tweet_queue_removed();
        q
    }

    /// Порт `EventManager.MidokuMushiTweet`: злость Аме, твит `Tweet_Midokumushi00N`, окно `Result`;
    /// на 5-й раз — `Ending_Jine`.
    pub fn midoku_tweet(&mut self) {
        if self.flags.now_ending {
            return;
        }
        self.status.update(StatusType::Stress, 4);
        self.status.update(StatusType::Love, -5);
        let n = if (2..=5).contains(&self.midokumushi) { self.midokumushi } else { 1 };
        let tweets = crate::master::tweet();
        self.add_tweet(&tweets, &format!("Tweet_Midokumushi{n:03}"));
        self.windows.new_window("Result", true);
        if n == 5 {
            self.notifications.clear_event_queue = true;
            self.flags.now_ending = true;
            self.flags.now_ending_name = Some("Jine".into());
        }
    }

    /// Хвост `Ending_Jine`: когда очередь твитов опустела — веб-камера, достижение и окно `EndingDialog`.
    pub fn finish_jine_ending(&mut self) -> bool {
        if self.flags.now_ending_name.as_deref() != Some("Jine") || !self.tweet_queue.is_empty() {
            return false;
        }
        if self.achievements.iter().any(|a| a == "Ending_Jine") {
            return false; // финальная сцена уже была
        }
        self.windows.new_window("Webcam", true);
        if !self.achievements.iter().any(|a| a == "Ending_Jine") {
            self.achievements.push("Ending_Jine".into());
        }
        self.windows.new_window("EndingDialog", true);
        self.windows.uncloseable("EndingDialog");
        true
    }

    /// Порт `EventManager.TimePass`: после действия появляется уведомление «идти дальше».
    pub fn time_pass(&mut self) {
        if self.flags.now_ending {
            return;
        }
        let Some(id) = self.executing_action.clone() else { return };
        let pass = cmd::find(&self.cmds, &id).map(|c| c.passing_time).unwrap_or(1);
        let part = self.status.get(StatusType::DayPart);
        let lang = self.notifications.lang.unwrap_or(crate::stream::Lang::Jp);
        self.notifications.add_time_passing_lang(pass, part, crate::master::system_text_cached(), lang);
    }

    /// Пока висит уведомление времени/дня/ночи, новые команды недоступны (`disableAllCommands`).
    pub fn awaiting_notification(&self) -> bool {
        use crate::notifications::Kind;
        self.notifications.list().iter().any(|n| matches!(n.kind, Kind::TimePassing(_) | Kind::DayPassing | Kind::Maturo))
    }

    /// События `TimePassing{n}`: окна очищаются, команда сбрасывается, `timePassing(n)`.
    pub fn run_time_passing_event(&mut self, n: i32) -> Vec<String> {
        self.windows.clean_on_command(false, false);
        self.executing_action = None;
        // `TimePassing{n}`: `restoreCommands`, `SetShortcutState(isEnable: true)`
        self.shortcuts_enabled = true;
        let mut rng = self.rng;
        let out = self.time_passing(n, &mut |k| {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((rng >> 33) as u32) % k.max(1)
        });
        self.rng = rng;
        out
    }

    /// Когда очередь событий и твитов опустела, утреннее «завтра» превращается в уведомление.
    pub fn day_notifier_tick(&mut self, queue_empty: bool, tweets_empty: bool) {
        if self.pending_day_notifier && queue_empty && tweets_empty {
            self.pending_day_notifier = false;
            if !self.flags.now_ending && !self.in_night_bonus {
                let lang = self.notifications.lang.unwrap_or(crate::stream::Lang::Jp);
                self.notifications.add_day_passing_lang(crate::master::system_text_cached(), lang);
            }
        }
    }

    /// Конец дня: дельты в статы, `DayPart = 0`, `DayIndex++` (порт `DayPassing`).
    pub fn pass_day(&mut self) {
        self.status.delta_to_status();
        self.status.set(StatusType::DayPart, 0);
        let d = self.status.get(StatusType::DayIndex);
        self.status.set(StatusType::DayIndex, d + 1);
        self.moved = false;
        self.shortcuts_enabled = true;
    }

    /// Событие, которое запускается в начале текущего дня (`FetchDayEvent`).
    pub fn day_event(&mut self) -> DayEvent {
        self.flags.is_gedatsu = self.is_gedatsu;
        events::fetch_day_event(&mut self.flags, &self.status, &self.neta)
    }

    /// Твит выполненной команды (`TweetFetcher.CommandTweet`); id записывается в историю.
    pub fn command_tweet(&mut self, tweets: &crate::master::Table, action_id: &str, roll: &mut dyn FnMut(u32) -> u32) -> Option<String> {
        let acts = crate::tweetfetch::action_tweets();
        let part = self.status.get(StatusType::DayPart);
        let id = crate::tweetfetch::command_tweet(tweets, &acts, action_id, part, &self.tweet_history, roll)?.id().to_string();
        self.tweet_history.push(id.clone());
        Some(id)
    }

    /// `Action_PlayMakeLove`/`Action_PlayKimeLove`: `CommandTweet(Yaru_sex|Yaru_kime, timesN)` по
    /// текущему `MadeLoveCounter` (0..5). `None` — счётчик 6+: в исходнике вместо твита ставится `Ending_Lust`.
    pub fn love_tweet(&mut self, tweets: &crate::master::Table, action_id: &str, roll: &mut dyn FnMut(u32) -> u32) -> Option<String> {
        let acts = crate::tweetfetch::action_tweets();
        let counter = self.status.get(StatusType::MadeLoveCounter);
        let part = self.status.get(StatusType::DayPart);
        let id = crate::tweetfetch::counter_tweet(tweets, &acts, action_id, counter, part, &self.tweet_history, roll)?.id().to_string();
        self.tweet_history.push(id.clone());
        Some(id)
    }

    /// «Болтовня» ночи (`Event_Uzagarami_Kaiwa`): выбрать событие и записать его в историю.
    pub fn pick_uzagarami(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> String {
        let id = crate::uzagarami::pick(&self.status, &self.day_action_history, &self.events_history, roll);
        self.events_history.push(id.clone());
        id
    }

    /// Наступление ночи (`DayPart` → 2): `FetchNightEvent`, «болтовня» раскрывается в конкретное событие.
    /// Возвращает имена событий в порядке очереди (непроигрываемые отбрасываются, как «No event»).
    pub fn enter_night(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        self.status.set(StatusType::DayPart, 2);
        self.flags.is_gedatsu = self.is_gedatsu;
        let mut ctx = events::NightCtx { mita_end_distinct: 0, roll };
        let raw = events::fetch_night_event(&mut self.flags, &mut self.status, &mut ctx);
        let mut out = vec![];
        for name in raw {
            let name = match name.as_str() {
                "Event_Uzagarami_Kaiwa" => self.pick_uzagarami(roll),
                "Event_Uzagarami_Dokuhaku" => {
                    let id = crate::uzagarami::pick_dokuhaku(&self.events_history, roll);
                    self.events_history.push(id.clone());
                    id
                }
                _ => name,
            };
            if crate::uzagarami::is_playable(&name) {
                out.push(name);
            }
        }
        out
    }

    /// Встроенный ГПСЧ для хуков событий (`Random.Range(0, n)`).
    pub fn roll(&mut self, n: u32) -> u32 {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.rng >> 33) as u32) % n.max(1)
    }

    /// Порт `Event_LongLine`: случайная «травма» 1..=5.
    pub fn pick_trauma(&mut self) -> u32 {
        let t = self.roll(5) + 1;
        self.trauma = Some(t);
        t
    }

    /// Порт `StatusManager.timePassing(pass)`: сдвиг части дня или, если не влезает, наступает утро.
    /// Возвращает события для очереди (`DayPassing` ставится в конец, когда день должен смениться).
    pub fn time_passing(&mut self, pass: i32, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        self.moved = false;
        let max = self.status.get_max(StatusType::DayPart);
        let part = self.status.get(StatusType::DayPart);
        if part + pass > max - 1 {
            self.status.set(StatusType::DayPart, max + 1);
            self.next_morning(roll)
        } else {
            self.status.set(StatusType::DayPart, part + pass);
            vec![]
        }
    }

    /// Порт `timePassingToNextMorning`: сброс дневных счётчиков, сюжетные события утра, затем `DayPassing`.
    pub fn next_morning(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        self.moved = false;
        self.status.is_today_gangimari = false;
        if !self.status.is_today_haishined {
            self.status.set(StatusType::RenzokuHaishinCount, 0);
        }
        self.status.is_today_haishined = false;
        self.status.set(StatusType::SnsZizenKokutiBonus, 0);
        let mut queue: Vec<String> = vec![];
        let mut had_event = false;
        if self.flags.kyuusi_count > 0 {
            self.flags.kyuusi_count -= 1;
            if self.flags.kyuusi_count == 0 {
                had_event = true;
                queue.push("Event_hukkatu".into());
            }
        }
        if self.in_night_bonus {
            had_event = false;
            self.in_night_bonus = false;
        } else {
            let (ev, q) = crate::scenario::fetch_scenario_event(&mut self.flags, &self.status, &self.neta, roll);
            had_event = ev || had_event;
            queue.extend(q);
        }
        // с событием «завтра» появится уведомлением, когда очередь опустеет; без события — сразу `DayPassing`
        if had_event {
            self.pending_day_notifier = true;
        } else {
            queue.push("DayPassing".into());
        }
        queue
    }

    /// Порт `DayPassing`: утро, следующий день.
    pub fn day_passing(&mut self) {
        self.status.set(StatusType::DayPart, 0);
        let d = self.status.get(StatusType::DayIndex);
        self.status.set(StatusType::DayIndex, d + 1);
        self.shortcuts_enabled = true;
    }

    /// Порт `EventManager.StartHaishin` + `Action_HaishinStart`: выбор типа стрима.
    /// Возвращает очередь событий; `None`, если уже ходили.
    pub fn start_haishin(&mut self, alpha: &'static str, level: i32) -> Option<Vec<String>> {
        if self.moved {
            return None;
        }
        self.moved = true;
        self.this_turn_midoku = !self.notifications.is_empty();
        self.notifications.clean();
        self.flags.alpha = Some(alpha.to_string());
        self.flags.alpha_level = level;
        self.neta.used_alpha.insert((alpha, level));
        // `chooseMaturo` (Grand) и иммунитет стресса смотрят на `usedAlpha` — Angel 5.
        if alpha == "Angel" && level == 5 {
            self.has_angel5 = true;
        }
        match (alpha, level) {
            ("Hnahaisin", 5) => return Some(vec!["Ending_Av".into()]),
            ("Yamihaishin", 5) => return Some(vec!["Ending_Yami".into()]),
            _ => {}
        }
        self.status.set(StatusType::Tension, 20);
        // `SetShortcutState(isEnable: false, 0.2f)`: ярлыки снова включит `TimePassing{n}`
        self.shortcuts_enabled = false;
        Some(vec!["Action_HaishinStart".into()])
    }

    /// `Live.SetScenario` (из `Live.Awake`, когда открывается `Broadcast`): стрим действительно начался.
    /// Именно здесь, а не в `StartHaishin`, копятся `isTodayHaishined` и `RenzokuHaishinCount`
    /// (поэтому обучающий `Haishin_Day0` тоже даёт первую «серию»).
    pub fn stream_started(&mut self) {
        self.status.is_today_haishined = true;
        self.status.update(StatusType::RenzokuHaishinCount, 1);
    }

    /// `Shortcut.cs` (`AppType.NetaChoose`) + `ActionHaishinButton.SetStatus`: стрим открывается только
    /// в ночь (`DayPart == 2`); при перерыве (`kyuusiCount > 0`) ярлык заблокирован; после стрима
    /// ярлыки выключаются до `TimePassing{n}` (`shortcuts_enabled`).
    pub fn neta_choose_enabled(&self) -> bool {
        self.shortcuts_enabled && self.flags.kyuusi_count <= 0 && self.status.get(StatusType::DayPart) == 2
    }

    /// `Scenario_loop1_day0_night_AfterHaisin.startEvent`: `executingAction = None`, твит
    /// `Day0_Poketter_001`, `UpdateStatus(Follower, 1000)`, `UpdateStatus(Stress, 10)`, `DeltaToStatus`.
    pub fn after_tutorial_stream(&mut self, tweets: &crate::master::Table) {
        self.executing_action = None;
        self.add_tweet(tweets, "Day0_Poketter_001");
        self.status.update(StatusType::Follower, 1000);
        self.status.update(StatusType::Stress, 10);
        self.status.delta_to_status();
    }

    /// Порт `Action_HaishinEnd`: применить команду стрима `<alpha>_<level>`, записать историю, слить дельты
    /// и пропустить время команды. Возвращает очередь событий (например `DayPassing`).
    pub fn end_haishin(&mut self, tweets: &crate::master::Table, roll: &mut dyn FnMut(u32) -> u32) -> Result<Vec<String>, String> {
        let (alpha, level) = match (self.flags.alpha.clone(), self.flags.alpha_level) {
            (Some(a), l) => (a, l),
            _ => return Err("нет выбранного типа стрима".into()),
        };
        let id = format!("{alpha}_{level}");
        let c = cmd::find(&self.cmds, &id).ok_or_else(|| format!("нет команды {id}"))?.clone();
        for s in &mut self.status.statuses {
            s.todays_delta = 0;
        }
        // `cmdType = ChooseCommand(Haishin)`; `executingAction` нужен `tweetFromTip` до `DeltaToStatus`
        self.executing_action = Some(id.clone());
        self.status.apply_cmd(&c, self.has_angel5);
        // `Action_HaishinEnd.tweetFromTip(alpha, alphaLevel)`: твиты «после стрима» в очередь `Result`
        for tid in after_tweets(&alpha, level) {
            self.add_tweet(tweets, tid);
        }
        self.day_action_history.push(id);
        self.moved = true;
        self.status.delta_to_status();
        let _ = roll;
        if self.this_turn_midoku {
            // `EventManager.EndHaishin`
            self.midokumushi += 1;
            self.midoku_tweet();
            self.this_turn_midoku = false;
        }
        self.time_pass();
        Ok(vec![])
    }

    /// Порт `chooseMaturo`: followers / love / yami.
    pub fn choose_ending(&self) -> Ending {
        let followers = self.status.get(StatusType::Follower);
        let love = self.status.get(StatusType::Love);
        let yami = self.status.get(StatusType::Yami);
        // В оригинале Grand проверяет `usedAlpha`, а не флаг: так сохранение/старый стрим тоже учитываются.
        let angel5 = self.has_angel5 || self.neta.used_alpha.contains(&("Angel", 5));
        if self.is_gedatsu {
            Ending::Kyouso
        } else if followers >= 1_000_000 && yami >= 80 && love >= 80 && angel5 {
            Ending::Grand
        } else if followers >= 1_000_000 && love >= 80 {
            Ending::Happy
        } else if followers >= 500_000 && love >= 80 {
            Ending::Normal
        } else if followers >= 500_000 {
            Ending::Yarisute
        } else if yami >= 60 && love >= 60 {
            Ending::Needy
        } else if yami >= 60 {
            Ending::Sucide
        } else if love >= 60 {
            Ending::Work
        } else {
            Ending::Bad
        }
    }

    /// Порт `chooseMaturo` целиком: `SetShortcutState(false)`, `AddEventQueue<EndingSeparator>()`
    /// и `DayPart = 3` для `isGedatsu` (чтобы после `Ending_Kyouso` сразу пошёл стрим).
    /// Возвращает выбранную концовку и события, которые нужно поставить в очередь *до* неё.
    pub fn choose_ending_queue(&mut self) -> (Ending, Vec<String>) {
        self.shortcuts_enabled = false;
        if self.is_gedatsu {
            self.flags.is_gedatsu = true;
            self.status.set(StatusType::DayPart, 3);
        }
        (self.choose_ending(), vec!["EndingSeparator".to_string()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_with(f: i32, love: i32, yami: i32) -> Game {
        let mut g = Game::new();
        g.status.set(StatusType::Follower, f);
        g.status.set(StatusType::Love, love);
        g.status.set(StatusType::Yami, yami);
        g
    }

    #[test]
    fn hinted_chip_requires_a_matching_hint() {
        let mut g = Game::new();
        // `Zatudan` 1 уже есть, у `Haishin` нет `getJouken` — подсказки и плашки нет
        let before = g.neta.got_alpha.clone();
        assert!(g.get_hinted_chip("Haishin").is_empty());
        assert_eq!(g.neta.got_alpha, before, "без подсказки ничего не выдаётся");
        // `Imbouron` 1 открывается после `InternetPoketter`
        let ev = g.get_hinted_chip("InternetPoketter");
        assert_eq!(ev.first().map(String::as_str), Some("SetJineSeparator"));
        assert!(g.neta.got_alpha.contains(&("Imbouron", 1)), "{ev:?}");
        // подсказка снялась: второй раз та же плашка не предлагается/не выдаётся
        assert!(g.get_hinted_chip("InternetPoketter").is_empty());
    }

    #[test]
    fn scenario_chip_queues_blur_watching_randomize() {
        let mut g = Game::new();
        let ev = g.get_chip("Angel", 1);
        assert_eq!(ev, vec!["SetJineSeparator", "ChipGet_Angel_1", "ChipGet_Show", "BlurWatchingSp"]);
        assert!(g.neta.got_alpha.contains(&("Angel", 1)));
        // после выдачи плашки сценарий дня `Scenario_Angel1` больше не выбирается
        g.status.set(StatusType::Follower, 10_000);
        g.status.set(StatusType::DayIndex, 8);
        assert_eq!(g.day_event(), crate::events::DayEvent::Dialog);
    }

    #[test]
    fn used_chip_moves_hint_to_next_level() {
        let mut g = Game::new();
        g.start_haishin("Zatudan", 1);
        let hints = crate::neta::next_hints(&g.neta, g.status.get(StatusType::Follower));
        assert!(!hints.iter().any(|(_, a, l)| *a == "Zatudan" && *l == 1), "использованная не предлагается: {hints:?}");
        assert!(hints.iter().any(|(act, a, l)| *a == "Zatudan" && *l == 2 && act == "Internet2ch"), "{hints:?}");
    }

    /// `InternetDeai` (лайк в Dinder, `ActionButton actionType: 39`) открывает ASMR 5:
    /// без исполнения действия подсказка `!` у «Интернет» висела бы вечно.
    #[test]
    fn internet_deai_grants_asmr_five() {
        let mut g = Game::new();
        g.status.set(StatusType::Follower, 500_000);
        for l in 1..=4 { g.neta.got_alpha.insert(("ASMR", l)); g.neta.used_alpha.insert(("ASMR", l)); }
        let hints = crate::neta::next_hints(&g.neta, g.status.get(StatusType::Follower));
        assert!(hints.iter().any(|(act, a, l)| act == "InternetDeai" && *a == "ASMR" && *l == 5), "{hints:?}");
        let ev = g.get_hinted_chip("InternetDeai");
        assert!(ev.iter().any(|e| e == "ChipGet_ASMR_5"), "{ev:?}");
        assert!(g.neta.got_alpha.contains(&("ASMR", 5)));
        // следующая подсказка по ASMR снята
        assert!(!crate::neta::next_hints(&g.neta, g.status.get(StatusType::Follower))
            .iter().any(|(_, a, l)| *a == "ASMR" && *l == 5));
    }

    #[test]
    fn endings_follow_original_branches() {
        assert_eq!(game_with(1, 40, 15).choose_ending(), Ending::Bad);
        assert_eq!(game_with(1, 60, 15).choose_ending(), Ending::Work);
        assert_eq!(game_with(1, 40, 60).choose_ending(), Ending::Sucide);
        assert_eq!(game_with(1, 60, 60).choose_ending(), Ending::Needy);
        assert_eq!(game_with(500_000, 10, 10).choose_ending(), Ending::Yarisute);
        assert_eq!(game_with(500_000, 80, 10).choose_ending(), Ending::Normal);
        assert_eq!(game_with(1_000_000, 80, 10).choose_ending(), Ending::Happy);
        let mut g = game_with(1_000_000, 80, 80);
        assert_eq!(g.choose_ending(), Ending::Happy);
        g.has_angel5 = true;
        assert_eq!(g.choose_ending(), Ending::Grand);
        g.is_gedatsu = true;
        assert_eq!(g.choose_ending(), Ending::Kyouso);
        // `chooseMaturo` смотрит на `usedAlpha`, а не на отдельный флаг (как после загрузки сохранения)
        let mut g = game_with(1_000_000, 80, 80);
        g.neta.used_alpha.insert(("Angel", 5));
        assert!(!g.has_angel5);
        assert_eq!(g.choose_ending(), Ending::Grand);
    }

    #[test]
    fn ending_thresholds_fall_through_in_order() {
        // чуть ниже порога — следующая ветка `chooseMaturo`
        assert_eq!(game_with(999_999, 80, 80).choose_ending(), Ending::Normal);
        assert_eq!(game_with(1_000_000, 80, 79).choose_ending(), Ending::Happy);
        assert_eq!(game_with(1_000_000, 79, 80).choose_ending(), Ending::Yarisute);
        assert_eq!(game_with(499_999, 60, 60).choose_ending(), Ending::Needy);
        assert_eq!(game_with(1, 59, 60).choose_ending(), Ending::Sucide);
        assert_eq!(game_with(1, 60, 59).choose_ending(), Ending::Work);
        assert_eq!(game_with(1, 59, 59).choose_ending(), Ending::Bad);
    }

    #[test]
    fn ending_choice_queues_separator_and_gedatsu_night() {
        // `chooseMaturo`: `AddEventQueue<EndingSeparator>()` перед любой концовкой
        // и `DayPart = 3` для gedatsu (иначе `Ending_Kyouso` не запустит стрим).
        let mut g = game_with(1, 60, 15);
        assert!(g.shortcuts_enabled);
        let (e, pre) = g.choose_ending_queue();
        assert_eq!(e, Ending::Work);
        assert_eq!(pre, vec!["EndingSeparator".to_string()]);
        assert!(!g.shortcuts_enabled);
        assert_ne!(g.status.get(StatusType::DayPart), 3);
        let mut g = game_with(1, 1, 1);
        g.is_gedatsu = true;
        g.status.set(StatusType::DayPart, 0);
        let (e, pre) = g.choose_ending_queue();
        assert_eq!(e, Ending::Kyouso);
        assert_eq!(pre, vec!["EndingSeparator".to_string()]);
        assert_eq!(g.status.get(StatusType::DayPart), 3);
        assert!(g.flags.is_gedatsu);
        // `EndingSeparator` — реальное событие: одна строка-разделитель JINE
        let ids = crate::dialogue::scenario_ids();
        assert_eq!(ids.get("EndingSeparator").map(Vec::as_slice), Some(&["Jine_Label_BeforeEnd".to_string()][..]));
        let lines = crate::master::line();
        assert_eq!(lines.find("Jine_Label_BeforeEnd").map(|r| r.str("Speaker")), Some("separator"));
    }

    #[test]
    fn angel5_stream_unlocks_grand_ending() {
        // `chooseMaturo`: Grand = 1M подписчиков, Yami ≥ 80, Love ≥ 80 и `usedAlpha` Angel 5.
        // До этого `has_angel5` ставили только сохранения, поэтому Grand в игре был недостижим.
        let mut g = Game::new();
        assert_eq!(g.start_haishin("Angel", 5).as_deref(), Some(&["Action_HaishinStart".to_string()][..]));
        assert!(g.has_angel5 && g.neta.used_alpha.contains(&("Angel", 5)));
        g.status.set(StatusType::Follower, 1_000_000);
        g.status.set(StatusType::Love, 80);
        g.status.set(StatusType::Yami, 80);
        assert_eq!(g.choose_ending(), Ending::Grand);
    }

    #[test]
    fn love_tweet_follows_made_love_counter() {
        let mut g = Game::new();
        let t = crate::master::tweet();
        g.status.set(StatusType::MadeLoveCounter, 0);
        assert_eq!(g.love_tweet(&t, "PlayKimeLove", &mut |_| 0).as_deref(), Some("Tweet151"));
        g.status.set(StatusType::MadeLoveCounter, 5);
        assert_eq!(g.love_tweet(&t, "PlayKimeLove", &mut |_| 0).as_deref(), Some("Tweet156"));
        // 6+ — вместо твита ветка `Ending_Lust` (`Action_PlayMakeLove/KimeLove`, `default`)
        g.status.set(StatusType::MadeLoveCounter, 6);
        assert!(g.love_tweet(&t, "PlayKimeLove", &mut |_| 0).is_none());
    }

    #[test]
    fn nade_action_holds_stats_and_time_until_three_pats() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Stress, 50);
        g.status.set(StatusType::Love, 20);
        let (stress, favor) = (g.status.get(StatusType::Stress), g.status.get(StatusType::Love));
        assert!(g.begin_nade_action("PlayIchatukuKizu"));
        assert!(g.moved, "`NadeNade` уже занял ход");
        assert_eq!(g.executing_action.as_deref(), Some("PlayIchatukuKizu"));
        // `ApplyStatus`/`TimePass` — только после `endEvent()` (3-е поглаживание)
        assert_eq!(g.status.get(StatusType::Stress), stress, "статы до конца `NadeNade` не меняются");
        assert_eq!(g.status.get(StatusType::Love), favor);
        assert!(!g.awaiting_notification(), "время ещё не пошло");
        assert_eq!(g.finish_nade_action(), Some(ActionResult::Done));
        // `PlayIchatukuKizu`: Stress -10, Favor +6 → `Love` (`CmdMaster`)
        assert_eq!(g.status.get(StatusType::Stress), 40);
        assert_eq!(g.status.get(StatusType::Love), 26);
        assert!(g.awaiting_notification(), "после поглаживаний время идёт");
    }

    #[test]
    fn action_closes_work_windows_but_keeps_webcam() {
        // `ExecuteActionConfirmed` → `WindowManager.CleanOnCommand`: Asobu/Poketter закрываются,
        // анимацию действия видно в веб-камере; диспетчер задач остаётся
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        for app in ["Asobu", "Webcam", "Poketter", "TaskManager"] { g.windows.new_window(app, false); }
        assert_eq!(g.execute_action("EntameGame"), Some(ActionResult::Done));
        assert!(g.windows.is_app_open("Webcam"), "веб-камера остаётся");
        assert!(g.windows.is_app_open("TaskManager"));
        assert!(!g.windows.is_app_open("Asobu"), "рабочее окно закрыто");
        assert!(!g.windows.is_app_open("Poketter"));
    }

    #[test]
    fn overdose_sets_today_gangimari_for_ginga() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        assert!(!g.status.is_today_gangimari);
        assert_eq!(g.execute_action("OkusuriDaypassOverdoseY1"), Some(ActionResult::Done));
        assert!(g.status.is_today_gangimari, "передоз открывает `Ginga` (`Odekake.Awake`)");
        // `Odekake.Awake`: станция видна только при `Kaidan` 5 в `usedAlpha`
        assert!(!crate::goout::ginga_visible(g.status.is_today_gangimari, g.neta.used_alpha.contains(&("Kaidan", 5))));
        g.neta.used_alpha.insert(("Kaidan", 5));
        assert!(crate::goout::ginga_visible(g.status.is_today_gangimari, g.neta.used_alpha.contains(&("Kaidan", 5))));
        // утро сбрасывает флаг (`timePassingToNextMorning`)
        g.day_passing();
        g.next_morning(&mut |_| 0);
        assert!(!g.status.is_today_gangimari);
    }

    #[test]
    fn time_pass_dialog_only_confirm_changes_state() {
        // `EventManager.ExecuteAction`: не влезает → `NewWindow(TimePassDialog)` + `setType`, без выполнения.
        let mut g = Game::new();
        let cmd = g.cmds.iter().find(|c| c.parent_act != "Haishin" && c.passing_time >= 1).unwrap().id.clone();
        let part = g.status.get(StatusType::DayPart);
        assert_eq!(g.execute_action(&cmd), Some(ActionResult::NeedsTimePassConfirm));
        assert!(!g.moved, "до OK ход не занят");
        assert!(!g.awaiting_notification(), "уведомления «дальше» ещё нет");
        assert_eq!(g.day_action_history.len(), 0);
        assert_eq!(g.status.get(StatusType::DayPart), part);
        // Cancel: окно закрывается, `Moved`/время/история не меняются
        assert!(!g.moved && g.executing_action.is_none());
        assert_eq!(g.status.get(StatusType::DayPart), part);
        // OK (`OnSubmit`) → `ExecuteActionConfirmed`: ход занят, появилось уведомление `TimePassing`
        assert!(g.confirm_action(&cmd));
        assert!(g.moved);
        assert_eq!(g.executing_action.as_deref(), Some(cmd.as_str()));
        assert_eq!(g.day_action_history, vec![cmd]);
        assert!(g.awaiting_notification());
        // `TimePass` не двигает `DayPart` сам: часть дня меняет только клик по уведомлению
        assert_eq!(g.status.get(StatusType::DayPart), part);
    }

    #[test]
    fn action_time_rule_and_day_pass() {
        let mut g = Game::new();
        // стартовый DayPart = 2: действие с PassingTime >= 1 не влезает
        let non_haishin = g
            .cmds
            .iter()
            .find(|c| c.parent_act != "Haishin" && c.passing_time >= 1)
            .unwrap()
            .id
            .clone();
        assert_eq!(g.execute_action(&non_haishin), Some(ActionResult::NeedsTimePassConfirm));
        assert!(!g.moved);
        // стрим всегда проходит
        assert_eq!(g.execute_action("Zatudan_1"), Some(ActionResult::Done));
        assert!(g.moved);
        assert_eq!(g.execute_action("Zatudan_1"), None); // уже ходили
        let day = g.status.get(StatusType::DayIndex);
        g.pass_day();
        assert_eq!(g.status.get(StatusType::DayIndex), day + 1);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(g.status.get(StatusType::Stress) > 5); // StressDelta=20 применился
        assert!(!g.moved);
    }

    #[test]
    fn action_status_reports_invisible_and_yada_instead_of_silence() {
        let mut g = Game::new();
        // `ActionButton.SetStatus`: скрытие кнопок сна по части дня
        g.status.set(StatusType::DayPart, 0);
        assert_eq!(g.action_status("SleepToTwilight"), ActionStatus::Executable);
        assert_eq!(g.action_status("SleepToNight"), ActionStatus::Executable);
        g.status.set(StatusType::DayPart, 1);
        assert_eq!(g.action_status("SleepToTwilight"), ActionStatus::Invisible);
        assert_eq!(g.action_status("SleepToNight"), ActionStatus::Executable);
        g.status.set(StatusType::DayPart, 2);
        assert_eq!(g.action_status("SleepToNight"), ActionStatus::Invisible);
        assert_eq!(g.action_block("SleepToNight"), Some(ActionBlock::Invisible));
        assert_eq!(g.try_action("SleepToNight"), Err(ActionBlock::Invisible));
        assert!(!g.moved, "недоступное действие не занимает ход");
        assert!(g.hidden_actions().contains(&"SleepToNight".to_string()));
        assert!(g.blocked_actions().contains(&"SleepToNight".to_string()));

        // действие выполнилось → `Moved`, уведомление «идти дальше»; повторный клик возвращает причину
        g.status.set(StatusType::DayPart, 0);
        assert_eq!(g.try_action("EntameGame"), Ok(ActionResult::Done));
        assert!(g.moved && g.awaiting_notification());
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Yada);
        assert_eq!(g.action_block("EntameGame"), Some(ActionBlock::AwaitingTimePass));
        assert_eq!(g.try_action("EntameGame"), Err(ActionBlock::AwaitingTimePass));
        assert!(g.blocked_actions().contains(&"EntameGame".to_string()));

        // клик по уведомлению → `TimePassing1` снимает `Moved` и возвращает кнопки в `Executable`
        let id = g.notifications.list()[0].id;
        let mut notes = std::mem::take(&mut g.notifications);
        notes.click(id, &mut g).unwrap();
        g.notifications = notes;
        g.run_time_passing_event(1);
        assert!(!g.moved && !g.awaiting_notification());
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Executable);
        // в сумерки скрыт только `SleepToTwilight`, остальные кнопки снова доступны
        assert_eq!(g.hidden_actions(), vec!["SleepToTwilight".to_string()]);
        assert!(!g.blocked_actions().contains(&"EntameGame".to_string()));

        // концовка: `disableAllCommands` (`nowEnding != None`) — тоже `Yada`, но причина другая
        g.flags.now_ending = true;
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Yada);
        assert_eq!(g.action_block("EntameGame"), Some(ActionBlock::Ending));
        g.flags.now_ending = false;
        // `Moved`, но уведомления нет (например, `start_haishin` до `TimePassing`)
        g.moved = true;
        assert_eq!(g.action_block("EntameGame"), Some(ActionBlock::Moved));
        g.moved = false;
        assert_eq!(g.try_action("НетТакого"), Err(ActionBlock::UnknownCommand));
    }

    #[test]
    fn uzagarami_records_history_and_never_repeats() {
        let mut g = Game::new();
        g.status.set(StatusType::Follower, 50_000);
        g.status.set(StatusType::Yami, 50);
        g.status.set(StatusType::Stress, 30);
        g.execute_action("Zatudan_1");
        assert_eq!(g.day_action_history, vec!["Zatudan_1".to_string()]);
        let mut seen = std::collections::HashSet::new();
        for i in 0..40u32 {
            let id = g.pick_uzagarami(&mut |n| i % n);
            assert!(id == "Event_tekiTalk" || seen.insert(id.clone()), "повтор {id}");
        }
        assert_eq!(g.events_history.len(), 40);
    }

    #[test]
    fn night_queue_on_day2_and_playable_dialogue() {
        let mut g = Game::new();
        g.pass_day(); // день 2
        let q = g.enter_night(&mut |_| 0);
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        assert_eq!(q, vec!["LineWeekDay003".to_string(), "Scenario_loop1_day1_night".to_string()]);
        assert_eq!(g.events_history, vec!["LineWeekDay003".to_string()]);
        let lines = crate::dialogue::load_lines();
        // первая реплика ночи играется диалогом, второе событие — туториал-подсказка
        assert!(crate::dialogue::Dialogue::for_event(&q[0], &lines, true).is_some());
        assert_eq!(crate::dialogue::event_tooltip(&q[1]), Some("tutorial_night"));
    }

    #[test]
    fn night_stress_120_gives_ending_and_horror_skips() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 8);
        g.status.set(StatusType::Stress, 120);
        assert_eq!(g.enter_night(&mut |_| 0), vec!["Ending_Stressful".to_string()]);
        let mut g = Game::new();
        g.flags.is_horror = true;
        assert!(g.enter_night(&mut |_| 0).is_empty());
    }

    #[test]
    fn command_tweet_is_unique_per_game() {
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        let mut seen = std::collections::HashSet::new();
        while let Some(id) = g.command_tweet(&tweets, "InternetYoutube", &mut |_| 0) {
            assert!(seen.insert(id));
        }
        assert_eq!(seen.len(), 18); // дневные: ночной твит отфильтрован
        assert_eq!(g.tweet_history.len(), 18);
        assert!(g.command_tweet(&tweets, "Zatudan_1", &mut |_| 0).is_none());
    }

    #[test]
    fn time_passing_advances_part_then_morning() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        assert!(g.time_passing(1, &mut |_| 99).is_empty());
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        // 1 + 2 > 2 -> наступает утро (DayPart = max + 1), в очереди DayPassing
        g.status.set(StatusType::DayIndex, 12);
        g.status.set(StatusType::RenzokuHaishinCount, 3);
        let q = g.time_passing(2, &mut |_| 99);
        assert_eq!(g.status.get(StatusType::DayPart), 4);
        assert_eq!(q, vec!["DayPassing".to_string()]);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 0); // не стримила — серия сброшена
        g.day_passing();
        assert_eq!(g.status.get(StatusType::DayIndex), 13);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
    }

    /// Сон: `SleepToTwilight1`/`SleepToNight1` двигают `DayPart` на `PassingTime` (1),
    /// `SleepToTomorrow*` с `PassingTime` 3 уходят на утро (`DayPart = max+1` → `DayPassing`).
    #[test]
    fn sleep_commands_advance_day_part_or_morning() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 10);
        g.status.set(StatusType::DayPart, 0);
        assert_eq!(g.execute_action("SleepToTwilight1"), Some(ActionResult::Done));
        assert_eq!(g.status.get(StatusType::DayPart), 0, "время сдвигает `TimePassing`");
        g.run_time_passing_event(1);
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        g.notifications.clean();

        g.moved = false;
        assert_eq!(g.execute_action("SleepToNight1"), Some(ActionResult::Done));
        g.run_time_passing_event(1);
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        g.notifications.clean();

        // «до завтра»: 2 + 1 > 2 → утро; без сюжетного события очередь — `DayPassing`
        g.moved = false;
        g.in_night_bonus = true; // подавляет `fetch_scenario_event`, как ночной бонус
        assert_eq!(g.execute_action("SleepToTomorrow1"), Some(ActionResult::Done));
        let day = g.status.get(StatusType::DayIndex);
        let q = g.run_time_passing_event(1);
        assert_eq!(g.status.get(StatusType::DayPart), 4, "`maxValue + 1` до `DayPassing`");
        assert_eq!(q, vec!["DayPassing".to_string()]);
        g.day_passing();
        assert_eq!((g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart)), (day + 1, 0));
    }

    #[test]
    fn morning_keeps_streak_if_streamed_and_queues_scenario() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 8);
        g.status.set(StatusType::RenzokuHaishinCount, 4);
        g.status.is_today_haishined = true;
        g.status.set(StatusType::SnsZizenKokutiBonus, 2);
        let q = g.next_morning(&mut |_| 99);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 4);
        assert!(!g.status.is_today_haishined);
        assert_eq!(g.status.get(StatusType::SnsZizenKokutiBonus), 0);
        // сюжетное событие есть → «завтра» станет уведомлением после очереди, а не событием сразу
        assert_eq!(q, vec!["Scenario_Yachin_Aseri".to_string()]);
        assert!(g.pending_day_notifier);
        g.day_notifier_tick(false, true);
        assert!(g.notifications.is_empty(), "очередь ещё не пуста");
        g.day_notifier_tick(true, true);
        assert_eq!(g.notifications.len(), 1);
        assert!(!g.pending_day_notifier);
        // ночной бонус: сюжетные события пропускаются, бонус гасится
        g.in_night_bonus = true;
        assert_eq!(g.next_morning(&mut |_| 99), vec!["DayPassing".to_string()]);
        assert!(!g.in_night_bonus);
        // идёт концовка — день не сменяется
        g.flags.now_ending = true;
        let q = g.next_morning(&mut |_| 99);
        assert!(!q.iter().any(|e| e == "DayPassing"));
        assert_eq!(q, vec!["Scenario_Yachin_Aseri".to_string()]);
    }

    #[test]
    fn neta_choose_opens_only_at_night() {
        let mut g = Game::new();
        // `NetaManager.Awake`: стартовая плашка `(Zatudan, 1)` — иначе список нет целиком «???»
        assert!(g.neta.got_alpha.contains(&("Zatudan", 1)));
        g.status.set(StatusType::DayPart, 0);
        assert!(!g.neta_choose_enabled());
        g.status.set(StatusType::DayPart, 1);
        assert!(!g.neta_choose_enabled());
        g.status.set(StatusType::DayPart, 2);
        assert!(g.neta_choose_enabled(), "ночью ярлык «はいしん» доступен");
        // `Shortcut.cs`: при перерыве (`kyuusiCount > 0`) ярлык заблокирован
        g.flags.kyuusi_count = 2;
        assert!(!g.neta_choose_enabled());
        g.flags.kyuusi_count = 0;
        // `StartHaishin`: `SetShortcutState(false, 0.2f)` — до `TimePassing{n}` ничего не открыть
        g.status.set(StatusType::DayPart, 0);
        g.moved = false;
        g.start_haishin("Zatudan", 1).unwrap();
        assert!(!g.shortcuts_enabled && !g.neta_choose_enabled());
        g.run_time_passing_event(1);
        assert!(g.shortcuts_enabled, "`TimePassing1` включает ярлыки");
        g.status.set(StatusType::DayPart, 2);
        assert!(g.neta_choose_enabled());
    }

    #[test]
    fn after_tweets_match_source() {
        let all = crate::master::tweet();
        // `tweetFromTip` в `NgoEvent.cs`: 61 пара (alpha, level)
        assert_eq!(AFTER_TWEETS.len(), 61);
        let mut seen = std::collections::HashSet::new();
        for (alpha, level, ids) in AFTER_TWEETS {
            assert!(seen.insert((*alpha, *level)), "дубль {alpha}_{level}");
            assert!(!ids.is_empty());
            for id in *ids {
                assert!(all.find(id).is_some(), "нет твита {id} в Tweet-таблице");
                assert!(!crate::tweetfetch::valid_variants(&all, id).is_empty(), "{id} невалиден");
            }
        }
        assert_eq!(after_tweets("Zatudan", 1), vec!["AfterTweet_Zatudan1"]);
        assert_eq!(after_tweets("Zatudan", 2), vec!["AfterTweet_Zatudan2_1", "AfterTweet_Zatudan2_2"]);
        assert_eq!(after_tweets("Otakutalk", 3), vec!["AfterTweet_Otakutalk3_1", "AfterTweet_Otakutalk3_2"]);
        assert_eq!(after_tweets("Hnahaisin", 1), vec!["AfterTweet_Hnahaisin1_1", "AfterTweet_Hnahaisin1_2"]);
        assert!(after_tweets("Hnahaisin", 5).is_empty(), "уровень 5 ведёт в `Ending_Av`");
        assert!(after_tweets("Yamihaishin", 5).is_empty(), "уровень 5 ведёт в `Ending_Yami`");
        assert_eq!(after_tweets("Angel", 6), vec!["AfterTweet_Angel6"]);
        assert!(after_tweets("Nope", 1).is_empty());
    }

    #[test]
    fn one_stream_per_night_and_series_keeps() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        g.status.set(StatusType::DayPart, 2);
        g.status.set(StatusType::Follower, 1000);
        g.moved = false;
        // ночной стрим: `RenzokuHaishinCount` ставит `Live.SetScenario`
        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);
        assert_eq!(g.start_haishin("Zatudan", 2), None, "второй стрим за ход нельзя");
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();
        assert!(!g.neta_choose_enabled(), "после стрима ярлык ждёт `TimePassing`");
        // `timePassing(1)` с ночи (2 + 1 > 2) — утро следующего дня, серия сохранена
        g.time_passing(1, &mut |_| 99);
        assert_eq!(g.status.get(StatusType::DayPart), 4);
        g.day_passing();
        assert_eq!(g.status.get(StatusType::DayIndex), 4);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);
        // днём и вечером `NetaChoose` не открыть, в ночь — можно
        assert!(!g.neta_choose_enabled());
        g.status.set(StatusType::DayPart, 1);
        assert!(!g.neta_choose_enabled());
        g.status.set(StatusType::DayPart, 2);
        assert!(g.neta_choose_enabled());
    }

    #[test]
    fn series_multiplies_stream_followers() {
        let mut g = Game::new();
        g.status.set(StatusType::Follower, 1000);
        g.status.set(StatusType::DayIndex, 2);
        g.status.set(StatusType::DayPart, 2);
        g.moved = false;
        // обучающий `Haishin_Day0` тоже `Live.SetScenario`: серия = 1, затем утро
        g.stream_started();
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);
        g.day_passing();
        // ночной стрим следующего дня: серия = 2, множитель `RenzokuHaishinCount + 1` = 3
        g.status.set(StatusType::DayPart, 2);
        g.moved = false;
        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 2);
        let before = g.status.get(StatusType::Follower);
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();
        // Zatudan_1 delta 1, база min(log10(1000)*25, 1000/100)=10 → ceil(10 * 3) = 30
        assert_eq!(g.status.get(StatusType::Follower), before + 30);
    }

    #[test]
    fn haishin_end_queues_tweets_and_blocks_shortcuts() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 6);
        g.status.set(StatusType::DayPart, 2);
        g.status.set(StatusType::Follower, 5000);
        g.moved = false;
        g.start_haishin("Zatudan", 2).unwrap();
        g.stream_started();
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();
        // `tweetFromTip`: твиты `Zatudan2` (у `...2_2` есть ура-вариант) ждут `Result`
        assert_eq!(g.tweet_queue.iter().filter(|(id, _)| id == "AfterTweet_Zatudan2_1").count(), 1);
        assert_eq!(g.tweet_queue.iter().filter(|(id, _)| id == "AfterTweet_Zatudan2_2").count(), 2);
        assert_eq!(g.tweet_queue.len(), 3);
        assert_eq!(g.notifications.len(), 1);
        assert!(!g.shortcuts_enabled);
    }

    #[test]
    fn after_tutorial_stream_grants_followers_and_tweet() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 1);
        g.status.set(StatusType::Follower, 1);
        g.status.set(StatusType::Stress, 5);
        g.executing_action = Some("Zatudan_1".into());
        g.after_tutorial_stream(&crate::master::tweet());
        assert!(g.executing_action.is_none(), "`executingAction = CmdType.None`");
        assert_eq!(g.status.get(StatusType::Follower), 1001);
        assert_eq!(g.status.get(StatusType::Stress), 15);
        assert_eq!(g.tweet_queue.first().map(|(id, _)| id.as_str()), Some("Day0_Poketter_001"));
    }

    #[test]
    fn haishin_flow_start_to_end() {
        let mut g = Game::new();
        g.notifications.lang = Some(crate::stream::Lang::En);
        g.status.set(StatusType::Follower, 1000);
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Tension, 90);
        assert_eq!(g.start_haishin("Zatudan", 1), Some(vec!["Action_HaishinStart".to_string()]));
        assert_eq!(g.status.get(StatusType::Tension), 20);
        // `SetShortcutState(false, 0.2f)`: ярлык «Стрим» недоступен, пока не нажмут уведомление времени
        assert!(!g.shortcuts_enabled);
        assert!(!g.neta_choose_enabled());
        // `RenzokuHaishinCount`/`isTodayHaishined` ставит `Live.SetScenario` (окно `Broadcast` открылось)
        assert!(!g.status.is_today_haishined);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 0);
        g.stream_started();
        assert!(g.status.is_today_haishined);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);
        assert!(g.neta.used_alpha.contains(&("Zatudan", 1)));
        assert_eq!(g.start_haishin("Zatudan", 2), None, "второй раз за ход нельзя");
        let tweets = crate::master::tweet();
        let q = g.end_haishin(&tweets, &mut |_| 99).unwrap();
        assert!(q.is_empty());
        // `Action_HaishinEnd.tweetFromTip`: `AfterTweet_Zatudan1` (омотэ + ура) ждёт `Result`
        assert_eq!(
            g.tweet_queue.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
            vec!["AfterTweet_Zatudan1", "AfterTweet_Zatudan1"]
        );
        // Zatudan_1: стресс +20, подписчики растут; время НЕ сдвигается, пока не нажато уведомление
        assert_eq!(g.status.get(StatusType::Stress), 25);
        assert!(g.status.get(StatusType::Follower) > 1000);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert_eq!(g.day_action_history, vec!["Zatudan_1".to_string()]);
        assert_eq!(g.notifications.len(), 1);
        assert_eq!(g.notifications.list()[0].text, "Go to Dusk");
        let id = g.notifications.list()[0].id;
        let click = g.notifications.click(id, &mut g_dummy()).unwrap();
        assert_eq!(click.events, vec!["TimePassing1"]);
        assert!(g.run_time_passing_event(1).is_empty());
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        assert!(!g.moved);
        assert!(g.shortcuts_enabled, "`TimePassing1` включает ярлыки");
    }

    fn g_dummy() -> Game {
        Game::new()
    }

    #[test]
    fn haishin_endings_and_missing_command() {
        let mut g = Game::new();
        assert_eq!(g.start_haishin("Yamihaishin", 5), Some(vec!["Ending_Yami".to_string()]));
        let mut g = Game::new();
        assert_eq!(g.start_haishin("Hnahaisin", 5), Some(vec!["Ending_Av".to_string()]));
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        assert!(g.end_haishin(&tweets, &mut |_| 0).is_err());
        g.flags.alpha = Some("Nope".into());
        assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap_err().contains("Nope_0"));
    }

    fn unread_notification(g: &mut Game) {
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(g, false, "непрочитанное");
        g.notifications = notes;
        assert!(!g.notifications.is_empty());
    }

    fn act(g: &mut Game) {
        // действие + «клик» по уведомлению времени, чтобы можно было действовать снова
        g.moved = false;
        assert_eq!(g.execute_action("Zatudan_1"), Some(ActionResult::Done));
    }

    #[test]
    fn ignoring_notifications_counts_midokumushi_and_angers_ame() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Stress, 10);
        g.status.set(StatusType::Love, 40);
        // чистое действие — без последствий
        act(&mut g);
        assert_eq!(g.midokumushi, 0);
        assert!(g.tweet_queue.is_empty());
        // непрочитанное уведомление → следующее действие считается
        unread_notification(&mut g);
        g.notifications.list(); // JINE-уведомление не TimePassing, команды не блокирует
        g.moved = false;
        g.notifications.clean();
        unread_notification(&mut g);
        act(&mut g);
        assert_eq!(g.midokumushi, 1);
        // Zatudan_1 даёт +20 стресса, плюс злость Аме +4; любовь −5
        assert_eq!(g.status.get(StatusType::Stress), 10 + 20 + 20 + 4 - 0);
        assert_eq!(g.status.get(StatusType::Love), 35);
        assert_eq!(g.tweet_queue, vec![("Tweet_Midokumushi001".to_string(), false)]);
        assert!(g.windows.is_app_open("Result"));
        assert!(g.awaiting_notification(), "время всё ещё идёт через уведомление");
        assert!(!g.flags.now_ending);
        // второй раз → твит 002
        g.notifications.clean();
        unread_notification(&mut g);
        act(&mut g);
        assert_eq!(g.midokumushi, 2);
        assert_eq!(g.tweet_queue.last().unwrap().0, "Tweet_Midokumushi002");
    }

    #[test]
    fn fifth_ignore_is_ending_jine() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.status.set(StatusType::DayPart, 0);
        g.midokumushi = 4;
        unread_notification(&mut g);
        act(&mut g);
        assert_eq!(g.midokumushi, 5);
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Jine"));
        assert_eq!(g.tweet_queue.last().unwrap().0, "Tweet_Midokumushi005");
        assert!(g.notifications.clear_event_queue);
        assert!(!g.awaiting_notification(), "время не идёт: концовка");
        // пока очередь твитов не показана, финальная сцена не наступает
        assert!(!g.finish_jine_ending());
        let shown = g.shoot_all_tweets();
        assert_eq!(shown.len(), 1);
        assert!(g.tweet_queue.is_empty() && g.tweet_history.contains(&"Tweet_Midokumushi005".to_string()));
        assert!(g.finish_jine_ending());
        assert!(g.windows.is_app_open("Webcam") && g.windows.is_app_open("EndingDialog"));
        assert!(!g.windows.get("EndingDialog").unwrap().closeable);
        assert_eq!(g.achievements, vec!["Ending_Jine".to_string()]);
        let sounds = g.windows.take_sounds().len();
        assert!(!g.finish_jine_ending(), "сцена одноразовая");
        assert_eq!(g.windows.take_sounds().len(), 0, "повторного звука/окон нет (было {sounds})");
        // во время концовки новые твиты злости больше не ставятся
        g.midoku_tweet();
        assert!(g.tweet_queue.is_empty());
    }

    #[test]
    fn event_commands_and_haishin_midoku() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.status.set(StatusType::DayPart, 0);
        unread_notification(&mut g);
        assert!(g.execute_event_command("Zatudan_1"));
        assert_eq!(g.midokumushi, 0, "команда события не считается");
        // стрим: флаг ставится в start_haishin, учитывается в end_haishin
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        unread_notification(&mut g);
        g.start_haishin("Zatudan", 1).unwrap();
        assert!(g.this_turn_midoku && g.notifications.is_empty());
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();
        assert_eq!(g.midokumushi, 1);
        // `AfterTweet_Zatudan1` (омотэ + ура) и твит злости за непрочитанное уведомление
        assert_eq!(g.tweet_queue.len(), 3);
        assert_eq!(g.tweet_queue[0].0, "AfterTweet_Zatudan1");
        assert!(!g.this_turn_midoku);
    }

    #[test]
    fn tweet_queue_notifier_and_shoot() {
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        g.notifications.lang = Some(crate::stream::Lang::En);
        g.status.set(StatusType::DayIndex, 3);
        g.add_tweet(&tweets, "Tweet_Midokumushi001");
        assert_eq!(g.tweet_queue.len(), 1);
        assert_eq!(g.notifications.list()[0].text, "1 New Twits");
        g.add_tweet(&tweets, "NoSuchTweet");
        assert_eq!(g.tweet_queue.len(), 1);
        let q = g.shoot_all_tweets();
        assert_eq!(q.len(), 1);
        assert!(g.notifications.is_empty(), "после показа уведомление «новые твиты» убирается");
    }

    #[test]
    fn pass_day_then_day_event() {
        let mut g = Game::new();
        g.pass_day();
        assert_eq!(g.day_event(), DayEvent::Event("Scenario_loop1_day1_day".into()));
        g.pass_day();
        assert_eq!(g.day_event(), DayEvent::Event("Scenario_Yachin".into()));
    }

    #[test]
    fn stress_120_night_ending_queued_and_played_to_end() {
        use crate::ending_script::{Cue, Playback};
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 10);
        g.status.set(StatusType::DayPart, 1);
        g.status.set(StatusType::Stress, 120);
        // даже если максимум ещё 100 (стенд/загрузка), терминальная ветка не теряется
        g.status.set_max(StatusType::Stress, 100);
        g.flags.is_hakkyo = true;
        let q = g.enter_night(&mut |_| 99);
        assert_eq!(q, vec!["Ending_Stressful".to_string()]);
        assert!(crate::uzagarami::is_playable(&q[0]), "концовка не выброшена очередью");
        // `enq` порта отправляет такие имена в `Playback`; сценарий есть и доигрывается.
        let mut p = Playback::start(&q[0]).expect("Ending_Stressful.startEvent");
        let mut cues = vec![];
        for _ in 0..30 {
            if p.finished() { break; }
            if let Some(c) = p.next(&mut g, &mut |_| 0) { cues.push(c); }
        }
        assert!(p.finished());
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Stressful"));
        assert!(g.achievements.iter().any(|a| a == "Ending_Stressful"));
        assert!(cues.iter().any(|c| matches!(c, Cue::Tweet { id, .. } if id == "Ending_Stressful_Tweet001")), "{cues:?}");
        assert!(cues.iter().any(|c| matches!(c, Cue::Window(w) if w == "Poketter")), "{cues:?}");
        assert!(cues.iter().any(|c| matches!(c, Cue::Bgm { id, .. } if id == "BGM_event_kincho")), "{cues:?}");
    }
}
