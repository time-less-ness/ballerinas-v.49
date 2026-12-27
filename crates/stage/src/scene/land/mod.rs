//! A land to stand on: the ground, plants on it, birds on it and over it, herds that walk on it.
//!
//! Places are metres from the corner of the land, in 64 bits. Godot gets only the difference from an anchor near
//! the eyes (README section 8), so a stone at your feet is sharp on a land of 100 km.

mod carpet;
mod fall;
mod flock;
mod herd;
mod ground;
mod lake;
mod plants;
mod sky;
mod soil;
mod vines;
mod water;

use crate::camera::Walk;
use crate::render::Paint;
use crate::scene::Light;
use ballerinas_core::atlas::{Atlas, Thing};
use ballerinas_core::biome::{Biome, Landing, Lay};
use ballerinas_core::place::Place;
use ballerinas_core::seed::*;
use ballerinas_core::form::bodies::terrain;
use ballerinas_core::form::Make;
use ballerinas_core::form::tools::ss;
use glam::{dvec2, DVec2, Vec3};
use godot::classes::Node3D;
use godot::prelude::*;

/// Move the anchor when the eyes are so far from it, in metres
const DRIFT: f64 = 1500.0;

/// What lives on the land
#[derive(Default)]
pub struct Living<'a> {
    pub trees: Vec<Thing<'a>>,
    pub bushes: Vec<Thing<'a>>,
    pub birds: Vec<Thing<'a>>,
    /// Small plants: tufts and reeds, ferns and palms, cacti, flowers, fungi (plants.rs `SMALL`)
    pub small: [Vec<Thing<'a>>; 5],
    /// 0 wet to 1 dry: how much of the land is desert
    pub dry: f64,
    /// Animals on legs; those whose needs fit the biome first
    pub walkers: Vec<Thing<'a>>,
    /// Vines that grow on the trees (vines.rs)
    pub vines: Vec<Thing<'a>>,
    /// Reeds at the shores of lakes (lake.rs)
    pub reeds: Vec<Thing<'a>>,
}

impl<'a> Living<'a> {
    /// Kinds for a land: the same for one place each time. `first` is an entry that must be there, if it can live
    /// on a land. Kinds whose needs (in the catalogue) fit the biome come first, then those with no needs of land.
    pub fn choose(atlas: &'a Atlas, place: &Place, first: Option<usize>, biome: &Biome) -> Self {
        let pick = |formula: &str, reach: std::ops::Range<f32>, n: usize, low: bool| {
            let mut all: Vec<(u8, u64, usize)> = atlas.library.items.iter().enumerate()
                // no sea weed on the land
                .filter(|(_, e)| e.recipe().make.formula() == formula && !["sea", "Sea", "water weed", "Kelp"].iter().any(|w| e.group.contains(w)))
                .map(|(k, e)| {
                    let fit = 3 - biome.fits(atlas.levels[e.lod as usize].needs_of(e.item as usize));
                    if Some(k) == first { (0, 0, k) } else { (fit, seed(&[place.land, e.plan.item]).max(1), k) }
                })
                .collect();
            all.sort_unstable();
            let mut out: Vec<Thing<'a>> = vec![];
            let mut seen = vec![];
            for (_, lot, k) in all {
                // two trees with one recipe look too much the same
                let e = &atlas.library.items[k];
                // a bush sits on the ground: not a small tree on a stick
                let bush = matches!(&e.recipe().make, Make::Tree(p) if p.low());
                if lot != 0 && (seen.contains(&e.recipe) || (low && !bush)) {
                    continue;
                }
                let t = atlas.thing(k, place, 1);
                if reach.contains(&t.reach()) {
                    seen.push(e.recipe);
                    out.push(t);
                }
                if out.len() == n {
                    break;
                }
            }
            out
        };
        // the desert of the planet, a little moved by the land
        let dry = (biome.desert() as f64 + 0.25 * (u01(seed(&[place.land, text_hash("dry")])) - 0.5)).clamp(0.0, 1.0);
        let small = plants::SMALL.map(|(formula, reach, n, lives)| if lives.contains(&dry) || first.is_some_and(|k| atlas.library.items[k].recipe().make.formula() == formula) { pick(formula, reach, n, false) } else { vec![] });
        Living { trees: pick("TREE", 2.5..24.0, 4, false), bushes: pick("TREE", 0.15..1.6, 3, true), birds: pick("FLYER", 0.06..12.0, 4, false), small, dry, walkers: pick("WALKER", 0.03..9.0, 3, false), vines: pick("VINE", 0.5..40.0, 8, false), reeds: if lake::amount(biome) > 0.0 { lake::reeds(atlas, place) } else { vec![] } }
    }
}

