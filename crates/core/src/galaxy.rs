//! From the galaxy to a living planet (sections 3 to 6). The same small model as devtools/walk.py, and
//! it finds the same stars and planets.

use crate::seed::*;
use crate::space::suns::Sun;
use crate::space::{Spot, CELL};
use libm::{atan2, exp, hypot, log, pow, sqrt, tan};
use serde_json::Value;
use std::collections::HashMap;
use std::f64::consts::PI;

/// One L4 cell in light years
/// How far `Galaxy::closest` looks, in L4 cells
pub const SEARCH: i64 = 40;
pub const LY: f64 = 105700.0 / 10000.0;
const FREE: u64 = text_hash("free");
const BREAK: u64 = text_hash("break");

pub(crate) struct Input {
    name: String,
    hash: u64,
    lo: f64,
    hi: f64,
    count: bool,
    log: bool,
    usual: Option<f64>,
}

impl Input {
    /// The rules of section 6.4: things that come before the item take all from their own seed
    pub(crate) fn value(&self, me: u64) -> f64 {
        let lot = |use_| u01(seed(&[me, self.hash, use_]));
        let t = lot(FREE);
        let mut v = if self.log { self.lo * pow(self.hi / self.lo, t) } else { self.lo + (self.hi - self.lo) * t };
        if self.count {
            v = v.round_ties_even();
        }
        match self.usual {
            Some(u) if lot(BREAK) <= 0.85 => u,
            Some(u) if self.count && v == u => if v < self.hi { v + 1.0 } else { v - 1.0 },
            _ => v,
        }
    }
}

pub(crate) struct Formula(Vec<Input>);

impl Formula {
    fn new(f: &Value) -> Self {
        Formula(
            f["inputs"].as_object().unwrap().iter()
                .map(|(k, r)| {
                    let unit = r[2].as_str().unwrap_or("");
                    Input {
                        name: k.clone(),
                        hash: text_hash(k),
                        lo: r[0].as_f64().unwrap(),
                        hi: r[1].as_f64().unwrap(),
                        count: unit.split(' ').next() == Some("n"),
                        log: unit.ends_with("log"),
                        usual: f["usual"][k].as_f64(),
                    }
                })
                .collect(),
        )
    }
    pub(crate) fn get(&self, name: &str) -> &Input {
        self.0.iter().find(|i| i.name == name).unwrap_or_else(|| panic!("no input {name}"))
    }
}

#[derive(Clone, Debug)]
pub struct Star {
    pub cell: [i64; 3],
    pub n: u64,
    pub seed: u64,
    pub mass: f64,
    pub bright: f64,
}

/// A planet that can hold air, water and life
#[derive(Clone, Debug)]
pub struct Living {
    pub index: usize,
    /// The seed that was good (section 6.4), and how many failed before it
    pub inputs: u64,
    pub tries: u64,
    pub heat: f64,
    pub air: f64,
    pub life: f64,
    pub tech: f64,
}

/// The names of the galaxy, and of the core and its black hole, with no map (a map gives its own: `Galaxy::name`)
pub const GALAXY_NAME: &str = "Ballerinas-v.49";
pub const CORE_NAME: &str = "Poisson In Between B.01";

pub struct Galaxy {
    pub(crate) g: HashMap<String, f64>,
    pub(crate) system: Formula,
    pub(crate) planet: Formula,
    pub(crate) giant: Formula,
    /// Mean stars in a mean disc cell, for `density` = 1
    pub(crate) norm: f64,
    gas: std::sync::OnceLock<crate::space::gas::Kinds>,
    /// A galaxy drawn from a picture (space/map.rs). None: the formula alone.
    pub(crate) map: Option<crate::space::map::Map>,
}

