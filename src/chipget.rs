//! `ChipGetCover` / `ChipGet_Show`: карточка новой плашки ネタ.
//!
//! Оригинал (`ChipGetCover.cs`): фон проявляется за 0.4 с, затем играет `SE_Tetehen`,
//! кнопка `Next` (`Dialog_OK`) закрывает карточку за 0.2 с. Пока карточка видна,
//! `isGetting == true`; `ChipGet_Show` завершается, когда `isGetting` становится `false`.
//! Здесь та же машина состояний без DOTween: время приходит снаружи (секунды кадра).

/// `DOFade(1f, 0.4f)`.
pub const FADE_IN_S: f32 = 0.4;
/// `DOFade(0f, 0.2f)`.
pub const FADE_OUT_S: f32 = 0.2;
/// `AudioManager.PlaySeByType(SoundType.SE_Tetehen)` после проявления.
pub const SE_FADE_IN: &str = "SE_Tetehen";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// `_cover.alpha` растёт 0 → 1.
    FadingIn,
    /// Карточка видна, ждёт `Next`.
    Shown,
    /// `EndGet`: `_cover.alpha` падает 1 → 0.
    FadingOut,
    /// `_cover.interactable = false`, `isGetting = false`.
    Done,
}

/// Состояние оверлея получения плашки.
#[derive(Debug, Clone)]
pub struct ChipGet {
    /// `AlphaType` (`Zatudan`, `Imbouron`, ...).
    pub alpha: String,
    pub level: i32,
    pub phase: Phase,
    /// Время начала текущей фазы, секунды.
    t0: f32,
    /// Альфа в момент `EndGet`: DOTween гасит от текущего значения, а не от 1.
    from: f32,
    /// `SE_Tetehen` уже поставлен (проигрывается один раз в конце проявления).
    sound_done: bool,
}

impl ChipGet {
    pub fn start(alpha: impl Into<String>, level: i32, now: f32) -> Self {
        Self { alpha: alpha.into(), level, phase: Phase::FadingIn, t0: now, from: 0.0, sound_done: false }
    }

    /// `CanvasGroup.alpha` корня `ChipGetCover`.
    pub fn cover_alpha(&self, now: f32) -> f32 {
        let t = (now - self.t0).max(0.0);
        match self.phase {
            Phase::FadingIn => (t / FADE_IN_S).clamp(0.0, 1.0),
            Phase::Shown => 1.0,
            Phase::FadingOut => (self.from * (1.0 - t / FADE_OUT_S)).clamp(0.0, 1.0),
            Phase::Done => 0.0,
        }
    }

    /// `ChipGetCover.isGetting` — карточка ещё перекрывает экран.
    pub fn is_getting(&self) -> bool {
        self.phase != Phase::Done
    }

    /// `_cover.blocksRaycasts` — клики не проходят к окнам под карточкой.
    pub fn blocks_clicks(&self) -> bool {
        self.phase != Phase::Done
    }

    /// Обновить фазу по времени. Возвращает звук, который пора проиграть
    /// (один раз, в момент окончания проявления).
    pub fn update(&mut self, now: f32) -> Option<&'static str> {
        let t = (now - self.t0).max(0.0);
        match self.phase {
            Phase::FadingIn if t + 1e-5 >= FADE_IN_S => {
                self.phase = Phase::Shown;
                self.t0 = now;
                if !self.sound_done {
                    self.sound_done = true;
                    return Some(SE_FADE_IN);
                }
            }
            Phase::FadingOut if t + 1e-5 >= FADE_OUT_S => {
                self.phase = Phase::Done;
                self.t0 = now;
            }
            _ => {}
        }
        None
    }

    /// `EndGet`: `_cover.DOFade(0f, 0.2f)`.
    pub fn begin_close(&mut self, now: f32) {
        if self.phase == Phase::Done {
            return;
        }
        self.from = self.cover_alpha(now);
        self.phase = Phase::FadingOut;
        self.t0 = now;
    }

    pub fn finished(&self) -> bool {
        self.phase == Phase::Done
    }
}

/// Имя события `ChipGet_{alpha}_{level}` → `(alpha, level)`.
/// `ChipGet_Show` и прочие имена возвращают `None`.
pub fn parse_chip_event(name: &str) -> Option<(String, i32)> {
    let rest = name.strip_prefix("ChipGet_")?;
    let (alpha, level) = rest.rsplit_once('_')?;
    let level = level.parse::<i32>().ok()?;
    if alpha.is_empty() || level <= 0 {
        return None;
    }
    Some((alpha.to_string(), level))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_only_chip_events_with_level() {
        assert_eq!(parse_chip_event("ChipGet_Zatudan_2"), Some(("Zatudan".into(), 2)));
        assert_eq!(parse_chip_event("ChipGet_Darkness_2"), Some(("Darkness".into(), 2)));
        assert_eq!(parse_chip_event("ChipGet_Show"), None);
        assert_eq!(parse_chip_event("ChipGet_Zatudan_x"), None);
        assert_eq!(parse_chip_event("SetJineSeparator"), None);
    }

    #[test]
    fn fade_in_then_sound_then_close() {
        let mut c = ChipGet::start("Imbouron", 1, 10.0);
        assert!(c.is_getting() && c.blocks_clicks());
        assert_eq!(c.cover_alpha(10.0), 0.0);
        assert_eq!(c.update(10.2), None, "звук ещё рано");
        assert!((c.cover_alpha(10.2) - 0.5).abs() < 1e-5);
        assert_eq!(c.update(10.4), Some(SE_FADE_IN), "SE_Tetehen в конце проявления");
        assert_eq!(c.phase, Phase::Shown);
        assert_eq!(c.cover_alpha(11.0), 1.0);
        assert_eq!(c.update(11.0), None, "звук не повторяется");
        c.begin_close(11.0);
        assert!(c.is_getting() && c.blocks_clicks(), "пока гаснет, клики ещё блокируются");
        assert!((c.cover_alpha(11.1) - 0.5).abs() < 1e-5);
        assert_eq!(c.update(11.2), None);
        assert!(c.finished());
        assert!(!c.is_getting() && !c.blocks_clicks());
        assert_eq!(c.cover_alpha(11.2), 0.0);
    }

    #[test]
    fn closing_before_fade_in_finishes_still_works() {
        let mut c = ChipGet::start("Zatudan", 3, 0.0);
        c.update(0.1);
        c.begin_close(0.1);
        assert_eq!(c.phase, Phase::FadingOut);
        assert!((c.cover_alpha(0.1) - 0.25).abs() < 1e-5, "DOTween гасит от текущей альфы (0.25)");
        assert!((c.cover_alpha(0.2) - 0.125).abs() < 1e-5);
        assert_eq!(c.update(0.3), None);
        assert!(c.finished());
    }
}
