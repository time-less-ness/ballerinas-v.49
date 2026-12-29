//! The land under the place where you come down from space: warm or cold, wet or dry, near the sea or high.
//!
//! The planet in space (godot/shaders/space_body.gdshader, `ground`) and the land must agree. A land of
//! grass under a white pole is a defect. `Biome` is what a land reads from the planet; all else (plants,
//! animals, weather, the colours of the ground) reads `Biome`.
//!
//! `Planet` has the formulas of the shader in Rust: `hills`, the `wet` noise, the sea level and the ice. The
//! noise of form/tools.rs and of noise.gdshaderinc is the same, so the numbers are the same as in space.

use crate::form::tools::{fbm, noise, ss};
use crate::galaxy::Galaxy;
use crate::place::Place;
use crate::seed::*;
use crate::space::suns::Sun;
use crate::space::system::{Face, System};
use glam::{dvec2, vec3, DVec2, Vec2, Vec3};

/// What the land knows of its planet at one point. All numbers are 0 to 1, except where told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Biome {
    /// The point on the ball of the planet, in its own frame (z to the pole). Unit length.
    pub at: Vec3,
    /// 0 frozen, 0.5 mild, 1 hot
    pub warm: f32,
    /// 0 desert, 1 swamp and rain forest
    pub wet: f32,
    /// Height of the ground over the sea, as the planet has it: 0 at the coast, 1 high mountains
    pub high: f32,
    /// How much of the land is sea: 0 none, 1 open sea under the point
    pub sea: f32,
    /// How much is under snow and ice
    pub ice: f32,
    /// How much life the ground carries: plants and animals use it for how many there are
    pub green: f32,
    /// The hour of the day at the point, 0 to 1: 0 midnight, 0.5 noon (from the sun in space)
    pub hour: f32,
    /// How far the sun stands north of the equator, radians (heavens.rs)
    pub season: f32,
    /// The colours of the planet from space (`low`, `middle`, `high`, `sea` of the shader), linear RGB
    pub low: Vec3,
    pub middle: Vec3,
    pub top: Vec3,
    pub water: Vec3,
    /// How near the coast is: 1 at the shore, 0 at 40 km or more
    pub coast: f32,
    /// Bare rock, as the planet shows it on high ground
    pub rock: f32,
}

impl Biome {
    /// A mild green land with no sea: for a land with no planet under it (the line-up, tests)
    pub const MILD: Biome = Biome {
        // 35 degrees north
        at: Vec3::new(0.819_152, 0.0, 0.573_576),
        warm: 0.55,
        wet: 0.55,
        high: 0.2,
        sea: 0.0,
        ice: 0.0,
        green: 0.7,
        hour: 0.42,
        season: 0.0,
        low: Vec3::new(0.10, 0.16, 0.06),
        middle: Vec3::new(0.18, 0.22, 0.09),
        top: Vec3::new(0.35, 0.32, 0.28),
        water: Vec3::new(0.03, 0.08, 0.12),
        coast: 0.0,
        rock: 0.0,
    };

    /// 0 to 1: sand and dry grass, few plants
    pub fn desert(&self) -> f32 {
        ss(0.42, 0.12, self.wet) * (1.0 - self.ice) * ss(0.12, 0.35, self.warm)
    }
    /// 0 to 1: how many trees the land carries
    pub fn woods(&self) -> f32 {
        (self.green * ss(0.2, 0.7, self.wet) * (1.0 - self.ice) * (1.0 - 0.7 * self.rock)).clamp(0.0, 1.0)
    }

    /// Is a word of the catalogue (`needs` of a group) true here? None: the word is not about the biome.
    pub fn word(&self, w: &str) -> Option<bool> {
        let (cold, hot, dry) = (self.warm < 0.32 || self.ice > 0.3, self.warm > 0.68, self.desert() > 0.4);
        let wet = self.wet > 0.62 && !cold;
        Some(match w {
            "cold" | "snow" => cold,
            "hot" => hot,
            "mild" => !cold && !hot,
            "mountain" => self.high > 0.4 || self.rock > 0.4,
            "dry" | "desert" | "sand" | "salt" => dry || (w == "sand" && self.coast > 0.5),
            "wet" | "swamp" | "river" | "lake" | "fresh water" => wet,
            "forest" | "old" => self.woods() > 0.35,
            "plain" | "grass" | "soil" | "ground" => self.green > 0.35 && self.high < 0.45,
            "coast" | "shore" | "sea" => self.coast > 0.45,
            "wind" => self.coast > 0.45 || self.high > 0.45,
            _ => return None,
        })
    }
    /// How well a group with these needs fits: 2 its words about the land are all true, 1 it has no such words,
    /// 0 one is false. A part is a list of words with "or"; all parts must be true.
    pub fn fits(&self, needs: &[String]) -> u8 {
        let mut said = false;
        for part in needs {
            let all: Vec<Option<bool>> = part.split(" or ").map(|w| self.word(w.trim())).collect();
            if all.iter().all(Option::is_none) {
                continue;
            }
            said = true;
            if !all.iter().any(|b| *b == Some(true)) {
                return 0;
            }
        }
        if said { 2 } else { 1 }
    }
}

