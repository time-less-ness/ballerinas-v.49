//! A camera for all of space, from 20 km over a planet to the full galaxy. Its speed follows the size of the view
//! (README 10.1). 64 bits, in metres from an anchor that the scene gives (a star, a planet or a point), and z is up.

use super::{pixel, TURN};
use glam::{DVec2, DVec3};

/// How fast the camera follows, 1/s
const FOLLOW: f64 = 9.0;
/// Of the way to the target, each second
const SPEED: f64 = 0.8;
/// Farthest view: all of the galaxy, small
const FAR: f64 = 4e21;
/// Zoom while a key is down, from the start to the full speed: powers of e each second
const ZOOM: (f64, f64) = (0.7, 5.0);
const PITCH: f64 = 89.0;
/// A zoom goes to the thing under the mouse if it is not farther than this, in distances to the target. Past that the thing is
/// only behind the view, and the step to it would be a jump.
const DEEP: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaze {
    /// Degrees
    pub yaw: f64,
    /// Degrees. 90 is from above.
    pub pitch: f64,
    /// Metres from the target to the eye
    pub far: f64,
    /// The target, from the anchor
    pub off: DVec3,
}

impl Gaze {
    pub fn back(&self) -> DVec3 {
        let ((a, b), (up, flat)) = (self.yaw.to_radians().sin_cos(), self.pitch.to_radians().sin_cos());
        DVec3::new(b * flat, -a * flat, up)
    }
    pub fn right(&self) -> DVec3 {
        DVec3::Z.cross(self.back()).normalize()
    }
    pub fn up(&self) -> DVec3 {
        self.back().cross(self.right())
    }
    pub fn eye(&self) -> DVec3 {
        self.off + self.back() * self.far
    }
    /// The place in the window of a point (from the eye), in pixels from the middle, y down. None: behind.
    pub fn seen(&self, from_eye: DVec3, high: f32) -> Option<DVec2> {
        let depth = -from_eye.dot(self.back());
        (depth > 0.0).then(|| DVec2::new(from_eye.dot(self.right()), -from_eye.dot(self.up())) / depth / pixel(1.0, high) as f64)
    }
}

/// The way of least trouble between two views: up, over and down again (van Wijk and Nuij, 2003)
struct Flight {
    from: Gaze,
    to: Gaze,
    age: f64,
    time: f64,
    path: f64,
}

const RHO: f64 = 1.3;

impl Flight {
    fn new(from: Gaze, to: Gaze) -> Self {
        let mut f = Flight { from, to, age: 0.0, time: 0.0, path: 0.0 };
        let u = from.off.distance(to.off);
        f.path = if f.straight() { (to.far / from.far).ln().abs() / RHO } else { (Self::r(from.far, to.far, u) + Self::r(to.far, from.far, u)).abs() / RHO };
        let turn = (from.yaw - to.yaw).abs().max((from.pitch - to.pitch).abs());
        f.time = (0.9 + f.path * RHO / 4.6).max(turn / 70.0).min(16.0);
        f
    }
    fn straight(&self) -> bool {
        self.from.off.distance(self.to.off) < 1e-7 * self.from.far.min(self.to.far)
    }
    /// asinh of the slope at the end with the width `a`
    fn r(a: f64, b: f64, u: f64) -> f64 {
        (((b - a) * (b + a) + RHO.powi(4) * u * u) / (2.0 * a * RHO * RHO * u)).asinh()
    }
    /// Way and width after `s` from the end with the width `a`
    fn part(a: f64, b: f64, u: f64, s: f64) -> (f64, f64) {
        let r = Self::r(a, b, u);
        let low = (RHO * s - r).cosh();
        (a / (RHO * RHO) * (RHO * s).sinh() / low, a * r.cosh() / low)
    }
    fn at(&self) -> Gaze {
        // things have mass: a soft start and a soft end
        let x = (self.age / self.time).clamp(0.0, 1.0);
        let k = x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
        let (a, b) = (&self.from, &self.to);
        let (way, u) = (a.off - b.off, a.off.distance(b.off));
        let (off, far) = if self.straight() {
            (b.off + way * (1.0 - k), a.far * (b.far / a.far).powf(k))
        } else if k < 0.5 {
            let (d, w) = Self::part(a.far, b.far, u, k * self.path);
            (a.off - way / u * d, w)
        } else {
            // from the other end, or the last metres are lost in the light years
            let (d, w) = Self::part(b.far, a.far, u, (1.0 - k) * self.path);
            (b.off + way / u * d, w)
        };
        Gaze { yaw: a.yaw + (b.yaw - a.yaw) * k, pitch: a.pitch + (b.pitch - a.pitch) * k, far, off }
    }
}

