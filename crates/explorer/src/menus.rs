//! The pie menus: N, P and V, as in README 13.2.

use crate::command::{Cmd, Level};
use crate::view::*;
use ballerinas_core::weather::Kind;
use ballerinas_stage::scene::Hour;
use ballerinas_stage::ui::Slice;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Navigation,
    Level,
    Place,
    View,
    Show,
    Hour,
    Weather,
    Catalogue,
    Worlds,
    Maps,
}

/// What the notes in the menus tell
pub struct State<'a> {
    pub view: &'a View,
    pub labels: bool,
    pub card: bool,
    /// The pictures of data/GalaxyMap, and the one that the galaxy is drawn from
    pub maps: &'a [String],
    pub map: Option<&'a str>,
    /// On a land: one kind of weather all the time, or none
    pub weather: Option<Kind>,
}

impl Menu {
    #[cfg(test)]
    pub const ALL: [Menu; 10] = [Menu::Navigation, Menu::Level, Menu::Place, Menu::View, Menu::Show, Menu::Hour, Menu::Weather, Menu::Catalogue, Menu::Worlds, Menu::Maps];

    pub fn title(self) -> &'static str {
        match self {
            Menu::Navigation => "Navigation",
            Menu::Level => "Level",
            Menu::Place => "Place",
            Menu::View => "View",
            Menu::Show => "Show",
            Menu::Hour => "Light",
            Menu::Weather => "Weather",
            Menu::Catalogue => "Interest catalogue",
            Menu::Worlds => "Living World Explorer",
            Menu::Maps => "Galactic Maps",
        }
    }
    /// The menu that Backspace opens
    pub fn above(self) -> Option<Menu> {
        match self {
            Menu::Navigation | Menu::Place | Menu::View => None,
            Menu::Level => Some(Menu::Navigation),
            Menu::Show | Menu::Hour | Menu::Weather => Some(Menu::View),
            Menu::Catalogue | Menu::Worlds | Menu::Maps => Some(Menu::Place),
        }
    }

    pub fn items(self, s: &State) -> Vec<(Slice, Cmd)> {
        let item = |label: &str, note: &str, cmd: Cmd| (Slice { label: label.into(), note: note.into(), deeper: matches!(cmd, Cmd::Open(_)) }, cmd);
        let on = |b: bool| if b { "on" } else { "off" };
        let this = |b: bool| if b { "now" } else { "" };
        match self {
            Menu::Navigation => vec![
                item("Level", "land to galaxy", Cmd::Open(Menu::Level)),
                item("Go back", "the view before", Cmd::Back),
            ],
            Menu::Level => Level::ALL.map(|l| item(l.label(), l.note(), Cmd::Level(l))).into(),
            Menu::Place => vec![
                item("Living World Explorer", &format!("no. {}", s.view.world), Cmd::Open(Menu::Worlds)),
                item("Fly in space", this(s.view.mode == Mode::Space), Cmd::Mode(Mode::Space)),
                item("Lands by name", "", Cmd::FindLand),
                item("Copy this view", "", Cmd::Copy),
                item("Interest catalogue", "views you keep", Cmd::Open(Menu::Catalogue)),
                item("Galactic Maps", s.map.unwrap_or("formula"), Cmd::Open(Menu::Maps)),
            ],
            // the pictures of data/GalaxyMap: a new start with the one chosen
            Menu::Maps => {
                let mut all = vec![item("Formula galaxy", this(s.map.is_none()), Cmd::Map(-1))];
                all.extend(s.maps.iter().take(11).enumerate().map(|(k, m)| item(m.trim_end_matches(".png").trim_end_matches(".PNG"), this(s.map == Some(m.as_str())), Cmd::Map(k as i32))));
                if s.maps.is_empty() {
                    all.push(item("No pictures", "put PNGs in data/GalaxyMap", Cmd::Map(-1)));
                }
                all
            }
            Menu::Worlds => vec![
                item(&format!("Next: No. {}", s.view.world.saturating_add(1)), "", Cmd::World(1)),
                item("Previous", "", Cmd::Back),
                item("Random", "", Cmd::RandomWorld),
                item("Closest", "", Cmd::Closest),
            ],
            Menu::View => vec![
                item("Show", s.view.mode.label(), Cmd::Open(Menu::Show)),
                item("Light", s.view.hour.name(), Cmd::Open(Menu::Hour)),
                item("Weather", s.weather.map_or("as it comes", Kind::name), Cmd::Open(Menu::Weather)),
                item("Now", "in space: the date of today", Cmd::Now),
                item("Movement", on(s.view.moves), Cmd::Moves),
                item("Card", on(s.card), Cmd::Card),
                item("Hide all text", "", Cmd::Bare),
                item("Names", on(s.labels), Cmd::Labels),
                item("Frame it", "", Cmd::Frame),
            ],
            Menu::Show => Mode::ALL.map(|m| item(m.label(), this(m == s.view.mode), Cmd::Mode(m))).into(),
            Menu::Hour => Hour::ALL.map(|h| item(&capital(h.name()), this(h == s.view.hour), Cmd::Hour(h))).into(),
            Menu::Weather => {
                let mut all = vec![item("As it comes", this(s.weather.is_none()), Cmd::Weather(None))];
                all.extend(Kind::ALL.map(|k| item(&capital(k.name()), this(s.weather == Some(k)), Cmd::Weather(Some(k)))));
                all
            }
            Menu::Catalogue => vec![
                item("Add to catalogue", "this view, with words of yours", Cmd::AddToCatalogue),
                item("View catalogue", "a list at the left", Cmd::ViewCatalogue),
            ],
        }
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballerinas_stage::ui::letters;

    #[test]
    fn each_item_has_a_letter() {
        let view = View { land: None, seed: 7, world: 0, me: 1, mode: Mode::Land, hour: Hour::Noon, moves: false, star: None, at: At::Planet, far: None, look: None, spot: None };
        let maps = ["eye.png".to_string(), "spiral.png".to_string()];
        let state = State { view: &view, labels: true, card: false, maps: &maps, map: Some("eye.png"), weather: None };
        for m in Menu::ALL {
            let items = m.items(&state);
            let names: Vec<&str> = items.iter().map(|i| i.0.label.as_str()).collect();
            assert!((2..=12).contains(&names.len()) && letters(&names).iter().all(Option::is_some), "{}", m.title());
            for (_, cmd) in items {
                if let Cmd::Open(below) = cmd {
                    assert_eq!(below.above(), Some(m));
                }
            }
        }
    }
}
