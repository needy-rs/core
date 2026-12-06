use serde::Deserialize;
use std::collections::HashMap;

const APPS_JSON: &str = include_str!("../data/apps.json");
const APP_TYPES_JSON: &str = include_str!("../data/app_types.json");

/// Размер холста Unity-версии (`CanvasScaler` 1920×1080).
pub const CANVAS: (f32, f32) = (1920.0, 1080.0);

const MAX_ORDER: i32 = 30;
const FOREGROUND_ORDER: i32 = 40;
const MIN_ORDER: i32 = 1;

/// Данные приложения из `Apps.asset` (`AppTypeToData`).
#[derive(Debug, Clone, Deserialize)]
pub struct AppData {
    pub app: String,
    pub name_jp: String,
    pub w: f32,
    pub h: f32,
    pub x: f32,
    pub y: f32,
    pub only: bool,
    pub is2d: bool,
    /// `AppName` (`SystemTextType`) — id строки заголовка окна в таблице `systemtext`.
    #[serde(default)]
    pub sys: String,
}

impl AppData {
    /// Заголовок окна: `Window.OnLanguageUpdated` берёт `SystemTextFromType(AppName, язык)`; нет строки — японское имя из `Apps.asset`.
    pub fn title(&self) -> String {
        crate::scene::sys_text(&self.sys).unwrap_or_else(|| self.name_jp.clone())
    }
}

pub fn app_data() -> HashMap<String, AppData> {
    let v: Vec<AppData> = serde_json::from_str(APPS_JSON).expect("data/apps.json invalid");
    // `LoadAppData.ReadAppContent` делает `List.Find` — берётся ПЕРВАЯ запись при дублях `appType`
    let mut m = HashMap::new();
    for a in v {
        m.entry(a.app.clone()).or_insert(a);
    }
    m
}

/// Все значения `AppType` оригинала.
pub fn app_types() -> Vec<String> {
    serde_json::from_str(APP_TYPES_JSON).expect("data/app_types.json invalid")
}

/// `MoveAndScalableObject.MINWIDTH` / `MINHEIGHT` (и у `ScalableObject2D`, `RectSizeChangerFromCursorPostion`).
pub const MIN_W: f32 = 120.0;
pub const MIN_H: f32 = 60.0;

/// `MovableObject`: границы родителя `WindowParent` (1436×1080, начало в левом верхнем углу, Y вверх).
/// `LEFTBORDER = 0`, `RIGHTBORDER = parentRect.rect.width`, `BELOWBORDER = 60`, `UNDERBORDER = parentRect.rect.height`.
const BORDER_W: f32 = 1436.0;
const BORDER_BOTTOM: f32 = 60.0;
const BORDER_H: f32 = 1080.0;
/// `Window2DParent.sizeDelta` (`scene_main`): центрированные границы `MovableObject2D` для 2D-окон.
pub const PARENT2D: (f32, f32) = (1432.7327, 1041.4048);

/// Какими краями окно схвачено при растяжении (8 зон: 4 ребра `_Top/_Bottom/_Left/_RightEdge` и 4 угла `*Point`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edge {
    /// Зона захвата под точкой `(lx, ly)` в локальных координатах окна: начало в левом нижнем углу, Y вверх,
    /// единицы — `sizeDelta` окна. Размеры зон взяты из префабов: `WindowBase` (рёбра 8 px по границе, углы 20×20)
    /// и `WindowBase2D` (рёбра и углы 40-пиксельные, с их смещениями). Углы приоритетнее рёбер.
    pub fn hit(is2d: bool, w: f32, h: f32, lx: f32, ly: f32) -> Option<Edge> {
        // (x0, x1, y0, y1) зон в локальных координатах окна
        type Z = (f32, f32, f32, f32);
        let (corners, edges): ([Z; 4], [Z; 4]) = if is2d {
            // `Edges` в WindowBase2D: от (0, 7.27), справа на 12 уже; дочерние зоны отсчитываются от неё
            let ey = 7.27;
            (
                [(-16.0, 24.0, -16.6, 23.4), (w - 32.0, w + 8.0, -12.7, 27.3), (-20.0, 20.0, h - 20.0, h + 20.0), (w - 32.0, w + 8.0, h - 20.0, h + 20.0)],
                [
                    (-28.1, 20.0, ey + 8.0, h - 8.0),   // LeftEdge
                    (w - 20.0, w + 19.4, ey + 8.0, h - 8.0), // RightEdge
                    (8.0, w - 20.0, h - 8.0, h + 22.0), // TopEdge
                    (8.0, w - 20.0, -7.7, 34.7),        // BottomEdge
                ],
            )
        } else {
            (
                [(-10.0, 10.0, -10.0, 10.0), (w - 10.0, w + 10.0, -10.0, 10.0), (-10.0, 10.0, h - 10.0, h + 10.0), (w - 10.0, w + 10.0, h - 10.0, h + 10.0)],
                [(-4.0, 4.0, 8.0, h - 8.0), (w - 4.0, w + 4.0, 8.0, h - 8.0), (8.0, w - 8.0, h - 4.0, h + 4.0), (8.0, w - 8.0, -4.0, 4.0)],
            )
        };
        let inside = |z: &Z| lx >= z.0 && lx <= z.1 && ly >= z.2 && ly <= z.3;
        let flags = [(true, false, false, true), (false, true, false, true), (true, false, true, false), (false, true, true, false)];
        for (z, f) in corners.iter().zip(flags) {
            if inside(z) {
                return Some(Edge { left: f.0, right: f.1, top: f.2, bottom: f.3 });
            }
        }
        let eflags = [(true, false, false, false), (false, true, false, false), (false, false, true, false), (false, false, false, true)];
        for (z, f) in edges.iter().zip(eflags) {
            if inside(z) {
                return Some(Edge { left: f.0, right: f.1, top: f.2, bottom: f.3 });
            }
        }
        None
    }

    /// Новая геометрия `(x, y, w, h)` окна. Обычное окно: `x` — левый край, `y` — верхний (Y вверх);
    /// 2D-окно: `x`, `y` — центр. Двигается только схваченный край, противоположный остаётся на месте.
    pub fn apply(self, orig: (f32, f32, f32, f32), tdx: f32, tdy: f32, is2d: bool) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = orig;
        // левый/правый край и низ/верх в координатах холста окна (Y вверх)
        let (mut l, mut r) = if is2d { (x - w / 2.0, x + w / 2.0) } else { (x, x + w) };
        let (mut b, mut t) = if is2d { (y - h / 2.0, y + h / 2.0) } else { (y - h, y) };
        if self.left {
            l = (l + tdx).min(r - MIN_W);
        }
        if self.right {
            r = (r + tdx).max(l + MIN_W);
        }
        if self.bottom {
            b = (b + tdy).min(t - MIN_H);
        }
        if self.top {
            t = (t + tdy).max(b + MIN_H);
        }
        let (nw, nh) = (r - l, t - b);
        if is2d { ((l + r) / 2.0, (b + t) / 2.0, nw, nh) } else { (l, t, nw, nh) }
    }

    /// Какой курсор показывать над зоной: 0 — ↔, 1 — ↕, 2 — ⤢ (NE-SW), 3 — ⤡ (NW-SE).
    pub fn cursor_kind(self) -> u8 {
        match (self.left || self.right, self.top || self.bottom) {
            (true, false) => 0,
            (false, true) => 1,
            _ if self.left == self.bottom => 2,
            _ => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Opened,
    Minimized,
    Closed,
}

/// Рамка окна в оригинале: `Window` (`WindowBase`), `Window_Compact` (`WindowBase_Compact`)
/// или `Window_NoInteractive` (`WindowBase_NoInteractive`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WinKind {
    /// `NewWindow`: minimize/maximize/close, перетаскивание и растяжение.
    #[default]
    Normal,
    /// `NewWindow_Compact`: только `Close`, без minimize/maximize, не двигается и не растягивается.
    Compact,
    /// `NewWindow_NoInteractive`: кнопки нарисованы, но обработчиков нет; окно не двигается.
    NoInteractive,
}