impl Galaxy {
    pub fn load(formulas: &HashMap<String, Value>) -> Self {
        let fixed = crate::read_json(&crate::data_dir().join("fixed.json"));
        let fixed = &fixed["Ballerinas-v.49"]["inputs"];
        let galaxy = Formula::new(&formulas["GALAXY"]);
        let g = galaxy.0.iter().map(|i| (i.name.clone(), fixed[&i.name].as_f64().unwrap_or_else(|| i.value(1)))).collect();
        let mut out = Galaxy { g, system: Formula::new(&formulas["SYSTEM"]), planet: Formula::new(&formulas["PLANET"]), giant: Formula::new(&formulas["GASGIANT"]), norm: 1.0, gas: Default::default(), map: crate::space::map::Map::load() };
        out.normalise();
        out
    }
    /// The same galaxy with no map: the formula alone
    pub fn without_map(mut self) -> Self {
        self.map = None;
        self.normalise();
        self
    }
    /// The picture that the galaxy is drawn from, if there is one
    pub fn map(&self) -> Option<&crate::space::map::Map> {
        self.map.as_ref()
    }
    /// The name of the galaxy: that of its picture, if it has one
    pub fn name(&self) -> String {
        self.map.as_ref().map_or_else(|| GALAXY_NAME.into(), |m| m.name())
    }
    /// The name of the core and of its black hole
    pub fn core_name(&self) -> String {
        self.map.as_ref().map_or_else(|| CORE_NAME.into(), |m| m.core_name())
    }
    /// `norm`: the mean disc cell has 0.8 stars of the sizes of `stars`
    fn normalise(&mut self) {
        let (mut sum, mut n) = (0.0, 0);
        for i in 0..20000 {
            let p = [0, 1, 2].map(|k| 100000.0 * u01(seed(&[7, i, k])) - 50000.0);
            if hypot(p[0], p[1]) < 50000.0 {
                sum += self.density(p[0], p[1], p[2] * 0.01);
                n += 1;
            }
        }
        self.norm = 0.8 / (sum / n as f64);
    }

    /// With a map: the disc, the arms (the stars of the picture, 0 to 1) and the bulge. The disc is thickest in the
    /// middle, and it fades slowly, so all of the picture shows. The bulge is small: the picture makes the core.
    pub(crate) fn drawn(&self, x: f64, y: f64, z: f64) -> Option<[f64; 3]> {
        let m = self.map.as_ref()?;
        let g = |k: &str| self.g[k];
        let r = hypot(x, y) + 1e-6;
        let h = g("disc_height") * (1.0 + 1.5 * exp(-r / 9000.0));
        let flat = 0.5 * (exp(z / h) + exp(-z / h));
        let disc = exp(-r / (2.5 * g("disc_length"))) / (flat * flat);
        let b = g("bulge_radius");
        Some([disc, m.at(x, y)[0], 0.25 * g("bulge_gain") * pow(1.0 + (x * x + y * y + z * z) / (b * b), -2.5)])
    }

    /// The items for clouds and clusters. They load when space needs them first.
    pub(crate) fn gas_kinds(&self) -> &crate::space::gas::Kinds {
        self.gas.get_or_init(crate::space::gas::Kinds::load)
    }

    /// Star density in the disc at a point in light years from the centre (no units)
    pub fn density(&self, x: f64, y: f64, z: f64) -> f64 {
        let g = |k: &str| self.g[k];
        if let Some([disc, arm, bulge]) = self.drawn(x, y, z) {
            return disc * (g("between_arms") + g("arm_gain") * arm) + bulge;
        }
        let r = hypot(x, y) + 1e-6;
        let h = g("disc_height");
        let flat = 0.5 * (exp(z / h) + exp(-z / h));
        let disc = exp(-r / g("disc_length")) / (flat * flat);
        let mut arm = 0.0;
        for m in 0..g("arms") as i32 {
            let a = atan2(y, x) - log(r / g("arm_start")) / tan(g("pitch") * PI / 180.0) - 2.0 * PI * m as f64 / g("arms");
            let a = (a + PI).rem_euclid(2.0 * PI) - PI;
            let d = a * r / g("arm_width");
            arm += exp(-(d * d));
        }
        let b = g("bulge_radius");
        disc * (g("between_arms") + g("arm_gain") * arm) + g("bulge_gain") * pow(1.0 + (x * x + y * y + z * z) / (b * b), -2.5)
    }

    /// The stars of 0.8 to 8 Suns in one L4 cell
    pub fn stars(&self, cell: [i64; 3]) -> impl Iterator<Item = Star> {
        let p = cell.map(|c| (c as f64 - 4999.5) * LY);
        let mean = self.norm * self.density(p[0], p[1], p[2]);
        let u = u01(cell_seed(0, 17, cell, "count"));
        let (mut k, mut p) = (0, exp(-mean));
        let mut c = p;
        while u > c && k < 8 {
            k += 1;
            p *= mean / k as f64;
            c += p;
        }
        (0..k).map(move |n| {
            let s = seed(&[GALAXY, 0, 17, cell[0] as u64, cell[1] as u64, cell[2] as u64, text_hash("object"), n]);
            let (lo, hi) = (pow(0.8, -1.3), pow(8.0, -1.3));
            let mass = pow(lo + u01(seed(&[s, text_hash("mass")])) * (hi - lo), 1.0 / -1.3);
            Star { cell, n, seed: s, mass, bright: pow(mass, 3.5) }
        })
    }

