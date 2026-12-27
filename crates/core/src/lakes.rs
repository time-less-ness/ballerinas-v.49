//! Lakes in the low hollows of a wet land. The water fills a hollow to the lowest point of its rim, so the shore
//! is always a line on the ground and no water stands in the air.
//!
//! The steps for one lake:
//!
//! 1. A cell of the land has a lake by its seed and by how wet the land is. Some points of the cell are tried; the
//!    flattest low place wins.
//! 2. The level is the lowest ground on a band round the hollow (from 0.78 R to 1.3 R), a little lower.
//! 3. `carve` makes the ground lower inside: a bowl under the water and a soft beach at the shore. It never makes
//!    the ground higher, so the band stays over the level and holds the water.
//!
//! All is a function of the seed of the land and of its ground (README section 1).

use crate::form::tools::{lerp, noise, ss};
use crate::seed::*;
use glam::{dvec2, vec3, DVec2};
use rayon::prelude::*;

/// The most lakes round one place
pub const MOST: usize = 16;
/// Metres: the side of a cell that can have a lake, and how far round the eyes they are looked for
const CELL: f64 = 900.0;
const FAR: f64 = 6000.0;
/// The water disc goes to here (of the radius): all the shore is inside it
pub const DISC: f32 = 1.3;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Lake {
    pub centre: DVec2,
    /// Metres
    pub r: f32,
    /// Height of the water
    pub level: f32,
    /// Metres of water at the middle
    pub deep: f32,
    seed: u32,
}

impl Lake {
    /// The distance from the middle for a shore at 1: the shore is not a circle
    fn reach(&self, p: DVec2) -> f32 {
        let d = (p - self.centre).as_vec2() / self.r;
        let bend = 0.6 * noise(vec3(d.x * 1.1, d.y * 1.1, 0.5), self.seed) + 0.4 * noise(vec3(d.x * 2.7, d.y * 2.7, 1.5), self.seed ^ 3);
        d.length() / (1.0 + 0.22 * bend)
    }
    /// The ground after the lake has cut it
    fn carve(&self, p: DVec2, h: f32) -> f32 {
        if p.distance_squared(self.centre) > (1.7 * self.r as f64).powi(2) {
            return h;
        }
        let x = self.reach(p);
        let target = if x < 1.0 {
            self.level + 0.3 - (self.deep + 0.3) * ss(1.0, 0.4, x)
        } else {
            self.level + 0.3 + 0.06 * self.r * (x - 1.0)
        };
        let w = ss(1.6, 1.0, x);
        h - w * (h - target).max(0.0)
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Lakes {
    pub all: [Lake; MOST],
    pub n: usize,
}

impl Lakes {
    pub fn list(&self) -> &[Lake] {
        &self.all[..self.n]
    }
    /// The height of the ground `h` at `p`, after the lakes
    pub fn carve(&self, p: DVec2, h: f32) -> f32 {
        self.list().iter().fold(h, |h, l| l.carve(p, h))
    }
    /// The height of the water of a lake at `p`, if a lake is there. The ground can be over it: then it is shore.
    pub fn water(&self, p: DVec2) -> Option<f32> {
        self.list().iter().find(|l| p.distance_squared(l.centre) < (DISC * l.r) as f64 * (DISC * l.r) as f64).map(|l| l.level)
    }

    /// The lakes round `centre`. `height` is the ground with no lakes (place, size of a pixel). `wet` from 0 to 1:
    /// how many. `sea`: the height of the sea; a lake must be over it. No lake comes near `keep` (the first place).
    pub fn find(height: impl Fn(DVec2, f32) -> f32 + Sync, land: u64, centre: DVec2, wet: f32, sea: Option<f32>, keep: DVec2) -> Lakes {
        let mut out = Lakes::default();
        if wet <= 0.0 {
            return out;
        }
        let own = seed(&[land, text_hash("lakes")]);
        let c = (centre / CELL).floor();
        let r = (FAR / CELL) as i64;
        let cells: Vec<(i64, i64)> = (-r..=r).flat_map(|x| (-r..=r).map(move |z| (x, z))).map(|(x, z)| (c.x as i64 + x, c.y as i64 + z)).collect();
        let mut found: Vec<(f64, Lake)> = cells.par_iter().filter_map(|&(x, z)| {
            let mut lot = Rng::new(seed(&[own, x as u64, z as u64]), 1);
            let mut u = || u01(lot.next());
            if u() > 0.55 * wet as f64 {
                return None;
            }
            let rr = lerp(40.0, 220.0, (u() as f32).powi(2));
            let mut best: Option<(f32, Lake)> = None;
            for _ in 0..5 {
                let p = dvec2(x as f64 + 0.15 + 0.7 * u(), z as f64 + 0.15 + 0.7 * u()) * CELL;
                if p.distance(keep) < 1.7 * rr as f64 + 40.0 {
                    continue;
                }
                let px = rr * 0.08;
                let mid = height(p, px);
                // a quick look first: a flat place, not on a slope
                let rim = |k: usize, f: f32| { let a = k as f64 * 0.19635 + f as f64; p + DVec2::from_angle(a) * (rr * f) as f64 };
                let quick: Vec<f32> = (0..8).map(|k| height(rim(k * 4, 1.0), px)).collect();
                let (lo, hi) = quick.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h)));
                if hi - lo > 0.12 * rr + 4.0 || mid > lo + 0.08 * rr + 3.0 {
                    continue;
                }
                let band: Vec<f32> = [0.8, 0.95, 1.1, 1.3].iter().flat_map(|f| (0..32).map(move |k| (k, *f))).map(|(k, f)| height(rim(k, f), px)).collect();
                let (lo, hi) = band.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h)));
                let level = lo - 0.5;
                if sea.is_some_and(|s| level < s + 1.5) {
                    continue;
                }
                // the lower the middle and the flatter the band, the better
                let score = (hi - lo) / rr + (mid - level).max(0.0) / rr;
                if score < 0.2 && best.as_ref().is_none_or(|b| score < b.0) {
                    let deep = lerp(1.5, 0.03 * rr + 2.0, u() as f32);
                    best = Some((score, Lake { centre: p, r: rr, level, deep, seed: (u() * 65536.0) as u32 }));
                }
            }
            best.map(|b| (b.1.centre.distance(centre), b.1))
        }).collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, l) in found {
            // lakes do not touch
            if out.n < MOST && out.list().iter().all(|o| o.centre.distance(l.centre) > 1.8 * (o.r + l.r) as f64) {
                out.all[out.n] = l;
                out.n += 1;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hollow gets a lake; the ground at its band stays over the water, and the middle is under it
    #[test]
    fn water_stays_in_its_hollow() {
        let ground = |p: DVec2, _: f32| (p.length() as f32 * 0.01).powi(2) + 20.0 + 0.5 * (p.x as f32 * 0.05).sin();
        let mut any = 0;
        for land in 0..20 {
            let lakes = Lakes::find(ground, land, DVec2::ZERO, 1.0, None, dvec2(1e6, 0.0));
            any += lakes.n;
            for l in lakes.list() {
                let h = |p: DVec2| lakes.carve(p, ground(p, 1.0));
                assert!(h(l.centre) < l.level - 1.0, "dry lake");
                for k in 0..64 {
                    let p = l.centre + DVec2::from_angle(k as f64 * 0.098) * (DISC * l.r) as f64;
                    assert!(h(p) >= l.level, "water over the edge");
                }
            }
        }
        assert!(any > 0, "no lake in a bowl");
    }
}
