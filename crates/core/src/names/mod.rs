//! Names (section 14.2). At the start the language files become compact tables. After that a name needs
//! no memory from the heap, no search and no floating point: about 100 ns.
//!
//! A piece is a run of consonants or a run of vowels, so a word can be cut in one way only.

use crate::seed::*;
use rayon::prelude::*;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

mod choice;
mod language;
mod text;

use choice::*;
pub use language::{Lang, Stem};
use language::*;
use text::*;
pub use text::{flat, Buf};

/// Light years between zone centres
pub const ZONE: f64 = 5000.0;
/// The galaxy cube in light years
pub const WIDE: f64 = 105700.0;
/// Every possible object of L1 and L2: cells x 8
const SLOTS: [u64; 3] = [0, 1000 * 8, 1_000_000 * 8];

/// Which rule makes the name
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// L3 to L6: clouds, clusters, shells
    Cloud,
    /// L7 to L12: stars, and all that is named like a star
    Star,
    /// L13 and L14
    Planet,
    Land,
    Town,
    /// A type of animal, plant or weather: all ash gulls of one planet
    Type,
}

struct Rule {
    /// Chance of a name with a meaning
    meaning: u32,
    /// Chance of a popular name of this world, as "Newton": again and again
    popular: u32,
    /// Fewest and most pieces
    least: usize,
    most: usize,
    /// Chance that a thing drifts to another language, and its children with it
    drift: u32,
    /// Chance of one foreign name
    foreign: u32,
}

const RULES: [Rule; 6] = [
    Rule { meaning: 0, popular: 0, least: 6, most: 9, drift: 0, foreign: 0 },
    Rule { meaning: part(0.03), popular: 0, least: 4, most: 6, drift: part(0.005), foreign: 0 },
    Rule { meaning: part(0.05), popular: 0, least: 3, most: 6, drift: part(0.04), foreign: part(0.01) },
    Rule { meaning: part(0.4), popular: part(0.05), least: 3, most: 7, drift: part(0.08), foreign: part(0.03) },
    Rule { meaning: part(0.3), popular: part(0.3), least: 3, most: 7, drift: part(0.05), foreign: part(0.05) },
    Rule { meaning: part(0.5), popular: 0, least: 3, most: 6, drift: 0, foreign: part(0.04) },
];
/// The lengths that names use: one for each rule, and one for a name inside a pattern
const LENGTHS: usize = RULES.len() + 1;
/// Pieces before the ending, for L1 and L2: (weight, pieces of each word; 0 is no word)
const SHAPES: [&[(u32, [usize; 2])]; 3] =
    [&[], &[(4, [2, 0]), (5, [3, 0]), (2, [4, 0])], &[(5, [3, 3]), (4, [4, 2]), (2, [2, 4]), (3, [3, 2]), (2, [4, 3]), (2, [5, 2])]];

const NONE: u16 = u16::MAX;

/// What a thing is, for a name with a meaning: a lake takes "lake", never "mountain"
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    /// A town can have the name of anything near it
    any: bool,
    n: u8,
    words: [u16; 8],
    places: u128,
}

#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub x: f64,
    pub y: f64,
    pub lang: u8,
    /// How often a word keeps its accents, as a part of 2^32
    pub rate: u32,
    pub ix: i32,
    pub iy: i32,
    dialect: Span,
}

impl Zone {
    pub fn with_rate(self, rate: u32) -> Self {
        Zone { rate, ..self }
    }
    pub fn with_lang(self, lang: u8) -> Self {
        Zone { lang, dialect: Span::default(), ..self }
    }
}

/// The languages of one thing, for its children
#[derive(Clone, Copy, Debug)]
pub struct Mix {
    pub main: u8,
    pub guest: u8,
    /// Share of the guest, as a part of 2^32
    pub share: u32,
}

impl Mix {
    pub fn of(lang: u8) -> Self {
        Mix { main: lang, guest: lang, share: 0 }
    }
}

/// What a name is made of, next to its text
#[derive(Clone, Copy)]
pub struct Made {
    /// Empty for a name with a meaning
    pub stem: Stem,
    /// The concepts in it
    pub said: [u16; 4],
}

/// The words that can make the local name of a type of animal, plant or weather
pub struct Type {
    /// Words for the thing itself, the best first
    things: Vec<u16>,
    /// How it looks: [from the name of the item, safe for all]
    look: [Vec<u16>; 2],
    /// What it belongs to: [from the name of the item, safe for all]
    of: [Vec<u16>; 2],
}

