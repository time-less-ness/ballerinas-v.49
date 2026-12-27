//! Animals on legs, in a group, in time: stand and look, walk, run from you, feed, lie down, and the movement of
//! their own. Steps of 1/30 s, as a flock. The ground is a function; each animal gives a place, a turn and its pose.

use super::flock::{Show, STEP};
use super::habit::{Act, Habit};
use super::{short, Soft, G};
use crate::form::bodies::walker;
use crate::form::inputs::{Inputs, Values};
use crate::form::parts::Stance;
use crate::form::stride::{duty, Walk};
use crate::form::tools::{lerp, ss, Dice};
use crate::seed::seed;
use glam::*;
use std::f32::consts::{PI, TAU};

/// What the body of a kind can do: all from its size and legs
#[derive(Clone, Copy, Debug)]
pub struct Stride {
    /// Metres: nose to rump, and the hip joint over the ground
    pub long: f32,
    pub hip: f32,
    /// Metres each second
    pub walk: f32,
    pub trot: f32,
    pub run: f32,
    /// The fastest gait: 1 for two legs and giants, 2 gallop, 3 bound
    pub top: f32,
    pub act: Act,
    pub habit: Habit,
    /// How much this kind likes company, 0 to 1
    pub social: f32,
}

/// The five movements, and rest
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    Stand,
    Walk,
    Run,
    Feed,
    Own,
    Lie,
}

impl Move {
    pub const ALL: [Move; 6] = [Move::Stand, Move::Walk, Move::Run, Move::Feed, Move::Own, Move::Lie];
}

impl Stride {
    pub fn new(parts: &walker::Parts, v: &Values, level: f32) -> Self {
        let w = walker::Walker::read(v);
        let s = walker::size(v, level);
        let hip = s.hip.max(1e-3);
        let heavy = parts.stance.contains(&Stance::Pillar) || hip > 1.6;
        // Froude number: animals of all sizes walk at about 0.25 and change to a run near 0.5 to 1 (Alexander 1989)
        let froude = |f: f32| (f * G * hip).sqrt();
        let walk = froude(0.25);
        let trot = froude(0.9);
        let run = w.speed.clamp(trot * 1.25, froude(10.0) + 0.3);
        let top = if s.two_legs || heavy { 1.0 } else if parts.act == Act::Bound { 3.0 } else { 2.0 };
        Stride { long: s.long, hip, walk, trot, run: if heavy { run.min(trot * 1.5) } else { run }, top, act: parts.act, habit: parts.band.habit(), social: 1.0 - w.meat_eater * 0.5 }
    }
    /// The gait for a speed: walk, then trot, then gallop
    pub fn gait(&self, v: f32) -> f32 {
        (ss(self.walk * 1.15, self.walk * 1.7, v) + ss(self.trot * 1.25, self.trot * 1.7, v)).min(self.top.min(2.0))
    }
    /// Half of a stride, for a hip of 1. Longer strides at a higher speed (Alexander 1976).
    pub fn power(&self, v: f32, gait: f32) -> f32 {
        let fr = v * v / (G * self.hip);
        (1.0 * fr.powf(0.3) * duty(gait)).clamp(0.0, 0.8)
    }
    /// Radians of the stride each second, so that a foot on the ground does not slide
    pub fn rate(&self, v: f32, gait: f32, power: f32) -> f32 {
        TAU * v * duty(gait) / (2.0 * power.max(0.06) * self.hip)
    }
    /// One stride at the speed of a walk, in seconds
    pub fn beat(&self) -> f32 {
        let g = self.gait(self.walk);
        TAU / self.rate(self.walk, g, self.power(self.walk, g))
    }
    /// The pose while it walks, at `t` seconds
    pub fn walking(&self, t: f32) -> Walk {
        self.show(Move::Walk, (t / self.beat()).fract())
    }
    /// The seconds of one round of a movement, for a film
    pub fn round(&self, m: Move) -> f32 {
        match m {
            Move::Walk => self.beat(),
            Move::Run => { let (v, g) = self.running(); TAU / self.rate(v, g, self.power(v, g)) }
            Move::Stand | Move::Feed => 3.0,
            _ => 4.0,
        }
    }
    fn running(&self) -> (f32, f32) {
        let v = self.run * 0.85;
        (v, if self.act == Act::Bound { 3.0 } else { self.gait(v) })
    }
    /// The pose at `x` (0 to 1) in one round of a movement
    pub fn show(&self, m: Move, x: f32) -> Walk {
        let wave = (PI * x).sin().powi(2);
        let one = Walk::STILL;
        match m {
            Move::Stand => Walk { look: 0.9 * (TAU * x).sin(), ..one },
            Move::Walk => { let g = self.gait(self.walk); Walk { phase: TAU * x, gait: g, power: self.power(self.walk, g), ..one } }
            Move::Run => { let (v, g) = self.running(); Walk { phase: TAU * x, gait: g, power: self.power(v, g), ..one } }
            Move::Feed => Walk { down: ss(0.0, 0.3, x) * (1.0 - ss(0.75, 1.0, x)) * (0.85 + 0.15 * (x * 30.0).sin()), ..one },
            Move::Lie => Walk { rest: ss(0.0, 0.35, x) * (1.0 - ss(0.7, 1.0, x)), ..one },
            Move::Own => match self.act {
                Act::Bound => Walk { phase: TAU * x, gait: 3.0, power: self.power(self.run * 0.6, 3.0), act: 0.6, ..one },
                Act::Sprint => { let v = self.run; Walk { phase: TAU * x, gait: 1.0, power: self.power(v, 1.0) * 1.1, act: 1.0, ..one } }
                Act::Rear => Walk { rest: -wave, act: wave, look: 0.5 * (TAU * x).sin() * wave, ..one },
                Act::Howl | Act::Dash => Walk { rest: -ss(0.0, 0.3, x) * (1.0 - ss(0.75, 1.0, x)), act: ss(0.2, 0.45, x) * (1.0 - ss(0.65, 0.85, x)), ..one },
                Act::Trunk => Walk { act: wave, look: 0.3 * (TAU * x).sin(), ..one },
                Act::Sit => Walk { rest: -ss(0.0, 0.3, x) * (1.0 - ss(0.75, 1.0, x)), look: 0.6 * (TAU * x).sin(), ..one },
            },
        }
    }
}

