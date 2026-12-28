//! How much of each cloud an eye sees, and which clouds the graphics card draws. All of it changes slowly: a cloud never
//! appears or goes in a few frames. No Godot here, so a test can fly past clouds with no window.

use super::gas::{Form, Gas};
use super::{Spot, LIGHT_YEAR};
use glam::DVec3;
use libm::{exp, log10, pow};
use std::collections::HashMap;

/// Clouds that one picture can have, and those that it tries to have
pub const MOST: usize = 48;
const BEST: usize = 28;
/// Seconds from nothing to all, at the fastest
const RISE: f64 = 2.0;

/// Where an eye is, and what it looks at
#[derive(Clone, Copy)]
pub struct Look {
    pub eye: Spot,
    pub target: Spot,
    /// Metres from the eye to the target
    pub far: f64,
    pub ahead: DVec3,
    /// From the middle of the window to its corner, in radians
    pub corner: f64,
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 0 to 1: how much of a cloud shows. The place in the window does not matter, only distances.
pub fn seen(c: &Gas, l: &Look) -> f64 {
    let away = c.spot.minus(&l.eye).length();
    // to its side, not to its middle: in a cloud nothing is lost
    let d = (away - c.radius * c.long.0.clamp(1.0, 3.0) as f64).max(0.0);
    // half at 7 radii, a tenth at 30: a long, even way
    let clear = 1.0 / (1.0 + pow(d / (6.0 * c.radius), 1.4));
    // and what is many views away is dim, also when it is large
    let veil = exp(-d / (12.0 * l.far.max(4.0 * LIGHT_YEAR)));
    // clouds are made only so far from the target: they must be gone there
    let edge = 1.0 - smooth(0.3, 0.92, c.spot.minus(&l.target).length() / c.made);
    // at a star or a planet the eye has not the time of a photograph
    // (but the jet of the black hole is as bright from near as from far)
    let home = if c.shines { 1.0 } else { 0.05 + 0.95 * smooth(-3.0, -0.5, log10(l.far / LIGHT_YEAR)) };
    let own = if let Form::Core = c.form { 0.12 + 0.88 * smooth(0.05, 0.9, away / c.radius) } else { 1.0 };
    clear * veil * edge * home * own
}

/// The clouds in the picture now, and how much of each is there
#[derive(Default)]
pub struct Sight {
    there: HashMap<u64, (f64, Gas)>,
}

impl Sight {
    /// How much of each cloud must show: `seen`, and less for those that have nearly no room among the best
    pub fn want<'a>(clouds: impl Iterator<Item = &'a Gas>, l: &Look) -> Vec<(f64, &'a Gas)> {
        let mut all: Vec<(f64, f64, &Gas)> = clouds.filter_map(|c| {
            let d = c.spot.minus(&l.eye);
            let wide = c.radius / d.length().max(0.3 * c.radius);
            let part = seen(c, l) * smooth(0.012, 0.06, wide);
            // in the window, or so near to it that it can be there soon
            let off = (d.dot(l.ahead) / d.length().max(1.0)).clamp(-1.0, 1.0).acos();
            let ahead = 1.0 - smooth(0.15, 0.45, off - l.corner - 2.0 * wide.min(1.0).asin());
            (part * ahead > 0.004).then(|| (wide * part * ahead * (0.3 + c.power as f64), part, c))
        }).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        #[cfg(test)]
        COUNT.fetch_max(all.len(), std::sync::atomic::Ordering::Relaxed);
        // the last one that has room is weak already, so a change of places does not show
        let cut = all.get(BEST).map_or(0.0, |x| x.0);
        all.truncate(BEST);
        all.into_iter().map(|(score, part, c)| (if cut > 0.0 { part * smooth(1.0, 5.0, score / cut) } else { part }, c)).collect()
    }

    /// One frame later
    pub fn update<'a>(&mut self, clouds: impl Iterator<Item = &'a Gas>, l: &Look, dt: f64) {
        let want = Self::want(clouds, l);
        for (_, c) in &want {
            if self.there.len() < MOST {
                self.there.entry(c.seed).or_insert_with(|| (0.0, (*c).clone()));
            }
        }
        let most = dt / RISE;
        self.there.retain(|k, v| {
            let to = want.iter().find(|w| w.1.seed == *k).map_or(0.0, |w| w.0);
            v.0 += (to - v.0).clamp(-most, most);
            to > 0.0 || v.0 > 0.0
        });
    }
    /// The farthest first
    pub fn all(&self, eye: &Spot) -> Vec<(f64, &Gas)> {
        let mut out: Vec<(f64, f64, &Gas)> = self.there.values().map(|(t, c)| (c.spot.minus(eye).length(), *t, c)).collect();
        // the jet of the core and its ring have the same middle: their order must not change either
        out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.seed.cmp(&b.2.seed)));
        out.into_iter().map(|x| (x.1, x.2)).collect()
    }
}

