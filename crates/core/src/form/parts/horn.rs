//! Horns, antlers and tusks.

use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use glam::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Horn {
    /// A log spiral: a ram with many turns, a gazelle with few, a kudu that screws out
    Spiral,
    /// Nearly straight, with a little curve: an oryx, a bull
    Spike,
    /// Bone with branches, as a deer has
    Antler,
    /// A short knob with skin on it: a giraffe
    Knob,
    /// On the nose, curved up: a rhino
    Nose,
}

impl Horn {
    /// The horn starts at the origin and grows up (+y), then back (-x) as it curls; +z is out from the head.
    /// `len` is its length along the curve, `thick` the half size at the root, `curl` turns of the spiral.
    pub fn draw(self, pen: &mut Pen, len: f32, thick: f32, curl: f32, skin: Skin, dice: &mut Dice) {
        if !pen.shows(len * 0.5) && !pen.shows(thick) {
            return;
        }
        pen.skin(skin);
        match self {
            Horn::Spiral | Horn::Spike => {
                let turns = if self == Horn::Spike { curl.min(0.15) } else { curl.max(0.1) };
                // the curve gets tighter to the tip (a log spiral), and moves out a little with each turn
                let path = spiral(len, turns * TAU, 0.18 + 0.1 * turns.min(1.0));
                let steps = pen.steps(len, turns * TAU + 0.5).clamp(4, 40);
                let ridges = if self == Horn::Spiral && turns > 0.5 { 1.0 } else { 0.0 };
                pen.loft(steps, Vec3::Z, path, |s| {
                    let r = thick * (1.0 - s).powf(0.75) + thick * 0.04;
                    let ring = 1.0 + 0.06 * ridges * (s * 60.0).sin();
                    Section { wide: r * ring, up: r * 1.15 * ring, down: r * 0.9 * ring }
                });
            }
            Horn::Antler => {
                // a main beam back and up, with tines to the front
                let beam = spiral(len, 0.9, 0.35);
                let steps = pen.steps(len, 1.2).clamp(4, 12);
                pen.loft(steps, Vec3::Z, &beam, |s| Section::round(thick * (1.0 - 0.75 * s) + thick * 0.05));
                let tines = 2 + (len / thick.max(1e-6) / 12.0).min(4.0) as usize;
                for i in 0..tines {
                    let s = 0.25 + 0.7 * (i as f32 + dice.between(0.0, 0.4)) / tines as f32;
                    let at = beam(s.min(1.0));
                    let l = len * dice.between(0.22, 0.38) * (1.0 - 0.4 * s);
                    let up = dice.between(0.6, 1.3);
                    let tip = at + vec3(up.cos() * 0.9, up.sin(), dice.between(-0.2, 0.3)).normalize() * l;
                    pen.stick(at, tip, thick * 0.45 * (1.0 - 0.5 * s), thick * 0.08);
                }
            }
            Horn::Knob => {
                pen.stick(Vec3::ZERO, vec3(-0.15 * len, len, 0.0), thick, thick * 0.8);
                pen.ball(vec3(-0.15 * len, len, 0.0), Vec3::splat(thick * 1.25));
            }
            Horn::Nose => {
                let steps = pen.steps(len, 1.0).clamp(4, 10);
                pen.loft(steps, Vec3::Z, |s| vec3(len * 0.35 * s - len * 0.25 * s * s, len * s, 0.0), |s| Section::round(thick * (1.0 - s).powf(0.9) + thick * 0.03));
            }
        }
    }
}

/// A curve of this length that turns by `turn` radians, tighter at its end, and goes out by `out` of its length
fn spiral(len: f32, turn: f32, out: f32) -> impl Fn(f32) -> Vec3 + Copy {
    // the heading at s: the curvature grows to the tip as e^(b s)
    let b = 1.2f32;
    let norm = (b.exp() - 1.0) / b;
    let n = 24;
    move |s: f32| {
        let mut p = Vec3::ZERO;
        let k = (s * n as f32).ceil() as usize;
        let d = s / k.max(1) as f32;
        for i in 0..k {
            let x = (i as f32 + 0.5) * d;
            let a = turn * ((b * x).exp() - 1.0) / b / norm;
            // starts up, turns back and down
            p += vec3(-a.sin(), a.cos(), out * (1.0 + 0.5 * (a / PI).min(2.0))) * d * len;
        }
        p
    }
}

/// A tusk: from the origin forward (+x) and down, the tip turns up and out (+z)
pub fn tusk(pen: &mut Pen, len: f32, thick: f32, bend: f32, skin: Skin) {
    if !pen.shows(len * 0.5) {
        return;
    }
    pen.skin(skin);
    let steps = pen.steps(len, 1.0 + bend).clamp(3, 12);
    // the heading goes from down to up along it
    let path = move |s: f32| {
        let (n, mut p) = (12, Vec3::ZERO);
        for i in 0..n {
            let a = -1.0 + bend * 2.2 * (i as f32 + 0.5) / n as f32 * s;
            p += vec3(a.cos(), a.sin(), 0.25) * s * len / n as f32;
        }
        p
    };
    pen.loft(steps, Vec3::Y, path, |s| Section::round(thick * (1.0 - s).powf(0.7) + thick * 0.05));
}