pub struct Land {
    root: Gd<Node3D>,
    anchor: DVec2,
    ground: ground::Tiles,
    plants: plants::Plants,
    vines: vines::Vines,
    carpet: carpet::Carpet,
    flock: flock::Flock,
    water: Option<water::Water>,
    lakes: lake::Lakes,
    herds: herd::Herds,
    fall: fall::Fall,
    /// The sky, the light and the wind
    pub sky: sky::Weather,
}

impl Land {
    /// `landing`: the place on the planet, which gives the sea, the coast, the colours and how many trees there are
    pub fn new(parent: &mut Gd<Node3D>, land: &Thing, living: &Living, paint: &Paint, time: f64, landing: &Landing) -> Result<Self, String> {
        let Make::Terrain(parts) = &land.entry.recipe().make else { return Err(format!("{} is not a land", land.entry.name)) };
        let level = land.entry.level();
        let biome = &landing.biome;
        let mut form = terrain::Ground::new(parts, &land.values, level, land.me);
        if landing.real() {
            shape(&mut form, biome);
            let way = u01(seed(&[land.me, text_hash("wind")])) as f32 * std::f32::consts::TAU;
            let tall = form.inputs.relief * level * (1.0 + form.inputs.lift.abs());
            form.lay = Some(Lay::new(landing.planet, biome, DVec2::splat(form.level / 2.0), way, tall));
        }
        let cover = terrain::cover(parts, &land.values, level, &land.world, land.entry.who(&land.world, land.me));
        let mut root = Node3D::new_alloc();
        parent.add_child(&root);
        let start = start(&form);
        if landing.real() {
            let dry = form;
            form.lakes = ballerinas_core::lakes::Lakes::find(|p, px| dry.height(p, px), land.me, start, lake::amount(biome), form.sea(), start);
        }
        let lakes = lake::Lakes::new(&mut root, form.lakes.list(), biome)?;
        // a flock flies over most trees; not over the giants
        let trees = living.trees.iter().map(|t| 1.6 * t.reach()).fold(0.0, f32::max).min(18.0);
        let thick = [biome.woods() as f64, (0.15 + 0.85 * biome.green) as f64];
        let colours = soil::Colours::new(&cover, biome, form.inputs.soil);
        let mut ground = ground::Tiles::new(&mut root, form, &colours, biome, (plants::layer_seed(land.me, 0), thick[0]))?;
        let meadow = carpet::Meadow::of(&land.world, parts, &land.values).biome(&colours, biome);
        let plants = plants::Plants::new(&mut root, living, paint, form, land.me, start, colours.foot(), thick);
        let vines = vines::Vines::new(&mut root, &living.vines, &living.trees, biome, paint, colours.foot(), land.me);
        let meadow = meadow.leaves(plants.canopy());
        ground.woods(plants.canopy());
        lakes.shores(&mut ground.material(), start);
        let mut sky = sky::Weather::new(&mut root, land.me, &land.world, form.height(start, 1.0));
        sky.biome = *biome;
        let carpet = carpet::Carpet::new(&mut root, form, &meadow, &cover, plants.canopy(), ground.material())?;
        let water = form.lay.filter(|l| ballerinas_core::biome::ring(start, 30e3, 300).any(|p| l.over_sea(p) < 0.0)).map(|_| water::Water::new(&mut root, biome)).transpose()?;
        let fall = fall::Fall::new(&mut root, land.me, cover.base)?;
        Ok(Land {
            sky,
            anchor: start,
            ground,
            plants,
            vines,
            carpet,
            flock: flock::Flock::new(&mut root, living, paint, form, start, trees, time),
            water,
            lakes,
            herds: herd::Herds::new(&mut root, living, paint, form, start, colours.foot(), time),
            fall,
            root,
        })
    }
    pub fn free(mut self) {
        self.root.queue_free();
    }
    pub fn start(&self) -> Walk {
        let mut w = Walk::new(self.anchor, self.height(self.anchor));
        w.yaw = self.herds.look_from(self.anchor).unwrap_or_else(|| self.flock.look_from(self.anchor));
        // the sea, if it is near
        if let Some(s) = self.ground.form.sea() {
            let ways = (1..=12).flat_map(|r| (0..24).map(move |k| DVec2::from_angle(k as f64 * 0.2618) * r as f64 * 60.0));
            if let Some(d) = ways.into_iter().find(|d| self.ground.form.height(self.anchor + *d, 2.0) < s) {
                w.yaw = d.y.atan2(d.x).to_degrees() as f32;
            }
        }
        // else a lake, if one is near
        else if let Some(l) = self.ground.form.lakes.list().iter().filter(|l| l.centre.distance(self.anchor) < 700.0).min_by(|a, b| a.centre.distance(self.anchor).total_cmp(&b.centre.distance(self.anchor))) {
            let d = l.centre - self.anchor;
            w.yaw = d.y.atan2(d.x).to_degrees() as f32;
        }
        w
    }
    /// The height of the ground, or of the water over it: the walker does not go under
    pub fn height(&self, p: DVec2) -> f32 {
        let h = self.ground.form.height(p, 0.05);
        self.ground.form.water(p).map_or(h, |s| h.max(s))
    }
    pub fn triangles(&self) -> usize {
        self.ground.triangles() + self.plants.triangles() + self.vines.triangles() + self.carpet.triangles() + self.flock.triangles() + self.herds.triangles()
    }
    /// All is there that the eyes can see
    pub fn ready(&self) -> bool {
        self.ground.ready
    }