#[derive(Debug, Clone)]
pub struct Window {
    pub app: String,
    pub state: State,
    pub order: i32,
    pub active: bool,
    pub closeable: bool,
    pub movable: bool,
    /// Какая рамка/поведение: `NewWindow` / `NewWindow_Compact` / `NewWindow_NoInteractive`.
    pub kind: WinKind,
    /// `makeTaskButton`: у компактных окон Ideon кнопки в панели задач нет.
    pub task_button: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Пометка экземпляра для окон с общим `app` (`KeijibanMini` дня 27: три разных треда).
    pub tag: Option<String>,
}

/// `ChachedWindowObject`: заранее созданное окно из `ChachedWindowParent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedWindow {
    pub app: String,
    /// `numberEvent.Invoke(num)` — номер, который показывает содержимое.
    pub number: i32,
    pub open: bool,
}

/// `ChachedWindowParent`/`ChachedWindowStore`: пул заранее созданных окон (хоррор-день 3:
/// 22 `WindowBase(Clone)` с `ImageViewer`; открываются по одному через 120 мс).
#[derive(Debug, Clone, Default)]
pub struct CachedWindowStore {
    windows: Vec<CachedWindow>,
}

impl CachedWindowStore {
    /// `_chachedWindowObjects`: пул одного типа (`ChachedWindowType`).
    pub fn new(apps: &[&str]) -> Self {
        Self { windows: apps.iter().map(|a| CachedWindow { app: (*a).to_string(), number: 0, open: false }).collect() }
    }

    /// `ChachedWindowParent.Pop`: первое ещё не открытое окно; `None` — свободных нет.
    pub fn pop(&self) -> Option<usize> {
        self.windows.iter().position(|w| !w.open)
    }

    /// `ChachedWindowObject.Open`: активировать и зарегистрировать окно, затем `ExecNumberEvent(num)`.
    pub fn open(&mut self, i: usize, number: i32) -> bool {
        let Some(w) = self.windows.get_mut(i) else { return false };
        if w.open {
            return false;
        }
        w.open = true;
        w.number = number;
        true
    }

    /// `ChachedWindowObject.Close`: закрыть и спрятать (`gameObject.SetActive(false)`), экземпляр остаётся в пуле.
    pub fn close(&mut self, i: usize) -> bool {
        let Some(w) = self.windows.get_mut(i) else { return false };
        if !w.open {
            return false;
        }
        w.open = false;
        true
    }

    pub fn is_open(&self, i: usize) -> bool {
        self.windows.get(i).is_some_and(|w| w.open)
    }

    pub fn number(&self, i: usize) -> Option<i32> {
        self.windows.get(i).map(|w| w.number)
    }

    pub fn len(&self) -> usize {
        self.windows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    pub fn open_count(&self) -> usize {
        self.windows.iter().filter(|w| w.open).count()
    }
}

#[derive(Debug)]
/// Порт `WindowManager`: список окон (порядок = порядок слоёв), панель задач — тот же список.
pub struct Windows {
    list: Vec<Window>,
    data: HashMap<String, AppData>,
    /// Звуки, которые оригинал проигрывает при операциях (`SE_kari`, `SE_window_close`, ...); забирает UI.
    pub sounds: Vec<&'static str>,
    /// Исходные размеры окон, развёрнутых на весь рабочий стол: (x, y, w, h).
    restore: HashMap<String, (f32, f32, f32, f32)>,
    /// `Window2DStorage._preparedWindowDic`: 2D-окна, которые при закрытии не уничтожаются,
    /// а уезжают в хранилище и переиспользуются при следующем открытии.
    storage: Vec<String>,
    /// Закрытые экземпляры из `storage` (аналог `Window2DStorage.StoreWindowInStorage`).
    stored: HashMap<String, (f32, f32, f32, f32)>,
    /// Счётчик `NewWindow`/`Touched`/`Close`: UI гасит туториал, если окно открыли/подняли
    /// уже после его показа (`TooltipManager.Hide()`), и не трогает показанный в том же кадре.
    pub events: u64,
}

impl Default for Windows {
    fn default() -> Self {
        Self::new()
    }
}

impl Windows {
    pub fn new() -> Self {
        // `Window2DParent/Window2DStorage` в сцене: три заранее созданных `WindowBase2D`
        // (`WindowBase2D_Poketter`, `WindowBase2D_JINE`, `WindowBase2D_Egosa`).
        Self {
            list: vec![],
            data: app_data(),
            sounds: vec![],
            restore: HashMap::new(),
            storage: vec!["Poketter".into(), "Jine".into(), "EgosaResult".into()],
            stored: HashMap::new(),
            events: 0,
        }
    }

    pub fn list(&self) -> &[Window] {
        &self.list
    }

    pub fn count(&self) -> usize {
        self.list.len()
    }

    pub fn get(&self, app: &str) -> Option<&Window> {
        self.list.iter().find(|w| w.app == app)
    }

    fn idx(&self, app: &str) -> Option<usize> {
        self.list.iter().position(|w| w.app == app)
    }

    /// `isAppOpen`: окно есть и не свёрнуто/закрыто.
    pub fn is_app_open(&self, app: &str) -> bool {
        self.get(app).is_some_and(|w| !matches!(w.state, State::Minimized | State::Closed))
    }

    pub fn is_app_active(&self, app: &str) -> bool {
        self.is_app_open(app) && self.get(app).is_some_and(|w| w.active)
    }

    /// `ActivateFirst`: активно только верхнее (последнее) окно.
    fn activate_first(&mut self) {
        for w in &mut self.list {
            w.active = false;
        }
        if let Some(w) = self.list.last_mut() {
            w.active = true;
        }
    }

    /// `SetForeground`: окна не ниже слоя `w` опускаются на 1 (в 1..=30), `w` — на передний план (40).
    fn set_foreground(&mut self, i: usize) {
        let order = self.list[i].order;
        for w in &mut self.list {
            if w.order >= order {
                w.order = (w.order - 1).clamp(MIN_ORDER, MAX_ORDER);
            }
        }
        self.list[i].order = FOREGROUND_ORDER;
    }

    /// `NewWindow(app, playSe)`: одноэкземплярные окна поднимаются, а не дублируются.
    /// `None` для приложений без данных (в оригинале это ошибка).
    pub fn new_window(&mut self, app: &str, play_se: bool) -> Option<&Window> {
        if app == "MediaPlayer" {
            if self.idx(app).is_some() {
                self.touched(app);
                return self.get(app);
            }
            self.list.push(Window { app: app.into(), state: State::Opened, order: FOREGROUND_ORDER, active: false, closeable: true, movable: true, kind: WinKind::Normal, task_button: true, x: 0.0, y: 0.0, w: 0.0, h: 0.0, tag: None });
            self.events = self.events.wrapping_add(1);
            self.activate_first();
            return self.list.last();
        }
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            return self.get(app);
        }
        // переиспользование экземпляра из `Window2DStorage` (`PickWindowFromStorage`)
        self.stored.remove(app);
        self.list.push(Window { app: app.into(), state: State::Opened, order: MAX_ORDER, active: false, closeable: true, movable: true, kind: WinKind::Normal, task_button: true, x: d.x, y: d.y, w: d.w, h: d.h, tag: None });
        self.events = self.events.wrapping_add(1);
        if play_se {
            self.sounds.push("SE_kari");
        }
        self.activate_first();
        self.list.last()
    }

