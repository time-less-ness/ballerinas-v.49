//! Names for what is in the window, and which thing is under the mouse.

use super::stars::Stars;
use super::*;
use ballerinas_core::space::sight::{self, Look};
use ballerinas_core::place::{cloud_name, region_cell, region_middle, region_name, StarName};
use ballerinas_core::seed::{seed, text_hash};
use ballerinas_core::space::ladder::number;
use std::collections::HashMap;

/// Names at a time
const MOST: usize = 12;
/// Free space round a name, pixels
const ROOM: (f64, f64) = (170.0, 46.0);
/// How near to a thing the mouse must be, pixels
const NEAR: f64 = 26.0;

/// The mouse is on the name of a thing at `p` (pixels from the middle) whose edge is `edge` pixels away: where
/// ui/names.rs puts it, beside the thing (or inside one that fills the window)
fn on_name(m: DVec2, p: DVec2, edge: f64, high: f32) -> bool {
    let side = (edge * 0.75).min(high as f64 * 0.30) + 9.0;
    m.x > p.x + side - 6.0 && m.x < p.x + side + 170.0 && m.y > p.y - 18.0 && m.y < p.y + 24.0
}

/// 0 to 1: how near a thing is to the mouse. `d`: from the eye to it, `way`: of the mouse, of length 1, `away`: pixels
/// from the mouse to its edge. The gas of a cloud can be far from its middle.
fn close(t: &Thing, d: DVec3, way: DVec3, away: f64) -> f32 {
    let near = 1.0 - smooth(6.0, 90.0, away) as f32;
    match &t.about {
        // its name can be on a part of it: from there to its middle
        About::Cloud(g) => near.max(g.under(if let What::Spot(s) = &t.what { d + g.spot.minus(s) } else { d }, way)),
        _ => near,
    }
}

/// A name in the window
#[derive(Clone, Debug)]
pub struct Mark {
    pub key: u64,
    pub title: String,
    pub note: String,
    /// Pixels from the middle of the window, and from the thing to its edge
    pub at: DVec2,
    pub edge: f64,
    /// 0 to 1: how near the mouse is to the thing, or to its name
    pub near: f32,
}

/// What a name stands for: a card tells about it
#[derive(Clone, Debug)]
pub enum About {
    Cloud(Box<Gas>),
    Star(Box<Sun>),
    /// A planet or a moon, by its path
    Body(Box<Sun>, String),
    Core,
    /// Its middle, and how wide it is in metres
    Region(Spot, f64),
}

/// A thing that a person selected
#[derive(Clone, Debug)]
pub struct Found {
    pub title: String,
    pub note: String,
    pub about: About,
}

#[derive(Clone)]
enum What {
    Spot(Spot),
    Star,
    Body(usize),
}
#[derive(Clone)]
struct Thing {
    key: u64,
    title: String,
    note: String,
    what: What,
    radius: f64,
    goal: Goal,
    about: About,
}

#[derive(Default)]
pub struct Marks {
    all: Vec<Thing>,
    names: HashMap<u64, (String, String)>,
    /// The part of a large cloud that has its name (`Gas::parts`): it stays there while that part is in the window
    parts: HashMap<u64, usize>,
}

