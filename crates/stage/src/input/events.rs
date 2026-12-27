//! From the events of Godot to acts and clicks. The mouse is never captured.

use super::hand::*;
use godot::classes::{DisplayServer, Input, InputEvent, InputEventMagnifyGesture, InputEventMouseButton, InputEventMouseMotion, InputEventPanGesture};
use godot::global::MouseButton;
use godot::prelude::*;

/// A press that moves less than this is a click, in pixels
const CLICK_SLOP: f32 = 5.0;
/// Factor for one step of a wheel
const WHEEL: f32 = 1.15;
/// macOS sends many small wheel events, and tells the size of each
const WHEEL_PART: f32 = if cfg!(target_os = "macos") { 0.3 } else { 1.0 };

/// What the hand did
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    /// A button went down at a place
    Press(Vector2),
    /// It came up at the same place
    Click(Vector2),
    /// A move, with the place of the mouse
    Do(Act, Vector2),
}

pub struct Pointer {
    down: Option<MouseButton>,
    /// Pixels since the button went down
    way: f32,
    natural: bool,
    /// Pixels for each point: Godot multiplies mouse moves on macOS by the scale of the sharpest display
    scale: f32,
}

impl Default for Pointer {
    fn default() -> Self {
        let mac = cfg!(target_os = "macos");
        Pointer { down: None, way: 0.0, natural: natural_scroll(), scale: if mac { DisplayServer::singleton().screen_get_max_scale().max(1.0) } else { 1.0 } }
    }
}

/// The macOS setting "natural scrolling". Godot does not tell it. Other systems: on.
fn natural_scroll() -> bool {
    !cfg!(target_os = "macos")
        || std::process::Command::new("defaults")
            .args(["read", "-g", "com.apple.swipescrolldirection"])
            .output()
            .map_or(true, |o| String::from_utf8_lossy(&o.stdout).trim() != "0")
}

impl Pointer {
    pub fn read(&mut self, event: &Gd<InputEvent>) -> Option<Sign> {
        if let Ok(b) = event.clone().try_cast::<InputEventMouseButton>() {
            let (at, button) = (b.get_position(), b.get_button_index());
            let part = if b.get_factor() > 0.0 { b.get_factor() * WHEEL_PART } else { 1.0 };
            return match button {
                MouseButton::WHEEL_UP if b.is_pressed() => Some(Sign::Do(Act::Zoom(WHEEL.powf(part)), at)),
                MouseButton::WHEEL_DOWN if b.is_pressed() => Some(Sign::Do(Act::Zoom(WHEEL.powf(-part)), at)),
                MouseButton::LEFT | MouseButton::RIGHT | MouseButton::MIDDLE if b.is_pressed() => {
                    (self.down, self.way) = (Some(button), 0.0);
                    Some(Sign::Press(at))
                }
                _ if self.down == Some(button) => {
                    self.down = None;
                    (button == MouseButton::LEFT && self.way < CLICK_SLOP).then_some(Sign::Click(at))
                }
                _ => None,
            };
        }
        if let Ok(m) = event.clone().try_cast::<InputEventMouseMotion>() {
            let button = self.down?;
            // the button can come up over a panel, and then no event comes here
            if !Input::singleton().is_mouse_button_pressed(button) {
                self.down = None;
                return None;
            }
            self.way += m.get_relative().length();
            let held = Held { shift: m.is_shift_pressed(), ctrl: m.is_ctrl_pressed() || m.is_meta_pressed() };
            return (self.way >= CLICK_SLOP).then(|| Sign::Do(drag(m.get_relative() / self.scale, button == MouseButton::LEFT, held), m.get_position()));
        }
        if let Ok(g) = event.clone().try_cast::<InputEventPanGesture>() {
            let held = Held { shift: g.is_shift_pressed(), ctrl: g.is_ctrl_pressed() || g.is_meta_pressed() };
            return Some(Sign::Do(fingers(g.get_delta(), self.natural, held), g.get_position()));
        }
        let g = event.clone().try_cast::<InputEventMagnifyGesture>().ok()?;
        (g.get_factor() > 0.0).then(|| Sign::Do(Act::Zoom(g.get_factor()), g.get_position()))
    }
}
