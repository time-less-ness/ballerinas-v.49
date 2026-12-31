//! What is on the screen. A view is a few numbers, and the same numbers give the same picture.

use ballerinas_core::biome::{Biome, Landing};
use ballerinas_core::galaxy::{Galaxy, Living};
use ballerinas_core::atlas::{Atlas, Thing};
use ballerinas_core::place::Place;
use ballerinas_core::space::suns::{Sun, SUNLIKE};
use ballerinas_core::space::Spot;
use ballerinas_core::time::Time;
use ballerinas_stage::scene::{Goal, Hour};
use ballerinas_core::weather::Kind;
use glam::{DVec2, DVec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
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
    pub const ALL: [Mode; 2] = [Mode::Land, Mode::Space];
    /// For --mode
    pub fn name(self) -> &'static str {
        match self { Mode::Land => "land", Mode::Space => "space" }
    }
    /// For menus
    pub fn label(self) -> &'static str {
        match self {
            Mode::Land => "Stand on the land",
            Mode::Space => "Fly in space",
        }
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

/// A kind of land that a person can walk on
pub fn is_land(atlas: &Atlas, k: usize) -> bool {
    let e = &atlas.library.items[k];
    e.recipe().make.formula() == "TERRAIN" && (900.0..200_000.0).contains(&e.level())
}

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
    /// The kind of land that somebody chose, a number in `library.items`. None: one that fits the place.
    pub land: Option<usize>,
    /// World number `world` of the run `seed`
    pub seed: u64,
    pub world: u64,
    /// Which one of the lands of that place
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
    /// The living planet, and on a land the land itself
    pub fn ground<'a>(&self, atlas: &'a Atlas) -> (Place, Option<Thing<'a>>) {
        let here = self.place(atlas);
        let thing = (self.mode == Mode::Land).then(|| {
            let l = self.landing(atlas, &here);
            atlas.thing(self.kind(atlas, &here, &l.biome), &here, l.seed(self.me))
        });
        (here, thing)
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
    /// The place on the planet where the land is, and its biome
    pub fn landing(&self, atlas: &Atlas, here: &Place) -> Landing {
        Landing::new(&atlas.galaxy, here, self.spot, hour_part(self.hour))
    }
    /// The kind of land under the feet: the one that somebody chose. Else a land whose form
    /// fits the biome: mountains where the planet is high, plains where it is green and low, tables in a desert.
    fn kind(&self, atlas: &Atlas, here: &Place, b: &Biome) -> usize {
        let items = &atlas.library.items;
        if let Some(k) = self.land {
            return k;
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
        (0..items.len()).filter(|&k| is_land(atlas, k)).max_by(|&a, &b| score(a).total_cmp(&score(b))).expect("a land")
    }

    /// The command that opens this view again: only what makes the picture. In space that is the target (with its star),
    /// the distance, the direction, the date and what is selected; the world does not show there. On a
    /// land it is its kind, if somebody chose it, and its place: a star, or the world number.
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
            if let Some(k) = self.land {
                a.push(format!("--item={}", quote(&atlas.library.items[k].name)));
            }
            match &self.star {
                Some(s) => a.push(format!("--star={}", quote(s))),
                None => a.extend([format!("--seed={}", self.seed), format!("--world={}", self.world)]),
            }
            let stand = x.stand.as_ref();
            a.extend([format!("--me={}", self.me), format!("--hour={}", stand.map_or(self.hour.name().to_string(), |s| day_text(s.day)))]);
            if let Some([la, lo]) = self.spot {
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

#[cfg(test)]
mod tests {
    use super::*;
    use ballerinas_core::space::ladder;

    #[test]
    fn a_land_is_the_one_that_was_chosen() {
        let atlas = Atlas::load();
        let mut v = View { land: None, seed: 7, world: 2, me: 5, mode: Mode::Land, hour: Hour::Morning, moves: false, star: None, at: At::Planet, far: None, look: None, spot: None };
        assert_eq!(v.ground(&atlas).1.unwrap().entry.recipe().make.formula(), "TERRAIN");
        let k = (0..atlas.library.items.len()).rfind(|&k| is_land(&atlas, k)).unwrap();
        v.land = Some(k);
        assert_eq!(v.ground(&atlas).1.unwrap().entry.name, atlas.library.items[k].name);
        v.mode = Mode::Space;
        assert!(v.ground(&atlas).1.is_none() && matches!(v.goal(&atlas), Goal::Body(..)));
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
        let mut v = View { land: None, seed: 7, world: 3, me: 1, mode: Mode::Space, hour: Hour::Noon, moves: false, star: None, at: At::Planet, far: None, look: None, spot: None };
        let p = v.place(&atlas);
        v.star = Some(Sun::from_star(&p.star).address());
        v.world = 9;
        assert_eq!(v.place(&atlas).names.planet, p.names.planet);
        assert!(matches!(v.goal(&atlas), Goal::Body(_, b) if b == format!("b{}", p.home.index + 1)));
        assert_eq!(ladder::read("50ly").map(|m| m > 4.7e17), Some(true));
    }
}
