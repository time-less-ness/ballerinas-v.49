//! A place: a living planet and the way down to it. It gives the names of what is there (section 14.2).

use crate::atlas::Atlas;
use crate::catalogue::Item;
use crate::galaxy::{Galaxy, Living, Star, LY};
use crate::names::*;
use crate::seed::*;
use crate::space::Spot;

pub struct Place {
    pub star: Star,
    pub home: Living,
    pub zone: Zone,
    /// The seed of the planet: its identity
    pub world: u64,
    /// The seed of the land on it
    pub land: u64,
    /// Light years from the centre
    pub radius: f64,
    pub star_lang: u8,
    /// The part of the star's name that its planets use
    pub stem: Stem,
    pub star_mix: Mix,
    pub world_mix: Mix,
    pub land_mix: Mix,
    pub names: WayDown,
}

/// The names from the galaxy down to the land
#[derive(Clone, Debug)]
pub struct WayDown {
    pub l1: String,
    pub l2: String,
    pub star: String,
    pub planet: String,
    pub land: String,
}

/// The name of one thing at a place
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub text: String,
    /// "river stone", or empty
    pub meaning: String,
    pub lang: u8,
    /// The type that the name belongs to. "Paper bat asleep in a leaf" has the name of the paper bat.
    pub kind: String,
}

/// The name of a star, and what its planets take from it
pub struct StarName {
    pub text: String,
    pub lang: u8,
    pub stem: Stem,
    pub mix: Mix,
}

impl StarName {
    pub fn new(n: &Names, star: u64, zone: &Zone) -> Self {
        let (lang, mix) = n.step(Mix::of(zone.lang), star, Style::Star, zone);
        let mut b = Buf::default();
        let stem = n.free(star, Style::Star, lang, zone, 0, &n.star_kind, &mut b).stem;
        StarName { text: b.text().to_string(), lang, stem, mix }
    }
    /// The name of its planet `index`, from 0
    pub fn planet(&self, n: &Names, star: u64, index: usize, zone: &Zone) -> String {
        let world = Galaxy::planet_seed(star, index);
        let mut b = Buf::default();
        n.planet(world, index, n.step(self.mix, world, Style::Planet, zone).0, zone, star, self.lang, &self.stem, &mut b);
        b.text().to_string()
    }
}

/// The name of a cloud or a cluster
pub fn cloud_name(n: &Names, cloud: u64, zone: &Zone) -> String {
    let mut b = Buf::default();
    n.free(cloud, Style::Cloud, zone.lang, zone, 0, &n.star_kind, &mut b);
    b.text().to_string()
}
/// The regions of L1 (10^20 m) and L2 (10^19 m): a grid with the core in the middle of a region, not on a corner. Cell
/// `10^level / 2` on each axis holds the core; cells 0 to 10^level hold the galaxy.
pub fn region_cell(level: usize, spot: &Spot) -> [i64; 3] {
    let (size, half) = (10f64.powi(21 - level as i32), 10i64.pow(level as u32) / 2);
    spot.minus(&Spot::CORE).to_array().map(|d| (d / size + 0.5).floor() as i64 + half)
}
/// The middle of a region
pub fn region_middle(level: usize, cell: [i64; 3]) -> Spot {
    let (size, half) = (10f64.powi(21 - level as i32), 10i64.pow(level as u32) / 2);
    Spot::CORE.plus(glam::DVec3::from(cell.map(|c| (c - half) as f64 * size)))
}
/// The name of a region. Its language is that of the zone at its middle.
pub fn region_name(n: &Names, level: usize, cell: [i64; 3]) -> String {
    let (c, mut b) = (cell.map(|v| v as u64), Buf::default());
    let m = region_middle(level, cell).ly();
    n.unique(level, c, 0, &n.zone_at(m.x, m.y), &mut b);
    b.text().to_string()
}

