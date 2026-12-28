use crate::cmd::{self, Cmd};
use crate::events::{self, DayEvent, EventFlags, Neta};
use crate::status::{StatusManager, StatusType};

#[derive(Debug)]
pub struct PendingRest(Cmd);

#[derive(Debug)]
pub struct RestRewards(Cmd);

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
    Done,

    NeedsTimePassConfirm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionStatus {
    Invisible,

    Yada,

    Executable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionBlock {
    Invisible,

    Ending,

    AwaitingTimePass,

    Moved,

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
    hint_followers: Option<(i32, i32)>,

    pub day_action_history: Vec<String>,

    pub events_history: Vec<String>,

    pub tweet_history: Vec<String>,

    pub first_date: Option<String>,

    pub trauma: Option<u32>,
    pub kitune_jien: String,

    pub achievements: Vec<String>,
    pub command_achievements: std::collections::BTreeSet<String>,

    pub windows: crate::windows::Windows,

    pub notifications: crate::notifications::Notifications,

    pub executing_action: Option<String>,

    pub pending_day_notifier: bool,

    pub midokumushi: i32,

    pub this_turn_midoku: bool,

    pub tweet_queue: Vec<(String, bool, i32)>,
    pub(crate) tweet_actions: Vec<Option<String>>,
    pub(crate) tweet_followers: Vec<Option<i32>>,
    pub(crate) tweet_engagement: Vec<Option<crate::poketter::QueuedEngagement>>,
    pub(crate) tweet_rng: Option<u64>,
    pub desktop_history: crate::save::DesktopHistory,

    pub shortcuts_enabled: bool,
    pub commands_enabled: bool,
    pub(crate) rng: u64,
    pub loop_count: i32,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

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
    pub fn wrist_event_pending(&self) -> bool {
        self.flags.is_wrist_cut && self.flags.before_wrist_cut
    }

    pub fn new() -> Self {
        Self {
            status: StatusManager::new(),
            cmds: cmd::load_all(),
            in_night_bonus: false,
            is_gedatsu: false,
            has_angel5: false,
            moved: false,
            flags: EventFlags::default(),

            neta: {
                let mut n = Neta::default();
                n.got_alpha.insert(("Zatudan", 1));
                n
            },
            hint_followers: None,
            day_action_history: vec![],
            events_history: vec![],
            tweet_history: vec![],
            first_date: None,
            trauma: None,
            achievements: vec![],
            command_achievements: Default::default(),
            windows: crate::windows::Windows::new(),
            notifications: crate::notifications::Notifications::new(),
            executing_action: None,
            pending_day_notifier: false,
            midokumushi: 0,
            this_turn_midoku: false,
            tweet_queue: vec![],
            tweet_actions: vec![],
            tweet_followers: vec![],
            tweet_engagement: vec![],
            tweet_rng: None,
            desktop_history: Default::default(),
            shortcuts_enabled: true,
            commands_enabled: true,
            kitune_jien: String::new(),
            rng: 0x9E37_79B9_7F4A_7C15,
            loop_count: 1,
        }
    }

    pub fn execute_action(&mut self, id: &str) -> Option<ActionResult> {
        if self.moved || self.awaiting_notification() || !self.commands_enabled {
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

    pub fn action_fits(&self, id: &str) -> Option<bool> {
        let c = cmd::find(&self.cmds, id)?;
        Some(
            self.in_night_bonus
                || c.parent_act == "Haishin"
                || c.passing_time + self.status.get(StatusType::DayPart) <= 2,
        )
    }

    pub fn action_status(&self, action: &str) -> ActionStatus {
        let part = self.status.get(StatusType::DayPart);
        if (action == "SleepToTwilight" && part > 0) || (action == "SleepToNight" && part > 1) {
            return ActionStatus::Invisible;
        }
        if !self.commands_enabled || self.flags.now_ending || self.moved || self.awaiting_notification() {
            return ActionStatus::Yada;
        }
        ActionStatus::Executable
    }

    pub fn action_block(&self, action: &str) -> Option<ActionBlock> {
        if self.executing_action.is_some() && self.awaiting_notification() {
            return Some(ActionBlock::AwaitingTimePass);
        }
        if !self.commands_enabled {
            return Some(ActionBlock::Invisible);
        }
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

    pub fn blocked_actions(&self) -> Vec<String> {
        crate::master::act_cached()
            .0
            .iter()
            .filter(|r| self.action_status(r.id()) != ActionStatus::Executable)
            .map(|r| r.id().to_string())
            .collect()
    }

    pub fn hidden_actions(&self) -> Vec<String> {
        crate::master::act_cached()
            .0
            .iter()
            .filter(|r| self.action_status(r.id()) == ActionStatus::Invisible)
            .map(|r| r.id().to_string())
            .collect()
    }

    pub fn try_action(&mut self, action: &str) -> Result<ActionResult, ActionBlock> {
        if let Some(b) = self.action_block(action) {
            return Err(b);
        }
        let id = crate::commands::choose_command(action, &self.status, self.status.is_today_gangimari)
            .ok_or(ActionBlock::UnknownCommand)?;
        self.execute_action(&id).ok_or(ActionBlock::Moved)
    }

    pub fn confirm_action(&mut self, id: &str) -> bool {
        if self.moved || self.awaiting_notification() || !self.commands_enabled {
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
        self.begin_command(c, event_command);
        self.finish_command_body(c);
        if self.commit_command(c) {
            self.time_pass();
        }
    }

    pub fn begin_rest(&mut self, id: &str, confirmed: bool, event_command: bool) -> Option<PendingRest> {
        if !id.starts_with("SleepTo") && !crate::goout::returns_home(id) {
            return None;
        }
        self.begin_staged_action(id, confirmed, event_command)
    }

    pub fn begin_staged_action(&mut self, id: &str, confirmed: bool, event_command: bool) -> Option<PendingRest> {
        if !event_command
            && (self.moved
                || self.awaiting_notification()
                || !self.commands_enabled
                || (!confirmed && !self.action_fits(id)?))
        {
            return None;
        }
        let c = cmd::find(&self.cmds, id)?.clone();
        self.begin_command(&c, event_command);
        Some(PendingRest(c))
    }

    pub fn finish_rest_body(&mut self, pending: PendingRest) -> Option<RestRewards> {
        let PendingRest(c) = pending;
        if !self.moved || self.executing_action.as_deref() != Some(c.id.as_str()) {
            return None;
        }
        self.finish_command_body(&c);
        if !self.tweet_queue.is_empty() {
            self.windows.new_window("Result", true);
        }
        Some(RestRewards(c))
    }

    pub fn finish_rest_rewards(&mut self, rewards: RestRewards) -> bool {
        self.apply_staged_rewards(rewards) && self.finish_unread_penalty()
    }

    pub fn apply_staged_rewards(&mut self, rewards: RestRewards) -> bool {
        let RestRewards(c) = rewards;
        if !self.moved || self.executing_action.as_deref() != Some(c.id.as_str()) {
            return false;
        }
        self.apply_command_rewards(&c);
        true
    }

    fn begin_command(&mut self, c: &Cmd, event_command: bool) {
        self.capture_hint_followers();
        self.shortcuts_enabled = false;
        self.commands_enabled = false;
        self.moved = true;
        self.executing_action = Some(c.id.clone());
        if c.id.starts_with("Odekake") && self.first_date.is_none() {
            self.first_date = Some(c.id.clone());
        }
        self.day_action_history.push(c.id.clone());

        self.this_turn_midoku = !self.notifications.is_empty() && !event_command;
        self.notifications.clean();

        self.windows
            .clean_on_command(c.parent_act == "Internet2ch", c.parent_act == "InternetDeai");
    }

    fn apply_command_deltas(&mut self, c: &Cmd) {
        self.status.apply_cmd(c, self.neta.used_alpha.contains(&("Angel", 5)));
    }

    fn commit_command(&mut self, c: &Cmd) -> bool {
        self.apply_command_rewards(c);
        self.finish_unread_penalty()
    }

    fn apply_command_rewards(&mut self, c: &Cmd) {
        self.time_delta(c.passing_time);
        self.status.delta_to_status();
    }

    fn finish_command_body(&mut self, c: &Cmd) {
        if c.id == "OkusuriPsyche" {
            self.flags.psyche_count += 1;
        }

        if crate::commands::sets_gangimari(&c.id) {
            self.status.is_today_gangimari = true;
            let award = match c.id.as_str() {
                "OkusuriPsyche" => "Command_Psyche",
                "OkusuriHappaY4" | "OkusuriHappaY5" => "Command_Weed",
                _ => "Command_OD",
            };
            self.command_achievements.insert(award.into());
        }
        self.time_delta(0);
        self.apply_command_deltas(c);
    }

    pub fn finish_unread_penalty(&mut self) -> bool {
        if std::mem::take(&mut self.this_turn_midoku) {
            self.midokumushi += 1;
            self.midoku_tweet();
            if self.midokumushi >= 5 {
                return false;
            }
        }
        true
    }

    pub fn execute_event_command(&mut self, id: &str) -> bool {
        let Some(c) = cmd::find(&self.cmds, id).cloned() else {
            return false;
        };
        self.execute_confirmed_with(&c, true);
        true
    }

    pub(crate) fn capture_hint_followers(&mut self) {
        let part = self.status.get(StatusType::DayPart);
        if !matches!(self.hint_followers, Some((p, _)) if p == part) {
            self.hint_followers = Some((part, self.status.get(StatusType::Follower)));
        }
    }

    pub fn action_hints(&self) -> Vec<(String, &'static str, i32)> {
        let followers = match self.hint_followers {
            Some((part, count)) if part == self.status.get(StatusType::DayPart) => count,
            _ => self.status.get(StatusType::Follower),
        };
        crate::neta::next_hints(&self.neta, followers)
    }

    pub fn prepare_hinted_chip(&mut self, action: &str) -> bool {
        if !self.action_hints().iter().any(|(a, _, _)| a == action) {
            return false;
        }
        self.windows.new_window("Jine", true);
        self.notifications.on_window_added("Jine");
        true
    }

    pub fn get_hinted_chip(&mut self, action: &str) -> Vec<String> {
        let hints = self.action_hints();
        let Some((_, alpha, level)) = hints.into_iter().find(|(a, _, _)| a == action) else {
            return vec![];
        };
        self.neta.got_alpha.insert((alpha, level));
        vec![
            "SetJineSeparator".into(),
            format!("ChipGet_{alpha}_{level}"),
            "ChipGet_Show".into(),
        ]
    }

    pub fn get_chip(&mut self, alpha: &'static str, level: i32) -> Vec<String> {
        self.neta.got_alpha.insert((alpha, level));
        vec![
            "SetJineSeparator".into(),
            format!("ChipGet_{alpha}_{level}"),
            "ChipGet_Show".into(),
            "BlurWatchingSp".into(),
        ]
    }

    pub fn add_tweet(&mut self, tweets: &crate::master::Table, id: &str) {
        let followers = self.status.get(StatusType::Follower);
        let mut rng = self.tweet_rng.unwrap_or(self.rng);
        let engagement = crate::poketter::QueuedEngagement::capture(tweets, id, followers, &mut |n| {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((rng >> 33) as u32) % n.max(1)
        });
        if engagement.is_some() {
            self.tweet_rng = Some(rng);
        }
        for omote in crate::tweetfetch::valid_variants(tweets, id) {
            let day = crate::poketter::publication_day(id, self.status.get(StatusType::DayIndex));
            self.tweet_actions.resize(self.tweet_queue.len(), None);
            self.tweet_followers.resize(self.tweet_queue.len(), None);
            self.tweet_engagement.resize(self.tweet_queue.len(), None);
            self.tweet_queue.push((id.to_string(), omote, day));
            self.tweet_actions
                .push(Some(self.executing_action.clone().unwrap_or_else(|| "None".into())));
            self.tweet_followers.push(Some(self.status.get(StatusType::Follower)));
            self.tweet_engagement.push(
                engagement
                    .as_ref()
                    .map(|e| if omote { e.clone() } else { Default::default() }),
            );
            let len = self.tweet_queue.len();
            let mut notes = std::mem::take(&mut self.notifications);
            let lang = notes.lang.unwrap_or(crate::stream::Lang::Jp);
            notes.on_tweet_queued_lang(self, len, crate::master::system_text_cached(), lang);
            self.notifications = notes;
        }
    }

    pub fn shoot_all_tweets(&mut self) -> Vec<(String, bool, i32)> {
        self.shoot_all_tweets_with_actions()
            .into_iter()
            .map(|(id, public, day, _)| (id, public, day))
            .collect()
    }

    pub fn queued_tweet_action(&self, index: usize) -> Option<&str> {
        self.tweet_queue.get(index)?;
        self.tweet_actions.get(index).and_then(|action| action.as_deref())
    }

    pub fn queued_tweet_followers(&self, index: usize) -> Option<i32> {
        self.tweet_queue.get(index)?;
        self.tweet_followers.get(index).copied().flatten()
    }

    pub fn queued_tweet_engagement(&self, index: usize) -> Option<&crate::poketter::QueuedEngagement> {
        self.tweet_queue.get(index)?;
        self.tweet_engagement.get(index).and_then(Option::as_ref)
    }

    pub fn remove_queued_tweet(&mut self, index: usize) -> (String, bool, i32) {
        let tweet = self.tweet_queue.remove(index);
        if self.tweet_queue.is_empty() {
            self.notifications.cancel_poketter_retry();
        }
        if index < self.tweet_actions.len() {
            self.tweet_actions.remove(index);
        }
        if index < self.tweet_followers.len() {
            self.tweet_followers.remove(index);
        }
        if index < self.tweet_engagement.len() {
            self.tweet_engagement.remove(index);
        }
        tweet
    }

    pub fn publish_queued_tweet(&mut self, index: usize) {
        let (id, _, _) = self.remove_queued_tweet(index);
        if !self.tweet_history.contains(&id) {
            self.tweet_history.push(id);
        }
        self.notifications.on_tweet_queue_removed();
    }

    pub fn shoot_all_tweets_with_actions(&mut self) -> Vec<(String, bool, i32, Option<String>)> {
        self.shoot_all_tweets_with_metadata()
            .into_iter()
            .map(|(id, public, day, action, _)| (id, public, day, action))
            .collect()
    }

    pub fn shoot_all_tweets_with_metadata(&mut self) -> Vec<(String, bool, i32, Option<String>, Option<i32>)> {
        self.shoot_all_tweets_with_engagement()
            .into_iter()
            .map(|(id, public, day, action, followers, _)| (id, public, day, action, followers))
            .collect()
    }

    pub fn shoot_all_tweets_with_engagement(&mut self) -> Vec<crate::poketter::QueuedPublication> {
        self.notifications.cancel_poketter_retry();
        let q = std::mem::take(&mut self.tweet_queue);
        let actions = std::mem::take(&mut self.tweet_actions);
        let followers = std::mem::take(&mut self.tweet_followers);
        let engagement = std::mem::take(&mut self.tweet_engagement);
        for (id, _, _) in &q {
            if !self.tweet_history.contains(id) {
                self.tweet_history.push(id.clone());
            }
        }
        self.notifications.on_tweet_queue_removed();
        q.into_iter()
            .enumerate()
            .map(|(index, (id, public, day))| {
                (
                    id,
                    public,
                    day,
                    actions.get(index).cloned().flatten(),
                    followers.get(index).copied().flatten(),
                    engagement.get(index).cloned().flatten(),
                )
            })
            .collect()
    }

    pub fn midoku_tweet(&mut self) {
        if self.flags.now_ending || self.flags.now_ending_name.is_some() {
            return;
        }
        self.status.update(StatusType::Stress, 4);
        self.status.update(StatusType::Love, -5);
        let n = if (2..=5).contains(&self.midokumushi) {
            self.midokumushi
        } else {
            1
        };
        let tweets = crate::master::tweet();
        self.add_tweet(&tweets, &format!("Tweet_Midokumushi{n:03}"));
        self.windows.new_window("Result", true);
        if n == 5 {
            self.notifications.clear_event_queue = true;
            self.flags.now_ending = true;
            self.flags.now_ending_name = Some("Jine".into());
        }
    }

    pub fn finish_jine_ending(&mut self) -> bool {
        if self.flags.now_ending_name.as_deref() != Some("Jine") || !self.tweet_queue.is_empty() {
            return false;
        }
        if self.achievements.iter().any(|a| a == "Ending_Jine") {
            return false;
        }
        self.windows.new_window("Webcam", true);
        self.achievements.push("Ending_Jine".into());
        self.windows.new_window("EndingDialog", true);
        self.windows.uncloseable("EndingDialog");
        true
    }

    pub fn finish_action_turn(&mut self) {
        self.time_pass();
        if self.awaiting_notification() {
            self.moved = false;
        }
    }

    pub fn time_pass(&mut self) {
        if self.flags.now_ending {
            return;
        }
        let Some(id) = self.executing_action.clone() else {
            return;
        };
        let pass = cmd::find(&self.cmds, &id).map(|c| c.passing_time).unwrap_or(1);
        let part = self.status.get(StatusType::DayPart);
        let lang = self.notifications.lang.unwrap_or(crate::stream::Lang::Jp);
        self.notifications
            .add_time_passing_lang(pass, part, crate::master::system_text_cached(), lang);
    }

    pub fn awaiting_notification(&self) -> bool {
        use crate::notifications::Kind;
        self.notifications
            .list()
            .iter()
            .any(|n| matches!(n.kind, Kind::TimePassing(_) | Kind::DayPassing | Kind::Maturo))
    }

    pub fn run_time_passing_event(&mut self, n: i32) -> Vec<String> {
        self.windows.clean_on_command(false, false);
        self.executing_action = None;

        self.shortcuts_enabled = true;
        self.commands_enabled = true;
        self.advance_event_time(n)
    }

    pub fn time_delta(&mut self, pass: i32) {
        self.status.day_part_delta = pass;
        self.status.day_part_remaining_ms = 0;
    }

    pub fn tick_time_delta(&mut self, elapsed_ms: u64) {
        self.notifications.tick_poketter(elapsed_ms);
        if self.status.day_part_remaining_ms > 0 {
            self.status.day_part_remaining_ms = self.status.day_part_remaining_ms.saturating_sub(elapsed_ms);
            if self.status.day_part_remaining_ms == 0 {
                self.status.day_part_delta = 0;
            }
        }
    }

    pub fn advance_event_time(&mut self, n: i32) -> Vec<String> {
        let mut rng = self.rng;
        let out = self.time_passing(n, &mut |k| {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((rng >> 33) as u32) % k.max(1)
        });
        self.rng = rng;
        out
    }

    pub fn day_notifier_tick(&mut self, queue_empty: bool, tweets_empty: bool) {
        if tweets_empty && self.flags.now_ending_name.as_deref() == Some("Jine") {
            self.finish_jine_ending();
        }
        if self.pending_day_notifier && queue_empty && tweets_empty {
            self.pending_day_notifier = false;
            if !self.flags.now_ending && !self.in_night_bonus {
                let lang = self.notifications.lang.unwrap_or(crate::stream::Lang::Jp);
                self.notifications
                    .add_day_passing_lang(crate::master::system_text_cached(), lang);
            }
        }
    }

    pub fn pass_day(&mut self) {
        self.status.delta_to_status();
        self.day_passing();
        self.moved = false;
    }

    pub fn day_event(&mut self) -> DayEvent {
        self.flags.is_gedatsu = self.is_gedatsu;
        events::fetch_day_event(&mut self.flags, &self.status, &self.neta)
    }

    pub fn command_tweet(
        &mut self,
        tweets: &crate::master::Table,
        action_id: &str,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Option<String> {
        let acts = crate::tweetfetch::action_tweets();
        let part = self.status.get(StatusType::DayPart);
        let id = crate::tweetfetch::command_tweet(tweets, &acts, action_id, part, &self.tweet_history, roll)?
            .id()
            .to_string();
        self.tweet_history.push(id.clone());
        Some(id)
    }

    pub fn love_tweet(
        &mut self,
        tweets: &crate::master::Table,
        action_id: &str,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Option<String> {
        let acts = crate::tweetfetch::action_tweets();
        let counter = self.status.get(StatusType::MadeLoveCounter);
        let part = self.status.get(StatusType::DayPart);
        let id = crate::tweetfetch::counter_tweet(tweets, &acts, action_id, counter, part, &self.tweet_history, roll)?
            .id()
            .to_string();
        self.tweet_history.push(id.clone());
        Some(id)
    }

    pub fn pick_uzagarami(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> String {
        let id = crate::uzagarami::pick(&self.status, &self.day_action_history, &self.events_history, roll);
        self.events_history.push(id.clone());
        id
    }

    pub fn enter_night(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        self.enter_night_with_history(0, roll)
    }

    pub fn enter_night_with_history(
        &mut self,
        mita_end_distinct: usize,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Vec<String> {
        self.status.set(StatusType::DayPart, 2);
        self.flags.is_gedatsu = self.is_gedatsu;
        let mut ctx = events::NightCtx {
            mita_end_distinct,
            roll,
        };
        let raw = events::fetch_night_event(&mut self.flags, &mut self.status, &mut ctx);
        if raw.first().is_some_and(|id| id == "Ending_Meta") {
            self.flags.now_ending_name = Some("Meta".into());
        }
        raw.iter()
            .filter_map(|name| self.resolve_jine_event(name, roll))
            .collect()
    }

    pub fn morning_dialog(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> Option<String> {
        self.resolve_jine_event(events::fetch_dialog(&self.status), roll)
    }

    pub fn afternoon_dialog(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> Option<String> {
        let name = events::fetch_uzagarami(&self.flags, &self.status)?;
        self.resolve_jine_event(name, roll)
    }

    fn resolve_jine_event(&mut self, name: &str, roll: &mut dyn FnMut(u32) -> u32) -> Option<String> {
        let name = match name {
            "Event_Uzagarami_Kaiwa" => self.pick_uzagarami(roll),
            "Event_Uzagarami_Dokuhaku" => {
                let id = crate::uzagarami::pick_dokuhaku(&self.events_history, roll);
                self.events_history.push(id.clone());
                id
            }
            _ => name.to_owned(),
        };
        crate::uzagarami::is_playable(&name).then_some(name)
    }

    pub fn roll(&mut self, n: u32) -> u32 {
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng >> 33) as u32) % n.max(1)
    }

    pub fn pick_trauma(&mut self) -> u32 {
        let t = self.roll(5) + 1;
        self.trauma = Some(t);
        t
    }

    pub fn time_passing(&mut self, pass: i32, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        self.moved = false;
        let max = self.status.get_max(StatusType::DayPart);
        let part = self.status.get(StatusType::DayPart);
        if part + pass > max - 1 {
            self.status.set(StatusType::DayPart, max + 1);
            self.capture_hint_followers();
            let events = self.next_morning(roll);
            self.time_delta(0);
            events
        } else {
            self.status.set(StatusType::DayPart, part + pass);
            self.capture_hint_followers();
            self.status.day_part_remaining_ms = 1800;
            vec![]
        }
    }

    pub fn next_morning(&mut self, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
        self.moved = false;
        self.shortcuts_enabled = false;
        self.kitune_jien.clear();
        self.status.is_today_gangimari = false;
        if !self.status.is_today_haishined {
            self.status.set(StatusType::RenzokuHaishinCount, 0);
        }
        self.status.is_today_haishined = false;
        self.status.set(StatusType::SnsZizenKokutiBonus, 0);
        let mut queue: Vec<String> = vec![];
        if self.flags.kyuusi_count > 0 {
            self.flags.kyuusi_count -= 1;
            if self.flags.kyuusi_count == 0 {
                queue.push("Event_hukkatu".into());
            }
        }
        let had_event = if self.in_night_bonus {
            self.in_night_bonus = false;
            false
        } else {
            let (ev, q) = crate::scenario::fetch_scenario_event(&mut self.flags, &self.status, &self.neta, roll);
            queue.extend(q);
            ev
        };

        if had_event {
            self.pending_day_notifier = true;
        } else {
            queue.push("DayPassing".into());
        }
        queue
    }

    pub fn day_passing(&mut self) {
        self.moved = false;
        self.status.set(StatusType::DayPart, 0);
        self.hint_followers = None;
        self.capture_hint_followers();
        let d = self.status.get(StatusType::DayIndex);
        self.status.set(StatusType::DayIndex, d + 1);
        self.shortcuts_enabled = true;
    }

    pub fn start_haishin(&mut self, alpha: &'static str, level: i32) -> Option<Vec<String>> {
        if self.moved || !self.commands_enabled {
            return None;
        }
        self.moved = true;
        self.flags.alpha = Some(alpha.to_string());
        self.flags.alpha_level = level;
        self.neta.used_alpha.insert((alpha, level));

        if alpha == "Angel" && level == 5 {
            self.has_angel5 = true;
        }
        match (alpha, level) {
            ("Hnahaisin", 5) => return Some(vec!["Ending_Av".into()]),
            ("Yamihaishin", 5) => return Some(vec!["Ending_Yami".into()]),
            _ => {}
        }
        self.this_turn_midoku = !self.notifications.is_empty();
        self.notifications.clean();
        self.status.set(StatusType::Tension, 20);

        self.shortcuts_enabled = false;
        Some(vec!["Action_HaishinStart".into()])
    }

    pub fn stream_started(&mut self) {
        self.status.is_today_haishined = true;
        self.status.update(StatusType::RenzokuHaishinCount, 1);
    }

    pub fn neta_choose_enabled(&self) -> bool {
        self.shortcuts_enabled && self.flags.kyuusi_count <= 0 && self.status.get(StatusType::DayPart) == 2
    }

    pub fn after_tutorial_stream(&mut self, tweets: &crate::master::Table) {
        self.executing_action = None;
        self.add_tweet(tweets, "Day0_Poketter_001");
        self.status.update(StatusType::Follower, 1000);
        self.status.update(StatusType::Stress, 10);
        self.status.delta_to_status();
    }

    pub fn end_haishin(
        &mut self,
        tweets: &crate::master::Table,
        roll: &mut dyn FnMut(u32) -> u32,
    ) -> Result<Vec<String>, String> {
        let _ = roll;
        if self.begin_haishin_end(tweets)? {
            self.midoku_tweet();
        }
        self.status.delta_to_status();
        self.finish_haishin_rewards();
        Ok(vec![])
    }

    pub fn finish_haishin_rewards(&mut self) {
        self.time_pass();
        self.moved = false;
    }

    pub fn haishin_clean(&mut self) -> bool {
        self.windows.close_app("Broadcast");
        self.moved = false;
        if !std::mem::take(&mut self.this_turn_midoku) {
            return false;
        }
        self.midokumushi += 1;
        !self.flags.now_ending && self.flags.now_ending_name.is_none()
    }

    pub fn begin_haishin_end(&mut self, tweets: &crate::master::Table) -> Result<bool, String> {
        let command = self.haishin_command()?;
        let pending_penalty = self.haishin_clean();
        self.apply_haishin_rewards(tweets, command);
        Ok(pending_penalty)
    }

    fn haishin_command(&self) -> Result<(String, i32, Cmd), String> {
        let (alpha, level) = match (self.flags.alpha.clone(), self.flags.alpha_level) {
            (Some(a), l) => (a, l),
            _ => return Err("нет выбранного типа стрима".into()),
        };
        let id = format!("{alpha}_{level}");
        let c = cmd::find(&self.cmds, &id)
            .ok_or_else(|| format!("нет команды {id}"))?
            .clone();
        Ok((alpha, level, c))
    }

    pub fn dispatch_haishin_rewards(&mut self, tweets: &crate::master::Table) -> Result<(), String> {
        let command = self.haishin_command()?;
        self.apply_haishin_rewards(tweets, command);
        Ok(())
    }

    fn apply_haishin_rewards(&mut self, tweets: &crate::master::Table, (alpha, level, c): (String, i32, Cmd)) {
        let id = c.id.clone();
        for s in &mut self.status.statuses {
            s.todays_delta = 0;
        }

        self.executing_action = Some(id.clone());
        self.apply_command_deltas(&c);
        self.time_delta(c.passing_time);

        for tid in after_tweets(&alpha, level) {
            self.add_tweet(tweets, tid);
        }
        self.day_action_history.push(id);
        self.moved = true;
    }

    pub fn choose_ending(&self) -> Ending {
        let followers = self.status.get(StatusType::Follower);
        let love = self.status.get(StatusType::Love);
        let yami = self.status.get(StatusType::Yami);

        let angel5 = self.neta.used_alpha.contains(&("Angel", 5));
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
mod ending_matrix;

#[cfg(test)]
mod stat_modifiers;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_lock_blocks_player_commands_and_streams_until_restored() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.commands_enabled = false;
        for action in ["EntameGame", "SleepToTwilight", "Haishin"] {
            assert_eq!(g.action_status(action), ActionStatus::Yada);
            assert_eq!(g.try_action(action), Err(ActionBlock::Invisible));
        }
        assert_eq!(g.execute_action("EntameGame"), None);
        assert!(!g.confirm_action("EntameGame"));
        assert_eq!(g.start_haishin("Zatudan", 1), None);
        assert!(!g.moved);
        g.advance_event_time(1);
        assert!(!g.commands_enabled);
        g.commands_enabled = true;
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Executable);
    }

    #[test]
    fn command_lock_does_not_block_scripted_event_commands() {
        let mut g = Game::new();
        g.commands_enabled = false;
        assert!(g.execute_event_command("PlayMakeLove"));
        assert_eq!(g.executing_action.as_deref(), Some("PlayMakeLove"));
    }

    #[test]
    fn event_time_delta_is_deferred_and_overwrites() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.moved = true;
        g.shortcuts_enabled = false;
        g.time_delta(1);
        g.time_delta(2);
        g.status.delta_to_status();
        g.tick_time_delta(2000);
        assert_eq!(g.status.day_part_delta, 2);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert_eq!(g.status.todays_delta(StatusType::DayPart), 0);
        assert!(g.moved);
        assert!(!g.shortcuts_enabled);
    }

    #[test]
    fn event_time_advances_without_command_cleanup() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.executing_action = Some("test".into());
        g.shortcuts_enabled = false;
        g.kitune_jien = "custom text".into();
        g.time_delta(2);
        assert!(g.advance_event_time(1).is_empty());
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        g.tick_time_delta(1799);
        assert_eq!(g.status.day_part_delta, 2);
        g.tick_time_delta(1);
        assert_eq!(g.status.day_part_delta, 0);
        assert_eq!(g.status.todays_delta(StatusType::DayPart), 0);
        assert_eq!(g.executing_action.as_deref(), Some("test"));
        assert!(!g.shortcuts_enabled);
        assert_eq!(g.kitune_jien, "custom text");
        g.advance_event_time(2);
        assert!(g.kitune_jien.is_empty());
    }

    #[test]
    fn kitune_jien_save_roundtrip_and_legacy_default() {
        let mut g = Game::new();
        g.kitune_jien = "custom text".into();
        let save = crate::save::SaveData::capture(&g);
        assert_eq!(save.restore().unwrap().kitune_jien, "custom text");
        let mut value = serde_json::to_value(save).unwrap();
        value.as_object_mut().unwrap().remove("kitune_jien");
        let legacy: crate::save::SaveData = serde_json::from_value(value).unwrap();
        assert!(legacy.restore().unwrap().kitune_jien.is_empty());
    }

    #[test]
    fn pinojien_custom_body_and_history_survive_save_and_morning() {
        let mut g = Game::new();
        let body = "  あめ custom <3  ";
        g.kitune_jien = body.into();
        g.desktop_history.jine = vec![(false, body.into()), (true, body.into())];
        let mut restored = crate::save::SaveData::capture(&g).restore().unwrap();
        assert_eq!(restored.kitune_jien, body);
        assert_eq!(restored.desktop_history.jine, g.desktop_history.jine);
        restored.status.set(StatusType::DayPart, 2);
        restored.advance_event_time(1);
        assert!(restored.kitune_jien.is_empty());
        assert_eq!(restored.desktop_history.jine, g.desktop_history.jine);
    }

    fn game_with(f: i32, love: i32, yami: i32) -> Game {
        let mut g = Game::new();
        g.status.set(StatusType::Follower, f);
        g.status.set(StatusType::Love, love);
        g.status.set(StatusType::Yami, yami);
        g
    }

    #[test]
    fn night_history_unlocks_extra_megaten_roll() {
        for count in [15, 16] {
            let mut g = Game::new();
            g.status.set(StatusType::DayIndex, 10);
            g.status.set(StatusType::Yami, g.status.get_max(StatusType::Yami));
            let events = g.enter_night_with_history(count, &mut |range| if range == 20 { 6 } else { 0 });
            assert_eq!(events.iter().any(|event| event == "Ending_Megaten"), count == 16);
        }
    }

    #[test]
    fn night_load_with_max_love_queues_sukisuki_and_blocks_stream() {
        let mut g = game_with(1000, 100, 50);
        g.status.set(StatusType::DayIndex, 24);
        g.status.set(StatusType::DayPart, 2);
        let mut never = |_n: u32| 99u32;
        assert_eq!(g.enter_night(&mut never), vec!["Ending_Sukisuki".to_string()]);
        let mut p = crate::ending_script::Playback::start("Ending_Sukisuki").unwrap();
        assert!(p.next(&mut g, &mut never).is_some());
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Sukisuki"));
        assert_eq!(g.action_status("Haishin"), ActionStatus::Yada);
        assert_eq!(g.try_action("Haishin"), Err(ActionBlock::Ending));
    }

    #[test]
    fn poketter_crossing_threshold_keeps_previous_hint_until_time_advances() {
        for (followers, alpha, level) in [
            (9_999, "Gamejikkyou", 3),
            (99_999, "Zatudan", 4),
            (249_999, "Zatudan", 5),
        ] {
            let mut g = game_with(followers, 50, 0);
            g.status.set(StatusType::DayPart, 0);
            for l in 1..level {
                g.neta.got_alpha.insert((alpha, l));
                g.neta.used_alpha.insert((alpha, l));
            }
            let action = "InternetPoketter";
            let id = crate::commands::choose_command(action, &g.status, false).unwrap();
            assert_eq!(g.execute_action(&id), Some(ActionResult::Done));
            assert!(g.status.get(StatusType::Follower) > followers);
            assert_eq!(g.get_hinted_chip(action)[1], "ChipGet_Imbouron_1");
            assert!(!g.neta.got_alpha.contains(&(alpha, level)));
            assert!(g.get_hinted_chip(action).is_empty());
            g.run_time_passing_event(1);
            assert_eq!(g.get_hinted_chip(action)[1], format!("ChipGet_{alpha}_{level}"));
        }
    }

    #[test]
    fn hinted_chip_requires_a_matching_hint() {
        let mut g = Game::new();

        let before = g.neta.got_alpha.clone();
        assert!(g.get_hinted_chip("Haishin").is_empty());
        assert_eq!(g.neta.got_alpha, before, "без подсказки ничего не выдаётся");

        let ev = g.get_hinted_chip("InternetPoketter");
        assert_eq!(ev.first().map(String::as_str), Some("SetJineSeparator"));
        assert!(g.neta.got_alpha.contains(&("Imbouron", 1)), "{ev:?}");

        assert!(g.get_hinted_chip("InternetPoketter").is_empty());
    }

    #[test]
    fn scenario_chip_queues_blur_watching_randomize() {
        let mut g = Game::new();
        let ev = g.get_chip("Angel", 1);
        assert_eq!(
            ev,
            vec!["SetJineSeparator", "ChipGet_Angel_1", "ChipGet_Show", "BlurWatchingSp"]
        );
        assert!(g.neta.got_alpha.contains(&("Angel", 1)));

        g.status.set(StatusType::Follower, 10_000);
        g.status.set(StatusType::DayIndex, 8);
        assert_eq!(g.day_event(), crate::events::DayEvent::Dialog);
    }

    #[test]
    fn used_chip_moves_hint_to_next_level() {
        let mut g = Game::new();
        g.start_haishin("Zatudan", 1);
        let hints = crate::neta::next_hints(&g.neta, g.status.get(StatusType::Follower));
        assert!(
            !hints.iter().any(|(_, a, l)| *a == "Zatudan" && *l == 1),
            "использованная не предлагается: {hints:?}"
        );
        assert!(
            hints
                .iter()
                .any(|(act, a, l)| *a == "Zatudan" && *l == 2 && act == "Internet2ch"),
            "{hints:?}"
        );
    }

    #[test]
    fn internet_deai_grants_asmr_five() {
        let mut g = Game::new();
        g.status.set(StatusType::Follower, 500_000);
        for l in 1..=4 {
            g.neta.got_alpha.insert(("ASMR", l));
            g.neta.used_alpha.insert(("ASMR", l));
        }
        let hints = crate::neta::next_hints(&g.neta, g.status.get(StatusType::Follower));
        assert!(
            hints
                .iter()
                .any(|(act, a, l)| act == "InternetDeai" && *a == "ASMR" && *l == 5),
            "{hints:?}"
        );
        let ev = g.get_hinted_chip("InternetDeai");
        assert!(ev.iter().any(|e| e == "ChipGet_ASMR_5"), "{ev:?}");
        assert!(g.neta.got_alpha.contains(&("ASMR", 5)));

        assert!(!crate::neta::next_hints(&g.neta, g.status.get(StatusType::Follower))
            .iter()
            .any(|(_, a, l)| *a == "ASMR" && *l == 5));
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
        assert_eq!(g.choose_ending(), Ending::Happy);
        g.neta.used_alpha.insert(("Angel", 5));
        assert_eq!(g.choose_ending(), Ending::Grand);
        g.is_gedatsu = true;
        assert_eq!(g.choose_ending(), Ending::Kyouso);

        let mut g = game_with(1_000_000, 80, 80);
        g.neta.used_alpha.insert(("Angel", 5));
        assert!(!g.has_angel5);
        assert_eq!(g.choose_ending(), Ending::Grand);
    }

    #[test]
    fn ending_thresholds_fall_through_in_order() {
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

        let ids = crate::dialogue::scenario_ids();
        assert_eq!(
            ids.get("EndingSeparator").map(Vec::as_slice),
            Some(&["Jine_Label_BeforeEnd".to_string()][..])
        );
        let lines = crate::master::line();
        assert_eq!(
            lines.find("Jine_Label_BeforeEnd").map(|r| r.str("Speaker")),
            Some("separator")
        );
    }

    #[test]
    fn angel5_stream_unlocks_grand_ending() {
        let mut g = Game::new();
        assert_eq!(
            g.start_haishin("Angel", 5).as_deref(),
            Some(&["Action_HaishinStart".to_string()][..])
        );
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
        assert_eq!(
            g.love_tweet(&t, "PlayKimeLove", &mut |_| 0).as_deref(),
            Some("Tweet151")
        );
        g.status.set(StatusType::MadeLoveCounter, 5);
        assert_eq!(
            g.love_tweet(&t, "PlayKimeLove", &mut |_| 0).as_deref(),
            Some("Tweet156")
        );

        g.status.set(StatusType::MadeLoveCounter, 6);
        assert!(g.love_tweet(&t, "PlayKimeLove", &mut |_| 0).is_none());
    }

    #[test]
    fn psyche_survives_reload_and_opens_meta_on_fifth_use() {
        let mut g = Game::new();
        for day in 2..=6 {
            g.status.set(StatusType::DayIndex, day);
            assert!(g.execute_event_command("OkusuriPsyche"));
            g = crate::save::SaveData::capture(&g).restore().unwrap();
            assert_eq!(g.flags.psyche_count, day - 1);
            assert_eq!(g.enter_night(&mut |_| 0).iter().any(|e| e == "Ending_Meta"), day == 6);
        }
    }

    #[test]
    fn nade_action_holds_stats_and_time_until_three_pats() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Stress, 50);
        g.status.set(StatusType::Love, 20);
        let (stress, favor) = (g.status.get(StatusType::Stress), g.status.get(StatusType::Love));
        let body = g.begin_staged_action("PlayIchatukuKizu", false, false).unwrap();
        assert!(!g.commands_enabled && !g.shortcuts_enabled);
        assert!(g.moved, "`NadeNade` уже занял ход");
        assert_eq!(g.executing_action.as_deref(), Some("PlayIchatukuKizu"));

        assert_eq!(
            g.status.get(StatusType::Stress),
            stress,
            "статы до конца `NadeNade` не меняются"
        );
        assert_eq!(g.status.get(StatusType::Love), favor);
        assert!(!g.awaiting_notification(), "время ещё не пошло");
        let rewards = g.finish_rest_body(body).unwrap();
        assert_eq!(g.status.get(StatusType::Stress), stress);
        assert_eq!(g.status.get(StatusType::Love), favor);
        assert!(g.finish_rest_rewards(rewards));
        assert!(!g.awaiting_notification());
        g.finish_action_turn();
        assert!(!g.moved);

        assert_eq!(g.status.get(StatusType::Stress), 40);
        assert_eq!(g.status.get(StatusType::Love), 26);
        assert!(g.awaiting_notification(), "после поглаживаний время идёт");
    }

    #[test]
    fn action_closes_work_windows_but_keeps_webcam() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        for app in ["Asobu", "Webcam", "Poketter", "TaskManager"] {
            g.windows.new_window(app, false);
        }
        assert_eq!(g.execute_action("EntameGame"), Some(ActionResult::Done));
        assert!(g.windows.is_app_open("Webcam"), "веб-камера остаётся");
        assert!(g.windows.is_app_open("TaskManager"));
        assert!(!g.windows.is_app_open("Asobu"), "рабочее окно закрыто");
        assert!(!g.windows.is_app_open("Poketter"));
    }

    #[test]
    fn command_achievements_follow_committed_rewards_and_night_event() {
        let mut settings = crate::settings::Settings::default();
        for (id, award) in [
            ("OkusuriDaypassOverdoseY1", "Command_OD"),
            ("OkusuriPuronOverdoseY2", "Command_OD"),
            ("OkusuriHiPuronOverdoseY3", "Command_OD"),
            ("OkusuriHappaY4", "Command_Weed"),
            ("OkusuriHappaY5", "Command_Weed"),
            ("OkusuriPsyche", "Command_Psyche"),
        ] {
            let mut g = Game::new();
            let action = g.begin_staged_action(id, true, true).unwrap();
            assert!(g.command_achievements.is_empty());
            assert!(!g.status.is_today_gangimari);
            assert_eq!(g.flags.psyche_count, 0);
            let rewards = g.finish_rest_body(action).unwrap();
            assert!(g.command_achievements.contains(award));
            assert!(g.status.is_today_gangimari);
            let expected = if id == "OkusuriPsyche" { 1 } else { 0 };
            assert_eq!(g.flags.psyche_count, expected);
            assert!(g.apply_staged_rewards(rewards));
            assert_eq!(g.flags.psyche_count, expected);
            let restored = crate::save::SaveData::capture(&g).restore().unwrap();
            assert_eq!(restored.command_achievements.len(), 1);
            assert!(restored.command_achievements.contains(award));
            settings.record_commands(&restored.command_achievements);
            assert!(!settings.record_commands(&restored.command_achievements));
        }
        let mut g = Game::new();
        assert!(g.execute_event_command("OkusuriDaypassModerate"));
        assert!(g.command_achievements.is_empty());
        let mut runner = crate::runner::Runner::new();
        runner.enqueue("Status_Stress1_Night");
        runner.start_next_pc(&mut g).unwrap();
        assert!(g.command_achievements.contains("Command_Wrist"));
        assert!(settings.record_commands(&g.command_achievements));
        let path = std::env::temp_dir().join(format!("needy-commands-{}.json", std::process::id()));
        settings.save(&path).unwrap();
        let loaded = crate::settings::Settings::load(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(loaded.command_achievements.len(), 4);
        assert_eq!(loaded.distinct_seen(), 0);
    }

    #[test]
    fn overdose_sets_today_gangimari_for_ginga() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        assert!(!g.status.is_today_gangimari);
        assert_eq!(g.execute_action("OkusuriDaypassOverdoseY1"), Some(ActionResult::Done));
        assert!(
            g.status.is_today_gangimari,
            "передоз открывает `Ginga` (`Odekake.Awake`)"
        );

        assert!(!crate::goout::ginga_visible(
            g.status.is_today_gangimari,
            g.neta.used_alpha.contains(&("Kaidan", 5))
        ));
        g.neta.used_alpha.insert(("Kaidan", 5));
        assert!(crate::goout::ginga_visible(
            g.status.is_today_gangimari,
            g.neta.used_alpha.contains(&("Kaidan", 5))
        ));

        g.day_passing();
        g.next_morning(&mut |_| 0);
        assert!(!g.status.is_today_gangimari);
    }

    #[test]
    fn time_pass_dialog_only_confirm_changes_state() {
        let mut g = Game::new();
        let cmd = g
            .cmds
            .iter()
            .find(|c| c.parent_act != "Haishin" && c.passing_time >= 1)
            .unwrap()
            .id
            .clone();
        let part = g.status.get(StatusType::DayPart);
        assert_eq!(g.execute_action(&cmd), Some(ActionResult::NeedsTimePassConfirm));
        assert!(!g.moved, "до OK ход не занят");
        assert!(!g.awaiting_notification(), "уведомления «дальше» ещё нет");
        assert_eq!(g.day_action_history.len(), 0);
        assert_eq!(g.status.get(StatusType::DayPart), part);

        assert!(!g.moved && g.executing_action.is_none());
        assert_eq!(g.status.get(StatusType::DayPart), part);

        assert!(g.confirm_action(&cmd));
        assert!(g.moved);
        assert_eq!(g.executing_action.as_deref(), Some(cmd.as_str()));
        assert_eq!(g.day_action_history, vec![cmd]);
        assert!(g.awaiting_notification());

        assert_eq!(g.status.get(StatusType::DayPart), part);
    }

    #[test]
    fn action_time_rule_and_day_pass() {
        let mut g = Game::new();

        let non_haishin = g
            .cmds
            .iter()
            .find(|c| c.parent_act != "Haishin" && c.passing_time >= 1)
            .unwrap()
            .id
            .clone();
        assert_eq!(g.execute_action(&non_haishin), Some(ActionResult::NeedsTimePassConfirm));
        assert!(!g.moved);

        assert_eq!(g.execute_action("Zatudan_1"), Some(ActionResult::Done));
        assert!(g.moved);
        assert_eq!(g.execute_action("Zatudan_1"), None);
        let day = g.status.get(StatusType::DayIndex);
        g.pass_day();
        assert_eq!(g.status.get(StatusType::DayIndex), day + 1);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert!(g.status.get(StatusType::Stress) > 5);
        assert!(!g.moved);
    }

    #[test]
    fn command_lock_keeps_expired_sleep_actions_invisible() {
        use ActionStatus::{Invisible, Yada};
        let mut g = Game::new();
        g.commands_enabled = false;
        for (part, twilight, night) in [(0, Yada, Yada), (1, Invisible, Yada), (2, Invisible, Invisible)] {
            g.status.set(StatusType::DayPart, part);
            let hidden = g.hidden_actions();
            for (action, expected) in [
                ("SleepToTwilight", twilight),
                ("SleepToNight", night),
                ("SleepToTomorrow", Yada),
            ] {
                assert_eq!(g.action_status(action), expected, "{action} at part {part}");
                assert_eq!(hidden.iter().any(|id| id == action), expected == Invisible);
            }
        }
    }

    #[test]
    fn action_status_reports_invisible_and_yada_instead_of_silence() {
        let mut g = Game::new();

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

        g.status.set(StatusType::DayPart, 0);
        assert_eq!(g.try_action("EntameGame"), Ok(ActionResult::Done));
        assert!(g.moved && g.awaiting_notification());
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Yada);
        assert_eq!(g.action_block("EntameGame"), Some(ActionBlock::AwaitingTimePass));
        assert_eq!(g.try_action("EntameGame"), Err(ActionBlock::AwaitingTimePass));
        assert!(g.blocked_actions().contains(&"EntameGame".to_string()));

        let id = g.notifications.list()[0].id;
        let mut notes = std::mem::take(&mut g.notifications);
        notes.click(id, &mut g).unwrap();
        g.notifications = notes;
        g.run_time_passing_event(1);
        assert!(!g.moved && !g.awaiting_notification());
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Executable);

        assert_eq!(g.hidden_actions(), vec!["SleepToTwilight".to_string()]);
        assert!(!g.blocked_actions().contains(&"EntameGame".to_string()));

        g.flags.now_ending = true;
        assert_eq!(g.action_status("EntameGame"), ActionStatus::Yada);
        assert_eq!(g.action_block("EntameGame"), Some(ActionBlock::Ending));
        g.flags.now_ending = false;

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
        g.pass_day();
        let q = g.enter_night(&mut |_| 0);
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        assert_eq!(
            q,
            vec!["LineWeekDay003".to_string(), "Scenario_loop1_day1_night".to_string()]
        );
        assert_eq!(g.events_history, vec!["LineWeekDay003".to_string()]);
        let lines = crate::dialogue::load_lines();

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
        assert_eq!(seen.len(), 18);
        assert_eq!(g.tweet_history.len(), 18);
        assert!(g.command_tweet(&tweets, "Zatudan_1", &mut |_| 0).is_none());
    }

    #[test]
    fn overnight_recovery_without_scenario_queues_day_passing_immediately() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 12);
        g.status.set(StatusType::DayPart, 2);
        g.flags.kyuusi_count = 1;
        assert_eq!(g.run_time_passing_event(1), ["Event_hukkatu", "DayPassing"]);
        assert!(!g.pending_day_notifier);
        assert!(!g.shortcuts_enabled);
        g.pass_day();
        assert!(g.shortcuts_enabled);
    }

    #[test]
    fn time_passing_advances_part_then_morning() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        assert!(g.time_passing(1, &mut |_| 99).is_empty());
        assert_eq!(g.status.get(StatusType::DayPart), 1);

        g.status.set(StatusType::DayIndex, 12);
        g.status.set(StatusType::RenzokuHaishinCount, 3);
        g.time_delta(2);
        let q = g.time_passing(2, &mut |_| 99);
        assert_eq!(g.status.day_part_delta, 0);
        assert_eq!(g.status.get(StatusType::DayPart), 4);
        assert_eq!(q, vec!["DayPassing".to_string()]);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 0);
        g.day_passing();
        assert_eq!(g.status.get(StatusType::DayIndex), 13);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
    }

    #[test]
    fn staged_sleep_waits_for_body_rewards_and_time_pass() {
        use StatusType::*;
        for (id, part, pass, stress, yami) in [
            ("SleepToTwilight1", 0, 1, 3, 1),
            ("SleepToNight2", 0, 2, 9, 2),
            ("SleepToNight1", 1, 1, 3, 1),
            ("SleepToTomorrow3", 0, 3, 18, 4),
            ("SleepToTomorrow2", 1, 2, 9, 2),
            ("SleepToTomorrow1", 2, 1, 6, 2),
        ] {
            let mut g = Game::new();
            g.status.set(DayPart, part);
            g.status.set(Stress, 40);
            if part + pass > 2 {
                assert!(g.begin_rest(id, false, false).is_none());
                assert!(!g.moved);
            }
            let pending = g.begin_rest(id, true, false).unwrap();
            assert!(!g.shortcuts_enabled && !g.commands_enabled);
            assert!(g.begin_rest(id, true, false).is_none());
            assert_eq!(g.status.todays_delta(Stress), 0);
            let rewards = g.finish_rest_body(pending).unwrap();
            assert_eq!(g.status.todays_delta(Stress), -stress);
            assert_eq!(g.status.get(Stress), 40);
            assert_eq!(g.status.day_part_delta, 0);
            assert!(g.finish_rest_rewards(rewards));
            assert_eq!(g.status.get(Stress), 40 - stress);
            assert_eq!(g.status.get(Yami), 15 - yami);
            assert_eq!(g.status.day_part_delta, pass);
            assert!(!g.awaiting_notification());
            g.time_pass();
            assert!(g.awaiting_notification());
            assert_eq!(g.status.get(DayPart), part);
        }
    }

    #[test]
    fn staged_result_clears_previous_time_display_before_publication() {
        use StatusType::*;
        let mut g = Game::new();
        g.status.set(DayPart, 0);
        g.time_delta(1);
        g.advance_event_time(1);
        let body = g.begin_rest("OdekakeAkihabara", true, false).unwrap();
        assert_eq!(g.status.day_part_delta, 1);
        g.add_tweet(&crate::master::tweet(), "Event_Hometown_Tweet001");
        let rewards = g.finish_rest_body(body).unwrap();
        assert!(!g.tweet_queue.is_empty());
        assert_eq!(g.status.day_part_delta, 0);
        assert_eq!(g.status.day_part_remaining_ms, 0);
        g.shoot_all_tweets();
        assert!(g.finish_rest_rewards(rewards));
        assert_eq!(g.status.day_part_delta, 2);
        assert_eq!(g.status.get(DayPart), 1);
    }

    #[test]
    fn staged_trip_applies_unread_penalty_after_return_and_clamping() {
        use StatusType::*;
        let mut g = Game::new();
        g.status.set(Stress, 3);
        g.status.set(Love, 98);
        unread_notification(&mut g);
        let pending = g.begin_rest("OdekakeAkihabara", true, false).unwrap();
        assert_eq!(g.first_date.as_deref(), Some("OdekakeAkihabara"));
        assert_eq!(g.midokumushi, 0);
        g.add_tweet(&crate::master::tweet(), "Event_Hometown_Tweet001");
        let rewards = g.finish_rest_body(pending).unwrap();
        let posts = g.shoot_all_tweets();
        assert!(!posts.is_empty());
        assert!(posts.iter().all(|(id, _, _)| id == "Event_Hometown_Tweet001"));
        assert_eq!(g.status.get(Stress), 3);
        assert!(g.finish_rest_rewards(rewards));
        assert_eq!(g.midokumushi, 1);
        assert_eq!((g.status.get(Stress), g.status.get(Love)), (4, 95));
        assert_eq!(g.status.day_part_delta, 2);
        assert!(!g.awaiting_notification());
    }

    #[test]
    fn sleep_commands_advance_day_part_or_morning() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 10);
        g.status.set(StatusType::DayPart, 0);
        assert_eq!(g.execute_action("SleepToTwilight1"), Some(ActionResult::Done));
        assert_eq!(g.status.day_part_delta, 1);
        assert_eq!(g.status.get(StatusType::DayPart), 0, "время сдвигает `TimePassing`");
        g.run_time_passing_event(1);
        assert_eq!(g.status.get(StatusType::DayPart), 1);
        g.notifications.clean();

        g.moved = false;
        assert_eq!(g.execute_action("SleepToNight1"), Some(ActionResult::Done));
        g.run_time_passing_event(1);
        assert_eq!(g.status.get(StatusType::DayPart), 2);
        g.notifications.clean();

        g.moved = false;
        g.in_night_bonus = true;
        assert_eq!(g.execute_action("SleepToTomorrow1"), Some(ActionResult::Done));
        let day = g.status.get(StatusType::DayIndex);
        let q = g.run_time_passing_event(1);
        assert_eq!(g.status.get(StatusType::DayPart), 4, "`maxValue + 1` до `DayPassing`");
        assert_eq!(q, vec!["DayPassing".to_string()]);
        g.day_passing();
        assert_eq!(
            (g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart)),
            (day + 1, 0)
        );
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

        assert_eq!(q, vec!["Scenario_Yachin_Aseri".to_string()]);
        assert!(g.pending_day_notifier);
        g.day_notifier_tick(false, true);
        assert!(g.notifications.is_empty(), "очередь ещё не пуста");
        g.day_notifier_tick(true, true);
        assert_eq!(g.notifications.len(), 1);
        assert!(!g.pending_day_notifier);

        g.in_night_bonus = true;
        assert_eq!(g.next_morning(&mut |_| 99), vec!["DayPassing".to_string()]);
        assert!(!g.in_night_bonus);

        g.flags.now_ending = true;
        let q = g.next_morning(&mut |_| 99);
        assert!(!q.iter().any(|e| e == "DayPassing"));
        assert_eq!(q, vec!["Scenario_Yachin_Aseri".to_string()]);
    }

    #[test]
    fn neta_choose_opens_only_at_night() {
        let mut g = Game::new();

        assert!(g.neta.got_alpha.contains(&("Zatudan", 1)));
        g.status.set(StatusType::DayPart, 0);
        assert!(!g.neta_choose_enabled());
        g.status.set(StatusType::DayPart, 1);
        assert!(!g.neta_choose_enabled());
        g.status.set(StatusType::DayPart, 2);
        assert!(g.neta_choose_enabled(), "ночью ярлык «はいしん» доступен");

        g.flags.kyuusi_count = 2;
        assert!(!g.neta_choose_enabled());
        g.flags.kyuusi_count = 0;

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

        assert_eq!(AFTER_TWEETS.len(), 61);
        let mut seen = std::collections::HashSet::new();
        for (alpha, level, ids) in AFTER_TWEETS {
            assert!(seen.insert((*alpha, *level)), "дубль {alpha}_{level}");
            assert!(!ids.is_empty());
            for id in *ids {
                assert!(all.find(id).is_some(), "нет твита {id} в Tweet-таблице");
                assert!(
                    !crate::tweetfetch::valid_variants(&all, id).is_empty(),
                    "{id} невалиден"
                );
            }
        }
        assert_eq!(after_tweets("Zatudan", 1), vec!["AfterTweet_Zatudan1"]);
        assert_eq!(
            after_tweets("Zatudan", 2),
            vec!["AfterTweet_Zatudan2_1", "AfterTweet_Zatudan2_2"]
        );
        assert_eq!(
            after_tweets("Otakutalk", 3),
            vec!["AfterTweet_Otakutalk3_1", "AfterTweet_Otakutalk3_2"]
        );
        assert_eq!(
            after_tweets("Hnahaisin", 1),
            vec!["AfterTweet_Hnahaisin1_1", "AfterTweet_Hnahaisin1_2"]
        );
        assert!(after_tweets("Hnahaisin", 5).is_empty(), "уровень 5 ведёт в `Ending_Av`");
        assert!(
            after_tweets("Yamihaishin", 5).is_empty(),
            "уровень 5 ведёт в `Ending_Yami`"
        );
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

        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);
        assert_eq!(g.start_haishin("Zatudan", 2), None, "второй стрим за ход нельзя");
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();
        assert!(!g.neta_choose_enabled(), "после стрима ярлык ждёт `TimePassing`");

        g.time_passing(1, &mut |_| 99);
        assert_eq!(g.status.get(StatusType::DayPart), 4);
        g.day_passing();
        assert_eq!(g.status.get(StatusType::DayIndex), 4);
        assert_eq!(g.status.get(StatusType::DayPart), 0);
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);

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

        g.stream_started();
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 1);
        g.day_passing();

        g.status.set(StatusType::DayPart, 2);
        g.moved = false;
        g.start_haishin("Zatudan", 1).unwrap();
        g.stream_started();
        assert_eq!(g.status.get(StatusType::RenzokuHaishinCount), 2);
        let before = g.status.get(StatusType::Follower);
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();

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

        assert_eq!(
            g.tweet_queue
                .iter()
                .filter(|(id, _, _)| id == "AfterTweet_Zatudan2_1")
                .count(),
            1
        );
        assert_eq!(
            g.tweet_queue
                .iter()
                .filter(|(id, _, _)| id == "AfterTweet_Zatudan2_2")
                .count(),
            2
        );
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
        assert_eq!(
            g.tweet_queue.first().map(|(id, _, _)| id.as_str()),
            Some("Day0_Poketter_001")
        );
    }

    #[test]
    fn new_day_releases_previous_turn_lock() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 17);
        g.moved = true;
        g.day_passing();
        assert_eq!(g.status.get(StatusType::DayIndex), 18);
        assert_eq!(g.action_block("InternetYoutube"), None);
    }

    #[test]
    fn haishin_flow_start_to_end() {
        let mut g = Game::new();
        g.notifications.lang = Some(crate::stream::Lang::En);
        g.status.set(StatusType::Follower, 1000);
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Tension, 90);
        assert_eq!(
            g.start_haishin("Zatudan", 1),
            Some(vec!["Action_HaishinStart".to_string()])
        );
        assert_eq!(g.status.get(StatusType::Tension), 20);

        assert!(!g.shortcuts_enabled);
        assert!(!g.neta_choose_enabled());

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

        assert_eq!(
            g.tweet_queue.iter().map(|(id, _, _)| id.as_str()).collect::<Vec<_>>(),
            vec!["AfterTweet_Zatudan1", "AfterTweet_Zatudan1"]
        );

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
        g.commands_enabled = true;
        g.moved = false;
        assert_eq!(g.execute_action("Zatudan_1"), Some(ActionResult::Done));
    }

    #[test]
    fn staged_unread_penalty_only_fires_once_after_rewards() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.status.set(StatusType::DayPart, 0);
        unread_notification(&mut g);
        let pending = g.begin_staged_action("InternetYoutube", false, false).unwrap();
        assert!(g.notifications.is_empty());
        let rewards = g.finish_rest_body(pending).unwrap();
        assert!(g.apply_staged_rewards(rewards));
        assert_eq!(g.midokumushi, 0);
        assert!(!g.awaiting_notification());
        let stress = g.status.get(StatusType::Stress);
        let love = g.status.get(StatusType::Love);
        assert!(g.finish_unread_penalty());
        assert!(g.finish_unread_penalty());
        assert_eq!(g.midokumushi, 1);
        assert_eq!(g.status.get(StatusType::Stress), stress + 4);
        assert_eq!(g.status.get(StatusType::Love), love - 5);
        assert_eq!(g.tweet_queue.len(), 1);
    }

    #[test]
    fn ignoring_notifications_counts_midokumushi_and_angers_ame() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.status.set(StatusType::DayPart, 0);
        g.status.set(StatusType::Stress, 10);
        g.status.set(StatusType::Love, 40);

        act(&mut g);
        assert_eq!(g.midokumushi, 0);
        assert!(g.tweet_queue.is_empty());

        unread_notification(&mut g);
        g.notifications.list();
        g.moved = false;
        g.notifications.clean();
        unread_notification(&mut g);
        act(&mut g);
        assert_eq!(g.midokumushi, 1);

        assert_eq!(g.status.get(StatusType::Stress), 10 + 20 + 20 + 4 - 0);
        assert_eq!(g.status.get(StatusType::Love), 35);
        assert_eq!(
            g.tweet_queue,
            vec![(
                "Tweet_Midokumushi001".to_string(),
                false,
                g.status.get(StatusType::DayIndex)
            )]
        );
        assert!(g.windows.is_app_open("Result"));
        assert!(g.awaiting_notification(), "время всё ещё идёт через уведомление");
        assert!(!g.flags.now_ending);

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
        assert_eq!(
            g.windows.take_sounds().len(),
            0,
            "повторного звука/окон нет (было {sounds})"
        );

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

        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        unread_notification(&mut g);
        g.start_haishin("Zatudan", 1).unwrap();
        assert!(g.this_turn_midoku && g.notifications.is_empty());
        g.end_haishin(&crate::master::tweet(), &mut |_| 0).unwrap();
        assert_eq!(g.midokumushi, 1);

        assert_eq!(g.tweet_queue.len(), 3);
        assert_eq!(g.tweet_queue[0].0, "AfterTweet_Zatudan1");
        assert!(!g.this_turn_midoku);
    }

    #[test]
    fn poketter_retry_keeps_first_deadline_and_expires_with_queue() {
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        g.add_tweet(&tweets, "Tweet_Midokumushi001");
        g.tick_time_delta(800);
        g.add_tweet(&tweets, "Tweet_Midokumushi002");
        g.tick_time_delta(399);
        assert!(!g.notifications.take_poketter_retry());
        g.tick_time_delta(1);
        assert!(g.notifications.take_poketter_retry());
        assert!(!g.notifications.take_poketter_retry());
        g.shoot_all_tweets();
        for single in [true, false] {
            g.add_tweet(&tweets, "Tweet_Midokumushi001");
            if single {
                g.publish_queued_tweet(0);
            } else {
                g.shoot_all_tweets();
            }
            g.tick_time_delta(1500);
            assert!(!g.notifications.take_poketter_retry());
        }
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
        assert!(
            g.notifications.is_empty(),
            "после показа уведомление «новые твиты» убирается"
        );
    }

    #[test]
    fn queued_tweet_followers_capture_each_batch_and_survive_removal() {
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        g.tweet_queue.push(("Tweet009".into(), true, 2));
        g.status.set(StatusType::Follower, 9_999);
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        g.status.set(StatusType::Follower, 100_000);
        g.add_tweet(&tweets, "Tweet_Midokumushi001");
        assert_eq!(
            (0..5).map(|i| g.queued_tweet_followers(i)).collect::<Vec<_>>(),
            [None, Some(9_999), Some(9_999), Some(100_000), None]
        );
        g.remove_queued_tweet(1);
        g.status.set(StatusType::Follower, 500_000);
        let posts = g.shoot_all_tweets_with_metadata();
        assert_eq!(
            posts.iter().map(|post| post.4).collect::<Vec<_>>(),
            [None, Some(9_999), Some(100_000)]
        );
        assert!(g.tweet_followers.is_empty());
        assert_eq!(g.queued_tweet_followers(0), None);
        for drain in 0..2 {
            g.add_tweet(&tweets, "Tweet_Midokumushi001");
            if drain == 0 {
                g.shoot_all_tweets();
            } else {
                g.shoot_all_tweets_with_actions();
            }
            assert!(g.tweet_followers.is_empty());
        }
        g.add_tweet(&tweets, "None");
        assert!(g.tweet_followers.is_empty());
    }

    #[test]
    fn queued_tweet_actions_capture_creation_for_both_accounts_and_idle() {
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 4);
        g.executing_action = Some("EntameGame".into());
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        assert_eq!(g.tweet_queue.len(), 2);
        assert_ne!(g.tweet_queue[0].1, g.tweet_queue[1].1);
        g.executing_action = None;
        g.add_tweet(&tweets, "AfterTweet_Zatudan2_2");
        g.executing_action = Some("SleepToTomorrow".into());
        g.status.set(StatusType::DayIndex, 5);
        let posts = g.shoot_all_tweets_with_actions();
        assert_eq!(
            posts.iter().map(|post| post.3.as_deref()).collect::<Vec<_>>(),
            [Some("EntameGame"), Some("EntameGame"), Some("None"), Some("None")]
        );
        assert!(posts.iter().all(|post| post.2 == 4));
        let mut timeline = crate::poketter::Timeline::default();
        for (id, public, day, action) in posts {
            assert!(timeline.post_on(
                (day, action.as_deref().unwrap()),
                &tweets,
                &crate::master::krep(),
                &id,
                &[],
                public,
                crate::stream::Lang::Jp,
                100,
                &mut |_| 0
            ));
        }
        assert_eq!(
            timeline.tweets.iter().map(|post| post.cmd.as_str()).collect::<Vec<_>>(),
            ["", "", "EntameGame", "EntameGame"]
        );
        assert!(g.tweet_actions.is_empty());
        assert_eq!(g.tweet_history, ["AfterTweet_Zatudan2_2"]);
    }

    #[test]
    fn queued_tweet_actions_stay_aligned_when_a_post_is_removed() {
        let tweets = crate::master::tweet();
        let mut g = Game::new();
        g.tweet_queue.push(("Tweet009".into(), true, 2));
        g.executing_action = Some("EntameGame".into());
        g.add_tweet(&tweets, "Tweet_Midokumushi001");
        g.executing_action = None;
        g.add_tweet(&tweets, "Tweet_Midokumushi002");
        assert_eq!(g.queued_tweet_action(0), None);
        assert_eq!(g.queued_tweet_action(1), Some("EntameGame"));
        assert_eq!(g.remove_queued_tweet(0).0, "Tweet009");
        assert_eq!(g.queued_tweet_action(0), Some("EntameGame"));
        assert_eq!(g.remove_queued_tweet(0).0, "Tweet_Midokumushi001");
        assert_eq!(g.queued_tweet_action(0), Some("None"));
        assert_eq!(g.queued_tweet_action(1), None);
        g.shoot_all_tweets();
        assert!(g.tweet_actions.is_empty());
        g.add_tweet(&tweets, "None");
        assert!(g.tweet_actions.is_empty());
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

        g.status.set_max(StatusType::Stress, 100);
        g.flags.is_hakkyo = true;
        assert_eq!(g.enter_night(&mut |_| 99), vec!["Status_Stress2_Night"]);
        assert_eq!(g.status.get_max(StatusType::Stress), 120);
        g.status.set(StatusType::DayIndex, 11);
        let q = g.enter_night(&mut |_| 99);
        assert_eq!(q, vec!["Ending_Stressful".to_string()]);
        assert!(crate::uzagarami::is_playable(&q[0]), "концовка не выброшена очередью");

        let mut p = Playback::start(&q[0]).expect("Ending_Stressful.startEvent");
        let mut cues = vec![];
        for _ in 0..30 {
            if p.finished() {
                break;
            }
            if let Some(c) = p.next(&mut g, &mut |_| 0) {
                cues.push(c);
            }
        }
        assert!(p.finished());
        assert_eq!(g.flags.now_ending_name.as_deref(), Some("Stressful"));
        assert!(g.achievements.iter().any(|a| a == "Ending_Stressful"));
        assert!(
            cues.iter()
                .any(|c| matches!(c, Cue::Tweet { id, .. } if id == "Ending_Stressful_Tweet001")),
            "{cues:?}"
        );
        assert!(
            cues.iter().any(|c| matches!(c, Cue::Window(w) if w == "Poketter")),
            "{cues:?}"
        );
        assert!(
            cues.iter()
                .any(|c| matches!(c, Cue::Bgm { id, .. } if id == "BGM_event_kincho")),
            "{cues:?}"
        );
    }
}
