//! The picture of the arms, seen from above. The volume shader makes the disc from it.

use crate::form::tools::*;
use crate::galaxy::Galaxy;
use glam::{dvec3, vec3, DVec3, IVec3, Vec3};
use rayon::prelude::*;

/// The picture is this wide, in light years
pub const WIDE: f64 = 110_000.0;

/// The arms are not perfect: they bend. From a place in the disc to the place in the smooth arms (thousands of light years)
fn bent(p: Vec3) -> Vec3 {
    p + 2.6 * vec3(fbm(p * 0.16, 3.0, 11), fbm(p * 0.16 + 40.0, 3.0, 12), 0.0) + 0.9 * vec3(fbm(p * 0.7, 3.0, 13), fbm(p * 0.7 + 40.0, 3.0, 14), 0.0)
}
/// And they are made of pieces: 0 to 1
fn lumps(p: Vec3) -> f32 {
    (0.5 + 1.3 * fbm(p * 0.9, 4.0, 16)).clamp(0.0, 1.0)
}
/// The same for a star at light years from the centre: where to read the density, and a factor for it
pub fn uneven(p: DVec3) -> (DVec3, f64) {
    let q = vec3((p.x / 1000.0) as f32, (p.y / 1000.0) as f32, 0.0);
    let b = bent(q) - q;
    (p + dvec3(b.x as f64, b.y as f64, 0.0) * 1000.0, 0.15 + 1.5 * (lumps(q) as f64).powi(2))
}

/// `n` x `n` pixels of 4 bytes: all stars of the arms, young blue stars, dust, pink gas
pub fn picture(g: &Galaxy, n: usize) -> Vec<u8> {
    if let Some(m) = g.map() {
        return drawn(m, n);
    }
    let one = |p: Vec3| g.arms(dvec3(p.x as f64 * 1000.0, p.y as f64 * 1000.0, 0.0)) as f32;
    (0..n * n).into_par_iter().flat_map_iter(|k| {
        // thousands of light years
        let at = |k: usize| ((k as f64 + 0.5) / n as f64 - 0.5) * WIDE / 1000.0;
        let p = vec3(at(k % n) as f32, at(k / n) as f32, 0.0);
        let (r, turn) = (p.length(), p.y.atan2(p.x));
        let q = bent(p);
        // wide arms with a soft edge; the middle is where the young stars are
        let core = one(q);
        let arm = core.powf(0.42);
        // the dust is on the inner side of an arm: look a little behind
        let back = |a: f32| { let (s, c) = a.sin_cos(); vec3(q.x * c - q.y * s, q.x * s + q.y * c, 0.0) };
        let lane = one(back(0.05 + 0.9 / r.max(2.0)));
        // feathers: short lines that leave the arm at an angle
        let w = vec3(r.max(0.5).ln() * 9.0 - turn * 1.0, turn * 6.0, 0.0);
        let round = vec3(w.x, 7.0 * turn.cos(), 7.0 * turn.sin());
        let feather = ridge(round * 0.9, 3.0, 15);
        let lumps = lumps(p);
        let young = (0.75 * core.powf(0.8) + 0.30 * arm) * (0.20 + 1.3 * lumps) * (0.4 + 0.8 * feather) + 0.10 * feather * feather * lumps;
        let dust = ss(0.35, 0.95, lane) * (0.4 + 0.9 * feather) * ss(1.2, 5.0, r) + 0.35 * ss(0.62, 0.9, feather) * ss(1.5, 5.0, r);
        let knots = cells(q * 1.1, 17);
        let pink = core * (1.0 - ss(0.12, 0.42, knots.0)) * ss(0.35, 0.65, lumps);
        [arm * (0.75 + 0.5 * lumps), young, dust, pink].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
    }).collect()
}

