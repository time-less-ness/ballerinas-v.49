//! How an animal on legs stands on its feet: the parts of a leg, and the foot. The numbers are one table.

use super::foot::Foot;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use glam::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// On the tips of the toes, in a shoe of horn: deer, horse
    Hoof,
    /// On the toes, with soft pads: dog, cat
    Paw,
    /// On the whole sole: bear, ape, mouse
    Pad,
    /// Three long toes, as a bird has: a two-leg hunter
    Claw,
    /// A round column with nails: elephant
    Pillar,
}

/// One leg: the parts thigh, shin, cannon as parts of the hip height, their angles from straight down (radians, +
/// to the front), the height of the joint above the foot, and the length of the foot
pub struct Bones {
    pub long: [f32; 3],
    pub angle: [f32; 3],
    pub ankle: f32,
    pub foot: f32,
}

const fn b(long: [f32; 3], angle: [f32; 3], ankle: f32, foot: f32) -> Bones {
    Bones { long, angle, ankle, foot }
}

impl Stance {
    /// The parts of a hind leg (`front` false) or a fore leg. The knee of a hind leg is in front, the elbow of a fore
    /// leg is behind; `knees_back` turns a hind leg round, as some strange walkers have it.
    pub const fn bones(self, front: bool) -> Bones {
        match (self, front) {
            //                       thigh shin cannon      angles               ankle foot
            (Stance::Hoof, false) => b([0.36, 0.40, 0.36], [0.55, -0.72, 0.06], 0.09, 0.10),
            (Stance::Hoof, true) => b([0.30, 0.38, 0.36], [-0.5, 0.05, 0.0], 0.09, 0.10),
            (Stance::Paw, false) => b([0.40, 0.42, 0.26], [0.6, -0.75, 0.3], 0.05, 0.12),
            (Stance::Paw, true) => b([0.34, 0.44, 0.16], [-0.55, 0.06, 0.2], 0.05, 0.12),
            (Stance::Pad, false) => b([0.50, 0.48, 0.05], [0.35, -0.3, 0.0], 0.06, 0.30),
            (Stance::Pad, true) => b([0.44, 0.48, 0.05], [-0.35, 0.12, 0.0], 0.06, 0.22),
            (Stance::Claw, false) => b([0.40, 0.48, 0.32], [0.8, -0.7, 0.25], 0.04, 0.3),
            (Stance::Claw, true) => b([0.34, 0.44, 0.16], [-0.55, 0.1, 0.2], 0.05, 0.14),
            (Stance::Pillar, false) => b([0.50, 0.46, 0.04], [0.08, -0.08, 0.0], 0.08, 0.1),
            (Stance::Pillar, true) => b([0.48, 0.48, 0.04], [-0.06, 0.04, 0.0], 0.08, 0.1),
        }
    }

    /// How far the foot curls back in a step, in radians
    pub const fn curl(self) -> f32 {
        match self {
            Stance::Hoof => 1.4,
            Stance::Paw | Stance::Claw => 0.9,
            Stance::Pad => 0.5,
            Stance::Pillar => 0.15,
        }
    }