struct Class {
    group: String,
    look: Vec<u16>,
    of: Vec<u16>,
}

const CACHE: i32 = 18;

#[inline(always)]
fn at(ix: i32, iy: i32) -> usize {
    ((ix + CACHE) * (2 * CACHE + 1) + iy + CACHE) as usize
}

pub struct Names {
    pub langs: Vec<Lang>,
    concepts: Vec<String>,
    concept: HashMap<String, u16>,
    place: HashMap<String, u8>,
    groups: Vec<(String, Vec<u16>)>,
    near: HashMap<u16, Vec<u16>>,
    also: HashMap<String, String>,
    /// The group of each concept
    group_of: Vec<u8>,
    /// Colours and qualities; places
    adjective: Vec<bool>,
    noun: Vec<bool>,
    types: HashMap<String, Class>,
    type_also: HashMap<String, String>,
    type_not: HashSet<String>,
    /// zipf[n]: n rows with the weights 1 / (k + 4); first[n]: 1 / (k + 1)
    zipf: Vec<Vec<Cell>>,
    first: Vec<Vec<Cell>>,
    /// The first pieces of each zone in its own language: each zone likes other pieces
    dialects: Vec<Cell>,
    popular: Vec<u16>,
    /// (hash, odds, [(hash, weight, language)], name)
    families: Vec<(u64, f64, Vec<(u64, f64, u8)>, String)>,
    zones: Vec<Zone>,
    centres: Vec<[f64; 2]>,
    /// _Zones.json "language_seed": which language each zone gets (not where the zones are). 0: the first choice.
    /// devtools/language_seed.sh finds one.
    pub language_seed: u64,
    pub star_kind: Kind,
    pub planet_kind: Kind,
}

