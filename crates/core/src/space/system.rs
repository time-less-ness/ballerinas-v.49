//! The bodies round a star (formulas SYSTEM, PLANET, GASGIANT). Exact at any time.

use super::suns::{Sun, SUNLIKE, SUN_RADIUS};
use super::AU;
use crate::form::tools::{lerp, oklch};
use crate::form::World;
use crate::galaxy::{Galaxy, Living};
use crate::seed::*;
use crate::time::Time;
use glam::{DQuat, DVec3, Vec3};
use libm::pow;
use std::f64::consts::{PI, TAU};

const EARTH: f64 = 6.371e6;
const JUPITER: f64 = 6.99e7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Living,
    /// Rock with no air: craters
    Rock,
    Desert,
    Ice,
    /// So hot that the rock melts
    Lava,
    /// Under thick clouds
    Veiled,
    Giant,
}

impl Sort {
    pub fn label(self) -> &'static str {
        match self {
            Sort::Living => "living planet",
            Sort::Rock => "bare rock",
            Sort::Desert => "desert",
            Sort::Ice => "ice world",
            Sort::Lava => "lava world",
            Sort::Veiled => "world under clouds",
            Sort::Giant => "gas giant",
        }
    }
}

/// What the shader of a planet reads. Colours are linear.
#[derive(Clone, Debug)]
pub struct Face {
    /// low, middle and high ground; for a giant its three bands
    pub colours: [Vec3; 3],
    pub sea: Vec3,
    /// Part of the surface under water
    pub cover: f32,
    pub ice: f32,
    pub cloud: f32,
    pub craters: f32,
    pub air: Vec3,
    /// 0: none, 1: as on the Earth
    pub thick: f32,
    pub glow: f32,
    pub bands: f32,
    pub wild: f32,
    pub seed: u32,
}

#[derive(Clone, Debug)]
pub struct Orbit {
    /// Metres
    pub size: f64,
    pub round: f64,
    /// Seconds
    pub period: f64,
    phase: f64,
    /// From the plane of the orbit to the galaxy
    pub turn: DQuat,
}

impl Orbit {
    pub fn at(&self, t: Time) -> DVec3 {
        let m = (t.turn(self.period) + self.phase).fract() * TAU;
        let mut e = m;
        for _ in 0..5 {
            e -= (e - self.round * e.sin() - m) / (1.0 - self.round * e.cos());
        }
        self.point(e)
    }
    /// A point of the line; `e` goes from 0 to a full turn
    pub fn point(&self, e: f64) -> DVec3 {
        let (s, c) = e.sin_cos();
        self.turn * DVec3::new(self.size * (c - self.round), self.size * (1.0 - self.round * self.round).sqrt() * s, 0.0)
    }
}

#[derive(Clone, Debug)]
pub struct Body {
    /// Number of the planet from its star, from 0
    pub index: usize,
    pub moon: Option<usize>,
    pub seed: u64,
    pub sort: Sort,
    pub orbit: Orbit,
    /// Metres
    pub radius: f64,
    /// Kelvin
    pub heat: f64,
    /// Seconds for one turn, and the axis
    pub day: f64,
    pub axis: DVec3,
    /// In radii of the body: inner and outer edge
    pub ring: Option<(f32, f32)>,
    pub face: Face,
    pub living: Option<Living>,
    /// The body that it goes round, as an index in `System::bodies`
    pub parent: Option<usize>,
}

impl Body {
    /// "b5" or "b5.1"
    pub fn path(&self) -> String {
        self.moon.map_or_else(|| format!("b{}", self.index + 1), |m| format!("b{}.{}", self.index + 1, m + 1))
    }
    /// From space to the frame of its ground at a time (`turned` of space_body.gdshader): the rows
    pub fn frame(&self, t: Time) -> [DVec3; 3] {
        let x = self.axis.any_orthonormal_vector();
        let y = self.axis.cross(x);
        let (s, c) = (t.turn(self.day) * TAU).sin_cos();
        [x * c + y * s, y * c - x * s, self.axis]
    }
    /// A direction in space, in the frame of the ground
    pub fn on_ground(&self, t: Time, d: DVec3) -> Vec3 {
        let f = self.frame(t);
        DVec3::new(f[0].dot(d), f[1].dot(d), f[2].dot(d)).normalize().as_vec3()
    }
}

