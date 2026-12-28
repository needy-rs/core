use crate::game::Game;
use crate::master::Table;
use crate::scene::{layout_slots, Layout, Rect, SpriteRef};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Maturo,

    TimePassing(i32),

    DayPassing,

    App(String),

    Poketter,
    Uraura,
}

#[derive(Debug, Clone)]
pub struct Notification {
    window_epoch: u64,
    pub id: u32,
    pub kind: Kind,

    pub app: String,

    pub icon: Option<SpriteRef>,
    pub text: String,

    pub born: std::time::Instant,
}

impl Notification {
    fn is_current(&self, windows: &crate::windows::Windows) -> bool {
        !matches!(self.kind, Kind::App(_) | Kind::Poketter) || !windows.added_since(&self.app, self.window_epoch)
    }

    pub fn animation(&self, age: f32) -> (f32, [f32; 4]) {
        let ease = crate::postfx::Ease::OutQuad;
        let offset = (320.0 * (1.0 - ease.eval((age / 0.1).clamp(0.0, 1.0)))).round_ties_even();
        let mut plate = [1.0; 4];
        if matches!(self.kind, Kind::Maturo | Kind::TimePassing(_) | Kind::DayPassing) {
            let phase = (age % 0.4) / 0.2;
            let pulse = ease.eval(1.0 - (phase - 1.0).abs());
            plate = [249.0, 227.0, 254.0, 255.0].map(|c| 1.0 + (c / 255.0 - 1.0) * pulse);
        }
        (offset, plate)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Click {
    pub events: Vec<String>,

    pub shoot_tweets: bool,

    pub clear_event_queue: bool,

    pub stop_bgm: bool,
}

#[derive(Debug, Default)]
pub struct Notifications {
    list: Vec<Notification>,
    next_id: u32,
    poketter_retries_ms: Vec<u64>,

    pub sounds: Vec<&'static str>,

    pub clear_event_queue: bool,

    pub lang: Option<crate::stream::Lang>,
}

fn daypart_icon(n: i32) -> &'static str {
    match n {
        1 => "Daypart1",
        2 => "Daypart2",
        3 => "Daypart3",
        _ => "Daypart0",
    }
}

fn dest_text_lang(dest: i32, sys: &Table, lang: crate::stream::Lang) -> String {
    let id = match dest {
        1 => "System_GO_Daypart1",
        2 => "System_GO_Daypart2",
        _ => "System_GO_NextDay",
    };
    sys.find(id)
        .map(|r| crate::stream::body(r, lang).to_string())
        .unwrap_or_default()
}

fn maturo_label(lang: crate::stream::Lang) -> &'static str {
    match lang {
        crate::stream::Lang::Jp => "そして……",
        crate::stream::Lang::Cn => "然后",
        _ => "...",
    }
}

fn preview_text(text: String) -> String {
    if text.contains('\r') {
        text.replace('\r', "\n")
    } else {
        text
    }
}

fn tweet_label(sys: &Table, lang: crate::stream::Lang, count: usize) -> String {
    sys.find("New_Tweet_Button")
        .map(|r| crate::stream::body(r, lang).replace('X', &count.to_string()))
        .unwrap_or_default()
}

fn sprite(png: &str, rect: [f32; 4]) -> SpriteRef {
    SpriteRef {
        png: png.into(),
        rect: Some(rect),
        border: [0.0; 4],
        pivot: [0.5, 0.5],
        ppu: 1.0,
    }
}

pub fn app_icon(app: &str) -> Option<SpriteRef> {
    match app {
        "Jine" => Some(sprite(
            "icon_desktop_jine2_0.png",
            [0.076120496, 0.076120496, 63.847755, 63.847755],
        )),
        "Poketter" | "Uratter" => Some(sprite(
            "icon_desktop_twitter_0.png",
            [2.0761204, 4.0761204, 61.847755, 55.847755],
        )),
        "Daypart0" => Some(sprite("icon_watch_noon_0.png", [0.0, 0.0, 20.0, 20.0])),
        "Daypart1" => Some(sprite("icon_watch_evening_0.png", [0.0, 0.0, 20.0, 20.0])),
        "Daypart2" | "Daypart3" => Some(sprite("icon_watch_night_0.png", [0.0, 0.0, 20.0, 20.0])),
        "None" => Some(sprite("CommentIcon_0.png", [0.0, 0.0, 20.0, 20.0])),
        "NetaChoose" => Some(sprite("windowbase_icon.png", [0.0, 0.0, 20.0, 20.0])),
        _ => None,
    }
}

pub const TEXTURES: [&str; 8] = [
    "tuuti.png",
    "icon_desktop_jine2_0.png",
    "icon_desktop_twitter_0.png",
    "icon_watch_noon_0.png",
    "icon_watch_evening_0.png",
    "icon_watch_night_0.png",
    "CommentIcon_0.png",
    "windowbase_icon.png",
];

