//! The items and formulas (section 6), as far as names need them.

pub mod library;

use crate::names::{Kind, Names, Type};
use crate::seed::*;
use rayon::prelude::*;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub struct Item {
    pub name: String,
    pub hash: u64,
    weight: f64,
    needs: u16,
    /// What a proper name of a thing on a planet says. None: such things have no proper name.
    pub kind: Option<Kind>,
    /// The types it can be (in `Types::pools`), if it takes a local name: one type, or all types of this world that
    /// could be meant by "bird at its door"
    pool: (u32, u32),
    /// Weather: its name belongs to a region, not to the planet
    pub weather: bool,
    /// Made by builders
    pub work: bool,
    /// A thing in space that takes a proper name: not an animal, and no weather
    pub in_space: bool,
}

/// A type of animal, plant or weather
pub struct Local {
    pub name: String,
    pub hash: u64,
    pub words: Type,
}

/// All types, and the lists of types for items that show one moment or a herd
#[derive(Default)]
pub struct Types {
    pub list: Vec<Local>,
    pools: Vec<u32>,
}

impl Types {
    /// The type of an item in its home (planet, region, star or zone). One seed and one look into a list.
    #[inline(always)]
    pub fn of(&self, item: &Item, home: u64) -> Option<&Local> {
        let (from, n) = item.pool;
        let k = match n {
            0 => return None,
            1 => 0,
            n => {
                const MOMENT: u64 = text_hash("moment");
                ((seed(&[home, MOMENT, item.hash]) >> 32) * n as u64 >> 32) as u32
            }
        };
        Some(&self.list[self.pools[(from + k) as usize] as usize])
    }
    /// How many types an item can be
    pub fn choices(&self, item: &Item) -> u32 {
        item.pool.1
    }
}

pub struct Level {
    pub items: Vec<Item>,
    /// All parts must be true; one word of a part is enough
    needs: Vec<Vec<Vec<Need>>>,
    /// The same as text, and the formula of each group
    asks: Vec<Vec<String>>,
    formulas: Vec<String>,
}

enum Need {
    Life(f64),
    Tech(f64),
    Word(String),
}

/// What is true at a place. A word that is not in `not` counts as true: such a spot is somewhere near.
pub struct Context<'a> {
    pub life: f64,
    pub tech: f64,
    pub not: &'a [&'a str],
}

pub fn formulas() -> HashMap<String, Value> {
    let dir = crate::data_dir().join("ObjectFormulas");
    let files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    files.par_iter()
        .flat_map_iter(|p| match crate::read_json(p)["formulas"].take() {
            Value::Object(o) => o.into_iter().collect::<Vec<_>>(),
            _ => vec![],
        })
        .collect()
}

/// The part of an item name that says what it is: "seal with a glass ball" -> "seal"
fn head(item: &str) -> &str {
    const STOP: [&str; 18] = ["with", "of", "in", "on", "at", "that", "like", "from", "for", "by", "under", "over", "after", "before", "made", "to", "and", "who"];
    let end = item.find(',').unwrap_or(item.len());
    let mut at = 0;
    for w in item[..end].split(' ') {
        if at > 0 && STOP.contains(&w) {
            return item[..at - 1].trim();
        }
        at += w.len() + 1;
    }
    &item[..end]
}

/// The words that show a moment (`_Moments.json`)
struct Moments {
    lists: HashMap<String, HashSet<String>>,
    herds: HashMap<String, String>,
    alike: HashMap<String, String>,
}

impl Moments {
    fn load() -> Self {
        let d = crate::read_json(&crate::data_dir().join("ObjectCatalogue/_Moments.json"));
        let map = |k: &str| d[k].as_object().unwrap().iter().map(|(a, b)| (a.clone(), b.as_str().unwrap().to_string())).collect();
        let lists = d.as_object().unwrap().iter().filter(|(_, v)| v.is_array())
            .map(|(k, v)| (k.clone(), v.as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect())).collect();
        Moments { lists, herds: map("herds"), alike: map("alike") }
    }
    fn has(&self, list: &str, w: &str) -> bool {
        self.lists[list].contains(w)
    }

