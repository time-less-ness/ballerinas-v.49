//! Gas and star clusters from the design: the formulas `NEBULA`, `SHELL`, `JET`, `SHEET`, `THREAD`, `WAKE`, `DISC` and
//! `CLUSTER`, with the items of the catalogue of L2 to L6 (sections 5 and 6). Each level makes its own clouds, so there are many small ones and few giants, and no
//! number in this file says how large a cloud is. godot/shaders/space_glow.gdshader draws them. `Gas::shape` is the same
//! formula here, for the young stars in the skin and for the tests.

use super::disc::Mist;
pub use super::gas_inputs::*;
use super::suns::{ball, heat_colour, poisson, Spark, Sun};
use super::{Spot, LIGHT_YEAR};
use crate::catalogue::library::{name_words, numbers, plan};
use crate::form::inputs::{resolve, Inputs, Plan, Spec, Values};
use crate::form::tools::{lerp, oklch, ss};
use crate::galaxy::Galaxy;
use crate::seed::*;
use crate::{data_dir, read_json};
use glam::{vec3, DVec3, Mat3, Quat, Vec3, Vec4};
use std::collections::HashMap;
use libm::{exp, pow};
use std::f32::consts::TAU;
use std::sync::Arc;

/// Metres of a cell (as a power of ten) that makes gas, and the mean number of clouds in a cell in the middle of an arm
pub const LEVELS: [(u32, f64); 5] = [(19, 0.09), (18, 0.022), (17, 0.0020), (16, 0.0005), (15, 0.00015)];
/// Clouds are made so many cells round the target (crates/core/src/space/sight.rs lets them fade before that)
pub const MADE: f64 = 20.0;
/// ... and their stars so many
const STARS: f64 = 10.0;
/// Inside a cloud there are more small ones: pillars, globules, young shells
const NESTED: f64 = 60.0;
/// Near the core there are more clouds: so many times those in the middle of an arm, at most
const CORE_MORE: f64 = 4.0;

#[derive(Clone, Copy, Debug)]
pub enum Form {
    Nebula(Nebula),
    Shell(Shell),
    Jet(Jet),
    Sheet(Sheet),
    Thread(Thread),
    Wake(Wake),
    Disc(Disc),
    /// The ring round the black hole. Its form is in the shader only.
    Core,
}

impl Form {
    /// Its formula
    pub fn name(&self) -> &'static str {
        match self {
            Form::Nebula(_) => "NEBULA", Form::Shell(_) => "SHELL", Form::Core => "core", Form::Jet(_) => "JET",
            Form::Sheet(_) => "SHEET", Form::Thread(_) => "THREAD", Form::Wake(_) => "WAKE", Form::Disc(_) => "DISC",
        }
    }
}

/// A part of the skeleton of a cloud: from `a` to `b`, with a half width at each end
#[derive(Clone, Copy, Debug, Default)]
pub struct Bone {
    pub a: Vec3,
    pub wide_a: f32,
    pub b: Vec3,
    pub wide_b: f32,
}
pub const BONES: usize = 8;

/// A cloud of gas, or what is left of a star
#[derive(Clone, Debug)]
pub struct Gas {
    pub seed: u64,
    pub spot: Spot,
    /// The item of the catalogue: "horse-shaped dark nebula"
    pub item: Arc<str>,
    pub form: Form,
    /// Metres from the middle to the end of its longest side
    pub radius: f64,
    /// It stays bright also from very near: the jet of the black hole
    pub shines: bool,
    /// The inner side of a cloud goes round the core faster than the outer side: `Gas::wound`. 0: it holds together.
    /// Radians · light years.
    pub tide: f32,
    /// How far it goes in the disc and out of it after that, in radii
    pub long: (f32, f32),
    /// Metres round the target where such clouds are made
    pub made: f64,
    /// From the galaxy to the cloud. The long side is x; the poles of a shell, a jet and a disc are z.
    pub turn: Mat3,
    /// The box round it, and its own half sides, in radii
    pub limit: Vec3,
    pub half: Vec3,
    /// Its brightest star, in radii
    pub star: Vec3,
    /// Of the light
    pub power: f32,
    /// Linear colours: near the star, between, and far from it. For a shell: inside, middle, rim.
    pub colours: [Vec3; 3],
    /// The part of the noise that it uses
    pub noise: Vec3,
    /// `NEBULA` only
    pub bones: [Bone; BONES],
    /// `NEBULA`: hot stars near it that cut a hollow in it and light its rim (`Galaxy::sculpt`). In radii, along its
    /// sides; w: the radius of the hollow (0: none).
    pub suns: [Vec4; SUNS],
    /// The light of each, and the part of its own light that is left (1 with no such star)
    pub sun_light: Vec4,
    pub own_light: f32,
}
/// So many hot stars at most shape one cloud
pub const SUNS: usize = 4;

struct Kind {
    item: Arc<str>,
    hash: u64,
    weight: f64,
    formula: usize,
    needs: Vec<Vec<String>>,
    plan: Plan,
}

/// The items of the catalogue that these formulas can make, for each of `LEVELS`
pub struct Kinds(Vec<Vec<Kind>>);

const FORMULAS: [(&str, &[Spec]); 8] = [
    ("NEBULA", Nebula::SPECS), ("SHELL", Shell::SPECS), ("CLUSTER", Cluster::SPECS), ("JET", Jet::SPECS), ("SHEET", Sheet::SPECS),
    ("THREAD", Thread::SPECS), ("WAKE", Wake::SPECS), ("DISC", Disc::SPECS),
];

impl Kinds {
    pub fn load() -> Self {
        let (words, mut faults) = (name_words(), vec![]);
        let all = LEVELS.iter().map(|(e, _)| {
            let mut out = vec![];
            for g in read_json(&data_dir().join(format!("ObjectCatalogue/LOD-L{}.json", 21 - e)))["groups"].as_array().unwrap() {
                let name = g["formula"].as_str().unwrap();
                let Some(formula) = FORMULAS.iter().position(|f| f.0 == name) else { continue };
                let specs: Vec<&Spec> = FORMULAS[formula].1.iter().collect();
                let set = numbers(&g["set"]);
                let base = g["set"]["weight"].as_f64().unwrap_or(1.0);
                let needs: Vec<Vec<String>> = g["needs"].as_str().unwrap_or("").split(',').map(|p| p.split(" or ").map(|w| w.trim().to_string()).collect::<Vec<_>>()).filter(|p| !p[0].is_empty()).collect();
                for (item, own) in g["items"].as_object().unwrap() {
                    out.push(Kind {
                        item: item.as_str().into(), hash: text_hash(item), weight: own["weight"].as_f64().unwrap_or(base), formula, needs: needs.clone(),
                        plan: plan(item, name, &specs, &[], &set, &words, &numbers(own), &mut faults),
                    });
                }
            }
            out
        }).collect();
        assert!(faults.is_empty(), "{faults:?}");
        Kinds(all)
    }
}

/// How the stars of a level see the gas of the disc: 1 in the middle of an arm. And more of it near the core.
fn thick(g: &Galaxy, ly: DVec3) -> (f64, f64, f64) {
    let r = ly.x.hypot(ly.y);
    // most of it is in a layer: some dozens of light years thick at the edge, and 320 near the core. One in five is in a
    // thick, thin layer over and under it, so there is something to see out of the disc too.
    let high = 70.0 + 250.0 * exp(-r / 14_000.0);
    let bell = |h: f64| exp(-(ly.z / h) * (ly.z / h));
    let flat = bell(high) + 0.05 * bell(5.0 * high);
    if flat < 0.002 || r > 50_000.0 || r < 80.0 {
        return (0.0, 0.0, 0.0);
    }
    let arm = g.arms(ly);
    // Near the core the gas is dense (the central molecular zone, some hundreds of light years), and the arms end in
    // the bar. Very near the black hole its wind and light clear the gas, except the ring (`core_clouds`).
    let more = flat * CORE_MORE * exp(-r / 3000.0) * ss(80.0, 300.0, r as f32) as f64;
    // a map: the clouds are where the picture has colour or dark lanes
    let colour = g.map().map_or(1.0, |m| { let [_, young, dust, pink] = m.at(ly.x, ly.y); 0.3 + 1.6 * (young + pink) + 1.1 * dust });
    (if r < 150.0 { 0.0 } else { flat * (0.12 + 0.88 * arm * arm) * colour }, arm, more)
}

/// The axis of the black hole: its disc is round it, and its jet goes along it. It leans 16 degrees from the axis of the
/// galaxy: the spin of a hole comes from what fell in, and it need not be that of the disc of the galaxy.
pub fn hole_pole() -> DVec3 {
    DVec3::new(0.25, 0.12, 0.96).normalize()
}

/// Near the core the speed round it is less than 200 km/s: at this distance in light years it is 140
pub const CORE_SOFT: f64 = 300.0;
/// The most that one layer turns more than another, in radians
pub const MOST_WOUND: f64 = 2.2;
/// The most that a cloud is drawn out, in its own widths
const MOST_SLIDE: f64 = 4.0;
/// Gas that the tide draws out also sinks to the disc: its height is less by 1 + FLATTEN for each radian it turned
pub const FLATTEN: f64 = 0.6;

