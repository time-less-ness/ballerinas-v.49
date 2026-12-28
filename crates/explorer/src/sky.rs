//! What the texts say in a view of space.

use ballerinas_core::atlas::Atlas;
use ballerinas_core::place::{region_cell, region_middle, region_name, StarName};
use ballerinas_core::space::gas::Form;
use ballerinas_core::space::{ladder, Spot, LIGHT_YEAR};
use ballerinas_stage::scene::{About, Found, Space};

pub struct Title {
    /// From the galaxy down to the thing above this one
    pub way: Vec<String>,
    pub title: String,
    pub what: String,
}

/// The regions of L1 and L2 that the names are about now
pub type Held = std::cell::Cell<[Option<[i64; 3]>; 2]>;

/// The cell of a level that holds the target. A name changes only when the target is 0.001% of a region into the next
/// one (0.01 ly for L2, 0.1 ly for L1): on the edge itself the last digits of the place (some metres) change from frame
/// to frame, and the name with them.
fn sticky(target: &Spot, level: usize, old: Option<[i64; 3]>) -> [i64; 3] {
    let now = region_cell(level, target);
    let Some(old) = old.filter(|&o| o != now) else { return now };
    let d = target.minus(&region_middle(level, old));
    if d.abs().max_element() < (0.5 + 1e-5) * 10f64.powi(21 - level as i32) { old } else { now }
}

/// Light years from the core that are the core: its ring of gas is 26
const CORE_REACH: f64 = 30.0;

/// The title when the view is at the selected thing (the target is in a cloud that was clicked): that thing, in its
/// region. Else the title of the place.
pub fn at_selected(s: &Space, f: Option<&Found>, mut t: Title) -> Title {
    let Some((f, About::Cloud(c))) = f.map(|f| (f, &f.about)) else { return t };
    if c.spot.minus(&s.target()).length() > c.radius || t.what != "region" {
        return t;
    }
    t.way.push(std::mem::take(&mut t.title));
    Title { way: t.way, title: f.title.clone(), what: f.note.clone() }
}

