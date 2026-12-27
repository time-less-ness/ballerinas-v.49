//! Feet and claws.

use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use glam::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foot {
    /// Three toes in front, one behind
    Perch,
    /// Skin between the toes
    Web,
    /// Skin at each toe, as a coot has
    Lobe,
    /// Thick toes with long claws
    Grab,
    /// Three short toes, no toe behind
    Run,
    /// Very long thin toes: walks on leaves
    Lily,
    /// Two in front, two behind: climbs
    Climb,
    /// Small and weak: hangs or flies all day
    Hang,
}

impl Foot {
    /// The foot stands on y = 0 with the ankle above the origin. `size` is the length of the middle toe.
    /// `grip` from 0 (flat) to 1 (closed).
    pub fn draw(self, pen: &mut Pen, size: f32, claws: f32, grip: f32, scales: Skin, claw: Skin) {
        if !pen.shows(size) {
            return;
        }
        // (angle from forward in degrees, length)
        let toes: &[(f32, f32)] = match self {
            Foot::Perch | Foot::Grab | Foot::Lobe => &[(-38.0, 0.8), (0.0, 1.0), (38.0, 0.8), (180.0, 0.6)],
            Foot::Web => &[(-34.0, 0.95), (0.0, 1.0), (34.0, 0.95), (175.0, 0.25)],
            Foot::Run => &[(-32.0, 0.75), (0.0, 1.0), (32.0, 0.75)],
            Foot::Lily => &[(-42.0, 1.4), (0.0, 1.7), (42.0, 1.4), (180.0, 1.5)],
            Foot::Climb => &[(-16.0, 1.0), (16.0, 0.9), (165.0, 0.9), (195.0, 0.8)],
            Foot::Hang => &[(-20.0, 0.5), (0.0, 0.6), (20.0, 0.5)],
        };
        let thick = size * match self { Foot::Grab => 0.12, Foot::Lily => 0.05, Foot::Run => 0.13, _ => 0.075 };
        let toe = |a: f32, len: f32, s: f32| {
            // it goes out, with a soft arch, and bends down when it grips
            let (z, x) = a.to_radians().sin_cos();
            let out = len * size * s * (1.0 - 0.35 * grip * s);
            vec3(x * out, thick + size * 0.10 * (s * 3.1).sin() - grip * size * 0.75 * s * s, z * out)
        };
        for &(a, len) in toes {
            pen.skin(scales);
            pen.loft(3, Vec3::Y, |s| toe(a, len, s), |s| {
                let r = thick * (1.0 - 0.35 * s) * (1.0 + 0.12 * (s * 19.0).sin());
                if self == Foot::Lobe { Section::flat(r + size * 0.13 * (s * 9.4).sin().abs() * ss(0.1, 0.3, s), r * 0.6) } else { Section::round(r) }
            });
            if claws > 0.05 {
                pen.skin(claw);
                let (from, before) = (toe(a, len, 1.0), toe(a, len, 0.9));
                let (dir, c) = ((from - before).normalize_or(Vec3::X), size * (0.12 + 0.35 * claws) * if self == Foot::Grab { 1.3 } else { 0.8 });
                pen.loft(2, Vec3::Y, |s| from + dir * c * s * (1.0 - 0.3 * s) + Vec3::Y * (0.25 * c * (s * 2.2).sin() - 0.75 * c * s * s), |s| Section::round(thick * 0.6 * (1.0 - s)));
            }
        }
        if self == Foot::Web && pen.shows(size * 0.6) {
            let mut web = scales;
            web.stuff = Stuff::Membrane;
            pen.skin(web);
            for k in 0..2 {
                let ((a, la), (b, lb)) = (toes[k], toes[k + 1]);
                pen.sheet(3, 2, false, |u, v| toe(a, la, u * 0.97).lerp(toe(b, lb, u * 0.97), v) * vec3(1.0, 0.7, 1.0) * (1.0 - 0.15 * (v * 3.14).sin() * u * u));
            }
        }
    }
}