/// What one animal does now
#[derive(Clone, Copy, PartialEq, Debug)]
enum Job {
    Stand,
    Walk,
    Feed,
    Lie,
    Own,
    Flee,
}

/// What the group does as a whole
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Graze,
    /// All go to a new place
    Travel,
    Rest,
    /// All do their own movement at once (a pack howls)
    Own,
}

#[derive(Clone, Debug)]
struct Beast {
    id: u16,
    /// The feet, on the ground. Metres.
    at: Vec3,
    /// Radians: 0 looks along +x, positive turns to +z
    heading: Soft,
    speed: f32,
    gait: Soft,
    power: Soft,
    phase: f32,
    look: Soft,
    look_to: f32,
    bout: f32,
    down: Soft,
    rest: Soft,
    act: Soft,
    pitch: Soft,
    roll: Soft,
    job: Job,
    timer: f32,
    goal: Vec2,
    /// 1 at a fright, then less; and the way away
    alarm: f32,
    away: Vec2,
    /// A short dash, and how long it lasts
    dash: f32,
    /// Its own size, near 1
    me: f32,
    dice: Dice,
    was: Show,
}

impl Beast {
    fn ahead(&self) -> Vec2 {
        Vec2::from_angle(self.heading.0)
    }
    fn show(&self) -> Show {
        let turn = Quat::from_rotation_y(-self.heading.0) * Quat::from_rotation_z(self.pitch.0) * Quat::from_rotation_x(self.roll.0);
        let w = Walk { phase: self.phase, power: self.power.0.max(0.0), gait: self.gait.0.clamp(0.0, 3.0), rest: self.rest.0.clamp(-1.0, 1.0), look: self.look.0, down: self.down.0.clamp(0.0, 1.0), act: self.act.0.clamp(0.0, 1.0), there: 1.0 };
        Show { who: self.id, at: self.at, turn, air: 0.0, limbs: w.limbs(), stride: w.power }
    }
}