/// How flat things lie in the disc, at light years from the core: 0 near the core, 1 far out
pub fn calm(r: f32) -> f32 {
    ss(2000.0, 24_000.0, r)
}

impl Galaxy {
    /// Clouds that the cells of one level make (`LEVELS`), not farther than `reach` metres, and the stars in them
    pub fn gas_near(&self, level: usize, spot: &Spot, reach: f64) -> (Vec<Gas>, Vec<Spark>) {
        // small things belong in large clouds: look at those first
        let mut parents = vec![];
        for up in if level >= 3 { 1..3 } else { 0..0 } {
            parents.extend(self.gas(up, spot, reach + 1.5 * 10f64.powi(LEVELS[up].0 as i32), &[], false).0);
        }
        self.gas(level, spot, reach, &parents, true)
    }

    fn gas(&self, level: usize, spot: &Spot, reach: f64, parents: &[Gas], stars: bool) -> (Vec<Gas>, Vec<Spark>) {
        let (e, mean) = LEVELS[level];
        let size = 10f64.powi(e as i32);
        let (c, n) = (spot.cell_of(e), (reach / size).ceil() as i64);
        let (mut out, mut sparks) = (vec![], vec![]);
        // the stars of the bright bands, for `sculpt`: many clouds share their cells
        let mut near_suns = HashMap::new();
        // Two sets of cells: the second has the more clouds near the core. So the first set is the same as before it.
        let far = (spot.ly().truncate().length() - reach / LIGHT_YEAR).max(0.0);
        let sets = [("gas", mean * if level >= 3 { NESTED } else { 1.0 }, false), ("gas near the core", mean * CORE_MORE, true)];
        for (tag, most, near) in sets {
            if near && far > 20_000.0 {
                continue;
            }
            for z in -n..=n {
                for y in -n..=n {
                    for x in -n..=n {
                        let s = cell_seed(0, e as u64, [c[0] + x, c[1] + y, c[2] + z], tag);
                        let u = u01(s);
                        if u < exp(-most) {
                            continue;                   // empty: nearly all cells
                        }
                        let middle = Spot::of_cell(e, [c[0] + x, c[1] + y, c[2] + z]);
                        for k in 0..poisson(most, u, 4) as u64 {
                            let me = seed(&[s, k]);
                            let lot = |t: &str| u01(seed(&[me, text_hash(t)]));
                            let at = middle.plus((DVec3::new(lot("x"), lot("y"), lot("z")) - 0.5) * size);
                            if at.minus(spot).length() > reach {
                                continue;
                            }
                            let (dense, arm, more) = thick(self, at.ly());
                            let inside = parents.iter().any(|p| matches!(p.form, Form::Nebula(_)) && p.holds(at.minus(&p.spot)));
                            if lot("keep") * most > mean * if near { more } else if inside { NESTED } else { dense } {
                                continue;
                            }
                            let ok = |w: &str| match w { "arm" => arm > 0.4, "nebula" | "young star" => inside, "not star" | "deep space" => true, "core" | "magnetic field" | "halo" => false, w => !w.starts_with("life") && !w.starts_with("tech") };
                            let kinds = self.gas_kinds().0[level].iter().filter(|k| k.needs.iter().all(|any| any.iter().any(|w| ok(w))));
                            let Some(kind) = kinds.min_by(|a, b| crate::seed::lot(me, a.hash, a.weight).total_cmp(&crate::seed::lot(me, b.hash, b.weight))) else { continue };
                            // in space each object is a world of its own
                            let v = resolve(&[FORMULAS[kind.formula].1], &kind.plan, me, me);
                            if kind.formula == 2 {
                                if stars && at.minus(spot).length() < STARS * size {
                                    Cluster::read(&v).stars(me, &at, size, &mut sparks);
                                }
                                continue;
                            }
                            let Some(mut g) = Gas::new(kind, &v, me, at, size, level).map(Gas::torn) else { continue };
                            // Its own stars also shape it, so they are made also when they are too far to show: else the
                            // shape would change with the place of the eye. (The parents are read only to know where the
                            // small clouds go.)
                            let mut own = vec![];
                            if stars {
                                g.stars(&mut own);
                                self.sculpt(&mut g, &own, &mut near_suns);
                            }
                            if stars && at.minus(spot).length() < STARS * size {
                                sparks.extend(own);
                            }
                            out.push(g);
                        }
                    }
                }
            }
        }
        (out, sparks)
    }

    /// The ring of gas at the core, and the jet of the black hole. The jet goes out along the pole of the hole.
    pub fn core_clouds(&self) -> Vec<Gas> {
        let ring = Gas {
            item: "gas of the core".into(), form: Form::Core, radius: 26.0 * LIGHT_YEAR,
            colours: [oklch(0.80, 0.07, 0.19), oklch(0.80, 0.07, 0.19), oklch(0.50, 0.085, 0.09)], noise: vec3(0.3, 0.6, 0.1), ..Gas::plain(text_hash("core gas"), Spot::CORE)
        };
        let me = text_hash("core jet");
        let jet = self.gas_kinds().0[0].iter().find(|k| &*k.item == "jet of the core, first thousand light years").and_then(|k| {
            Gas::new(k, &resolve(&[FORMULAS[k.formula].1], &k.plan, me, me), me, Spot::CORE, 10f64.powi(LEVELS[0].0 as i32), 0)
        }).map(|mut g| {
            // it starts at the hole itself
            if let Form::Jet(f) = &mut g.form {
                f.base = (3.0 * self.hole() / g.radius) as f32;
            }
            Gas { turn: Mat3::from_quat(glam::Quat::from_rotation_arc(hole_pole().as_vec3(), Vec3::Z)), power: 3.0 * g.power, made: f64::INFINITY, shines: true, ..g }
        });
        [ring].into_iter().chain(jet).collect()
    }
}

impl Galaxy {
    /// The hot stars near a nebula: each blew a hollow in it, and lights the rim of the hollow. Their places come
    /// before the gas (section 5: a parent wins), so this only reads them. Only the two bright bands: a dwarf has not
    /// the light. `cache`: their cells, for all clouds of one call.
    /// `own`: the stars of the cloud itself, which were born in it.
    fn sculpt(&self, g: &mut Gas, own: &[Spark], cache: &mut HashMap<(usize, [i64; 3]), Vec<Sun>>) {
        let Form::Nebula(f) = &g.form else { return };
        let ly = g.radius / LIGHT_YEAR;
        if ly > 400.0 {
            return;                                     // a star does nothing to the shape of a giant
        }
        let far = g.radius * (g.limit.max_element() * g.long.0.max(1.0)) as f64 + 60.0 * LIGHT_YEAR;
        let mut found: Vec<(f64, Vec4, f32)> = vec![];
        // The hollow grows as the cube root of the light that breaks atoms. A bright star stands for a group: the hot
        // stars round it that are too weak to count help it, so 2.5 times one star. A large cloud is thinner, and the
        // light goes farther in it. A bright O star: some 40 ly. Not more than a part of the cloud.
        let mut add = |spot: &Spot, bright: f64, heat: f64| {
            // only a hot star makes the gas shine: its light breaks the atoms
            let hot = ss(9000.0, 30_000.0, heat as f32);
            if hot <= 0.0 {
                return;
            }
            let hollow = (2.5 * 0.35 * (bright * (hot * hot) as f64).cbrt() * (ly / 30.0).powf(0.3).clamp(0.6, 2.0)).min(0.35 * ly);
            let p = g.own(spot.minus(&g.spot));
            // how much it matters: its hollow, against how far it is from the gas
            let out = (((p / g.limit).length() - 1.0).max(0.0) as f64 * ly).max(hollow);
            // too small to see, or so far from the gas that its light does not come to it
            if hollow < 0.015 * ly || out > 2.5 * hollow {
                return;
            }
            found.push((hollow / out, p.extend((hollow / ly) as f32), 0.5 + 0.5 * hot));
        };
        for s in own {
            add(&s.spot, s.bright, s.heat);
        }
        // the bright blue stars of band 1 are many: only for clouds that are not large
        for band in if ly < 80.0 { 0..2 } else { 0..1 } {
            let e = super::suns::BANDS[band].exponent;
            let size = 10f64.powi(e as i32);
            let (c, n) = (g.spot.cell_of(e), (far / size).ceil() as i64);
            let last = 10i64.pow(21 - e);
            for z in -n..=n {
                for y in -n..=n {
                    for x in -n..=n {
                        let cell = [c[0] + x, c[1] + y, c[2] + z];
                        if !cell.iter().all(|v| (0..last).contains(v)) || Spot::of_cell(e, cell).minus(&g.spot).length() > far + 0.87 * size {
                            continue;
                        }
                        for s in cache.entry((band, cell)).or_insert_with(|| { let mut v = vec![]; self.suns(band, cell, &mut v); v }).iter() {
                            if s.spot.minus(&g.spot).length() < far {
                                add(&s.spot, s.bright, s.heat);
                            }
                        }
                    }
                }
            }
        }
        if found.is_empty() {
            return;
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (k, (_, at, light)) in found.iter().take(SUNS).enumerate() {
            g.suns[k] = *at;
            g.sun_light[k] = *light;
        }
        // A cloud with no star inside is nearly dark. Now a star lights it: it has the power of a lit cloud, and its
        // own weak light stays as it was.
        if f.stars_inside < 0.5 {
            let lines = (f.hydrogen + f.oxygen + f.sulphur).min(1.0);
            let lit = 0.7 * lines.max(0.9 * f.reflection).max(0.3);
            g.own_light = g.power / lit;
            g.power = lit;
        }
    }
}

/// Any colour from parts of others
fn mix(parts: &[(f32, Vec3)]) -> Vec3 {
    let sum: f32 = parts.iter().map(|p| p.0).sum();
    parts.iter().map(|p| p.0 * p.1).sum::<Vec3>() / sum.max(1e-3)
}

impl Gas {
    fn plain(seed: u64, spot: Spot) -> Self {
        let lot = |t: &str| u01(crate::seed::seed(&[seed, text_hash(t)])) as f32;
        Gas {
            seed, spot, item: "".into(), form: Form::Core, radius: 1.0, made: f64::INFINITY, shines: false, tide: 0.0, long: (1.0, 1.0), turn: Mat3::IDENTITY, limit: Vec3::ONE, half: Vec3::ONE, star: Vec3::ZERO, power: 1.0,
            colours: [Vec3::ONE; 3], noise: vec3(lot("n1"), lot("n2"), lot("n3")), bones: Default::default(),
            suns: [Vec4::ZERO; SUNS], sun_light: Vec4::ZERO, own_light: 1.0,
        }
    }

