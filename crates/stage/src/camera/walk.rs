//! A camera on foot. The zoom changes how high the eyes are, from a mouse to a bird: the speed follows.

use super::*;
use glam::*;

const EYES: (f32, f32) = (0.15, 4000.0);
const PERSON: f32 = 1.7;
/// Metres each second at the height of a person
const SPEED: f32 = 6.0;

pub struct Walk {
    /// Metres from the corner of the land: x and z
    pub at: DVec2,
    /// Degrees. 0 looks along +x, positive turns to +z (the right).
    pub yaw: f32,
    /// Degrees. Positive looks up.
    pub pitch: f32,
    /// Metres over the ground
    pub height: f32,
    height_goal: f32,
    speed: Vec2,
    /// The ground below, followed softly
    pub floor: f32,
}

impl Walk {
    pub fn new(at: DVec2, floor: f32) -> Self {
        Walk { at, yaw: 0.0, pitch: -4.0, height: PERSON, height_goal: PERSON, speed: Vec2::ZERO, floor }
    }
    /// To a place at once: `eyes` metres over `floor`
    pub fn stand(&mut self, at: DVec2, eyes: f32, floor: f32) {
        (self.at, self.floor, self.speed) = (at, floor, Vec2::ZERO);
        self.set_height(eyes);
        self.height = self.height_goal;
    }
    pub fn turn(&mut self, x: f32, y: f32) {
        self.yaw += x * TURN;
        self.pitch = (self.pitch - y * TURN).clamp(-89.0, 89.0);
    }
    pub fn zoom(&mut self, factor: f32) {
        self.set_height(self.height_goal / factor);
    }
    pub fn set_height(&mut self, h: f32) {
        self.height_goal = h.clamp(EYES.0, EYES.1);
    }
    /// Drags the ground along with the mouse
    pub fn pan(&mut self, x: f32, y: f32) {
        self.at += self.turned(vec2(y, -x) * self.height.max(0.5) * 0.004).as_dvec2();
    }
    /// From (forward, right) to (x, z)
    fn turned(&self, v: Vec2) -> Vec2 {
        Vec2::from_angle(self.yaw.to_radians()).rotate(v)
    }
    /// `go`: forward, right, up, each from -1 to 1. `fast` multiplies the speed. `ground` gives the height.
    pub fn update(&mut self, dt: f32, go: Vec3, fast: f32, ground: impl Fn(DVec2) -> f32) {
        let want = vec2(go.x, go.y).clamp_length_max(1.0) * SPEED * fast * (self.height_goal / PERSON).powf(0.8);
        self.speed += (want - self.speed) * follow(dt * 0.6);
        self.at += (self.turned(self.speed) * dt).as_dvec2();
        if go.z != 0.0 {
            self.set_height(self.height_goal * (go.z * dt * 1.5 * fast.clamp(0.5, 3.0)).exp());
        }
        self.height *= (self.height_goal / self.height).powf(follow(dt * 0.6));
        let floor = ground(self.at);
        self.floor += (floor - self.floor) * follow(dt);
        self.floor = self.floor.max(floor - 0.5 * self.height);     // the eyes never go into a hill
    }
    /// As high as this camera goes: the next step up is space
    pub fn at_top(&self) -> bool {
        self.height_goal >= EYES.1 * 0.999 && self.height > EYES.1 * 0.85
    }
    /// Comes down from space
    pub fn sink(&mut self, from: f32, to: f32) {
        self.height = from;
        self.set_height(to);
    }
    pub fn eye_height(&self) -> f32 {
        self.floor + self.height
    }
    pub fn looks(&self) -> Vec3 {
        let ((a, b), (up, flat)) = (self.yaw.to_radians().sin_cos(), self.pitch.to_radians().sin_cos());
        vec3(b * flat, up, a * flat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_walks_where_it_looks_and_stays_on_the_ground() {
        let hill = |p: DVec2| 3.0 * (p.x as f32 * 0.2).sin() + 0.1 * p.y as f32;
        let mut w = Walk::new(dvec2(1000.0, 1000.0), hill(dvec2(1000.0, 1000.0)));
        w.turn(360.0, 0.0);                             // 90 degrees to the right: along +z
        for _ in 0..300 {
            w.update(1.0 / 60.0, vec3(1.0, 0.0, 0.0), 1.0, hill);
            assert!(w.eye_height() > hill(w.at) + 0.4 * w.height);
        }
        assert!(w.at.y > 1020.0 && (w.at.x - 1000.0).abs() < 0.01, "{}", w.at);
    }
}