#[derive(Clone, Debug)]
pub struct System {
    pub sun: Sun,
    /// Planets, each with its moons after it
    pub bodies: Vec<Body>,
}

impl System {
    /// Metres from the star
    pub fn at(&self, body: usize, t: Time) -> DVec3 {
        let b = &self.bodies[body];
        b.parent.map_or(DVec3::ZERO, |p| self.at(p, t)) + b.orbit.at(t)
    }
    /// The farthest planet, metres
    pub fn wide(&self) -> f64 {
        self.bodies.iter().filter(|b| b.moon.is_none()).map(|b| b.orbit.size * (1.0 + b.orbit.round)).fold(8.0 * self.sun.metres(), f64::max)
    }
    pub fn planets(&self) -> usize {
        self.bodies.iter().filter(|b| b.moon.is_none()).count()
    }
    /// What comes after the kind of a star: ", 1 planet", ", 7 planets", or nothing
    pub fn planets_text(&self) -> String {
        match self.planets() {
            0 => String::new(),
            1 => ", 1 planet".into(),
            n => format!(", {n} planets"),
        }
    }
    /// Which planet this is, from the inside: 1 is the first. Its address can have a larger number, if a star took some.
    pub fn rank(&self, b: &Body) -> usize {
        self.bodies.iter().filter(|o| o.moon.is_none() && o.index <= b.index).count()
    }
    pub fn living(&self) -> Option<usize> {
        self.bodies.iter().position(|b| b.living.is_some())
    }
}

/// How many planets a star has. (Suns, up to; the chance that it has some; the most of them.) Small stars nearly all have
/// some. The strong light of a heavy star blows the disc away before planets can grow, so there they are rare finds.
const PLANETS: [(f64, f64, usize); 5] = [(0.8, 0.95, 8), (1.5, 0.90, 12), (3.0, 0.70, 8), (12.0, 0.20, 4), (f64::INFINITY, 0.05, 3)];
/// No planet is farther out, AU
const FARTHEST: f64 = 2000.0;

fn planet_count(star: u64, mass: f64) -> usize {
    let lot = |k: &str| u01(seed(&[star, text_hash(k)]));
    let (_, chance, most) = PLANETS.into_iter().find(|p| mass < p.0).unwrap_or(PLANETS[4]);
    if lot("has planets") < chance { 1 + (lot("planets") * most as f64) as usize } else { 0 }
}

