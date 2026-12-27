//! TERRAIN: the height of the ground. All other land formulas add to it.
//!
//! `height` is the formula; `build` only samples it. An engine can call `height` for its own grid, for contact
//! with feet, and to place trees.

use super::super::inputs::*;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Who, World};
use crate::inputs;
use glam::*;
use rayon::prelude::*;

inputs! {
    Terrain {
        /// Height, for a level size of 1
        relief: 0.01, 0.35;
        size: 0.2, 2.0;
        /// 0 soft hills, 1 sharp mountains
        ridge: 0.0, 1.0;
        warp: 0.0, 0.8;
        erosion: 0.0, 8.0;
        power: 0.6, 2.5;
        lift: -0.2, 0.5;
        octaves: 4.0, 12.0, Count;
        terraces: 2.0, 20.0, Count;
        terrace_mix: 0.0, 1.0;
        stretch: 1.0, 4.0;
        direction: 0.0, 180.0;
        rock_slope: 25.0, 60.0;
        scree: 0.0, 1.0;
        gullies: 0.0, 1.0;
        gully_size: 0.01, 0.2;
        layers: 0.0, 40.0, Count;
        layer_tilt: 0.0, 40.0;
        layer_contrast: 0.0, 1.0;
        boulders: 0.0, 1.0;
        soil: 0.0, 1.0;
        polish: 0.0, 1.0;
    }
}

pub struct Parts {
    /// More weight on the steps, for canyons and table mountains
    pub steps: f32,
    pub grass: bool,
}

impl Parts {
    pub const ANY: Parts = Parts { steps: 0.0, grass: true };
}

/// Steps in the size of details after the last octave of the formula: small stones, so the ground is never smooth
const FINE: f32 = 0.42;

/// One land, ready for questions about its height
#[derive(Clone, Copy)]
pub struct Ground {
    pub inputs: Terrain,
    /// Metres from side to side
    pub level: f64,
    steps: f32,
    seed: u32,
    /// The large form from the planet (sea, coast, dunes). None: only the hills of the land.
    pub lay: Option<crate::biome::Lay>,
    /// Lakes in the hollows (lakes.rs); none at first
    pub lakes: crate::lakes::Lakes,
}

impl Ground {
    pub fn new(parts: &Parts, v: &Values, level: f32, me: u64) -> Self {
        Ground { inputs: Terrain::read(v), level: level as f64, steps: parts.steps, seed: me as u32, lay: None, lakes: Default::default() }
    }

    /// The height in metres at a place in metres from the corner of the land. `px` is the smallest detail that
    /// shows, in metres. An engine calls this for its own grid, for contact with feet, and to place trees.
    pub fn height(&self, p: DVec2, px: f32) -> f32 {
        let f = &self.inputs;
        let (s, c) = (f.direction as f64).to_radians().sin_cos();
        let (at, p) = (p, p / self.level);
        let q = dvec3((p.x * c + p.y * s) / f.stretch as f64, 0.0, p.y * c - p.x * s) / f.size as f64 * 1.4;
        let q = q + (bend(q.as_vec3(), f.warp, self.seed) - q.as_vec3()).as_dvec3();
        // Details below one pixel are not computed. The last octave fades in.
        let most = (f.size * self.level as f32 / px.max(1e-6)).log2().clamp(1.0, 24.0);
        let (mut sum, mut g, mut wave, mut slope) = (0.0, 0.5, 1.0f64, Vec2::ZERO);
        // the slope of the large forms only: a gully must not open and close at each stone
        let mut broad = Vec2::ZERO;
        let mut left = most;
        let mut i = 0;
        while left > 0.0 {
            let at = |d: DVec3| {
                let n = noise_far(q * wave + d + 7.3 * i as f64, self.seed.wrapping_add(i));
                lerp(0.5 + 1.1 * n, (1.0 - n.abs() * 1.4).max(0.0).powi(2), f.ridge)
            };
            let h = at(DVec3::ZERO);
            // steep places keep less small detail: rain takes it
            let e = 0.02;
            let part = g * left.min(1.0);
            slope += g * wave as f32 * vec2(at(DVec3::X * e) - h, at(DVec3::Z * e) - h) / e as f32 * 0.5;
            if i == 2 {
                broad = slope;
            }
            sum += part * h / (1.0 + 0.3 * f.erosion * slope.length_squared());
            wave *= 2.03;
            g *= if (i as f32) < f.octaves { 0.48 } else { FINE };
            left -= 1.0;
            i += 1;
        }
        if f.gullies > 0.0 {
            let n = noise_far(q * (0.35 * f.size / f.gully_size) as f64, self.seed ^ 77).abs();
            // a narrow one is not deep
            sum -= 0.06 * f.gullies * (f.gully_size * 8.0).min(1.0) * ss(0.25, 0.0, n) * ss(0.1, 0.8, broad.length());
        }
        let mix = f.terrace_mix.max(self.steps);
        if mix > 0.0 {
            let x = sum * f.terraces;
            let step = (x.floor() + ss(0.55, 1.0, x - x.floor())) / f.terraces;
            sum = lerp(sum, step, mix);
        }
        let local = self.level as f32 * f.relief * (f.lift + sum.max(0.0).powf(f.power));
        let h = self.lay.map_or(local, |l| l.height(at, local));
        if self.lakes.n > 0 { self.lakes.carve(at, h) } else { h }
    }
    /// The height of the sea, if the land has one
    pub fn sea(&self) -> Option<f32> {
        self.lay.map(|_| 0.0)
    }
    /// The height of the water at a place: of the sea, or of a lake there
    pub fn water(&self, p: DVec2) -> Option<f32> {
        match (self.sea(), self.lakes.water(p)) { (Some(s), Some(l)) => Some(s.max(l)), (s, l) => s.or(l) }
    }
}