    /// `None`: this item has no gas (a cloud of comets)
    fn new(kind: &Kind, v: &Values, me: u64, spot: Spot, size: f64, level: usize) -> Option<Self> {
        let lot = |t: &str| u01(seed(&[me, text_hash(t)])) as f32;
        let way = |t: &str| ball(lot(&format!("{t}1")) as f64, lot(&format!("{t}2")) as f64).as_vec3();
        // light of the gases, not too strong
        let (oxygen, hydrogen, sulphur) = (oklch(0.80, 0.075, lerp(0.42, 0.52, lot("green"))), oklch(0.62, 0.12, lerp(0.00, 0.07, lot("red"))), oklch(0.58, 0.10, lerp(0.10, 0.17, lot("gold"))));
        let blue = oklch(0.66, 0.085, lerp(0.64, 0.74, lot("blue")));
        // The disc turns and pulls all gas flat. So far out things lie in it, drawn out along its turn; near the core they
        // stand in all directions. Giants are wider than the disc is thick, and always lie in it.
        let ly = spot.ly().as_vec3();
        let r = ly.x.hypot(ly.y);
        let calm = calm(r).max(if level == 0 { 0.8 } else { 0.0 });
        let up = way("pole").lerp(if lot("side") < 0.5 { Vec3::Z } else { -Vec3::Z }, 0.80 * calm).normalize_or(Vec3::Z);
        let along = vec3(-ly.y, ly.x, 0.0) / r.max(1.0) * if lot("way") < 0.5 { 1.0 } else { -1.0 };
        let x = way("long").lerp(along, 0.65 * calm);
        let x = (x - up * x.dot(up)).normalize_or(up.any_orthonormal_vector());
        let long = Mat3::from_cols(x, up.cross(x), up).transpose();
        let pole = long;
        let base = Gas { item: kind.item.clone(), made: MADE * size, ..Self::plain(me, spot) };
        // the light of the lines, for the thin forms
        let lines = |h: f32, o: f32, s: f32, mirror: f32| {
            let h = if h + o + s + mirror < 0.2 { 0.5 } else { h };
            [mix(&[(o, oxygen), (0.3 * h, hydrogen), (mirror, blue)]), mix(&[(0.4 * o, oxygen), (h, hydrogen), (0.4 * s, sulphur), (mirror, blue)]), mix(&[(0.5 * h, hydrogen), (s, sulphur), (0.6 * mirror, blue), (0.05, sulphur)])]
        };
        Some(match FORMULAS[kind.formula].0 {
            "NEBULA" => {
                let mut f = Nebula::read(v);
                if f.stars_inside > 0.5 && f.hydrogen + f.oxygen + f.sulphur + f.reflection < 0.3 {
                    f.hydrogen = 0.6;
                }
                // a large cloud is thinner
                f.dust *= (60.0 * LIGHT_YEAR / (f.size as f64 * size)).powf(0.4).min(1.0) as f32;
                let bones = f.skeleton(me);
                // its width is that of a bone near the middle, and there is its star
                let home = bones[(lot("home") * 3.0) as usize];
                let half = vec3(1.0, home.wide_a, home.wide_a * f.squash);
                let far = |axis: usize| bones.iter().map(|b| (b.a[axis].abs() + 2.0 * b.wide_a).max(b.b[axis].abs() + 2.0 * b.wide_b)).fold(0.0, f32::max);
                let limit = (vec3(far(0), far(1), far(2) * f.squash) + Vec3::splat(0.12 * f.warp + 0.05)).min(Vec3::ONE);
                let lit = f.stars_inside > 0.5;
                let star = if lit { home.a * vec3(1.0, 1.0, f.squash) + way("star") * vec3(half.y, half.y, half.z) * (0.8 * f.star_off) } else { way("star") * 1.25 };
                let lines = f.hydrogen + f.oxygen + f.sulphur;
                // a mirror cloud has the colour of its star
                let mirror = Vec3::lerp(oklch(0.72, 0.06, 0.17), blue, ss(8000.0, 16_000.0, f.star_heat));
                let hot = ss(12_000.0, 40_000.0, f.star_heat);
                let colours = [
                    mix(&[(f.oxygen * (0.4 + 1.2 * hot), oxygen), (0.7 * f.hydrogen, hydrogen), (0.3 * f.sulphur, sulphur), (f.reflection, mirror)]),
                    mix(&[(0.4 * f.oxygen, oxygen), (f.hydrogen, hydrogen), (0.5 * f.sulphur, sulphur), (f.reflection, mirror)]),
                    mix(&[(0.5 * f.hydrogen, hydrogen * 0.8), (f.sulphur, sulphur), (f.reflection, mirror * 0.8), (0.05, sulphur)]),
                ];
                let shine = (lines.min(1.0) * if lit { 1.0 } else { 0.2 }).max(0.9 * f.reflection * if lit { 1.0 } else { 0.35 });
            // a dark cloud has nearly no light: you see it only where it hides something
            let shine = 0.7 * shine.max(if lit { 0.03 } else { 0.004 });
                let power = shine * if lit { 0.75 + 0.16 * f.stars_inside.ln() } else { 1.0 };
                Gas { form: Form::Nebula(f), radius: 0.5 * f.size as f64 * size, turn: long, limit, half, star, power, colours, bones, ..base }
            }
            "SHELL" => {
                let mut f = Shell::read(v);
                let old = (f.age / 10.0).ln() / 100_000f32.ln();
                if f.oxygen + f.nitrogen < 0.2 {
                    f.oxygen = 0.9 * (1.0 - ss(0.35, 0.95, old + 0.4 * (lot("gas") - 0.5)));
                }
                // side lobes and a broken side go out in any direction: then the box is all of it
                // the farthest point of a side lobe (a bubble on its axis, and a second one round the corner if it is bent), as
                // `shell` in space_glow.gdshader, for the radius of the shell 1
                let l = 1.2 * f.side_lobe_size;
                let lobe = if f.side_lobes > 0.5 { ((0.5 + 0.6 * l) * if f.lobe_bend > 0.05 { 1.6 } else { 1.0 } + 0.45 * l.sqrt()) * (1.0 + 0.5 * f.bipolar) } else { 0.0 };
                let side = (lobe - 1.0).max(0.0) + 1.5 * f.blowout;
                let longest = (1.0 + f.bipolar).max(1.0 + side);
                let half = Vec3::splat(0.78 / longest);
                // the lobes go along the poles
                let wide = (0..=16).map(|k| { let c = k as f32 / 16.0; f.lobes(c) * (1.0 - c * c).sqrt() }).fold(0.0, f32::max) * half.x + 0.22;
                // the dents need room
                let limit = if side > 0.0 { Vec3::ONE } else { vec3(wide + 0.35 * f.rough, wide / f.oval + 0.35 * f.rough, 1.0).min(Vec3::ONE) };
                let hydrogen = hydrogen.lerp(oklch(0.60, 0.07, 0.08), 0.6);
                let pick = |a: f32, x: Vec3| mix(&[(a, x), (0.5, hydrogen)]);
                let dust = |c: Vec3| c.lerp(oklch(0.60, 0.05, 0.13), 0.35 * f.dust);
                let colours = [pick(2.0 * f.oxygen + 0.1, oxygen), hydrogen.lerp(oxygen, 0.35 * f.oxygen), pick(1.5 * f.nitrogen + 0.1, oklch(0.56, 0.13, lerp(0.04, 0.10, lot("rim"))))].map(dust);
                let faint = (40.0 * LIGHT_YEAR / (f.radius as f64 * size)).powf(0.35).min(1.0) as f32;
                // it leans `tilt` from the axis of the disc
                let pole = { let (a, t) = (TAU * lot("turn"), f.tilt.to_radians() * (1.0 - 0.85 * calm)); vec3(t.sin() * a.cos(), t.sin() * a.sin(), t.cos()) };
                let turn = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Z, pole)).transpose();
                Gas { form: Form::Shell(f), radius: 0.5 * f.radius as f64 * size, turn, limit, half, star: way("weak"), power: lerp(1.5, 0.6, old) * faint, colours, ..base }
            }
            "JET" => {
                let mut f = Jet::read(v);
                // from the source to one end
                f.base = f.base.max(0.002);
                let wide = (f.base + f.open).max(0.6 * f.head_size) + f.wobble + 0.5 * f.bend;
                let hot = heat_colour((f.heat as f64).clamp(2500.0, 60_000.0)).lerp(blue, ss(1e4, 1e6, f.heat));
                // the jet of a young star is cool gas that shines where it hits itself
                let cool = 1.0 - ss(3e4, 3e5, f.heat);
                let colours = [hot.lerp(oxygen, 0.4 * cool), hot.lerp(hydrogen, 0.75 * cool), hydrogen.lerp(sulphur, 0.4).lerp(blue, 0.6 * (1.0 - cool))];
                Gas { form: Form::Jet(f), radius: 0.5 * f.length as f64 * size, turn: pole, limit: vec3(wide * 1.1 + 0.05, wide * 1.1 + 0.05, 1.0).min(Vec3::ONE), power: 1.3, colours, ..base }
            }
            "SHEET" => {
                let mut f = Sheet::read(v);
                // a stack of many sheets is not deeper than 6 gaps
                f.layer_gap *= (6.0 / (f.layers - 1.0).max(1.0)).min(1.0);
                let most = f.high.max(1.0);
                let half = vec3(1.0, f.high, 1.0) / most;
                let deep = 0.5 * f.fold + f.wave_high + 0.35 * f.curve.abs() + 0.5 * f.roll_size * (f.rolls > 0.5) as i32 as f32 + f.layer_gap * (f.layers - 1.0) * 0.6;
                let limit = vec3(half.x, half.y, deep + 0.15) + Vec3::splat(0.05);
                let mut colours = lines(f.hydrogen, f.oxygen, f.sulphur, f.reflection);
                // each layer has its own colour; twisted sheets are deeper
                let limit = limit + vec3(0.0, 0.0, f.twist * half.y);
                colours[2] = colours[2].lerp(oklch(0.66, 0.09, f.hue + f.hue_step), (2.0 * f.hue_step).min(0.6));
                Gas { form: Form::Sheet(f), radius: 0.5 * (f.length * most) as f64 * size * 1.15, turn: long, limit: limit.min(Vec3::ONE), half: half / 1.15, power: 1.0, colours, ..base }
            }
            "THREAD" => {
                let mut f = Thread::read(v);
                f.length = f.length.max(0.25);
                let row = f.threads.min(THREADS as f32) - 1.0;
                // they lie side by side; many of them are nearer together
                f.gap = f.gap.min(0.9 / row.max(1.0));
                let wide = 0.5 * row * f.gap * (1.0 + f.fan) + 0.30 * f.bend + 0.25 * f.branch + 0.1 + 3.0 * f.thin;
                let deep = 0.30 * f.bend + 0.7 * f.arch + 0.1 + 3.0 * f.thin + if f.twist > 0.0 || f.braid > 0.0 { wide } else { 0.0 };
                let own = oklch(0.70, 0.09, f.hue);
                let tone = [own.lerp(blue, 0.4), own, own.lerp(hydrogen, 0.5)];
                let fast = f.radio.max(f.glow * 0.6);
                let colours = tone.map(|c| hydrogen.lerp(c, 0.35 + 0.5 * fast));
                Gas { form: Form::Thread(f), radius: 0.5 * f.length as f64 * size, turn: long, limit: vec3(1.0, wide.max(if f.twist > 0.0 { deep } else { 0.0 }), deep).min(Vec3::ONE), power: 0.9, colours, ..base }
            }
            "WAKE" => {
                let mut f = Wake::read(v);
                if level > 2 {
                    f.new_stars = 0.0;              // a tail of a few light years has not the gas for a star
                }
                let bow = f.body * f.stand_off;
                let radius = 0.5 * (f.length + 2.2 * bow);
                (f.body, f.length) = (f.body / radius, f.length / radius);
                let front = 1.0 - 1.1 * f.body * f.stand_off;
                let wide = (f.body * (1.0 + f.open)).max(2.6 * f.body * f.stand_off * f.bow_gain.min(1.0)) + 0.5 * f.sway + 0.35 * f.drift + 0.05;
                let ion = oklch(0.70, 0.09, f.front_hue);
                let colours = [hydrogen.lerp(ion, 0.55), oklch(0.68, 0.085, f.tail_hue).lerp(blue, 0.3), oklch(0.58, 0.085, f.tail_hue)];
                Gas { form: Form::Wake(f), radius: radius as f64 * size, turn: long, limit: vec3(1.0, wide, wide).min(Vec3::ONE), star: vec3(front, 0.0, 0.0), power: 1.1, colours, ..base }
            }
            "DISC" => {
                let mut f = Disc::read(v);
                if f.gas < 0.05 {
                    return None;
                }
                f.thick = f.thick.max(0.01);
                let colours = [heat_colour((f.heat_inner as f64).clamp(2500.0, 12_000.0)), hydrogen.lerp(sulphur, 0.5), oklch(0.45, 0.06, 0.09)];
                let limit = vec3(1.0, 1.0, 2.2 * f.thick + 0.4 * f.warp + 0.02).min(Vec3::ONE);
                Gas { form: Form::Disc(f), radius: 0.5 * f.outer as f64 * size, turn: pole, limit, colours, ..base }
            }
            _ => return None,
        })
    }

    /// How far the thin gas goes out of `limit`, in radii
    pub fn reach(&self) -> f32 {
        match &self.form {
            Form::Nebula(f) => 1.0 + 3.5 * f.fade,
            Form::Shell(_) => 2.0,
            Form::Core => 0.4,
            _ => 1.2,
        }
    }

    /// A point in metres from the middle, in radii along the sides of the cloud
    fn own(&self, d: DVec3) -> Vec3 {
        self.turn * (self.unwound(d) / self.radius).as_vec3()
    }

    /// How far the layer at `r` light years from the core turned more than the middle of the cloud. The arms of the
    /// galaxy open to the same side.
    fn wound(&self, r: f64) -> f64 {
        let turn = |r: f64| self.tide as f64 / (r * (r + CORE_SOFT)).max(1.0).sqrt();
        let c = self.spot.ly();
        // so much at most: older parts are mixed with all the rest
        MOST_WOUND * libm::tanh((turn(c.x.hypot(c.y)) - turn(r)) / MOST_WOUND)
    }
    /// Metres from the middle: where this piece of gas would be with no tide
    fn unwound(&self, d: DVec3) -> DVec3 {
        self.wind(d, -1.0)
    }
    fn wind(&self, d: DVec3, way: f64) -> DVec3 {
        if self.tide == 0.0 {
            return d;
        }
        let (c, d) = (self.spot.ly(), d / LIGHT_YEAR);
        let at = c + d;
        let a = self.wound(at.x.hypot(at.y));
        let (s, k) = (way * a).sin_cos();
        let z = d.z * (1.0 + FLATTEN * a.abs()).powf(-way);
        DVec3::new(k * at.x - s * at.y - c.x, s * at.x + k * at.y - c.y, z) * LIGHT_YEAR
    }
    /// The tide of the core on it. A dense cloud holds together by its own gravity, and a small one is dense.
    fn torn(mut self) -> Self {
        let (age, dust) = match &self.form {
            Form::Nebula(f) => (f.tide_age, f.dust),
            Form::Sheet(f) => (f.tide_age, 0.0),
            Form::Thread(f) => (f.tide_age, 0.0),
            Form::Wake(f) => (f.tide_age, 0.0),
            Form::Shell(f) => (f.age / 1e6, 0.0),
            // new, or held by a star
            Form::Jet(_) | Form::Disc(_) | Form::Core => return self,
        };
        let c = self.spot.ly();
        let r = c.x.hypot(c.y).max(1.0);
        // turns of a layer in radians a year, at 200 km/s; the density (kg/m³) that the tide can just pull apart
        let speed = 6.67e-4 / (r * (r + CORE_SOFT)).sqrt();
        let per_second = speed / 3.156e7;
        let limit = 0.24 * per_second * per_second / 6.674e-11;
        // clouds of 100 light years have 80 atoms in a cm³, and larger ones less
        let own = 3.1e-19 * (50.0 * LIGHT_YEAR / self.radius) * (0.6 + 0.3 * dust as f64);
        let loose = 1.0 / (1.0 + own / limit);
        self.tide = (6.67e-4 * 1e6 * age as f64 * loose) as f32;
        // the shear: how far the sides slide along the orbit, for each width between them
        let across = (self.radius / LIGHT_YEAR).min(0.5 * r);
        let slide = |g: &Self| (g.wound(r + across) - g.wound(r - across)) * r / (2.0 * across);
        let much = slide(&self);
        if much < 0.25 {
            // nothing to see: the graphics card has less work
            self.tide = 0.0;
            return self;
        }
        // what is drawn out more than this is too thin to see
        self.tide *= (MOST_SLIDE / much).min(1.0) as f32;
        self.long = (0.0, 0.0);
        for k in 0..120 {
            let way = ball((k as f64 + 0.5) / 120.0, k as f64 * 0.618_034).as_vec3() * self.limit * if k % 3 == 0 { 0.6 } else { 1.0 };
            let p = self.wind((self.turn.transpose() * way).as_dvec3() * self.radius, 1.0) / self.radius;
            self.long = (self.long.0.max(p.x.hypot(p.y) as f32), self.long.1.max(p.z.abs() as f32));
        }
        self.long = (1.05 * self.long.0 + 0.05, 1.05 * self.long.1 + 0.05);
        self
    }
    /// 0 to 1: how deep a ray goes into the body of the cloud. `middle`: from the eye to the middle, `way`: of length 1.
    /// For the mouse: on a giant or a cloud that the core drew out, the name can be far from the gas under the mouse.
    pub fn under(&self, middle: DVec3, way: DVec3) -> f32 {
        let reach = self.radius * self.limit.max_element() as f64 * self.long.0.max(1.0) as f64 * 1.1;
        let mid = middle.dot(way);
        let half = reach * reach - (middle - way * mid).length_squared();
        if half <= 0.0 {
            return 0.0;
        }
        let (half, mut best) = (half.sqrt(), 0.0f32);
        let (t0, t1) = ((mid - half).max(0.0), mid + half);
        for k in 0..48 {
            let p = self.own(way * (t0 + (t1 - t0) * (k as f64 + 0.5) / 48.0) - middle);
            let mut inside = 1.0 - (p / self.limit).length();
            if inside > best && matches!(self.form, Form::Nebula(_)) {
                inside = inside.min(0.3 * ss(-0.5, 0.0, self.shape(p)));
            }
            best = best.max(inside);
        }
        ss(0.0, 0.25, best)
    }
    /// Places in its gas, in metres from the middle, where its name can be when the middle is out of the window.
    /// And how far each is from the star that lights it, in radii: near it the gas is bright.
    pub fn parts(&self) -> Vec<(DVec3, f64)> {
        let h = self.half;
        let line = |axis: Vec3| [-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75].map(|k| axis * k).to_vec();
        let own: Vec<Vec3> = match &self.form {
            // along its bones, where there is gas
            Form::Nebula(f) => self.bones.iter().flat_map(|b| [0.0, 0.33, 0.67, 1.0].map(|k| b.a.lerp(b.b, k) * vec3(1.0, 1.0, f.squash))).filter(|p| self.shape(*p) > 0.0).collect(),
            Form::Sheet(_) => [-0.6, -0.3, 0.0, 0.3, 0.6].iter().flat_map(|x| [-0.5, 0.0, 0.5].map(|y| vec3(x * h.x, y * h.y, 0.0))).collect(),
            Form::Shell(_) => Vec3::AXES.iter().flat_map(|a| [*a * h, -*a * h]).collect(),
            Form::Thread(_) | Form::Wake(_) => line(Vec3::X),
            Form::Jet(_) => line(Vec3::Z),
            Form::Disc(_) | Form::Core => vec![Vec3::ZERO],
        };
        let lights: Vec<Vec3> = std::iter::once(self.star).chain(self.suns.iter().filter(|s| s.w > 0.0).map(|s| s.truncate())).collect();
        own.into_iter().map(|p| {
            let dark = if let Form::Nebula(_) = self.form { lights.iter().map(|s| s.distance(p)).fold(f32::MAX, f32::min) } else { 0.0 };
            (self.wind((self.turn.transpose() * p).as_dvec3() * self.radius, 1.0), dark as f64)
        }).collect()
    }
    fn holds(&self, d: DVec3) -> bool {
        self.unwound(d).length() < self.radius && self.shape(self.own(d)) > -0.2
    }

    /// `NEBULA`: more than 0 in the gas, and the skin is from 0 to `skin`. `p` in radii. The same lines are in
    /// space_glow.gdshader.
    pub fn shape(&self, p: Vec3) -> f32 {
        let Form::Nebula(f) = &self.form else { return -1.0 };
        let (m, s) = (Mist::get(), self.noise);
        let (a, b) = (m.at(p * 0.17 + s), m.at(p * 0.17 - vec3(s.z, s.x, s.y)));
        let (c, d) = (m.at(p * 0.5 + vec3(s.y, s.z, s.x)), m.at(p * 0.5 - s));
        let mut u = p + (1.0 - ss(0.8, 1.1, (p / self.limit).length())) * f.warp * (0.36 * (vec3(a.0, a.1, b.0) - 0.5) + 0.18 * (vec3(c.0, c.1, d.1) - 0.5));
        u.z /= f.squash;
        let mut body = -9.0f32;
        for b in &self.bones {
            let (v, way) = (u - b.a, b.b - b.a);
            let h = (v.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let one = 1.0 - (v - way * h).length() / lerp(b.wide_a, b.wide_b, h);
            // smooth: two bones that touch become one body
            let k = (0.4 - (body - one).abs()).max(0.0);
            body = body.max(one) + k * k / 1.6;
        }
        if body < -1.6 {
            return -1.0;
        }
        // drawn out along the wind
        let wind = vec3(0.86, 0.38, 0.34);
        let q = (p - wind * p.dot(wind) * 0.85 * f.comb) * f.grain * 0.2 + s;
        let (n, o) = (m.at(q), m.at(q * 2.03 + 0.31));
        let soft = 2.0 * (n.0 + 0.5 * o.1 + 0.25 * m.at(q * 4.1 + 0.73).0) / 1.75 - 1.0;
        let (one, two) = (1.0 - (2.0 * n.1 - 1.0).abs(), 1.0 - (2.0 * o.0 - 1.0).abs());
        let lumps = lerp(soft, 2.6 * one * one * (0.35 + 0.65 * two) - 0.95, f.fold);
        let hollow = (p - self.star).length() / (2.0 * f.hole * self.half.y);
        1.1 * body.min(0.6) + (0.3 + 0.8 * f.rough) * lumps - f.cavity * (-hollow * hollow).exp() - self.hollows(p)
    }
    /// How much the hollows of the hot stars near it take away, at `p` in radii. As `hollows` in space_glow.gdshader.
    pub fn hollows(&self, p: Vec3) -> f32 {
        self.suns.iter().filter(|s| s.w > 0.0).map(|s| { let d = (p - s.truncate()).length() / s.w; 1.8 * (-d * d).exp() }).sum()
    }

    /// `NEBULA`: the way of the nearest bone at `p` (radii), as `body_way` in space_glow.gdshader, and turned to the wind
    fn lay(&self, p: Vec3) -> Vec3 {
        let Form::Nebula(f) = &self.form else { return Vec3::X };
        let (m, s) = (Mist::get(), self.noise);
        let (a, b) = (m.at(p * 0.17 + s), m.at(p * 0.17 - vec3(s.z, s.x, s.y)));
        let (c, d) = (m.at(p * 0.5 + vec3(s.y, s.z, s.x)), m.at(p * 0.5 - s));
        let mut u = p + (1.0 - ss(0.8, 1.1, (p / self.limit).length())) * f.warp * (0.36 * (vec3(a.0, a.1, b.0) - 0.5) + 0.18 * (vec3(c.0, c.1, d.1) - 0.5));
        u.z /= f.squash;
        let (mut best, mut lay) = (-9.0f32, Vec3::X);
        for b in &self.bones {
            let (v, way) = (u - b.a, b.b - b.a);
            let h = (v.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let one = 1.0 - (v - way * h).length() / lerp(b.wide_a, b.wide_b, h);
            if one > best {
                (best, lay) = (one, way);
            }
        }
        let lay = (lay * vec3(1.0, 1.0, f.squash) + 1e-6).normalize();
        let wind = vec3(0.86, 0.38, 0.34);
        lay.lerp(wind * (lay.dot(wind) + 1e-6).signum(), 0.6 * f.comb).normalize()
    }

    /// `NEBULA`: the fine detail, as `fine` in space_glow.gdshader, with no end at the size of a pixel (`octaves` of it).
    /// Also the odd cells that it goes through: (octave, kind of `odd_form`, how much).
    pub fn fine(&self, p: Vec3, octaves: usize, odd_cells: &mut Vec<(usize, u32, f32)>) -> f32 {
        let Form::Nebula(f) = &self.form else { return 0.0 };
        const TURN: Mat3 = Mat3::from_cols(vec3(0.47992, 0.79361, -0.37398), vec3(-0.66651, 0.60701, 0.43279), vec3(0.57048, 0.04155, 0.82026));
        let (m, s, mut lay) = (Mist::get(), self.noise, self.lay(p));
        let g = 3f32.powf(-f.fine_h);
        let (mut amp, mut lam, mut sum, mut turn) = (0.55 * (0.3 + 0.8 * f.rough), 0.09f32, 0.0, TURN);
        let me = s.x.to_bits() ^ s.y.to_bits().wrapping_mul(747_796_405);
        for k in 0..octaves.min(9) {
            let (mut q, off) = (p / lam, s * (4 * k + 3) as f32);
            let cell = (turn * q + off) / 3.0;
            q -= lay * q.dot(lay) * (1.0 - 1.0 / f.fine_long);
            q = turn * q + off;
            let n = m.at(q * 0.25);
            let r = 1.0 - (2.0 * n.0 - 1.0).abs();
            let mut v = lerp(1.5 * (2.0 * n.0 - 1.0), 2.6 * r * r - 1.0, f.fine_ridge);
            let at = cell.floor().as_ivec3();
            let h = pcg3([at.x as u32, at.y as u32, at.z as u32], [me, (k as u32).wrapping_mul(2_891_336_453), me >> 7]);
            let mut strong = 1.0;
            if (h[0] as f64 / 4_294_967_296.0) < f.oddity as f64 {
                let c = cell - cell.floor() - 0.5;
                let w = ss(0.5, 0.3, c.length());
                v = lerp(v, odd_form(c, h[1] % 6, h[2]), w);
                strong = lerp(1.0, 1.0 / g, w);
                odd_cells.push((k, h[1] % 6, w));
            }
            sum += amp * strong * v;
            lay = (lay + f.fine_curl * 2.4 * (vec3(n.0, n.1, 1.0 - n.0) - 0.5)).normalize();
            amp *= g;
            lam /= 3.0;
            turn = TURN * turn;
        }
        sum
    }

    /// The stars that light it, and the new ones in its skin
    fn stars(&self, out: &mut Vec<Spark>) {
        let mut r = Rng::new(self.seed, 7);
        let mut u = || u01(r.next());
        let mut put = |p: Vec3, bright: f64, heat: f64| out.push(Spark { spot: self.spot.plus(self.wind((self.turn.transpose() * p).as_dvec3() * self.radius, 1.0)), bright, heat });
        match &self.form {
            Form::Nebula(f) => {
                let wide = 0.6 * f.hole * self.half.y;
                for k in 0..f.stars_inside as usize {
                    let far = if k == 0 { 0.0 } else { wide * pow(u(), 0.8) as f32 * 1.6 };
                    put(self.star + ball(u(), u()).as_vec3() * far, pow(10.0, 1.6 + 2.4 * u() * u()), f.star_heat as f64 * (0.55 + 0.45 * u()));
                }
                // walk from the outside to the middle, and stop where the gas begins
                for _ in 0..f.new_stars as usize {
                    let to = ball(u(), u()).as_vec3();
                    let start = 0.95 / (to / self.limit).length();
                    let hit = (0..12).map(|k| to * start * (1.0 - k as f32 / 12.0)).find(|p| (0.0..f.skin + 0.2).contains(&self.shape(*p)));
                    if let Some(p) = hit {
                        put(p, pow(10.0, 0.8 + 1.8 * u()), 4000.0 + 9000.0 * u());
                    }
                }
            }
            Form::Shell(f) if f.centre_star > 0.3 => put(Vec3::ZERO, 120.0, 45_000.0),
            Form::Jet(_) | Form::Disc(_) => put(Vec3::ZERO, 40.0, 5000.0),
            Form::Wake(f) => {
                if f.bow_gain > 0.0 || f.core_light > 0.0 {
                    put(self.star, 200.0 * (1.0 + f.core_light as f64), 22_000.0);
                }
                // young near the front
                for _ in 0..(f.new_stars * 0.4) as usize {
                    let s = pow(u(), 1.6) as f32;
                    let wide = f.body * (1.0 + f.open * s.powf(0.6)).max(0.05 * s) * 0.8;
                    let side = (ball(u(), u()) * pow(u(), 0.4)).as_vec3() * wide * 1.6;
                    put(vec3(self.star.x - s * f.length * 0.8, side.y, side.z), pow(10.0, 0.4 + 2.0 * u() * u()), lerp(22_000.0, 5000.0, s) as f64);
                }
            }
            _ => {}
        }
    }
}

/// So many threads of a `THREAD` are drawn
pub const THREADS: usize = 12;

impl Nebula {
    /// Limbs that walk from the middle: straight, bent, forked, or arms that swirl. In radii, before `squash`.
    fn skeleton(&self, me: u64) -> [Bone; BONES] {
        let mut r = Rng::new(me, 11);
        let mut u = || u01(r.next()) as f32;
        let limbs = (self.limbs as usize).clamp(1, 5);
        let bend = (1.7 * self.curve * if u() < 0.5 { 1.0 } else { -1.0 }) + self.swirl * TAU;
        let wide = if limbs == 1 { 0.42 / self.long } else { 0.27 / self.long.powf(0.6) };
        let mut out: Vec<Bone> = vec![];
        for k in 0..limbs {
            let steps = BONES / limbs + (k < BONES % limbs) as usize;
            // arms that swirl are even; others start where they like
            let even = TAU * k as f32 / limbs as f32;
            let mut turn = if self.swirl > 0.0 { even + 0.5 * (u() - 0.5) } else if k < 2 { even * 0.5 * limbs.min(2) as f32 + 1.2 * (u() - 0.5) } else { TAU * u() };
            let from = if k > 1 && self.swirl == 0.0 { out[(u() * out.len() as f32) as usize].b } else { Vec3::ZERO };
            let long = if k < 2 { 1.0 } else { 0.45 + 0.6 * u() };
            let (mut at, mut half) = (from, wide * (0.75 + 0.5 * u()));
            for j in 0..steps {
                // arms that swirl open as they go out
                let step = long / steps as f32 * if self.swirl > 0.0 { 0.5 + 1.2 * (j as f32 + 0.5) / steps as f32 } else { 1.0 };
                turn += bend / steps as f32 * if j == 0 { 0.5 } else { 1.0 } + 0.7 * (u() - 0.5);
                let b = at + step * vec3(turn.cos(), turn.sin(), 0.9 * (u() - 0.5));
                let t = (j + 1) as f32 / steps as f32;
                let next = wide * (1.0 - 0.65 * t) * (0.6 + 0.8 * u());
                out.push(Bone { a: at, wide_a: half, b, wide_b: next });
                (at, half) = (b, next);
            }
        }
        // the middle of its box goes to 0, and its farthest point to the end of the radius
        let ends = |b: &Bone| [(b.a, b.wide_a), (b.b, b.wide_b)];
        let lo = out.iter().flat_map(ends).fold(Vec3::MAX, |m, (p, w)| m.min(p - w));
        let hi = out.iter().flat_map(ends).fold(Vec3::MIN, |m, (p, w)| m.max(p + w));
        let mid = 0.5 * (lo + hi);
        let far = out.iter().flat_map(ends).map(|(p, w)| (p - mid).length() + 1.8 * w).fold(0.0, f32::max);
        std::array::from_fn(|i| { let b = out[i]; Bone { a: (b.a - mid) / far, wide_a: b.wide_a / far, b: (b.b - mid) / far, wide_b: b.wide_b / far } })
    }
}

impl Shell {
    /// How much longer the radius is at an angle from the pole
    fn lobes(&self, cos: f32) -> f32 {
        1.0 + self.bipolar * cos * cos - self.waist * (-(cos / self.waist_width) * (cos / self.waist_width)).exp()
    }
}

impl Cluster {
    /// Its brightest stars. The others are too weak to see.
    fn stars(&self, me: u64, at: &Spot, size: f64, out: &mut Vec<Spark>) {
        const SEEN: f64 = 320.0;
        let mut r = Rng::new(me, 9);
        let mut u = || u01(r.next());
        let turn = Quat::from_rotation_arc(Vec3::Z, ball(u(), u()).as_vec3());
        let core = self.core as f64;
        let limit = (self.limit as f64 * core).min(1.5);
        let gap = self.clump_gap as f64 * core;
        let clumps: Vec<DVec3> = (0..self.clumps as usize).map(|k| if k == 0 { DVec3::ZERO } else { ball(u(), u()) * gap }).collect();
        // old: the heavy stars are dead
        let top = pow((self.age as f64 / 1e10).max(1e-6), -0.4).min(self.mass_top as f64).max(0.7);
        let (lo, hi) = (pow(0.08, -1.3), pow(top, -1.3));
        let (count, part) = (self.count as f64, (SEEN / self.count as f64).min(1.0));
        for k in 0..count.min(SEEN) as usize {
            let mass = pow(lo + (1.0 - part * u()) * (hi - lo), 1.0 / -1.3);
            let far = core * pow(pow(u().clamp(1e-6, 0.999), -2.0 / 3.0) - 1.0, -0.5) * (1.0 - self.sorting as f64 * (mass / top));
            let mut p = ball(u(), u()) * far;
            if far > limit {
                continue;
            }
            p.z *= self.flat as f64;
            p.x *= self.stretch as f64;
            let p = clumps[k % clumps.len()] + (turn * p.as_vec3()).as_dvec3();
            // an old star near its end is a red giant
            let giant = mass > 0.85 * top && self.age > 1e8;
            let (bright, heat) = if giant { (180.0, 4300.0) } else { (pow(mass, 3.4).min(60_000.0), (5772.0 * pow(mass, 0.5)).min(38_000.0)) };
            out.push(Spark { spot: at.plus(p * size), bright, heat });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The user saw it at once: round clouds, all of one size. This test looks at the numbers.
    #[test]
    fn clouds_have_all_sizes_and_forms() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let (mut sizes, mut round, mut items) = (vec![], vec![], std::collections::HashSet::new());
        let (mut forms, mut seen) = (std::collections::BTreeMap::new(), std::collections::HashSet::new());
        for (level, (e, _)) in LEVELS.iter().enumerate() {
            let reach = MADE * 10f64.powi(*e as i32);
            let t = std::time::Instant::now();
            let (mut n, mut stars) = (0, 0);
            for cell in [[5210, 6886, 5001], [6900, 4100, 4999], [4150, 3300, 5003], [3000, 5600, 5000]] {
                let (all, sparks) = g.gas_near(level, &Spot::of_cell(17, cell), reach);
                (n, stars) = (n + all.len(), stars + sparks.len());
                for c in &all {
                    sizes.push((2.0 * c.radius / LIGHT_YEAR).log10());
                    items.insert(c.item.clone());
                    *forms.entry(c.form.name()).or_insert(0) += 1;
                    if sizes.len() % 4 == 0 {
                        round.extend(roundness(c));
                    }
                }
            }
            let more = g.gas_near(level, &Spot::of_cell(17, [5210, 6886, 5001]), 2.0 * reach).0;
            for name in FORMULAS.iter().map(|f| f.0) {
                if let Some(c) = more.iter().find(|c| c.form.name() == name) {
                    seen.insert(name);
                    let p = c.spot.ly();
                    println!("{name} L{} {}: --at={:.3},{:.3},{:.3} --from={:.3}ly", 21 - e, c.item, p.x, p.y, p.z, 3.0 * c.radius / LIGHT_YEAR);
                }
            }
            if let Some(c) = more.iter().filter(|c| matches!(&c.form, Form::Nebula(f) if f.swirl > 0.5 && f.limbs > 1.5)).min_by(|a, b| a.power.total_cmp(&b.power).reverse()) {
                let p = c.spot.ly();
                println!("swirl L{} {}: --at={:.3},{:.3},{:.3} --from={:.3}ly", 21 - e, c.item, p.x, p.y, p.z, 3.0 * c.radius / LIGHT_YEAR);
            }
            println!("L{}: {n} clouds, {stars} stars, {:.1} ms a place", 21 - e, t.elapsed().as_secs_f64() * 250.0);
            assert!(n > 0 && stars < 80_000, "L{}: {n} clouds, {stars} stars", 21 - e);
        }
        sizes.sort_by(f64::total_cmp);
        round.sort_by(f32::total_cmp);
        let at = |v: &[f64], t: f64| pow(10.0, v[((v.len() - 1) as f64 * t) as usize]);
        let of = |t: f32| round[((round.len() - 1) as f32 * t) as usize];
        println!("{forms:?}, {} items; size in ly: 5 % {:.2}, half {:.1}, 95 % {:.0}", items.len(), at(&sizes, 0.05), at(&sizes, 0.5), at(&sizes, 0.95));
        println!("short side / long side: 10 % {:.2}, half {:.2}, 90 % {:.2} ({} clouds)", of(0.1), of(0.5), of(0.9), round.len());
        assert!(at(&sizes, 0.95) / at(&sizes, 0.05) > 60.0, "clouds of one size");
        assert!(of(0.5) < 0.6 && of(0.1) < 0.35, "round clouds");
        let sum: i32 = forms.values().sum();
        assert!(items.len() > 60 && seen.len() >= FORMULAS.len() - 2, "forms are missing: {seen:?}");
        assert!(forms["SHELL"] * 3 < sum, "too many bubbles: {forms:?}");
    }

    /// The user: near the core the gas must be drawn out round it, because the inner parts go round faster
    #[test]
    fn the_core_winds_up_clouds() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let mut part = vec![];
        for r in [500.0, 1500.0, 4000.0, 12_000.0, 30_000.0] {
            let (mut n, mut wound, mut long, mut small) = (0, 0, vec![], (0, 0));
            for k in 0..8 {
                let t = k as f64 * 0.785;
                let at = Spot::from_ly(DVec3::new(r * t.cos(), r * t.sin(), 0.0));
                for level in 0..3 {
                    for c in g.gas_near(level, &at, MADE * 10f64.powi(LEVELS[level].0 as i32)).0 {
                        let ly = c.spot.ly();
                        if (ly.x.hypot(ly.y) - r).abs() > 0.3 * r || c.tide == 0.0 && matches!(c.form, Form::Jet(_) | Form::Disc(_)) { continue }
                        n += 1;
                        if level == 2 { small.0 += 1; small.1 += (c.tide > 0.0) as i32 }
                        if c.tide == 0.0 { continue }
                        wound += 1;
                        long.push(c.long.0);
                        // there and back, and the outer side has the larger angle, as the arms have
                        let d = DVec3::new(0.3, 0.4, 0.2) * c.radius;
                        assert!((c.unwound(c.wind(d, 1.0)) - d).length() < 1e-6 * c.radius);
                        let q = ly.x.hypot(ly.y);
                        assert!(c.wound(1.1 * q) > c.wound(0.9 * q));
                    }
                }
            }
            long.sort_by(f32::total_cmp);
            println!("{r:6} ly: {wound} of {n} are wound up ({} of {} small ones); length after it, in radii: half {:.1}, most {:.1}", small.1, small.0, long.get(long.len() / 2).unwrap_or(&1.0), long.last().unwrap_or(&1.0));
            part.push(wound as f64 / n as f64);
        }
        assert!(part[0] > 0.6 && part[4] < 0.05 && part.windows(2).all(|w| w[0] >= w[1]), "{part:?}");
    }

    /// The user: a red cloud of 255 ly filled the window and had no name. Its name goes on its gas, so there must be
    /// places for it.
    #[test]
    fn a_name_has_a_place_in_the_gas() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let all = g.gas_near(1, &Spot::from_ly(DVec3::new(1378.0, 382.8, -52.7)), MADE * 1e18).0;
        let c = all.iter().find(|c| &*c.item == "gas land with a storm of dark globules" && (c.radius / LIGHT_YEAR - 127.5).abs() < 0.1).expect("the cloud of the user");
        assert!(c.parts().len() > 5);
        let (mut n, mut none) = (0, 0);
        for c in all.iter().filter(|c| matches!(c.form, Form::Nebula(_))) {
            n += 1;
            none += c.parts().is_empty() as i32;
            for (p, _) in c.parts() {
                assert!(c.holds(p), "{}: a name out of the gas", c.item);
            }
        }
        println!("{none} of {n} nebulae have no place for a name");
        assert!(n > 10 && none * 10 < n, "{none} of {n}");
    }

    /// The user: too many, all on the plane, and in all directions also at the edge
    #[test]
    fn few_and_flat_far_out() {
        use crate::space::sight::{seen, Look};
        let g = Galaxy::load(&crate::catalogue::formulas());
        let around = |r: f64, k: usize| { let t = k as f64 * 0.7; Spot::from_ly(DVec3::new(r * t.cos(), r * t.sin(), 0.0)) };
        let mut lean = vec![];
        for r in [600.0, 3000.0, 12_000.0, 20_000.0, 30_000.0, 42_000.0] {
            let (mut high, mut tilt, mut shows) = (vec![], vec![], 0);
            for k in 0..9 {
                let at = around(r, k);
                let mut near = vec![];
                for level in 0..3 {
                    near.extend(g.gas_near(level, &at, MADE * 10f64.powi(LEVELS[level].0 as i32)).0);
                }
                // what key 4 shows: 50 ly from the target
                let look = Look { eye: at.plus(DVec3::X * 50.0 * LIGHT_YEAR), target: at, far: 50.0 * LIGHT_YEAR, ahead: -DVec3::X, corner: 0.7 };
                shows += near.iter().filter(|c| seen(c, &look) > 0.25).count();
                for c in near.iter().filter(|c| (c.spot.ly().truncate().length() - r).abs() < 0.25 * r) {
                    high.push(c.spot.ly().z.abs());
                    tilt.push(c.turn.row(2).z.abs().acos().to_degrees());
                }
            }
            high.sort_by(f64::total_cmp);
            tilt.sort_by(f32::total_cmp);
            let of = |v: &[f64], t: f64| v[((v.len() - 1) as f64 * t) as usize];
            lean.push(tilt[tilt.len() / 2]);
            println!("{r:6} ly: {:.1} show at key 4; {} near; over the disc: half {:.0} ly, 90 % {:.0} ly, most {:.0} ly; lean: half {:.0} deg, 90 % {:.0} deg", shows as f64 / 9.0, high.len(), of(&high, 0.5), of(&high, 0.9), of(&high, 1.0), lean.last().unwrap(), tilt[tilt.len() * 9 / 10]);
        }
        assert!(lean[0] > 40.0 && lean[5] < 20.0, "{lean:?}");
    }

    /// Views of odd cells of the fine detail on the skin of clouds, to look at them:
    /// cargo test --profile fast -p ballerinas-core odd_cells -- --ignored --nocapture
    #[test]
    #[ignore]
    fn odd_cells() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        let names = ["dense globe", "hole with a rim", "sharp fold", "ring", "small whirl", "soft cushion"];
        let mut shown = 0;
        for (level, at) in [(1, [4205.9, 20006.8, 265.9]), (2, [2307.2, 19761.9, -159.5]), (3, [2199.3, 19966.2, 4.0]), (2, [-1300.9, 17851.2, -248.0])] {
            let place = Spot::from_ly(DVec3::from_array(at));
            for c in g.gas_near(level, &place, MADE * 10f64.powi(LEVELS[level].0 as i32)).0 {
                if c.tide != 0.0 || !matches!(c.form, Form::Nebula(_)) {
                    continue;
                }
                let mut r = Rng::new(c.seed, 99);
                let mut found = 0;
                for _ in 0..40_000 {
                    let p = (vec3(u01(r.next()) as f32, u01(r.next()) as f32, u01(r.next()) as f32) * 2.0 - 1.0) * c.limit;
                    let shape = c.shape(p);
                    if !(-0.35..0.25).contains(&shape) {
                        continue;
                    }
                    let mut odd = vec![];
                    c.fine(p, 3, &mut odd);
                    let Some(&(k, kind, _)) = odd.iter().find(|o| o.2 > 0.85) else { continue };
                    let cell = 3.0 * 0.09 / 3f64.powi(k as i32) * c.radius / LIGHT_YEAR;
                    // the eye is out of the cloud, and nothing is between it and the cell
                    let far = (3.0 * cell * LIGHT_YEAR / c.radius) as f32;
                    let out = p.normalize();
                    if (1..12).any(|j| c.shape(p + out * far * j as f32 / 12.0) > -0.5) {
                        continue;
                    }
                    let e = (c.turn.transpose() * out).as_dvec3();
                    let (yaw, pitch) = ((-e.y).atan2(e.x).to_degrees(), e.z.asin().to_degrees());
                    let ly = c.spot.plus((c.turn.transpose() * p).as_dvec3() * c.radius).ly();
                    println!("{} in '{}' ({:.0} ly), octave {k}, {:.2} ly wide:\n  make explore ARGS=\"--mode=space --at={:.4},{:.4},{:.4} --from={:.3}ly --look={yaw:.1},{pitch:.1}\"",
                        names[kind as usize], c.item, 2.0 * c.radius / LIGHT_YEAR, cell, ly.x, ly.y, ly.z, 3.0 * cell);
                    found += 1;
                    shown += 1;
                    if found == 2 { break }
                }
                if shown >= 14 { return }
            }
        }
    }

    /// Views of objects that show one of the forms well, to look at them:
    /// cargo test --profile fast -p ballerinas-core form_views -- --ignored --nocapture
    #[test]
    #[ignore]
    fn form_views() {
        let g = Galaxy::load(&crate::catalogue::formulas());
        type Has = fn(&Form) -> bool;
        let wants: [(&str, Has); 13] = [
            ("two lobes and a bent third", |f| matches!(f, Form::Shell(f) if f.bipolar > 1.2 && f.side_lobes > 0.5 && f.lobe_bend > 0.6)),
            ("a bowtie of four arms", |f| matches!(f, Form::Shell(f) if f.bipolar > 1.0 && f.side_lobes > 0.5 && f.lobe_pairs > 0.8 && f.side_lobe_size > 0.9)),
            ("many side lobes", |f| matches!(f, Form::Shell(f) if f.side_lobes > 2.5)),
            ("rings round a shell", |f| matches!(f, Form::Shell(f) if f.rings > 1.5)),
            ("a shell broken open", |f| matches!(f, Form::Shell(f) if f.blowout > 0.7)),
            ("knots at the poles", |f| matches!(f, Form::Shell(f) if f.ansae > 0.7 && f.bipolar > 0.8)),
            ("fingers out of a shell", |f| matches!(f, Form::Shell(f) if f.radial > 0.85)),
            ("a jet with bubbles at its ends", |f| matches!(f, Form::Jet(f) if f.cocoon > 0.7)),
            ("a stack of many sheets", |f| matches!(f, Form::Sheet(f) if f.layers > 40.0)),
            ("a twisted sheet", |f| matches!(f, Form::Sheet(f) if f.twist > 0.75)),
            ("a helix of two colours", |f| matches!(f, Form::Thread(f) if f.braid > 0.7 && f.threads < 8.0)),
            ("a split tail", |f| matches!(f, Form::Wake(f) if f.tail_split > 0.6 && f.split_angle > 25.0)),
            ("a disc with spokes and rings", |f| matches!(f, Form::Disc(f) if f.spokes + f.shepherds / 5.0 > 1.0)),
        ];
        let mut found: Vec<Option<String>> = vec![None; wants.len()];
        'all: for r in [12_000.0, 18_000.0, 20_000.0, 26_000.0, 34_000.0] {
            for k in 0..12 {
                let t = k as f64 * 0.5236;
                let place = Spot::from_ly(DVec3::new(r * t.cos(), r * t.sin(), 0.0));
                for level in 0..LEVELS.len() {
                    for c in g.gas_near(level, &place, MADE * 10f64.powi(LEVELS[level].0 as i32)).0 {
                        if c.tide != 0.0 {
                            continue;
                        }
                        for (n, (_, has)) in wants.iter().enumerate() {
                            if found[n].is_none() && has(&c.form) {
                                let p = c.spot.ly();
                                found[n] = Some(format!("'{}' ({:.1} ly):\n  make explore ARGS=\"--mode=space --at={:.3},{:.3},{:.3} --from={:.3}ly\"", c.item, 2.0 * c.radius / LIGHT_YEAR, p.x, p.y, p.z, 3.0 * c.radius / LIGHT_YEAR));
                            }
                        }
                    }
                }
                if found.iter().all(Option::is_some) {
                    break 'all;
                }
            }
        }
        for ((name, _), f) in wants.iter().zip(&found) {
            println!("{name}: {}", f.as_deref().unwrap_or("none found"));
        }
    }

    /// The spread of the gas along its short side, for 1 along its long side. A ball has 1.
    fn roundness(c: &Gas) -> Option<f32> {
        const N: i32 = 14;
        let grid = |k: i32| (k as f32 + 0.5) / N as f32 * 2.0 - 1.0;
        let mut p = vec![];
        for k in 0..N * N * N {
            let q = vec3(grid(k % N), grid(k / N % N), grid(k / N / N)) * c.limit;
            if (q / c.limit).length() < 1.0 && c.shape(q) > 0.0 {
                p.push(q);
            }
        }
        if p.len() < 20 {
            return None;
        }
        let mean = p.iter().sum::<Vec3>() / p.len() as f32;
        // the widest and the narrowest of many directions
        let wide: Vec<f32> = (0..200).map(|k| { let d = ball((k as f64 + 0.5) / 200.0, k as f64 * 0.618_034 % 1.0).as_vec3(); (p.iter().map(|q| (*q - mean).dot(d).powi(2)).sum::<f32>() / p.len() as f32).sqrt() }).collect();
        Some(wide.iter().fold(9.0f32, |a, b| a.min(*b)) / wide.iter().fold(0.0f32, |a, b| a.max(*b)))
    }
}

