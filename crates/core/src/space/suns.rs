//! The stars in size bands (section 5): the bright ones are rare and come from large cells, so one look at some
//! thousand cells gives the full sky at each scale. `gas` makes the clusters and the gas clouds.

use super::{Spot, LIGHT_YEAR};
use crate::galaxy::{Galaxy, Star};
use crate::seed::*;
use glam::{DVec3, Vec3};
use libm::{exp, pow};
use rayon::prelude::*;
use std::f64::consts::TAU;

pub const SUN_RADIUS: f64 = 6.957e8;

/// Cells of 10^`exponent` metres make the stars of one brightness
#[derive(Debug)]
pub struct Band {
    pub exponent: u32,
    /// Stars in a mean cell of the disc
    mean: f64,
    /// Suns, lightest and heaviest
    mass: (f64, f64),
    /// Chance of a swollen star, and how many times it is larger
    swollen: f64,
    swell: (f64, f64),
}

pub const BANDS: [Band; 4] = [
    // supergiants, blue and red
    Band { exponent: 19, mean: 8.0, mass: (12.0, 45.0), swollen: 0.45, swell: (20.0, 90.0) },
    // red giants, and bright blue stars
    Band { exponent: 18, mean: 4.0, mass: (2.6, 12.0), swollen: 0.6, swell: (6.0, 30.0) },
    // stars like the Sun: `Galaxy::stars`
    Band { exponent: 17, mean: 0.8, mass: (0.8, 8.0), swollen: 0.0, swell: (1.0, 1.0) },
    // red and orange dwarfs
    Band { exponent: 16, mean: 0.013, mass: (0.1, 0.8), swollen: 0.0, swell: (1.0, 1.0) },
];
/// The band that has planets with life
pub const SUNLIKE: usize = 2;
/// Cells of the largest band from the core to the end of the bulge: 25 000 ly. Farther out it has nearly no stars.
const BULGE: i64 = 24;
/// Most stars in one cell: the core is full of stars, and nobody can count them
const MOST: u32 = 24;

#[derive(Clone, Debug)]
pub struct Sun {
    /// Index in `BANDS`
    pub band: usize,
    pub cell: [i64; 3],
    pub n: u64,
    pub seed: u64,
    pub spot: Spot,
    /// In Suns
    pub mass: f64,
    pub bright: f64,
    pub radius: f64,
    /// Kelvin at the surface
    pub heat: f64,
}

impl Sun {
    fn new(band: usize, cell: [i64; 3], n: u64, seed_: u64, mass: f64) -> Self {
        let b = &BANDS[band];
        let lot = |k: &str| u01(seed(&[seed_, text_hash(k)]));
        let half = 10f64.powi(b.exponent as i32);
        let spot = Spot::of_cell(b.exponent, cell).plus((DVec3::new(lot("x"), lot("y"), lot("z")) - 0.5) * half);
        let swell = if lot("swollen") < b.swollen { b.swell.0 * pow(b.swell.1 / b.swell.0, lot("swell")) } else { 1.0 };
        let radius = pow(mass, 0.8) * swell;
        // STAR: a swollen star is brighter, and its skin is cooler
        let heat = 5772.0 * pow(pow(mass, 3.5) / (pow(mass, 0.8) * pow(mass, 0.8)), 0.25) * pow(swell, -0.35);
        Sun { band, cell, n, seed: seed_, spot, mass, bright: radius * radius * pow(heat / 5772.0, 4.0), radius, heat }
    }
    /// The same star for `Place`. Only for the band `SUNLIKE`.
    pub fn star(&self) -> Star {
        Star { cell: self.cell, n: self.n, seed: self.seed, mass: self.mass, bright: pow(self.mass, 3.5) }
    }
    pub fn from_star(s: &Star) -> Self {
        Sun::new(SUNLIKE, s.cell, s.n, s.seed, s.mass)
    }
    pub fn metres(&self) -> f64 {
        self.radius * SUN_RADIUS
    }
    /// "yellow star"
    pub fn kind(&self) -> &'static str {
        match (self.band, self.heat) {
            (0, h) if h < 6500.0 => "red supergiant",
            (0, _) => "blue supergiant",
            (_, h) if self.radius > 5.0 && h < 5600.0 => "red giant",
            (_, h) if h < 3900.0 => "red dwarf",
            (_, h) if h < 5200.0 => "orange star",
            (_, h) if h < 6100.0 => "yellow star",
            (_, h) if h < 8000.0 => "white star",
            _ => "blue star",
        }
    }
    /// "5210.6886.5001#5"; the number of digits tells the band
    pub fn address(&self) -> String {
        let wide = 21 - BANDS[self.band].exponent as usize;
        let [x, y, z] = self.cell;
        format!("{x:0wide$}.{y:0wide$}.{z:0wide$}#{}", self.n)
    }
}

