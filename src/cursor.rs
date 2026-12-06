//! Курсор игры (`CursorManager` + `MouseCursor`).
//!
//! Оригинал не рисует курсор на канвасе: объект `Cursor` в сцене лежит внутри `CursorControl` с
//! `m_LocalScale = 0`, поэтому видимый курсор — системный, который `CursorManager.SetCursor` подменяет
//! через `Cursor.SetCursor(texture, hotspot, CursorMode.Auto)`. Порт скрывает системный курсор
//! (`show_mouse(false)`) и рисует ту же текстуру сам — в экранных координатах, поверх всего кадра.
//!
//! Источники:
//! - `decomp/CursorManager.cs`: `SetCursor`, `SetCursorShowHide`, `MoveCursorToCenter`;
//! - `decomp/ngov3/MouseCursor.cs` (`_changed`, `hotSpot`) — компоненты на 8 зонах ресайза в
//!   `WindowBase.prefab` / `WindowBase2D.prefab`;
//! - `decomp/ngov3/NgoEx.cs`: `ChangeCursor` (`Cursor/cursor`, `Cursor/cursor_hourglass`),
//!   `DenyCursor` (`Cursor/cursor_prohibition`), `DelayNGO` (hourglass на время ожидания);
//! - `decomp/ngov3/EventManager.cs`: `Waiting` = `cursor_hourglass`, `handCursor` = `cursor_hand`;
//! - `decomp/ngov3/Amehead.cs`, `MovableObject.cs`: `cursor_hand` на голове Аме и ручках окон;
//! - `decomp/ngov3/Live.cs`: `Countdown1` = `cursor_prohibition`, пока стрим неуправляем.
//!
//! Все `hotSpot` в префабах и все вызовы `Cursor.SetCursor` передают `Vector2.zero`, то есть hotspot —
//! левый верхний пиксель текстуры (Unity считает hotspot от левого верхнего угла). Так и рисуем.

use crate::windows::Edge;

/// Папка со спрайтами курсора (`assets/cursor/` — копия `Assets/Resources/cursor/`).
pub const DIR: &str = "assets/cursor";

/// Сторона спрайта курсора в пикселях (`cursor*.png` — 32×32).
pub const SIZE: f32 = 32.0;

/// Спрайты курсора из `Assets/Resources/cursor/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// `cursor.png` — обычный курсор (`NgoEx.ChangeCursor(isLoading: false)`).
    Default,
    /// `cursor_hand.png` — кликабельный элемент (`MouseCursor._changed`, `EventManager.handCursor`).
    Hand,
    /// `cursor_horizontal.png` — `LeftEdge`/`RighttEdge`.
    Horizontal,
    /// `cursor_vertical.png` — `TopEdge`/`BottomEdge`.
    Vertical,
    /// `cursor_diagonal1.png` — `RightBotttonPoint`/`LeftTopPoint` (⤡).
    Diagonal1,
    /// `cursor_diagonal2.png` — `LeftbottomPoint`/`RightTopPoint` (⤢).
    Diagonal2,
    /// `cursor_hourglass.png` — ожидание (`NgoEx.ChangeCursor(isLoading: true)`, `EventManager.Waiting`).
    Hourglass,
    /// `cursor_prohibition.png` — запрет (`NgoEx.DenyCursor`, `Live.Countdown1`).
    Prohibition,
}

impl Kind {
    /// Все спрайты: по ним грузятся текстуры и проверяется наличие файлов.
    pub const ALL: [Kind; 8] = [
        Kind::Default, Kind::Hand, Kind::Horizontal, Kind::Vertical,
        Kind::Diagonal1, Kind::Diagonal2, Kind::Hourglass, Kind::Prohibition,
    ];