    /// The words that name the type, if the item shows one moment: "paper bat asleep in a leaf" -> paper bat
    fn lead<'a>(&self, item: &'a str) -> Option<Vec<&'a str>> {
        let (mut words, mut moment) = (vec![], false);
        let raw: Vec<&str> = item.split(' ').collect();
        let mut k = 0;
        while k < raw.len() {
            let w = raw[k].trim_end_matches([',', '\'']);
            if self.has("drop", w) || self.has("stage", w) {
                moment = true;
                // "pair of lizards", "knot of mating snakes": the type comes after "of"
                if self.has("of", w) && raw.get(k + 1) == Some(&"of") {
                    k += 1;
                }
            } else if k > 0 && (self.has("place", w) || self.has("cut", w) || w == "in") {
                // "fish in black" is a look, "fish in a net" is a moment
                moment |= w != "in" || raw.get(k + 1).is_some_and(|n| ["a", "an", "the", "its"].contains(n));
                break;
            } else if self.has("of", w) && raw.get(k + 1) == Some(&"of") {
                moment = true;
                words.clear();
                k += 1;
            } else if ["with", "that", "which", "who", "like", "of", "for", "to", "from", "as", "when"].contains(&w) {
                break;              // a lasting mark of the type
            } else {
                words.push(w);
            }
            if raw[k].ends_with(',') {
                break;
            }
            k += 1;
        }
        moment.then_some(words)
    }
}

/// Gives each item its type or its list of types
fn find_types(names: &Names, formulas: &HashMap<String, Value>, levels: &mut [Level]) -> Types {
    let m = Moments::load();
    let spec = |f: &str| formulas[f]["type"].as_str();
    let single = |w: &str| m.alike.get(w).cloned().unwrap_or_else(|| w.strip_suffix('s').filter(|t| !t.ends_with('s')).unwrap_or(w).to_string());
    let mut all = Types::default();
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut add = |all: &mut Types, name: &str, formula: &str| -> Option<u32> {
        let key = format!("{name}|{}", if spec(formula)?.starts_with("weather") { "weather" } else { "" });
        if let Some(&k) = ids.get(&key) {
            return Some(k);
        }
        let words = names.type_of_item(name, head(name), spec(formula)?)?;
        all.list.push(Local { name: name.to_string(), hash: text_hash(name), words });
        ids.insert(key, all.list.len() as u32 - 1);
        Some(all.list.len() as u32 - 1)
    };
    // first the plain types. [formula] -> (needs, last word, type)
    type Row = (Vec<String>, String, u32);
    let mut plain: HashMap<String, Vec<Row>> = HashMap::new();
    let mut later = vec![];
    for (n, l) in levels.iter_mut().enumerate() {
        for k in 0..l.items.len() {
            let i = &l.items[k];
            let (formula, needs) = (l.formulas[i.needs as usize].clone(), l.asks[i.needs as usize].clone());
            let Some(s) = spec(&formula) else { continue };
            if s == "herd" {
                later.push((n, k, formula, needs, vec![]));
                continue;
            }
            if !s.starts_with("weather") {
                if let Some(lead) = m.lead(&i.name) {
                    let lead = lead.into_iter().map(str::to_string).collect();
                    later.push((n, k, formula, needs, lead));
                    continue;
                }
            }
            if let Some(t) = add(&mut all, &i.name.clone(), &formula) {
                let last = single(head(&i.name).rsplit(' ').next().unwrap_or(""));
                plain.entry(formula).or_default().push((needs, last, t));
                l.items[k].pool = (all.pools.len() as u32, 1);
                all.pools.push(t);
            }
        }
    }
    let mut done: HashMap<(String, Vec<String>, String), (u32, u32)> = HashMap::new();
    for (n, k, formula, needs, lead) in later {
        let name = levels[n].items[k].name.clone();
        let (formula, word) = if spec(&formula) == Some("herd") {
            let hit = name.split([' ', '-', '\'', ',']).find_map(|w| m.herds.get(w).map(|f| (f.clone(), single(w))));
            hit.unwrap_or(("WALKER".to_string(), String::new()))
        } else if lead.len() > 1 || lead.len() == 1 && !plain.get(&formula).is_some_and(|rows| rows.iter().any(|r| r.1 == single(&lead[0]))) {
            // "paper bat", or one word that no plain type has: "cuttlefish"
            if let Some(t) = add(&mut all, &lead.join(" "), &formula) {
                levels[n].items[k].pool = (all.pools.len() as u32, 1);
                all.pools.push(t);
            }
            continue;
        } else {
            (formula, lead.first().map(|w| single(w)).unwrap_or_default())
        };
        let key = (formula, needs, word);
        if !done.contains_key(&key) {
            let rows = plain.get(&key.0).map(Vec::as_slice).unwrap_or(&[]);
            // a type that can live where the item is; best one of the same word
            let lives = |r: &&Row| r.0.iter().all(|a| key.1.contains(a));
            let mut found: Vec<u32> = rows.iter().filter(lives).filter(|r| r.1 == key.2).map(|r| r.2).collect();
            if found.is_empty() {
                found = rows.iter().filter(|r| r.1 == key.2).map(|r| r.2).collect();
            }
            if found.is_empty() {
                found = rows.iter().filter(lives).map(|r| r.2).collect();
            }
            if found.is_empty() {
                found = rows.iter().map(|r| r.2).collect();
            }
            done.insert(key.clone(), (all.pools.len() as u32, found.len() as u32));
            all.pools.extend(found);
        }
        levels[n].items[k].pool = done[&key];
    }
    all
}