/// The colour of a hot body, linear, the largest part is 1. Clear enough to tell stars apart.
pub fn heat_colour(kelvin: f64) -> Vec3 {
    // the points of the eye: 610, 550, 465 nm
    let light = |nm: f64| 1.0 / (pow(nm / 550.0, 5.0) * (exp(1.4388e7 / (nm * kelvin.max(600.0))) - 1.0));
    let white = |nm: f64| 1.0 / (pow(nm / 550.0, 5.0) * (exp(1.4388e7 / (nm * 6200.0)) - 1.0));
    let c = Vec3::new((light(610.0) / white(610.0)) as f32, (light(550.0) / white(550.0)) as f32, (light(465.0) / white(465.0)) as f32);
    let c = c / c.max_element();
    Vec3::new(c.x.powf(1.7), c.y.powf(1.7), c.z.powf(1.7))
}

/// A small star of a cluster or a cloud: a point, and a ball from very near. It has no address, no name and no planets.
#[derive(Clone, Copy, Debug)]
pub struct Spark {
    pub spot: Spot,
    pub bright: f64,
    pub heat: f64,
}

impl Spark {
    /// Metres. Its light and its heat give its size.
    pub fn metres(&self) -> f64 {
        self.bright.sqrt() * pow(5772.0 / self.heat, 2.0) * SUN_RADIUS
    }
}

pub(crate) fn poisson(mean: f64, u: f64, most: u32) -> u32 {
    let (mut k, mut p) = (0, exp(-mean.min(600.0)));
    let mut c = p;
    while u > c && k < most {
        k += 1;
        p *= mean / k as f64;
        c += p;
    }
    k
}

impl Galaxy {
    /// Stars, as a part of the mean of the disc, at light years from the centre
    pub fn crowd(&self, p: DVec3) -> f64 {
        // the disc ends softly
        let rim = 1.0 - ((p.x.hypot(p.y) - 36_000.0) / 15_000.0).clamp(0.0, 1.0);
        // a map has its own uneven places
        let (q, more) = if self.map.is_some() { (p, 1.0) } else { super::disc::uneven(p) };
// the bright stars of an arm go farther from its middle, and few of them are old enough for the bulge
        let [disc, arm, bulge] = self.parts(q);
        self.norm / 0.8 * (disc * more * (0.35 + 0.5 * self.g["arm_gain"] * arm.sqrt()) + 0.25 * bulge) * rim * rim * (3.0 - 2.0 * rim)
    }

    /// The stars of one cell of a band
    pub fn suns(&self, band: usize, cell: [i64; 3], out: &mut Vec<Sun>) {
        if band == SUNLIKE {
            out.extend(self.stars(cell).map(|s| Sun::from_star(&s)));
            return;
        }
        let b = &BANDS[band];
        let middle = Spot::of_cell(b.exponent, cell).ly();
        // a large cell is not the same everywhere: take the most, then keep each star by its own place (section 5)
        let side = 10f64.powi(b.exponent as i32) / LIGHT_YEAR;
        let n = if b.exponent >= 18 { 3 } else { 1 };
        let most = (0..n * n * n).map(|k| self.crowd(middle + (DVec3::new((k % n) as f64, (k / n % n) as f64, (k / n / n) as f64) + 0.5 - n as f64 / 2.0) * side / n as f64)).fold(0.0, f64::max);
        let count = poisson(b.mean * most, u01(cell_seed(0, b.exponent as u64, cell, "count")), MOST);
        for k in 0..count as u64 {
            let s = seed(&[cell_seed(0, b.exponent as u64, cell, "object"), k]);
            let lot = |t: &str| u01(seed(&[s, text_hash(t)]));
            let (lo, hi) = (pow(b.mass.0, -1.3), pow(b.mass.1, -1.3));
            let sun = Sun::new(band, cell, k, s, pow(lo + lot("mass") * (hi - lo), -1.0 / 1.3));
            if n == 1 || lot("keep") * most < self.crowd(sun.spot.ly()) {
                out.push(sun);
            }
        }
    }

