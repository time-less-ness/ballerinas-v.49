//! What comes after `--` on the command line of Godot: make explore ARGS="..."

use crate::view::*;
use ballerinas_core::atlas::Atlas;
use ballerinas_core::space::ladder;
use ballerinas_core::weather::Kind;
use ballerinas_core::time::Time;
use ballerinas_stage::scene::Hour;
use glam::DVec2;

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub view: View,
    /// Save a picture and stop
    pub shot: Option<String>,
    /// Start as after a drag of so many pixels
    pub turn: (f32, f32),
    pub zoom: f32,
    /// Open this menu at the start: N, P or V
    pub menu: Option<char>,
    /// Open the card with all inputs
    pub card: bool,
    /// In space: select the thing with this name, as its card shows it
    pub select: Option<String>,
    /// The picture in data/GalaxyMap that the galaxy is drawn from (`map_of` reads it before the galaxy loads)
    pub map: Option<String>,
    pub help: bool,
    /// No text
    pub bare: bool,
    /// Part 1 or 2; 0: none
    pub self_test: u8,
    /// Seconds: with `shot`, the moment of the movement (3 if none)
    pub time: Option<f64>,
    /// In space: where the planets are. None: now
    pub date: Option<Time>,
    /// Measure the time of a frame, and stop
    pub bench: bool,
    /// With `shot` in space: so many pictures, one after the other, while it flies forward
    pub flight: u32,
    /// The window starts where it was at the last quit, and its place is saved at the quit
    pub keep_window: bool,
    /// How ragged edges are (render/rough.rs): 0 none, 1 as made
    pub rough: f32,
    /// --hour was given: on a land the clock goes to it
    pub hour: Option<Hour>,
    /// The same as a part of the day, 0 to 1: --hour=17:34:12
    pub day: Option<f32>,
    /// On a land: the place in metres from its corner, and the eyes over the ground. --look is the direction.
    pub walk: Option<DVec2>,
    pub land_date: Option<Time>,
    pub look: Option<(f64, f64)>,
    pub eyes: Option<f32>,
    /// On a land: this weather, not that of the place and time
    pub weather: Option<Kind>,
}

pub const USE: &str = "\
Arguments of the explorer:
  --item=TEXT      on a land: the kind of land, or words to search for (none: one that fits the place)
  --seed=N         a run of worlds (usually 7)
  --world=N        world number N of the run
  --me=N           on a land: which one of the lands there
  --mode=MODE      land or space
  --hour=HOUR      morning, noon, evening or night, or a time as 17:34:12
  --spot=LAT,LON   on a land: the place on the planet, in degrees (none: a good place)
  --walk=X,Z       on a land: where you stand, in metres from its corner (none: a good place)
  --eyes=H         on a land: metres of the eyes over the ground (1.7)
  --move           in space: the planets move
  --at=TARGET      in space: star:ADDRESS, star:ADDRESS/b5 (its planet 5), star:ADDRESS/b5.1 (a moon), core,
                   or X,Y,Z in light years. Also planet, star, b5, b5.1 of --star or of the world
  --from=DISTANCE  in space: how far away, as 50ly, 3au or 40000km (from the ground of a planet)
  --look=YAW,PITCH the direction in degrees. In space pitch 90 is from above; on a land it is up
  --star=ADDRESS   this star, not that of the world: 5210.6886.5001#5
  --turn=X,Y       start as after a drag of so many pixels
  --zoom=F         start so many times nearer (on a land: lower)
  --shot=FILE      save a picture and stop
  --flight=N       with --shot in space: N pictures in a row while it flies forward (FILE-1.png ...); on a land,
                   30 for each second of its clock
  --date=DATE      the planets and moons are where they are then: 2026-12-28T15:04:05Z, 2040-07-01, or -22974-01-01
                   (25 000 years ago). None: now
  --time=S         with --shot: the moment of the movement, in seconds. On a land: its clock, for the weather
  --select=NAME    in space: select the thing with this name (as its card shows it)
  --map=NAME       draw the galaxy from this picture in data/GalaxyMap (a PNG); none: the formula
  --menu=K         start with the menu N, P or V open
  --card, --help-screen, --bare
  --weather=KIND   on a land: this weather (showers, thunder, snow, dust, fog, drizzle, heat ...)
  --rough=F        how ragged edges are on a land: 0 none, 1 as made
  --bench          measure the time of a frame (on a land: while you run), then it stops
  --self-test=N    a robot uses all of it, then it stops. 1: lands and menus, 2: space
  --test-window    the window has its first size, and its place is not read or saved (for tests)
  --help           this list";