impl Galaxy {
    pub fn system(&self, sun: &Sun) -> System {
        let s = sun.seed;
        let v = |k: &str| self.system.get(k).value(s);
        let life = (sun.band == SUNLIKE && sun.mass < 1.3).then(|| self.living(&sun.star())).flatten();
        // the plane of the planets; the disc of the galaxy is near enough to it for a good view
        let lot = |k: &str| u01(seed(&[s, text_hash(k)]));
        let plane = DQuat::from_rotation_z(TAU * lot("plane")) * DQuat::from_rotation_x((25.0 * lot("lean")).to_radians());
        let (first, ratio, jitter) = (v("first"), v("ratio"), v("jitter"));
        let frost = 2.7 * sun.bright.sqrt();
        // the places are for so many planets; `planet_count` tells how many of them there are, from the inside
        let bodies_ = v("bodies").round_ties_even();
        let count = planet_count(s, sun.mass);
        let mut made = 0;
        // A bright star clears more room before planets form, or all of them would be lava. Its light when it was young counts:
        // a star that swells later does burn its planets. Stars that can have life are not so bright (`Galaxy::living`).
        let clear = (pow(sun.mass, 3.5) / 3.0).sqrt().min(FARTHEST / (first * pow(ratio, bodies_))).max(1.0);
        let mut bodies: Vec<Body> = vec![];
        for i in 0..64 {
            // a planet with life is always there, with all planets inside of it
            if made >= count && life.as_ref().is_none_or(|l| i > l.index) {
                break;
            }
            // the same place as in `Galaxy::living`
            let own = |k: &str| u01(seed(&[s, i as u64, text_hash(k)]));
            let a = clear * first * pow(ratio, i as f64 + jitter * (own("jitter") - 0.5));
            if a * AU < 3.5 * sun.metres() {
                continue;                               // the star took it
            }
            if a > FARTHEST {
                break;
            }
            // a supergiant boils away half of the rocks that are near: with few planets, most would be lava
            if sun.mass >= 12.0 && 278.0 * pow(sun.bright, 0.25) / a.sqrt() > 1200.0 && own("boils") < 0.5 {
                continue;
            }
            made += 1;
            let me = Galaxy::planet_seed(s, i);
            let r = |k: &str| u01(seed(&[me, text_hash(k)]));
            let living = life.clone().filter(|l| l.index == i);
            let sun_heat = 278.0 * pow(sun.bright, 0.25) / a.sqrt();
            let giant = living.is_none() && r("giant") < if a > frost { 0.35 + 0.6 * v("giants") } else { 0.07 };
            let inputs = living.as_ref().map_or(me, |l| l.inputs);
            let radius = if giant { JUPITER * self.giant.get("radius").value(me) } else { EARTH * self.planet.get("radius").value(inputs).max(0.12) };
            let sort = match &living {
                Some(_) => Sort::Living,
                _ if giant => Sort::Giant,
                _ if sun_heat > 1200.0 => Sort::Lava,
                _ if radius < 0.45 * EARTH && sun_heat > 170.0 || sun_heat > 900.0 => Sort::Rock,
                _ if sun_heat < 170.0 => Sort::Ice,
                _ if r("veil") < 0.3 => Sort::Veiled,
                _ => Sort::Desert,
            };
            let heat = living.as_ref().map_or(sun_heat * 0.93, |l| l.heat);
            let orbit = Orbit {
                size: a * AU,
                round: (0.1 * r("round") * r("round") + 0.3 * (r("odd") > 0.93) as u8 as f64 * r("round")).min(0.4),
                period: TAU * (pow(a * AU, 3.0) / (1.327e20 * sun.mass)).sqrt(),
                phase: r("phase"),
                turn: plane * DQuat::from_rotation_z(TAU * r("node")) * DQuat::from_rotation_x((v("tilt") * 0.6 * r("tilt")).to_radians()),
            };
            let ring = (r("ring") < if giant { 0.45 } else { 0.03 }).then(|| { let a = 1.25 + 0.35 * r("inner"); (a as f32, (a + 0.35 + 0.75 * r("outer")) as f32) });
            let parent = bodies.len();
            let plane = orbit.turn * DQuat::from_rotation_z(TAU * r("season")) * DQuat::from_rotation_x((28.0 * r("axis") + 60.0 * (r("fallen") > 0.92) as u8 as f64).to_radians());
            let day = if giant { 3600.0 * (8.0 + 12.0 * r("day")) } else { 3600.0 * 10.0 * pow(12.0, r("day")) };
            bodies.push(Body { index: i, moon: None, seed: me, sort, orbit, radius, heat, day, axis: plane * DVec3::Z, ring, face: self.face(sort, me, inputs), living, parent: None });
            // moons: inside the reach of the planet, and outside of its ring
            let mass = pow(radius / EARTH, if giant { 2.4 } else { 3.2 }) * 5.97e24;
            let hill = a * AU * pow(mass / (3.0 * 1.989e30 * sun.mass), 1.0 / 3.0);
            let count = if giant { 2 + (4.99 * r("moons")) as usize } else { (2.4 * r("moons") * r("moons")) as usize };
            for m in 0..count {
                let me = seed(&[me, text_hash("moon"), m as u64]);
                let r = |k: &str| u01(seed(&[me, text_hash(k)]));
                let far = radius * if giant { 3.6 * pow(1.65, m as f64 + 0.5 * r("gap")) } else { 14.0 * pow(1.9, m as f64) * (1.0 + 1.6 * r("gap")) };
                if far > 0.4 * hill {
                    break;
                }
                let sort = if sun_heat < 170.0 && r("ice") < 0.7 { Sort::Ice } else if r("lava") > 0.94 { Sort::Lava } else { Sort::Rock };
                let orbit = Orbit { size: far, round: 0.03 * r("round"), period: TAU * (far * far * far / (6.674e-11 * mass)).sqrt(), phase: r("phase"), turn: plane * DQuat::from_rotation_z(TAU * r("node")) * DQuat::from_rotation_x((6.0 * r("tilt")).to_radians()) };
                let size = (radius * if giant { 0.012 + 0.045 * r("size") } else { 0.10 + 0.2 * r("size") }).max(2e5);
                bodies.push(Body { index: i, moon: Some(m), seed: me, sort, radius: size, heat: sun_heat, day: orbit.period, axis: orbit.turn * DVec3::Z, orbit, ring: None, face: self.face(sort, me, me), living: None, parent: Some(parent) });
            }
        }
        System { sun: sun.clone(), bodies }
    }

