//! Layer 1: noise, cells and curves. All formulas use these.

use crate::seed::mix;
use glam::*;

#[inline(always)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth step from 0 at `a` to 1 at `b`
#[inline(always)]
pub fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A soft line at `c`, `w` wide
#[inline(always)]
pub fn edge(x: f32, c: f32, w: f32) -> f32 {
    (-((x - c) / w).powi(2)).exp()
}

/// A number from 0 to 1 for a grid point
#[inline(always)]
pub fn dot_lot(p: IVec3, s: u32) -> u32 {
    let h = (p.x as u32).wrapping_mul(0x9E3779B1) ^ (p.y as u32).wrapping_mul(0x85EBCA77) ^ (p.z as u32).wrapping_mul(0xC2B2AE3D) ^ s.wrapping_mul(0x27D4EB2F);
    let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B3C6D);
    let h = (h ^ (h >> 12)).wrapping_mul(0x297A2D39);
    h ^ (h >> 15)
}

#[inline(always)]
pub fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16777216.0
}

/// Smooth noise from -1 to 1
#[inline]
pub fn noise(p: Vec3, s: u32) -> f32 {
    let i = p.floor();
    noise_in(i.as_ivec3(), p - i, s)
}

/// The same for places that need 64 bits: a small stone on a land of 100 km
#[inline]
pub fn noise_far(p: DVec3, s: u32) -> f32 {
    let i = p.floor();
    noise_in(i.as_ivec3(), (p - i).as_vec3(), s)
}

/// `i` is the cell, `f` the place in it from 0 to 1
#[inline(always)]
fn noise_in(i: IVec3, f: Vec3, s: u32) -> f32 {
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let g = |x: i32, y: i32, z: i32| {
        // one of 12 directions to the middle of an edge
        let h = dot_lot(i + ivec3(x, y, z), s) >> 24;
        let d = f - vec3(x as f32, y as f32, z as f32);
        let (a, b) = match h % 3 { 0 => (d.x, d.y), 1 => (d.y, d.z), _ => (d.z, d.x) };
        (if h & 64 == 0 { a } else { -a }) + (if h & 128 == 0 { b } else { -b })
    };
    let x = |y, z| lerp(g(0, y, z), g(1, y, z), u.x);
    lerp(lerp(x(0, 0), x(1, 0), u.y), lerp(x(0, 1), x(1, 1), u.y), u.z)
}

/// Fractal noise: details at all sizes. `octaves` can be a part of a number, so a new octave fades in.
pub fn fbm(p: Vec3, octaves: f32, s: u32) -> f32 {
    let (mut sum, mut g, mut q, mut left) = (0.0, 0.5, p, octaves);
    let mut i = 0;
    while left > 0.0 {
        sum += g * left.min(1.0) * noise(q, s.wrapping_add(i));
        q = q * 2.03 + vec3(17.1, 9.7, 3.3);
        g *= 0.5;
        left -= 1.0;
        i += 1;
    }
    sum
}

/// Sharp crests, as on mountains and in gas
pub fn ridge(p: Vec3, octaves: f32, s: u32) -> f32 {
    let (mut sum, mut g, mut q, mut left, mut i) = (0.0, 0.5, p, octaves, 0);
    while left > 0.0 {
        sum += g * left.min(1.0) * (1.0 - noise(q, s.wrapping_add(i)).abs()).powi(2);
        q = q * 2.03 + vec3(17.1, 9.7, 3.3);
        g *= 0.5;
        left -= 1.0;
        i += 1;
    }
    sum
}

/// All that goes to and fro: a wing, a tail, a jaw, a branch. From -1 to 1, one turn is TAU.
///
/// Things have mass, so nothing turns back at once: it slows down, stops, and speeds up again. Never use a
/// triangle wave or `abs` for a movement. `haste` from 0 to 0.24 makes the way down faster than the way up.
pub fn swing(phase: f32, haste: f32) -> f32 {
    phase.sin() - haste * (2.0 * phase).sin()
}

/// Moves a point by noise, so that straight things become natural
pub fn bend(p: Vec3, a: f32, s: u32) -> Vec3 {
    p + a * vec3(fbm(p, 2.0, s), fbm(p + 31.7, 2.0, s ^ 1), fbm(p - 11.3, 2.0, s ^ 2))
}