    /// All stars of a band not farther than `reach` metres
    pub fn suns_near(&self, band: usize, spot: &Spot, reach: f64) -> Vec<Sun> {
        let e = BANDS[band].exponent;
        let size = 10f64.powi(e as i32);
        let (c, n) = (spot.cell_of(e), (reach / size).ceil() as i64);
        let last = 10i64.pow(21 - e);
        let w = 2 * n + 1;
        let cells: Vec<[i64; 3]> = (0..w * w * w).map(|k| [c[0] + k % w - n, c[1] + k / w % w - n, c[2] + k / w / w - n])
            .filter(|cell| cell.iter().all(|v| (0..last).contains(v)) && Spot::of_cell(e, *cell).minus(spot).length() < reach + 0.87 * size)
            .collect();
        let mut out = self.suns_of(band, &cells);
        out.retain(|s| s.spot.minus(spot).length() < reach);
        out
    }
    fn suns_of(&self, band: usize, cells: &[[i64; 3]]) -> Vec<Sun> {
        cells.par_iter().with_min_len(32).fold(Vec::new, |mut out, c| { self.suns(band, *c, &mut out); out }).reduce(Vec::new, |mut a, b| { a.extend(b); a })
    }
    /// The brightest band in the whole galaxy
    pub fn supergiants(&self) -> Vec<Sun> {
        // the disc is 8 cells high; the bulge is a ball, and it goes on far over the disc: with no ball it has a flat top
        let near = |c: &[i64; 3]| (46..54).contains(&c[2]) || c.iter().map(|v| (2 * v - 99).pow(2)).sum::<i64>() < (2 * BULGE).pow(2);
        let cells: Vec<[i64; 3]> = (0..1_000_000).map(|k| [k % 100, k / 100 % 100, k / 10_000]).filter(near).collect();
        self.suns_of(0, &cells)
    }
    /// The star of an address, see `Sun::address`
    pub fn sun(&self, address: &str) -> Option<Sun> {
        let (cell, n) = address.split_once('#')?;
        let parts: Vec<&str> = cell.split('.').collect();
        let band = BANDS.iter().position(|b| parts[0].len() == 21 - b.exponent as usize)?;
        let cell: [i64; 3] = parts.iter().map(|p| p.parse::<i64>().ok().filter(|v| *v >= 0)).collect::<Option<Vec<_>>>()?.try_into().ok()?;
        let n: u64 = n.parse().ok()?;
        let mut all = vec![];
        self.suns(band, cell, &mut all);
        all.into_iter().find(|s| s.n == n)
    }

    /// The density of section 5 in its parts: disc, arms (0 between them, about 1 in the middle of one), bulge
    fn parts(&self, p: DVec3) -> [f64; 3] {
        if let Some(parts) = self.drawn(p.x, p.y, p.z) {
            return parts;
        }
        let g = |k: &str| self.g[k];
        let r = p.x.hypot(p.y).max(1.0);
        let h = g("disc_height");
        let flat = 0.5 * (exp(p.z / h) + exp(-p.z / h));
        let disc = exp(-r / g("disc_length")) / (flat * flat);
        let bulge = g("bulge_gain") * pow(1.0 + p.length_squared() / pow(g("bulge_radius"), 2.0), -2.5);
        let arm = (self.density(p.x, p.y, p.z) - bulge) / disc.max(1e-30) - g("between_arms");
        [disc, (arm / g("arm_gain")).clamp(0.0, 1.0), bulge]
    }
    pub fn arms(&self, p: DVec3) -> f64 {
        self.parts(p)[1]
    }

