//! From an item of the catalogue to its recipe and its plan. This runs once, when the data loads.

use crate::form::inputs::*;
use crate::form::pen::Pen;
use crate::form::recipes::ALL;
use crate::form::{Pose, Recipe, Who, World};
use crate::seed::*;
use crate::{data_dir, read_json};
use serde_json::Value;
use std::collections::HashMap;

/// An item that has a recipe
pub struct Entry {
    pub name: String,
    pub group: String,
    pub lod: u32,
    /// Its number in `Level::items`
    pub item: u32,
    /// Its number in `recipes::ALL`
    pub recipe: u16,
    pub plan: Plan,
}

pub struct Library {
    pub items: Vec<Entry>,
    /// Items whose formula is not in Rust yet
    pub waiting: usize,
    /// (item, what is wrong)
    pub faults: Vec<String>,
}

/// The part of a name that says what it is: "seal with a glass ball" -> "seal"
fn head(item: &str) -> &str {
    const STOP: [&str; 19] = ["with", "of", "in", "on", "at", "that", "like", "from", "for", "by", "under", "over", "after", "before", "made", "to", "and", "who", "which"];
    let mut end = item.find(',').unwrap_or(item.len());
    for (i, _) in item.match_indices(' ') {
        let word = item[i + 1..].split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
        if i < end && STOP.contains(&word) {
            end = i;
        }
    }
    &item[..end]
}

fn has_word(text: &str, word: &str) -> bool {
    let edge = |c: Option<char>| c.map_or(true, |c| !c.is_alphanumeric());
    text.match_indices(word).any(|(i, _)| edge(text[..i].chars().last()) && {
        let after = &text[i + word.len()..];
        edge(after.chars().next()) || after.strip_prefix('s').is_some_and(|a| edge(a.chars().next()))
    })
}

/// The recipe for an item: a word in what it is, then a word anywhere, then its group, then the first recipe
/// of the formula. A longer word wins.
pub fn choose_recipe(item: &str, group: &str, formula: &str) -> Option<usize> {
    let (h, key) = (head(item), text_hash(item));
    let mine = || ALL.iter().enumerate().filter(|(_, r)| r.make.formula() == formula);
    let score = |r: &Recipe| {
        let best = |t: &str| r.words.iter().filter(|w| has_word(t, w)).map(|w| w.len()).max();
        best(h).map(|n| 200 + n).or_else(|| best(item).map(|n| 100 + n)).unwrap_or(if r.groups.contains(&group) { 50 } else { 0 })
    };
    let top = mine().map(|(_, r)| score(r)).max()?;
    if top == 0 {
        return mine().next().map(|(i, _)| i);
    }
    // several fit: each draws a lot, so a new recipe only takes the items that it wins
    mine().filter(|(_, r)| score(r) == top).min_by(|a, b| lot(key, text_hash(a.1.name), 1.0).total_cmp(&lot(key, text_hash(b.1.name), 1.0))).map(|(i, _)| i)
}

pub(crate) type Numbers = HashMap<String, Value>;

