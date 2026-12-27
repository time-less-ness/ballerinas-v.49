//! Ears of animals on legs. The numbers of all kinds are one table.

use super::super::pen::*;
use super::super::surface::*;
use glam::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ear {
    /// A leaf with a point: dog, deer, cat
    Point,
    /// Short and round: bear, mouse
    Round,
    /// Long and narrow: hare, donkey
    Long,
    /// A large flap at the side of the head: elephant
    Flap,
    /// A hole with a small rim: lizards, birds
    Hole,
}

/// (width for a length of 1, where it is widest, how sharp the tip is, how deep the cup is, how far it leans)
const fn shape(e: Ear) -> (f32, f32, f32, f32, f32) {
    match e {
        Ear::Point => (0.55, 0.3, 1.6, 0.35, 0.25),
        Ear::Round => (0.95, 0.45, 0.5, 0.45, 0.1),
        Ear::Long => (0.38, 0.4, 1.0, 0.4, 0.15),
        Ear::Flap => (1.1, 0.5, 0.4, 0.12, 1.25),
        Ear::Hole => (0.5, 0.5, 0.5, 0.2, 0.0),
    }
}

impl Ear {
    /// The root is at the origin; the ear grows along +y, its open side looks along +x. `len` in metres.
    pub fn draw(self, pen: &mut Pen, len: f32, outside: Skin, inside: Skin) {
        if !pen.shows(len * 0.6) {
            return;
        }
        let (wide, top, tip, cup, lean) = shape(self);
        if self == Ear::Hole {
            pen.skin(inside);
            pen.ball(Vec3::ZERO, vec3(len * 0.12, len * 0.3, len * 0.3));
            return;
        }
        let (nu, nv) = if pen.shows(len * 0.25) { (6, 6) } else { (3, 2) };
        let at = move |u: f32, v: f32| {
            let y = v * 2.0 - 1.0;
            // the outline: widest at `top`, to a point or a round end at the tip
            let w = len * wide * 0.5 * (PI * u.powf(top / 0.5 * 0.5)).sin().max(0.0).powf(0.6) * (1.0 - u.powf(4.0 / tip)).max(0.0).powf(0.5);
            let deep = cup * w * (1.0 - y * y);
            vec3(-deep - lean * len * u * u * 0.3, len * u * (1.0 - lean * 0.45 * u), w * y)
        };
        pen.skin(outside);
        pen.sheet(nu, nv, false, |u, v| at(u, v));
        pen.skin(inside);
        pen.sheet(nu, nv, false, |u, v| at(u * 0.85, v * 0.8 + 0.1) + vec3(len * 0.03, len * 0.04, 0.0));
    }
}
