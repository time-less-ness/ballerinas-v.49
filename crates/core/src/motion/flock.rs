//! A group of one kind, in time.

use super::air::{self, Want};
use super::ground;
use super::rules::{look_round, Group};
use super::style::{Form, Rhythm, Style};
use super::*;
use crate::seed::seed;
use rayon::prelude::*;
use std::f32::consts::TAU;

/// Seconds for one step. A picture between two steps is a mix of both.
pub(super) const STEP: f32 = 1.0 / 30.0;
/// Groups smaller than this are not worth many cores
const MANY: usize = 96;

/// Where one animal is and how it holds itself
#[derive(Clone, Copy, Debug)]
pub struct Show {
    /// The number of the animal. Its place in the list can change.
    pub who: u16,
    pub at: Vec3,
    pub turn: Quat,
    /// 0 is the standing mesh, 1 the flying one; between them both share the pixels
    pub air: f32,
    /// For the flying mesh
    pub limbs: Limbs,
    /// `Limbs::power` for the standing mesh
    pub stride: f32,
}

impl Show {
    pub fn on_foot(&self) -> Limbs {
        Limbs { power: self.stride, ..self.limbs }
    }
}

impl Show {
    pub(super) fn mix(&self, o: &Show, t: f32) -> Show {
        let m = |a: f32, b: f32| a + (b - a) * t;
        let (a, b) = (&self.limbs, &o.limbs);
        Show {
            who: self.who,
            at: self.at.lerp(o.at, t),
            turn: self.turn.lerp(o.turn, t),
            air: m(self.air, o.air),
            stride: m(self.stride, o.stride),
            limbs: Limbs { phase: a.phase + (b.phase - a.phase).rem_euclid(TAU) * t, power: m(a.power, b.power), raise: m(a.raise, b.raise), fold: m(a.fold, b.fold), look: m(a.look, b.look), down: m(a.down, b.down), brake: m(a.brake, b.brake), there: 1.0 },
        }
    }
}

/// What a group on the ground does as a whole
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Feeds,
    /// Up for so many seconds
    Up(f32),
    Lands,
}

pub struct Flock {
    pub style: Style,
    pub build: Build,
    birds: Vec<Bird>,
    /// Metres, in the frame of `floor`
    home: Vec2,
    /// The ground group: where it feeds
    field: Vec2,
    mood: Option<Mood>,
    seed: u64,
    dice: Dice,
    time: f64,
    /// Time that is not yet a full step
    rest: f32,
    tick: usize,
    /// Trees: metres
    least: f32,
    fright: f32,
    relay: f32,
}

impl Flock {
    /// How many are in the air, and on the ground
    pub fn counts(style: &Style, b: &Build) -> (usize, usize) {
        // giants need more room
        let few = (1.6 / b.span).clamp(0.15, 1.0);
        let n = |x: f32| if x < 1.0 { 0 } else { (x * few).round().max(x.min(3.0)) as usize };
        (n(style.count.0 + (style.count.1 - style.count.0) * b.social), n(style.feeding))
    }

