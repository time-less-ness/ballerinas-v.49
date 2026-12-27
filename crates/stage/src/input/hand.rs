//! What a move means, as in Blender:
//!
//! | | plain | Shift | Ctrl or Cmd |
//! |---|---|---|---|
//! | drag | turn | pan | zoom |
//! | right or middle button | pan | pan | zoom |
//! | two fingers | turn | pan, against the fingers | zoom |

use godot::builtin::Vector2;

/// Trackpad steps are small: so many mouse pixels for each
const FINGER_TURN: f32 = 1.5;
const FINGER_SIDE: f32 = 1.5;
const FINGER_UP: f32 = 0.5;
/// A move of 100 pixels zooms by a factor of e
const ZOOM_PER_PIXEL: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// As a drag by so many pixels
    Turn(Vector2),
    Pan(Vector2),
    /// Above 1: nearer
    Zoom(f32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub shift: bool,
    /// Ctrl or Cmd
    pub ctrl: bool,
}

/// A move of the mouse with a button down
pub fn drag(pixels: Vector2, left: bool, held: Held) -> Act {
    if held.ctrl {
        Act::Zoom((-pixels.y * ZOOM_PER_PIXEL).exp())
    } else if held.shift || !left {
        Act::Pan(pixels)
    } else {
        Act::Turn(pixels)
    }
}

/// Two fingers on a trackpad. `delta` is from Godot; `natural` is the scroll setting of macOS, which turns the
/// delta round.
pub fn fingers(delta: Vector2, natural: bool, held: Held) -> Act {
    let way = if natural { -delta } else { delta };
    if held.ctrl {
        Act::Zoom((-way.y * ZOOM_PER_PIXEL).exp())
    } else if held.shift {
        Act::Pan(-Vector2::new(way.x * FINGER_SIDE, way.y * FINGER_UP))
    } else {
        Act::Turn(way * FINGER_TURN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Held = Held { shift: false, ctrl: false };
    const SHIFT: Held = Held { shift: true, ctrl: false };
    const CTRL: Held = Held { shift: false, ctrl: true };

    #[test]
    fn mouse_moves() {
        let v = Vector2::new(10.0, -20.0);
        assert_eq!(drag(v, true, NONE), Act::Turn(v));
        assert_eq!(drag(v, true, SHIFT), Act::Pan(v));
        assert_eq!(drag(v, false, NONE), Act::Pan(v));
        assert!(matches!(drag(v, true, CTRL), Act::Zoom(f) if f > 1.0), "up is nearer");
        // on macOS, Ctrl and the left button come as the right button
        assert!(matches!(drag(v, false, CTRL), Act::Zoom(f) if f > 1.0));
    }

    #[test]
    fn fingers_agree_with_both_scroll_settings() {
        let right_and_down = Vector2::new(1.0, 1.0);
        for (delta, natural) in [(-right_and_down, true), (right_and_down, false)] {
            assert!(matches!(fingers(delta, natural, NONE), Act::Turn(v) if v.x > 0.0 && v.y > 0.0));
            assert!(matches!(fingers(delta, natural, SHIFT), Act::Pan(v) if v.x < 0.0 && v.y < 0.0));
            assert!(matches!(fingers(delta, natural, CTRL), Act::Zoom(f) if f < 1.0));
        }
    }
}