    /// The crowd of stars round the centre of the galaxy. Each step of size has the same number, so it is full at each
    /// distance.
    pub fn core_crowd(&self, n: usize) -> Vec<Spark> {
        (0..n as u64).map(|k| {
            let mut r = Rng::new(seed(&[GALAXY, text_hash("core crowd")]), k);
            let mut u = || u01(r.next());
            let far = 0.004 * pow(260.0 / 0.004, pow(u(), 0.62)) * LIGHT_YEAR;
            let mut d = ball(u(), u());
            d.z *= 0.7;
            // old red giants, and some hot blue stars near the hole
            let young = u() < 0.10;
            let (bright, heat) = if young { (pow(10.0, 2.5 + 2.0 * u()), 11_000.0 + 14_000.0 * u()) } else { (pow(10.0, 0.2 + 2.6 * u() * u()), 3300.0 + 2400.0 * u()) };
            Spark { spot: Spot::CORE.plus(d * far), bright, heat }
        }).collect()
    }
    /// The radius of the black hole in the centre, metres
    pub fn hole(&self) -> f64 {
        2953.0 * self.g["core_mass"]
    }
}

pub(crate) fn ball(u: f64, v: f64) -> DVec3 {
    let z = 2.0 * u - 1.0;
    let ((s, c), r) = ((TAU * v).sin_cos(), (1.0 - z * z).sqrt());
    DVec3::new(r * c, r * s, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::dvec3;

    #[test]
    fn bands_are_full_and_an_address_finds_its_star() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let here = Spot::of_cell(17, [5210, 6886, 5001]);
        for (band, b) in BANDS.iter().enumerate() {
            let t = std::time::Instant::now();
            let all = g.suns_near(band, &here, 10.0 * 10f64.powi(b.exponent as i32));
            println!("{:?}: {} stars, {:.1} ms", b.exponent, all.len(), t.elapsed().as_secs_f64() * 1e3);
            assert!(all.len() > 5 && all.len() < 60_000, "{band}: {}", all.len());
            for s in all.iter().step_by(all.len() / 5 + 1) {
                let again = g.sun(&s.address()).expect("the star of an address");
                assert_eq!((again.seed, again.spot), (s.seed, s.spot));
                assert!((900.0..60_000.0).contains(&s.heat) && s.metres() > 1e7, "{s:?}");
            }
        }
        assert!(g.arms(dvec3(20_000.0, 0.0, 0.0)) <= 1.0);
        for bad in ["", "1.2.3", "1.2.3#x", "5210.6886#1", "99999.1.1#1", "521x.6886.5001#1"] {
            assert!(g.sun(bad).is_none(), "{bad}");
        }
    }

    /// Over the core there are fewer and fewer stars, and no height where they all stop
    #[test]
    fn the_bulge_has_no_flat_top() {
        let g = Galaxy::load(&crate::catalogue::formulas()).without_map();
        let t = std::time::Instant::now();
        let all = g.supergiants();
        let mut high = [0; 13];
        for p in all.iter().map(|s| s.spot.ly()).filter(|p| p.x.hypot(p.y) < 6000.0) {
            high[((p.z.abs() / 2000.0) as usize).min(12)] += 1;
        }
        println!("{} stars, {:.0} ms; for each 2000 ly over the core: {high:?}", all.len(), t.elapsed().as_secs_f64() * 1e3);
        for k in 1..5 {
            assert!(high[k] < high[k - 1] && high[k] * 6 > high[k - 1], "{high:?}");
        }
        assert!(high[11] + high[12] < 10, "{high:?}");
    }

    #[test]
    fn heat_gives_the_right_hue() {
        let [red, sun, blue] = [3200.0, 6200.0, 20_000.0].map(heat_colour);
        assert!(red.x > 1.5 * red.z && blue.z > 1.3 * blue.x && (sun - Vec3::ONE).length() < 0.05, "{red} {sun} {blue}");
    }
}