impl Place {
    /// Place number `k` of a run: a random point in the disc, then the nearest living planet along a line
    pub fn random(atlas: &Atlas, run: u64, k: u64) -> Place {
        let (star, home) = (0..100)
            .find_map(|t| {
                let u = [0, 1, 2].map(|j| u01(seed(&[run, k, t, j])));
                let (r, a) = (50000.0 * libm::sqrt(u[0]), std::f64::consts::TAU * u[1]);
                atlas.galaxy.near([r * libm::cos(a), r * libm::sin(a), 1000.0 * (u[2] - 0.5)].map(|v| ((v + WIDE / 2.0) / LY) as i64))
            })
            .expect("a living planet");
        Place::new(atlas, star, home)
    }

    pub fn new(atlas: &Atlas, star: Star, home: Living) -> Place {
        let n = &atlas.names;
        let [x, y, _] = star.cell.map(|c| (c as f64 + 0.5) * LY - WIDE / 2.0);
        let zone = n.zone_at(x, y);
        let mut b = Buf::default();
        let mut text = |f: &mut dyn FnMut(&mut Buf)| { b.clear(); f(&mut b); b.text().to_string() };

        // each parent gives its mix of languages to its children
        let StarName { text: star_name, lang: star_lang, stem, mix: star_mix } = StarName::new(n, star.seed, &zone);
        let world = Galaxy::planet_seed(star.seed, home.index);
        let (world_lang, world_mix) = n.step(star_mix, world, Style::Planet, &zone);
        let planet = text(&mut |b| { n.planet(world, home.index, world_lang, &zone, star.seed, star_lang, &stem, b); });
        let land = seed(&[world, text_hash("land")]);
        let (lang, land_mix) = n.step(world_mix, land, Style::Land, &zone);
        let land_name = text(&mut |b| { n.free(land, Style::Land, lang, &zone, world, &n.kind(["land", "plain"]), b); });
        let spot = Spot::new(star.cell, glam::DVec3::ZERO);
        let [l1, l2] = [1, 2].map(|level| region_name(n, level, region_cell(level, &spot)));
        let names = WayDown { l1, l2, star: star_name, planet, land: land_name };
        Place { radius: libm::hypot(x, y), star, home, zone, world, land, star_lang, stem, star_mix, world_mix, land_mix, names }
    }

    /// The local name of a type of animal, plant or lasting weather. None: such a thing has no name.
    pub fn local_name(&self, atlas: &Atlas, lod: usize, item: &Item) -> Option<Name> {
        let (n, zone) = (&atlas.names, &self.zone);
        // one name for the type, in all of its home: the zone, the star, the planet or the region
        let (home, mix) = match lod {
            0..=2 => return None,
            3..=6 => (seed(&[text_hash("zone"), zone.ix as i64 as u64, zone.iy as i64 as u64]), Mix::of(zone.lang)),
            7..=12 => (self.star.seed, self.star_mix),
            15.. if item.weather => (self.land, self.land_mix),
            _ => (self.world, self.world_mix),
        };
        let t = atlas.types.of(item, home)?;
        let mut b = Buf::default();
        let (lang, made) = n.type_name(home, t.hash, mix, zone, &t.words, &mut b);
        Some(Name { text: b.text().to_string(), meaning: n.meaning(&made), lang, kind: t.name.clone() })
    }

    /// The name of a land or a town on this planet; `s` is the seed of the thing. None: it has no name.
    pub fn land_name(&self, atlas: &Atlas, item: &Item, s: u64) -> Option<Name> {
        let (n, kind) = (&atlas.names, item.kind.as_ref()?);
        let (style, mix) = if item.work { (Style::Town, self.land_mix) } else { (Style::Land, self.world_mix) };
        let lang = n.step(mix, s, style, &self.zone).0;
        let mut b = Buf::default();
        let made = n.free(s, style, lang, &self.zone, self.world, kind, &mut b);
        Some(Name { text: b.text().to_string(), meaning: n.meaning(&made), lang, kind: item.name.clone() })
    }

    /// The name of any thing on the planet (L13 and smaller). `me` is the seed of the thing.
    pub fn name(&self, atlas: &Atlas, lod: usize, item: &Item, me: u64) -> Option<Name> {
        self.local_name(atlas, lod, item).or_else(|| (15..20).contains(&lod).then(|| self.land_name(atlas, item, me)).flatten())
    }
}
