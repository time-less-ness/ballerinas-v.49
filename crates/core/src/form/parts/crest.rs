//! What stands on a head: crests, combs, crowns, helmets.

use super::feather::feather;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use glam::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crest {
    None,
    /// Lies back in one point
    Swept,
    /// A fan that stands across the length
    Fan,
    /// One or two long plumes
    Plume,
    /// Two tufts, as an owl has
    Tufts,
    /// Red skin with points: a cock
    Comb,
    /// A round brush
    Pompom,
    /// A plate of horn
    Helmet,
    /// A crown of thin stalks with ends like drops
    Crown,
}

impl Crest {
    /// The origin is the top of the head; `size` is the length of the crest.
    pub fn draw(self, pen: &mut Pen, size: f32, plume: Skin, bare: Skin, dice: &mut Dice) {
        if self == Crest::None || !pen.shows(size) {
            return;
        }
        // one feather: turned up from the back by `up`, and to the side
        let one = |pen: &mut Pen, x: f32, up: f32, side: f32, len: f32, wide: f32| {
            let f = Affine3A::from_translation(vec3(x, 0.0, 0.0)) * Affine3A::from_rotation_y(std::f32::consts::PI + side) * Affine3A::from_rotation_z(up);
            pen.inside(f, |pen| feather(pen, len, wide, 0.12, 0.6, 0.0));
        };
        pen.skin(plume);
        match self {
            Crest::None => {}
            Crest::Swept => (0..5).for_each(|i| { let k = i as f32 / 4.0; one(pen, size * (0.35 - 0.5 * k), 0.75 - 0.5 * k, 0.12 * (k * 9.0).sin(), size * (1.0 - 0.45 * k), size * 0.16) }),
            Crest::Fan => (0..7).for_each(|i| { let k = i as f32 / 6.0; one(pen, size * 0.1 * (0.5 - k), 0.35 + 2.1 * k, 0.0, size * (0.75 + 0.25 * (k * 3.1).sin()), size * 0.15) }),
            Crest::Plume => (0..2).for_each(|i| one(pen, -0.1 * size, 0.55 - 0.15 * i as f32, 0.1 * i as f32, size * 1.8, size * 0.09)),
            Crest::Tufts => [-1.0, 1.0].iter().for_each(|z| (0..4).for_each(|i| {
                let f = Affine3A::from_translation(vec3(0.0, -0.05 * size, z * size * 0.55)) * Affine3A::from_rotation_x(z * 0.5) * Affine3A::from_rotation_z(1.75 + 0.13 * i as f32);
                pen.inside(f, |pen| feather(pen, size * (0.7 - 0.09 * i as f32), size * 0.2, 0.0, 0.8, 0.0));
            })),
            Crest::Comb => {
                pen.skin(bare);
                let n = 4 + dice.pick(&[0, 1, 2]);
                pen.sheet(12, 2, false, |u, v| {
                    let teeth = 0.55 + 0.45 * (u * n as f32 * std::f32::consts::PI).sin().abs();
                    vec3(size * (0.55 - 1.1 * u), size * (0.6 * v * teeth * (u * 3.1).sin().max(0.0).sqrt() - 0.12), size * 0.05 * (1.0 - v))
                });
            }
            Crest::Pompom => (0..12).for_each(|_| { let (a, b) = (dice.between(0.3, 2.8), dice.between(-1.1, 1.1)); one(pen, 0.0, a, b, size * 0.6, size * 0.16) }),
            Crest::Helmet => {
                pen.skin(bare);
                pen.loft(5, Vec3::Y, |s| vec3(size * (0.45 - 0.75 * s), size * (0.45 * (s * 2.8).sin() - 0.05), 0.0), |s| Section::flat(size * 0.10 * (s * 3.1).sin().max(0.0).sqrt(), size * 0.36 * (s * 3.1).sin().max(0.0).sqrt()));
            }
            Crest::Crown => (0..9).for_each(|_| {
                let (a, b) = (dice.between(1.0, 2.2), dice.between(-0.7, 0.7));
                let tip = vec3(-a.cos(), a.sin(), b.sin()) * size * 0.8;
                pen.stick(Vec3::ZERO, tip, size * 0.012, size * 0.008);
                pen.ball(tip, Vec3::splat(size * 0.055));
            }),
        }
    }
}
