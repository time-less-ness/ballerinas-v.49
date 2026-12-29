//! What is on the screen. A view is a few numbers, and the same numbers give the same picture.

use crate::hud::length;
use ballerinas_core::biome::{Biome, Landing};
use ballerinas_core::galaxy::{Galaxy, Living};
use ballerinas_core::atlas::{Atlas, Thing};
use ballerinas_core::place::Place;
use ballerinas_core::space::suns::{Sun, SUNLIKE};
use ballerinas_core::space::Spot;
use ballerinas_core::time::Time;
use ballerinas_stage::scene::{Goal, Hour, Shown};
use ballerinas_core::weather::Kind;
use glam::{DVec2, DVec3};

/// Things in a line-up
const MANY: u64 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One thing
    One,
    /// One kind on 15 worlds
    Worlds,
    /// 15 of one kind on one world
    Folk,
    /// 15 kinds with the same recipe
    Kinds,
    /// Stand on the land
    Land,
    /// From over a planet to the full galaxy
    Space,
}

/// What a view of space looks at
#[derive(Clone, Debug, PartialEq)]
pub enum At {
    /// The planet with life
    Planet,
    /// A planet or a moon of the star: "b5", "b5.1"
    Body(String),
    Star,
    Core,
    /// Light years from the centre
    Point([f64; 3]),
}

impl At {
    pub fn read(t: &str) -> Option<At> {
        Some(match t {
            "planet" => At::Planet,
            "star" => At::Star,
            "core" => At::Core,
            _ if t.starts_with('b') => {
                let ok = t[1..].split('.').count() <= 2 && t[1..].split('.').all(|n| n.parse::<u8>().is_ok_and(|n| n > 0));
                return ok.then(|| At::Body(t.into()));
            }
            _ => {
                let v: Vec<f64> = t.split(',').map(|n| n.parse().ok().filter(|v: &f64| v.abs() <= 60_000.0)).collect::<Option<_>>()?;
                At::Point(v.try_into().ok()?)
            }
        })
    }
    pub fn text(&self) -> String {
        match self {
            At::Planet => "planet".into(),
            At::Star => "star".into(),
            At::Core => "core".into(),
            At::Body(b) => b.clone(),
            At::Point(p) => p.map(|v| format!("{v}")).join(","),
        }
    }
}

impl Mode {
    pub const ALL: [Mode; 6] = [Mode::One, Mode::Worlds, Mode::Folk, Mode::Kinds, Mode::Land, Mode::Space];
    /// For --mode
    pub fn name(self) -> &'static str {
        match self { Mode::One => "one", Mode::Worlds => "worlds", Mode::Folk => "folk", Mode::Kinds => "kinds", Mode::Land => "land", Mode::Space => "space" }
    }
    /// The mode that shows an animal or a plant that was chosen: space has none to show
    pub fn of_things(self) -> Mode {
        if self == Mode::Space { Mode::One } else { self }
    }
    /// For menus
    pub fn label(self) -> &'static str {
        match self {
            Mode::One => "One thing",
            Mode::Worlds => "Many worlds",
            Mode::Folk => "Individuals",
            Mode::Kinds => "Kinds like it",
            Mode::Land => "Stand on the land",
            Mode::Space => "Fly in space",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    High,
    Medium,
    Low,
}

impl Detail {
    pub const ALL: [Detail; 3] = [Detail::High, Detail::Medium, Detail::Low];
    pub fn name(self) -> &'static str {
        match self { Detail::High => "high", Detail::Medium => "medium", Detail::Low => "low" }
    }
    /// Pixels for the smallest detail
    pub fn pixels(self) -> f32 {
        match self { Detail::High => 1.0, Detail::Medium => 2.5, Detail::Low => 8.0 }
    }
}

/// What else is on the screen, for the line that opens the view again
#[derive(Clone, Debug, Default)]
pub struct Extra {
    /// The title of the thing that the card is about: the last one that was clicked or that the view came to
    pub select: Option<String>,
    /// The date in space: where the planets are
    pub date: Time,
    pub card: bool,
    pub bare: bool,
    /// The picture that the galaxy is drawn from (data/GalaxyMap)
    pub map: Option<String>,
    /// On a land: where one stands
    pub stand: Option<Stand>,
}

/// Where one stands on a land, where one looks, and when
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Metres from the corner of the land
    pub at: DVec2,
    /// Yaw and pitch in degrees
    pub look: (f32, f32),
    /// Metres of the eyes over the ground
    pub eyes: f32,
    /// The clock of the land in seconds: the weather, the wind and the animals follow it
    pub clock: f64,
    /// The date: where the moons are
    pub date: Time,
    /// The time of the day, 0 to 1
    pub day: f32,
    /// The weather that the menu holds
    pub weather: Option<Kind>,
}

