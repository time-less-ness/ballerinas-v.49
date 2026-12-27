//! Formulas as code (section 6). Five layers, each uses the ones below:
//!
//! 1. `tools`    noise, cells, curves
//! 2. `surface`  feathers, scales, bark, horn: a colour for each point
//! 3. `parts`    beaks, eyes, feet: a mesh in its own space
//! 4. bodies     `flyer`, `walker`, `tree`, `terrain`: they read inputs and place parts
//! 5. `recipes`  short lists: this body, with these parts, and these ranges. There can be thousands.
//!
//! A new part makes all recipes richer. A new recipe is a few lines. Nothing here is searched or read as text
//! at run time: a recipe is a constant, and an item knows the number of its recipe.

pub mod bodies;
pub mod inputs;
pub mod mesh;
pub mod parts;
pub mod pen;
pub mod recipes;
pub mod rig;
pub mod stride;
pub mod surface;
pub mod tools;

use crate::inputs;
use crate::seed::*;
use glam::*;
use bodies::{flower, flyer, frond, fungus, grass, succulent, terrain, tree, vine, walker};
use inputs::*;
use surface::Pattern;
use tools::*;

inputs! {
    /// The colours of one world. All formulas read it. OKLCh, so equal steps look equal.
    Palette {
        base: 0.0, 1.0, Hue;
        spread: 0.02, 0.25;
        jitter: 0.0, 0.1;
        chroma: 0.02, 0.25;
        light_low: 0.1, 0.4;
        light_high: 0.6, 0.97;
        accent_shift: 0.3, 0.7;
        accent_amount: 0.01, 0.15;
        air: 0.0, 3.0;
        slope: 0.0, 4.0;
        plant_shift: -0.4, 0.4;
        warm_shadow: -0.1, 0.1;
        rock_grey: 0.0, 1.0;
        dust_tint: 0.0, 1.0;
    }
}

inputs! {
    /// Skin, fur, feather or shell pattern of an animal. All animals read it after their own inputs.
    Coat {
        /// Cells for each body length
        scale: 2.0, 60.0, Log;
        stretch: 0.2, 5.0, Log;
        warp: 0.0, 0.8;
        /// 0 spots and nets, 1 stripes
        stripe: 0.0, 1.0;
        level: 0.2, 0.8;
        soft: 0.01, 0.3;
        belly_width: 0.0, 1.0;
        belly_light: 0.0, 0.6;
        back_hue: 0.0, 1.0, Hue;
        mark_hue: 0.0, 1.0, Hue;
        contrast: 0.0, 1.0;
        gloss: 0.0, 1.0;
        sheen: 0.0, 1.0;
        sheen_hue: 0.0, 1.0, Hue;
        glow: 0.0, 1.0;
        fur_length: 0.0, 0.2;
        ring_tail: 0.0, 1.0;
        eye_spot: 0.0, 1.0;
        uv_mark: 0.0, 1.0;
        see_through: 0.0, 0.8;
    }
}

impl Coat {
    /// The pattern for a body of this length in metres
    pub fn pattern(&self, long: f32, amount: f32) -> Pattern {
        Pattern { amount, scale: self.scale / long, stretch: self.stretch, warp: self.warp, stripe: self.stripe, level: self.level, soft: self.soft }
    }
}

pub struct World {
    pub seed: u64,
    pub palette: Palette,
}

impl World {
    pub fn new(seed: u64) -> Self {
        // the world comes before the item: all inputs from its own seed, over the full range
        let v: Vec<f32> = Palette::SPECS.iter().map(|s| lerp(s.lo, s.hi, u01(crate::seed::seed(&[seed, s.key, text_hash("free")])) as f32)).collect();
        World { seed, palette: Palette::read(&v) }
    }
    /// A hue step of an item, mixed into the colours of this world
    pub fn hue(&self, step: f32) -> f32 {
        self.palette.base + step
    }
}

/// One object: which kind on which world, and which one of them
#[derive(Clone, Copy)]
pub struct Who {
    /// World and kind: the same for all gulls here
    pub kind: u64,
    /// This one gull
    pub me: u64,
}

/// How the body is held
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Rest,
    /// The mesh of the moving thing with its bones straight: `Mesh::pose` or the graphics card moves it
    Open,
    /// Flies; the number is the time in seconds
    Move(f32),
}

