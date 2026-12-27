//! The parts of a screen. They know nothing of the galaxy: they show text and give back a choice.

mod ask;
mod finder;
mod look;
mod names;
mod panel;
mod pie;
mod shelf;

pub use ask::Ask;
pub use finder::{Finder, Row};
pub use look::{text, theme, ACCENT, FAINT, TEXT};
pub use names::NameTags;
pub use panel::Panel;
pub use pie::{letters, Pie, Slice};
pub use shelf::{Shelf, ShelfRow};

use std::cell::RefCell;
use std::rc::Rc;

/// What the person chose in the interface, for the next frame. A button must not call the program while the
/// program runs.
pub struct Inbox<T>(Rc<RefCell<Vec<T>>>);

impl<T> Default for Inbox<T> {
    fn default() -> Self {
        Inbox(Default::default())
    }
}
impl<T> Clone for Inbox<T> {
    fn clone(&self) -> Self {
        Inbox(self.0.clone())
    }
}
impl<T> Inbox<T> {
    pub fn put(&self, v: T) {
        self.0.borrow_mut().push(v);
    }
    pub fn take(&self) -> Vec<T> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}
