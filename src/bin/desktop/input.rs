use std::collections::VecDeque;
use macroquad::miniquad::{EventHandler, MouseButton, TouchPhase};

#[derive(Default)]
pub(super) struct PointerInput {
    presses: VecDeque<(f32, f32)>,
}

impl PointerInput {
    pub(super) fn next_press(&mut self, subscriber: usize) -> Option<(f32, f32)> {
        macroquad::input::utils::repeat_all_miniquad_input(self, subscriber);
        self.take_press()
    }

    fn take_press(&mut self) -> Option<(f32, f32)> {
        let press = self.presses.pop_front();
        self.presses.clear();
        press
    }
}

impl EventHandler for PointerInput {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            self.presses.push_back((x, y));
        }
    }

    fn touch_event(&mut self, _phase: TouchPhase, _id: u64, _x: f32, _y: f32) {}

    fn window_minimized_event(&mut self) {
        self.presses.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completed_tap_keeps_press_position() {
        let mut input = PointerInput::default();
        input.mouse_button_down_event(MouseButton::Left, 10.0, 20.0);
        input.mouse_motion_event(40.0, 50.0);
        input.mouse_button_up_event(MouseButton::Left, 40.0, 50.0);
        assert_eq!(input.take_press(), Some((10.0, 20.0)));
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn batch_keeps_first_press_without_carrying_taps_or_touch_duplicates() {
        let mut input = PointerInput::default();
        for (id, x) in [(1, 10.0), (2, 30.0)] {
            input.mouse_button_down_event(MouseButton::Left, x, 20.0);
            input.touch_event(TouchPhase::Started, id, x, 20.0);
            input.mouse_button_up_event(MouseButton::Left, x, 20.0);
            input.touch_event(TouchPhase::Ended, id, x, 20.0);
        }
        assert_eq!(input.take_press(), Some((10.0, 20.0)));
        assert_eq!(input.take_press(), None);
        input.mouse_button_down_event(MouseButton::Left, 50.0, 60.0);
        assert_eq!(input.take_press(), Some((50.0, 60.0)));
        assert_eq!(input.take_press(), None);
    }

    #[test]
    fn backgrounding_discards_pending_presses() {
        let mut input = PointerInput::default();
        input.mouse_button_down_event(MouseButton::Left, 10.0, 20.0);
        input.window_minimized_event();
        assert_eq!(input.take_press(), None);
    }
}