    /// `feeds`: on the ground first. `least`: the height of the trees.
    #[allow(clippy::too_many_arguments)]
    pub fn new(mut style: Style, build: Build, n: usize, feeds: bool, home: Vec2, least: f32, s: u64, time: f64, floor: &(dyn Fn(Vec2) -> f32 + Sync)) -> Self {
        // tiny ones live nearer to the ground and to each other, so you still see them
        let small = (build.span / 0.35).sqrt().clamp(0.45, 1.0);
        (style.height, style.roam) = ((style.height.0 * small, style.height.1 * small), style.roam * small);
        let mut f = Flock { style, build, birds: vec![], home, field: home, mood: feeds.then_some(Mood::Feeds), seed: s, dice: Dice(s), time, rest: 0.0, tick: 0, least, fright: 3.0, relay: 45.0 };
        if style.form == Form::Dart {
            f.least = 0.0;
        }
        let k = build;
        let (low, high) = f.height();
        for i in 0..n {
            let mut d = Dice(seed(&[s, i as u64]));
            let spot = Vec2::from_angle(d.u() * TAU) * d.u().sqrt();
            let wide = if feeds { f.patch() } else { 0.6 * style.gap * k.span * (n as f32).cbrt() };
            let mut at = home + spot * wide;
            let mut heading = d.u() * TAU;
            if !feeds {
                match style.form {
                    Form::Vee | Form::Row => {
                        // on the ring, in the right order
                        let row = if style.form == Form::Row { i as f32 } else { i.div_ceil(2) as f32 };
                        let side = if style.form == Form::Row || i % 2 == 0 { 1.0 } else { -1.0 };
                        at = home + vec2(0.0, -f.roam()) + vec2(-1.05 * row, 0.92 * side * row) * k.span;
                        heading = 0.0;
                    }
                    Form::Circle => at = home + spot * 8.0 * k.span,
                    _ => heading = 0.3 * d.u() + (s % 7) as f32,
                }
            }
            let ground = floor(at);
            let u = d.u();
            let up = if feeds { 0.0 } else if style.form == Form::Vee || style.form == Form::Row { 0.5 * (low + high) } else { low + (high - low) * u };
            let place = vec3(at.x, ground + up, at.y);
            let v = if feeds || style.form == Form::Dart { Vec3::ZERO } else { vec3(heading.cos(), 0.0, heading.sin()) * k.cruise };
            let mut b = Bird::new(i as u16, place, heading, !feeds, d);
            (b.v, b.floor) = (v, ground);
            b.was = b.show();
            f.birds.push(b);
        }
        // some seconds, so the first picture is not the start pattern
        for _ in 0..if n == 0 { 0 } else { 150 } {
            f.step(floor, None);
        }
        f
    }

    pub fn len(&self) -> usize {
        self.birds.len()
    }
    pub fn is_empty(&self) -> bool {
        self.birds.is_empty()
    }
    pub fn home(&self) -> Vec2 {
        if self.mood.is_some() { self.field } else { self.home }
    }
    /// A new home. Who can be seen flies there; a group that is so far from the eyes that nobody can see it (`far`)
    /// starts outside of that distance, on the way in.
    pub fn move_home(&mut self, to: Vec2, eyes: Vec3, far: f32, floor: &(dyn Fn(Vec2) -> f32 + Sync)) {
        let old = self.home();
        self.home = to;
        if self.birds.iter().all(|b| b.at.distance(eyes) > far) {
            let from = eyes.xz() + (to - eyes.xz()).normalize_or(Vec2::X) * (far + 2.0 * self.patch() + 5.0);
            let from = if self.mood == Some(Mood::Feeds) && !self.style.flies { from } else if from.distance(to) > 600.0 { to + (from - to).normalize() * 600.0 } else { from };
            for b in &mut self.birds {
                let p = b.at.xz() - old + from;
                b.at = vec3(p.x, b.at.y - floor(b.at.xz()) + floor(p), p.y);
                b.was = b.show();
            }
            self.field = from;
            if !self.style.flies {
                self.home = from;
            }
        } else if self.mood == Some(Mood::Feeds) && self.style.flies {
            // all leave, and come down there
            self.birds.iter_mut().for_each(|b| b.alarm = 0.7);
        }
    }

    fn height(&self) -> (f32, f32) {
        let up = 2.2 * self.build.span;
        if self.style.form == Form::Dart { self.style.height } else { (self.style.height.0 + up, self.style.height.1 + 2.0 * up) }
    }
    fn roam(&self) -> f32 {
        // a fast flyer needs a wide turn
        self.style.roam.max(if self.style.form == Form::Dart { 0.0 } else { 0.35 * self.build.cruise * self.build.cruise / G * 2.0 + 12.0 * self.build.span })
    }
    /// Radius of the place where they feed
    fn patch(&self) -> f32 {
        (self.birds.capacity().max(self.style.feeding as usize) as f32).sqrt() * (2.2 * self.build.hip + 0.55 * self.build.span)
    }