/// `odd_form` of space_glow.gdshader: the form in an odd cell of the fine detail
pub fn odd_form(c: Vec3, kind: u32, h: u32) -> f32 {
    let sq = |x: f32| x * x;
    let axis = (vec3((h & 255) as f32, (h >> 8 & 255) as f32, (h >> 16 & 255) as f32) - 127.5 + 0.1).normalize();
    let (r, up) = (c.length(), c.dot(axis));
    let flat = (c - axis * up).length();
    match kind {
        0 => lerp(-0.6, 3.2, ss(0.24, 0.18, r)),
        1 => lerp(1.6 * (-sq((r - 0.3) / 0.06)).exp(), -3.0, ss(0.26, 0.2, r)),
        2 => 3.4 * (-sq(up / 0.035)).exp() - 0.6,
        3 => 3.4 * (-(sq(flat - 0.24) + sq(up)) / sq(0.05)).exp() - 0.5,
        4 => {
            let side = vec3(0.3, 1.0, 0.2);
            let arms = 2.0 + (h >> 24 & 1) as f32;
            let turn = c.dot(axis.cross(side).normalize()).atan2(c.dot(axis.cross(axis.cross(side)).normalize()));
            3.0 * sq(sq(0.5 + 0.5 * (arms * turn - 9.0 * flat).cos())) * (-sq(up / 0.08)).exp() * ss(0.42, 0.1, flat) - 0.5
        }
        _ => 1.8 - 10.0 * r * r,
    }
}

/// The hash of space_glow.gdshader (`pcg3`): a cell and its key. The same on all graphics cards and here.
pub fn pcg3(cell: [u32; 3], key: [u32; 3]) -> [u32; 3] {
    let mut v = [0; 3];
    for k in 0..3 {
        v[k] = cell[k].wrapping_add(key[k]).wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    }
    let mix = |v: &mut [u32; 3]| {
        v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
        v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
        v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
    };
    mix(&mut v);
    for x in &mut v {
        *x ^= *x >> 16;
    }
    mix(&mut v);
    v
}