    /// Colours and weather. A living planet has the colours of its lands (`form::World`).
    fn face(&self, sort: Sort, me: u64, inputs: u64) -> Face {
        let p = &World::new(me).palette;
        let r = |k: &str| u01(seed(&[me, text_hash(k)])) as f32;
        let input = |k: &str| self.planet.get(k).value(inputs) as f32;
        let grey = 0.06 * (1.0 - p.rock_grey);
        // most worlds are brown, grey or red; the hue of the palette moves them
        let rock = |l: f32, more: f32| oklch(l, grey + more, lerp(0.14, p.base, 0.25 * p.dust_tint));
        let mut f = Face {
            colours: [rock(0.36, 0.0), rock(0.52, 0.01), rock(0.72, 0.0)],
            sea: Vec3::ZERO, cover: 0.0, ice: 0.0, cloud: 0.0, craters: 0.0,
            air: Vec3::ZERO, thick: 0.0, glow: 0.0, bands: 0.0, wild: 0.0, seed: me as u32,
        };
        match sort {
            Sort::Living => {
                let green = 0.33 + p.plant_shift * 0.6;                 // as terrain.rs
                f.colours = [oklch(0.46, 0.085, green), oklch(0.60, 0.075, lerp(green, 0.2, 0.6)), rock(0.62, 0.02)];
                f.sea = oklch(0.30, 0.085, lerp(0.70, 0.52, r("sea")));
                f.cover = input("liquid_cover").clamp(0.2, 0.93);
                f.ice = 0.15 + 0.5 * input("ice_caps");
                f.cloud = 0.42 + 0.25 * r("cloud");
                f.air = oklch(0.70, 0.12, lerp(0.70, p.base, ((p.slope - 2.0).abs() * 0.5 - 0.3).clamp(0.0, 0.7)));
                f.thick = 1.0;
            }
            Sort::Rock => (f.craters, f.colours) = (0.6 + 0.4 * r("craters"), [rock(0.34, -0.02), rock(0.46, -0.02), rock(0.60, -0.02)]),
            Sort::Desert => {
                let hue = lerp(0.06, 0.22, r("sand"));
                f.colours = [oklch(0.42, 0.07, hue), oklch(0.60, 0.09, hue + 0.02), oklch(0.78, 0.06, hue + 0.05)];
                (f.craters, f.ice, f.cloud, f.air, f.thick) = (0.35, 0.12 * r("caps"), 0.12, oklch(0.74, 0.07, hue), 0.5);
            }
            Sort::Ice => {
                let hue = lerp(0.52, 0.70, r("ice hue"));
                f.colours = [oklch(0.55, 0.06, hue), oklch(0.80, 0.035, hue), oklch(0.94, 0.012, hue)];
                (f.craters, f.ice, f.wild) = (0.25, 0.2, 0.8);          // wild: long cracks
            }
            Sort::Lava => (f.glow, f.colours) = (1.0, [oklch(0.14, 0.02, 0.05), oklch(0.24, 0.02, 0.05), oklch(0.36, 0.02, 0.08)]),
            Sort::Veiled => {
                let hue = lerp(0.12, 0.28, r("veil hue"));
                f.colours = [oklch(0.70, 0.07, hue), oklch(0.82, 0.06, hue + 0.02), oklch(0.92, 0.03, hue + 0.03)];
                (f.bands, f.wild, f.air, f.thick) = (3.0, 0.9, oklch(0.85, 0.06, hue), 1.5);
            }
            Sort::Giant => {
                // cold blue ones, and brown and cream ones
                let g = |k: &str| self.giant.get(k).value(me) as f32;
                let blue = r("blue") < 0.35;
                let hue = if blue { lerp(0.50, 0.72, r("hue")) } else { lerp(0.04, 0.24, r("hue")) };
                let c = if blue { 0.09 } else { 0.075 };
                f.colours = [oklch(0.50, c + 0.02, hue - 0.03), oklch(0.73, c, hue), oklch(0.92, 0.035, hue + 0.05)];
                (f.bands, f.wild) = (g("bands").max(4.0) * 0.7, if blue { 0.25 } else { 0.5 + 0.35 * g("turbulence") });
                (f.air, f.thick) = (oklch(0.80, 0.07, hue), 0.6);
            }
        }
        f
    }
}