pub fn title(atlas: &Atlas, s: &Space, held: &Held) -> Title {
    let n = &atlas.names;
    let target = s.target();
    let p = target.ly();
    let far = s.cam.now.far / LIGHT_YEAR;
    let mut way = vec![atlas.galaxy.name()];
    let what = atlas.galaxy.map().map_or_else(|| "spiral galaxy with six arms".to_string(), |m| format!("galaxy drawn from {}", m.source));
    let galaxy = |way: Vec<String>| Title { way, title: atlas.galaxy.name(), what: what.clone() };
    if far > 30_000.0 {
        return galaxy(vec![]);
    }
    let last = held.get();
    let cells = [sticky(&target, 1, last[0]), sticky(&target, 2, last[1])];
    held.set(cells.map(Some));
    if cells[0].iter().any(|c| !(0..=10).contains(c)) {
        return galaxy(way);
    }
    way.push(region_name(n, 1, cells[0]));
    if far < 3000.0 {
        way.push(region_name(n, 2, cells[1]));
    }
    // the core itself, in its regions: the hole, or its ring of gas (not the crowded place round it)
    if s.hole_near() {
        return Title { way, title: atlas.galaxy.core_name(), what: format!("supermassive black hole, {} million Suns", ladder::number(atlas.galaxy.hole() / 2953.0 / 1e6)) };
    }
    if p.length() < CORE_REACH && far < 1000.0 && s.system().is_none() {
        return Title { way, title: atlas.galaxy.core_name(), what: "centre of the galaxy".into() };
    }
    let Some(y) = s.system() else {
        let title = way.pop().unwrap();
        return Title { way, title, what: "region".into() };
    };
    let z = y.sun.spot.ly();
    let zone = n.zone_at(z.x, z.y);
    let own = StarName::new(n, y.sun.seed, &zone);
    match s.body() {
        Some((_, b)) => {
            way.push(own.text.clone());
            let planet = own.planet(n, y.sun.seed, b.index, &zone);
            match b.moon {
                None => Title { way, title: planet, what: format!("{}, planet {} of {}", b.sort.label(), b.index + 1, y.planets()) },
                Some(m) => {
                    way.push(planet.clone());
                    Title { way, title: format!("{planet} {}", ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"][m.min(7)]), what: format!("moon, {}", b.sort.label()) }
                }
            }
        }
        None => Title { way, title: own.text, what: format!("{}, {} planets{}", y.sun.kind(), y.planets(), if y.living().is_some() { ", one with life" } else { "" }) },
    }
}

/// Where the eye is, and how fast it goes
pub fn facts(s: &Space, fast: f64) -> String {
    let h = s.cam.height();
    let from = if s.body().is_some() { format!("{} over the ground", ladder::distance(h)) } else { format!("view from {}", ladder::distance(h)) };
    let time = if s.rate() > 1.5 { format!("\n1 second is {}", duration(s.rate())) } else { String::new() };
    let date = if s.real { String::new() } else { format!("\n{}", s.time.short()) };
    format!("L{}   {from}\nspeed {}{time}{date}", ladder::level(h), ladder::speed(s.cam.pace(fast)))
}

fn duration(s: f64) -> String {
    let (one, name) = match s { s if s >= 86_400.0 => (86_400.0, "days"), s if s >= 3600.0 => (3600.0, "hours"), s if s >= 60.0 => (60.0, "minutes"), _ => (1.0, "seconds") };
    format!("{} {name}", ladder::number(s / one))
}

/// Where the middle of the view is. It is always in the lower left corner.
pub fn place(atlas: &Atlas, s: &Space) -> String {
    let p = s.target().ly();
    if s.cam.now.far > 30_000.0 * LIGHT_YEAR || p.length() < 1.0 {
        return String::new();
    }
    format!("{} ly from the core, {}\nstars: {} times the mean of the disc", ladder::number(p.length()), side(p.z), ladder::number(atlas.galaxy.crowd(p)))
}
fn side(z: f64) -> String {
    format!("{} ly {} the disc", ladder::number(z.abs()), if z < 0.0 { "under" } else { "over" })
}

/// The thing that the view is fixed to, with a number that tells it from others
pub fn fixed(atlas: &Atlas, s: &Space) -> Option<(u64, Found)> {
    let (key, about) = match (s.body(), s.system()) {
        (Some((sun, b)), _) => (b.seed, About::Body(Box::new(sun.clone()), b.path())),
        _ if s.hole_near() => (1, About::Core),
        (_, Some(y)) => (y.sun.seed, About::Star(Box::new(y.sun.clone()))),
        _ => return None,
    };
    let t = title(atlas, s, &Held::default());
    Some((key, Found { title: t.title, note: t.what, about }))
}

/// All about a thing that a person selected
pub fn card(atlas: &Atlas, s: &Space, f: &Found) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = vec![];
    let mut row = |a: &str, b: String| rows.push((a.into(), b));
    let years = |y: f64| format!("{} years", ladder::number(y));
    let part = |all: &[(&str, f32)]| {
        let sum: f32 = all.iter().map(|a| a.1).sum();
        let mut v: Vec<_> = all.iter().filter(|a| a.1 > 0.08 * sum).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.iter().map(|a| format!("{} {:.0} %", a.0, 100.0 * a.1 / sum)).collect::<Vec<_>>().join(", ")
    };
    let spot = match &f.about {
        About::Body(sun, path) => {
            let y = atlas.galaxy.system(sun);
            let Some(b) = y.bodies.iter().find(|b| b.path() == *path) else { return rows };
            row("Kind", f.note.clone());
            row("Size", format!("{} across", ladder::distance(2.0 * b.radius)));
            row("Heat", format!("{:.0} °C", b.heat - 273.0));
            row("Year", duration(b.orbit.period));
            row("Day", duration(b.day));
            row("Orbit", ladder::distance(b.orbit.size));
            if b.moon.is_none() {
                let k = y.bodies.iter().position(|o| o.seed == b.seed);
                row("Moons", y.bodies.iter().filter(|m| m.parent.is_some() && m.parent == k).count().to_string());
                row("Ring", if b.ring.is_some() { "yes" } else { "no" }.into());
            }
            if let Some(l) = &b.living {
                row("Air", format!("{} bar", ladder::number(l.air)));
                row("Water", format!("on {:.0} %", 100.0 * b.face.cover));
                row("Life", format!("{:.0} of 5", l.life.min(5.0)));
            }
            row("Address", format!("{}/{}", y.sun.address(), b.path()));
            sun.spot
        }
        About::Star(sun) => {
            let y = atlas.galaxy.system(sun);
            row("Kind", sun.kind().into());
            row("Mass", format!("{} Suns", ladder::number(sun.mass)));
            row("Light", format!("{} Suns", ladder::number(sun.bright)));
            row("Heat", format!("{} K", ladder::number(sun.heat)));
            row("Size", format!("{} across", ladder::distance(2.0 * sun.metres())));
            row("Planets", y.planets().to_string());
            row("Life", if y.living().is_some() { "on one planet" } else { "none" }.into());
            row("Address", sun.address());
            sun.spot
        }
        About::Cloud(c) => {
            row("Kind", c.item.to_string());
            row("Size", format!("{} across", ladder::distance(2.0 * c.radius)));
            match &c.form {
                Form::Nebula(n) => {
                    row("Form", "cloud with limbs".into());
                    row("Shines by", if n.stars_inside > 0.5 { format!("{:.0} bright stars in it", n.stars_inside) } else { "nothing: it is dark".into() });
                    row("New stars", format!("{:.0}", n.new_stars));
                    row("Light of", part(&[("hydrogen", n.hydrogen), ("oxygen", n.oxygen), ("sulphur", n.sulphur), ("dust as a mirror", n.reflection)]));
                    row("Dust", match n.dust { d if d < 0.5 => "nearly none", d if d < 2.5 => "some", _ => "much" }.into());
                }
                Form::Shell(n) => {
                    row("Form", "bubble".into());
                    row("Age", years(n.age as f64));
                    row("Light of", part(&[("oxygen", n.oxygen), ("nitrogen", n.nitrogen), ("hydrogen", 0.5)]));
                    row("In the middle", if n.centre_star > 0.3 { "a hot star" } else { "no star" }.into());
                }
                Form::Jet(n) => {
                    row("Form", "jet".into());
                    row("Speed", format!("{} of light", ladder::number(n.speed as f64)));
                    row("Heat", format!("{} K", ladder::number(n.heat as f64)));
                }
                Form::Sheet(n) => {
                    row("Form", "curtain".into());
                    row("Layers", format!("{:.0}", n.layers));
                }
                Form::Thread(n) => {
                    row("Form", "bundle of threads".into());
                    row("Threads", format!("{:.0}", n.threads));
                }
                Form::Wake(n) => {
                    row("Form", "bow wave with a tail".into());
                    row("Speed", format!("{} km/s", ladder::number(n.speed as f64)));
                    row("Heat", format!("{} K", ladder::number(n.heat as f64)));
                }
                Form::Disc(_) => row("Form", "disc round a star".into()),
                Form::Core => row("Form", "ring".into()),
            }
            if c.tide > 0.0 {
                row("Tide", "the core draws it out".into());
            }
            row("Formula", c.form.name().into());
            c.spot
        }
        About::Core => {
            row("Kind", "supermassive black hole".into());
            row("Mass", format!("{} million Suns", ladder::number(atlas.galaxy.hole() / 2953.0 / 1e6)));
            row("Size", format!("{} across", ladder::distance(2.0 * atlas.galaxy.hole())));
            Spot::CORE
        }
        About::Region(spot, wide) => {
            row("Kind", "region".into());
            row("Size", format!("{} across", ladder::distance(*wide)));
            *spot
        }
    };
    row("From you", ladder::distance(spot.minus(&s.eye()).length()));
    if !matches!(f.about, About::Core) {
        let p = spot.ly();
        row("From the core", format!("{} ly", ladder::number(p.length())));
        row("Height", side(p.z));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    /// On the edge between two regions the name stays; 0.001% of a region past it, it changes
    #[test]
    fn a_region_name_changes_a_little_after_the_edge() {
        let wide = 1e19 / LIGHT_YEAR;
        let at = |z: f64| Spot::from_ly(DVec3::new(400.0, 250.0, wide / 2.0 + z));
        let below = region_cell(2, &at(-1.0));
        assert_ne!(region_cell(2, &at(1.0)), below, "half a region over the core is an edge");
        for z in [0.0, 1e-9, 0.000008 * wide] {
            assert_eq!(sticky(&at(z), 2, Some(below)), below, "{z}");
        }
        assert_ne!(sticky(&at(0.000012 * wide), 2, Some(below)), below);
        assert_eq!(sticky(&at(0.000012 * wide), 2, None), region_cell(2, &at(0.000012 * wide)));
    }

    /// The core is in the middle of its regions
    #[test]
    fn the_core_is_in_the_middle_of_a_region() {
        for level in [1, 2] {
            let c = region_cell(level, &Spot::CORE);
            assert_eq!(c, [10i64.pow(level as u32) / 2; 3]);
            assert!(region_middle(level, c).minus(&Spot::CORE).length() < 1.0);
            let near_edge = Spot::from_ly(DVec3::splat(0.49 * 10f64.powi(21 - level as i32) / LIGHT_YEAR));
            assert_eq!(region_cell(level, &near_edge), c);
        }
    }
}