impl Default for Biome {
    fn default() -> Self {
        Biome::MILD
    }
}

/// The ground of a living planet, as space_body.gdshader draws it (`sort == LIVING`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planet {
    /// The seed of the shader: the low 16 bits of `Face::seed`
    pub seed: u32,
    /// The height of the sea in units of `hills`
    pub level: f32,
    pub ice: f32,
    /// Metres
    pub radius: f64,
    /// Kelvin
    pub heat: f32,
    pub low: Vec3,
    pub middle: Vec3,
    pub top: Vec3,
    pub water: Vec3,
}

/// The height of the sea that puts so much of the ground under water: `hills` at 500 points, even over the ball.
/// The shader in space gets this number too.
pub fn sea_level(seed: u32, cover: f32) -> f32 {
    if cover <= 0.0 {
        return 0.0;
    }
    let seed = seed & 0xffff;
    let mut all: Vec<f32> = (0..500).map(|k| hills(seed, fibonacci(k, 500), 4.0)).collect();
    all.sort_by(f32::total_cmp);
    all[((cover * 500.0) as usize).min(499)]
}

/// Point `k` of `n`, even over the ball
fn fibonacci(k: usize, n: usize) -> Vec3 {
    let z = 1.0 - (k as f32 + 0.5) / (n as f32 / 2.0);
    let (s, c) = (k as f32 * 2.399_963).sin_cos();
    let r = (1.0 - z * z).max(0.0).sqrt();
    vec3(r * c, r * s, z)
}

/// `hills` of space_body.gdshader. The shader has 13 octaves; fewer give the large forms only.
pub fn hills(seed: u32, p: Vec3, octaves: f32) -> f32 {
    let q = p * 1.7 + 0.55 * vec3(fbm(p * 1.3, 3.0, seed + 1), fbm(p * 1.3 + 9.0, 3.0, seed + 2), fbm(p * 1.3 - 7.0, 3.0, seed + 3));
    fbm(q, octaves, seed) * 1.9
}

impl Planet {
    pub fn new(face: &Face, radius: f64, heat: f64) -> Planet {
        let [low, middle, top] = face.colours;
        Planet { seed: face.seed & 0xffff, level: sea_level(face.seed, face.cover), ice: face.ice, radius, heat: heat as f32, low, middle, top, water: face.sea }
    }
    pub fn hills(&self, p: Vec3) -> f32 {
        hills(self.seed, p, 13.0)
    }
    /// Under the sea, as space shows it
    pub fn is_sea(&self, p: Vec3) -> bool {
        self.hills(p) < self.level
    }

    /// The biome at a point of the ball (unit length, the frame of `turned` in the shader)
    pub fn biome(&self, p: Vec3, hour: f32) -> Biome {
        let h = self.hills(p);
        let over = h - self.level;
        // the same terms as `ground` in space_body.gdshader
        let cold = p.z.abs() + 0.25 * h;
        let wet = fbm(p * 3.1 + 5.0, 5.0, self.seed + 11);
        let tropic = (0.35 - p.z.abs()).max(0.0);
        let dry = ss(-0.12, 0.22, wet + 0.35 * tropic + 0.5 * over);
        let rock = ss(0.30, 0.62, over + 0.15 * wet);
        let edge = 1.105 - 0.45 * self.ice;
        let white = ss(edge - 0.09, edge + 0.025, cold);
        let sea = ss(-0.004, 0.004, -over);
        let warm = (1.0 - cold / edge + (self.heat - 288.0) / 80.0).clamp(0.0, 1.0);
        let green = ((1.0 - 0.85 * dry) * (1.0 - rock) * (1.0 - white) * (1.0 - sea)).clamp(0.0, 1.0);
        Biome {
            at: p,
            warm,
            wet: 1.0 - dry,
            high: (over / 0.62).clamp(0.0, 1.0),
            sea,
            ice: white,
            green,
            hour,
            season: 0.0,
            low: self.low,
            middle: self.middle,
            top: self.top,
            water: self.water,
            coast: self.coast(p),
            rock,
        }
    }

