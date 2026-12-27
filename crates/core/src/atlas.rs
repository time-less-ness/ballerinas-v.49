//! The front door: one load, then names, places and things.
//!
//! ```no_run
//! use ballerinas_core::{atlas::Atlas, form::{pen::Pen, Pose}, place::Place};
//! let atlas = Atlas::load();
//! let place = Place::random(&atlas, 7, 0);
//! let thing = atlas.thing(atlas.search("ash gull")[0], &place, 1);
//! println!("{} on {}", thing.title(), place.names.planet);
//! let mut pen = Pen::new(thing.reach() / 200.0);              // one pixel, in metres
//! thing.build(Pose::Rest, &mut pen);                          // pen.mesh is ready
//! ```

use crate::catalogue::library::{Entry, Library};
use crate::catalogue::{formulas, levels, Level, Types};
use crate::form::bodies::flyer;
use crate::form::inputs::{Inputs, Spec, Values};
use crate::form::pen::Pen;
use crate::form::{Make, Pose, World};
use crate::galaxy::Galaxy;
use crate::motion::{Build, Style};
use crate::names::Names;
use crate::place::{Name, Place};
use crate::seed::*;

pub struct Atlas {
    pub names: Names,
    pub galaxy: Galaxy,
    pub levels: Vec<Level>,
    pub types: Types,
    /// The items that have a formula in Rust
    pub library: Library,
}

impl Atlas {
    pub fn load() -> Atlas {
        let ((names, levels, types, galaxy), library) = rayon::join(
            || {
                let f = formulas();
                let ((names, (levels, types)), galaxy) = rayon::join(|| { let n = Names::load(); let l = levels(&n, &f); (n, l) }, || Galaxy::load(&f));
                (names, levels, types, galaxy)
            },
            Library::load,
        );
        Atlas { names, galaxy, levels, types, library }
    }

    /// Numbers of the entries (in `library.items`) that fit a text, the best first. An empty text: all.
    pub fn search(&self, text: &str) -> Vec<usize> {
        // a digger's back = a diggers back: an apostrophe is trouble on a command line
        let plain = |t: &str| t.replace(['\'', '’'], "").to_lowercase();
        let text = plain(text.trim());
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut hits: Vec<(u32, usize)> = self.library.items.iter().enumerate()
            .filter_map(|(k, i)| {
                let recipe = i.recipe().name;
                let name = plain(&i.name);
                let all = words.iter().all(|w| name.contains(w) || recipe.contains(w) || i.group.to_lowercase().contains(w));
                let rank = if name == text { 0 } else if name.starts_with(&text) { 1 } else if name.contains(&text) { 2 } else if recipe == text { 3 } else { 4 };
                all.then_some((rank, k))
            })
            .collect();
        hits.sort_unstable();
        hits.into_iter().map(|h| h.1).collect()
    }

    /// The thing `me` of the kind `library.items[k]`, at a place
    pub fn thing(&self, k: usize, place: &Place, me: u64) -> Thing<'_> {
        let entry = &self.library.items[k];
        let item = &self.levels[entry.lod as usize].items[entry.item as usize];
        let world = World::new(place.world);
        Thing { name: place.name(self, entry.lod as usize, item, seed(&[place.world, item.hash, me])), values: entry.values(&world, me), entry, world, me }
    }
}

/// One object: a kind, on a world, and which one of them
pub struct Thing<'a> {
    pub entry: &'a Entry,
    pub world: World,
    pub me: u64,
    pub values: Values,
    pub name: Option<Name>,
}

impl Thing<'_> {
    /// Its proper or local name, or else what it is
    pub fn title(&self) -> &str {
        self.name.as_ref().map_or(&self.entry.name, |n| &n.text)
    }
    /// About half of its largest size in metres
    pub fn reach(&self) -> f32 {
        self.entry.recipe().make.reach(&self.values, self.entry.level())
    }
    /// Wing beats in one second. For a thing with no wings: 1.
    pub fn beats(&self) -> f32 {
        match self.entry.recipe().make {
            Make::Flyer(_) => flyer::beats(&flyer::Flyer::read(&self.values), self.entry.level()),
            Make::Walker(_) => self.walks().map_or(1.0, |s| 1.0 / s.beat()),
            _ => 1.0,
        }
    }
    /// How it lives with others, and what its body can do. None: it does not move about.
    pub fn moves(&self) -> Option<(Style, Build)> {
        match &self.entry.recipe().make {
            Make::Flyer(p) => {
                let mut s = p.way.style();
                let b = Build::new(p, &self.values, self.entry.level());
                if flyer::Flyer::read(&self.values).legs < 1.0 {
                    s.feeding = 0.0;                    // no legs: it never lands
                }
                Some((s, b))
            }
            _ => None,
        }
    }
    /// What an animal on legs can do. None: it has no legs to walk.
    pub fn walks(&self) -> Option<crate::motion::Stride> {
        match &self.entry.recipe().make {
            Make::Walker(p) => Some(crate::motion::Stride::new(p, &self.values, self.entry.level())),
            _ => None,
        }
    }
    pub fn build(&self, pose: Pose, pen: &mut Pen) {
        self.entry.recipe().make.build(&self.values, self.entry.level(), &self.world, self.entry.who(&self.world, self.me), pose, pen);
    }
    /// All inputs and their values
    pub fn inputs(&self) -> impl Iterator<Item = (&'static Spec, f32)> + '_ {
        self.entry.recipe().make.blocks().iter().flat_map(|b| b.iter()).zip(self.values.iter().copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_is_the_same_each_time() {
        let (a, b) = (Atlas::load(), Atlas::load());
        let (p, q) = (Place::random(&a, 7, 0), Place::random(&b, 7, 0));
        assert_eq!(p.world, q.world);
        let k = a.search("ash gull")[0];
        assert_eq!(a.library.items[k].name, "ash gull");
        let make = |a: &Atlas, p: &Place| {
            let t = a.thing(k, p, 3);
            let mut pen = Pen::new(t.reach() / 100.0);
            t.build(Pose::Rest, &mut pen);
            (t.name.clone(), pen.mesh.vertices.iter().map(|v| v.at.to_array()).collect::<Vec<_>>())
        };
        let (one, two) = (make(&a, &p), make(&b, &q));
        assert!(one.0.is_some(), "a gull has a local name");
        assert!(one == two);
    }

    /// The library and the levels count the items in the same order
    #[test]
    fn entries_point_at_their_items() {
        let a = Atlas::load();
        for e in &a.library.items {
            assert_eq!(e.name, a.levels[e.lod as usize].items[e.item as usize].name);
        }
        assert_eq!(a.search("").len(), a.library.items.len());
    }
}