/// The surface of a land: grass or soil on flat places, rock on steep ones
pub fn cover(parts: &Parts, v: &Values, level: f32, world: &World, who: Who) -> Skin {
    let f = Terrain::read(v);
    let mut dice = Dice(who.kind);
    let green = 0.33 + world.palette.plant_shift * 0.6;
    let rock = oklch(dice.between(0.38, 0.62), 0.06 * (1.0 - world.palette.rock_grey), world.palette.base);
    let mut s = Skin::new(Stuff::Ground, if parts.grass && f.soil > 0.2 { oklch(0.50, 0.08, green) } else { rock * 1.35 });
    s.mark = rock;
    s.count = Vec2::splat(9.0 / level);
    s.size = level;
    s
}

pub fn build(parts: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let ground = Ground::new(parts, v, level, who.me);
    let n = ((level / pen.px / 2.0) as usize).clamp(16, 360);
    pen.skin(cover(parts, v, level, world, who));
    let px = pen.px;
    // the heights first, on all cores
    let w = n + 1;
    let high: Vec<f32> = (0..w * w).into_par_iter().with_min_len(512)
        .map(|i| ground.height(dvec2((i / w) as f64, (i % w) as f64) * (level as f64 / n as f64), px)).collect();
    let at = |x: f32| (x * n as f32).round() as usize;
    pen.sheet(n, n, false, |u, v| vec3((u - 0.5) * level, high[at(u) * w + at(v)], (v - 0.5) * level));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gullies are valleys, not walls
    #[test]
    fn gullies_have_slopes_that_the_eye_believes() {
        let mut v = [0.0; MOST];
        Terrain::SPECS.iter().zip(&mut v).for_each(|(s, v)| *v = 0.5 * (s.lo + s.hi));
        (v[Terrain::gullies.0 as usize], v[Terrain::octaves.0 as usize], v[Terrain::terrace_mix.0 as usize]) = (1.0, 10.0, 0.0);
        for size in [0.02, 0.1, 0.2] {
            v[Terrain::gully_size.0 as usize] = size;
            let g = Ground::new(&Parts::ANY, &v, 1e5, 5);
            let mut steep: Vec<f32> = (0..4000).map(|i| { let p = dvec2(13.0 * i as f64, 40000.0 + 7.0 * i as f64); (g.height(p, 0.6) - g.height(p + DVec2::X, 0.6)).abs() }).collect();
            steep.sort_by(f32::total_cmp);
            assert!(steep[3900] < 4.0 && steep[3999] < 15.0, "gullies of {size}: slope {} at 97 %, {} at most", steep[3900], steep[3999]);
        }
    }

    /// Two points 1 cm apart on a land of 100 km: different, and near each other
    #[test]
    fn the_ground_has_detail_at_the_feet() {
        let mut v = [0.0; MOST];
        Terrain::SPECS.iter().zip(&mut v).for_each(|(s, v)| *v = 0.5 * (s.lo + s.hi));
        let g = Ground::new(&Parts::ANY, &v, 1e5, 5);
        let row: Vec<f32> = (0..400).map(|i| g.height(dvec2(54321.0 + 0.25 * i as f64, 45678.0), 0.05)).collect();
        assert!(row.windows(2).all(|w| (w[0] - w[1]).abs() < 1.5), "no jumps");
        assert!(row.windows(2).filter(|w| w[0] != w[1]).count() > 300, "no flat steps from lost digits");
    }
}
