use crate::game::Game;
use crate::master::Table;
use crate::scene::{layout_slots, Layout, Rect, SpriteRef};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// «И потом…»: клик ставит `DayPart = 3` (начало ночной сцены концовки).
    Maturo,
    /// «Идти к вечеру/ночи/завтра»: клик запускает событие `TimePassing{n}`.
    TimePassing(i32),
    /// Конец дня: клик запускает `DayPassing`.
    DayPassing,
    /// Обычное уведомление приложения (JINE и др.): клик открывает окно.
    App(String),
    /// «Новые твиты»: клик показывает очередь твитов.
    Poketter,
    Uraura,
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: u32,
    pub kind: Kind,
    /// Иконка (`Daypart0..3`, `Jine`, ...).
    pub app: String,
    /// Спрайт иконки из `LoadAppData.ReadAppContent(app).appIcon`; `None` — приложение без иконки.
    pub icon: Option<SpriteRef>,
    pub text: String,
    /// Момент показа: `Notification.Show()` выезжает 0.1 с (`DOLocalMoveX(-320, OutQuad)`).
    pub born: std::time::Instant,
}

/// Результат клика по уведомлению.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Click {
    /// События, которые нужно поставить в очередь (`AddEvent`).
    pub events: Vec<String>,
    /// Показать очередь твитов Poketter (`shootTweetAll`).
    pub shoot_tweets: bool,
    /// `EventManager.ClearEventQueue()`.
    pub clear_event_queue: bool,
    /// Остановить BGM (`Uratter`).
    pub stop_bgm: bool,
}

#[derive(Debug, Default)]
pub struct Notifications {
    list: Vec<Notification>,
    next_id: u32,
    /// Звуки (`SE_piyo`, `SE_jine_recieve`, `SE_result_start`), которые должен проиграть UI.
    pub sounds: Vec<&'static str>,
    /// Оригинал вызывает `ClearEventQueue` при показе уведомлений времени/дня.
    pub clear_event_queue: bool,
    /// Язык текстов времени/дня (`Settings.CurrentLanguage`); `None` — японский.
    pub lang: Option<crate::stream::Lang>,
}

/// Иконка конечной части дня: 1 → Daypart1, 2 → Daypart2, 3 → Daypart3, иначе Daypart0.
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
    sys.find(id).map(|r| crate::stream::body(r, lang).to_string()).unwrap_or_default()
}

fn sprite(png: &str, rect: [f32; 4]) -> SpriteRef {
    SpriteRef { png: png.into(), rect: Some(rect), border: [0.0; 4], pivot: [0.5, 0.5], ppu: 1.0 }
}

/// Иконка приложения для уведомления (`Notification.GetAppIcon` → `ReadAppContent(app).appIcon`).
/// Спрайты и их вырезки — из `Apps.asset` (`appIcon`): JINE, Poketter, часы части дня, `CommentIcon`.
pub fn app_icon(app: &str) -> Option<SpriteRef> {
    match app {
        "Jine" => Some(sprite("icon_desktop_jine2_0.png", [0.076120496, 0.076120496, 63.847755, 63.847755])),
        "Poketter" | "Uratter" => Some(sprite("icon_desktop_twitter_0.png", [2.0761204, 4.0761204, 61.847755, 55.847755])),
        "Daypart0" => Some(sprite("icon_watch_noon_0.png", [0.0, 0.0, 20.0, 20.0])),
        "Daypart1" => Some(sprite("icon_watch_evening_0.png", [0.0, 0.0, 20.0, 20.0])),
        "Daypart2" | "Daypart3" => Some(sprite("icon_watch_night_0.png", [0.0, 0.0, 20.0, 20.0])),
        "None" => Some(sprite("CommentIcon_0.png", [0.0, 0.0, 20.0, 20.0])),
        "NetaChoose" => Some(sprite("windowbase_icon.png", [0.0, 0.0, 20.0, 20.0])),
        _ => None,
    }
}

/// Текстуры, которые нужны плашке уведомления: `tuuti.png` и иконки из [`app_icon`].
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

/// Прямоугольники стека уведомлений. `NotificationParent` в сцене: `VerticalLayoutGroup`
/// (spacing 8, `ChildAlignment` 8 — нижнее-правое), RectTransform 1436×1020 в точке (0, 30)
/// от центра холста 1920×1080. Дети 320×52: первый (старое) сверху, новый — внизу;
/// правый край на 242 px от края экрана (над панелью задач).
pub fn slot_rects(count: usize) -> Vec<Rect> {
    let parent = Rect { x: 242.0, y: 60.0, w: 1436.0, h: 1020.0 };
    let layout = Layout { vertical: true, pad: [0.0; 4], spacing: 8.0, align: 8, control_w: false, control_h: false, expand_w: false, expand_h: false };
    layout_slots(&layout, parent, &vec![[320.0, 52.0]; count])
}