    /// The first living planet of a star
    pub fn living(&self, star: &Star) -> Option<Living> {
        let s = star.seed;
        let v = |k: &str| self.system.get(k).value(s);
        let (first, ratio, jitter, kindness) = (v("first"), v("ratio"), v("jitter"), v("kindness"));
        (0..v("bodies").round_ties_even() as usize).find_map(|i| {
            let lot = |use_: &str| u01(seed(&[s, i as u64, text_hash(use_)]));
            let a = first * pow(ratio, i as f64 + jitter * (lot("jitter") - 0.5));
            let sun = 278.0 * sqrt(sqrt(star.bright)) / sqrt(a) * sqrt(sqrt(0.7));
            (sun > 235.0 && sun < 290.0 && lot("kind") < kindness).then(|| self.try_seeds(s, i, sun)).flatten()
        })
    }

    fn try_seeds(&self, star: u64, index: usize, sun: f64) -> Option<Living> {
        let step = |b: f64, x: f64| { let x = (x / b).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let get = |k| self.planet.get(k);
        let green = get("greenhouse");
        // the tests use the free value of an input, without its usual value
        let free = |i: &Input, s| {
            let t = u01(seed(&[s, i.hash, FREE]));
            if i.log { i.lo * pow(i.hi / i.lo, t) } else { i.lo + (i.hi - i.lo) * t }
        };
        (0..256).find_map(|n| {
            let s = seed(&[star, index as u64, text_hash("try"), n]);
            let heat = sun * sqrt(sqrt(1.0 + 0.75 * free(green, s)));
            if !(heat > 274.0 && heat < 312.0) {
                return None;
            }
            let radius = free(get("radius"), s);
            let gravity = radius * free(get("density"), s);
            let air = free(get("air_mass"), s) * gravity;
            let age = free(get("age"), s);
            let old = ((age - 1e8) / (2e9 - 1e8)).clamp(0.0, 1.0);
            let life = 5.0 * free(get("life_seed"), s) * step(0.2, free(get("liquid_cover"), s)) * old * old * (3.0 - 2.0 * old);
            (11.2 * sqrt(gravity * radius) > 3.0 && air > 0.3 && air < 3.0 && life >= 3.0).then(|| Living {
                index, inputs: s, tries: n, heat, air, life, tech: 5.0 * get("tech_seed").value(s),
            })
        })
    }

    /// The nearest star with a living planet, on a line from a cell
    pub fn near(&self, cell: [i64; 3]) -> Option<(Star, Living)> {
        (0..1500).find_map(|dx| {
            self.stars([cell[0] + dx, cell[1], cell[2]]).filter(|s| s.mass < 1.3).find_map(|s| self.living(&s).map(|l| (s, l)))
        })
    }

    /// The living planet nearest to a point, but not one of the star `not`. It looks in shells of L4 cells, out to `SEARCH`.
    pub fn closest(&self, to: &Spot, not: Option<u64>) -> Option<(Star, Living)> {
        let mut best: Option<(f64, Star, Living)> = None;
        for r in 0..=SEARCH {
            // all of this shell is farther than the best one
            if best.as_ref().is_some_and(|b| b.0 < (r as f64 - 0.5) * CELL) {
                break;
            }
            for x in -r..=r {
                for y in -r..=r {
                    // inside the shell only its two ends are new
                    let step = if x.abs() == r || y.abs() == r { 1 } else { 2 * r.max(1) };
                    for z in (-r..=r).step_by(step as usize) {
                        for s in self.stars([to.cell[0] + x, to.cell[1] + y, to.cell[2] + z]).filter(|s| s.mass < 1.3 && Some(s.seed) != not) {
                            let far = Sun::from_star(&s).spot.minus(to).length();
                            if best.as_ref().is_none_or(|b| far < b.0) {
                                if let Some(l) = self.living(&s) {
                                    best = Some((far, s, l));
                                }
                            }
                        }
                    }
                }
            }
        }
        best.map(|(_, s, l)| (s, l))
    }

    /// The seed of planet `index`: its identity. It does not contain the try.
    pub fn planet_seed(star: u64, index: usize) -> u64 {
        seed(&[star, index as u64, text_hash("planet")])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closest_is_the_closest() {
        let g = Galaxy::load(&crate::catalogue::formulas()).without_map();
        for ly in [[1500.0, 19990.0, 10.0], [400.0, 250.0, 12.0], [-30000.0, 9000.0, 300.0]] {
            let to = Spot::from_ly(ly.into());
            let far = |s: &Star| Sun::from_star(s).spot.minus(&to).length();
            let t = std::time::Instant::now();
            let (first, _) = g.closest(&to, None).unwrap();
            println!("{ly:?}: {:.1} ly, {:?}", far(&first) / crate::space::LIGHT_YEAR, t.elapsed());
            let (second, _) = g.closest(&to, Some(first.seed)).unwrap();
            assert!(second.seed != first.seed && far(&second) >= far(&first));
            // all the living stars of a box round it, the simple way
            let n = (far(&second) / CELL).ceil() as i64 + 1;
            let mut all = vec![];
            for x in -n..=n { for y in -n..=n { for z in -n..=n {
                all.extend(g.stars([to.cell[0] + x, to.cell[1] + y, to.cell[2] + z]).filter(|s| s.mass < 1.3 && g.living(s).is_some()).map(|s| (far(&s), s.seed)));
            } } }
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!([all[0].1, all[1].1], [first.seed, second.seed]);
        }
        let t = std::time::Instant::now();
        assert!(g.closest(&Spot::from_ly([0.0, 0.0, 400_000.0].into()), None).is_none());
        println!("nothing there: {:?}", t.elapsed());
    }

    /// What a saved view needs: stars, orbits and clouds. When this fails on purpose, old views can show other things: make
    /// `GENERATOR` larger, and put the new number here.
    #[test]
    fn places_stay() {
        use std::fmt::Write;
        let g = Galaxy::load(&crate::catalogue::formulas()).without_map();
        let mut t = String::new();
        for ly in [[1500.0, 19990.0, 10.0], [400.0, 250.0, 12.0], [-30000.0, 9000.0, 300.0]] {
            let to = Spot::from_ly(ly.into());
            for band in 0..4 {
                let mut suns = g.suns_near(band, &to, 3.0 * 10f64.powi(crate::space::suns::BANDS[band].exponent as i32));
                suns.sort_by_key(|s| s.seed);
                for s in suns.iter().take(40) {
                    write!(t, "{} {:.3e};", s.address(), s.mass).unwrap();
                    for b in g.system(s).bodies {
                        write!(t, "{} {:?} {:.3e} {:.3e},", b.path(), b.sort, b.orbit.size, b.radius).unwrap();
                    }
                }
            }
            for level in 2..5 {
                let mut gas = g.gas_near(level, &to, 1.5 * 10f64.powi(21 - level as i32)).0;
                gas.sort_by_key(|c| c.seed);
                for c in gas {
                    let p = c.spot.ly();
                    write!(t, "{} {:.0} {:.0} {:.0} {:.2e};", c.item, p.x, p.y, p.z, c.radius).unwrap();
                }
            }
        }
        assert!(t.len() > 10_000);
        assert_eq!((crate::GENERATOR, text_hash(&t)), (2, 3468720117232577456));
    }

    /// devtools/walk.py prints these numbers, and README section 15 uses them
    #[test]
    fn same_as_walk() {
        let g = Galaxy::load(&crate::catalogue::formulas()).without_map();
        let (mut stars, mut living, mut first) = (0, 0, None);
        for x in 5210..5230 {
            for y in 6885..6905 {
                for z in 4998..5003 {
                    for s in g.stars([x, y, z]) {
                        stars += 1;
                        if s.mass < 1.3 {
                            if let Some(l) = g.living(&s) {
                                living += 1;
                                first.get_or_insert((s, l));
                            }
                        }
                    }
                }
            }
        }
        let (s, l) = first.unwrap();
        println!("{stars} stars, {living} have a living planet; {:?}#{} planet {} try {}", s.cell, s.n, l.index + 1, l.tries);
        assert_eq!((stars, s.cell, s.n, l.index, l.tries), (6958, [5210, 6886, 5001], 5, 4, 79));
    }
}