impl Args {
    /// A person uses it, not a picture, a measure or the robot: they must be the same on all screens
    pub fn person(&self) -> bool {
        self.shot.is_none() && !self.bench && self.self_test == 0
    }
    pub fn parse(args: impl IntoIterator<Item = String>, atlas: &Atlas) -> Result<Self, String> {
        let view = View { land: None, seed: 7, world: 0, me: 1, mode: Mode::Land, hour: Hour::Morning, moves: false, star: None, at: At::Planet, far: None, look: None, spot: None };
        let mut a = Args { view, shot: None, turn: (0.0, 0.0), zoom: 1.0, menu: None, card: false, select: None, map: None, help: false, bare: false, self_test: 0, bench: false, date: None, flight: 0, time: None, keep_window: true, rough: 1.0, hour: None, day: None, walk: None, land_date: None, look: None, eyes: None, weather: None };
        let (mut chosen, mut mode) = (false, None);
        for arg in args {
            let bad = |why: &str| format!("{arg}: {why}");
            let (key, v) = arg.split_once('=').unwrap_or((&arg, ""));
            chosen |= ["--item", "--seed", "--world", "--me", "--mode", "--star", "--at", "--spot"].contains(&key);
            let number = || v.parse::<u64>().map_err(|_| bad("must be a whole number"));
            let real = |v: &str| v.parse::<f32>().ok().filter(|v| v.is_finite()).ok_or(bad("must be a number"));
            match key {
                "--item" => a.view.land = Some(atlas.search(v).into_iter().find(|&k| is_land(atlas, k)).ok_or(bad("no land that you can walk on has this name"))?),
                "--seed" => a.view.seed = number()?,
                "--world" => a.view.world = number()?,
                "--me" => a.view.me = number()?,
                "--mode" => mode = Some(one_of(v, &Mode::ALL, Mode::name).map_err(|e| bad(&e))?),
                "--hour" if v.contains(':') => {
                    let day = day_read(v).ok_or(bad("must be a time, as 17:34 or 17:34:12"))?;
                    (a.view.hour, a.hour, a.day) = (hour_of(day), None, Some(day));
                }
                "--hour" => {
                    a.view.hour = one_of(v, &Hour::ALL, Hour::name).map_err(|e| bad(&e))?;
                    (a.hour, a.day) = (Some(a.view.hour), None);
                }
                "--spot" => {
                    let (x, y) = v.split_once(',').ok_or(bad("must be LAT,LON"))?;
                    let (la, lo) = (real(x)?, real(y)?);
                    if la.abs() > 90.0 {
                        return Err(bad("the latitude must be from -90 to 90"));
                    }
                    a.view.spot = Some([la, lo]);
                }
                "--walk" => {
                    let (x, y) = v.split_once(',').ok_or(bad("must be X,Z"))?;
                    let far = |v: &str| v.parse::<f64>().ok().filter(|v| v.abs() < 1e9).ok_or(bad("must be a number"));
                    a.walk = Some(DVec2::new(far(x)?, far(y)?));
                }
                "--eyes" => a.eyes = Some(real(v).ok().filter(|h| *h > 0.0).ok_or(bad("must be a number above 0"))?),
                "--turn" => {
                    let (x, y) = v.split_once(',').ok_or(bad("must be X,Y"))?;
                    a.turn = (real(x)?, real(y)?);
                }
                "--star" => a.view.star = Some(atlas.galaxy.sun(v).map(|s| s.address()).ok_or(bad("no star has this address"))?),
                // star:ADDRESS or star:ADDRESS/b5.1: the star and the target in one
                "--at" if v.starts_with("star:") => {
                    let (star, body) = v[5..].split_once('/').map_or((&v[5..], None), |(s, b)| (s, Some(b)));
                    a.view.star = Some(atlas.galaxy.sun(star).map(|s| s.address()).ok_or(bad("no star has this address"))?);
                    a.view.at = match body { None => At::Star, Some(b) => At::read(&format!("b{}", b.trim_start_matches('b'))).filter(|t| matches!(t, At::Body(_))).ok_or(bad("must be star:ADDRESS/b5 or /b5.1"))? };
                }
                "--at" => a.view.at = At::read(v).ok_or(bad("must be planet, star, core, b5, b5.1, X,Y,Z or star:ADDRESS/b5"))?,
                "--from" => a.view.far = Some(ladder::read(v).filter(|m| *m > 0.0).ok_or(bad("must be a distance, as 50ly, 3au or 40000km"))?),
                "--look" => {
                    let (x, y) = v.split_once(',').ok_or(bad("must be YAW,PITCH"))?;
                    let full = |v: &str| v.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(bad("must be a number"));
                    a.view.look = Some((full(x)?, full(y)?));
                }
                "--zoom" => a.zoom = real(v).ok().filter(|z| *z > 0.0).ok_or(bad("must be a number above 0"))?,
                "--time" => a.time = Some(v.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(bad("must be a number"))?),
                "--date" => a.date = Some(Time::read(v).ok_or(bad("must be a date, as 2026-12-28 or 2026-12-28T15:04:05Z; a year before 0 has a -"))?),
                "--select" if !v.is_empty() => a.select = Some(v.into()),
                "--map" if !v.is_empty() => a.map = Some(v.into()),
                "--shot" if !v.is_empty() => a.shot = Some(v.into()),
                "--menu" => a.menu = Some(match v.to_ascii_uppercase().as_str() { "N" => 'N', "P" => 'P', "V" => 'V', _ => return Err(bad("must be N, P or V")) }),
                "--move" if v.is_empty() => a.view.moves = true,
                "--card" if v.is_empty() => a.card = true,
                "--help-screen" if v.is_empty() => a.help = true,
                "--bare" if v.is_empty() => a.bare = true,
                "--self-test" => a.self_test = match v { "" | "1" => 1, "2" => 2, _ => return Err(bad("must be 1 or 2")) },
                "--flight" => a.flight = real(v)?.clamp(0.0, 10.0) as u32,
                "--bench" if v.is_empty() => a.bench = true,
                "--weather" => a.weather = Some(Kind::read(v).ok_or(bad("must be a kind of weather: clear, fair, overcast, showers, thunder, fog, snow, dust, drizzle or heat"))?),
                "--rough" => a.rough = real(v)?.clamp(0.0, 4.0),
                "--test-window" if v.is_empty() => a.keep_window = false,
                "--help" => return Err(USE.into()),
                _ => return Err(format!("{arg}: I do not know this argument\n{USE}")),
            }
        }
        a.keep_window &= a.person();
        // a target is for space
        a.view.mode = mode.unwrap_or(if a.view.at == At::Planet { Mode::Land } else { Mode::Space });
        // no view given: two levels below the full galaxy, near the core
        if !chosen && a.self_test == 0 {
            a.view.mode = Mode::Space;
            // not on the plane of the disc: there is an edge between regions
            a.view.at = At::Point([400.0, 250.0, 12.0]);
            a.view.far.get_or_insert(1250.0 * ballerinas_core::space::LIGHT_YEAR);
            a.view.look.get_or_insert((25.0, 24.0));
        }
        // views that were saved before there were dates: seconds from the start of 2026
        if a.view.mode == Mode::Space && a.date.is_none() {
            a.date = a.time.take().map(Time::from_seconds);
        }
        // the direction of a view of space is not that of a walker
        if a.view.mode == Mode::Land {
            a.look = a.view.look.take();
            a.land_date = a.date.take();
        }
        Ok(a)
    }
}

