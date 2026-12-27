//! Layer 5: the recipes. A few lines each, all constants.
//!
//! ```text
//! "heron" ["heron", "bittern"] ["Wading birds"]      name, words in an item's name, catalogue groups
//!     { leg: 1.4, 2.0; neck: 0.9, 1.2; }             smaller ranges for the inputs of the body
//!     { contrast: 0.2, 0.8; }                        the same for COAT (animals only)
//!     { beak: &[Dagger], foot: &[Lily] };            other parts than `Parts::ANY`
//! ```
//! The first recipe of a formula is the one for items that nothing else fits. The compiler checks each name of
//! an input or a part; the test `recipes_fit` checks the ranges.

use super::{Make, Recipe};

mod bats;
mod birds;
mod flowers;
mod fronds;
mod fungi;
mod grasses;
mod lands;
mod strange_flyers;
mod succulents;
mod trees;
mod vines;
mod walkers;

/// Joins the files at compile time, so ALL is one flat list
const fn join<const N: usize>(lists: &[&'static [Recipe]]) -> [Recipe; N] {
    let mut out = [const { Recipe { name: "", words: &[], groups: &[], set: &[], coat: &[], make: Make::Terrain(super::bodies::terrain::Parts::ANY) } }; N];
    let (mut i, mut n) = (0, 0);
    while i < lists.len() {
        let mut j = 0;
        while j < lists[i].len() {
            // a bitwise copy of a constant that needs no drop
            out[n] = unsafe { std::ptr::read(&lists[i][j]) };
            (j, n) = (j + 1, n + 1);
        }
        i += 1;
    }
    out
}

const LISTS: &[&[Recipe]] = &[birds::LIST, bats::LIST, strange_flyers::LIST, trees::LIST, lands::LIST, grasses::LIST, fronds::LIST, succulents::LIST, flowers::LIST, fungi::LIST, walkers::LIST, vines::LIST];
/// The names of the lists, for menus
pub const FAMILIES: [&str; LISTS.len()] = ["birds", "bats", "strange flyers", "plants", "lands", "grasses", "ferns and palms", "succulents", "flowers", "fungi", "walkers", "vines"];

/// The number of the family of recipe `k`
pub fn family(k: usize) -> usize {
    let mut end = 0;
    LISTS.iter().position(|l| { end += l.len(); k < end }).expect("a recipe")
}

const COUNT: usize = { let (mut i, mut n) = (0, 0); while i < LISTS.len() { n += LISTS[i].len(); i += 1; } n };
pub static ALL: [Recipe; COUNT] = join(LISTS);

#[macro_export]
macro_rules! recipes {
    ($make:ident, $inputs:ident, $parts:ident; $($name:literal [$($w:literal),*] [$($g:literal),*]
        { $($i:ident: $lo:literal, $hi:literal;)* } $({ $($c:ident: $clo:literal, $chi:literal;)* } { $($part:ident: $value:expr),* })?;)*) => {
        pub const LIST: &[$crate::form::Recipe] = &[$($crate::form::Recipe {
            name: $name,
            words: &[$($w),*],
            groups: &[$($g),*],
            set: &[$(($inputs::$i, $lo as f32, $hi as f32)),*],
            coat: &[$($(($crate::form::Coat::$c, $clo as f32, $chi as f32)),*)?],
            make: $crate::form::Make::$make($parts { $($($part: $value,)*)? ..$parts::ANY }),
        }),*];
    };
}