#[cfg(test)]
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
mod tests {
    use super::super::gas::{LEVELS, MADE};
    use super::*;
    use crate::galaxy::Galaxy;

    /// The user saw clouds come in one or two seconds, or in one frame. This flies past them as key 4 does: 50 ly from the
    /// target, 40 ly a second.
    #[test]
    fn clouds_come_slowly() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let (dt, far) = (1.0 / 30.0, 50.0 * LIGHT_YEAR);
        let (mut rises, mut late, mut frames, mut most) = (vec![], 0, 0, 0.0f64);
        for (way, from) in [(DVec3::X, [5210, 6886, 5001]), (DVec3::Z, [5210, 6886, 4980]), (DVec3::Y, [6900, 4100, 4999])] {
            let start = Spot::of_cell(17, from);
            let mut sight = Sight::default();
            let mut layers: Vec<(Spot, Vec<Gas>)> = (0..3).map(|_| (Spot::CORE, vec![])).collect();
            let mut story: HashMap<u64, (Option<f64>, Option<f64>, f64)> = HashMap::new();
            for f in 0..450 {
                let t = f as f64 * dt;
                let target = start.plus(way * 40.0 * LIGHT_YEAR * t);
                for (level, l) in layers.iter_mut().enumerate() {
                    let unit = 10f64.powi(LEVELS[level].0 as i32);
                    if l.1.is_empty() && f == 0 || target.minus(&l.0).length() > 2.0 * unit {
                        *l = (target, g.gas_near(level, &target, MADE * unit).0);
                    }
                }
                let look = Look { eye: target.plus(way * -far), target, far, ahead: way, corner: 0.7 };
                let clouds = || layers.iter().flat_map(|l| &l.1);
                let old: HashMap<u64, f64> = sight.there.iter().map(|(k, v)| (*k, v.0)).collect();
                let want = Sight::want(clouds(), &look);
                sight.update(clouds(), &look, dt);
                for (k, v) in &sight.there {
                    most = most.max((v.0 - old.get(k).copied().unwrap_or(0.0)).abs());
                    // how far the picture is behind what it must show, after the start
                    if t > 3.0 {
                        frames += 1;
                        late += (want.iter().find(|w| w.1.seed == *k).map_or(0.0, |w| w.0) - v.0 > 0.05) as i32;
                    }
                    let s = story.entry(*k).or_insert((None, None, 0.0));
                    if t > 3.0 && s.0.is_none() && s.2 < 0.05 && v.0 >= 0.05 { s.0 = Some(t) }
                    if s.0.is_some() && s.1.is_none() && v.0 >= 0.5 { s.1 = Some(t) }
                    s.2 = v.0;
                }
            }
            rises.extend(story.values().filter_map(|s| Some(s.1? - s.0?)));
        }
        rises.sort_by(f64::total_cmp);
        println!("at most {} clouds want a place", COUNT.load(std::sync::atomic::Ordering::Relaxed));
        println!("{} clouds went from 5 % to 50 %: the fastest {:.1} s, half {:.1} s; largest step in a frame {:.3}; late in {:.1} % of cases", rises.len(), rises.first().unwrap_or(&0.0), rises.get(rises.len() / 2).unwrap_or(&0.0), most, 100.0 * late as f64 / frames as f64);
        assert!(rises.len() > 4 && rises[rises.len() / 20] > 1.5, "clouds come in {:.1} s", rises[rises.len() / 20]);
        assert!(most <= dt / RISE + 1e-9, "a jump of {most}");
        assert!((late as f64) < 0.04 * frames as f64, "clouds come too late: {late} of {frames}");
    }

    /// The user: the jets of the black hole went out when they came near, and their ends stayed bright
    #[test]
    fn the_core_jet_stays_bright() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let all = g.core_clouds();
        let jet = all.iter().find(|c| matches!(c.form, Form::Jet(_))).expect("a jet");
        for far in [300.0, 50.0, 1.0, 0.01, 38.0 * g.hole() / LIGHT_YEAR] {
            let l = Look { eye: Spot::CORE.plus(DVec3::X * far * LIGHT_YEAR), target: Spot::CORE, far: far * LIGHT_YEAR, ahead: -DVec3::X, corner: 0.7 };
            assert!(seen(jet, &l) > 0.9, "{far} ly: {}", seen(jet, &l));
        }
    }
}