/// Random points in space: (distance to the nearest, to the second, lot of the nearest)
pub fn cells(p: Vec3, s: u32) -> (f32, f32, u32) {
    let i = p.floor().as_ivec3();
    let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0);
    for k in 0..27 {
        let c = i + ivec3(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
        let h = dot_lot(c, s);
        let at = c.as_vec3() + vec3(unit(h), unit(h.wrapping_mul(0x9E3779B1)), unit(h.wrapping_mul(0x85EBCA77)));
        let d = at.distance_squared(p);
        if d < a {
            (b, a, id) = (a, d, h);
        } else if d < b {
            b = d;
        }
    }
    (a.sqrt(), b.sqrt(), id)
}

/// The nearest centre of a hexagon grid: (local point, lot of the cell)
pub fn hex(p: Vec2) -> (Vec2, u32) {
    let step = vec2(1.0, 3f32.sqrt());
    let near = |o: Vec2| { let c = ((p - o) / step).round(); (p - o - c * step, c * 2.0 + if o.x > 0.0 { Vec2::ONE } else { Vec2::ZERO }) };
    let (a, b) = (near(Vec2::ZERO), near(step / 2.0));
    let (q, c) = if a.0.length_squared() < b.0.length_squared() { a } else { b };
    (q, dot_lot(ivec3(c.x as i32, c.y as i32, 7), 5))
}

/// A curve through all points (Catmull-Rom). s runs from 0 to 1.
pub fn through<const N: usize>(v: &[[f32; N]], s: f32) -> [f32; N] {
    let n = v.len() - 1;
    let x = s.clamp(0.0, 1.0) * n as f32;
    let k = (x as usize).min(n - 1);
    let t = x - k as f32;
    let (b, c) = (v[k], v[k + 1]);
    let a = if k > 0 { v[k - 1] } else { std::array::from_fn(|i| 2.0 * b[i] - c[i]) };
    let d = if k + 2 <= n { v[k + 2] } else { std::array::from_fn(|i| 2.0 * c[i] - b[i]) };
    std::array::from_fn(|i| {
        b[i] + 0.5 * t * (c[i] - a[i] + t * (2.0 * a[i] - 5.0 * b[i] + 4.0 * c[i] - d[i] + t * (3.0 * (b[i] - c[i]) + d[i] - a[i])))
    })
}

/// A row of random numbers for the small choices inside one formula
#[derive(Clone, Debug)]
pub struct Dice(pub u64);

impl Dice {
    /// 0 to 1
    pub fn u(&mut self) -> f32 {
        self.0 = mix(self.0);
        (self.0 >> 40) as f32 / 16777216.0
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        lerp(a, b, self.u())
    }
    pub fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[((self.u() * v.len() as f32) as usize).min(v.len() - 1)]
    }
}

/// OKLCh colour (light 0..1, chroma 0..0.3, hue 0..1) to linear RGB
pub fn oklch(l: f32, c: f32, hue: f32) -> Vec3 {
    let (s, k) = (hue * std::f32::consts::TAU).sin_cos();
    let (a, b) = (c * k, c * s);
    let v = vec3(l + 0.396_337_78 * a + 0.215_803_76 * b, l - 0.105_561_346 * a - 0.063_854_17 * b, l - 0.089_484_18 * a - 1.291_485_5 * b);
    let v = v * v * v;
    vec3(4.076_741_7 * v.x - 3.307_711_6 * v.y + 0.230_969_94 * v.z, -1.268_438 * v.x + 2.609_757_4 * v.y - 0.341_319_4 * v.z,
        -0.004_196_086_3 * v.x - 0.703_418_6 * v.y + 1.707_614_7 * v.z).clamp(Vec3::ZERO, Vec3::ONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At each turn the speed goes through zero, with no jump
    #[test]
    fn a_swing_has_mass() {
        let n = 2000;
        let d = std::f32::consts::TAU / n as f32;
        for haste in [0.0, 0.2, 0.24] {
            let speed: Vec<f32> = (0..=n).map(|k| (swing((k + 1) as f32 * d, haste) - swing(k as f32 * d, haste)) / d).collect();
            assert!(speed.windows(2).all(|w| (w[0] - w[1]).abs() < 0.03), "a jump of the speed");
            assert_eq!(speed.windows(2).filter(|w| w[0] * w[1] < 0.0).count(), 2, "two turns in one beat");
        }
    }
}