pub struct Herd {
    pub stride: Stride,
    beasts: Vec<Beast>,
    home: Vec2,
    /// Where the group goes now
    goal: Vec2,
    mood: Mood,
    timer: f32,
    dice: Dice,
    time: f64,
    rest: f32,
}

impl Herd {
    /// How many in a group
    pub fn count(s: &Stride) -> usize {
        let h = &s.habit;
        let n = lerp(h.count.0, h.count.1, s.social);
        // giants need more room, and tiny ones are many
        (n * (1.5 / s.long.max(0.05)).sqrt().clamp(0.4, 1.5)).round().max(1.0) as usize
    }
    /// The radius of the place where they keep together, in metres
    fn patch(&self) -> f32 {
        (self.beasts.len() as f32).sqrt() * self.stride.habit.gap * self.stride.long * 1.1 + self.stride.long
    }
    fn roam(&self) -> f32 {
        self.stride.habit.roam * self.stride.long.sqrt().max(0.3)
    }
    fn shy(&self) -> f32 {
        self.stride.habit.shy * (0.35 + 0.65 * self.stride.long.sqrt())
    }

    pub fn new(stride: Stride, n: usize, home: Vec2, s: u64, time: f64, floor: &(dyn Fn(Vec2) -> f32 + Sync)) -> Self {
        let mut h = Herd { stride, beasts: vec![], home, goal: home, mood: Mood::Graze, timer: 5.0, dice: Dice(s), time, rest: 0.0 };
        let wide = (n as f32).sqrt() * stride.habit.gap * stride.long;
        for i in 0..n {
            let mut d = Dice(seed(&[s, i as u64, 3]));
            let p = home + Vec2::from_angle(d.u() * TAU) * d.u().sqrt() * wide;
            let heading = d.u() * TAU;
            let soft = Soft::default();
            let mut b = Beast {
                id: i as u16, at: vec3(p.x, floor(p), p.y), heading: Soft(heading, 0.0), speed: 0.0, gait: soft, power: soft, phase: d.u() * TAU,
                look: soft, look_to: 0.0, bout: d.u() * 2.0, down: soft, rest: soft, act: soft, pitch: soft, roll: soft, job: Job::Stand, timer: d.u() * 4.0,
                goal: p, alarm: 0.0, away: Vec2::X, dash: 0.0, me: d.between(0.9, 1.08), dice: d,
                was: Show { who: i as u16, at: Vec3::ZERO, turn: Quat::IDENTITY, air: 0.0, limbs: Walk::STILL.limbs(), stride: 0.0 },
            };
            b.was = b.show();
            h.beasts.push(b);
        }
        // some seconds, so the first picture is not the start pattern
        for _ in 0..if n == 0 { 0 } else { 150 } {
            h.step(floor, None);
        }
        h
    }