impl Marks {
    #[allow(clippy::too_many_arguments)]
    pub fn choose(&mut self, atlas: &Atlas, stars: &Stars, system: Option<&System>, eye: &Spot, target: &Spot, gaze: &Gaze, t: Time, size: (f32, f32)) {
        let n = &atlas.names;
        let g = &atlas.galaxy;
        let ly = gaze.far / LIGHT_YEAR;
        let high = size.1;
        let half = DVec2::new(size.0 as f64, size.1 as f64) / 2.0 - DVec2::new(60.0, 40.0).min(DVec2::new(size.0 as f64, size.1 as f64) * 0.1);
        let zone = |s: &Spot| { let p = s.ly(); n.zone_at(p.x, p.y) };
        if self.names.len() > 20_000 {
            self.names.clear();
        }
        let names = &mut self.names;
        let mut out: Vec<Thing> = vec![];
        let mut used: Vec<DVec2> = vec![];
        // takes a place in the window, if it is free
        let mut free = |d: DVec3| {
            let Some(p) = gaze.seen(d, high).filter(|p| p.x.abs() < half.x && p.y.abs() < half.y) else { return false };
            let ok = used.iter().all(|u| (u.x - p.x).abs() > ROOM.0 || (u.y - p.y).abs() > ROOM.1);
            if ok {
                used.push(p);
            }
            ok
        };
        // how far from the middle of the window, in pixels
        let off = |s: &Spot| gaze.seen(s.minus(eye), high).map_or(f64::INFINITY, |p| p.length());

        if let Some(s) = system {
            let from = s.sun.spot.minus(eye);
            let px = crate::camera::pixel(1.0, high) as f64;
            let z = zone(&s.sun.spot);
            let own = StarName::new(n, s.sun.seed, &z);
            if free(from) {
                let note = format!("{}{}", s.sun.kind(), s.planets_text());
                out.push(Thing { key: s.sun.seed, title: own.text.clone(), note, what: What::Star, radius: s.sun.metres(), goal: Goal::Star(Box::new(s.sun.clone()), true), about: About::Star(Box::new(s.sun.clone())) });
            }
            // the living one first, then the large ones, then moons
            let mut row: Vec<usize> = (0..s.bodies.len()).collect();
            row.sort_by(|a, b| { let k = |i: &usize| { let b = &s.bodies[*i]; (b.living.is_none(), b.moon.is_some(), -b.radius) }; k(a).partial_cmp(&k(b)).unwrap() });
            for k in row {
                let b = &s.bodies[k];
                let from_parent = b.orbit.size / (from + s.at(k, t)).length() / px;
                if from_parent < if b.moon.is_some() { 45.0 } else { 18.0 } || out.len() >= MOST || !free(from + s.at(k, t)) {
                    continue;
                }
                let name = &names.entry(b.seed).or_insert_with(|| {
                    let planet = own.planet(n, s.sun.seed, b.index, &z);
                    (b.moon.map_or(planet.clone(), |m| format!("{planet} {}", ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"][m.min(7)])), String::new())
                }).0;
                let what = if b.moon.is_some() { format!("moon, {}", b.sort.label()) } else { b.sort.label().to_string() };
                out.push(Thing { key: b.seed, title: name.clone(), note: what, what: What::Body(k), radius: b.radius, goal: Goal::Body(Box::new(s.sun.clone()), b.path()), about: About::Body(Box::new(s.sun.clone()), b.path()) });
            }
        }
        // the hole
        let core = Spot::CORE.minus(eye);
        if ly < 60_000.0 && core.length() < 40.0 * gaze.far && free(core) {
            let near = core.length() < 100.0 * LIGHT_YEAR;
            let goal = Goal::Point(Spot::CORE, if near { 38.0 * g.hole() } else { 50.0 * LIGHT_YEAR });
            out.push(Thing { key: text_hash("the core"), title: g.core_name(), note: if near { format!("supermassive black hole, {} million Suns", number(g.hole() / 2953.0 / 1e6)) } else { "centre of the galaxy".into() }, what: What::Spot(Spot::CORE), radius: 2.6 * g.hole(), goal, about: About::Core });
        }
        // clouds
        if (0.05..9000.0).contains(&ly) {
            let look = Look { eye: *eye, target: *target, far: gaze.far, ahead: -gaze.back(), corner: 1.0 };
            let inside = |d: DVec3| gaze.seen(d, high).filter(|p| p.x.abs() < half.x && p.y.abs() < half.y).map(|p| p.length());
            let mut row: Vec<(f64, &Gas, usize, Spot)> = stars.clouds().filter(|c| sight::seen(c, &look) > 0.2 && c.radius > 0.02 * gaze.far).filter_map(|c| {
                let d = c.spot.minus(eye);
                let first = 9000.0 * c.radius / d.length();
                if let Some(off) = inside(d).filter(|_| c.radius < 2.0 * gaze.far) {
                    return Some((off - first, c, 0, c.spot));
                }
                // Wider than the view, or its middle is out of the window: the name goes on gas that is in the window.
                // Not on gas so near that it fades (`near_eye` in space_glow.gdshader).
                let near = (0.22 * c.radius).min(0.6 * gaze.far);
                // Bright gas first, then what is near the middle of the window.
                let all: Vec<(f64, usize, Spot)> = c.parts().into_iter().enumerate().filter_map(|(k, (p, dark))| {
                    let d = d + p;
                    inside(d).filter(|_| d.length() > near).map(|off| (off + dark * half.length(), k + 1, c.spot.plus(p)))
                }).collect();
                let held = self.parts.get(&c.seed).and_then(|h| all.iter().find(|a| a.1 == *h));
                let (off, k, spot) = *held.or_else(|| all.iter().min_by(|a, b| a.0.total_cmp(&b.0)))?;
                Some((off - first, c, k, spot))
            }).collect();
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            self.parts.clear();
            for (_, c, part, spot) in row.into_iter().take(30) {
                if out.len() >= MOST / 2 + 1 {
                    break;
                }
                if free(spot.minus(eye)) {
                    let name = &names.entry(c.seed).or_insert_with(|| (cloud_name(n, c.seed, &zone(&c.spot)), String::new())).0;
                    // a name that goes to another part fades out here and in there: another key
                    let (key, radius) = if part == 0 { (c.seed, c.radius * 0.5) } else { (seed(&[c.seed, part as u64]), 0.0) };
                    if part > 0 {
                        self.parts.insert(c.seed, part);
                    }
                    out.push(Thing { key, title: name.clone(), note: format!("{}, {} ly", c.item, number(2.0 * c.radius / LIGHT_YEAR)), what: What::Spot(spot), radius, goal: Goal::Point(c.spot, 3.0 * c.radius), about: About::Cloud(Box::new(c.clone())) });
                }
            }
        }
        // Stars: the bright ones for a wide view, those like the Sun for a near one. A star that looks bright has its name
        // first, wherever it is: a supergiant outshines all from hundreds of light years, also in a near view. The many
        // weak bands count only near the target. Those that look as bright go from the middle of the window out.
        let mut row: Vec<(f64, &Sun)> = vec![];
        for (band, from, to, near) in [(0, 0.0, 6000.0, false), (1, 0.0, 900.0, false), (2, 0.5, 120.0, true), (3, 0.5, 9.0, true)] {
            if !(from..to).contains(&ly) {
                continue;
            }
            row.extend(stars.suns(band).iter().filter(|s| (!near || s.spot.minus(target).length() < 0.9 * gaze.far) && system.is_none_or(|y| y.sun.seed != s.seed)).filter_map(|s| {
                let (off, far) = (off(&s.spot), s.spot.minus(eye).length() / LIGHT_YEAR);
                // how bright it looks, in powers of ten, and 2 of them less at the edge of the window
                (off < half.length()).then(|| (-(s.bright / (far * far).max(1e-6)).log10() + 2.0 * off / half.length(), s))
            }));
        }
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        {
            for (_, s) in row.into_iter().take(80) {
                if out.len() >= MOST {
                    break;
                }
                if free(s.spot.minus(eye)) {
                    let (name, note) = names.entry(s.seed).or_insert_with(|| {
                        let y = g.system(s);
                        let life = if y.living().is_some() { ", life" } else { "" };
                        (StarName::new(n, s.seed, &zone(&s.spot)).text, format!("{}{}{life}", s.kind(), y.planets_text()))
                    });
                    out.push(Thing { key: s.seed, title: name.clone(), note: note.clone(), what: What::Spot(s.spot), radius: s.metres(), goal: Goal::Star(Box::new(s.clone()), false), about: About::Star(Box::new(s.clone())) });
                }
            }
        }
        // the regions of L1 and L2
        for (level, from, to) in [(1usize, 14_000.0, 4e5), (2, 1200.0, 14_000.0)] {
            if !(from..to).contains(&ly) {
                continue;
            }
            let e = 21 - level as u32;
            let (c, side) = (region_cell(level, target), 10i64.pow(level as u32));
            let reach = if level == 1 { 9 } else { 6 };
            let mut row = vec![];
            for x in (c[0] - reach).max(0)..=(c[0] + reach).min(side) {
                for y in (c[1] - reach).max(0)..=(c[1] + reach).min(side) {
                    let cell = [x, y, side / 2];
                    let p = region_middle(level, cell).ly();
                    if p.x.hypot(p.y) < 44_000.0 {
                        let spot = Spot::from_ly(DVec3::new(p.x, p.y, 0.0));
                        row.push((off(&spot), cell, spot));
                    }
                }
            }
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, cell, spot) in row {
                if out.len() >= MOST {
                    break;
                }
                if free(spot.minus(eye)) {
                    let key = seed(&[level as u64, cell[0] as u64, cell[1] as u64]);
                    let name = &names.entry(key).or_insert_with(|| (region_name(n, level, cell), String::new())).0;
                    let wide = 10f64.powi(e as i32);
                    out.push(Thing { key, title: name.clone(), note: format!("region, {} ly", number((wide / LIGHT_YEAR / 1000.0).round() * 1000.0)), what: What::Spot(spot), radius: 0.0, goal: Goal::Point(spot, 1.2 * wide), about: About::Region(spot, wide) });
                }
            }
        }
        self.all = out;
    }

    fn from_eye(&self, t: &Thing, system: Option<&System>, eye: &Spot, time: Time) -> Option<DVec3> {
        Some(match (&t.what, system) {
            (What::Spot(s), _) => s.minus(eye),
            (What::Star, Some(s)) => s.sun.spot.minus(eye),
            (What::Body(k), Some(s)) if s.bodies.get(*k).is_some_and(|b| b.seed == t.key) => s.sun.spot.minus(eye) + s.at(*k, time),
            _ => return None,
        })
    }
    /// `mouse`: pixels from the middle of the window
    pub fn place(&self, system: Option<&System>, eye: &Spot, gaze: &Gaze, time: Time, high: f32, mouse: Option<DVec2>) -> Vec<Mark> {
        let px = crate::camera::pixel(1.0, high) as f64;
        let way = mouse.map(|m| (gaze.right() * m.x - gaze.up() * m.y) * px - gaze.back()).map(DVec3::normalize);
        let marks = self.all.iter().filter_map(|t| {
            let d = self.from_eye(t, system, eye, time)?;
            let (at, edge) = (gaze.seen(d, high)?, t.radius / d.length().max(1.0) / px);
            let named = mouse.is_some_and(|m| on_name(m, at, edge, high));
            let near = mouse.zip(way).map_or(0.0, |(m, way)| if named { 1.0 } else { close(t, d, way, (at.distance(m) - edge.min(400.0)).max(0.0)) });
            Some((Mark { key: t.key, title: t.title.clone(), note: t.note.clone(), at, edge, near }, named))
        }).collect::<Vec<_>>();
        // on a name, that one grows, and a large thing round it does not
        let any = marks.iter().any(|m| m.1);
        marks.into_iter().map(|(mut m, named)| { if any && !named { m.near = m.near.min(0.25); } m }).collect()
    }
    /// A thing by its name, as the card shows it: one with a name in the window, or a cloud (it can be far from the
    /// middle). For a copied view; None while the clouds are not made yet.
    pub fn find(&mut self, atlas: &Atlas, stars: &Stars, name: &str) -> Option<Found> {
        if let Some(t) = self.all.iter().find(|t| t.title == name) {
            return Some(Found { title: t.title.clone(), note: t.note.clone(), about: t.about.clone() });
        }
        let n = &atlas.names;
        stars.clouds().find_map(|c| {
            let z = { let p = c.spot.ly(); n.zone_at(p.x, p.y) };
            let title = &self.names.entry(c.seed).or_insert_with(|| (cloud_name(n, c.seed, &z), String::new())).0;
            (title == name).then(|| Found { title: title.clone(), note: format!("{}, {} ly", c.item, number(2.0 * c.radius / LIGHT_YEAR)), about: About::Cloud(Box::new(c.clone())) })
        })
    }
    /// A point of the window is on a name, or on the place that it belongs to
    pub fn on_mark(&self, system: Option<&System>, eye: &Spot, gaze: &Gaze, time: Time, high: f32, at: DVec2) -> bool {
        let px = crate::camera::pixel(1.0, high) as f64;
        self.all.iter().any(|t| {
            let Some(d) = self.from_eye(t, system, eye, time) else { return false };
            gaze.seen(d, high).is_some_and(|p| p.distance(at) < NEAR || on_name(at, p, t.radius / d.length().max(1.0) / px, high))
        })
    }
    /// The named thing at a point of the window: from the eye, and the way to it. It is the one whose name grows most when
    /// the mouse is there (`place`): what a person sees is what a click takes.
    pub fn under(&self, system: Option<&System>, eye: &Spot, gaze: &Gaze, time: Time, high: f32, at: DVec2) -> Option<(DVec3, Goal, Found)> {
        let px = crate::camera::pixel(1.0, high) as f64;
        let way = ((gaze.right() * at.x - gaze.up() * at.y) * px - gaze.back()).normalize();
        self.all.iter().filter_map(|t| {
            let d = self.from_eye(t, system, eye, time)?;
            let p = gaze.seen(d, high)?;
            let edge = t.radius / d.length().max(1.0) / px;
            let from_middle = p.distance(at);
            // a name under the mouse goes first: it can be inside a large thing that is under the mouse too
            if on_name(at, p, edge, high) {
                return Some((2.0, from_middle, d, t));
            }
            let away = (from_middle - edge.min(400.0)).max(0.0);
            let near = close(t, d, way, away);
            (away < NEAR || near > 0.5).then_some((near, from_middle, d, t))
        }).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1))).map(|b| (b.2, b.3.goal.clone(), Found { title: b.3.title.clone(), note: b.3.note.clone(), about: b.3.about.clone() }))
    }
}