pub struct Drift {
    pub now: Gaze,
    pub goal: Gaze,
    /// The radius of the body in the middle, or 0: the zoom and the speed follow the height over it
    pub floor: f64,
    /// Least height over the floor
    pub least: f64,
    /// A zoom wanted to go lower than that
    pub bumps: bool,
    flight: Option<Flight>,
    speed: DVec3,
    zooms: f64,
}

impl Drift {
    pub fn new(g: Gaze) -> Self {
        Drift { now: g, goal: g, floor: 0.0, least: 1e3, bumps: false, flight: None, speed: DVec3::ZERO, zooms: 0.0 }
    }
    pub fn flies(&self) -> bool {
        self.flight.is_some()
    }
    /// The flight ends where it is
    pub fn stop(&mut self) {
        if self.flight.take().is_some() {
            self.goal = self.now;
        }
    }
    pub fn jump(&mut self, to: Gaze) {
        self.bumps = false;
        (self.now, self.goal, self.flight, self.speed) = (to, to, None, DVec3::ZERO);
    }
    pub fn fly(&mut self, mut to: Gaze) {
        // the short way round
        to.yaw = self.now.yaw + (to.yaw - self.now.yaw + 180.0).rem_euclid(360.0) - 180.0;
        self.goal = to;
        self.bumps = false;
        self.flight = Some(Flight::new(self.now, to));
    }
    /// The anchor moved by `d`: nothing changes in the picture
    pub fn shift(&mut self, d: DVec3) {
        self.now.off -= d;
        self.goal.off -= d;
        if let Some(f) = &mut self.flight {
            f.from.off -= d;
            f.to.off -= d;
        }
    }
    /// Height over the ground, or the distance to the target
    pub fn height(&self) -> f64 {
        self.now.far - self.floor
    }
    /// Near a planet all moves are slower: 1 is far away
    fn near(&self) -> f64 {
        (1.6 * (self.goal.far - self.floor) / self.goal.far).min(1.0)
    }
    /// The target is a body and it fills much of the view: moves go round it
    pub fn round(&self) -> bool {
        self.floor > 0.0 && self.goal.far < 12.0 * self.floor
    }
    /// Metres each second while a key is down
    pub fn pace(&self, fast: f64) -> f64 {
        SPEED * fast * self.height()
    }
    pub fn turn(&mut self, x: f64, y: f64) {
        self.stop();
        let k = TURN as f64 * self.near();
        self.goal.yaw += x * k;
        self.goal.pitch = (self.goal.pitch + y * k).clamp(-PITCH, PITCH);
    }
    /// The things move with the mouse
    pub fn pan(&mut self, x: f64, y: f64, high: f32) {
        if self.round() {
            return self.turn(x, y);
        }
        self.stop();
        let g = &mut self.goal;
        g.off += (-g.right() * x + g.up() * y) * pixel(1.0, high) as f64 * g.far;
    }
    /// `at`: the mouse, pixels from the middle. `on`: the thing under it, from the anchor. It stays under the mouse.
    /// A thing far behind the target does not count: then it is the place under the mouse, as deep as the target.
    pub fn zoom(&mut self, factor: f64, at: DVec2, on: Option<DVec3>, high: f32) {
        self.stop();
        let g = &mut self.goal;
        let far = (self.floor + (g.far - self.floor) / factor).clamp(self.floor + self.least, FAR);
        if factor > 1.0 && !(self.floor > 0.0 && g.far < 12.0 * self.floor) {
            let eye = g.eye();
            let point = on.filter(|p| p.distance(eye) < DEEP * g.far).unwrap_or_else(|| g.off + (g.right() * at.x - g.up() * at.y) * pixel(1.0, high) as f64 * g.far);
            g.off = point + (g.off - point) * (far / g.far);
        }
        self.bumps = factor > 1.0 && far <= self.floor + self.least;
        g.far = far;
    }
    /// `go`: forward, right, up. `zoom`: 1 is nearer, -1 is farther. Each from -1 to 1.
    pub fn update(&mut self, dt: f64, go: DVec3, zoom: f64, fast: f64) {
        if go != DVec3::ZERO || zoom != 0.0 {
            self.stop();
        }
        // the longer the key is down, the faster it goes
        let full = zoom * (ZOOM.0 + (self.zooms.abs() * 2.6).max(0.0)).min(ZOOM.1);
        self.zooms += (full - self.zooms) * (1.0 - (-3.0 * dt).exp());
        if zoom == 0.0 && self.zooms.abs() < 0.01 {
            self.zooms = 0.0;
        }
        if self.zooms != 0.0 && self.flight.is_none() {
            let g = &mut self.goal;
            self.bumps = zoom > 0.0 && g.far <= self.floor + 1.001 * self.least;
            g.far = (self.floor + (g.far - self.floor) * (-self.zooms * fast.clamp(0.3, 2.0) * dt).exp()).clamp(self.floor + self.least, FAR);
        }
        let k = 1.0 - (-FOLLOW * dt).exp();
        self.speed += (go.clamp_length_max(1.0) * SPEED * fast - self.speed) * (1.0 - (-5.0 * dt).exp());
        if self.flight.is_none() && self.speed.length() > 1e-4 {
            let v = self.speed * dt;
            if self.round() {
                let turn = v * (self.goal.far - self.floor) / self.floor * 57.3;
                self.goal.yaw += turn.y / self.goal.pitch.to_radians().cos().max(0.2);
                self.goal.pitch = (self.goal.pitch + turn.x).clamp(-PITCH, PITCH);
            } else {
                let g = &mut self.goal;
                g.off += (g.right() * v.y - g.back() * v.x + g.up() * v.z) * g.far;
            }
        }
        // all of the galaxy, and not the empty space round it: the scene limits the target
        if let Some(f) = &mut self.flight {
            f.age += dt;
            let end = f.age >= f.time;
            self.now = if end { self.goal } else { f.at() };
            if end {
                self.flight = None;
            }
            return;
        }
        let (n, g) = (&mut self.now, &mut self.goal);
        g.far = g.far.max(self.floor + self.least);
        if self.floor > 0.0 && g.far < 12.0 * self.floor {
            g.off *= (-3.0 * dt).exp();                     // the body comes to the middle
        }
        n.yaw += (g.yaw - n.yaw) * k;
        n.pitch += (g.pitch - n.pitch) * k;
        let (from, to) = ((n.far - self.floor).max(self.least * 0.5), g.far - self.floor);
        let far = self.floor + from * (to / from).powf(k);
        // while it zooms, the point under the mouse stays: the target must keep step with the distance
        let left = if (n.far - g.far).abs() > 1e-3 * g.far { ((far - g.far) / (n.far - g.far)).clamp(0.0, 1.0) } else { 1.0 - k };
        n.off = g.off + (n.off - g.off) * left;
        n.far = far;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Gaze = Gaze { yaw: 30.0, pitch: 25.0, far: 1e12, off: DVec3::ZERO };
    const HIGH: f32 = 1000.0;

    #[test]
    fn a_flight_goes_up_and_over_and_ends_exactly() {
        let mut d = Drift::new(START);
        // to a planet, 30 000 light years away
        let to = Gaze { yaw: 350.0, pitch: 10.0, far: 2e7, off: DVec3::new(2.8e20, 1e19, -3e17) };
        d.fly(to);
        let (mut top, mut frames, mut old) = (0.0f64, 0, d.now);
        while d.flies() {
            d.update(1.0 / 60.0, DVec3::ZERO, 0.0, 1.0);
            let n = d.now;
            top = top.max(n.far);
            frames += 1;
            assert!(n.far.is_finite() && (n.far / old.far).ln().abs() < 0.4, "a jump in size at frame {frames}: {} {}", old.far, n.far);
            assert!((n.off - old.off).length() < 0.4 * n.far.max(old.far), "a jump at frame {frames}");
            old = n;
        }
        assert!(top > 5e19 && (200..1000).contains(&frames), "{top:e} {frames}");
        assert_eq!((d.now.off, d.now.far), (to.off, to.far));
        assert!((d.now.yaw + 10.0).abs() < 1e-9, "the short way round: {}", d.now.yaw);
        // only nearer, and then back
        for far in [3e7, 1e21] {
            d.fly(Gaze { far, ..d.now });
            while d.flies() {
                d.update(1.0 / 60.0, DVec3::ZERO, 0.0, 1.0);
            }
            assert!((d.now.far / far - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn a_zoom_keeps_the_thing_under_the_mouse() {
        let mut d = Drift::new(START);
        let star = DVec3::new(1.2e11, 1.5e11, 0.0);
        let at = |d: &Drift| d.now.seen(star - d.now.eye(), HIGH).unwrap();
        let mouse = at(&d);
        for _ in 0..12 {
            d.zoom(1.5, mouse, Some(star), HIGH);
            for _ in 0..7 {
                d.update(1.0 / 60.0, DVec3::ZERO, 0.0, 1.0);
                assert!(at(&d).distance(mouse) < 2.0, "{} {mouse}", at(&d));
            }
        }
    }

    /// The user: the view jumps forward by many times its distance. The mouse was on a star far behind the target.
    #[test]
    fn a_zoom_does_not_jump_to_a_far_thing() {
        for behind in [0.5, 1.0, 2.0, 10.0, 100.0, 1e6] {
            let mut d = Drift::new(START);
            let far = d.goal.far;
            let star = d.goal.eye() - d.goal.back() * far * behind;
            let eye = d.goal.eye();
            d.zoom(1.15, DVec2::ZERO, Some(star), HIGH);
            let moved = (d.goal.eye() - eye).length() / far;
            println!("a thing at {behind} times the distance: the eye moves by {moved:.2} of it");
            assert!(moved < 0.5, "{behind}: {moved}");
        }
    }

    #[test]
    fn it_lands_softly_and_speed_follows_the_size() {
        let mut d = Drift::new(Gaze { far: 5e8, ..START });
        (d.floor, d.least) = (6e6, 2e4);
        for _ in 0..600 {
            d.update(1.0 / 60.0, DVec3::ZERO, 1.0, 1.0);
            assert!(d.height() >= 1.9e4);
        }
        assert!((d.height() - 2e4).abs() < 100.0, "{}", d.height());
        assert!(d.pace(1.0) < 2e4 && d.round());
        // from there to the full galaxy with one key
        let mut frames = 0;
        while d.now.far < 1e21 {
            d.update(1.0 / 60.0, DVec3::ZERO, -1.0, 1.0);
            frames += 1;
            assert!(frames < 1200);
        }
        println!("up in {:.1} s", frames as f64 / 60.0);
        d.floor = 0.0;
        assert!(d.pace(1.0) > 1e20);
    }

    #[test]
    fn keys_and_pans_go_the_right_way() {
        let mut d = Drift::new(START);
        for _ in 0..60 {
            d.update(1.0 / 60.0, DVec3::new(0.0, 1.0, 0.0), 0.0, 1.0);
        }
        assert!(d.now.off.dot(d.now.right()) > 1e11);
        let mut d = Drift::new(START);
        d.pan(50.0, 30.0, HIGH);
        assert!(d.goal.seen(-d.goal.eye(), HIGH).unwrap().distance(DVec2::new(50.0, 30.0)) < 0.5);
    }
}