    /// Returns the place of the eyes for Godot. It also sets the sky and the light.
    pub fn update(&mut self, walk: &Walk, time: f64, light: &mut Light) -> Vec3 {
        if walk.at.distance(self.anchor) > DRIFT {
            self.anchor = walk.at.round();
            self.ground.moved(self.anchor);
            self.lakes.shores(&mut self.ground.material(), self.anchor);
            self.plants.forget();
            self.carpet.forget();
        }
        let eye = walk.eye_height();
        self.ground.update(walk.at, eye, self.anchor);
        self.plants.update(walk.at, eye, walk.height, self.anchor);
        if let Some(trees) = self.plants.trees.take() {
            self.vines.update(&trees);
        }
        if let Some(feet) = self.plants.feet.take() {
            self.carpet.feet(feet);
        }
        self.carpet.update(walk.at, eye, walk.height, self.anchor);
        self.flock.update(walk.at, eye, self.anchor, time);
        self.herds.update(walk.at, eye, self.anchor, time);
        if let Some(w) = &mut self.water {
            w.update(walk.at, self.anchor, time);
        }
        self.lakes.update(self.anchor, time);
        let p = (walk.at - self.anchor).as_vec2();
        let sky = self.sky.update(light, time, glam::vec3(p.x, eye, p.y), self.anchor);
        let form = &self.ground.form;
        self.fall.update(&sky, time, walk.at, self.anchor, |p| form.height(p, 0.5));
        glam::vec3(p.x, eye, p.y)
    }
}

/// The hills of the land follow the biome: sharp in high mountains, soft and low in a desert
fn shape(form: &mut terrain::Ground, b: &Biome) {
    use ballerinas_core::form::tools::{lerp, ss};
    let f = &mut form.inputs;
    let high = ss(0.35, 0.8, b.high.max(b.rock));
    f.ridge = lerp(f.ridge, 0.85, high);
    f.erosion *= 1.0 - 0.6 * b.desert();
    f.terrace_mix *= 1.0 - 0.5 * b.green;
}

/// A good first place: not steep, with high land in sight, not in the water. On a land from a planet, near the
/// middle, where the place on the planet is.
fn start(form: &terrain::Ground) -> DVec2 {
    let (level, sea) = (form.level, form.sea());
    let area = if sea.is_some() { 6000.0 } else { level };
    let corner = DVec2::splat(level / 2.0 - area / 2.0);
    let at = |k: usize| corner + dvec2((k % 24) as f64 + 0.5, (k / 24) as f64 + 0.5) / 24.0 * area;
    let wide = (level * 0.02).min(400.0);
    (0..576).map(at)
        .map(|p| {
            let h = |d: DVec2| form.height(p + d, 2.0);
            let slope = |r: f64| ((h(DVec2::X * r) - h(DVec2::X * -r)).abs() + (h(DVec2::Y * r) - h(DVec2::Y * -r)).abs()) / (2.0 * r) as f32;
            let view = (0..8).map(|k| h(DVec2::from_angle(k as f64 * 0.785) * wide * 4.0)).fold(f32::MIN, f32::max) - h(DVec2::ZERO);
            // not in the water, but the sea in sight if it is near
            let wet = sea.map_or(0.0, |s| {
                let near = (0..16).any(|k| h(DVec2::from_angle(k as f64 * 0.785) * if k < 8 { 120.0 } else { 350.0 }) < s);
                9.0 * ss(s + 3.0, s + 0.5, h(DVec2::ZERO)) - if near { 1.5 } else { 0.0 }
            });
            (view / (wide * 4.0) as f32 - 6.0 * (slope(4.0).max(slope(25.0)) - 0.10).max(0.0) - wet, p)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1.round()
}