impl Names {
    pub fn load() -> Self {
        let dir = crate::data_dir().join("LanguageModule");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .map(|f| f.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        let read: HashMap<String, Value> =
            files.par_iter().map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), crate::read_json(p))).collect();
        let con = &read["_Concepts"];

        let (mut concepts, mut concept): (Vec<String>, HashMap<String, u16>) = Default::default();
        let (mut groups, mut group_of) = (vec![], vec![]);
        let odd: Vec<&str> = list(con, "not_in_names").collect();
        for (g, _) in con["groups"].as_object().unwrap() {
            let mut ids = vec![];
            for k in list(&con["groups"], g) {
                let id = *concept.entry(k.to_string()).or_insert_with(|| {
                    concepts.push(k.to_string());
                    group_of.push(groups.len() as u8);
                    concepts.len() as u16 - 1
                });
                if !odd.contains(&k) {
                    ids.push(id);
                }
            }
            groups.push((g.clone(), ids));
        }
        let place: HashMap<String, u8> = ["terrain", "water", "built"]
            .iter()
            .flat_map(|g| list(&con["groups"], g))
            .chain(["planet", "moon"])
            .enumerate()
            .map(|(i, k)| (k.to_string(), i as u8))
            .collect();
        assert!(place.len() <= 128);

        let common = Common { groups: &groups, concept: &concept, place: &place, group_of: &group_of };
        let mut sources: Vec<&Value> = read.iter().filter(|(k, _)| !k.starts_with('_')).map(|(_, v)| v).collect();
        sources.sort_by_key(|v| v["name"].as_str());
        let langs: Vec<Lang> = sources.par_iter().map(|v| Lang::new(v, &read["_UniqueEnds"]["ends"], &common)).collect();
        for l in &langs {
            assert!(l.ends.len() >= 8, "{}: no unique endings: run python3 devtools/data_tools.py unique-ends", l.name);
        }

        let odds = read["_Zones"]["families"].as_object().unwrap();
        let mut families: Vec<_> = odds.iter().map(|(k, w)| (text_hash(k), w.as_f64().unwrap(), vec![], k.clone())).collect();
        for (i, v) in sources.iter().enumerate() {
            let f = v["family"].as_str().unwrap();
            let f = text_hash(if odds.contains_key(f) { f } else { "others" });
            let row = (text_hash(v["name"].as_str().unwrap()), v["weight"].as_f64().unwrap(), i as u8);
            families.iter_mut().find(|x| x.0 == f).unwrap().2.push(row);
        }

        let rows = |add: usize| {
            (0..=300)
                .map(|n| {
                    let mut c = vec![];
                    alias(&(0..n).map(|k| (k as u16, 1.0 / (k + add) as f64)).collect::<Vec<_>>(), &mut c);
                    c
                })
                .collect::<Vec<_>>()
        };
        let near = con["near"].as_array().unwrap().iter().map(|g| g.as_array().unwrap().iter().map(|w| concept[w.as_str().unwrap()]).collect::<Vec<_>>());
        let mut near_of: HashMap<u16, Vec<u16>> = HashMap::new();
        for g in near {
            for &a in &g {
                near_of.entry(a).or_default().extend(g.iter().filter(|b| **b != a));
            }
        }
        let ids = |v: &Value, k: &str| list(v, k).map(|w| concept[w]).collect::<Vec<_>>();
        let types = con["types"].as_object().unwrap().iter()
            .filter_map(|(k, v)| Some((k.clone(), Class { group: v["group"].as_str()?.to_string(), look: ids(v, "look"), of: ids(v, "of") })))
            .collect();
        let pairs = |v: &Value| v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
        let empty = Kind { any: false, n: 0, words: [0; 8], places: 0 };
        let mut n = Names {
            langs,
            zipf: rows(4),
            first: rows(1),
            dialects: vec![],
            popular: (0..4096).map(|k| (8.0 * libm::pow(60.0, k as f64 / 4096.0)) as u16).collect(),
            also: pairs(&con["also"]),
            adjective: group_of.iter().map(|g| ["colour", "quality"].contains(&groups[*g as usize].0.as_str())).collect(),
            noun: concepts.iter().map(|c| place.contains_key(c)).collect(),
            group_of,
            types,
            type_also: pairs(&con["types"]["also"]),
            type_not: list(&con["types"], "not").map(str::to_string).collect(),
            near: near_of,
            concepts,
            concept,
            place,
            groups,
            families,
            zones: vec![],
            centres: vec![],
            language_seed: read["_Zones"]["language_seed"].as_u64().unwrap_or(0),
            star_kind: empty,
            planet_kind: empty,
        };
        n.star_kind = n.kind(["star", "sun", "light", "fire"]);
        n.planet_kind = n.kind(["planet", "land", "sea"]);
        n.zones = (-CACHE..=CACHE).flat_map(|ix| (-CACHE..=CACHE).map(move |iy| (ix, iy))).map(|(ix, iy)| n.make_zone(ix, iy)).collect();
        let mut cells = vec![];
        for z in &mut n.zones {
            const DIALECT: u64 = text_hash("dialect");
            let (l, s) = (&n.langs[z.lang as usize], seed(&[GALAXY, DIALECT, z.ix as i64 as u64, z.iy as i64 as u64]));
            let mut from = 0;
            let rows: Vec<_> = l.first_sums.0.iter().map(|&(to, p)| {
                let like = libm::exp(1.6 * u01(seed(&[s, l.pieces[p as usize].hash])));
                let w = (to - from) as f64 * like;
                from = to;
                (p, w)
            }).collect();
            z.dialect = alias(&rows, &mut cells);
        }
        n.dialects = cells;
        n.centres = n.zones.iter().map(|z| [z.x, z.y]).collect();
        n
    }

    pub fn lang(&self, name: &str) -> Option<u8> {
        self.langs.iter().position(|l| l.name == name).map(|i| i as u8)
    }

    /// Which group of the odds in _Zones.json a language belongs to, and the name of the group
    pub fn family(&self, lang: u8) -> &str {
        &self.families.iter().find(|f| f.2.iter().any(|l| l.2 == lang)).unwrap().3
    }

    /// The meaning of a name in English
    pub fn meaning(&self, m: &Made) -> String {
        m.said.iter().filter(|c| **c != NONE).map(|c| self.concepts[*c as usize].as_str()).collect::<Vec<_>>().join(" ")
    }

    /// A kind from words for it, the best first
    pub fn kind<'a>(&self, words: impl IntoIterator<Item = &'a str>) -> Kind {
        let mut k = Kind { any: false, n: 0, words: [0; 8], places: 0 };
        for w in words {
            if w == "any" {
                k.any = true;
            } else if (k.n as usize) < k.words.len() {
                k.add(self.concept[w], self.place.get(w));
            }
        }
        k
    }

    /// The kind of one item. The last word before "with", "of", "in" often says it: "wave-shaped rock".
    /// `formula` is the kind that its formula gives.
    pub fn kind_of_item(&self, head: &str, formula: Kind) -> Kind {
        let last = head.rsplit(' ').next().unwrap_or("");
        let one = last.strip_suffix('s').unwrap_or(last);
        for w in [last, one] {
            let w = self.also.get(w).map_or(w, String::as_str);
            if let (Some(p), Some(&c), false) = (self.place.get(w), self.concept.get(w), formula.any) {
                let mut k = Kind { any: false, n: 0, words: [0; 8], places: 0 };
                k.add(c, Some(p));
                for &c in self.near.get(&c).into_iter().flatten().take(7) {
                    k.add(c, self.place.get(&self.concepts[c as usize]));
                }
                return k;
            }
        }
        formula
    }

    // ------------------------------------------------------------ zones

    fn pick_language(&self, s: u64) -> u8 {
        let f = &self.families[choose(s, &self.families.iter().map(|f| (f.0, f.1)).collect::<Vec<_>>())];
        f.2[choose(s, &f.2.iter().map(|l| (l.0, l.1)).collect::<Vec<_>>())].2
    }

    fn zone_seed(ix: i32, iy: i32) -> u64 {
        const Z: u64 = text_hash("zone");
        seed(&[GALAXY, Z, ix as i64 as u64, iy as i64 as u64])
    }
    /// The language of zone (ix, iy) with a language seed
    pub fn zone_language(&self, ix: i32, iy: i32, language_seed: u64) -> u8 {
        let s = Self::zone_seed(ix, iy);
        self.pick_language(if language_seed == 0 { s } else { seed(&[s, language_seed]) })
    }

    fn make_zone(&self, ix: i32, iy: i32) -> Zone {
        const MARKS: u64 = text_hash("marks");
        let s = Self::zone_seed(ix, iy);
        let u = u01(seed(&[s, MARKS]));
        Zone {
            x: (ix as f64 + 0.15 + 0.7 * u01(seed(&[s, 0]))) * ZONE,
            y: (iy as f64 + 0.15 + 0.7 * u01(seed(&[s, 1]))) * ZONE,
            lang: self.zone_language(ix, iy, self.language_seed),
            rate: if u < 0.55 { 0 } else if u < 0.85 { part(0.4) } else { u32::MAX },
            ix,
            iy,
            dialect: Span::default(),
        }
    }

    #[inline(always)]
    pub fn zone(&self, ix: i32, iy: i32) -> Zone {
        if ix.abs() <= CACHE && iy.abs() <= CACHE {
            self.zones[at(ix, iy)]
        } else {
            self.make_zone(ix, iy)
        }
    }

    /// The zone of a point in light years from the centre: the nearest zone centre. It is one of 25.
    pub fn zone_at(&self, x: f64, y: f64) -> Zone {
        let (cx, cy) = ((x / ZONE).floor() as i32, (y / ZONE).floor() as i32);
        let distance = |z: &[f64; 2]| (z[0] - x) * (z[0] - x) + (z[1] - y) * (z[1] - y);
        if cx.abs() < CACHE && cy.abs() < CACHE {
            const ROW: usize = 2 * CACHE as usize + 1;
            let from = at(cx - 1, cy - 1);
            let mut d = [0.0; 9];
            for i in 0..3 {
                let row: &[[f64; 2]; 3] = self.centres[from + i * ROW..][..3].try_into().unwrap();
                for j in 0..3 {
                    d[i * 3 + j] = distance(&row[j]);
                }
            }
            let mut best = 0;
            for i in 1..9 {
                best = std::hint::select_unpredictable(d[i] < d[best], i, best);
            }
            // a centre of the second ring is at least 1.15 zones away, so the first ring is nearly always enough
            if d[best] < (1.15 * ZONE) * (1.15 * ZONE) {
                return self.zones[from + best / 3 * ROW + best % 3];
            }
        }
        let mut best = (f64::INFINITY, 0, 0);
        for ix in cx - 2..=cx + 2 {
            for iy in cy - 2..=cy + 2 {
                let z = self.zone(ix, iy);
                let d = distance(&[z.x, z.y]);
                if d < best.0 {
                    best = (d, ix, iy);
                }
            }
        }
        self.zone(best.1, best.2)
    }

    /// The zone at the centre of a cell of L1 (side 10) or L2 (side 100)
    pub fn zone_of_cell(&self, cell: [u64; 3], side: u64) -> Zone {
        let w = WIDE / side as f64;
        self.zone_at((cell[0] as f64 + 0.5) * w - WIDE / 2.0, (cell[1] as f64 + 0.5) * w - WIDE / 2.0)
    }

    #[inline(always)]
    fn dialect(&self, zone: &Zone, lang: u8) -> &[Cell] {
        if zone.lang == lang && zone.dialect.len > 0 {
            zone.dialect.of(&self.dialects)
        } else {
            let l = &self.langs[lang as usize];
            l.first.of(&l.cells)
        }
    }

    // ------------------------------------------------------------ one name

    /// L1 and L2. The place itself is the number, so no two are equal, and nothing is searched. Returns
    /// the version number; 1 is not written.
    pub fn unique(&self, level: usize, cell: [u64; 3], i: u64, zone: &Zone, out: &mut Buf) -> u64 {
        const NAME: u64 = text_hash("name");
        let (side, size) = (10u64.pow(level as u32), SLOTS[level]);
        let slot = ((cell[0] * side + cell[1]) * side + cell[2]) * 8 + i;
        // near the golden ratio, so that neighbours sound different; no common factor with the size
        let mut step = (size as u128 * 618_033_988_749_894_848 / 1_000_000_000_000_000_000) as u64 | 1;
        while step % 5 == 0 {
            step += 2;
        }
        let l = &self.langs[zone.lang as usize];
        let s = seed(&[NAME, level as u64, slot]);
        let mut r = Reader { code: slot * step % size, lo: 0, hi: size };
        let end = &l.ends[l.end_sums.read(&mut r) as usize];
        let end_soft = l.pieces[end[0] as usize].soft;
        let mut lot = Rng::new(s, 21).below(SHAPES[level].iter().map(|x| x.0 as usize).sum()) as u32;
        let shape = SHAPES[level].iter().find(|x| { let hit = lot < x.0; lot = lot.wrapping_sub(x.0); hit }).unwrap().1;
        let words = 1 + (shape[1] > 0) as usize;
        let mut stem = Stem::EMPTY;
        for (w, &n) in shape[..words].iter().enumerate() {
            let last_word = w == words - 1;
            let mut p = l.first_sums.read(&mut r);
            stem.push(p);
            let n = if last_word { n } else { l.room(p, n) };
            let mut i = 1;
            while i < n || last_word && l.pieces[p as usize].soft == end_soft {
                p = l.read_after(!last_word && i == n - 1, p, &mut r);
                stem.push(p);
                i += 1;
            }
            if last_word {
                end.iter().for_each(|p| stem.push(*p));
            }
            stem.close();
        }
        l.write(&stem, zone.rate, s, out);
        let left = r.code - r.lo;
        if left > 0 {
            out.push(b" v.");
            out.number(left + 1);
        }
        left + 1
    }

    /// The name of all smaller things. `world` is the seed of the planet, for popular names.
    #[inline]
    pub fn free(&self, s: u64, style: Style, lang: u8, zone: &Zone, world: u64, kind: &Kind, out: &mut Buf) -> Made {
        let (rule, l) = (&RULES[style as usize], &self.langs[lang as usize]);
        let mut s = s;
        let mut r = Rng::new(s, 1);
        if rule.popular > 0 && r.chance(rule.popular) {
            let k = self.popular[r.below(self.popular.len())];
            s = seed(&[world, style as u64, k as u64]);
            r = Rng::new(s, 2);
        }
        if rule.meaning > 0 && r.chance(rule.meaning) {
            if let Some(said) = self.with_meaning(s, lang, zone, kind, out) {
                return Made { stem: Stem::EMPTY, said };
            }
        }
        let stem = l.sound(&mut Rng::new(s, 3), style as usize, self.dialect(zone, lang));
        l.write(&stem, zone.rate, s, out);
        Made { stem, said: [NONE; 4] }
    }

    /// A pattern of the language, filled with its words. The word for the thing itself fits the thing.
    fn with_meaning(&self, s: u64, lang: u8, zone: &Zone, kind: &Kind, out: &mut Buf) -> Option<[u16; 4]> {
        let (mut r, l) = (Rng::new(s, 4), &self.langs[lang as usize]);
        let cells = l.pattern_cells.of(&l.cells);
        let mut p = &l.patterns[pick(cells, &mut r) as usize];
        let mut tries = 0;
        while !(kind.any || p.free || p.says & kind.places != 0) {
            tries += 1;
            if tries == 12 {
                return None;        // Latin has no pattern for a star
            }
            p = &l.patterns[pick(cells, &mut r) as usize];
        }
        let mut word = |from, thing, r: &mut Rng| match from {
            _ if thing && !kind.any && kind.n > 0 => kind.words[pick(&self.first[kind.n as usize], r) as usize],
            Source::One(c) => c,
            Source::Group(g) => {
                let g = &self.groups[g as usize].1;
                g[pick(&self.zipf[g.len()], r) as usize]
            }
            _ => NONE,
        };
        Some(self.fill(&p.bits, p.late, lang, zone, &mut r, &mut word, out))
    }

    /// Write a pattern; `word` chooses the concept for a slot
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn fill(&self, bits: &[Bit], late: bool, lang: u8, zone: &Zone, r: &mut Rng, word: &mut impl FnMut(Source, bool, &mut Rng) -> u16, out: &mut Buf) -> [u16; 4] {
        let mut gender = u8::MAX;
        if late {
            // write it once to learn the noun, then again with the adjective that fits
            let (at, mut again) = (out.n, r.clone());
            self.fill_once(bits, lang, zone, &mut again, word, &mut gender, out);
            out.n = at;
        }
        self.fill_once(bits, lang, zone, r, word, &mut gender, out)
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn fill_once(&self, bits: &[Bit], lang: u8, zone: &Zone, r: &mut Rng, word: &mut impl FnMut(Source, bool, &mut Rng) -> u16, gender: &mut u8, out: &mut Buf) -> [u16; 4] {
        let l = &self.langs[lang as usize];
        let (at, rich) = (out.n, zone.rate > 0);
        let (mut said, mut n) = ([NONE; 4], 0);
        for b in bits {
            match *b {
                Bit::Fixed(f) => l.write_form(f, true, rich, out),
                Bit::Name { start } => {
                    let from = out.n;
                    let stem = l.sound(r, LENGTHS - 1, self.dialect(zone, lang));
                    l.write(&stem, 0, 0, out);
                    if !start {
                        out.b[from..out.n].make_ascii_lowercase();
                    }
                }
                Bit::Given { start } => l.write_form(l.given.of(&l.forms)[r.below(l.given.len as usize)], start, rich, out),
                Bit::Surname { start } => l.write_form(l.surnames.of(&l.forms)[r.below(l.surnames.len as usize)], start, rich, out),
                Bit::Word { from, bound, joined, start, thing } => {
                    let c = word(from, thing, r);
                    let forms = l.words[c as usize][bound as usize][joined as usize];
                    let mut f = forms.start as usize + pick(&self.zipf[forms.len as usize], r) as usize;
                    if !l.gender.is_empty() {
                        if self.adjective[c as usize] {
                            if matches!(*gender, 1 | 2) {
                                f = l.agree[f][*gender as usize - 1] as usize;
                            }
                        } else if *gender == u8::MAX && (matches!(from, Source::Thing) || self.noun[c as usize]) {
                            *gender = l.gender[f];
                        }
                    }
                    l.write_form(l.forms[f], start, rich, out);
                    if n < 4 {
                        said[n] = c;
                        n += 1;
                    }
                }
            }
        }
        out.capital(at);
        said
    }

    // ------------------------------------------------------------ types of animal, plant and weather

    /// The local name of a type. `home` is the seed of the planet (for weather: of the region), so all
    /// ash gulls of one planet have one name, and nothing is stored.
    #[inline]
    pub fn type_name(&self, home: u64, item: u64, mix: Mix, zone: &Zone, t: &Type, out: &mut Buf) -> (u8, Made) {
        const TYPE: u64 = text_hash("type");
        let s = seed(&[home, TYPE, item]);
        let (lang, _) = self.step(mix, s, Style::Type, zone);
        if !Rng::new(s, 1).chance(RULES[Style::Type as usize].meaning) {
            let l = &self.langs[lang as usize];
            let stem = l.sound(&mut Rng::new(s, 3), Style::Type as usize, self.dialect(zone, lang));
            l.write(&stem, zone.rate, s, out);
            return (lang, Made { stem, said: [NONE; 4] });
        }
        let (mut r, l) = (Rng::new(s, 4), &self.langs[lang as usize]);
        // a pattern that can use a word of the item is better: try three times
        let (mut bits, mut late) = (&l.types[0].0, &false);
        for _ in 0..3 {
            (bits, late) = { let t = &l.types[pick(l.type_cells.of(&l.cells), &mut r) as usize]; (&t.0, &t.1) };
            let good = |b: &Bit| matches!(b, Bit::Word { from: Source::Look, .. } if !t.look[0].is_empty())
                || matches!(b, Bit::Word { from: Source::Of, .. } if !t.of[0].is_empty());
            if bits.iter().any(good) {
                break;
            }
        }
        let thing = t.things[pick(&self.first[t.things.len()], &mut r) as usize];
        let mut side = NONE;
        let mut word = |from, _, r: &mut Rng| {
            let lists = match from {
                Source::Look => &t.look,
                Source::Of => &t.of,
                _ => return thing,
            };
            let list = &lists[(lists[0].is_empty() || r.chance(part(0.25))) as usize];
            let mut k = r.below(list.len());
            if list[k] == thing {
                k = (k + 1) % list.len();
            }
            side = list[k];
            side
        };
        let said = self.fill(bits, *late, lang, zone, &mut r, &mut word, out);
        // the meaning in the order of English
        let made = if said[1] == NONE { said } else { [side, thing, NONE, NONE] };
        (lang, Made { stem: Stem::EMPTY, said: made })
    }

    /// Reads "animal; wing, bird" of a formula. None: this item has no local name. `head` is the part of the
    /// item name that says what it is.
    pub fn type_of_item(&self, item: &str, head: &str, spec: &str) -> Option<Type> {
        let mut parts = spec.split(';').map(|p| p.split([',', ' ']).filter(|w| !w.is_empty()).collect::<Vec<_>>());
        let (class, things, only) = (&self.types[parts.next()?[0]], parts.next()?, parts.next());
        const APART: [&str; 19] = ["with", "that", "of", "at", "on", "under", "over", "by", "from", "like", "as", "which", "who", "behind", "to", "for", "between", "after", "round"];
        if only.is_some_and(|o| !item.split([' ', '-', ',', '\'']).any(|w| o.contains(&w))) {
            return None;
        }
        let mut t = Type {
            things: things.iter().map(|w| self.concept[*w]).collect(),
            look: [vec![], class.look.clone()],
            of: [vec![], class.of.clone()],
        };
        let last = head.rsplit([' ', '-']).next().unwrap_or("");
        // (word, does it tell about the whole thing). In "serpent with small wings" only the wings are small, and
        // in "blue-leg centipede" only the legs are blue. "Milk-white" and "fog, orange and thick" are for the whole.
        let (mut words, mut whole) = (vec![], true);
        let raw: Vec<&str> = item.split(' ').collect();
        for (i, w) in raw.iter().enumerate() {
            let one = w.trim_end_matches(',');
            if APART.contains(&one) {
                whole = false;
            } else if one == "in" {
                whole = !raw.get(i + 1).is_some_and(|n| ["a", "an", "the", "its"].contains(n));
            }
            let parts: Vec<&str> = one.split(['-', '\'']).collect();
            words.extend(parts.iter().enumerate().map(|(k, p)| (*p, whole && k == parts.len() - 1)));
            whole |= w.ends_with(',');
        }
        for (w, whole) in words {
            if ["no", "not", "without", "never", "but"].contains(&w) {
                break;
            }
            let forms = [Some(w), w.strip_suffix('s'), w.strip_suffix("ed")];
            let Some(c) = forms.into_iter().flatten().find_map(|w| {
                let w = self.type_also.get(w).map_or(w, String::as_str);
                self.concept.get(w).filter(|_| !self.type_not.contains(w)).copied()
            }) else { continue };
            let group = self.group_of[c as usize];
            if w == last && self.groups[group as usize].0 == class.group || t.things.contains(&c) {
                t.things.retain(|x| *x != c);
                if w == last {
                    t.things = vec![c];
                } else {
                    t.things.insert(0, c);
                }
                continue;
            }
            let to = match self.groups[group as usize].0.as_str() {
                "colour" | "quality" if whole => &mut t.look[0],
                "terrain" | "water" | "sky" | "built" | "plant" | "animal" | "material" | "person" | "body" | "thing" => &mut t.of[0],
                _ => continue,
            };
            if !to.contains(&c) {
                to.push(c);
            }
        }
        Some(t)
    }

    /// Planet n (0, 1, ...) of a star. 6 of 10 take the stem of the star and one of the unique endings, a
    /// different one for each n. So the planets of a star differ, for as long as there are endings.
    #[allow(clippy::too_many_arguments)]
    pub fn planet(&self, s: u64, n: usize, lang: u8, zone: &Zone, s_star: u64, star_lang: u8, star: &Stem, out: &mut Buf) -> Made {
        let l = &self.langs[lang as usize];
        if lang == star_lang && !star.is_empty() && n < l.ends.len() && Rng::new(s, 5).chance(part(0.6)) {
            let stem = l.child(s_star, star, n);
            if stem.piece[..stem.n as usize] != star.piece[..star.n as usize] {
                l.write(&stem, zone.rate, s, out);
                return Made { stem, said: [NONE; 4] };
            }
        }
        self.free(s, Style::Planet, lang, zone, 0, &self.planet_kind, out)
    }

    /// The name after the star alone, for the check
    pub fn planet_of(&self, lang: u8, s_star: u64, star: &Stem, n: usize, out: &mut Buf) {
        let l = &self.langs[lang as usize];
        if !star.is_empty() {
            l.write(&l.child(s_star, star, n), 0, 0, out);
        }
    }

    // ------------------------------------------------------------ drift

    /// A foreign language: 60 % from a zone next door, else any
    #[cold]
    fn other(&self, r: &mut Rng, zone: &Zone) -> u8 {
        if r.chance(part(0.6)) {
            let (dx, dy) = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)][r.below(8)];
            self.zone(zone.ix + dx, zone.iy + dy).lang
        } else {
            self.pick_language(r.next())
        }
    }

    /// Returns the language of this name, and the mix for the children
    #[inline]
    pub fn step(&self, mix: Mix, s: u64, style: Style, zone: &Zone) -> (u8, Mix) {
        let (rule, mut r) = (&RULES[style as usize], Rng::new(s, 6));
        if r.chance(rule.drift) {
            let new = self.other(&mut r, zone);
            return (new, Mix { main: mix.main, guest: new, share: part(0.3) + (r.next() >> 32) as u32 / 5 * 2 });
        }
        if r.chance(rule.foreign) {
            return (self.other(&mut r, zone), mix);
        }
        (if r.chance(mix.share) { mix.guest } else { mix.main }, mix)
    }
}

