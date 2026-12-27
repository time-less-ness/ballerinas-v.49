//! A camera that goes round a point. The unit is the size of the thing, so a galaxy and a mite are the same.

use super::*;
use glam::*;

const PITCH: (f32, f32) = (-60.0, 89.5);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Degrees. 0 looks at the front of a thing (its +x side).
    pub yaw: f32,
    /// Degrees. 90 is from above.
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

impl Pose {
    /// From the target to the eye
    fn back(&self) -> Vec3 {
        let ((a, b), (up, flat)) = (self.yaw.to_radians().sin_cos(), self.pitch.to_radians().sin_cos());
        vec3(b * flat, up, a * flat)
    }
    fn right(&self) -> Vec3 {
        Vec3::Y.cross(self.back()).normalize()
    }
    pub fn eye(&self) -> Vec3 {
        self.target + self.back() * self.distance
    }
}

pub struct Orbit {
    /// Where the camera is now, and where it goes
    pub now: Pose,
    pub goal: Pose,
    /// Nearest and farthest distance
    pub range: (f32, f32),
}

impl Orbit {
    pub fn new(goal: Pose) -> Self {
        Orbit { now: goal, goal, range: (0.02, 60.0) }
    }
    /// Looks at a box from the same side, so that all of it is in a window `aspect` times as wide as high
    pub fn frame(&mut self, ends: (Vec3, Vec3), aspect: f32) {
        let (middle, half) = ((ends.0 + ends.1) / 2.0, (ends.1 - ends.0) / 2.0);
        let g = &mut self.goal;
        g.target = middle;
        let (back, right) = (g.back(), g.right());
        let up = back.cross(right);
        let tan = (FIELD.to_radians() / 2.0).tan() * 0.86;
        g.distance = (0..8).map(|k| {
            let c = half * vec3([-1.0, 1.0][k & 1], [-1.0, 1.0][k >> 1 & 1], [-1.0, 1.0][k >> 2]);
            c.dot(back) + (c.dot(up).abs() / tan).max(c.dot(right).abs() / (tan * aspect))
        }).fold(0.05, f32::max);
        self.range = (0.02, (g.distance * 6.0).max(20.0));
    }
    pub fn turn(&mut self, x: f32, y: f32) {
        self.goal.yaw += x * TURN;
        self.goal.pitch = (self.goal.pitch + y * TURN).clamp(PITCH.0, PITCH.1);
    }
    /// The thing moves with the mouse
    pub fn pan(&mut self, x: f32, y: f32, high: f32) {
        let g = &mut self.goal;
        let (right, px) = (g.right(), pixel(g.distance, high));
        g.target += (-right * x + g.back().cross(right) * y) * px;
        g.target = g.target.clamp_length_max(40.0);
    }
    /// `at`: the mouse from the middle of the window in pixels. The point under it stays under it.
    pub fn zoom(&mut self, factor: f32, at: Vec2, high: f32) {
        let g = &mut self.goal;
        let new = (g.distance / factor).clamp(self.range.0, self.range.1);
        let (right, px) = (g.right(), pixel(1.0, high));
        g.target += (right * at.x - g.back().cross(right) * at.y) * px * (g.distance - new);
        g.distance = new;
    }
    pub fn update(&mut self, dt: f32) {
        let (n, g, k) = (&mut self.now, &self.goal, follow(dt));
        n.yaw += (g.yaw - n.yaw) * k;
        n.pitch += (g.pitch - n.pitch) * k;
        n.distance *= (g.distance / n.distance).powf(k);
        n.target += (g.target - n.target) * k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Pose = Pose { yaw: 30.0, pitch: 20.0, distance: 4.0, target: Vec3::ZERO };

    /// Where a point is in the window, in pixels from the middle
    fn seen(p: &Pose, v: Vec3) -> Vec2 {
        let d = v - p.eye();
        let depth = -d.dot(p.back());
        let up = p.back().cross(p.right());
        vec2(d.dot(p.right()), -d.dot(up)) / pixel(depth, 1000.0)
    }

    #[test]
    fn the_point_under_the_mouse_stays() {
        let mut o = Orbit::new(START);
        let mouse = vec2(200.0, -120.0);
        let g = o.goal;
        let point = g.target + (g.right() * mouse.x - g.back().cross(g.right()) * mouse.y) * pixel(g.distance, 1000.0);
        assert!(seen(&g, point).distance(mouse) < 0.1);
        o.zoom(2.5, mouse, 1000.0);
        assert!(seen(&o.goal, point).distance(mouse) < 0.1);
        assert!((o.goal.distance - 1.6).abs() < 1e-5);
    }

    #[test]
    fn a_pan_moves_the_thing_with_the_mouse() {
        let mut o = Orbit::new(START);
        o.pan(50.0, 30.0, 1000.0);
        assert!(seen(&o.goal, Vec3::ZERO).distance(vec2(50.0, 30.0)) < 0.5);
    }

    #[test]
    fn the_front_follows_a_drag() {
        let mut o = Orbit::new(Pose { yaw: 0.0, pitch: 0.0, ..START });
        o.turn(40.0, 40.0);
        let p = seen(&o.goal, vec3(0.5, 0.0, 0.0));
        assert!(p.x > 5.0 && p.y > 5.0, "{p}");
    }

    #[test]
    fn a_frame_shows_all_of_the_box() {
        for (yaw, pitch) in [(0.0, 5.0), (40.0, 20.0), (170.0, 80.0)] {
            let mut o = Orbit::new(Pose { yaw, pitch, ..START });
            o.frame((vec3(-3.0, 0.0, -9.0), vec3(3.0, 2.0, 9.0)), 1.6);
            for k in 0..8 {
                let c = vec3([-3.0, 3.0][k & 1], [0.0, 2.0][k >> 1 & 1], [-9.0, 9.0][k >> 2]);
                let p = seen(&o.goal, c).abs();
                assert!(p.x < 800.0 && p.y < 500.0, "{yaw} {pitch}: {p}");
            }
        }
    }

    #[test]
    fn it_arrives_and_never_turns_over() {
        let mut o = Orbit::new(START);
        o.turn(4000.0, 4000.0);
        assert_eq!(o.goal.pitch, PITCH.1);
        (0..200).for_each(|_| o.update(1.0 / 60.0));
        assert!((o.now.yaw - o.goal.yaw).abs() < 0.01 && o.now.eye().is_finite());
    }
}