impl Notifications {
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
        self.next_id += 1;
        self.list.push(Notification { id: self.next_id, kind, app: app.into(), icon: app_icon(app), text, born: std::time::Instant::now() });
        self.next_id
    }

    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// Убрать плашку «идти дальше»: тело `Action_*`/`NadeNade` ещё идёт, `TimePass` повторится после него
    /// (`ExecuteActionConfirmed` вызывает `TimePass()` уже после `endEvent()` и `ApplyStatus`).
    pub fn take_time_passing(&mut self) -> bool {
        let before = self.list.len();
        self.list.retain(|n| !matches!(n.kind, Kind::TimePassing(_)));
        before != self.list.len()
    }

    /// `AddMaturoNotifier`.
    pub fn add_maturo(&mut self, en: bool) {
        self.add_maturo_lang(if en { crate::stream::Lang::En } else { crate::stream::Lang::Jp });
    }

    /// `AddMaturoNotifier` на языке игрока: JP «そして……», CN «然后», остальные — «...».
    pub fn add_maturo_lang(&mut self, lang: crate::stream::Lang) {
        use crate::stream::Lang;
        let text = match lang {
            Lang::Jp => "そして……",
            Lang::Cn => "然后",
            _ => "...",
        };
        self.sounds.push("SE_piyo");
        self.push(Kind::Maturo, "Daypart3", text.into());
    }

    /// `AddTimePassingNotifier(time)`: цель = `time + DayPart`.
    pub fn add_time_passing(&mut self, time: i32, day_part: i32, sys: &Table, en: bool) {
        self.add_time_passing_lang(time, day_part, sys, if en { crate::stream::Lang::En } else { crate::stream::Lang::Jp });
    }

    /// То же с языком игрока (`Settings.CurrentLanguage`): текст `System_GO_Daypart1/2/NextDay`.
    pub fn add_time_passing_lang(&mut self, time: i32, day_part: i32, sys: &Table, lang: crate::stream::Lang) {
        self.sounds.push("SE_piyo");
        let dest = time + day_part;
        self.push(Kind::TimePassing(time), daypart_icon(dest), dest_text_lang(dest, sys, lang));
        self.clear_event_queue = true;
    }

    /// `AddDayPassingNotifier`: всегда «Завтра» (иконка `Daypart0`).
    pub fn add_day_passing(&mut self, sys: &Table, en: bool) {
        self.add_day_passing_lang(sys, if en { crate::stream::Lang::En } else { crate::stream::Lang::Jp });
    }

    /// `AddDayPassingNotifier` с языком игрока.
    pub fn add_day_passing_lang(&mut self, sys: &Table, lang: crate::stream::Lang) {
        self.sounds.push("SE_piyo");
        self.push(Kind::DayPassing, "Daypart0", dest_text_lang(3, sys, lang));
        self.clear_event_queue = true;
    }

    pub fn add_uraura(&mut self, text: &str) {
        self.sounds.push("SE_piyo");
        self.push(Kind::Uraura, "None", text.into());
    }

    /// `Clean`: убрать все уведомления.
    pub fn clean(&mut self) {
        self.list.clear();
    }

    /// Обычное уведомление приложения (`AddNotifier`).
    fn add_app(&mut self, app: &str, text: String) -> u32 {
        self.push(Kind::App(app.into()), app, text)
    }

    /// Подписка на `JineManager.OnChangeHistory`: сообщение не от игрока и не разделитель.
    /// Если JINE закрыт или свёрнут — появляется уведомление; окно JINE поднимается.
    pub fn on_jine_message(&mut self, g: &mut Game, from_player_or_separator: bool, text: &str) {
        if from_player_or_separator {
            return;
        }
        self.sounds.push("SE_jine_recieve");
        if !g.windows.is_app_open("Jine") {
            self.add_app("Jine", text.to_string());
        }
        g.windows.touched("Jine");
    }

    /// Подписка на `PoketterManager.OnAddQueue`. Возвращает `true`, если твиты нужно сразу показать.
    pub fn on_tweet_queued(&mut self, g: &mut Game, queue_len: usize, sys: &Table, en: bool) -> bool {
        let lang = if en { crate::stream::Lang::En } else { crate::stream::Lang::Jp };
        self.on_tweet_queued_lang(g, queue_len, sys, lang)
    }

    /// То же с языком игрока: `SystemTextType.New_Tweet_Button`.
    pub fn on_tweet_queued_lang(&mut self, g: &mut Game, queue_len: usize, sys: &Table, lang: crate::stream::Lang) -> bool {
        let ending_blocks = matches!(g.flags.now_ending_name.as_deref(), Some("Yarisute") | Some("Av"));
        if g.executing_action.is_some() || ending_blocks || g.status.get(crate::status::StatusType::DayIndex) == 1 {
            return false;
        }
        if !g.windows.is_app_open("Poketter") || !g.windows.is_app_open("Result") {
            let tmpl = sys.find("New_Tweet_Button").map(|r| crate::stream::body(r, lang).to_string()).unwrap_or_default();
            let text = tmpl.replace('X', &queue_len.to_string());
            // `ReplacePoketterNotifier`: одно уведомление на приложение — обновляется
            if let Some(n) = self.list.iter_mut().find(|n| n.kind == Kind::Poketter) {
                n.text = text;
            } else {
                self.sounds.push("SE_result_start");
                self.push(Kind::Poketter, "Poketter", text);
            }
            false
        } else {
            g.windows.touched("Poketter");
            true
        }
    }

    /// `OnRemoveQueue`: уведомление Poketter убирается, когда очередь твитов опустела.
    pub fn on_tweet_queue_removed(&mut self) {
        self.list.retain(|n| n.kind != Kind::Poketter);
    }

    /// `WindowManager.OnAdd`: уведомление приложения исчезает, когда окно открылось.
    /// `AddNotifier` подписывается на `OnAdd` и для Poketter (`ReplacePoketterNotifier`).
    pub fn on_window_added(&mut self, app: &str) {
        self.list.retain(|n| match &n.kind {
            Kind::App(a) => a != app,
            Kind::Poketter => app != "Poketter",
            _ => true,
        });
    }

    /// Клик по уведомлению.
    pub fn click(&mut self, id: u32, g: &mut Game) -> Option<Click> {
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
            Kind::App(app) => {
                g.windows.new_window(&app, true);
                self.on_window_added(&app);
            }
            Kind::Poketter => c.shoot_tweets = true,
            Kind::Uraura => {
                g.windows.new_window("Uratter", true);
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
        // язык игрока: JP — «そして……», CN — «然后», остальные (Ru) — «...»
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
        n.on_jine_message(&mut g, true, "от игрока"); // игнорируется
        assert!(n.is_empty());
        n.on_jine_message(&mut g, false, "hello");
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::App("Jine".into()));
        // клик открывает окно, уведомление исчезает
        let id = n.list()[0].id;
        n.click(id, &mut g);
        assert!(g.windows.is_app_open("Jine") && n.is_empty());
        // окно открыто — нового уведомления нет, но окно поднимается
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
        // оба окна открыты — твиты показываются сразу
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
        // часы части дня: 0 — день, 1 — вечер, 2/3 — ночь
        assert_eq!(app_icon("Daypart0").unwrap().png, "icon_watch_noon_0.png");
        assert_eq!(app_icon("Daypart1").unwrap().png, "icon_watch_evening_0.png");
        assert_eq!(app_icon("Daypart2").unwrap().png, "icon_watch_night_0.png");
        assert_eq!(app_icon("Daypart3").unwrap().png, "icon_watch_night_0.png");
        assert_eq!(app_icon("None").unwrap().png, "CommentIcon_0.png");
        assert!(app_icon("TaskManager").is_none(), "без appIcon — пустая иконка");
        // уведомление заполняет иконку по app при создании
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
        // клик открывает окно приложения (`WindowManager.NewWindow(app)`)
        n.click(id, &mut g);
        assert!(g.windows.is_app_open("Jine"));
        assert!(n.is_empty());
        // `WindowManager.OnAdd` уничтожает уведомление этого же app, даже если окно открыто извне
        g.windows.close_app("Jine");
        n.on_jine_message(&mut g, false, "again");
        assert_eq!(n.len(), 1);
        n.on_window_added("Jine");
        assert!(n.is_empty());
        // уведомление другого приложения остаётся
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
        // текст «новые твиты» — из systemtext на языке игрока
        n.on_tweet_queued_lang(&mut g, 2, &sys, crate::stream::Lang::Ru);
        assert_eq!(n.list()[0].text, "Новых цвитов: 2");
    }

    #[test]
    fn uraura_notifier_slides_in_and_click_opens_uratter() {
        let mut g = Game::new();
        let mut n = Notifications::new();
        // `AddUrauraNotifier(Ending_Happy_System001)`
        n.add_uraura("У @raincandy_U новые подписчики.");
        assert_eq!(n.len(), 1);
        assert_eq!(n.list()[0].kind, Kind::Uraura);
        assert_eq!(n.list()[0].app, "None");
        assert!(n.list()[0].icon.is_some(), "иконка `CommentIcon` как у AddUrauraNotifier");
        assert_eq!(n.take_sounds(), vec!["SE_piyo"]);
        let id = n.list()[0].id;
        let c = n.click(id, &mut g).unwrap();
        assert!(c.stop_bgm && c.events.is_empty());
        assert!(g.windows.is_app_open("Uratter"), "клик открывает `AppType.Uratter`");
        assert!(!g.windows.get("Uratter").unwrap().closeable, "`Uncloseable()`");
        assert!(n.is_empty(), "плашка исчезает после клика");
    }

    #[test]
    fn notifier_stack_is_bottom_right_above_taskbar() {        assert!(slot_rects(0).is_empty());
        let r = slot_rects(3);
        assert_eq!(r.len(), 3);
        // правый край 1678 = 1920 − 242 (боковая полоса), ширина 320, высота 52, шаг 52+8
        for s in &r {
            assert_eq!((s.x, s.w, s.h), (1358.0, 320.0, 52.0));
        }
        // первый (самый старый) сверху, новый — внизу у панели задач
        assert_eq!(r[0].y, 180.0);
        assert_eq!(r[1].y, 120.0);
        assert_eq!(r[2].y, 60.0);
        let r2 = slot_rects(1);
        assert_eq!(r2[0].y, 60.0, "одно уведомление прижато к низу");
    }
}
