//! The air of a land that moves: how far it has gone, and the gusts that roll over the land.
//!
//! The strength and the direction of the wind at a place are sums of sine waves. Four trains of waves of different
//! length go downwind, each at its own speed; where their tops meet, there is a gust. The shader has the waves
//! (godot/shaders/land_wind.gdshaderinc); this file has their phases.
//!
//! A way is the sum of all the small steps, not wind × time: when the wind changes, `wind × time` moves everything
//! that has been in the air for a long time, all at once. So `Air` keeps its place from one picture to the next.

use glam::{DVec2, Vec2};
use std::f64::consts::TAU;

/// The way of the air goes round after so many metres. It must be a multiple of the side of each box in
/// land_fall.gdshader (28, 24 and 48 m), and of ten times those of sand, which goes at 0.6, 0.7 ... of the wind.
pub const ROUND: f64 = 16_800.0;
/// The trains: waves (radians each metre), speed (parts of the wind), how fast that speed changes (radians each
/// second) and its start. The first two numbers must agree with land_wind.gdshaderinc.
const TRAINS: [(f64, f64, f64, f64); 4] = [(0.19, 2.0, 0.11, 0.0), (0.071, 2.4, 0.067, 1.3), (0.43, 0.5, 0.17, 2.1), (1.1, 0.35, 0.31, 4.0)];

#[derive(Clone, Debug)]
pub struct Air {
    /// The usual way of the wind: the trains go along it
    pub way: DVec2,
    /// Metres that the air has gone, x and z
    pub gone: DVec2,
    /// Metres that each train has gone
    roll: [f64; 4],
    last: Option<f64>,
}

impl Air {
    pub fn new(land: u64) -> Self {
        Air { way: super::usual(land), gone: DVec2::ZERO, roll: [0.0; 4], last: None }
    }
    /// To the time `time` with this wind
    pub fn step(&mut self, wind: Vec2, time: f64) {
        let wind = wind.as_dvec2();
        // the first time: as if this wind had blown from the start, so a picture is the same in each run
        let dt = self.last.map_or(time, |l| (time - l).clamp(0.0, 1.0));
        self.last = Some(time);
        self.gone = (self.gone + wind * dt).rem_euclid(DVec2::splat(ROUND));
        for (roll, (_, speed, turn, start)) in self.roll.iter_mut().zip(TRAINS) {
            *roll += wind.length() * speed * (1.0 + 0.27 * (turn * time + start).cos()) * dt;
        }
    }
    /// The phase of each train at a place of the land
    pub fn phases(&self, at: DVec2) -> [f32; 4] {
        let (a, b) = (at.dot(self.way), at.dot(self.way.perp()));
        let side = [0.0, 0.0, 0.08, 0.35];
        std::array::from_fn(|i| (TRAINS[i].0 * (a - self.roll[i]) + side[i] * b).rem_euclid(TAU) as f32)
    }
    /// The phase of the bend of the first two trains: their fronts are not straight
    pub fn bows(&self, at: DVec2) -> [f32; 2] {
        let b = at.dot(self.way.perp());
        [(0.045 * b).rem_euclid(TAU) as f32, (0.027 * b + 1.7).rem_euclid(TAU) as f32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{dvec2, vec2};

    /// After a long time, a small change of the wind moves nothing far
    #[test]
    fn a_change_of_wind_is_no_jump() {
        let mut a = Air::new(3);
        a.step(vec2(3.0, 1.0), 3000.0);
        let (gone, phases) = (a.gone, a.phases(DVec2::ZERO));
        a.step(vec2(4.0, -1.0), 3000.02);
        assert!(a.gone.distance(gone) < 0.1);
        for (p, q) in a.phases(DVec2::ZERO).iter().zip(phases) {
            let d = (p - q).abs();
            assert!(d.min(TAU as f32 - d) < 0.1, "{p} {q}");
        }
    }

    /// The gusts stay at their place on the land when the scene gets a new anchor
    #[test]
    fn an_anchor_moves_no_gust() {
        let mut a = Air::new(9);
        a.step(vec2(5.0, 2.0), 777.0);
        let (from, d) = (dvec2(5000.0, 7000.0), dvec2(1501.0, -300.0));
        let (p, q) = (a.phases(from + d), a.phases(from));
        for i in 0..4 {
            let side = [0.0, 0.0, 0.08, 0.35][i];
            let way = q[i] as f64 + TRAINS[i].0 * d.dot(a.way) + side * d.dot(a.way.perp());
            assert!(((way - p[i] as f64) / TAU - ((way - p[i] as f64) / TAU).round()).abs() < 1e-5);
        }
    }
}