    pub fn len(&self) -> usize {
        self.beasts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.beasts.is_empty()
    }
    pub fn home(&self) -> Vec2 {
        self.home
    }
    /// The size of each one, near 1
    pub fn sizes(&self) -> impl Iterator<Item = f32> + '_ {
        self.beasts.iter().map(|b| b.me)
    }

    /// A new home. If nobody can see the group (`far` from the eyes), it moves there at once.
    pub fn move_home(&mut self, to: Vec2, eyes: Vec3, far: f32, floor: &(dyn Fn(Vec2) -> f32 + Sync)) {
        let old = self.home;
        self.home = to;
        self.goal = to;
        if self.beasts.iter().all(|b| b.at.distance(eyes) > far) {
            for b in &mut self.beasts {
                let p = b.at.xz() - old + to;
                b.at = vec3(p.x, floor(p), p.y);
                b.goal = p;
                b.was = b.show();
            }
        } else {
            self.mood = Mood::Travel;
            self.timer = 40.0;
        }
    }

    pub fn update(&mut self, time: f64, floor: &(dyn Fn(Vec2) -> f32 + Sync), danger: Option<Vec3>) {
        self.rest += ((time - self.time) as f32).clamp(0.0, 0.2);
        self.time = time;
        while self.rest >= STEP {
            self.rest -= STEP;
            self.step(floor, danger);
        }
    }

    pub fn shows(&self) -> impl Iterator<Item = Show> + '_ {
        let t = self.rest / STEP;
        self.beasts.iter().map(move |b| b.was.mix(&b.show(), t))
    }

    fn whole(&mut self) {
        self.timer -= STEP;
        let centre = self.beasts.iter().map(|b| b.at.xz()).sum::<Vec2>() / self.beasts.len().max(1) as f32;
        if self.mood == Mood::Travel && centre.distance(self.goal) < self.patch() * 0.6 {
            self.timer = self.timer.min(0.0);
        }
        if self.timer > 0.0 {
            return;
        }
        let h = self.stride.habit;
        let u = self.dice.u();
        (self.mood, self.timer) = match self.mood {
            Mood::Graze if u < 0.4 => {
                // a new place near home
                let r = self.roam();
                self.goal = self.home + Vec2::from_angle(self.dice.u() * TAU) * r * self.dice.between(0.3, 1.0);
                (Mood::Travel, 60.0)
            }
            Mood::Graze if u < 0.4 + h.rest => (Mood::Rest, self.dice.between(25.0, 50.0)),
            Mood::Graze if u < 0.55 + h.rest && self.stride.act == Act::Howl => (Mood::Own, 6.0),
            _ => (Mood::Graze, self.dice.between(20.0, 45.0)),
        };
    }

    fn step(&mut self, floor: &(dyn Fn(Vec2) -> f32 + Sync), danger: Option<Vec3>) {
        if self.beasts.is_empty() {
            return;
        }
        self.whole();
        let old: Vec<(Vec2, f32, Vec2, f32)> = self.beasts.iter().map(|b| (b.at.xz(), b.alarm, b.away, b.heading.0)).collect();
        let (k, mood, goal, patch, shy) = (self.stride, self.mood, self.goal, self.patch(), self.shy());
        let centre = old.iter().map(|o| o.0).sum::<Vec2>() / old.len() as f32;
        for (i, b) in self.beasts.iter_mut().enumerate() {
            b.was = b.show();
            let here = b.at.xz();
            // ---- fear: you, or one near that runs
            b.alarm = (b.alarm - STEP / 7.0).max(0.0);
            if let Some(d) = danger.filter(|d| d.xz().distance(here) < shy * b.me) {
                if b.alarm < 0.5 {
                    b.alarm = 1.0;
                }
                b.away = (here - d.xz()).normalize_or(Vec2::X);
            }
            if b.alarm < 0.5 {
                if let Some(o) = old.iter().find(|o| o.1 > 0.7 && o.0.distance(here) < 4.0 * k.habit.gap * k.long + 2.0) {
                    b.alarm = o.1 * 0.95;
                    b.away = (o.2 + Vec2::from_angle(b.dice.u() * TAU) * 0.3).normalize_or(Vec2::X);
                }
            }
            // ---- what next
            b.timer -= STEP;
            let fleeing = b.alarm > 0.35;
            if fleeing {
                if b.job != Job::Flee {
                    b.job = Job::Flee;
                }
            } else if b.job == Job::Flee {
                // stop, and look back at what was there
                (b.job, b.timer) = (Job::Stand, b.dice.between(3.0, 6.0));
                b.look_to = short(b.heading.0, (-b.away).to_angle()).clamp(-1.4, 1.4);
                b.bout = 2.5;
            } else if b.timer <= 0.0 || (mood == Mood::Travel && b.job != Job::Walk) || (mood == Mood::Own && b.job != Job::Own) {
                let u = b.dice.u();
                let h = k.habit;
                (b.job, b.timer) = match mood {
                    Mood::Travel => (Job::Walk, 99.0),
                    Mood::Rest if u < 0.8 => (Job::Lie, b.dice.between(15.0, 40.0)),
                    Mood::Own => (Job::Own, 6.0),
                    _ if u < h.feed => (Job::Feed, b.dice.between(3.0, 9.0)),
                    _ if u < h.feed + 0.2 => (Job::Walk, 8.0),
                    _ if u < h.feed + 0.27 && k.act != Act::Howl => (Job::Own, if k.act == Act::Bound { 2.5 } else { 5.0 }),
                    _ => (Job::Stand, b.dice.between(2.0, 6.0)),
                };
                if b.job == Job::Walk && mood != Mood::Travel {
                    // a few steps to a spot near the others
                    let spot = centre + Vec2::from_angle(b.dice.u() * TAU) * b.dice.u().sqrt() * patch;
                    b.goal = here.lerp(spot, 0.6) + b.ahead() * k.long;
                }
                if b.job == Job::Own && k.act == Act::Bound {
                    b.goal = here + Vec2::from_angle(b.heading.0 + b.dice.between(-1.0, 1.0)) * k.run * 2.5;
                }
            }
            // ---- where to, and how fast
            let mut speed = 0.0;
            let mut to = b.goal;
            match b.job {
                Job::Flee => {
                    to = here + b.away * 10.0 * k.long;
                    speed = k.run * lerp(0.6, 1.0, b.alarm) * b.me;
                }
                Job::Walk => {
                    if mood == Mood::Travel {
                        // the first goes to the goal; the others follow the one in front, or keep near it
                        to = if i == 0 || k.habit.follow < 0.1 { goal + Vec2::from_angle(i as f32 * 2.4) * patch * 0.5 } else {
                            let o = old[i - 1];
                            o.0 - Vec2::from_angle(o.3) * k.habit.gap * k.long * 1.3
                        };
                        speed = lerp(k.walk, k.trot * 0.9, k.habit.travel) * (0.85 + 0.3 * ss(0.0, 3.0 * k.long, to.distance(here)));
                    } else {
                        speed = k.walk * 0.8;
                    }
                    if to.distance(here) < 0.4 * k.long && mood != Mood::Travel {
                        (b.job, b.timer) = (Job::Stand, b.dice.between(1.0, 4.0));
                    }
                    if k.act == Act::Dash {
                        // short dashes, then still
                        b.dash -= STEP;
                        if b.dash < -b.dice.between(0.6, 1.6) {
                            b.dash = b.dice.between(0.25, 0.6);
                        }
                        speed = if b.dash > 0.0 { k.run * 0.8 } else { 0.0 };
                    }
                }
                Job::Own if k.act == Act::Bound || k.act == Act::Sprint => {
                    speed = k.run * if k.act == Act::Bound { 0.6 } else { 1.0 };
                    if to.distance(here) < k.long {
                        b.timer = 0.0;
                    }
                }
                _ => {}
            }
            // stay apart, and keep near the group
            let mut push = Vec2::ZERO;
            for (j, o) in old.iter().enumerate() {
                let d = here - o.0;
                let near = k.habit.gap * k.long;
                if j != i && d.length() < near {
                    push += d.normalize_or(Vec2::X) * (1.0 - d.length() / near);
                }
            }
            let out = here - centre;
            if !fleeing && out.length() > patch * 1.5 && mood != Mood::Travel {
                to = centre;
                speed = speed.max(k.walk * 0.8);
            }
            let want = (to - here).normalize_or(b.ahead()) + push * 1.5;
            let turn = if speed > 0.01 || push.length() > 0.3 { short(b.heading.0, want.to_angle()) } else { 0.0 };
            if speed < 0.01 && push.length() > 0.3 {
                speed = k.walk * 0.5;
            }
            let nimble = (4.0 / k.long.sqrt()).clamp(1.5, 9.0);
            b.heading.to(b.heading.0 + turn.clamp(-1.2, 1.2), nimble, STEP);
            // it slows down to turn, and speeds up as a thing with mass
            let speed = speed * (1.25 - turn.abs()).clamp(0.2, 1.0);
            let most = G * if speed > b.speed { 0.35 } else { 0.6 } * STEP * (1.0 + 2.0 / k.long.max(0.1)).min(4.0);
            b.speed += (speed - b.speed).clamp(-most, most);
            let p = here + b.ahead() * b.speed * STEP;
            b.at = vec3(p.x, floor(p), p.y);
            // ---- the body on the slope
            let (f, r) = (b.ahead() * k.long * 0.35, b.ahead().perp() * k.long * 0.12);
            let slope = ((floor(p + f) - floor(p - f)) / (2.0 * f.length().max(1e-3))).atan();
            let tilt = ((floor(p - r) - floor(p + r)) / (2.0 * r.length().max(1e-3))).atan();
            b.pitch.to(slope.clamp(-0.6, 0.6), 8.0, STEP);
            b.roll.to(0.5 * tilt.clamp(-0.5, 0.5), 8.0, STEP);
            // ---- legs
            let bound = (b.job == Job::Flee || b.job == Job::Own) && k.act == Act::Bound && b.speed > k.trot;
            let g = if bound { 3.0 } else { k.gait(b.speed) };
            b.gait.to(g, 5.0, STEP);
            b.power.to(if b.speed > 0.02 * k.walk { k.power(b.speed, b.gait.0) } else { 0.0 }, 6.0, STEP);
            if b.power.0 > 0.01 {
                b.phase = (b.phase + k.rate(b.speed, b.gait.0, b.power.0) * STEP).rem_euclid(TAU);
            }
            // ---- head, rest and its own movement
            let feeds = b.job == Job::Feed && b.speed < 0.3 * k.walk;
            let nip = 0.85 + 0.15 * (b.timer * 2.3).sin();
            b.down.to(if feeds { nip } else { 0.0 }, 3.0, STEP);
            b.bout -= STEP;
            if b.bout <= 0.0 {
                b.bout = b.dice.between(1.0, 4.0);
                b.look_to = if b.speed > 0.5 * k.walk || feeds { b.dice.between(-0.2, 0.2) } else { b.dice.between(-1.1, 1.1) };
            }
            b.look.to(b.look_to + turn * 0.6, 4.0, STEP);
            let own = b.job == Job::Own;
            let sit = match k.act { Act::Howl => -0.8, Act::Rear | Act::Dash => -1.0, Act::Sit => -0.8, _ => 0.0 };
            let rest = if b.job == Job::Lie { 1.0 } else if own && b.speed < 0.2 * k.walk { sit } else { 0.0 };
            b.rest.to(rest, 1.8, STEP);
            let act = match k.act {
                Act::Howl | Act::Dash => own as i32 as f32 * ss(0.5, 0.7, -b.rest.0),
                Act::Trunk => own as i32 as f32 * (0.5 - 0.5 * (b.timer * 1.6).cos()),
                Act::Rear => own as i32 as f32 * 0.6,
                Act::Bound => bound as i32 as f32 * 0.6,
                Act::Sprint => (b.speed > k.trot) as i32 as f32,
                Act::Sit => 0.0,
            };
            b.act.to(act, 3.0, STEP);
        }
    }
}

