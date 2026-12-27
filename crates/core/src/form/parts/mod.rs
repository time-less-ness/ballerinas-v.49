//! Layer 3: parts that many bodies share: beaks, eyes, feet, crests, feathers, ears, horns, hoofs and paws.
//!
//! A part draws itself in its own space: it starts at the origin and points along +x, with +y up. Where a family
//! of parts differs only in numbers, it is a table, so a new beak is one line.

mod beak;
mod crest;
mod ear;
mod eye;
mod feather;
mod foot;
mod horn;
mod paw;

pub use beak::Beak;
pub use crest::Crest;
pub use eye::Eye;
pub use feather::feather;
pub use ear::Ear;
pub use foot::Foot;
pub use horn::{tusk, Horn};
pub use paw::{limb, Bones, Stance};
