//! All that a person can do. Keys, menus and the robot give commands, and only `app` does them.

use crate::menus::Menu;
use crate::view::{Detail, Mode};
use ballerinas_core::weather::Kind;
use ballerinas_stage::scene::Hour;
use godot::global::Key;

/// Steps of the ladder from the ground to the galaxy
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Land,
    Planet,
    System,
    Stars,
    Clouds,
    Galaxy,
    Core,
    Hole,
}

impl Cmd {
    /// A step to another thing: its menu stays open, so the same letter goes on
    pub fn steps(self) -> bool {
        matches!(self, Cmd::Item(..) | Cmd::RandomItem(_) | Cmd::World(_) | Cmd::RandomWorld | Cmd::Closest | Cmd::Me(_))
    }
}

impl Level {
    pub const ALL: [Level; 8] = [Level::Land, Level::Planet, Level::System, Level::Stars, Level::Clouds, Level::Galaxy, Level::Core, Level::Hole];
    pub fn label(self) -> &'static str {
        match self {
            Level::Land => "Land",
            Level::Planet => "Planet",
            Level::System => "Star system",
            Level::Stars => "Near stars",
            Level::Clouds => "Clouds and arms",
            Level::Galaxy => "Galaxy",
            Level::Core => "Core",
            Level::Hole => "Black hole",
        }
    }
    /// About the size of the view
    pub fn note(self) -> &'static str {
        match self {
            Level::Land => "metres",
            Level::Planet => "10 000 km",
            Level::System => "some AU",
            Level::Stars => "50 ly",
            Level::Clouds => "1500 ly",
            Level::Galaxy => "100 000 ly",
            Level::Core => "50 ly",
            Level::Hole => "100 AU",
        }
    }
}

/// What lives. It is behind the pie menus "Explore fauna" and "Explore flora", and has no keys of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    Fauna,
    Flora,
}

impl Life {
    /// Its families in `recipes::FAMILIES`
    pub fn families(self) -> &'static [usize] {
        match self {
            Life::Fauna => &[0, 1, 2, 10],
            Life::Flora => &[3, 5, 6, 7, 8, 9],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Open(Menu),
    /// The next kind of animal or plant, world or individual, or the one before
    Item(Life, i64),
    World(i64),
    Me(i64),
    RandomItem(Life),
    RandomWorld,
    /// The nearest living world to what is selected, or to the middle of the view
    Closest,
    /// In space: the date of today
    Now,
    Mode(Mode),
    /// Fly to this level, from where you are
    Level(Level),
    Hour(Hour),
    /// On a land: one kind of weather all the time; none: as it comes
    Weather(Option<Kind>),
    Detail(Detail),
    /// On or off
    Moves,
    Labels,
    Card,
    Inputs,
    Bare,
    Help,
    /// The list of one family (`recipes::FAMILIES`)
    Find(usize),
    /// Go to the thing under the mouse
    Go,
    /// The view before this one
    Back,
    /// See all of it again
    Frame,
    Copy,
    Snapshot,
    /// In space: one level of detail nearer (1) or farther (-1), with the same thing in the middle
    Lod(i32),
    /// The interest catalogue
    AddToCatalogue,
    ViewCatalogue,
    /// Draw the galaxy from picture k of data/GalaxyMap; -1: the formula
    Map(i32),
}

/// A key, how the help shows it, what it does, and its text
pub struct Bind {
    pub key: Key,
    pub shows: &'static str,
    pub cmd: Cmd,
    pub text: &'static str,
}

const fn bind(key: Key, shows: &'static str, cmd: Cmd, text: &'static str) -> Bind {
    Bind { key, shows, cmd, text }
}

/// The help shows this table in this order
pub const KEYS: &[Bind] = &[
    bind(Key::N, "N", Cmd::Open(Menu::Navigation), "menu: explore fauna, explore flora, levels"),
    bind(Key::QUOTELEFT, "` or ~", Cmd::Open(Menu::Place), "menu: which world, the catalogue"),
    bind(Key::V, "V", Cmd::Open(Menu::View), "menu: how it looks"),
    bind(Key::KEY_1, "1", Cmd::Level(Level::Land), "level: stand on the land"),
    bind(Key::KEY_2, "2", Cmd::Level(Level::Planet), "level: the planet from space"),
    bind(Key::KEY_3, "3", Cmd::Level(Level::System), "level: the star and its planets"),
    bind(Key::KEY_4, "4", Cmd::Level(Level::Stars), "level: the near stars, 50 ly"),
    bind(Key::KEY_5, "5", Cmd::Level(Level::Clouds), "level: gas clouds, 1500 ly"),
    bind(Key::KEY_6, "6", Cmd::Level(Level::Galaxy), "level: the full galaxy"),
    bind(Key::KEY_7, "7", Cmd::Level(Level::Core), "level: the core, from 50 ly"),
    bind(Key::KEY_8, "8", Cmd::Level(Level::Hole), "level: the black hole"),
    bind(Key::G, "G", Cmd::Go, "go to the thing under the mouse (or click it)"),
    bind(Key::B, "B", Cmd::Back, "back: the view before"),
    bind(Key::O, "O", Cmd::Frame, "see all of it again"),
    bind(Key::SPACE, "Space", Cmd::Moves, "it moves, or it stands"),
    bind(Key::I, "I", Cmd::Card, "card"),
    bind(Key::TAB, "Tab", Cmd::Inputs, "all inputs"),
    bind(Key::H, "H", Cmd::Bare, "hide all text"),
    bind(Key::K, "K", Cmd::Snapshot, "save a picture in out/"),
    bind(Key::C, "C", Cmd::Copy, "copy the command for this view"),
    bind(Key::SLASH, "/", Cmd::Help, "this help"),
];

/// Help for what is not in the table: the hand, and the keys that are held down
pub const HAND: &[(&str, &str)] = &[
    ("- and + (=)", "in space: one level of detail out, in. Elsewhere hold: zoom"),
    ("Drag, two fingers, arrows", "turn"),
    ("Shift or right button", "pan"),
    ("Wheel, pinch, Ctrl", "zoom, to the thing under the mouse"),
    ("W S A D", "walk or fly. The speed follows the level"),
    ("R F", "up, down"),
    ("Shift, Ctrl (hold)", "10 times faster, slower"),
    ("Esc", "close"),
];

pub fn of_key(key: Key) -> Option<Cmd> {
    let key = match key { Key::QUESTION => Key::SLASH, Key::ASCIITILDE => Key::QUOTELEFT, k => k };
    KEYS.iter().find(|b| b.key == key).map(|b| b.cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_has_one_command() {
        let held = [Key::W, Key::A, Key::S, Key::D, Key::R, Key::F, Key::MINUS, Key::EQUAL];
        for (k, b) in KEYS.iter().enumerate() {
            assert!(KEYS[..k].iter().all(|a| a.key != b.key) && !held.contains(&b.key), "{}", b.shows);
        }
        assert_eq!(of_key(Key::QUESTION), Some(Cmd::Help));
        assert_eq!(of_key(Key::ASCIITILDE), of_key(Key::QUOTELEFT));
    }
}
