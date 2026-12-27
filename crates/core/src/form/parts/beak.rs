//! Beaks. The numbers of all kinds are one table.

use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use glam::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beak {
    /// Seed eater
    Cone,
    /// Meat eater: the tip hangs down
    Hook,
    /// Fish spear
    Dagger,
    /// Mud prober
    Probe,
    /// Nectar drinker
    Needle,
    Spoon,
    /// Duck
    Flat,
    /// Large, light and coloured
    Banana,
    /// The tips cross
    Cross,
    /// A bag of skin below
    Pouch,
    /// Owl: short, in the feathers of the face
    Stub,
    /// Swallow, nightjar: almost only a mouth
    Gape,
    /// A horn on top
    Casque,
    /// Fish catcher with teeth
    Saw,
    /// The lower half is longer
    Skimmer,
    /// Boat: wide, high, with a small hook
    Shoe,
    /// Thick, high and strongly curved
    Parrot,
    /// Insect eater
    Tweezer,
}

/// Numbers of a beak. Sizes are for a length of 1.
struct BeakShape {
    /// Length and width, as a factor on the inputs `beak` and `beak_width`
    long: f32,
    wide: f32,
    /// Height at the root, for a width of 1
    high: f32,
    /// How fast it gets thin: 0.5 stays thick, 2 is thin soon
    taper: f32,
    /// Extra curve down, and a hook at the tip
    curve: f32,
    hook: f32,
    /// Width at the tip, for a width of 1 at the root
    tip_wide: f32,
    /// How high the tip is, for the height at the root
    tip_high: f32,
}

const fn shape(long: f32, wide: f32, high: f32, taper: f32, curve: f32, hook: f32, tip_wide: f32, tip_high: f32) -> BeakShape {
    BeakShape { long, wide, high, taper, curve, hook, tip_wide, tip_high }
}

impl Beak {
    const fn shape(self) -> BeakShape {
        match self {
            //                      long wide high taper curve hook tip_w tip_h
            Beak::Cone => shape(0.8, 1.1, 1.0, 0.9, 0.05, 0.0, 0.0, 0.0),
            Beak::Hook => shape(0.8, 0.9, 1.2, 0.6, 0.15, 0.5, 0.0, 0.0),
            Beak::Dagger => shape(1.3, 0.6, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0),
            Beak::Probe => shape(1.8, 0.35, 0.9, 0.5, 0.1, 0.0, 0.3, 0.3),
            Beak::Needle => shape(1.7, 0.25, 0.9, 0.35, 0.05, 0.0, 0.3, 0.3),
            Beak::Spoon => shape(1.5, 0.7, 0.45, 0.8, 0.0, 0.05, 1.9, 0.10),
            Beak::Flat => shape(1.1, 1.1, 0.6, 0.7, -0.08, 0.08, 1.05, 0.12),
            Beak::Banana => shape(1.7, 0.9, 1.6, 0.35, 0.25, 0.25, 0.1, 0.1),
            Beak::Cross => shape(0.9, 0.8, 1.1, 0.8, 0.15, 0.35, 0.0, 0.0),
            Beak::Pouch => shape(1.9, 0.8, 0.45, 0.4, 0.0, 0.12, 0.5, 0.15),
            Beak::Stub => shape(0.45, 0.8, 1.2, 0.6, 0.5, 0.5, 0.0, 0.0),
            Beak::Gape => shape(0.35, 2.0, 0.5, 0.9, 0.1, 0.15, 0.1, 0.0),
            Beak::Casque => shape(1.6, 0.8, 1.3, 0.5, 0.3, 0.1, 0.0, 0.0),
            Beak::Saw => shape(1.3, 0.5, 0.8, 0.6, 0.0, 0.25, 0.3, 0.2),
            Beak::Skimmer => shape(1.3, 0.35, 1.5, 0.7, 0.05, 0.0, 0.0, 0.3),
            Beak::Shoe => shape(1.2, 1.7, 1.0, 0.35, 0.05, 0.35, 0.5, 0.2),
            Beak::Parrot => shape(0.75, 1.1, 1.8, 0.5, 0.55, 0.6, 0.0, 0.0),
            Beak::Tweezer => shape(0.9, 0.45, 0.8, 0.8, 0.0, 0.0, 0.0, 0.0),
        }
    }

    /// `len` and `wide` in metres; `bent` from -1 (up) to 1 (down); `open` in radians
    pub fn draw(self, pen: &mut Pen, len: f32, wide: f32, bent: f32, open: f32, horn: Skin, bag: Skin) {
        let b = self.shape();
        let len = len * b.long;
        if !pen.shows(len) {
            return;
        }
        let (w, h) = (wide * b.wide, wide * b.high);
        let fall = len * (0.30 * bent + 0.5 * b.curve);
        let steps = pen.steps(len, 1.0 + 2.0 * b.hook + bent.abs()).max(3);
        let thin = |s: f32| (1.0 - s).max(0.0).powf(b.taper);
        let mid = |s: f32| -fall * s * s - b.hook * h * ss(0.6, 1.0, s).powi(2) * 0.9;
        let side = |s: f32, half: f32| {
            let end = (1.0 - ((s - 0.9).max(0.0) * 10.0).powi(2)).max(0.0).sqrt();
            let bulge = b.tip_wide * ss(0.35, 0.85, s);
            (w * half * thin(s).max(bulge) * end, h * (thin(s) * (1.0 - b.tip_high) + b.tip_high) * end)
        };
        pen.skin(horn);
        let drop = if self == Beak::Cross { w * 0.35 } else { 0.0 };
        // upper half
        pen.loft(steps, Vec3::Y, |s| vec3(len * s, h * 0.12 + mid(s), drop * s * s), |s| {
            let (w, h) = side(s, 0.5);
            Section { wide: w, up: h * 0.55, down: h * 0.10 }
        });
        // lower half
        let (short, turn) = (if self == Beak::Skimmer { 1.25 } else { 0.92 - 0.12 * b.hook }, Affine3A::from_rotation_z(-open));
        pen.inside(turn, |pen| {
            pen.loft(steps, Vec3::Y, |s| vec3(len * short * s, -h * 0.10 + mid(s * 0.8), -drop * s * s), |s| {
                let (w, h) = side(s, 0.45);
                Section { wide: w, up: h * 0.08, down: h * 0.28 }
            });
            if self == Beak::Pouch {
                pen.skin(bag);
                pen.loft(steps, Vec3::Y, |s| vec3(len * short * (s * 0.95 - 0.1), -h * 0.2 + mid(s * 0.8), 0.0), |s| {
                    let k = (s * std::f32::consts::PI).sin().max(0.0).powf(0.7);
                    Section { wide: w * 0.42 * k, up: 0.0, down: len * 0.22 * k * (1.2 - s) }
                });
                pen.skin(horn);
            }
        });
        if self == Beak::Casque {
            pen.loft(5, Vec3::Y, |s| vec3(len * (0.62 * s - 0.12), h * (0.5 + 0.35 * (s * 2.6).sin()), 0.0), |s| {
                Section::flat(w * 0.28 * (1.0 - s * s).max(0.0).sqrt(), h * 0.38 * (1.0 - s * s).max(0.0).sqrt())
            });
        }
        if self == Beak::Saw && pen.shows(h * 0.12) {
            for i in 0..14 {
                let s = 0.25 + 0.05 * i as f32;
                for z in [-1.0, 1.0] {
                    let at = vec3(len * s, mid(s), z * side(s, 0.5).0 * 0.9);
                    pen.stick(at, at - vec3(0.0, h * 0.16, 0.0), h * 0.03, 0.0);
                }
            }
        }
    }
}