/// The same from a map (space/map.rs): its layers, with small lumps so it is not smooth as a photograph
fn drawn(m: &super::map::Map, n: usize) -> Vec<u8> {
    (0..n * n).into_par_iter().flat_map_iter(|k| {
        let at = |k: usize| ((k as f64 + 0.5) / n as f64 - 0.5) * WIDE;
        let (x, y) = (at(k % n), at(k / n));
        let [stars, young, dust, pink] = m.at(x, y).map(|v| v as f32);
        let lumps = lumps(vec3((x / 1000.0) as f32, (y / 1000.0) as f32, 0.0));
        [stars * (0.8 + 0.4 * lumps), young * (0.55 + 0.9 * lumps), dust, pink * (0.6 + 0.8 * lumps)].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
    }).collect()
}

/// Clouds that repeat, for the graphics card: `n`^3 pixels of 2 bytes. It is much faster there than noise.
pub fn mist(n: usize) -> Vec<u8> {
    let lot = |p: IVec3, period: i32, s: u32| unit(dot_lot(p.rem_euclid(IVec3::splat(period)), s));
    let soft = |x: Vec3, period: i32, s: u32| {
        let (i, f) = (x.floor().as_ivec3(), x.fract());
        let u = f * f * (3.0 - 2.0 * f);
        let at = |k: i32| lot(i + IVec3::new(k & 1, k >> 1 & 1, k >> 2), period, s);
        let line = |k: i32| lerp(at(k), at(k + 1), u.x);
        lerp(lerp(line(0), line(2), u.y), lerp(line(4), line(6), u.y), u.z)
    };
    (0..n * n * n).into_par_iter().flat_map_iter(|k| {
        let p = Vec3::new((k % n) as f32, (k / n % n) as f32, (k / n / n) as f32) / n as f32;
        [21u32, 22].map(|s| {
            let v: f32 = (0..4).map(|o| { let period = 4 << o; 0.5f32.powi(o + 1) * soft(p * period as f32, period, s + 10 * o as u32) }).sum::<f32>() / 0.9375;
            // more contrast: the sum of many is always near the middle
            ((0.5 + 1.7 * (v - 0.5)).clamp(0.0, 1.0) * 255.0) as u8
        })
    }).collect()
}

/// `mist` for the processor: the same numbers as the graphics card reads
pub struct Mist(Vec<u8>);
pub const MIST: usize = 64;

impl Mist {
    pub fn get() -> &'static Self {
        static ONE: std::sync::OnceLock<Mist> = std::sync::OnceLock::new();
        ONE.get_or_init(|| Mist(mist(MIST)))
    }
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
    /// Both bytes at a point, 0 to 1. It repeats after 1.
    pub fn at(&self, p: Vec3) -> (f32, f32) {
        let p = p * MIST as f32 - 0.5;
        let (i, f) = (p.floor().as_ivec3(), p - p.floor());
        let one = |k: i32| {
            let q = (i + IVec3::new(k & 1, k >> 1 & 1, k >> 2)).rem_euclid(IVec3::splat(MIST as i32));
            let n = 2 * (q.x as usize + MIST * (q.y as usize + MIST * q.z as usize));
            glam::Vec2::new(self.0[n] as f32, self.0[n + 1] as f32)
        };
        let line = |k: i32| one(k).lerp(one(k + 1), f.x);
        let v = line(0).lerp(line(2), f.y).lerp(line(4).lerp(line(6), f.y), f.z) / 255.0;
        (v.x, v.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_has_arms_and_the_mist_repeats() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let t = std::time::Instant::now();
        let a = picture(&g, 256);
        println!("{:.1} ms", t.elapsed().as_secs_f64() * 1e3);
        let of = |k: usize| a.iter().skip(k).step_by(4).map(|v| *v as f64).collect::<Vec<_>>();
        for (k, name) in ["arms", "young", "dust", "pink"].iter().enumerate() {
            let v = of(k);
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            assert!(mean > 1.0 && mean < 160.0, "{name}: {mean}");
            assert!(v.iter().any(|x| *x > 150.0), "{name} is never strong");
        }
        let m = mist(16);
        let at = |x: usize, y: usize| m[2 * (x + 16 * y)] as i32;
        let edge = (0..16).map(|y| (at(15, y) - at(0, y)).abs()).max().unwrap();
        let inside = (0..16).map(|y| (at(7, y) - at(8, y)).abs()).max().unwrap();
        assert!(edge < inside + 90, "{edge} {inside}");
    }
}
