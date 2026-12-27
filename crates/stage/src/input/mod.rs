//! Mouse and trackpad. `hand` tells what a move means; `events` reads the events of Godot.

mod events;
mod hand;

pub use events::{Pointer, Sign};
pub use hand::{Act, Held};
