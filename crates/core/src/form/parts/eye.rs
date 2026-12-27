//! Eyes.

use super::super::pen::*;
use super::super::surface::*;
use glam::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eye {
    /// All dark, as in most small animals
    Bead,
    /// A coloured iris
    Ring,
    /// A bare ring of skin round it
    Bare,
    /// A ridge of bone above: an angry look
    Brow,
    /// Faces forward, in a disc
    Owl,
}

impl Eye {
    /// The eye looks along +x. `r` is its half size.
    pub fn draw(self, pen: &mut Pen, r: f32, iris: Vec3, lid: Skin) {
        if !pen.shows(r * 2.0) {
            return;
        }
        let mut s = Skin::new(Stuff::Eye, if self == Eye::Bead { Vec3::splat(0.012) } else { iris });
        s.mark = lid.base * 0.3;
        if matches!(self, Eye::Bare | Eye::Brow) {
            let mut l = lid;
            if self == Eye::Bare {
                l.base = iris.lerp(vec3(0.6, 0.45, 0.35), 0.5);
            }
            pen.skin(l);
            pen.ball(vec3(-r * 0.35, 0.0, 0.0), vec3(r * 0.75, r * 1.35, r * 1.35));
        }
        pen.skin(s);
        // half a ball, u from the front
        let n = pen.sides(r).max(6);
        pen.sheet(3, n, true, |u, v| {
            let ((a, b), (c, d)) = ((u * 1.9).sin_cos(), (v * std::f32::consts::TAU).sin_cos());
            vec3(b * 0.75, a * d, a * c) * r
        });
        if self == Eye::Brow {
            pen.skin(lid);
            pen.loft(3, Vec3::Y, |s| vec3(r * (0.25 + 0.5 * (s * 3.1).sin()), r * (0.75 + 0.35 * s), r * (1.3 - 2.6 * s)), |s| Section::round(r * 0.32 * (s * 3.1).sin().max(0.02)));
        }
    }
}