    /// Общий путь `NewWindow`-вариантов: рамка/флаги зависят от `kind`.
    fn push_window(&mut self, app: &str, d: &AppData, kind: WinKind, play_se: bool, task_button: bool) -> &Window {
        let (closeable, movable) = match kind {
            WinKind::Normal => (true, true),
            // `Window_Compact._minimize/_maximize == null`, `UnMovable()` — пустой метод
            WinKind::Compact => (true, false),
            // `Window_NoInteractive._close/_minimize/_maximize` не заданы
            WinKind::NoInteractive => (false, false),
        };
        self.stored.remove(app);
        self.list.push(Window {
            app: app.into(),
            state: State::Opened,
            order: MAX_ORDER,
            active: false,
            closeable,
            movable,
            kind,
            task_button,
            x: d.x,
            y: d.y,
            w: d.w,
            h: d.h,
            tag: None,
        });
        self.events = self.events.wrapping_add(1);
        if play_se {
            self.sounds.push("SE_kari");
        }
        self.activate_first();
        self.list.last().expect("только что добавлено")
    }

    /// `WindowManager.NewWindow_Compact`: рамка `Window_Compact` без minimize/maximize.
    /// `make_task_button == false` — у окон Ideon, которые потом сами появляются (`MakeTaskButton`).
    pub fn new_window_compact(&mut self, app: &str, play_se: bool, make_task_button: bool) -> Option<&Window> {
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            return self.get(app);
        }
        Some(self.push_window(app, &d, WinKind::Compact, play_se, make_task_button))
    }

    /// `NewWindow_Compact` с пометкой: в `Ending_Ideon` одновременно живут несколько `KeijibanMini`
    /// (общий `app`, разные экземпляры), их нельзя различить по имени.
    pub fn new_window_compact_tagged(&mut self, app: &str, tag: &str, play_se: bool, make_task_button: bool) -> Option<&Window> {
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            // одноэкземплярное окно уже открыто — помечаем именно его, а не верхнее в списке
            self.touched(app);
            let w = self.get_tagged_or_last_mut(app)?;
            w.tag = Some(tag.to_string());
            return Some(w);
        }
        self.push_window(app, &d, WinKind::Compact, play_se, make_task_button);
        let w = self.list.last_mut()?;
        w.tag = Some(tag.to_string());
        Some(w)
    }

    fn get_tagged_or_last_mut(&mut self, app: &str) -> Option<&mut Window> {
        // после `Touched` нужное окно — последнее; ищем по `app` на случай общего списка
        let i = self.list.iter().rposition(|w| w.app == app)?;
        self.list.get_mut(i)
    }

    /// Найти окно по `app` и пометке (`KeijibanMini` дня 27/`Ending_Ideon`).
    pub fn get_tagged(&self, app: &str, tag: &str) -> Option<&Window> {
        self.list.iter().find(|w| w.app == app && w.tag.as_deref() == Some(tag))
    }

    /// Сдвинуть окно по `app`+`tag` (без клампа — `GenerateWindowOutOfScreen` уводит за экран).
    pub fn move_tagged(&mut self, app: &str, tag: &str, dx: f32, dy: f32) -> bool {
        match self.list.iter_mut().find(|w| w.app == app && w.tag.as_deref() == Some(tag)) {
            Some(w) => { w.x += dx; w.y += dy; true }
            None => false,
        }
    }

    /// Вернуть позицию из `Apps.asset` (противоположность `move_tagged(2000, 2000)`).
    pub fn reset_position_tagged(&mut self, app: &str, tag: &str) -> bool {
        let Some(d) = self.data.get(app) else { return false };
        let (x, y) = (d.x, d.y);
        match self.list.iter_mut().find(|w| w.app == app && w.tag.as_deref() == Some(tag)) {
            Some(w) => { w.x = x; w.y = y; true }
            None => false,
        }
    }

    /// `Touched` для конкретного экземпляра с пометкой.
    pub fn touched_tagged(&mut self, app: &str, tag: &str) {
        let Some(i) = self.list.iter().position(|w| w.app == app && w.tag.as_deref() == Some(tag)) else { return };
        if self.is_app_open("EndingDialog") && app != "EndingDialog" {
            return;
        }
        let w = self.list.remove(i);
        self.list.push(w);
        self.events = self.events.wrapping_add(1);
        let last = self.list.len() - 1;
        self.set_foreground(last);
        self.activate_first();
    }

    /// `WindowManager.NewWindow_NoInteractive`: окно-картинка, кнопки без обработчиков.
    pub fn new_window_nointeractive(&mut self, app: &str) -> Option<&Window> {
        let d = self.data.get(app)?.clone();
        if d.only && self.idx(app).is_some() {
            self.touched(app);
            return self.get(app);
        }
        Some(self.push_window(app, &d, WinKind::NoInteractive, true, true))
    }

    /// `Window2DStorage.IsTargetWindow(AppTypeToData)`: окно этого приложения лежит в хранилище.
    pub fn is_target_window(&self, app: &str) -> bool {
        self.storage.iter().any(|a| a == app)
    }

    /// `Window2DStorage.PickWindowFromStorage`: забрать экземпляр из хранилища.
    pub fn pick_window_from_storage(&mut self, app: &str) -> bool {
        self.stored.remove(app).is_some()
    }

    /// `Window2DStorage.StoreWindowInStorage`: убрать из списка и запомнить позицию (`localPosition = (-3000, 0)`).
    pub fn store_window_in_storage(&mut self, app: &str) -> bool {
        if !self.is_target_window(app) {
            return false;
        }
        let Some(i) = self.idx(app) else { return false };
        let w = &self.list[i];
        self.stored.insert(app.to_string(), (w.x, w.y, w.w, w.h));
        self.list.remove(i);
        self.activate_first();
        true
    }

    /// Экземпляр уже уехал в хранилище (для проверок `StoreWindowInStorage`).
    pub fn was_stored(&self, app: &str) -> bool {
        self.stored.contains_key(app)
    }

    /// `Touched`: поднять окно наверх (свёрнутое — развернуть). Игнорируется, пока открыт `EndingDialog`.
    pub fn touched(&mut self, app: &str) {
        let Some(i) = self.idx(app) else { return };
        if self.is_app_open("EndingDialog") && app != "EndingDialog" {
            return;
        }
        if self.list[i].state == State::Minimized {
            self.pop(app);
        }
        let i = self.idx(app).unwrap();
        let w = self.list.remove(i);
        self.list.push(w);
        self.events = self.events.wrapping_add(1);
        let last = self.list.len() - 1;
        self.set_foreground(last);
        self.activate_first();
    }

    pub fn close(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            // `Window2D.Close`: подготовленный экземпляр уезжает в `Window2DStorage`, а не уничтожается
            if self.is_target_window(app) {
                let w = &self.list[i];
                self.stored.insert(app.to_string(), (w.x, w.y, w.w, w.h));
            }
            self.list.remove(i);
            self.events = self.events.wrapping_add(1);
            self.sounds.push("SE_window_close");
            self.activate_first();
        }
    }

    /// Кнопка «развернуть»: окно занимает весь рабочий стол над панелью задач, повторное нажатие возвращает размер.
    pub fn toggle_maximize(&mut self, app: &str) -> bool {
        let Some(i) = self.idx(app) else { return false };
        if let Some((x, y, w, h)) = self.restore.remove(app) {
            let win = &mut self.list[i];
            (win.x, win.y, win.w, win.h) = (x, y, w, h);
        } else {
            // `WindowTweens.maximize`: 1440×1030, localMove (0,1080); `maximizeWindow2D`: 1440×1030,
            // localMove (0,0) — 2D-окно растёт из центра, а не уезжает вверх за край экрана.
            let is2d = self.data.get(app).is_some_and(|d| d.is2d);
            let win = &mut self.list[i];
            self.restore.insert(app.to_string(), (win.x, win.y, win.w, win.h));
            if is2d {
                (win.x, win.y, win.w, win.h) = (0.0, 0.0, 1440.0, 1030.0);
            } else {
                (win.x, win.y, win.w, win.h) = (0.0, CANVAS.1, 1436.0, CANVAS.1 - 48.0);
            }
        }
        self.touched(app);
        true
    }

    /// Сдвиг окна перетаскиванием за заголовок (`DraggableObject`); неподвижные (`UnMovable`) не двигаются.
    /// `RectTransform.DOLocalMove` окна (`EventKakusinikuru`: `DOLocalMoveX/Y(591, 852)`, абсолют, 0.05 с) —
    /// окно веб-камеры встаёт так, что целиком накрывает секретный ярлык「ひみつのこと.txt」.
    pub fn place_window(&mut self, app: &str, x: f32, y: f32) -> bool {
        match self.idx(app) {
            Some(i) => { self.list[i].x = x; self.list[i].y = y; true }
            None => false,
        }
    }

    /// `Window.ResetSize` (в `EventKakusinikuru` вместе с `DOScale(1)`): растянутое окно возвращается
    /// к исходному размеру из `Apps.asset` — как бы игрок ни менял его перед наведением на секретный ярлык.
    /// Запись «развёрнуто» сбрасывается: в оригинале после `ResetSize` окно де-факто уже не maximized.
    pub fn reset_size(&mut self, app: &str) -> bool {
        match self.idx(app) {
            Some(i) => {
                if let Some(a) = self.data.get(app) {
                    self.list[i].w = a.w;
                    self.list[i].h = a.h;
                }
                self.restore.remove(app);
                true
            }
            None => false,
        }
    }

    /// `MovableObject.AdjustPosition` / `MovableObject2D.SetHomingPos`: предел перетаскивания окна.
    /// Обычное окно — целиком в видимой области `1920×1080` (иначе его часть уезжает за холст:
    /// в полноэкранном режиме там чёрная полоса); снизу остаётся 60 px под панель задач.
    /// 2D-окно — центр в `±(parent − size)/2`, то есть целиком внутри `Window2DParent`.
    /// Позиция округляется, как `Mathf.Round`.
    pub fn clamp_position(is2d: bool, w: f32, h: f32, x: f32, y: f32) -> (f32, f32) {
        if is2d {
            let hw = ((PARENT2D.0 - w) / 2.0).max(0.0);
            let hh = ((PARENT2D.1 - h) / 2.0).max(0.0);
            (x.clamp(-hw, hw).round(), y.clamp(-hh, hh).round())
        } else {
            let x_max = (CANVAS.0 - w).max(0.0);
            let y_max = (CANVAS.1 - h).max(BORDER_BOTTOM);
            (x.clamp(0.0, x_max).round(), y.clamp(BORDER_BOTTOM, y_max).round())
        }
    }

    /// Окно после ресайза обязано остаться в пределах родителя: позиция клампится как при drag,
    /// а размер подрезается у края, выехавшего за границу (противоположный край остаётся на месте).
    fn fit_resize(x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        let (x, y) = Self::clamp_position(false, w, h, x, y);
        let w = w.min((CANVAS.0 - x).max(MIN_W));
        let h = h.min(y.max(MIN_H));
        (x, y, w, h)
    }

    pub fn move_window(&mut self, app: &str, dx: f32, dy: f32) -> bool {
        let Some(i) = self.idx(app) else { return false };
        if !self.list[i].movable {
            return false;
        }
        let is2d = self.data.get(app).is_some_and(|d| d.is2d);
        let (w, h) = (self.list[i].w, self.list[i].h);
        let (x, y) = Self::clamp_position(is2d, w, h, self.list[i].x + dx, self.list[i].y + dy);
        self.list[i].x = x;
        self.list[i].y = y;
        true
    }

    /// Растяжение за край/угол (`MoveAndScalableObject.OnResize` / `RectSizeChangerFromCursorPostion`):
    /// `orig` — геометрия окна в начале перетаскивания, `(tdx, tdy)` — полный сдвиг курсора с тех пор
    /// (в единицах окна, Y вверх). Противоположный край стоит на месте, размер не меньше `MIN_W`×`MIN_H`.
    /// Обычное окно с `UnMovable` не растягивается (`if (_isMovable)`), 2D-окно — растягивается.
    /// Минимальный размер, при котором содержимое окна ещё читается. `TaskManager` в префабе
    /// рассчитан на 400×357: при меньшей ширине подписи/балун `GraphManager` режутся краем окна.
    fn min_size(app: &str) -> (f32, f32) {
        match app {
            "TaskManager" => (400.0, 357.0),
            _ => (MIN_W, MIN_H),
        }
    }

    pub fn resize_window(&mut self, app: &str, orig: (f32, f32, f32, f32), edge: Edge, tdx: f32, tdy: f32, is2d: bool) -> bool {
        let Some(i) = self.idx(app) else { return false };
        if !is2d && !self.list[i].movable {
            return false;
        }
        let win = &mut self.list[i];
        let (x, y, w, h) = if is2d {
            let (mut x, mut y, mut w, mut h) = edge.apply(orig, tdx, tdy, true);
            // окно не должно стать больше `Window2DParent` — иначе его не удержать в границах
            w = w.min(PARENT2D.0);
            h = h.min(PARENT2D.1);
            (x, y) = Self::clamp_position(true, w, h, x, y);
            (x, y, w, h)
        } else {
            let (x, y, w, h) = edge.apply(orig, tdx, tdy, false);
            Self::fit_resize(x, y, w, h)
        };
        let (mw, mh) = Self::min_size(app);
        if w + 0.01 < mw || h + 0.01 < mh {
            return false;
        }
        (win.x, win.y, win.w, win.h) = (x, y, w, h);
        true
    }

    /// `CloseApp`: закрывает только открытое окно.
    pub fn close_app(&mut self, app: &str) {
        if self.is_app_open(app) {
            self.close(app);
        }
    }

    /// Крестик в заголовке окна. У веб-камеры он не закрывает окно: в оригинале на кнопку повешен `Event_WebCamAngry`,
    /// который возвращает окно Аме, поэтому в порте крестик просто сворачивает его (`MinifyApp`).
    pub fn close_button(&mut self, app: &str) {
        if app == "Webcam" {
            self.minify_app(app);
        } else {
            self.close_app(app);
        }
    }

    pub fn minimize(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].state = State::Minimized;
            self.sounds.push("SE_pirodown");
        }
    }

    /// `MinifyApp`.
    pub fn minify_app(&mut self, app: &str) {
        if self.is_app_open(app) {
            self.minimize(app);
        }
    }

    pub fn pop(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].state = State::Opened;
            self.sounds.push("SE_kari");
        }
    }

    pub fn uncloseable(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].closeable = false;
        }
    }

    pub fn closeable(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].closeable = true;
        }
    }

    pub fn unmovable(&mut self, app: &str) {
        if let Some(i) = self.idx(app) {
            self.list[i].movable = false;
        }
    }

    /// `CleanOnCommand`: закрыть всё, кроме веб-камеры, диспетчера задач и плеера
    /// (и `Keijiban` для 2ch / `Dinder` для знакомств).
    pub fn clean_on_command(&mut self, is_2ch: bool, is_deai: bool) {
        let keep = |app: &str| {
            matches!(app, "Webcam" | "TaskManager" | "MediaPlayer") || (is_2ch && app == "Keijiban") || (is_deai && app == "Dinder")
        };
        let kill: Vec<String> = self.list.iter().filter(|w| !keep(&w.app)).map(|w| w.app.clone()).collect();
        for a in kill {
            self.close(&a);
        }
    }

    pub fn clean_all(&mut self) {
        let all: Vec<String> = self.list.iter().map(|w| w.app.clone()).collect();
        for a in all {
            self.close(&a);
        }
    }

    /// `Clean`: свернуть Poketter, вернуть веб-камеру (если нет мини-камеры).
    pub fn clean(&mut self) {
        self.minify_app("Poketter");
        if !self.is_app_open("WebcamMini") {
            self.new_window("Webcam", true);
        }
    }

    /// `OpenBasicWindow`: диспетчер задач (кроме хоррора) и веб-камера без звука.
    pub fn open_basic_window(&mut self, horror: bool) {
        if !horror {
            self.new_window("TaskManager", false);
        }
        self.new_window("Webcam", false);
    }

    /// `CleanOnLoad`.
    pub fn clean_on_load(&mut self, horror: bool) {
        self.clean_all();
        self.open_basic_window(horror);
    }

    /// `Window2D.setRandomPosition`: `x ∈ [0, W−w]`, `y ∈ [h, H]`.
    pub fn random_position(w: f32, h: f32, roll: &mut dyn FnMut(u32) -> u32) -> (f32, f32) {
        let x = roll(((CANVAS.0 - w).max(1.0)) as u32) as f32;
        let y = h + roll(((CANVAS.1 - h).max(1.0)) as u32) as f32;
        (x, y)
    }

    /// Открыть окно и поставить его в случайную позицию (`NewWindow(app).setRandomPosition()`).
    pub fn new_window_random(&mut self, app: &str, roll: &mut dyn FnMut(u32) -> u32) -> bool {
        let Some(w) = self.new_window(app, false) else { return false };
        let (pos, size) = ((w.x, w.y), (w.w, w.h));
        let _ = pos;
        let (x, y) = Self::random_position(size.0, size.1, roll);
        if let Some(last) = self.list.last_mut() {
            last.x = x;
            last.y = y;
        }
        true
    }

    /// `Window.setRandomPosition` (обычное окно): `x ∈ [0, 1436−w]`, `y ∈ [h, 1080]` в координатах `WindowParent`.
    pub fn random_window_position(w: f32, h: f32, roll: &mut dyn FnMut(u32) -> u32) -> (f32, f32) {
        let x = roll(((BORDER_W - w).max(1.0)) as u32) as f32;
        let y = h + roll(((BORDER_H - h).max(1.0)) as u32) as f32;
        (x, y)
    }

    /// `NewWindow(app).setRandomPosition()` с пометкой экземпляра: три `KeijibanMini` дня 27
    /// делят один `app`, но показывают разные треды (`KitsuneView.UpdateContents(0/1/2)`).
    pub fn new_window_tagged(&mut self, app: &str, tag: &str, roll: &mut dyn FnMut(u32) -> u32) -> Option<&Window> {
        self.new_window(app, false)?;
        let (w, h) = self.list.last().map_or((0.0, 0.0), |w| (w.w, w.h));
        let (x, y) = Self::random_window_position(w, h, roll);
        let last = self.list.last_mut()?;
        last.tag = Some(tag.to_string());
        last.x = x;
        last.y = y;
        Some(last)
    }

    /// `Event_AyasiiSystem_Crasher`: `n` окон `CrashNakami` по экрану. Возвращает, сколько открыто.
    pub fn crash_burst(&mut self, n: usize, roll: &mut dyn FnMut(u32) -> u32) -> usize {
        (0..n).filter(|_| self.new_window_random("CrashNakami", roll)).count()
    }

    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_data_matches_assets() {
        let d = app_data();
        // 91 записей в `Apps.asset`, но 7 `appType` повторяются — остаётся первая
        assert_eq!(d.len(), 84);
        assert_eq!(app_types().len(), 92);
        let w = &d["Webcam"];
        assert_eq!((w.w, w.h, w.only), (716.0, 508.0, true));
        for app in d.keys() {
            assert!(app_types().contains(app), "{app}");
        }
    }

    #[test]
    fn bank_and_broadcast_windows_keep_assets_rects() {
        let d = app_data();
        // `Apps.asset`: окно «Превращение» и окно стрима — размеры и позиция из данных, не на весь экран
        let b = &d["Bank"];
        assert_eq!((b.x, b.y, b.w, b.h), (353.0, 850.0, 740.0, 540.0));
        let s = &d["Broadcast"];
        assert_eq!((s.x, s.y, s.w, s.h), (48.0, 1030.0, 1346.0, 952.0));
        assert!(s.w < CANVAS.0 && s.h < CANVAS.1, "окно стрима не полноэкранное");
        let mut w = Windows::new();
        let b = w.new_window("Bank", false).unwrap();
        assert_eq!((b.x, b.y, b.w, b.h), (353.0, 850.0, 740.0, 540.0));
        let s = w.new_window("Broadcast", false).unwrap();
        assert_eq!((s.x, s.y, s.w, s.h), (48.0, 1030.0, 1346.0, 952.0));
    }

    #[test]
    fn single_instance_windows_are_raised_not_duplicated() {
        let mut w = Windows::new();
        w.new_window("Webcam", true);
        w.new_window("Jine", true);
        w.new_window("Webcam", true);
        assert_eq!(w.count(), 2);
        assert_eq!(w.list().last().unwrap().app, "Webcam", "поднято наверх");
        assert!(w.is_app_active("Webcam") && !w.is_app_active("Jine"));
        assert_eq!(w.get("Webcam").unwrap().order, FOREGROUND_ORDER);
        assert!(w.get("Jine").unwrap().order <= MAX_ORDER);
        // первое открытие даёт звук, повторное «поднятие» — нет
        assert_eq!(w.take_sounds(), vec!["SE_kari", "SE_kari"]);
        assert!(w.new_window("NoSuchApp", true).is_none());
        // MediaPlayer — одиночка вне таблицы данных
        w.new_window("MediaPlayer", true);
        w.new_window("MediaPlayer", true);
        assert_eq!(w.list().iter().filter(|x| x.app == "MediaPlayer").count(), 1);
    }

    #[test]
    fn maximize_toggles_and_restores() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let before = { let a = w.get("Asobu").unwrap(); (a.x, a.y, a.w, a.h) };
        assert!(w.toggle_maximize("Asobu"));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y, a.w, a.h), (0.0, CANVAS.1, 1436.0, CANVAS.1 - 48.0));
        assert!(w.toggle_maximize("Asobu"));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y, a.w, a.h), before, "размер возвращается");
        assert!(!w.toggle_maximize("Nope"));
    }

    #[test]
    fn dragging_moves_only_movable_windows() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let (x0, y0) = { let a = w.get("Asobu").unwrap(); (a.x, a.y) };
        assert!(w.move_window("Asobu", 10.0, -5.0));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y), (x0 + 10.0, y0 - 5.0));
        w.unmovable("Asobu");
        assert!(!w.move_window("Asobu", 1.0, 1.0), "UnMovable окно не двигается");
        assert!(!w.move_window("Nope", 1.0, 1.0));
    }

    fn edge(l: bool, r: bool, t: bool, b: bool) -> Edge {
        Edge { left: l, right: r, top: t, bottom: b }
    }

    #[test]
    fn resize_keeps_opposite_edge_fixed() {
        // обычное окно: x — левый край, y — верх (Y вверх), низ = y - h
        let o = (100.0, 500.0, 300.0, 200.0);
        assert_eq!(edge(false, true, false, false).apply(o, 50.0, 7.0, false), (100.0, 500.0, 350.0, 200.0), "правый край: растёт ширина");
        assert_eq!(edge(true, false, false, false).apply(o, -40.0, 0.0, false), (60.0, 500.0, 340.0, 200.0), "левый край сдвигает x, правый стоит");
        assert_eq!(edge(false, false, true, false).apply(o, 0.0, 30.0, false), (100.0, 530.0, 300.0, 230.0), "верхний край вверх");
        assert_eq!(edge(false, false, false, true).apply(o, 0.0, -30.0, false), (100.0, 500.0, 300.0, 230.0), "нижний край вниз: верх на месте");
        let (x, y, w, h) = edge(true, false, true, false).apply(o, 10.0, 10.0, false); // левый верхний угол
        assert_eq!((x, y, w, h), (110.0, 510.0, 290.0, 210.0));
        assert_eq!((x + w, y - h), (400.0, 300.0), "правый нижний угол не сдвинулся");
        // 2D-окно: x, y — центр
        let o2 = (0.0, 0.0, 400.0, 200.0);
        assert_eq!(edge(false, true, false, false).apply(o2, 100.0, 0.0, true), (50.0, 0.0, 500.0, 200.0));
        assert_eq!(edge(true, false, false, false).apply(o2, -100.0, 0.0, true), (-50.0, 0.0, 500.0, 200.0));
        assert_eq!(edge(false, false, true, false).apply(o2, 0.0, 40.0, true), (0.0, 20.0, 400.0, 240.0));
        assert_eq!(edge(false, false, false, true).apply(o2, 0.0, -40.0, true), (0.0, -20.0, 400.0, 240.0));
    }

    #[test]
    fn resize_respects_minimum_size_and_fixed_edge() {
        let o = (100.0, 500.0, 300.0, 200.0);
        // тянем правый край далеко влево: ширина не меньше 120, левый край на месте
        assert_eq!(edge(false, true, false, false).apply(o, -1000.0, 0.0, false), (100.0, 500.0, MIN_W, 200.0));
        // левый край далеко вправо: правый (x = 400) остаётся на месте
        let (x, _, w, _) = edge(true, false, false, false).apply(o, 1000.0, 0.0, false);
        assert_eq!((x, w), (400.0 - MIN_W, MIN_W));
        // верх вниз за низ: высота 60, низ (y = 300) на месте
        let (_, y, _, h) = edge(false, false, true, false).apply(o, 0.0, -1000.0, false);
        assert_eq!((y, h), (300.0 + MIN_H, MIN_H));
        // низ вверх: верх на месте
        let (_, y, _, h) = edge(false, false, false, true).apply(o, 0.0, 1000.0, false);
        assert_eq!((y, h), (500.0, MIN_H));
        // 2D: тоже 120×60, противоположные края стоят
        let (x, y, w, h) = edge(true, false, false, true).apply((0.0, 0.0, 400.0, 200.0), 1000.0, 1000.0, true);
        assert_eq!((w, h), (MIN_W, MIN_H));
        assert_eq!((x + w / 2.0, y + h / 2.0), (200.0, 100.0), "правый верхний угол не сдвинулся");
        // абсолютный сдвиг от исходной геометрии: возврат курсора возвращает размер (без дрейфа)
        assert_eq!(edge(false, true, false, false).apply(o, 0.0, 0.0, false), o);
    }

    #[test]
    fn resize_zones_follow_prefab_geometry() {
        let (w, h) = (300.0, 200.0);
        let hit = |x, y| Edge::hit(false, w, h, x, y);
        assert_eq!(hit(150.0, 100.0), None, "середина окна — не зона");
        assert_eq!(hit(w + 3.0, 100.0), Some(edge(false, true, false, false)), "правое ребро: 8 px по границе");
        assert_eq!(hit(w + 6.0, 100.0), None);
        assert_eq!(hit(-3.0, 100.0), Some(edge(true, false, false, false)));
        assert_eq!(hit(150.0, h + 3.0), Some(edge(false, false, true, false)));
        assert_eq!(hit(150.0, -3.0), Some(edge(false, false, false, true)));
        assert_eq!(hit(w + 8.0, h + 8.0), Some(edge(false, true, true, false)), "угол 20×20 приоритетнее ребра");
        assert_eq!(hit(-8.0, -8.0), Some(edge(true, false, false, true)));
        assert_eq!(hit(5.0, h - 5.0), Some(edge(true, false, true, false)));
        assert_eq!(hit(w - 5.0, 5.0), Some(edge(false, true, false, true)));
        // 2D: зоны шире (рёбра/углы по 40), верх выступает над окном на 22
        let hit2 = |x, y| Edge::hit(true, w, h, x, y);
        assert_eq!(hit2(150.0, 100.0), None);
        assert_eq!(hit2(150.0, h + 15.0), Some(edge(false, false, true, false)));
        assert_eq!(hit2(w + 15.0, 100.0), Some(edge(false, true, false, false)));
        assert_eq!(hit2(w, h), Some(edge(false, true, true, false)));
        assert_eq!(hit2(0.0, 0.0), Some(edge(true, false, false, true)));
        assert_eq!(hit2(150.0, 20.0), Some(edge(false, false, false, true)));
    }

    #[test]
    fn resize_cursor_kinds() {
        assert_eq!(edge(true, false, false, false).cursor_kind(), 0);
        assert_eq!(edge(false, false, true, false).cursor_kind(), 1);
        assert_eq!(edge(true, false, false, true).cursor_kind(), 2);
        assert_eq!(edge(false, true, true, false).cursor_kind(), 2);
        assert_eq!(edge(true, false, true, false).cursor_kind(), 3);
        assert_eq!(edge(false, true, false, true).cursor_kind(), 3);
    }

    #[test]
    fn resize_window_updates_model_and_obeys_unmovable() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let o = { let a = w.get("Asobu").unwrap(); (a.x, a.y, a.w, a.h) };
        assert!(w.resize_window("Asobu", o, edge(false, true, false, true), 20.0, -10.0, false));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y, a.w, a.h), (o.0, o.1, o.2 + 20.0, o.3 + 10.0));
        // повторный вызов с той же исходной геометрией не копит сдвиг
        w.resize_window("Asobu", o, edge(false, true, false, true), 20.0, -10.0, false);
        assert_eq!(w.get("Asobu").unwrap().w, o.2 + 20.0);
        w.unmovable("Asobu");
        assert!(!w.resize_window("Asobu", o, edge(false, true, false, false), 5.0, 0.0, false), "UnMovable: обычное окно не растягивается");
        assert!(w.resize_window("Asobu", o, edge(false, true, false, false), 5.0, 0.0, true), "2D-окно растягивается всегда");
        assert!(!w.resize_window("Nope", o, edge(false, true, false, false), 5.0, 0.0, false));
    }

    #[test]
    fn dragging_clamps_window_inside_parent() {
        // обычное окно: целиком в видимой области 1920×1080, снизу 60 px под панель задач
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let (aw, ah) = { let a = w.get("Asobu").unwrap(); (a.w, a.h) };
        assert!(w.move_window("Asobu", 5000.0, 5000.0));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y), ((CANVAS.0 - aw).round(), (CANVAS.1 - ah).round()), "правый/верхний предел");
        assert!(a.x + a.w <= CANVAS.0 + 0.01 && a.y + a.h <= CANVAS.1 + 0.01, "окно не уезжает за холст");
        assert!(w.move_window("Asobu", -5000.0, -5000.0));
        let a = w.get("Asobu").unwrap();
        assert_eq!((a.x, a.y), (0.0, 60.0), "левый/нижний предел");
        // 2D-окно: `MovableObject2D.SetHomingPos` — центр в ±(parent − size)/2, окно целиком внутри
        w.new_window("Poketter", false);
        assert!(w.move_window("Poketter", 9999.0, 9999.0));
        let p = w.get("Poketter").unwrap();
        let hw = ((PARENT2D.0 - p.w) / 2.0).round();
        let hh = ((PARENT2D.1 - p.h) / 2.0).round();
        assert_eq!((p.x, p.y), (hw, hh));
        // округление центра может вывести край на полпикселя за границу — как `Mathf.Round` оригинала
        assert!(p.x + p.w / 2.0 <= PARENT2D.0 / 2.0 + 0.51 && p.y + p.h / 2.0 <= PARENT2D.1 / 2.0 + 0.51);
        assert!(w.move_window("Poketter", -9999.0, -9999.0));
        let p = w.get("Poketter").unwrap();
        assert_eq!((p.x, p.y), (-hw, -hh));
        assert!(p.x - p.w / 2.0 >= -PARENT2D.0 / 2.0 - 0.51 && p.y - p.h / 2.0 >= -PARENT2D.1 / 2.0 - 0.51);
        // несколько мелких шагов упираются в ту же границу
        for _ in 0..100 {
            w.move_window("Asobu", 50.0, 0.0);
        }
        assert_eq!(w.get("Asobu").unwrap().x, (CANVAS.0 - aw).round());
    }

    #[test]
    fn resize_keeps_window_inside_parent() {
        let mut w = Windows::new();
        w.new_window("Asobu", false);
        let o = { let a = w.get("Asobu").unwrap(); (a.x, a.y, a.w, a.h) };
        // левый край далеко влево: окно подрезается, левая граница не уходит за экран
        assert!(w.resize_window("Asobu", o, edge(true, false, false, false), -5000.0, 0.0, false));
        let a = w.get("Asobu").unwrap();
        assert_eq!(a.x, 0.0);
        assert!(a.x + a.w <= CANVAS.0 + 0.01, "{a:?}");
        // правый край вправо: ширина упирается в правую границу
        assert!(w.resize_window("Asobu", o, edge(false, true, false, false), 5000.0, 0.0, false));
        let a = w.get("Asobu").unwrap();
        assert!((a.x + a.w - CANVAS.0).abs() < 0.01, "{a:?}");
        // низ вниз: окно не уезжает под нижний край
        assert!(w.resize_window("Asobu", o, edge(false, false, false, true), 0.0, -5000.0, false));
        let a = w.get("Asobu").unwrap();
        assert!(a.y - a.h >= -0.01, "{a:?}");
        // верх вверх: верх не выше холста
        assert!(w.resize_window("Asobu", o, edge(false, false, true, false), 0.0, 5000.0, false));
        let a = w.get("Asobu").unwrap();
        assert!(a.y <= 1080.0 + 0.01 && a.y - a.h >= -0.01, "{a:?}");
        // 2D: после ресайза центр остаётся в границах `Window2DParent`
        w.new_window("Poketter", false);
        let o = { let p = w.get("Poketter").unwrap(); (p.x, p.y, p.w, p.h) };
        assert!(w.resize_window("Poketter", o, edge(true, false, true, false), -5000.0, 5000.0, true));
        let p = w.get("Poketter").unwrap();
        assert!(p.x - p.w / 2.0 >= -PARENT2D.0 / 2.0 - 0.01 && p.y + p.h / 2.0 <= PARENT2D.1 / 2.0 + 0.01, "{p:?}");
        assert!(p.w >= MIN_W && p.h >= MIN_H);
    }

    #[test]
    fn minimize_pop_and_close_rules() {
        let mut w = Windows::new();
        w.new_window("Poketter", false);
        w.new_window("Jine", false);
        w.minify_app("Jine");
        assert!(!w.is_app_open("Jine"));
        w.minify_app("Jine"); // уже свёрнуто — ничего
        assert_eq!(w.take_sounds(), vec!["SE_pirodown"]);
        w.touched("Jine"); // разворачивает и поднимает
        assert!(w.is_app_open("Jine"));
        assert_eq!(w.list().last().unwrap().app, "Jine");
        w.close_app("Poketter");
        assert!(w.get("Poketter").is_none());
        w.close_app("Poketter"); // повторно — тихо
        assert!(w.take_sounds().contains(&"SE_window_close"));
        w.uncloseable("Jine");
        assert!(!w.get("Jine").unwrap().closeable);
        w.closeable("Jine");
        w.unmovable("Jine");
        assert!(w.get("Jine").unwrap().closeable && !w.get("Jine").unwrap().movable);
    }

    #[test]
    fn webcam_close_button_minimizes_and_keeps_window() {
        let mut w = Windows::new();
        w.new_window("Webcam", false);
        w.new_window("TaskManager", false);
        w.new_window("Jine", false);
        w.close_button("Webcam");
        let wc = w.get("Webcam").expect("окно веб-камеры остаётся в списке");
        assert_eq!(wc.state, State::Minimized);
        assert!(!w.is_app_open("Webcam"), "свёрнутая веб-камера не считается открытой");
        assert_eq!(w.count(), 3, "крестик не удаляет окно из панели задач");
        // остальные окна крестик закрывает как обычно (TaskManager в оригинале не в списке исключений CloseApp)
        w.close_button("TaskManager");
        assert!(w.get("TaskManager").is_none());
        w.close_button("Jine");
        assert!(w.get("Jine").is_none());
    }

    #[test]
    fn clean_on_command_keeps_core_windows() {
        let mut w = Windows::new();
        for a in ["Webcam", "TaskManager", "Jine", "Poketter", "Keijiban", "Dinder"] {
            w.new_window(a, false);
        }
        w.clean_on_command(false, false);
        let left: Vec<_> = w.list().iter().map(|x| x.app.as_str()).collect();
        assert_eq!(left, vec!["Webcam", "TaskManager"]);
        let mut w = Windows::new();
        for a in ["Webcam", "Keijiban", "Dinder", "Jine"] {
            w.new_window(a, false);
        }
        w.clean_on_command(true, false);
        assert_eq!(w.list().iter().map(|x| x.app.as_str()).collect::<Vec<_>>(), vec!["Webcam", "Keijiban"]);
        w.new_window("Dinder", false);
        w.clean_on_command(false, true);
        assert_eq!(w.list().iter().map(|x| x.app.as_str()).collect::<Vec<_>>(), vec!["Webcam", "Dinder"]);
    }

    #[test]
    fn basic_clean_and_load() {
        let mut w = Windows::new();
        w.open_basic_window(false);
        assert_eq!(w.count(), 2);
        w.clean_on_load(true); // хоррор: без диспетчера задач
        assert_eq!(w.list().iter().map(|x| x.app.as_str()).collect::<Vec<_>>(), vec!["Webcam"]);
        w.new_window("Poketter", false);
        w.minify_app("Webcam");
        w.clean(); // Poketter свёрнут, Webcam возвращён
        assert!(!w.is_app_open("Poketter"));
        assert!(w.is_app_open("Webcam") || w.count() > 1);
        w.clean_all();
        assert_eq!(w.count(), 0);
    }

    #[test]
    fn random_position_stays_on_canvas_and_crash_burst_opens_many() {
        let (x, y) = Windows::random_position(512.0, 325.0, &mut |_| 0);
        assert_eq!((x, y), (0.0, 325.0));
        let (x, y) = Windows::random_position(512.0, 325.0, &mut |n| n - 1);
        assert_eq!((x, y), (CANVAS.0 - 512.0 - 1.0, CANVAS.1 - 1.0));
        let mut w = Windows::new();
        let mut seq = 7u32;
        let n = w.crash_burst(30, &mut |m| {
            seq = seq.wrapping_mul(1103515245).wrapping_add(12345);
            (seq >> 8) % m.max(1)
        });
        assert_eq!(n, 30);
        assert_eq!(w.list().iter().filter(|x| x.app == "CrashNakami").count(), 30, "CrashNakami — не одиночное окно");
        for c in w.list() {
            assert!(c.x >= 0.0 && c.x + c.w <= CANVAS.0 && c.y >= c.h && c.y <= CANVAS.1, "{c:?}");
        }
        let distinct: std::collections::HashSet<(i32, i32)> = w.list().iter().map(|c| (c.x as i32, c.y as i32)).collect();
        assert!(distinct.len() > 20, "позиции случайны");
        assert_eq!(w.take_sounds().len(), 0, "без звука открытия");
    }

    #[test]
    fn ending_dialog_blocks_touch() {
        let mut w = Windows::new();
        w.new_window("Webcam", false);
        w.new_window("Jine", false);
        w.new_window("EndingDialog", false);
        w.touched("Webcam");
        assert_eq!(w.list().last().unwrap().app, "EndingDialog", "пока открыт EndingDialog остальные не поднимаются");
        w.touched("EndingDialog");
        assert_eq!(w.list().last().unwrap().app, "EndingDialog");
    }

    #[test]
    fn compact_window_has_close_only_and_does_not_move() {
        let mut w = Windows::new();
        let c = w.new_window_compact("Asobu", false, false).expect("окно из Apps.asset");
        assert_eq!(c.kind, WinKind::Compact);
        assert!(c.closeable, "`Window_Compact` умеет закрываться");
        assert!(!c.movable, "`Window_Compact.UnMovable()` — пустой метод, края/хедер не двигают окно");
        assert!(!c.task_button, "makeTaskButton: false");
        assert_eq!(w.take_sounds(), Vec::<&str>::new(), "playSe: false");
        // isOnly-приложение поднимается, а не дублируется
        w.new_window_compact("Asobu", true, true);
        assert_eq!(w.count(), 1);
        assert_eq!(w.take_sounds(), Vec::<&str>::new(), "повторное открытие — `Touched` без нового окна и без SE");
        assert_eq!(w.get("Asobu").unwrap().kind, WinKind::Compact);
    }

    #[test]
    fn nointeractive_window_blocks_close_and_drag() {
        let mut w = Windows::new();
        let n = w.new_window_nointeractive("PillPuron_Horror").expect("окно из Apps.asset");
        assert_eq!(n.kind, WinKind::NoInteractive);
        assert!(!n.closeable && !n.movable);
        assert!(n.task_button, "NewWindow_NoInteractive создаёт кнопку панели задач");
        assert_eq!(w.take_sounds(), vec!["SE_kari"], "NewWindow_NoInteractive всегда играет SE_kari");
        assert!(!w.move_window("PillPuron_Horror", 10.0, 10.0), "UnMovable: сдвиг отклонён");
        // `PillPuron_Horror` — `isOnly: false`: `NewWindow_NoInteractive` создаёт второй экземпляр,
        // как и оригинал (`if (appdata.isOnly)` не срабатывает)
        w.new_window_nointeractive("PillPuron_Horror");
        assert_eq!(w.count(), 2);
        assert!(w.list().iter().all(|x| x.kind == WinKind::NoInteractive));
    }

    #[test]
    fn cached_window_store_pops_each_once_like_horror_day3() {
        // `Scenario_horror_day3_day`: `Pop()` → `Open()` → `ExecNumberEvent(eye)` для eye 1..=22
        let mut store = CachedWindowStore::new(&vec!["ImageViewer"; 22]);
        assert_eq!(store.len(), 22);
        let mut opened = vec![];
        for eye in 1..=22 {
            let i = store.pop().expect("свободное окно");
            assert!(store.open(i, eye));
            assert_eq!(store.number(i), Some(eye));
            assert!(store.is_open(i));
            opened.push(i);
        }
        assert_eq!(store.pop(), None, "все 22 открыты — свободных нет");
        assert_eq!(store.open_count(), 22);
        // `ChachedWindowObject.Close`: окно прячется, но остаётся в пуле и может открыться снова
        assert!(store.close(opened[0]));
        assert!(!store.is_open(opened[0]));
        assert_eq!(store.open_count(), 21);
        assert_eq!(store.pop(), Some(opened[0]));
        assert!(store.open(opened[0], 99));
        assert_eq!(store.number(opened[0]), Some(99));
        assert!(!store.close(999));
        assert!(!store.open(999, 1));
    }

    #[test]
    fn window2d_storage_reopens_prepared_instances() {
        let mut w = Windows::new();
        for app in ["Poketter", "Jine", "EgosaResult"] {
            assert!(w.is_target_window(app), "{app} подготовлен в Window2DStorage");
        }
        assert!(!w.is_target_window("Asobu"));
        w.new_window("Poketter", false);
        assert_eq!(w.count(), 1);
        w.close("Poketter");
        assert_eq!(w.count(), 0, "как и оригинал, закрытое окно уходит из WindowList");
        assert!(w.was_stored("Poketter"), "экземпляр сохранён в Window2DStorage");
        assert!(w.take_sounds().contains(&"SE_window_close"));
        // следующее открытие забирает экземпляр из хранилища
        assert!(w.pick_window_from_storage("Poketter"), "PickWindowFromStorage нашёл окно");
        w.new_window("Poketter", false);
        assert_eq!(w.count(), 1);
        assert!(!w.was_stored("Poketter"));
        // обычное окно не кэшируется
        w.new_window("Asobu", false);
        w.close("Asobu");
        assert!(!w.was_stored("Asobu"));
        // StoreWindowInStorage напрямую (например, закрытие через `Window2D.Close`)
        w.new_window("Jine", false);
        assert!(w.store_window_in_storage("Jine"));
        assert_eq!(w.count(), 1, "осталось открытое Poketter");
        assert!(!w.is_app_open("Jine"));
        assert!(w.was_stored("Jine"));
        assert!(!w.store_window_in_storage("Asobu"));
    }

    /// `TaskManager` рассчитан на 400×357: меньше — подписи/балун `GraphManager` режутся.
    #[test]
    fn task_manager_cannot_be_resized_below_prefab_size() {
        let mut w = Windows::new();
        w.new_window("TaskManager", false);
        let o = { let t = w.get("TaskManager").unwrap(); (t.x, t.y, t.w, t.h) };
        assert!(!w.resize_window("TaskManager", o, edge(false, true, false, true), -500.0, -500.0, false), "не даём сжать ниже контента");
        let t = w.get("TaskManager").unwrap();
        assert_eq!((t.x, t.y, t.w, t.h), o);
        // увеличивать можно
        assert!(w.resize_window("TaskManager", o, edge(false, true, false, true), 40.0, -20.0, false));
        let t = w.get("TaskManager").unwrap();
        assert!(t.w > o.2 && t.h > o.3);
    }

    /// `WindowTweens.maximizeWindow2D`: 2D-окно растягивается из центра (0,0), а не уезжает
    /// вверх по 3D-координатам (иначе заголовок и текст окна уходят за край экрана).
    #[test]
    fn maximize_2d_window_is_centered() {
        let mut w = Windows::new();
        w.new_window("Poketter", false);
        let o = { let p = w.get("Poketter").unwrap(); (p.x, p.y, p.w, p.h) };
        assert!(w.toggle_maximize("Poketter"));
        let p = w.get("Poketter").unwrap();
        assert_eq!((p.x, p.y), (0.0, 0.0));
        assert_eq!((p.w, p.h), (1440.0, 1030.0));
        assert!(p.y + p.h / 2.0 <= PARENT2D.1 / 2.0 + 1.0, "верх окна не за экраном");
        assert!(w.toggle_maximize("Poketter"));
        let p = w.get("Poketter").unwrap();
        assert_eq!((p.x, p.y, p.w, p.h), o);
    }
}