    /// 1 at the shore, 0 when the sea is 40 km away or more
    pub fn coast(&self, p: Vec3) -> f32 {
        if self.is_sea(p) {
            return 1.0;
        }
        let (east, north) = frame(p);
        let near = [2e3, 6e3, 14e3, 26e3, 40e3].into_iter().find(|d| {
            let a = (d / self.radius) as f32;
            (0..16).any(|k| {
                let (s, c) = (k as f32 * 0.3927).sin_cos();
                self.is_sea((p + a * (east * c + north * s)).normalize())
            })
        });
        near.map_or(0.0, |d| 1.0 - ss(0.0, 40e3, d as f32 - 2e3))
    }

    /// A good place to stand: land, mild, green. The same for one key each time.
    pub fn good_spot(&self, key: u64) -> Vec3 {
        let shift = (u01(seed(&[key, text_hash("spot")])) * 1000.0) as usize;
        (0..700).map(|k| fibonacci((k * 7 + shift) % 1400, 1400))
            .map(|p| {
                let b = self.biome_quick(p);
                (b.0 - 2.0 * (b.1 - 0.55).abs(), p)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
    }
    /// Green and warm, with no coast: for many points
    fn biome_quick(&self, p: Vec3) -> (f32, f32) {
        let over = self.hills(p) - self.level;
        if over < 0.02 {
            return (-9.0, 0.0);
        }
        let cold = p.z.abs() + 0.25 * (over + self.level);
        let wet = fbm(p * 3.1 + 5.0, 5.0, self.seed + 11);
        let dry = ss(-0.12, 0.22, wet + 0.35 * (0.35 - p.z.abs()).max(0.0) + 0.5 * over);
        (1.0 - dry - ss(0.3, 0.6, over), 1.0 - cold / (1.105 - 0.45 * self.ice))
    }
    /// From the sea to the nearest land: the place to come down when the eye falls over water
    pub fn shore(&self, p: Vec3) -> Vec3 {
        if !self.is_sea(p) {
            return p;
        }
        let (east, north) = frame(p);
        let ring = |step: usize| (step as f64 * 1500.0 * (1.0 + step as f64 * 0.15) / self.radius) as f32;
        let land = |q: Vec3| self.hills(q) > self.level + 0.0008;
        for step in 1..80 {
            for k in 0..32 {
                let (s, c) = (k as f32 * 0.19635).sin_cos();
                let at = |a: f32| (p + a * (east * c + north * s)).normalize();
                if land(at(ring(step))) {
                    // the edge of the land on this line
                    let (mut sea, mut dry) = (ring(step - 1), ring(step));
                    for _ in 0..24 {
                        let m = 0.5 * (sea + dry);
                        if land(at(m)) { dry = m } else { sea = m }
                    }
                    return at(dry);
                }
            }
        }
        p
    }
}

/// East and north at a point of the ball (z is the pole)
pub fn frame(p: Vec3) -> (Vec3, Vec3) {
    let east = Vec3::Z.cross(p).try_normalize().unwrap_or(Vec3::X);
    (east, p.cross(east))
}

/// Latitude and longitude in degrees, to a point of the ball and back
pub fn from_degrees(d: [f32; 2]) -> Vec3 {
    let (la, lo) = (d[0].to_radians(), d[1].to_radians());
    vec3(la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin())
}
pub fn to_degrees(p: Vec3) -> [f32; 2] {
    [p.z.clamp(-1.0, 1.0).asin().to_degrees(), p.y.atan2(p.x).to_degrees()]
}

/// The hour at a point, from the direction to the sun, both in the frame of the ground. The ground turns to the
/// east, so the sun goes to the west.
pub fn hour(p: Vec3, sun: Vec3) -> f32 {
    let (a, b) = (p.y.atan2(p.x), sun.y.atan2(sun.x));
    (0.5 + (a - b) / std::f32::consts::TAU).rem_euclid(1.0)
}

/// The place where you stand on a living planet, and what the land knows of it
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    pub planet: Planet,
    pub biome: Biome,
}

impl Landing {
    /// A land with no planet under it
    pub const MILD: Landing = Landing {
        planet: Planet { seed: 1, level: -9.0, ice: 0.0, radius: 6.4e6, heat: 288.0, low: Biome::MILD.low, middle: Biome::MILD.middle, top: Biome::MILD.top, water: Biome::MILD.water },
        biome: Biome::MILD,
    };
    /// It has a planet under it
    pub fn real(&self) -> bool {
        self.planet.level > -5.0
    }
    /// The living planet of a place. `spot`: latitude and longitude in degrees; None: a good place.
    pub fn new(galaxy: &Galaxy, place: &Place, spot: Option<[f32; 2]>, hour: f32) -> Landing {
        let system: System = galaxy.system(&Sun::from_star(&place.star));
        let body = system.bodies.iter().find(|b| b.living.is_some() && b.index == place.home.index).or_else(|| system.bodies.iter().find(|b| b.living.is_some()));
        let planet = match body {
            Some(b) => Planet::new(&b.face, b.radius, b.heat),
            None => return Landing::MILD,
        };
        // in the open sea: the nearest shore, as when one comes down from space
        let at = spot.map_or_else(|| planet.good_spot(place.land), |d| planet.shore(from_degrees(d)));
        Landing { planet, biome: planet.biome(at, hour) }
    }
    /// The seed of the land at this spot: another spot, another land
    pub fn seed(&self, land: u64) -> u64 {
        let [la, lo] = to_degrees(self.biome.at).map(|d| (d * 100.0).round() as i64 as u64);
        seed(&[land, la, lo])
    }
}

/// The large form of the land from the planet: the sea, the coast, high ground, and dunes in a desert. The ground
/// of a land (form/bodies/terrain.rs) adds its own hills to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lay {
    pub planet: Planet,
    /// The point of the ball at `centre`, and the directions east and north there
    at: Vec3,
    east: Vec3,
    north: Vec3,
    /// Metres in the land
    pub centre: DVec2,
    /// Metres of height for one unit of `hills`
    rise: f32,
    octaves: f32,
    /// The hills of the land are so much smaller or larger
    pub relief: f32,
    /// Metres of height over the sea where the hills of the land are complete: below this is a flat coast
    band: f32,
    /// Metres high
    pub dunes: f32,
    dune_way: Vec2,
}