impl Kind {
    fn add(&mut self, concept: u16, place: Option<&u8>) {
        self.words[self.n as usize] = concept;
        self.n += 1;
        self.places |= place.map_or(0, |p| 1 << p);
    }
}

impl Lang {
    pub fn has_swaps(&self) -> bool {
        !self.swaps.is_empty()
    }

    fn read_after(&self, last: bool, before: u16, r: &mut Reader) -> u16 {
        let a = &self.after_sums[last as usize][before as usize];
        let common = &self.common_sums[last as usize][!self.pieces[before as usize].soft as usize];
        let near = a.near.total();
        let total = near + common.total() - a.gone_width;
        let x = r.at(total);
        let (from, to, id) = if x < near {
            a.near.find(x)
        } else {
            let mut gone = 0;
            for &(at, width) in &a.gone {
                if x - near + gone < at {
                    break;
                }
                gone += width;
            }
            let (from, to, id) = common.find(x - near + gone);
            (near + from - gone, near + to - gone, id)
        };
        r.take(from, to, total);
        id
    }

    fn child(&self, s_star: u64, star: &Stem, n: usize) -> Stem {
        let end = &self.ends[(Rng::new(s_star, 7).below(self.ends.len()) + n) % self.ends.len()];
        let mut stem = *star;
        let word = if star.words > 1 { star.end[star.words as usize - 2] } else { 0 };
        if stem.n - word > 2 {
            stem.n -= 1;
        }
        let last = stem.piece[stem.n as usize - 1];
        if self.pieces[last as usize].soft == self.pieces[end[0] as usize].soft {
            if stem.n - word > 2 {
                stem.n -= 1;
            } else {
                stem.push(self.after[last as usize][0].top);
            }
        }
        stem.words -= 1;
        end.iter().for_each(|p| stem.push(*p));
        stem.close();
        stem
    }
}