    /// Goes to `time`. `danger` is what they fear: your eyes.
    pub fn update(&mut self, time: f64, floor: &(dyn Fn(Vec2) -> f32 + Sync), danger: Option<Vec3>) {
        // after a pause or a jump of the clock: go on from here
        self.rest += ((time - self.time) as f32).clamp(0.0, 0.2);
        self.time = time;
        while self.rest >= STEP {
            self.rest -= STEP;
            self.step(floor, danger);
        }
    }

    pub fn shows(&self) -> impl Iterator<Item = Show> + '_ {
        let t = self.rest / STEP;
        self.birds.iter().map(move |b| b.was.mix(&b.show(), t))
    }

    fn step(&mut self, floor: &(dyn Fn(Vec2) -> f32 + Sync), danger: Option<Vec3>) {
        self.tick += 1;
        self.whole(danger);
        let old = self.birds.clone();
        let (style, build, tick) = (self.style, self.build, self.tick);
        // a group that feeds flies as a loose one
        let form = if self.mood.is_some() && style.form != Form::Dart { Form::Free } else { style.form };
        let slow = self.tick as f32 * STEP * 0.05;
        let drift = if form == Form::Free { vec2((slow * 1.3 + self.seed as u8 as f32).sin(), (slow + 1.0).sin()) * 0.35 * self.roam() } else { Vec2::ZERO };
        let group = Group { all: &old, style: &style, build: &build, home: self.home + drift, height: self.height(), roam: self.roam(), seed: self.seed, least: self.least, form };
        let (field, patch) = (self.field, self.patch());
        let shy = style.shy + 5.0 * build.span;
        let one = |(i, b): (usize, &mut Bird)| {
            b.was = b.show();
            b.age += STEP;
            if (tick + i) % 4 == 0 {
                (b.near, b.near_count) = look_round(i, &old);
            }
            // the will is a slow noise with a spring to 0
            let push = vec2(b.dice.between(-1.0, 1.0), b.dice.between(-1.0, 1.0));
            b.will += (push * 5.5 - b.will * 0.9) * STEP;
            // ---- alarm goes from one to the next: a wave
            b.alarm = (b.alarm - 1.3 * STEP).max(0.0);
            let seen = b.near[..b.near_count as usize].iter().map(|&j| &old[j as usize]).find(|o| o.alarm > 0.55 && o.at.distance(b.at) < 6.0 * style.gap * build.span + 1.0);
            if let (Some(o), true) = (seen, b.alarm == 0.0) {
                (b.alarm, b.alarm_side) = ((o.alarm * 0.985).max(0.56), o.alarm_side);
            }
            let fear = danger.filter(|d| d.distance(b.at) < shy);
            if b.aloft {
                if let (Some(d), true) = (fear, b.alarm == 0.0) {
                    (b.alarm, b.alarm_side) = (1.0, if (d - b.at).dot(b.right()) > 0.0 { -1.0 } else { 1.0 });
                }
                if (tick + i) % 6 == 0 {
                    // below, and where it will be soon
                    let soon = b.at.xz() + b.v.xz() * 1.2;
                    b.floor = floor(b.at.xz()).max(floor(soon));
                }
                match (form, b.task) {
                    (Form::Dart, _) => dart(b, i, &group, floor),
                    (_, Task::Land) => {
                        if b.goal.y.is_nan() {
                            b.goal.y = floor(b.goal.xz()) + build.hip;
                        }
                        let down = air::land(b, &build, &style, STEP);
                        // a hill can be in the way
                        b.at.y = b.at.y.max(floor(b.at.xz()) + 0.5 * build.hip);
                        if down {
                            (b.aloft, b.task, b.timer, b.age) = (false, Task::Stand, b.dice.between(0.8, 2.5), 0.0);
                            (b.phase, b.floor, b.at.y) = (0.0, floor(b.at.xz()), b.at.y - build.hip);
                        }
                    }
                    _ => {
                        let mut w = group.want(i);
                        if b.age < 1.6 {
                            // the start: all it has
                            w = Want { side: w.side * 0.4 * b.age, speed: 1.1 * build.cruise, climb: 0.34 * build.cruise, rise: 0.0 };
                        }
                        if form == Form::Row && i > 0 && style.rhythm == Rhythm::FlapGlide && old[i - 1].glides != b.glides {
                            b.bout = b.bout.min(0.22);          // the beat runs along the row
                        } else if form == Form::Row && i > 0 {
                            b.bout = b.bout.max(0.3);
                        }
                        air::fly(b, w, &build, &style, STEP);
                        b.brake.to(0.0, 4.0, STEP);
                        if form == Form::Circle && b.at.y - b.floor > group.height.1.max(group.least) * (0.92 + 0.05 * b.will.y) {
                            b.leg = old[0].leg.max(b.leg) + (i == 0 || old[0].leg == b.leg) as u32;
                        }
                    }
                }
            } else {
                b.floor = floor(b.at.xz());
                if let (Some(d), true) = (fear, b.alarm == 0.0) {
                    b.alarm = 1.0;
                    b.look_to = 0.0;
                    b.goal = b.at + (b.at - d).with_y(0.0).normalize_or(Vec3::X) * 60.0 * build.hip;
                }
                // not all at the same moment
                if b.alarm > 0.0 && b.alarm < 0.82 && b.age > 1.0 {
                    if style.flies {
                        let (s, c) = (b.heading.0 + b.dice.between(-0.6, 0.6)).sin_cos();
                        b.v = vec3(c * 0.4 * build.cruise, 1.6 + 1.3 * build.span.sqrt(), s * 0.4 * build.cruise);
                        b.at.y = b.floor + build.hip;
                        (b.aloft, b.task, b.age, b.glides, b.bout) = (true, Task::Roam, 0.0, false, 1.5);
                        // the first beat goes down
                        (b.phase, b.power, b.brake) = (0.25 * TAU, Soft(1.2, 0.0), Soft(0.6, 0.0));
                        b.pitch = Soft(0.5, 0.0);
                    } else if b.task != Task::Run {
                        if fear.is_none() {
                            let away = danger.map_or(Vec3::X, |d| (b.at - d).with_y(0.0).normalize_or(Vec3::X));
                            b.goal = b.at + away * 60.0 * build.hip;
                        }
                        (b.task, b.timer) = (Task::Run, b.dice.between(1.6, 3.5));
                    }
                }
                if b.aloft {
                    return;
                }
                // stay apart, stay near, and all go slowly to one side
                let mut crowd = Vec2::from_angle(slow * 0.7) * 0.25;
                for o in b.near[..b.near_count as usize].iter().map(|&j| &old[j as usize]) {
                    let d = b.at.xz() - o.at.xz();
                    let near = 1.6 * build.hip + 0.45 * build.span;
                    crowd += d.normalize_or_zero() * (1.0 - d.length() / near).max(0.0);
                }
                let home = field - b.at.xz();
                crowd += home.normalize_or_zero() * (home.length() / patch - 0.8).clamp(0.0, 1.0);
                ground::walk(b, &build, crowd, STEP);
                b.floor = floor(b.at.xz());
            }
            // the two meshes change over some frames
            b.air = (b.air + if b.aloft { STEP } else { -STEP } / 0.22).clamp(0.0, 1.0);
        };
        if old.len() >= MANY {
            self.birds.par_iter_mut().enumerate().with_min_len(24).for_each(one);
        } else {
            self.birds.iter_mut().enumerate().for_each(one);
        }
    }

    /// What concerns the group as a whole
    fn whole(&mut self, danger: Option<Vec3>) {
        let n = self.birds.len();
        if n == 0 {
            return;
        }
        // one sees a hunter, or thinks so
        self.fright -= STEP;
        if self.fright <= 0.0 && self.style.fright > 0.0 {
            self.fright = self.style.fright * self.dice.between(0.5, 1.6);
            let b = &mut self.birds[(self.dice.u() * n as f32) as usize % n];
            if b.aloft {
                (b.alarm, b.alarm_side) = (1.0, if self.dice.u() < 0.5 { -1.0 } else { 1.0 });
            }
        }
        // the first one is tired: it goes to the end of its arm, and the arm moves up
        self.relay -= STEP;
        if self.relay <= 0.0 && matches!(self.style.form, Form::Vee | Form::Row) && self.mood.is_none() {
            self.relay = self.dice.between(35.0, 70.0);
            let arm: Vec<usize> = if self.style.form == Form::Row { (0..n).collect() } else { std::iter::once(0).chain((1..n).step_by(2)).collect() };
            arm.windows(2).for_each(|w| self.birds.swap(w[0], w[1]));
        }
        let up = self.birds.iter().filter(|b| b.aloft).count();
        match &mut self.mood {
            Some(Mood::Feeds) if up * 2 > n => self.mood = Some(Mood::Up(self.dice.between(9.0, 20.0))),
            Some(Mood::Up(t)) => {
                *t -= STEP;
                if *t <= 0.0 {
                    // a new field near home, away from you
                    let danger = danger.map(|d| d.xz());
                    let roam = self.roam().min(self.style.roam.max(40.0));
                    let mut best = (f32::MIN, self.home);
                    for _ in 0..8 {
                        let p = self.home + Vec2::from_angle(self.dice.u() * TAU) * roam * self.dice.between(0.2, 1.0);
                        let score = danger.map_or(0.0, |d| p.distance(d).min(3.0 * self.style.shy + 25.0));
                        if score > best.0 {
                            best = (score, p);
                        }
                    }
                    self.field = best.1;
                    self.mood = Some(Mood::Lands);
                }
            }
            Some(Mood::Lands) if up == 0 => self.mood = Some(Mood::Feeds),
            _ => {}
        }
        if self.mood == Some(Mood::Lands) {
            let (field, patch) = (self.field, self.patch());
            for b in self.birds.iter_mut().filter(|b| b.aloft && b.task == Task::Roam && b.age > 2.0) {
                // some come down first, the others see it
                if b.dice.u() < STEP * 0.5 {
                    let p = field + Vec2::from_angle(b.dice.u() * TAU) * b.dice.u().sqrt() * patch;
                    b.goal = vec3(p.x, f32::NAN, p.y);
                    b.task = Task::Land;
                }
            }
        }
    }
}