/// Metres of height for one unit of the height of the planet
const RISE: f32 = 6000.0;

impl Lay {
    /// `tall`: metres from the lowest to the highest hill of the land (TERRAIN), about
    pub fn new(planet: Planet, biome: &Biome, centre: DVec2, way: f32, tall: f32) -> Lay {
        let (east, north) = frame(biome.at);
        // details of 2 km and more: the land has its own small ones
        let octaves = ((planet.radius / (1.7 * 2000.0)).log2() / 2.03f64.log2() + 1.0).clamp(4.0, 13.0) as f32;
        let plain = biome.green * (1.0 - biome.high) * (1.0 - biome.rock);
        // a large land has hills of kilometres: on a plain or at the sea they are not so high
        let most = 60.0 + 340.0 * (1.0 - plain) * (1.0 - 0.5 * biome.desert()) + 1600.0 * ss(0.3, 0.8, biome.high.max(biome.rock));
        let relief = (most / tall.max(1.0)).min(1.0);
        Lay {
            planet, at: biome.at, east, north, centre, rise: RISE, octaves, relief,
            band: 0.2 * most,
            dunes: 7.0 * ss(0.3, 0.8, biome.desert()) * (1.0 - biome.rock),
            dune_way: Vec2::from_angle(way),
        }
    }
    /// The point of the ball under a place of the land
    pub fn point(&self, p: DVec2) -> Vec3 {
        let d = (p - self.centre) / self.planet.radius;
        (self.at + self.east * d.x as f32 + self.north * d.y as f32).normalize()
    }
    /// Metres over the sea of the planet's own ground, with no small hills. Steeper near the water line, so a
    /// beach is not a flat of many kilometres.
    pub fn over_sea(&self, p: DVec2) -> f32 {
        let d = (hills(self.planet.seed, self.point(p), self.octaves) - self.planet.level) * self.rise;
        d * (1.0 + 5.0 * (-d.abs() / 25.0).exp())
    }
    /// The height of the land: `local` is the height of the hills of the land (TERRAIN)
    pub fn height(&self, p: DVec2, local: f32) -> f32 {
        let d = self.over_sea(p);
        let mut t = local.max(0.0) * self.relief;
        if self.dunes > 0.0 {
            t += self.dunes * dunes(p, self.dune_way);
        }
        d + t * ss(-2.0, self.band, d)
    }
}