    /// The foot. The origin is the last joint, `high` above the ground; +x is forward. `r` is the half size of the
    /// leg at that joint, `long` the length of the foot.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(self, pen: &mut Pen, high: f32, r: f32, long: f32, claws: f32, skin: Skin, horn: Skin, pad: Skin) {
        if !pen.shows(r * 1.5) && !pen.shows(high) {
            return;
        }
        let ground = -high;
        match self {
            Stance::Hoof => {
                // the pastern goes down and forward, then the hoof: a short cone with a flat sole
                let top = vec3(high * 0.45, ground + high * 0.4, 0.0);
                pen.skin(skin);
                limb(pen, Vec3::ZERO, top, r * 0.95, r * 0.9);
                pen.skin(horn);
                let h = high * 0.5;
                let base = vec3(high * 0.55, ground, 0.0);
                pen.loft(3, Vec3::X, |s| base + vec3(-0.12 * h * s, h * (1.0 - s), 0.0), |s| {
                    let w = r * lerp(1.2, 0.95, s) * (1.0 - (s - 0.85).max(0.0) * 6.0).max(0.05).sqrt();
                    Section { wide: w, up: w * 1.1, down: w * 0.9 }
                });
                pen.loft(2, Vec3::Y, |s| base + vec3(r * 1.2 * (s - 0.5) * 2.0, 0.0, 0.0), |s| Section { wide: r * 1.15 * (1.0 - (2.0 * s - 1.0).powi(2)).max(0.0).sqrt(), up: r * 0.25, down: 0.0 });
            }
            Stance::Paw | Stance::Pad => {
                // the sole lies on the ground; toes in front
                let heel = if self == Stance::Pad { vec3(-long * 0.15, ground + r * 0.6, 0.0) } else { vec3(0.0, ground + r * 0.6, 0.0) };
                let toe = vec3(long * 0.75, ground + r * 0.45, 0.0);
                pen.skin(skin);
                limb(pen, Vec3::ZERO, heel, r, r * 0.95);
                pen.loft(4, Vec3::Y, |s| heel.lerp(toe, s), |s| {
                    let w = r * lerp(1.0, 1.25, s) * (1.0 - (s - 0.8).max(0.0) * 4.0).max(0.05).sqrt();
                    Section { wide: w, up: r * lerp(0.75, 0.5, s), down: r * 0.55 }
                });
                if pen.shows(r * 0.5) {
                    for i in 0..4 {
                        let z = (i as f32 - 1.5) * r * 0.55;
                        let at = toe + vec3(r * (0.25 - 0.12 * (i as f32 - 1.5).abs()), -r * 0.1, z);
                        pen.skin(pad);
                        pen.ball(at, vec3(r * 0.42, r * 0.34, r * 0.3));
                        if claws > 0.05 {
                            pen.skin(horn);
                            let c = r * (0.3 + 1.1 * claws) * if self == Stance::Pad { 1.4 } else { 1.0 };
                            pen.stick(at + vec3(r * 0.2, r * 0.05, 0.0), at + vec3(r * 0.2 + c, -r * 0.25, 0.0), r * 0.13, r * 0.02);
                        }
                    }
                }
            }
            Stance::Claw => {
                pen.skin(skin);
                limb(pen, Vec3::ZERO, vec3(0.0, ground + r * 0.5, 0.0), r, r * 0.8);
                pen.inside(Affine3A::from_translation(vec3(0.0, ground, 0.0)), |pen| Foot::Run.draw(pen, long, claws.max(0.3), 0.0, skin, horn));
            }
            Stance::Pillar => {
                pen.skin(skin);
                pen.loft(3, Vec3::X, |s| vec3(0.0, ground * s, 0.0), |s| Section::round(r * lerp(1.0, 1.18, s * s) * (1.0 - (s - 0.9).max(0.0) * 9.0).max(0.1).sqrt()));
                if pen.shows(r * 0.3) {
                    pen.skin(pad);
                    for i in 0..4 {
                        let a = (i as f32 - 1.5) * 0.42;
                        pen.ball(vec3(a.cos(), 0.0, a.sin()) * r * 1.12 + vec3(0.0, ground + r * 0.18, 0.0), vec3(r * 0.16, r * 0.17, r * 0.2));
                    }
                }
            }
        }
    }
}

/// A part of a limb from a to b, closed at both ends, so two of them can meet at a joint with no hole
pub fn limb(pen: &mut Pen, a: Vec3, b: Vec3, ra: f32, rb: f32) {
    // round ends as half balls: at a joint the two parts make one smooth knee
    let d = (b - a).normalize_or(Vec3::NEG_Y);
    let (a, b) = (a - d * ra * 0.85, b + d * rb * 0.85);
    let long = a.distance(b).max(1e-9);
    let (ca, cb) = ((ra * 0.85 / long).min(0.45), (rb * 0.85 / long).min(0.45));
    let up = if d.y.abs() > 0.8 { Vec3::X } else { Vec3::Y };
    let steps = pen.steps(long, 0.6).clamp(3, 6) + 4;
    pen.loft(steps, up, |s| a.lerp(b, s), |s| {
        let end = |x: f32, c: f32| (1.0 - (1.0 - (x / c).min(1.0)).powi(2)).max(0.0).sqrt();
        Section::round(lerp(ra, rb, s) * end(s, ca).min(end(1.0 - s, cb)))
    });
}