/// How far from its middle a body fills the window well
pub fn good_distance(radius: f64) -> f64 {
    radius * 1.12 / (22.5f64 * PI / 180.0).sin()
}
/// The size of the zone near a star where its own light rules, metres
pub fn star_view(sun: &Sun) -> f64 {
    good_distance(sun.radius * SUN_RADIUS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::Spot;

    #[test]
    fn systems_are_sound() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let here = Spot::of_cell(17, [5210, 6886, 5001]);
        let (mut n, mut lives, mut giants, mut moons, mut rings) = (0, 0, 0, 0, 0);
        for band in 0..4 {
            for sun in g.suns_near(band, &here, 6.0 * 10f64.powi(crate::space::suns::BANDS[band].exponent as i32)).iter().take(300) {
                let s = g.system(sun);
                n += 1;
                if sun.band == SUNLIKE && sun.mass < 1.3 {
                    let l = g.living(&sun.star());
                    assert_eq!(l.map(|l| (l.index, l.tries)), s.living().map(|k| (s.bodies[k].index, s.bodies[k].living.as_ref().unwrap().tries)));
                }
                lives += s.living().is_some() as usize;
                for (k, b) in s.bodies.iter().enumerate() {
                    giants += (b.sort == Sort::Giant) as usize;
                    moons += b.moon.is_some() as usize;
                    rings += b.ring.is_some() as usize;
                    let (p, q) = (b.orbit.at(Time::default()), b.orbit.at(Time::from_seconds(b.orbit.period)));
                    assert!((p - q).length() < 1e-3 * b.orbit.size, "it comes back");
                    assert!(b.radius * 2.0 < b.orbit.size * (1.0 - b.orbit.round) && p.is_finite(), "{b:?}");
                    let c = b.face.colours.iter().fold(0.0f32, |m, c| m.max(c.max_element()));
                    assert!((0.0..=1.0).contains(&c));
                }
            }
        }
        println!("{n} systems: {lives} living, {giants} giants, {moons} moons, {rings} rings");
        assert!(lives > 3 && giants > n / 3 && moons > n && rings > 20);
    }

    /// The user: every star had planets, and nearly always 7
    #[test]
    fn heavy_stars_have_few_planets() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let mut rows = [(0, 0, 0, 0); PLANETS.len()];
        for cell in [[5210, 6886, 5001], [3000, 5000, 5000], [5040, 5010, 5000]] {
            for band in 0..4 {
                for sun in g.suns_near(band, &Spot::of_cell(17, cell), 8.0 * 10f64.powi(crate::space::suns::BANDS[band].exponent as i32)).iter().take(1500) {
                    let n = g.system(sun).planets();
                    let r = &mut rows[PLANETS.iter().position(|p| sun.mass < p.0).unwrap()];
                    *r = (r.0 + 1, r.1 + (n > 0) as usize, r.2 + n, r.3.max(n));
                }
            }
        }
        for ((to, chance, most), (stars, some, all, top)) in PLANETS.into_iter().zip(rows) {
            let part = some as f64 / stars as f64;
            println!("to {to:4} Suns: {stars:4} stars, {:.0} % have planets, {:.1} each, {top} at most", 100.0 * part, all as f64 / some.max(1) as f64);
            assert!(stars > 100 && (part - chance).abs() < 0.05, "{part} {chance}");
            assert!(top <= most.max(if to == 1.5 { 14 } else { 0 }) && top > 1, "{top}");
        }
    }

    /// The user: too many lava worlds. The random numbers were even, but the planets of bright stars were as near as those of
    /// small stars, so four of five were lava.
    #[test]
    fn lava_is_not_the_usual_world() {
        const STEPS: [f64; 7] = [0.0, 0.1, 0.6, 3.0, 20.0, 200.0, 3000.0];
        let g = Galaxy::load(&crate::catalogue::formulas());
        let mut rows = vec![(0, std::collections::BTreeMap::new()); STEPS.len()];
        let mut first = [0; 10];
        for cell in [[5210, 6886, 5001], [3000, 5000, 5000], [5040, 5010, 5000]] {
            let here = Spot::of_cell(17, cell);
            for band in 0..4 {
                for sun in g.suns_near(band, &here, 8.0 * 10f64.powi(crate::space::suns::BANDS[band].exponent as i32)).iter().take(1500) {
                    let row = &mut rows[STEPS.iter().rposition(|b| sun.bright >= *b).unwrap()];
                    row.0 += 1;
                    let s = g.system(sun);
                    for b in s.bodies.iter().filter(|b| b.moon.is_none()) {
                        *row.1.entry(b.sort.label()).or_insert(0) += 1;
                    }
                    first[((g.system.get("first").value(sun.seed) / 0.01).ln() / 120f64.ln() * 10.0).min(9.0) as usize] += 1;
                }
            }
        }
        println!("the first planet, in 10 equal parts of its range: {first:?}");
        assert!(first.iter().max().unwrap() * 10 < first.iter().min().unwrap() * 12);
        for (from, (stars, all)) in STEPS.iter().zip(&rows) {
            let n: i32 = all.values().sum();
            println!("from {from:6} suns: {stars:5} stars, planets in %: {}", all.iter().map(|(k, v)| format!("{k} {:.0}", 100.0 * *v as f64 / n as f64)).collect::<Vec<_>>().join(", "));
            assert!(all.get("lava world").map_or(0, |v| *v) * 3 < n, "too much lava at stars of {from} suns");
        }
        let s = g.system(&g.sun("471.547.544#0").unwrap());
        for b in s.bodies.iter().filter(|b| b.moon.is_none()) { println!("  the star of the user: {} {} {:.1} AU {:.0} K", b.path(), b.sort.label(), b.orbit.size / AU, b.heat); }
    }
}