pub fn slot_rects(count: usize) -> Vec<Rect> {
    desktop_slots(count, 0.0)
}

pub fn desktop_slots(count: usize, extra: f32) -> Vec<Rect> {
    let parent = Rect {
        x: 242.0 - extra,
        y: 60.0,
        w: 1436.0 + extra * 2.0,
        h: 1020.0,
    };
    let layout = Layout {
        vertical: true,
        pad: [0.0, 16.0, 0.0, 0.0],
        spacing: 8.0,
        align: 8,
        control_w: false,
        control_h: false,
        expand_w: false,
        expand_h: false,
    };
    layout_slots(&layout, parent, &vec![[320.0, 52.0]; count])
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct SavedNotification {
    id: u32,
    kind: Kind,
    app: String,
    text: String,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct SavedNotifications {
    list: Vec<SavedNotification>,
    next_id: u32,
    clear_event_queue: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    poketter_retry_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    later_poketter_retries_ms: Vec<u64>,
}

impl SavedNotifications {
    pub(crate) fn restore(&self) -> Notifications {
        let born = std::time::Instant::now();
        Notifications {
            list: self
                .list
                .iter()
                .map(|n| Notification {
                    window_epoch: 0,
                    id: n.id,
                    kind: n.kind.clone(),
                    app: n.app.clone(),
                    icon: app_icon(&n.app),
                    text: preview_text(n.text.clone()),
                    born,
                })
                .collect(),
            next_id: self.next_id,
            clear_event_queue: self.clear_event_queue,
            poketter_retries_ms: match self.poketter_retry_ms {
                Some(first) => std::iter::once(first)
                    .chain(self.later_poketter_retries_ms.iter().copied())
                    .collect(),
                None => Vec::new(),
            },
            ..Notifications::default()
        }
    }
}

impl Notifications {
    pub fn localize_restored(&mut self, lang: crate::stream::Lang, queued: usize) {
        self.lang = Some(lang);
        let sys = crate::master::system_text_cached();
        for n in &mut self.list {
            let label = match n.kind {
                Kind::TimePassing(_) => {
                    let dest = match n.app.as_str() {
                        "Daypart1" => 1,
                        "Daypart2" => 2,
                        _ => 3,
                    };
                    dest_text_lang(dest, sys, lang)
                }
                Kind::DayPassing => dest_text_lang(3, sys, lang),
                Kind::Maturo => maturo_label(lang).into(),
                Kind::Poketter if queued > 0 => tweet_label(sys, lang, queued),
                _ => continue,
            };
            if !label.is_empty() {
                n.text = preview_text(label);
            }
        }
    }

    pub(crate) fn capture(&self, windows: &crate::windows::Windows) -> SavedNotifications {
        SavedNotifications {
            list: self
                .list
                .iter()
                .filter(|n| n.is_current(windows))
                .map(|n| SavedNotification {
                    id: n.id,
                    kind: n.kind.clone(),
                    app: n.app.clone(),
                    text: n.text.clone(),
                })
                .collect(),
            next_id: self.next_id,
            clear_event_queue: self.clear_event_queue,
            poketter_retry_ms: self.poketter_retries_ms.first().copied(),
            later_poketter_retries_ms: self.poketter_retries_ms.iter().skip(1).copied().collect(),
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> &[Notification] {
        &self.list
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn push(&mut self, kind: Kind, app: &str, text: String) -> u32 {
        let text = preview_text(text);
        self.next_id += 1;
        self.list.push(Notification {
            window_epoch: 0,
            id: self.next_id,
            kind,
            app: app.into(),
            icon: app_icon(app),
            text,
            born: std::time::Instant::now(),
        });
        self.next_id
    }

    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    pub fn take_time_passing(&mut self) -> bool {
        let before = self.list.len();
        self.list.retain(|n| !matches!(n.kind, Kind::TimePassing(_)));
        before != self.list.len()
    }

    pub fn add_maturo(&mut self, en: bool) {
        self.add_maturo_lang(if en {
            crate::stream::Lang::En
        } else {
            crate::stream::Lang::Jp
        });
    }

    pub fn add_maturo_lang(&mut self, lang: crate::stream::Lang) {
        self.sounds.push("SE_piyo");
        self.push(Kind::Maturo, "Daypart3", maturo_label(lang).into());
    }

    pub fn add_time_passing(&mut self, time: i32, day_part: i32, sys: &Table, en: bool) {
        self.add_time_passing_lang(
            time,
            day_part,
            sys,
            if en {
                crate::stream::Lang::En
            } else {
                crate::stream::Lang::Jp
            },
        );
    }

    pub fn add_time_passing_lang(&mut self, time: i32, day_part: i32, sys: &Table, lang: crate::stream::Lang) {
        self.sounds.push("SE_piyo");
        let dest = time + day_part;
        self.push(
            Kind::TimePassing(time),
            daypart_icon(dest),
            dest_text_lang(dest, sys, lang),
        );
        self.clear_event_queue = true;
    }

    pub fn add_day_passing(&mut self, sys: &Table, en: bool) {
        self.add_day_passing_lang(
            sys,
            if en {
                crate::stream::Lang::En
            } else {
                crate::stream::Lang::Jp
            },
        );
    }

    pub fn add_day_passing_lang(&mut self, sys: &Table, lang: crate::stream::Lang) {
        self.sounds.push("SE_piyo");
        self.push(Kind::DayPassing, "Daypart0", dest_text_lang(3, sys, lang));
        self.clear_event_queue = true;
    }

    pub fn add_uraura(&mut self, text: &str) {
        self.sounds.push("SE_piyo");
        self.push(Kind::Uraura, "None", text.into());
    }

    pub fn clean(&mut self) {
        self.list.clear();
    }

    fn add_app(&mut self, app: &str, text: String) -> u32 {
        self.push(Kind::App(app.into()), app, text)
    }

    pub fn on_jine_message(&mut self, g: &mut Game, from_player_or_separator: bool, text: &str) {
        if from_player_or_separator {
            self.sync_windows(&g.windows);
            return;
        }
        self.sounds.push("SE_jine_recieve");
        if !g.windows.is_app_open("Jine") {
            self.add_app("Jine", text.to_string());
            self.list.last_mut().unwrap().window_epoch = g.windows.events;
        }
        g.windows.touched("Jine");
        self.sync_windows(&g.windows);
    }

    pub fn on_tweet_queued(&mut self, g: &mut Game, queue_len: usize, sys: &Table, en: bool) -> bool {
        let lang = if en {
            crate::stream::Lang::En
        } else {
            crate::stream::Lang::Jp
        };
        self.on_tweet_queued_lang(g, queue_len, sys, lang)
    }

    pub fn on_tweet_queued_lang(
        &mut self,
        g: &mut Game,
        queue_len: usize,
        sys: &Table,
        lang: crate::stream::Lang,
    ) -> bool {
        let ending_blocks = matches!(g.flags.now_ending_name.as_deref(), Some("Yarisute") | Some("Av"));
        if g.executing_action.is_some() || ending_blocks || g.status.get(crate::status::StatusType::DayIndex) == 1 {
            self.sync_windows(&g.windows);
            return false;
        }
        if !g.windows.is_app_open("Poketter") || !g.windows.is_app_open("Result") {
            self.sync_windows(&g.windows);
            let text = tweet_label(sys, lang, queue_len);

            if let Some(n) = self.list.iter_mut().find(|n| n.kind == Kind::Poketter) {
                n.text = preview_text(text);
            } else {
                self.push(Kind::Poketter, "Poketter", text);
                self.list.last_mut().unwrap().window_epoch = g.windows.events;
            }
            false
        } else {
            g.windows.touched("Poketter");
            self.sync_windows(&g.windows);
            if self.poketter_retries_ms.last() != Some(&1200) {
                self.poketter_retries_ms.push(1200);
            }
            true
        }
    }

    pub(crate) fn tick_poketter(&mut self, elapsed_ms: u64) {
        for remaining in &mut self.poketter_retries_ms {
            *remaining = remaining.saturating_sub(elapsed_ms);
        }
    }

    pub fn take_poketter_retry(&mut self) -> bool {
        if self.poketter_retries_ms.first() != Some(&0) {
            return false;
        }
        self.poketter_retries_ms.retain(|&remaining| remaining != 0);
        true
    }

    pub(crate) fn cancel_poketter_retry(&mut self) {
        self.poketter_retries_ms.clear();
    }

    pub fn on_tweet_queue_removed(&mut self) {
        self.list.retain(|n| n.kind != Kind::Poketter);
    }

    pub fn sync_windows(&mut self, windows: &crate::windows::Windows) {
        self.list.retain(|n| n.is_current(windows));
    }

    pub fn on_window_added(&mut self, app: &str) {
        self.list.retain(|n| match &n.kind {
            Kind::App(a) => a != app,
            Kind::Poketter => app != "Poketter",
            _ => true,
        });
    }

    pub fn click(&mut self, id: u32, g: &mut Game) -> Option<Click> {
        self.sync_windows(&g.windows);
        let i = self.list.iter().position(|n| n.id == id)?;
        let n = self.list[i].clone();
        let mut c = Click::default();
        match n.kind {
            Kind::Maturo => {
                g.status.set(crate::status::StatusType::DayPart, 3);
                self.list.remove(i);
            }
            Kind::TimePassing(t) => {
                c.events.push(format!("TimePassing{t}"));
                self.clean();
            }
            Kind::DayPassing => {
                c.events.push("DayPassing".into());
                self.clean();
            }
            Kind::App(_) | Kind::Poketter => {
                g.windows.new_window(&n.app, true);
                self.sync_windows(&g.windows);
                c.shoot_tweets = n.kind == Kind::Poketter && g.windows.is_app_open("Poketter");
            }
            Kind::Uraura => {
                g.windows.new_window("Uratter", true);
                g.windows.maximize("Uratter");
                g.windows.uncloseable("Uratter");
                c.stop_bgm = true;
                self.list.remove(i);
            }
        }
        Some(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;
    use crate::status::StatusType;

    #[test]
    fn restored_system_notices_follow_language_without_replaying_or_reordering() {
        use crate::stream::Lang;
        let sys = crate::master::system_text_cached();
        let mut original = Notifications::new();
        original.add_time_passing_lang(1, 1, sys, Lang::Jp);
        original.add_day_passing_lang(sys, Lang::Jp);
        original.add_maturo_lang(Lang::Jp);
        original.push(Kind::Poketter, "Poketter", tweet_label(sys, Lang::Jp, 3));
        original.add_app("Jine", "literal".into());
        let mut loaded = original.capture(&Default::default()).restore();
        let ids = |n: &Notifications| n.list().iter().map(|item| item.id).collect::<Vec<_>>();
        let born = loaded.list()[0].born;
        loaded.localize_restored(Lang::Ru, 3);
        assert_eq!(ids(&original), ids(&loaded));
        assert_eq!(loaded.list()[0].born, born);
        assert_eq!(loaded.list()[0].text, dest_text_lang(2, sys, Lang::Ru));
        assert_ne!(loaded.list()[0].text, original.list()[0].text);
        assert_eq!(loaded.list()[1].text, dest_text_lang(3, sys, Lang::Ru));
        assert_eq!(loaded.list()[2].text, "...");
        assert_eq!(loaded.list()[3].text, tweet_label(sys, Lang::Ru, 3));
        assert_eq!(loaded.list()[4].text, "literal");
        assert!(loaded.take_sounds().is_empty());
        let id = loaded.list()[0].id;
        assert_eq!(loaded.click(id, &mut Game::new()).unwrap().events, ["TimePassing1"]);
    }

    #[test]
    fn tomorrow_notices_keep_distinct_watch_icons_after_reload() {
        let sys = master::system_text_cached();
        let mut notes = Notifications::new();
        notes.add_time_passing(1, 2, sys, true);
        notes.add_time_passing(2, 2, sys, true);
        notes.add_day_passing(sys, true);
        notes.add_maturo(true);
        let mut loaded = notes.capture(&Default::default()).restore();
        loaded.localize_restored(crate::stream::Lang::En, 0);
        for list in [notes.list(), loaded.list()] {
            assert_eq!(list.len(), 4);
            assert!(list[..3].iter().all(|note| note.text == "Go to Tomorrow"));
            for (note, (app, png)) in list.iter().zip([
                ("Daypart3", "icon_watch_night_0.png"),
                ("Daypart0", "icon_watch_noon_0.png"),
                ("Daypart0", "icon_watch_noon_0.png"),
                ("Daypart3", "icon_watch_night_0.png"),
            ]) {
                assert_eq!(note.app, app);
                let icon = note.icon.as_ref().unwrap();
                assert_eq!(icon.png, png);
                assert_eq!(icon.rect, Some([0.0, 0.0, 20.0, 20.0]));
                assert!(TEXTURES.contains(&png));
            }
        }
    }

    #[test]
    fn time_passing_label_depends_on_destination() {
        let sys = master::system_text();
        let mut n = Notifications::new();
        n.add_time_passing(1, 0, &sys, true);
        n.add_time_passing(1, 1, &sys, true);
        n.add_time_passing(2, 2, &sys, true);
        let l = n.list();
        assert_eq!((l[0].app.as_str(), l[0].text.as_str()), ("Daypart1", "Go to Dusk"));
        assert_eq!((l[1].app.as_str(), l[1].text.as_str()), ("Daypart2", "Go to Night"));
        assert_eq!((l[2].app.as_str(), l[2].text.as_str()), ("Daypart0", "Go to Tomorrow"));
        assert!(n.clear_event_queue);
        assert_eq!(n.take_sounds(), vec!["SE_piyo"; 3]);
        let mut n = Notifications::new();
        n.add_time_passing(1, 0, &sys, false);
        assert_eq!(n.list()[0].text, "ゆうがたにすすむ");
    }

    #[test]
    fn clicks_produce_events_and_clean() {
        let sys = master::system_text();
        let mut g = Game::new();
        let mut n = Notifications::new();
        n.add_time_passing(2, 0, &sys, true);
        n.add_day_passing(&sys, true);
        let id = n.list()[0].id;
        let c = n.click(id, &mut g).unwrap();
        assert_eq!(c.events, vec!["TimePassing2"]);
        assert!(n.is_empty(), "клик по времени чистит все уведомления");
        n.add_day_passing(&sys, true);
        assert_eq!(n.list()[0].text, "Go to Tomorrow");
        let id = n.list()[0].id;
        assert_eq!(n.click(id, &mut g).unwrap().events, vec!["DayPassing"]);
        assert!(n.click(999, &mut g).is_none());
    }

    #[test]
    fn maturo_click_sets_night() {
        let mut g = Game::new();
        g.status.set(StatusType::DayPart, 0);
        let mut n = Notifications::new();
        n.add_maturo(true);
        assert_eq!(n.list()[0].text, "...");

        let mut jp = Notifications::new();
        jp.add_maturo_lang(crate::stream::Lang::Jp);
        assert_eq!(jp.list()[0].text, "そして……");
        let mut ru = Notifications::new();
        ru.add_maturo_lang(crate::stream::Lang::Ru);
        assert_eq!(ru.list()[0].text, "...");
        let mut cn = Notifications::new();
        cn.add_maturo_lang(crate::stream::Lang::Cn);
        assert_eq!(cn.list()[0].text, "然后");
        let id = n.list()[0].id;
        let c = n.click(id, &mut g).unwrap();
        assert!(c.events.is_empty());
        assert_eq!(g.status.get(StatusType::DayPart), 3);
        assert!(n.is_empty());
    }

    #[test]
    fn jine_notifier_only_when_window_closed_and_replaced_by_window() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        n.on_jine_message(&mut g, true, "от игрока");
        assert!(n.is_empty());
        n.on_jine_message(&mut g, false, "hello");
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::App("Jine".into()));

        let id = n.list()[0].id;
        n.click(id, &mut g);
        assert!(g.windows.is_app_open("Jine") && n.is_empty());

        n.on_jine_message(&mut g, false, "again");
        assert!(n.is_empty());
        assert_eq!(n.take_sounds().iter().filter(|s| **s == "SE_jine_recieve").count(), 2);
    }

    #[test]
    fn tweet_queue_notifier_rules() {
        let sys = master::system_text();
        let mut g = Game::new();
        let mut n = Notifications::new();
        g.status.set(StatusType::DayIndex, 1);
        assert!(!n.on_tweet_queued(&mut g, 1, &sys, true));
        assert!(n.is_empty(), "день 1 — без уведомлений");
        g.status.set(StatusType::DayIndex, 3);
        n.on_tweet_queued(&mut g, 2, &sys, true);
        n.on_tweet_queued(&mut g, 3, &sys, true);
        assert_eq!(n.len(), 1, "одно уведомление Poketter");
        assert_eq!(n.list()[0].text, "3 New Twits");
        n.on_tweet_queue_removed();
        assert!(n.is_empty());
        g.flags.now_ending_name = Some("Yarisute".into());
        n.on_tweet_queued(&mut g, 1, &sys, true);
        assert!(n.is_empty());
        g.flags.now_ending_name = None;
        g.executing_action = Some("Zatudan_1".into());
        n.on_tweet_queued(&mut g, 1, &sys, true);
        assert!(n.is_empty(), "во время выполнения команды твиты не уведомляют");

        g.executing_action = None;
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        assert!(n.on_tweet_queued(&mut g, 1, &sys, true));
    }

    #[test]
    fn time_passing_text_uses_player_language() {
        let sys = master::system_text();
        let mut n = Notifications::new();
        n.add_time_passing_lang(1, 0, &sys, crate::stream::Lang::Ru);
        n.add_day_passing_lang(&sys, crate::stream::Lang::Ru);
        assert_eq!(n.list()[0].text, "К сумеркам");
        assert_eq!(n.list()[1].text, "К новому дню");
        let mut n = Notifications::new();
        n.add_time_passing_lang(1, 1, &sys, crate::stream::Lang::Cn);
        assert_eq!(n.list()[0].text, "进入夜晚");
    }

    #[test]
    fn icon_comes_from_app() {
        let jine = app_icon("Jine").expect("иконка JINE");
        assert_eq!(jine.png, "icon_desktop_jine2_0.png");
        let poke = app_icon("Poketter").expect("иконка Poketter");
        assert_eq!(poke.png, "icon_desktop_twitter_0.png");

        assert_eq!(app_icon("Daypart0").unwrap().png, "icon_watch_noon_0.png");
        assert_eq!(app_icon("Daypart1").unwrap().png, "icon_watch_evening_0.png");
        assert_eq!(app_icon("Daypart2").unwrap().png, "icon_watch_night_0.png");
        assert_eq!(app_icon("Daypart3").unwrap().png, "icon_watch_night_0.png");
        assert_eq!(app_icon("None").unwrap().png, "CommentIcon_0.png");
        assert!(app_icon("TaskManager").is_none(), "без appIcon — пустая иконка");

        let mut g = Game::new();
        let mut n = Notifications::new();
        n.on_jine_message(&mut g, false, "hi");
        assert_eq!(n.list()[0].icon.as_ref().unwrap().png, "icon_desktop_jine2_0.png");
    }

    #[test]
    fn click_opens_app_and_window_add_removes_notifier() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        n.on_jine_message(&mut g, false, "hello");
        let id = n.list()[0].id;
        assert!(n.list()[0].icon.is_some());

        n.click(id, &mut g);
        assert!(g.windows.is_app_open("Jine"));
        assert!(n.is_empty());

        g.windows.close_app("Jine");
        n.on_jine_message(&mut g, false, "again");
        assert_eq!(n.len(), 1);
        n.on_window_added("Jine");
        assert!(n.is_empty());

        let sys = master::system_text();
        n.add_day_passing(&sys, true);
        n.on_window_added("Jine");
        assert_eq!(n.len(), 1);
    }

    #[test]
    fn poketter_notifier_removed_by_window_or_queue() {
        let sys = master::system_text();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        n.on_tweet_queued(&mut g, 2, &sys, true);
        assert_eq!(n.len(), 1);
        n.on_window_added("Poketter");
        assert!(n.is_empty(), "открытие окна Poketter убирает плашку (`OnAdd`)");
        n.on_tweet_queued(&mut g, 2, &sys, true);
        n.on_tweet_queue_removed();
        assert!(n.is_empty(), "`OnRemoveQueue` убирает плашку");

        n.on_tweet_queued_lang(&mut g, 2, &sys, crate::stream::Lang::Ru);
        assert_eq!(n.list()[0].text, "Новых цвитов: 2");
    }

    #[test]
    fn message_previews_normalize_line_breaks_before_window_sync() {
        let mut notes = Notifications::new();
        let mut g = Game::new();
        notes.on_jine_message(&mut g, false, "a\rb\r\nc");
        notes.add_uraura("x\ny\rz");
        let mut saved = notes.capture(&g.windows);
        assert_eq!(notes.list()[0].text, "a\nb\n\nc");
        assert_eq!(saved.list[0].text, "a\nb\n\nc");
        assert_eq!(saved.list[1].text, "x\ny\nz");
        saved.list[1].text = "legacy\rpreview".into();
        assert_eq!(saved.restore().list()[1].text, "legacy\npreview");
    }

    #[test]
    fn jine_removal_requires_an_actual_window_add() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        g.windows.new_window("Jine", false);
        g.windows.minimize("Jine");
        g.windows.new_window("EndingDialog", false);
        n.on_jine_message(&mut g, false, "a\rb\r\nc");
        n.sync_windows(&g.windows);
        let id = n.list()[0].id;
        assert_eq!(n.list()[0].text, "a\nb\n\nc");
        n.click(id, &mut g).unwrap();
        assert_eq!(n.list()[0].id, id);
        g.windows.close("EndingDialog");
        n.on_jine_message(&mut g, false, "next");
        n.sync_windows(&g.windows);
        assert!(g.windows.is_app_active("Jine"));
        assert!(n.is_empty());
    }

    #[test]
    fn poketter_click_opens_before_publication_and_consumes_the_notice_once() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        let sys = master::system_text_cached();
        n.on_tweet_queued(&mut g, 1, sys, true);
        n.on_tweet_queued(&mut g, 2, sys, true);
        assert!(n.take_sounds().is_empty());
        let id = n.list()[0].id;
        assert!(n.click(id, &mut g).unwrap().shoot_tweets);
        assert!(g.windows.is_app_active("Poketter"));
        assert!(n.click(id, &mut g).is_none());
    }

    #[test]
    fn poketter_refocus_between_queue_additions_starts_a_fresh_notice() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        let sys = master::system_text_cached();
        n.on_tweet_queued(&mut g, 1, sys, true);
        let first = n.list()[0].id;
        n.add_maturo(true);
        g.windows.new_window("Poketter", false);
        assert!(!n.on_tweet_queued(&mut g, 2, sys, true));
        n.sync_windows(&g.windows);
        assert_eq!(n.len(), 2);
        assert_eq!(n.list()[0].kind, Kind::Maturo);
        assert_ne!(n.list()[1].id, first);
        assert_eq!(n.list()[1].text, "2 New Twits");
        g.windows.new_window("Result", false);
        assert!(n.on_tweet_queued(&mut g, 3, sys, true));
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::Maturo);
    }

    #[test]
    fn duplicate_jine_previews_stack_until_one_window_add_dismisses_both() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        n.on_jine_message(&mut g, false, "same");
        n.add_maturo(true);
        n.on_jine_message(&mut g, false, "same");
        assert_eq!(n.len(), 3);
        let first = n.list()[0].id;
        let last = n.list()[2].id;
        assert_ne!(first, last);
        n.click(last, &mut g).unwrap();
        assert!(n.click(first, &mut g).is_none());
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::Maturo);
        g.windows.minimize("Jine");
        n.on_jine_message(&mut g, false, "restored");
        assert!(g.windows.is_app_active("Jine"));
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::Maturo);
    }

    #[test]
    fn filtered_callbacks_expire_opened_apps_before_the_windows_close() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        let sys = master::system_text_cached();
        g.status.set(StatusType::DayIndex, 3);
        n.on_jine_message(&mut g, false, "first");
        n.on_tweet_queued(&mut g, 1, sys, true);
        let jine = n.list()[0].id;
        let tweet = n.list()[1].id;
        g.windows.new_window("Jine", false);
        n.on_jine_message(&mut g, true, "ignored");
        g.windows.close("Jine");
        assert!(n.click(jine, &mut g).is_none());
        assert_eq!(n.len(), 1);
        g.windows.new_window("Poketter", false);
        g.executing_action = Some("busy".into());
        assert!(!n.on_tweet_queued(&mut g, 2, sys, true));
        g.windows.close("Poketter");
        assert!(n.click(tweet, &mut g).is_none());
        assert!(n.is_empty());
    }

    #[test]
    fn staggered_poketter_retries_keep_their_own_deadlines_after_reload() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        let sys = master::system_text_cached();
        g.status.set(StatusType::DayIndex, 3);
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Result", false);
        assert!(n.on_tweet_queued(&mut g, 1, sys, true));
        n.tick_poketter(800);
        assert!(n.on_tweet_queued(&mut g, 2, sys, true));
        let mut n = n.capture(&g.windows).restore();
        n.tick_poketter(400);
        assert!(n.take_poketter_retry());
        n.tick_poketter(799);
        assert!(!n.take_poketter_retry());
        n.tick_poketter(1);
        assert!(n.take_poketter_retry());
        assert!(!n.take_poketter_retry());
    }

    #[test]
    fn closed_before_sync_rejects_jine_click_and_keeps_new_messages() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        n.on_jine_message(&mut g, false, "old");
        let id = n.list()[0].id;
        n.add_maturo(true);
        g.windows.new_window_compact("Jine", false, true).unwrap();
        g.windows.close("Jine");
        assert!(g.windows.was_stored("Jine"));
        assert!(n.click(id, &mut g).is_none());
        assert!(!g.windows.is_app_open("Jine"));
        n.on_jine_message(&mut g, false, "new");
        g.windows.new_window("Poketter", false);
        g.windows.close("Poketter");
        n.sync_windows(&g.windows);
        assert_eq!(n.len(), 2);
        assert_eq!(n.list()[0].kind, Kind::Maturo);
        assert_eq!(n.list()[1].text, "new");
    }

    #[test]
    fn closed_before_sync_only_successful_poketter_touch_expires_click() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        g.windows.new_window("Poketter", false);
        n.on_tweet_queued(&mut g, 1, master::system_text_cached(), true);
        let id = n.list()[0].id;
        g.windows.new_window("EndingDialog", false);
        let before = g.windows.events;
        g.windows.touched("Poketter");
        assert_eq!(g.windows.events, before);
        n.sync_windows(&g.windows);
        assert_eq!(n.list()[0].id, id);
        g.windows.close("EndingDialog");
        g.windows.touched("Poketter");
        g.windows.close("Poketter");
        assert_eq!(g.windows.events, before + 3);
        assert!(n.click(id, &mut g).is_none());
        assert!(!g.windows.is_app_open("Poketter"));
    }

    #[test]
    fn window_add_invalidates_clicks_before_the_next_frame() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        n.on_tweet_queued(&mut g, 1, master::system_text_cached(), true);
        let id = n.list()[0].id;
        g.windows.new_window("Poketter", false);
        g.windows.new_window("Jine", false);
        assert!(n.click(id, &mut g).is_none());
        assert!(g.windows.is_app_active("Jine"));
        assert!(n.is_empty());
    }

    #[test]
    fn time_and_day_clicks_clear_mixed_stacks_once() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        let sys = master::system_text_cached();
        for (index, event) in [(1, "TimePassing2"), (3, "DayPassing")] {
            n.on_jine_message(&mut g, false, "message");
            n.add_time_passing(2, 0, sys, true);
            n.on_tweet_queued(&mut g, 1, sys, true);
            n.add_day_passing(sys, true);
            n.add_maturo(true);
            n.add_uraura("last");
            let ids: Vec<_> = n.list().iter().map(|note| note.id).collect();
            assert_eq!(ids.len(), 6);
            assert!(std::mem::take(&mut n.clear_event_queue));
            let click = n.click(ids[index], &mut g).unwrap();
            assert_eq!(click.events, [event]);
            assert!(!click.clear_event_queue);
            assert!(n.is_empty());
            assert!(ids.into_iter().all(|id| n.click(id, &mut g).is_none()));
        }
    }

    #[test]
    fn tweet_replacement_keeps_slide_and_sibling_order_until_queue_removal() {
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 3);
        let mut n = Notifications::new();
        let sys = master::system_text();
        n.add_uraura("first");
        n.on_tweet_queued(&mut g, 1, &sys, true);
        let id = n.list()[1].id;
        let born = n.list()[1].born;
        n.add_maturo(true);
        n.on_tweet_queued(&mut g, 2, &sys, true);
        let tweet = &n.list()[1];
        assert_eq!((tweet.id, tweet.born), (id, born));
        assert_eq!(tweet.text, "2 New Twits");
        n.on_tweet_queue_removed();
        assert_eq!(n.len(), 2);
        assert_eq!(n.list()[0].kind, Kind::Uraura);
        assert_eq!(n.list()[1].kind, Kind::Maturo);
        assert!(n.click(id, &mut g).is_none());
    }

    #[test]
    fn uraura_notifier_slides_in_and_click_opens_uratter() {
        let mut g = Game::new();
        let mut n = Notifications::new();

        n.add_uraura("У @raincandy_U новые подписчики.");
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::Uraura);
        assert_eq!(n.list()[0].app, "None");
        assert!(
            n.list()[0].icon.is_some(),
            "иконка `CommentIcon` как у AddUrauraNotifier"
        );
        assert_eq!(n.take_sounds(), vec!["SE_piyo"]);
        let id = n.list()[0].id;
        let c = n.click(id, &mut g).unwrap();
        assert!(c.stop_bgm && c.events.is_empty());
        assert!(g.windows.is_maximized(g.windows.get("Uratter").unwrap().id));
        assert!(g.windows.is_app_open("Uratter"), "клик открывает `AppType.Uratter`");
        assert!(!g.windows.get("Uratter").unwrap().closeable, "`Uncloseable()`");
        assert!(n.is_empty(), "плашка исчезает после клика");
    }

    #[test]
    fn slide_snaps_and_only_time_plates_pulse() {
        let mut notes = Notifications::new();
        let sys = master::system_text();
        notes.add_maturo(true);
        notes.add_time_passing(1, 0, &sys, true);
        notes.add_day_passing(&sys, true);
        notes.add_uraura("test");
        notes.add_app("Jine", String::new());
        notes.push(Kind::Poketter, "Poketter", String::new());
        for (i, note) in notes.list().iter().enumerate() {
            assert_eq!(note.animation(0.0), (320.0, [1.0; 4]));
            assert_eq!(note.animation(0.01).0, 259.0);
            assert_eq!(note.animation(0.05).0, 80.0);
            assert_eq!(note.animation(0.1).0, 0.0);
            assert_eq!(note.animation(0.4), (0.0, [1.0; 4]));
            if i < 3 {
                assert_eq!(
                    note.animation(0.2).1,
                    [249.0 / 255.0, 227.0 / 255.0, 254.0 / 255.0, 1.0]
                );
                for age in [0.1, 0.3, 0.5] {
                    assert!((note.animation(age).1[1] - 234.0 / 255.0).abs() < 1e-6);
                }
            } else {
                assert_eq!(note.animation(0.2).1, [1.0; 4]);
            }
        }
    }

    #[test]
    fn notifier_stack_is_bottom_right_above_taskbar() {
        assert!(slot_rects(0).is_empty());
        let r = slot_rects(3);
        assert_eq!(r.len(), 3);

        for s in &r {
            assert_eq!((s.x, s.w, s.h), (1342.0, 320.0, 52.0));
        }

        assert_eq!(r[0].y, 180.0);
        assert_eq!(r[1].y, 120.0);
        assert_eq!(r[2].y, 60.0);
        let r2 = slot_rects(1);
        assert_eq!(r2[0].y, 60.0, "одно уведомление прижато к низу");
    }
}
