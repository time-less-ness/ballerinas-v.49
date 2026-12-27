//! How animals move, one by one and together (HERD, "near").
//!
//! 1. `style`   short lists of numbers: a cloud of starlings, a V of geese, vultures in warm air, sparrows, bats ...
//! 2. `rules`   where each one wants to go: boids (stay apart, same direction, stay near) and the forms
//! 3. `air`     what a body with wings can do about it: it banks to turn, pays for a climb, glides and beats
//! 4. `ground`  stand, look, peck, step, hop, run
//! 5. `flock`   the group in time: steps of 1/30 s, alarm that goes from bird to bird, start and landing
//! 6. `habit`, `herd`   animals on legs: groups that graze, wander, rest and run, each with a movement of its own
//!
//! No engine here. A flock takes the height of the ground as a function, and gives for each animal a place, a
//! direction and its `Limbs`.

mod air;
mod flock;
mod ground;
mod habit;
mod herd;
mod model;
mod rules;
pub mod style;

pub use flock::{Flock, Show};
pub use habit::{Act, Band, Gains, Habit};
pub use herd::{Herd, Move, Parade, Stride};
pub use model::Model;
pub use style::{Style, Way};

use crate::form::bodies::flyer;
use crate::form::inputs::{Inputs, Values};
use crate::form::rig::Limbs;
use crate::form::tools::Dice;
use glam::*;

pub const G: f32 = 9.81;

/// What the body of a kind can do. All from its span, wing form and legs.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// Metres
    pub span: f32,
    /// Metres each second where the wings carry the body well
    pub cruise: f32,
    /// Beats each second
    pub beats: f32,
    /// How quickly it rolls, in radians each second
    pub nimble: f32,
    /// Height of the hips in metres
    pub hip: f32,
    /// Metres each second on foot
    pub walk: f32,
    pub hops: bool,
    /// Metres forward for one metre down
    pub glide: f32,
    /// How much this kind likes company, 0 to 1
    pub social: f32,
}

impl Build {
    pub fn new(parts: &flyer::Parts, v: &Values, level: f32) -> Self {
        let f = flyer::Flyer::read(v);
        let span = (f.span * level).max(1e-3);
        // lift carries the weight: m g = 1/2 rho v^2 S c
        let area = span * span / f.wing_long;
        let hip = flyer::hip(parts, v, level).max(0.02 * span);
        Build {
            span,
            cruise: (2.0 * flyer::mass(span) * G / (1.2 * area * 0.55)).sqrt().clamp(1.0, 40.0),
            beats: flyer::beats(&f, level),
            nimble: (5.5 / span.sqrt()).clamp(1.0, 14.0),
            hip,
            walk: 0.4 * (G * hip).sqrt(),
            hops: flyer::hops(&f, parts, span),
            glide: f.glide_ratio.max(4.0),
            social: f.flock,
        }
    }
}

/// Moves `x` to `to` as a thing with mass: no jump of the place or of the speed, and it does not swing over
#[inline]
fn spring(x: &mut f32, v: &mut f32, to: f32, rate: f32, dt: f32) {
    // the exact answer, so a large step is safe too
    let e = (-rate * dt).exp();
    let d = *x - to;
    let c = *v + rate * d;
    *x = to + (d + c * dt) * e;
    *v = (*v - rate * c * dt) * e;
}

/// The short way from angle a to angle b
#[inline]
fn short(a: f32, b: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (b - a + PI).rem_euclid(TAU) - PI
}

/// A value and its speed
#[derive(Clone, Copy, Default, Debug)]
struct Soft(f32, f32);

impl Soft {
    fn to(&mut self, to: f32, rate: f32, dt: f32) {
        spring(&mut self.0, &mut self.1, to, rate, dt);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Task {
    /// In the air with the others
    Roam,
    /// To a place on the ground
    Land,
    Stand,
    Peck,
    Step,
    /// Away from something, on foot
    Run,
}

/// One animal
#[derive(Clone, Debug)]
struct Bird {
    /// The leader of a V changes, so the place in the list is not a name
    id: u16,
    /// The middle of the body in the air, the feet on the ground. Metres.
    at: Vec3,
    v: Vec3,
    /// Radians: 0 looks along +x, positive turns to +z (its right)
    heading: Soft,
    roll: Soft,
    pitch: Soft,
    power: Soft,
    stride: Soft,
    fold: Soft,
    raise: Soft,
    brake: Soft,
    look: Soft,
    look_to: f32,
    down: Soft,
    phase: f32,
    /// Now between two rows of beats, and seconds until that changes
    glides: bool,
    bout: f32,
    aloft: bool,
    /// 1 when all of its pixels are the flying mesh
    air: f32,
    task: Task,
    timer: f32,
    goal: Vec3,
    /// Seconds since the start or the landing
    age: f32,
    /// 1 at a fright, then less. The sign is the side to turn to.
    alarm: f32,
    alarm_side: f32,
    /// The ground below and in front, in metres
    floor: f32,
    /// Slow noise for its own will
    will: Vec2,
    /// Its nearest neighbours
    near: [u16; rules::NEAR],
    near_count: u8,
    /// Which warm air it uses, counted
    leg: u32,
    dice: Dice,
    was: Show,
}

impl Bird {
    fn new(id: u16, at: Vec3, heading: f32, aloft: bool, mut d: Dice) -> Self {
        let soft = Soft::default();
        let mut b = Bird {
            id, at, v: Vec3::ZERO, heading: Soft(heading, 0.0), roll: soft, pitch: soft, power: soft, stride: soft, fold: soft, raise: soft, brake: soft, look: soft, look_to: 0.0, down: soft,
            phase: if aloft { d.u() * std::f32::consts::TAU } else { 0.0 }, glides: false, bout: d.u() * 2.0, aloft, air: aloft as i32 as f32,
            task: if aloft { Task::Roam } else { Task::Stand }, timer: d.u() * 3.0, goal: at, age: 99.0, alarm: 0.0, alarm_side: 1.0, floor: at.y,
            will: vec2(d.between(-1.0, 1.0), d.between(-1.0, 1.0)), near: [0; rules::NEAR], near_count: 0, leg: 0, dice: d,
            was: Show { who: id, at, turn: Quat::IDENTITY, air: 0.0, limbs: Limbs::STILL, stride: 0.0 },
        };
        b.was = b.show();
        b
    }
    fn ahead(&self) -> Vec3 {
        let (s, c) = self.heading.0.sin_cos();
        vec3(c, 0.0, s)
    }
    fn right(&self) -> Vec3 {
        let (s, c) = self.heading.0.sin_cos();
        vec3(-s, 0.0, c)
    }
    fn show(&self) -> Show {
        let turn = Quat::from_rotation_y(-self.heading.0) * Quat::from_rotation_z(self.pitch.0) * Quat::from_rotation_x(self.roll.0);
        Show {
            who: self.id, at: self.at, turn, air: self.air, stride: self.stride.0.max(0.0),
            limbs: Limbs { phase: self.phase, power: self.power.0.max(0.0), raise: self.raise.0, fold: self.fold.0.clamp(0.0, 1.0), look: self.look.0, down: self.down.0.max(0.0), brake: self.brake.0.clamp(0.0, 1.0), there: 1.0 },
        }
    }
}