/// One animal on the stage: it stays on its spot and shows its movements in turn
pub struct Parade {
    stride: Stride,
    beast: Herd,
    time: f64,
    rest: f32,
    clock: f32,
}

/// The order and seconds of the movements on the stage
const PARADE: [(Move, f32); 6] = [(Move::Stand, 3.0), (Move::Walk, 4.0), (Move::Run, 3.0), (Move::Feed, 4.0), (Move::Own, 5.0), (Move::Lie, 4.0)];

impl Parade {
    pub fn new(stride: Stride, me: u64) -> Self {
        let beast = Herd::new(stride, 1, Vec2::ZERO, seed(&[me, 99]), 0.0, &|_| 0.0);
        Parade { stride, beast, time: 0.0, rest: 0.0, clock: 0.0 }
    }
    /// The movement at this time
    pub fn now(&self, time: f64) -> (Move, f32) {
        let all: f32 = PARADE.iter().map(|p| p.1).sum();
        let mut t = (time as f32).rem_euclid(all);
        for (m, long) in PARADE {
            if t < long {
                return (m, t / long);
            }
            t -= long;
        }
        (Move::Stand, 0.0)
    }
    pub fn update(&mut self, time: f64) -> Show {
        self.rest += ((time - self.time) as f32).clamp(0.0, 1.0);
        self.time = time;
        while self.rest >= STEP {
            self.rest -= STEP;
            self.clock += STEP;
            let (m, x) = self.now(self.clock as f64);
            let k = self.stride;
            let b = &mut self.beast.beasts[0];
            b.was = b.show();
            let want = k.show(m, x);
            // the speed of a treadmill: the feet move as if it went forward
            let v = match m { Move::Walk => k.walk, Move::Run => k.running().0, Move::Own if matches!(k.act, Act::Bound | Act::Sprint) => k.run * 0.8, _ => 0.0 };
            b.gait.to(want.gait, 4.0, STEP);
            b.power.to(want.power, 4.0, STEP);
            if b.power.0 > 0.01 {
                b.phase = (b.phase + k.rate(v.max(0.05), b.gait.0, b.power.0) * STEP).rem_euclid(TAU);
            }
            b.rest.to(want.rest, 4.0, STEP);
            b.down.to(want.down, 5.0, STEP);
            b.look.to(want.look, 4.0, STEP);
            b.act.to(want.act, 5.0, STEP);
        }
        self.beast.beasts[0].was.mix(&self.beast.beasts[0].show(), self.rest / STEP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;
    use crate::place::Place;

    fn hills(p: Vec2) -> f32 {
        4.0 * (p.x * 0.02).sin() + 3.0 * (p.y * 0.03).cos()
    }

    /// A herd moves as things with mass, runs from you, and is the same each time
    #[test]
    fn a_herd_lives() {
        let atlas = Atlas::load();
        let place = Place::random(&atlas, 7, 0);
        for name in ["deer-like browser", "wolf-like hunter", "bear-like beast", "two-leg raptor", "mouse-like runner", "elephant-like grazer"] {
            let k = atlas.search(name)[0];
            let t = atlas.thing(k, &place, 1);
            let s = t.walks().unwrap_or_else(|| panic!("{name} does not walk"));
            let make = || Herd::new(s, Herd::count(&s), Vec2::ZERO, 5, 100.0, &hills);
            let mut h = make();
            let start: Vec<Vec3> = h.shows().map(|s| s.at).collect();
            let mut time = 100.0;
            let mut fled = 0.0f32;
            let mut last: Vec<Vec3> = start.clone();
            for step in 0..1200 {
                time += STEP as f64;
                let you = (300..600).contains(&step).then(|| start[0] + Vec3::X * 0.5);
                h.update(time, &hills, you);
                for (i, sh) in h.shows().enumerate() {
                    assert!(sh.at.is_finite() && sh.turn.is_finite(), "{name}");
                    assert!((sh.at.y - hills(sh.at.xz())).abs() < 0.01, "{name}: not on the ground");
                    let jump = sh.at.distance(last[i]);
                    assert!(jump < s.run * STEP * 1.5 + 0.01, "{name}: jumps {jump} m");
                    last[i] = sh.at;
                    if step > 300 {
                        fled = fled.max(sh.at.xz().distance(start[0].xz()));
                    }
                }
            }
            println!("{name}: {} in the group, walk {:.1} trot {:.1} run {:.1} m/s, fled {fled:.1} m", h.len(), s.walk, s.trot, s.run);
            assert!(fled > h.shy() * 0.8, "{name} did not run away: {fled} m");
            let (mut a, mut b) = (make(), make());
            a.update(103.0, &hills, None);
            b.update(103.0, &hills, None);
            assert!(a.shows().zip(b.shows()).all(|(x, y)| x.at == y.at));
        }
    }
}