/// --map: the picture of the galaxy. It must be chosen before the galaxy loads, so before `Args::parse`.
pub fn map_of(args: &[String]) -> Result<(), String> {
    match args.iter().find_map(|a| a.strip_prefix("--map=")) {
        Some(name) => ballerinas_core::space::map::choose(name).map_err(|e| format!("--map={name}: {e}")),
        None => Ok(()),
    }
}

/// The arguments in a line that "Copy this view" gives: what is between the double quotes, as the shell splits it
pub fn words(line: &str) -> Vec<String> {
    let inside = line.split('"').nth(1).unwrap_or(line);
    let mut parts = vec![String::new()];
    let mut quoted = false;
    for c in inside.chars() {
        match c { '\'' => quoted = !quoted, ' ' if !quoted => parts.push(String::new()), c => parts.last_mut().unwrap().push(c) }
    }
    parts.retain(|p| !p.is_empty());
    parts
}

fn one_of<T: Copy>(v: &str, all: &[T], name: fn(T) -> &'static str) -> Result<T, String> {
    all.iter().copied().find(|t| name(*t) == v).ok_or_else(|| format!("must be one of: {}", all.iter().map(|t| name(*t)).collect::<Vec<_>>().join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_refuses() {
        let atlas = Atlas::load();
        let parse = |a: &[&str]| Args::parse(a.iter().map(|s| s.to_string()), &atlas);
        let a = parse(&["--item=plain", "--world=3", "--mode=land", "--hour=evening", "--turn=10,-5", "--zoom=2", "--move", "--menu=n"]).unwrap();
        assert_eq!((a.view.world, a.view.mode, a.view.hour, a.turn, a.zoom, a.menu), (3, Mode::Land, Hour::Evening, (10.0, -5.0), 2.0, Some('N')));
        let a = parse(&["--mode=space", "--at=core", "--from=50ly", "--look=20,60"]).unwrap();
        assert_eq!((a.view.mode, a.view.at, a.view.look), (Mode::Space, At::Core, Some((20.0, 60.0))));
        for bad in ["--at=moon", "--from=-5ly", "--from=x", "--look=3", "--star=1.2.3", "--item=qqqq", "--item=ash gull", "--mode=one", "--detail=high", "--world=x", "--hour=25:00", "--hour=9", "--walk=3", "--eyes=0", "--mode=foo", "--turn=1", "--zoom=0", "--shot", "--foo", "--menu=x", "--date=2026-02-30", "--date=x", "--move=1", "--zoom=nan"] {
            assert!(parse(&[bad]).is_err(), "{bad}");
        }
    }

    fn parse_old(atlas: &Atlas, line: &str) -> Args {
        Args::parse(words(line), atlas).unwrap()
    }

    /// The line that "Copy this view" gives opens the same view, and has only what makes the picture
    #[test]
    fn a_copied_line_opens_the_same_view() {
        let atlas = Atlas::load();
        let split = words;
        let mut a = Args::parse([], &atlas).unwrap();
        let chosen = (0..atlas.library.items.len()).find(|&k| is_land(&atlas, k));
        a.view = View { land: chosen, seed: 9, world: 4, me: 8, mode: Mode::Land, hour: Hour::Night, moves: true, star: None, at: At::Planet, far: None, look: None, spot: None };
        let x = Extra { card: true, ..Extra::default() };
        let b = Args::parse(split(&a.view.line(&atlas, &x)), &atlas).unwrap();
        let name = |v: &View| &atlas.library.items[v.land.unwrap()].name;
        assert_eq!(name(&b.view), name(&a.view));
        assert_eq!(View { land: chosen, ..b.view }, a.view);
        assert!(b.card);
        // a land at a place of the planet
        a.view = View { spot: Some([12.5, -40.25]), ..a.view };
        let b = Args::parse(split(&a.view.line(&atlas, &x)), &atlas).unwrap();
        assert_eq!(b.view.spot, Some([12.5, -40.25]));
        // where one stands on it, and when
        a.view = View { land: None, spot: Some([36.000_14, 57.375_2]), ..a.view };
        let s = Stand { at: DVec2::new(5321.25, -88.5), look: (-31.25, 12.5), eyes: 4.25, clock: 812.5, date: Time::read("2031-04-05T06:07:08.500Z").unwrap(), day: day_read("17:34:12").unwrap(), weather: Some(Kind::Snow) };
        let line = a.view.line(&atlas, &Extra { stand: Some(s), ..Extra::default() });
        assert!(!line.contains("--item"), "nobody chose a kind of land: {line}");
        let b = Args::parse(split(&line), &atlas).unwrap();
        let look = b.look.map(|(y, p)| (y as f32, p as f32)).unwrap();
        assert_eq!(Stand { at: b.walk.unwrap(), look, eyes: b.eyes.unwrap(), clock: b.time.unwrap(), date: b.land_date.unwrap(), day: b.day.unwrap(), weather: b.weather }, s);
        assert_eq!((b.view.land, b.view.spot, b.view.hour), (None, a.view.spot, Hour::Evening));
        // in space: no land and no world, but all the digits of the place, the date and the selected thing
        a.view = View { mode: Mode::Space, at: At::Point([1.5, -20.25, 3.0]), far: Some(3.217e17), look: Some((12.345678, -40.5)), ..a.view };
        let x = Extra { select: Some("Coluso".into()), date: Time::read("-22974-06-01T12:30:15.125Z").unwrap(), ..Extra::default() };
        let line = a.view.line(&atlas, &x);
        assert!(!line.contains("--item") && !line.contains("--world") && !line.contains("--hour"), "{line}");
        let b = Args::parse(split(&line), &atlas).unwrap();
        assert_eq!((&b.view.at, b.view.look, b.date, b.select.as_deref()), (&a.view.at, a.view.look, Some(x.date), Some("Coluso")));
        assert!((b.view.far.unwrap() / a.view.far.unwrap() - 1.0).abs() < 1e-12);
        // a view from before there were dates
        let b = parse_old(&atlas, "make explore ARGS=\"--mode=space --at=core --time=61.5\"");
        assert_eq!(b.date, Some(Time::from_seconds(61.5)));
        // a planet of a star: the star is in the target
        // (any star: a galaxy drawn from a picture has other stars)
        let star = atlas.galaxy.supergiants()[0].address();
        a.view = View { at: At::Body("b3.1".into()), star: Some(star.clone()), far: Some(4e8), ..a.view };
        let line = a.view.line(&atlas, &Extra::default());
        assert!(line.contains(&format!("--at='star:{star}/b3.1'")) && line.contains("--from=400000km"), "{line}");
        let b = Args::parse(split(&line), &atlas).unwrap();
        assert_eq!((b.view.at, b.view.star), (At::Body("b3.1".into()), Some(star)));
    }
}