/// Lines of dunes across the wind, with sharp crests: 0 to 1
fn dunes(p: DVec2, way: Vec2) -> f32 {
    let q = p.as_vec2();
    let bend = 1.8 * noise(vec3(q.x, q.y, 3.0) / 260.0, 91) + 0.4 * noise(vec3(q.x, q.y, 5.0) / 70.0, 92);
    let s = q.dot(way) / 55.0 + bend;
    let crest = 1.0 - (s * std::f32::consts::PI).cos().abs();
    let tall = 0.55 + 0.45 * noise(vec3(q.x, q.y, 7.0) / 400.0, 93);
    crest * crest * tall
}

/// Sample points of a land in metres round a centre, for tests and for the water
pub fn ring(centre: DVec2, r: f64, n: usize) -> impl Iterator<Item = DVec2> {
    (0..n).map(move |k| centre + dvec2((k as f64 * 2.399_963).cos(), (k as f64 * 2.399_963).sin()) * r * ((k as f64 + 0.5) / n as f64).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;

    fn planets(atlas: &Atlas) -> Vec<(Place, Landing)> {
        (0..6).map(|k| { let p = Place::random(atlas, 7, k); let l = Landing::new(&atlas.galaxy, &p, None, 0.5); (p, l) }).collect()
    }

    /// The part of the ball under the sea is the cover of the face, as in space
    #[test]
    fn the_sea_is_where_space_has_it() {
        let atlas = Atlas::load();
        for (place, l) in planets(&atlas) {
            let s = atlas.galaxy.system(&Sun::from_star(&place.star));
            let b = s.bodies.iter().find(|b| b.living.is_some()).unwrap();
            let n = 2000;
            let wet = (0..n).filter(|k| l.planet.is_sea(fibonacci(*k, n))).count() as f32 / n as f32;
            // 4 octaves for the level, 13 for the ground: near, not equal
            assert!((wet - b.face.cover.clamp(0.2, 0.93)).abs() < 0.08, "sea {wet} cover {}", b.face.cover);
        }
    }

    /// A good spot is land, not ice, and green; it comes again
    #[test]
    fn a_good_spot_is_mild_land() {
        let atlas = Atlas::load();
        for (place, l) in planets(&atlas) {
            let b = l.biome;
            assert!(b.sea < 0.5 && b.ice < 0.5 && b.green > 0.2, "{b:?}");
            assert_eq!(Landing::new(&atlas.galaxy, &place, None, 0.5).biome, b);
            // the shore of a point in the sea is land
            let s = l.planet.shore(-b.at);
            assert!(!l.planet.is_sea(s) || l.planet.is_sea(-b.at) && s == -b.at);
        }
    }

    /// The coast of the land is where the planet has its coast
    #[test]
    fn the_land_has_the_coast_of_the_planet() {
        let atlas = Atlas::load();
        let (_, l) = &planets(&atlas)[0];
        let p = l.planet;
        // from the good spot to the east until the sea, and back to the shore
        let (east, _) = frame(l.biome.at);
        let wet = (1..400).map(|k| (l.biome.at + east * k as f32 * 0.01).normalize()).find(|q| p.is_sea(*q)).expect("a sea");
        let shore = p.shore(wet);
        let b = p.biome(shore, 0.5);
        let lay = Lay::new(p, &b, dvec2(5000.0, 5000.0), 0.3, 200.0);
        let (mut sea, mut land) = (0, 0);
        for q in ring(lay.centre, 20e3, 400) {
            let under = lay.height(q, 50.0) < 0.0;
            assert!(!under || lay.over_sea(q) < 0.0);
            (sea, land) = if under { (sea + 1, land) } else { (sea, land + 1) };
        }
        assert!(sea > 10 && land > 10, "sea {sea}, land {land}");
        assert!(b.coast > 0.9);
    }

    #[test]
    fn the_hour_follows_the_sun() {
        let p = from_degrees([10.0, 40.0]);
        assert!((hour(p, from_degrees([0.0, 40.0])) - 0.5).abs() < 1e-4);
        assert!(hour(p, from_degrees([0.0, -50.0])) > 0.7, "the sun went west: evening");
        let d = to_degrees(p);
        assert!((d[0] - 10.0).abs() < 1e-3 && (d[1] - 40.0).abs() < 1e-3);
    }

    #[test]
    fn words_of_needs() {
        let mut b = Biome::MILD;
        assert_eq!(b.fits(&["life 3".into()]), 1);
        assert_eq!(b.fits(&["life 3".into(), "soil".into()]), 2);
        assert_eq!(b.fits(&["life 2".into(), "dry".into()]), 0);
        b.warm = 0.1;
        assert_eq!(b.fits(&["life 2".into(), "cold or mountain".into()]), 2);
    }
}