    /// Имя картинки в `Assets/Resources/cursor/` (`NgoEx`/`EventManager` грузят их через `Resources.Load<Texture2D>`).
    pub fn png(self) -> &'static str {
        match self {
            Kind::Default => "cursor.png",
            Kind::Hand => "cursor_hand.png",
            Kind::Horizontal => "cursor_horizontal.png",
            Kind::Vertical => "cursor_vertical.png",
            Kind::Diagonal1 => "cursor_diagonal1.png",
            Kind::Diagonal2 => "cursor_diagonal2.png",
            Kind::Hourglass => "cursor_hourglass.png",
            Kind::Prohibition => "cursor_prohibition.png",
        }
    }

    /// Путь к спрайту: `assets/cursor/<png>`.
    pub fn path(self) -> String {
        format!("{DIR}/{}", self.png())
    }

    /// Hotspot в пикселях текстуры, от левого верхнего угла (`Cursor.SetCursor`).
    /// В префабах `MouseCursor.hotSpot` и во всех вызовах `SetCursor` — `(0, 0)`.
    pub fn hotspot(self) -> (f32, f32) {
        (0.0, 0.0)
    }

    /// Спрайт зоны ресайза окна (`Edge::cursor_kind`): 0 — ↔, 1 — ↕, 2 — ⤢, 3 — ⤡.
    pub fn from_edge(edge: Edge) -> Kind {
        match edge.cursor_kind() {
            0 => Kind::Horizontal,
            1 => Kind::Vertical,
            2 => Kind::Diagonal2,
            _ => Kind::Diagonal1,
        }
    }
}

/// Что под курсором: из этого `CursorManager` выбирает спрайт.
///
/// Приоритет — порядок вызовов `SetCursor` в оригинале: глобальные `Waiting`/`DeniedCursor`
/// перебивают всё, `MouseCursor` кликабельного элемента перебивает `MouseCursor` зоны ресайза
/// (кнопки окна лежат внутри `Header`, а их `OnPointerEnter` срабатывает позже).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hover {
    /// Под курсором кликабельный элемент (`MouseCursor` с `_changed = cursor_hand`, `Amehead`, `MovableObject`).
    pub over_clickable: bool,
    /// Зона ресайза окна (`Edge::hit`) или текущее растяжение.
    pub edge: Option<Edge>,
    /// Выполняется действие (`EventManager.ExecuteActionConfirmed` → `Waiting`).
    pub waiting: bool,
    /// Запрет (`NgoEx.DenyCursor`, стрим неуправляем — `Live.Countdown1`).
    pub denied: bool,
}

/// Спрайт курсора по состоянию под курсором.
pub fn pick(hover: Hover) -> Kind {
    if hover.denied {
        return Kind::Prohibition;
    }
    if hover.waiting {
        return Kind::Hourglass;
    }
    if hover.over_clickable {
        return Kind::Hand;
    }
    if let Some(e) = hover.edge {
        return Kind::from_edge(e);
    }
    Kind::Default
}