/// `wish`: smaller ranges from the recipe (the number of the input, low, high)
pub(crate) fn plan(item: &str, formula: &str, specs: &[&Spec], wish: &[(usize, f32, f32)], group: &Numbers, words: &[(String, Numbers)], own: &Numbers, faults: &mut Vec<String>) -> Plan {
    let find = |n: &str| specs.iter().position(|s| s.name == n);
    let (mut fixed, mut range) = (HashMap::new(), HashMap::new());
    for (n, v) in group.iter().filter(|x| x.0 != "weight") {
        match (find(n), v.as_f64(), v.as_array()) {
            (Some(i), Some(x), _) => { fixed.insert(i, x as f32); }
            (Some(i), _, Some(a)) => { range.insert(i, (a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32)); }
            _ => faults.push(format!("{item}: the group sets {n}, but {} has no such input", formula)),
        }
    }
    // the recipe makes the range of the group smaller. If they do not meet, the group wins.
    for &(i, lo, hi) in wish {
        let old = range.get(&i).copied().unwrap_or((specs[i].lo, specs[i].hi));
        let new = (lo.max(old.0), hi.min(old.1));
        range.insert(i, if new.0 <= new.1 { new } else { old });
    }
    let text = format!(" {} ", head(item).replace('-', " "));
    for (_, sets) in words.iter().filter(|(w, _)| text.contains(&format!(" {w} "))) {
        for (n, v) in sets {
            if let (Some(i), Some(x)) = (find(n), v.as_f64()) {
                if (specs[i].lo..=specs[i].hi).contains(&(x as f32)) {
                    fixed.insert(i, x as f32);
                }
            }
        }
    }
    for (n, v) in own.iter().filter(|x| x.0 != "weight") {
        match (find(n), v.as_f64()) {
            (Some(i), Some(x)) => { fixed.insert(i, x as f32); }
            _ => faults.push(format!("{item} sets {n}, but {} has no such input", formula)),
        }
    }
    let mut p = Plan { item: text_hash(item), fixed: fixed.into_iter().map(|(i, x)| (In(i as u16), x)).collect(), range: range.into_iter().map(|(i, (a, b))| (In(i as u16), a, b)).collect() };
    p.fixed.sort_by_key(|x| x.0 .0);
    p.range.sort_by_key(|x| x.0 .0);
    p
}

pub(crate) fn numbers(v: &Value) -> Numbers {
    v.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default()
}

/// Words in a name that set inputs, in the order of the file: a later word wins, as in devtools/check_docs.py
pub(crate) fn name_words() -> Vec<(String, Numbers)> {
    read_json(&data_dir().join("ObjectCatalogue/_NameWords.json"))["words"].as_object().unwrap().iter().map(|(w, s)| (w.clone(), numbers(s))).collect()
}

impl Recipe {
    fn specs(&self) -> (Vec<&'static Spec>, Vec<(usize, f32, f32)>) {
        let first = self.make.blocks()[0].len();
        let wish = self.set.iter().map(|r| (r.0 .0 as usize, r.1, r.2)).chain(self.coat.iter().map(|r| (r.0 .0 as usize + first, r.1, r.2)));
        (self.make.blocks().iter().flat_map(|b| b.iter()).collect(), wish.collect())
    }
}

impl Library {
    pub fn load() -> Self {
        let dir = data_dir().join("ObjectCatalogue");
        let words = name_words();
        let mut l = Library { items: vec![], waiting: 0, faults: vec![] };
        for lod in 0..28 {
            let mut count = 0;
            for g in read_json(&dir.join(format!("LOD-L{lod}.json")))["groups"].as_array().unwrap() {
                let (group, formula) = (g["name"].as_str().unwrap(), g["formula"].as_str().unwrap());
                let set = numbers(&g["set"]);
                for (name, own) in g["items"].as_object().unwrap() {
                    count += 1;
                    let Some(r) = choose_recipe(name, group, formula) else { l.waiting += 1; continue };
                    let (specs, wish) = ALL[r].specs();
                    let plan = plan(name, formula, &specs, &wish, &set, &words, &numbers(own), &mut l.faults);
                    l.items.push(Entry { item: count - 1, name: name.clone(), group: group.into(), lod, recipe: r as u16, plan });
                }
            }
        }
        l
    }
    pub fn find(&self, text: &str) -> Option<&Entry> {
        self.items.iter().find(|i| i.name == text).or_else(|| self.items.iter().find(|i| has_word(&i.name, text)))
    }
}

impl Entry {
    pub fn recipe(&self) -> &'static Recipe {
        &ALL[self.recipe as usize]
    }
    /// The size of the level in metres
    pub fn level(&self) -> f32 {
        10f32.powi(21 - self.lod as i32)
    }
    pub fn who(&self, world: &World, me: u64) -> Who {
        Who { kind: seed(&[world.seed, self.plan.item]), me }
    }
    pub fn values(&self, world: &World, me: u64) -> Values {
        resolve(self.recipe().make.blocks(), &self.plan, world.seed, me)
    }
    pub fn build(&self, world: &World, me: u64, pose: Pose, pen: &mut Pen) {
        self.recipe().make.build(&self.values(world, me), self.level(), world, self.who(world, me), pose, pen);
    }
}