/// Layer 5: a kind of thing. A constant: no code runs to make it.
pub struct Recipe {
    pub name: &'static str,
    /// An item with one of these words in its name uses this recipe
    pub words: &'static [&'static str],
    /// All other items of these catalogue groups use it too
    pub groups: &'static [&'static str],
    /// Smaller ranges for the inputs of the body, and for those of COAT
    pub set: &'static [(In, f32, f32)],
    pub coat: &'static [(In, f32, f32)],
    pub make: Make,
}

pub enum Make {
    Flyer(flyer::Parts),
    Tree(tree::Parts),
    Terrain(terrain::Parts),
    Grass(grass::Parts),
    Frond(frond::Parts),
    Succulent(succulent::Parts),
    Flower(flower::Parts),
    Fungus(fungus::Parts),
    Walker(walker::Parts),
    Vine(vine::Parts),
}

impl Make {
    pub fn formula(&self) -> &'static str {
        match self {
            Make::Flyer(_) => "FLYER",
            Make::Tree(_) => "TREE",
            Make::Terrain(_) => "TERRAIN",
            Make::Grass(_) => "GRASS",
            Make::Frond(_) => "FROND",
            Make::Succulent(_) => "SUCCULENT",
            Make::Flower(_) => "FLOWER",
            Make::Fungus(_) => "FUNGUS",
            Make::Walker(_) => "WALKER",
            Make::Vine(_) => "VINE",
        }
    }
    /// The blocks of inputs, in order
    pub fn blocks(&self) -> &'static [&'static [Spec]] {
        match self {
            Make::Flyer(_) => &[flyer::Flyer::SPECS, Coat::SPECS],
            Make::Tree(_) => &[tree::Tree::SPECS],
            Make::Terrain(_) => &[terrain::Terrain::SPECS],
            Make::Grass(_) => &[grass::Grass::SPECS],
            Make::Frond(_) => &[frond::Frond::SPECS],
            Make::Succulent(_) => &[succulent::Succulent::SPECS],
            Make::Flower(_) => &[flower::Flower::SPECS],
            Make::Fungus(_) => &[fungus::Fungus::SPECS],
            Make::Walker(_) => &[walker::Walker::SPECS, Coat::SPECS],
            Make::Vine(_) => &[vine::Vine::SPECS],
        }
    }
    /// Half of the largest size in metres, for things of a level with this size
    pub fn reach(&self, v: &Values, level: f32) -> f32 {
        match self { Make::Flyer(_) => level * 0.5 * v[0], Make::Tree(_) => level * 0.6 * v[0], Make::Terrain(_) => level * 0.5, Make::Walker(_) => walker::reach(v, level), Make::Grass(p) => level * grass::reach(p, v), Make::Frond(p) => level * frond::reach(p, v), Make::Succulent(p) => level * succulent::reach(p, v), Make::Flower(p) => level * flower::reach(p, v), Make::Fungus(p) => level * fungus::reach(p, v), Make::Vine(p) => level * vine::reach(p, v) }
    }
    pub fn build(&self, v: &Values, level: f32, world: &World, who: Who, pose: Pose, pen: &mut pen::Pen) {
        match self {
            Make::Flyer(p) => flyer::build(p, v, level, world, who, pose, pen),
            Make::Tree(p) => tree::build(p, v, level, world, who, pen),
            Make::Terrain(p) => terrain::build(p, v, level, world, who, pen),
            Make::Grass(p) => grass::build(p, v, level, world, who, pen),
            Make::Frond(p) => frond::build(p, v, level, world, who, pen),
            Make::Succulent(p) => succulent::build(p, v, level, world, who, pen),
            Make::Flower(p) => flower::build(p, v, level, world, who, pen),
            Make::Fungus(p) => fungus::build(p, v, level, world, who, pen),
            Make::Walker(p) => walker::build(p, v, level, world, who, pose, pen),
            Make::Vine(p) => vine::build(p, v, level, world, who, pen),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data_dir, read_json};

    /// The ranges in Rust are the ranges in data/ObjectFormulas
    #[test]
    fn same_ranges_as_data() {
        let mut all = serde_json::Map::new();
        for f in std::fs::read_dir(data_dir().join("ObjectFormulas")).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
            all.extend(read_json(&f)["formulas"].as_object().unwrap().clone());
        }
        for (name, specs) in [("FLYER", flyer::Flyer::SPECS), ("COAT", Coat::SPECS), ("PALETTE", Palette::SPECS), ("TREE", tree::Tree::SPECS), ("TERRAIN", terrain::Terrain::SPECS), ("GRASS", grass::Grass::SPECS), ("FROND", frond::Frond::SPECS), ("SUCCULENT", succulent::Succulent::SPECS), ("FLOWER", flower::Flower::SPECS), ("FUNGUS", fungus::Fungus::SPECS), ("WALKER", walker::Walker::SPECS), ("VINE", vine::Vine::SPECS), ("NEBULA", crate::space::gas::Nebula::SPECS), ("SHELL", crate::space::gas::Shell::SPECS), ("CLUSTER", crate::space::gas::Cluster::SPECS), ("JET", crate::space::gas::Jet::SPECS), ("SHEET", crate::space::gas::Sheet::SPECS), ("THREAD", crate::space::gas::Thread::SPECS), ("WAKE", crate::space::gas::Wake::SPECS), ("DISC", crate::space::gas::Disc::SPECS)] {
            let f = &all[name];
            assert_eq!(f["inputs"].as_object().unwrap().len(), specs.len(), "{name}");
            for s in specs {
                let v = &f["inputs"][s.name];
                assert_eq!((v[0].as_f64().unwrap() as f32, v[1].as_f64().unwrap() as f32), (s.lo, s.hi), "{name}.{}", s.name);
                let unit = v[2].as_str().unwrap_or("");
                let count = unit.split(' ').next() == Some("n");
                assert_eq!((count, unit.ends_with("log")), (matches!(s.scale, Scale::Count | Scale::CountLog), matches!(s.scale, Scale::Log | Scale::CountLog)), "{name}.{}", s.name);
                assert_eq!(f["usual"][s.name].as_f64().map(|u| u as f32), Some(s.usual).filter(|u| !u.is_nan()), "{name}.{}", s.name);
            }
        }
    }

    /// `resolve` gives the values of `make` in devtools/check_docs.py: item "zq", FLYER, worlds 1 to 80, self 1.
    /// The file comes from:  python3 devtools/check_docs.py --reference
    #[test]
    fn same_values_as_python() {
        let want: &[&[f32]] = &include!("flyer_values.in");
        let plan = Plan { item: text_hash("zq"), ..Default::default() };
        let mut steps = [0; 3];
        for (w, want) in want.iter().enumerate() {
            let world = w as u64 + 1;
            steps[strangeness(plan.item, world)] += 1;
            let v = resolve(&[flyer::Flyer::SPECS], &plan, world, 1);
            for (i, x) in want.iter().enumerate() {
                assert!((v[i] - x).abs() < 1e-3 * (1.0 + x.abs()), "world {world}, {}: {} is not {x}", flyer::Flyer::SPECS[i].name, v[i]);
            }
        }
        assert!(steps.iter().all(|s| *s > 0), "all three steps of strangeness: {steps:?}");
    }

    #[test]
    fn recipes_fit() {
        let mut names = std::collections::HashSet::new();
        for r in &recipes::ALL {
            assert!(names.insert(r.name), "two recipes {}", r.name);
            let body = r.make.blocks()[0];
            for (set, specs) in [(r.set, body), (r.coat, Coat::SPECS)] {
                for (i, lo, hi) in set {
                    let s = &specs[i.0 as usize];
                    assert!(s.lo <= *lo && lo <= hi && *hi <= s.hi, "{}: {} {lo}, {hi} is not in {}, {}", r.name, s.name, s.lo, s.hi);
                }
            }
        }
    }

    /// The outside of a mesh is outside, also in a mirrored part
    #[test]
    fn meshes_are_closed() {
        for mirror in [1.0, -1.0] {
            let mut pen = pen::Pen::new(0.01);
            pen.skin(surface::Skin::new(surface::Stuff::Skin, Vec3::ONE));
            pen.inside(Affine3A::from_scale(vec3(1.0, 1.0, mirror)), |p| p.ball(vec3(0.3, 0.2, 0.5), Vec3::ONE));
            let m = &pen.mesh;
            let volume: f32 = m.indices.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.vertices[t[k] as usize].at); a.dot(b.cross(c)) / 6.0 }).sum();
            assert!((volume - 4.19).abs() < 0.15, "volume {volume}");
            let middle = vec3(0.3, 0.2, 0.5 * mirror);
            assert!(m.vertices.iter().all(|v| v.normal.dot(v.at - middle) > 0.8));
        }
    }
}