/// From flower to flower; sometimes one chases another
fn dart(b: &mut Bird, me: usize, g: &Group, floor: &(dyn Fn(Vec2) -> f32 + Sync)) {
    b.timer -= STEP;
    let n = g.all.len();
    if b.timer <= 0.0 {
        let chase = b.dice.u() < 0.18 && n > 1;
        let p = if chase { b.leg = ((me + 1 + (b.dice.u() * (n - 1) as f32) as usize) % n) as u32 + 1; b.at.xz() } else {
            b.leg = 0;
            // mostly to a flower near by
            let near = b.at.xz() + Vec2::from_angle(b.dice.u() * TAU) * b.dice.between(0.6, 4.0);
            if near.distance(g.home) < g.roam && b.dice.u() < 0.8 { near } else { g.home + Vec2::from_angle(b.dice.u() * TAU) * b.dice.u().sqrt() * g.roam }
        };
        b.goal = vec3(p.x, floor(p) + b.dice.between(g.height.0, g.height.1), p.y);
        b.timer = b.dice.between(0.9, 3.4);
    }
    if b.leg > 0 {
        let o = &g.all[(b.leg as usize - 1) % n];
        b.goal = o.at - o.v.normalize_or(Vec3::X) * 3.0 * g.build.span;
    }
    if b.alarm > 0.95 {
        b.goal += b.right() * b.alarm_side * 1.5;
        b.timer = 0.8;
    }
    b.floor = floor(b.at.xz());
    b.goal.y = b.goal.y.max(b.floor + 0.3);
    air::hover(b, g.build, STEP);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;
    use crate::place::Place;

    fn hills(p: Vec2) -> f32 {
        4.0 * (p.x * 0.02).sin() + 3.0 * (p.y * 0.03).cos()
    }

    /// One flock for each way to live, with a real kind
    fn each(feeds: bool, mut test: impl FnMut(&str, Way, Flock)) {
        let atlas = Atlas::load();
        let place = Place::random(&atlas, 7, 0);
        for (name, way) in [("sparrow", Way::Loose), ("crow", Way::Troop), ("starling", Way::Cloud), ("plover", Way::Shore), ("goose", Way::Vee), ("pelican", Way::Row), ("vulture", Way::Circle), ("falcon", Way::Lone), ("hummingbird", Way::Dart), ("bat", Way::Swarm), ("ostrich", Way::Foot), ("quail", Way::Flush)] {
            // the search can find an item of another recipe with that word
            let k = *atlas.search(name).iter().find(|&&k| matches!(&atlas.library.items[k].recipe().make, crate::form::Make::Flyer(p) if p.way == way) && (0.05..3.0).contains(&atlas.thing(k, &place, 1).reach())).unwrap_or_else(|| panic!("no {name}"));
            let t = atlas.thing(k, &place, 1);
            let (style, build) = t.moves().unwrap();
            let (air, ground) = Flock::counts(&style, &build);
            let n = if feeds { ground } else { air };
            if n > 0 {
                test(name, way, Flock::new(style, build, n, feeds, Vec2::ZERO, 0.0, 5, 100.0, &hills));
            }
        }
    }

    fn median(mut v: Vec<f32>) -> f32 {
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    }

    /// Whatever they do, no place, speed, direction or wing jumps, and nobody is in the ground or far away
    #[test]
    fn all_move_as_things_with_mass() {
        for feeds in [false, true] {
            each(feeds, |name, _, mut f| {
                let mut t = 100.0;
                let far = f.roam() * 3.0 + 60.0 * f.build.span + 40.0;
                let mut last: Vec<(Show, Vec3)> = f.shows().map(|s| (s, Vec3::NAN)).collect();
                for step in 0..1500 {
                    t += STEP as f64 * 1.000001;
                    // you come near after 10 seconds, and stand there for 5
                    let danger = (300..450).contains(&step).then(|| f.birds[0].was.at + Vec3::X);
                    f.update(t, &hills, danger);
                    for (i, s) in f.shows().enumerate() {
                        let (i, slot) = (s.who as usize, i);
                        let (was, v) = last[i];
                        let who = format!("{name} {i}, step {step}, aloft {}, {:?}", f.birds[slot].aloft, f.birds[slot].task);
                        assert!(s.at.is_finite() && s.turn.is_finite(), "{who}");
                        assert!(s.at.y > hills(s.at.xz()) - 0.05 - 0.3 * f.build.span, "{who}: {} under the ground", hills(s.at.xz()) - s.at.y);
                        assert!(s.at.length() < far, "{who}: {} m away", s.at.length());
                        let now = (s.at - was.at) / STEP;
                        // the start from the ground is a jump of the legs, and the hop too
                        let steady = f.birds[slot].aloft && f.birds[slot].age > 0.3;
                        if v.is_finite() && steady && f.style.form != Form::Vee {
                            assert!((now - v).length() < (6.0 * G * STEP).max(0.35 * f.build.cruise), "{who}: speed jumps by {}", (now - v).length());
                        }
                        assert!(s.turn.angle_between(was.turn) < 0.9, "{who}: turns by {}", s.turn.angle_between(was.turn));
                        assert!(!steady || (s.limbs.power - was.limbs.power).abs() < 0.75 && (s.limbs.fold - was.limbs.fold).abs() < 0.5, "{who}: wings jump from {:.2}, {:.2} to {:.2}, {:.2}", was.limbs.power, was.limbs.fold, s.limbs.power, s.limbs.fold);
                        last[i] = (s, if steady { now } else { Vec3::NAN });
                    }
                }
            });
        }
    }

    /// The forms come from the rules
    #[test]
    fn flocks_have_their_form() {
        each(false, |name, way, mut f| {
            let (mut gaps, mut same, mut slot, mut roll, mut glide, mut high) = (vec![], vec![], vec![], vec![], 0.0, vec![]);
            for s in 0..40 {
                (0..30).for_each(|_| f.step(&hills, None));
                if s < 10 { continue; }
                let n = f.birds.len();
                for (i, b) in f.birds.iter().enumerate() {
                    gaps.push(f.birds.iter().enumerate().filter(|o| o.0 != i).map(|o| o.1.at.distance(b.at)).fold(f32::MAX, f32::min) / f.build.span);
                    let near = &b.near[..b.near_count as usize];
                    if !near.is_empty() {
                        same.push(near.iter().map(|&j| f.birds[j as usize].v.normalize_or_zero()).sum::<Vec3>().length() / near.len() as f32);
                    }
                    if i > 0 && matches!(f.style.form, Form::Vee | Form::Row) {
                        let next = if f.style.form == Form::Row { i - 1 } else { i.saturating_sub(2) };
                        slot.push(f.birds[next].at.distance(b.at) / f.build.span);
                    }
                    roll.push(b.roll.0.abs());
                    glide += b.glides as i32 as f32 / n as f32 / 30.0;
                    high.push(b.at.y - hills(b.at.xz()));
                }
            }
            let (gap, same) = (median(gaps), if same.is_empty() { 1.0 } else { median(same) });
            println!("{name:12} {:4} birds, span {:.2} m, {:4.1} m/s, {:4.1} beats/s: gap {gap:.1} spans, same direction {same:.2}, roll {:.2}, glides {glide:.2}, height {:.1} m{}", f.len(), f.build.span, f.build.cruise, f.build.beats, median(roll), median(high), if slot.is_empty() { String::new() } else { format!(", to the next {:.2} spans", median(slot.clone())) });
            match way {
                Way::Cloud | Way::Shore => assert!(same > 0.93 && gap > 0.3 * f.style.gap && gap < 1.6 * f.style.gap),
                Way::Swarm => assert!(same < 0.9 && gap > 1.0),
                Way::Vee | Way::Row => assert!((median(slot) - 1.4).abs() < 0.35),
                Way::Circle => assert!(glide > 0.6),
                Way::Loose | Way::Troop => assert!(gap > 1.0 && gap < 3.0 * f.style.gap),
                _ => {}
            }
        });
    }

    /// You come near: all go up, fly round, and come down again at another place
    #[test]
    fn a_fright_lifts_the_group_and_it_comes_down_again() {
        each(true, |name, _, mut f| {
            let start = f.field;
            let you = f.birds[0].at + Vec3::Y;
            let mut up = 0;
            for _ in 0..90 {
                f.step(&hills, Some(you));
                up = up.max(f.birds.iter().filter(|b| b.aloft).count());
            }
            if !f.style.flies {
                assert_eq!(up, 0);
                return;
            }
            assert!(up * 10 >= f.len() * 8, "{name}: {up} of {} went up", f.len());
            let mut t = 0.0;
            while f.birds.iter().any(|b| b.aloft) {
                f.step(&hills, Some(you));
                t += STEP;
                assert!(t < 120.0, "{name}: {} did not come down", f.birds.iter().filter(|b| b.aloft).count());
            }
            println!("{name:12} all down after {t:.0} s, {:.0} m from the old place", start.distance(f.field));
        });
    }

    #[test]
    fn the_same_flock_each_time() {
        let make = || { let mut v = vec![]; each(false, |_, _, mut f| { f.update(100.15, &hills, None); v.extend(f.shows().map(|s| s.at.to_array())) }); v };
        assert!(make() == make());
    }
}