/// Верхний левый угол спрайта на экране: мышь минус hotspot, умноженный на масштаб отрисовки
/// (hotspot задан в пикселях текстуры 32×32, спрайт рисуется размером `SIZE * scale`).
pub fn top_left(mouse: (f32, f32), hotspot: (f32, f32), scale: f32) -> (f32, f32) {
    (mouse.0 - hotspot.0 * scale, mouse.1 - hotspot.1 * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(left: bool, right: bool, top: bool, bottom: bool) -> Edge {
        Edge { left, right, top, bottom }
    }

    /// 8 зон ресайза — ровно те спрайты, что стоят в `MouseCursor._changed` префабов.
    #[test]
    fn edge_kinds_match_prefabs() {
        assert_eq!(Kind::from_edge(edge(true, false, false, false)), Kind::Horizontal, "LeftEdge");
        assert_eq!(Kind::from_edge(edge(false, true, false, false)), Kind::Horizontal, "RighttEdge");
        assert_eq!(Kind::from_edge(edge(false, false, true, false)), Kind::Vertical, "TopEdge");
        assert_eq!(Kind::from_edge(edge(false, false, false, true)), Kind::Vertical, "BottomEdge");
        assert_eq!(Kind::from_edge(edge(false, true, false, true)), Kind::Diagonal1, "RightBotttonPoint");
        assert_eq!(Kind::from_edge(edge(true, false, true, false)), Kind::Diagonal1, "LeftTopPoint");
        assert_eq!(Kind::from_edge(edge(true, false, false, true)), Kind::Diagonal2, "LeftbottomPoint");
        assert_eq!(Kind::from_edge(edge(false, true, true, false)), Kind::Diagonal2, "RightTopPoint");
    }

    /// Приоритет состояний: запрет > ожидание > кликабельное > ресайз > обычный.
    #[test]
    fn pick_follows_call_order() {
        let e = edge(false, true, false, true);
        assert_eq!(pick(Hover::default()), Kind::Default);
        assert_eq!(pick(Hover { edge: Some(e), ..Default::default() }), Kind::Diagonal1);
        assert_eq!(pick(Hover { edge: Some(e), over_clickable: true, ..Default::default() }), Kind::Hand);
        assert_eq!(pick(Hover { waiting: true, over_clickable: true, edge: Some(e), ..Default::default() }), Kind::Hourglass);
        assert_eq!(pick(Hover { waiting: true, denied: true, ..Default::default() }), Kind::Prohibition);
        // без зоны ресайза и клика — обычный курсор
        assert_eq!(pick(Hover { edge: None, ..Default::default() }), Kind::Default);
    }

    /// Hotspot всех спрайтов — `(0, 0)` (как в префабах и `SetCursor`); смещение — мышь минус hotspot×масштаб.
    #[test]
    fn hotspot_offset() {
        for k in Kind::ALL {
            assert_eq!(k.hotspot(), (0.0, 0.0), "{k:?}");
        }
        assert_eq!(top_left((100.0, 50.0), Kind::Default.hotspot(), 2.0), (100.0, 50.0));
        // произвольный hotspot (например, кончик стрелки при другом экспорте) масштабируется вместе со спрайтом
        assert_eq!(top_left((100.0, 50.0), (7.0, 3.0), 2.0), (86.0, 44.0));
        assert_eq!(top_left((100.0, 50.0), (7.0, 3.0), 1.0), (93.0, 47.0));
    }

    /// Выбор спрайта по позиции над окном: `Edge::hit` → `Kind` (8 зон префаба); вне зон — обычный/рука.
    #[test]
    fn kind_from_position() {
        let (w, h) = (200.0, 100.0);
        let at = |x: f32, y: f32| Edge::hit(false, w, h, x, y).map(Kind::from_edge);
        assert_eq!(at(w + 1.0, 50.0), Some(Kind::Horizontal), "правый край");
        assert_eq!(at(-1.0, 50.0), Some(Kind::Horizontal), "левый край");
        assert_eq!(at(100.0, h + 1.0), Some(Kind::Vertical), "верх");
        assert_eq!(at(100.0, -1.0), Some(Kind::Vertical), "низ");
        assert_eq!(at(-1.0, -1.0), Some(Kind::Diagonal2), "LeftbottomPoint");
        assert_eq!(at(w + 1.0, -1.0), Some(Kind::Diagonal1), "RightBotttonPoint");
        assert_eq!(at(-1.0, h + 1.0), Some(Kind::Diagonal1), "LeftTopPoint");
        assert_eq!(at(w + 1.0, h + 1.0), Some(Kind::Diagonal2), "RightTopPoint");
        assert_eq!(at(100.0, 50.0), None, "тело окна — не зона ресайза");
        // кликабельный элемент под точкой перебивает зону ресайза (как `MouseCursor` кнопки)
        let edge = Edge::hit(false, w, h, w + 1.0, h + 1.0);
        assert_eq!(pick(Hover { over_clickable: true, edge, ..Default::default() }), Kind::Hand);
        assert_eq!(pick(Hover { over_clickable: false, edge, ..Default::default() }), Kind::Diagonal2);
    }

    /// Пути спрайтов ведут в `assets/cursor/` и файлы там лежат (иначе курсор рисовать нечем).
    #[test]
    fn sprite_paths_exist() {
        for k in Kind::ALL {
            assert_eq!(k.path(), format!("{DIR}/{}", k.png()));
            let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(k.path());
            assert!(p.exists(), "нет файла {}", p.display());
        }
        // имена — ровно те, что грузят `NgoEx`/`EventManager`
        assert_eq!(Kind::Default.png(), "cursor.png");
        assert_eq!(Kind::Hand.png(), "cursor_hand.png");
        assert_eq!(Kind::Hourglass.png(), "cursor_hourglass.png");
        assert_eq!(Kind::Prohibition.png(), "cursor_prohibition.png");
    }
}
