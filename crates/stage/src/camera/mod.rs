//! Cameras as numbers.

mod drift;
mod orbit;
mod walk;

pub use drift::{Drift, Gaze};
pub use orbit::{Orbit, Pose as OrbitPose};
pub use walk::Walk;

/// Degrees from top to bottom of the window
pub const FIELD: f32 = 45.0;
/// Degrees for each pixel of a drag
const TURN: f32 = 0.25;
/// How fast a camera follows, 1/s
const FOLLOW: f32 = 14.0;

/// The part of the way that a follower goes in `dt` seconds
fn follow(dt: f32) -> f32 {
    1.0 - (-FOLLOW * dt).exp()
}

/// The size of one pixel at a distance, for a window of `high` pixels
pub fn pixel(distance: f32, high: f32) -> f32 {
    2.0 * distance * (FIELD.to_radians() / 2.0).tan() / high.max(1.0)
}