/// The kind that shows when nobody chose one. A land needs no kind: there it is as if there were none.
pub const FIRST: &str = "ash gull";

/// The time of the day as 17:34:12, and back to a part of the day
pub fn day_text(part: f32) -> String {
    let s = (part.rem_euclid(1.0) as f64 * 86400.0).round() as u32 % 86400;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
pub fn day_read(t: &str) -> Option<f32> {
    let n: Vec<u32> = t.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let (h, m, s) = match n[..] { [h, m] => (h, m, 0), [h, m, s] => (h, m, s), _ => return None };
    (h < 24 && m < 60 && s < 60).then(|| ((h * 3600 + m * 60 + s) as f64 / 86400.0) as f32)
}

/// A distance in the unit that fits, with all its digits: `ladder::read` gives the same number
fn distance(m: f64) -> String {
    use ballerinas_core::space::{AU, LIGHT_YEAR};
    if m >= 0.01 * LIGHT_YEAR { format!("{}ly", m / LIGHT_YEAR) } else if m >= 0.01 * AU { format!("{}au", m / AU) } else { format!("{}km", m / 1e3) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// The number of the kind in `library.items`
    pub item: usize,
    /// World number `world` of the run `seed`
    pub seed: u64,
    pub world: u64,
    /// Which one of the kind
    pub me: u64,
    pub mode: Mode,
    pub hour: Hour,
    pub moves: bool,
    /// The address of a star (README 4). None: the star of the world.
    pub star: Option<String>,
    /// For `Mode::Space`: the target, the distance in metres, and the direction (yaw and pitch in degrees)
    pub at: At,
    pub far: Option<f64>,
    pub look: Option<(f64, f64)>,
    /// For `Mode::Land`: the place on the planet, latitude and longitude in degrees. None: a good place.
    pub spot: Option<[f32; 2]>,
}

/// The hour of the day from 0 to 1 (0.5 noon), and back
pub fn hour_part(h: Hour) -> f32 {
    match h { Hour::Morning => 0.33, Hour::Noon => 0.5, Hour::Evening => 0.72, Hour::Night => 0.02 }
}
pub fn hour_of(part: f32) -> Hour {
    match part { p if !(0.24..0.79).contains(&p) => Hour::Night, p if p < 0.42 => Hour::Morning, p if p < 0.62 => Hour::Noon, _ => Hour::Evening }
}

impl View {
    /// The things to show, and the place of the first one. For `Mode::Land` it is the land.
    pub fn things<'a>(&self, atlas: &'a Atlas) -> (Place, Vec<Shown<'a>>) {
        let here = self.place(atlas);
        let things = match self.mode {
            Mode::One | Mode::Space => {
                let thing = atlas.thing(self.item, &here, self.me);
                vec![Shown { label: String::new(), thing }]
            }
            Mode::Land => {
                let l = self.landing(atlas, &here);
                vec![Shown { label: String::new(), thing: atlas.thing(self.land(atlas, &here, &l.biome), &here, l.seed(self.me)) }]
            }
            Mode::Worlds => (0..MANY).map(|k| {
                let place = Place::random(atlas, self.seed, self.world + k);
                let thing = atlas.thing(self.item, &place, self.me);
                Shown { label: two_lines(&thing, &place.names.planet), thing }
            }).collect(),
            Mode::Folk => (0..MANY).map(|k| {
                let thing = atlas.thing(self.item, &here, self.me + k);
                Shown { label: format!("no. {}", self.me + k), thing }
            }).collect(),
            Mode::Kinds => self.kinds(atlas).into_iter().map(|k| {
                let thing = atlas.thing(k, &here, self.me);
                Shown { label: format!("{}, {}", two_lines(&thing, &thing.entry.name), length(2.0 * thing.reach())), thing }
            }).collect(),
        };
        (here, things)
    }
    fn own_star(&self, g: &Galaxy) -> Option<(Sun, Option<Living>)> {
        let sun = g.sun(self.star.as_ref()?)?;
        let life = (sun.band == SUNLIKE && sun.mass < 1.3).then(|| g.living(&sun.star())).flatten();
        Some((sun, life))
    }
    /// The living planet: that of the star, or that of the world number
    pub fn place(&self, atlas: &Atlas) -> Place {
        match self.own_star(&atlas.galaxy) {
            Some((sun, Some(life))) => Place::new(atlas, sun.star(), life),
            _ => Place::random(atlas, self.seed, self.world),
        }
    }
    /// Where a view of space goes
    pub fn goal(&self, atlas: &Atlas) -> Goal {
        let g = &atlas.galaxy;
        let own = if matches!(self.at, At::Core | At::Point(_)) { None } else { self.own_star(g) };
        let (sun, life) = match own {
            Some((sun, life)) => (sun, life.map(|l| l.index)),
            None if matches!(self.at, At::Core) => return Goal::Point(Spot::CORE, 50.0 * ballerinas_core::space::LIGHT_YEAR),
            None => match self.at {
                At::Point(p) => return Goal::Point(Spot::from_ly(DVec3::from(p)), 50.0 * ballerinas_core::space::LIGHT_YEAR),
                _ => { let p = Place::random(atlas, self.seed, self.world); (Sun::from_star(&p.star), Some(p.home.index)) }
            },
        };
        match (&self.at, life) {
            (At::Body(b), _) => Goal::Body(Box::new(sun), b.clone()),
            (At::Planet, Some(k)) => Goal::Body(Box::new(sun), format!("b{}", k + 1)),
            _ => Goal::Star(Box::new(sun), false),
        }
    }
    /// The view of one thing of a line-up
    pub fn pick(&self, atlas: &Atlas, k: usize) -> View {
        let mut v = View { mode: Mode::One, ..self.clone() };
        match self.mode {
            Mode::Worlds => v.world += k as u64,
            Mode::Folk => v.me += k as u64,
            Mode::Kinds => v.item = self.kinds(atlas)[k],
            Mode::One | Mode::Land | Mode::Space => {}
        }
        v
    }
    fn kinds(&self, atlas: &Atlas) -> Vec<usize> {
        let items = &atlas.library.items;
        let recipe = items[self.item].recipe;
        // this one first, then the next ones, round the end
        (0..items.len()).map(|k| (k + self.item) % items.len()).filter(|&k| items[k].recipe == recipe).take(MANY as usize).collect()
    }
    /// The place on the planet where the land is, and its biome
    pub fn landing(&self, atlas: &Atlas, here: &Place) -> Landing {
        Landing::new(&atlas.galaxy, here, self.spot, hour_part(self.hour))
    }
    /// The land under the feet: the item itself if it is a land that a person can walk on. Else a land whose form
    /// fits the biome: mountains where the planet is high, plains where it is green and low, tables in a desert.
    fn land(&self, atlas: &Atlas, here: &Place, b: &Biome) -> usize {
        let items = &atlas.library.items;
        let is_land = |k: usize| items[k].recipe().make.formula() == "TERRAIN" && (900.0..200_000.0).contains(&items[k].level());
        if is_land(self.item) {
            return self.item;
        }
        let (high, plain, desert) = (b.high.max(b.rock), b.green * (1.0 - b.high), b.desert());
        let score = |k: usize| {
            let e = &items[k];
            let form = match e.recipe().name {
                "plain" => 1.2 * plain + 0.5 * desert - high,
                "young mountains" => 2.5 * high - 0.6,
                "old mountains" => 1.2 * high,
                "table land" | "badlands" => 1.2 * desert - 0.2,
                _ => 0.5,
            };
            let needs = [-1.5, 0.0, 0.4][b.fits(atlas.levels[e.lod as usize].needs_of(e.item as usize)) as usize];
            form + needs + 0.8 * ballerinas_core::seed::u01(ballerinas_core::seed::seed(&[here.land, e.plan.item])) as f32
        };
        (0..items.len()).filter(|&k| is_land(k)).max_by(|&a, &b| score(a).total_cmp(&score(b))).expect("a land")
    }

    /// The kind that somebody chose. None: it is the first one of the program.
    pub fn chosen(&self, atlas: &Atlas) -> Option<usize> {
        (atlas.search(FIRST).first() != Some(&self.item)).then_some(self.item)
    }

    /// The command that opens this view again: only what makes the picture. In space that is the target (with its star),
    /// the distance, the direction, the date and what is selected; the animal and the world do not show there. On a
    /// world it is the thing and its place: a star, or the world number.
    pub fn line(&self, atlas: &Atlas, x: &Extra) -> String {
        let quote = |t: &str| format!("'{}'", t.replace(['\'', '’'], ""));
        let mut a = vec![format!("--mode={}", self.mode.name())];
        if self.mode == Mode::Space {
            match (&self.at, &self.star) {
                (At::Star, Some(s)) => a.push(format!("--at={}", quote(&format!("star:{s}")))),
                (At::Body(b), Some(s)) => a.push(format!("--at={}", quote(&format!("star:{s}/{b}")))),
                (at @ (At::Planet | At::Body(_) | At::Star), _) => a.extend([format!("--seed={}", self.seed), format!("--world={}", self.world), format!("--at={}", at.text())]),
                (at, _) => a.push(format!("--at={}", at.text())),
            }
            if let Some(f) = self.far {
                a.push(format!("--from={}", distance(f)));
            }
            if let Some((yaw, pitch)) = self.look {
                a.push(format!("--look={yaw},{pitch}"));
            }
            a.push(format!("--date={}", x.date.date()));
            if let Some(s) = &x.select {
                a.push(format!("--select={}", quote(s)));
            }
        } else {
            // on a land the first kind is not a choice of anybody
            if self.mode != Mode::Land || self.chosen(atlas).is_some() {
                a.push(format!("--item={}", quote(&atlas.library.items[self.item].name)));
            }
            match &self.star {
                Some(s) => a.push(format!("--star={}", quote(s))),
                None => a.extend([format!("--seed={}", self.seed), format!("--world={}", self.world)]),
            }
            let stand = x.stand.as_ref().filter(|_| self.mode == Mode::Land);
            a.extend([format!("--me={}", self.me), format!("--hour={}", stand.map_or(self.hour.name().to_string(), |s| day_text(s.day)))]);
            if let (Mode::Land, Some([la, lo])) = (self.mode, self.spot) {
                // all the digits: a thousandth of a degree is a hundred metres, and that is another land
                a.push(format!("--spot={la},{lo}"));
            }
            if let Some(s) = stand {
                a.extend([format!("--walk={:.2},{:.2}", s.at.x, s.at.y), format!("--look={:.2},{:.2}", s.look.0, s.look.1), format!("--eyes={:.2}", s.eyes), format!("--time={:.2}", s.clock), format!("--date={}", s.date.date())]);
                if let Some(k) = s.weather {
                    a.push(format!("--weather={}", format!("{k:?}").to_lowercase()));
                }
            }
        }
        for (on, t) in [(self.moves, "--move"), (x.card, "--card"), (x.bare, "--bare")] {
            if on {
                a.push(t.into());
            }
        }
        if let Some(m) = &x.map {
            a.push(format!("--map={}", quote(m)));
        }
        format!("make explore ARGS=\"{}\"", a.join(" "))
    }
}

fn two_lines(t: &Thing, second: &str) -> String {
    if t.title() == second { second.to_string() } else { format!("{}\n{second}", t.title()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballerinas_core::space::ladder;

    #[test]
    fn a_pick_is_the_thing_that_was_shown() {
        let atlas = Atlas::load();
        let mut v = View { item: atlas.search("ash gull")[0], seed: 7, world: 2, me: 5, mode: Mode::One, hour: Hour::Morning, moves: false, star: None, at: At::Planet, far: None, look: None, spot: None };
        for mode in Mode::ALL {
            v.mode = mode;
            let all = v.things(&atlas).1;
            assert!(!all.is_empty());
            if mode == Mode::Space {
                assert!(matches!(v.goal(&atlas), Goal::Body(..)));
                continue;
            }
            if mode == Mode::Land {
                assert_eq!(all[0].thing.entry.recipe().make.formula(), "TERRAIN");
                continue;
            }
            for k in [0, all.len() - 1] {
                let one = v.pick(&atlas, k).things(&atlas).1;
                assert_eq!((&one[0].thing.entry.name, one[0].thing.values), (&all[k].thing.entry.name, all[k].thing.values), "{mode:?} {k}");
            }
        }
    }

    #[test]
    fn a_target_reads_what_it_writes() {
        for t in ["planet", "star", "core", "b5", "b5.1", "120.5,-3000,12"] {
            assert_eq!(At::read(t).expect(t).text(), t);
        }
        for bad in ["", "b", "b0", "bx", "b1.2.3", "1,2", "1,2,x", "1,2,900000", "moon"] {
            assert_eq!(At::read(bad), None, "{bad}");
        }
    }

    /// A star with life gives its own planet, and the same one as the world number does
    #[test]
    fn a_star_address_is_a_place() {
        let atlas = Atlas::load();
        let mut v = View { item: 0, seed: 7, world: 3, me: 1, mode: Mode::Space, hour: Hour::Noon, moves: false, star: None, at: At::Planet, far: None, look: None, spot: None };
        let p = v.place(&atlas);
        v.star = Some(Sun::from_star(&p.star).address());
        v.world = 9;
        assert_eq!(v.place(&atlas).names.planet, p.names.planet);
        assert!(matches!(v.goal(&atlas), Goal::Body(_, b) if b == format!("b{}", p.home.index + 1)));
        assert_eq!(ladder::read("50ly").map(|m| m > 4.7e17), Some(true));
    }
}