pub fn levels(names: &Names, formulas: &HashMap<String, Value>) -> (Vec<Level>, Types) {
    let called: HashMap<&str, Kind> = formulas.iter()
        .filter_map(|(k, f)| Some((k.as_str(), names.kind(f["called"].as_array()?.iter().filter_map(Value::as_str)))))
        .collect();
    let mut levels: Vec<Level> = (0..28).into_par_iter()
        .map(|n| {
            let d = crate::read_json(&crate::data_dir().join(format!("ObjectCatalogue/LOD-L{n}.json")));
            let mut level = Level { items: vec![], needs: vec![], asks: vec![], formulas: vec![] };
            for g in d["groups"].as_array().unwrap() {
                let family = formulas[g["formula"].as_str().unwrap()]["family"].as_str().unwrap_or("");
                let local = formulas[g["formula"].as_str().unwrap()]["type"].as_str();
                let formula = called.get(g["formula"].as_str().unwrap());
                level.formulas.push(g["formula"].as_str().unwrap().to_string());
                level.asks.push(g["needs"].as_str().unwrap_or("").split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect());
                level.needs.push(g["needs"].as_str().unwrap_or("").split(',').filter(|p| !p.trim().is_empty())
                    .map(|p| p.split(" or ").map(|w| {
                        let w = w.trim();
                        match w.split_once(' ') {
                            Some(("life", v)) => Need::Life(v.parse().unwrap()),
                            Some(("tech", v)) => Need::Tech(v.parse().unwrap()),
                            _ => Need::Word(w.to_string()),
                        }
                    }).collect()).collect());
                let base = g["set"]["weight"].as_f64().unwrap_or(1.0);
                for (item, own) in g["items"].as_object().unwrap() {
                    level.items.push(Item {
                        name: item.clone(),
                        hash: text_hash(item),
                        weight: own["weight"].as_f64().unwrap_or(base),
                        needs: level.needs.len() as u16 - 1,
                        kind: formula.map(|f| names.kind_of_item(head(item), *f)),
                        pool: (0, 0),
                        weather: local.is_some_and(|t| t.starts_with("weather")),
                        work: family.starts_with("Works"),
                        in_space: !["Animals", "Plants and like", "Weather, liquid and light"].contains(&family),
                    });
                }
            }
            level
        })
        .collect();
    let types = find_types(names, formulas, &mut levels);
    (levels, types)
}

impl Level {
    /// The needs of item number `k` as text: one part for each comma ("cold or mountain")
    pub fn needs_of(&self, k: usize) -> &[String] {
        &self.asks[self.items[k].needs as usize]
    }
    /// The items with the best lots, the best first (section 3.3)
    pub fn draw(&self, s: u64, count: usize, c: &Context) -> Vec<&Item> {
        let fits: Vec<bool> = self.needs.iter()
            .map(|all| all.iter().all(|any| any.iter().any(|n| match n {
                Need::Life(v) => c.life >= *v,
                Need::Tech(v) => c.tech >= *v,
                Need::Word(w) => !c.not.contains(&w.as_str()),
            })))
            .collect();
        let mut lots: Vec<(f64, &Item)> = self.items.iter()
            .filter(|i| i.weight > 0.0 && fits[i.needs as usize])
            .map(|i| (lot(s, i.hash, i.weight), i))
            .collect();
        let count = count.min(lots.len());
        if count < lots.len() {
            lots.select_nth_unstable_by(count, |a, b| a.0.total_cmp(&b.0));
        }
        lots.truncate(count);
        lots.sort_by(|a, b| a.0.total_cmp(&b.0));
        lots.into_iter().map(|l| l.1).collect()
    }
}
