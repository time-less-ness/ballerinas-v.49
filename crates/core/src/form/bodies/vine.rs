//! VINE: ivy, lianas, curtains of moss and air roots, thorn tangles, root nets. Strands that grow on a thing.
//!
//! A vine has no form of its own: it takes the form of what holds it. So the body has a support that is not drawn,
//! and the strands walk on it:
//!
//! - Climb: a post (a tree trunk) of radius `POST · length` at the foot, 3/4 of it at the top. Strands go up, round it by `coil`, to the side by
//!   `wander`, out from it when `hold` is low. Their tips fall back down by `droop`.
//! - Hang: a ring at the top (a crown). Strands fall from it; a part hang in loops as y = −a · cosh(x / a).
//! - Span: two holds, one at each side. Ropes sag between them; air roots hang from the ropes.
//! - Cover: a low dome (a stone, a mound). Strands walk over it; with little `hold` they are arches (brambles).
//!
//! Leaves stand along a strand, on alternate sides, their face out from the support. Near, mats of leaves (the
//! Crown skin of TREE) fill the gaps, so a vine on a trunk is a coat, not a few threads. Far, the mats only.
//!
//! The land places a Climb or a Hang vine on a tree, scaled to its trunk or its crown (stage: land/vines.rs).

use super::super::inputs::*;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Who, World};
use super::plant::*;
use crate::inputs;
use glam::*;
use std::f32::consts::{PI, TAU};

inputs! {
    Vine {
        length: 0.3, 3.0, Log;
        /// Of the length
        width: 0.002, 0.1;
        strands: 1.0, 80.0, Count;
        wander: 0.0, 1.0;
        hold: 0.0, 1.0;
        droop: 0.0, 1.0;
        light: 0.0, 1.0;
        coil: 0.0, 1.0;
        coil_gap: 1.0, 10.0;
        forks: 0.0, 1.0;
        /// Of the length
        leaf_gap: 0.01, 0.2;
        leaf_size: 0.01, 0.2;
        tendrils: 0.0, 1.0;
        air_roots: 0.0, 1.0;
        thorns: 0.0, 1.0;
        flowers: 0.0, 1.0;
        flower_hue: 0.0, 1.0, Hue;
        fruit: 0.0, 1.0;
        bark: 0.0, 1.0;
        hue: 0.0, 1.0, Hue;
        dead_part: 0.0, 1.0;
        glow: 0.0, 1.0;
        glow_pulse: 0.0, 2.0;
        sag: 0.0, 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// Up a post: a trunk, a pole, a wall
    Climb,
    /// Down from a ring at the top: a crown, a cliff edge
    Hang,
    /// Between two holds
    Span,
    /// Over a low dome: a stone, a mound
    Cover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    /// Three to five points: ivy
    Lobed,
    /// Wide at the foot, a point at the tip: bindweed, pepper, morning glory
    Heart,
    /// A round coin
    Round,
    /// A thin hair or scale: moss, dodder, root
    Thread,
}

pub struct Parts {
    pub habit: &'static [Habit],
    pub leaf: &'static [Leaf],
}

impl Parts {
    pub const ANY: Parts = Parts { habit: &[Habit::Climb], leaf: &[Leaf::Heart] };
    /// The habit of all items of this kind
    pub fn habit(&self, kind: u64) -> Habit {
        Dice(kind ^ 0x7669).pick(self.habit)
    }
}

/// The radius of the post of a climber, and of the ring of a hanger, for a length of 1
pub const POST: f32 = 0.07;
pub const RING: f32 = 0.42;

/// Half of the largest size, for a length of 1
pub fn reach(p: &Parts, v: &Values) -> f32 {
    let f = Vine::read(v);
    match p.habit[0] {
        Habit::Climb => 0.5 * f.length * (1.0 + 0.1 * f.droop),
        Habit::Hang => 0.5 * f.length * (1.0 + RING),
        Habit::Span => 0.55 * f.length,
        Habit::Cover => 0.5 * f.length,
    }
}

/// One strand: points, the direction out from the support at each, and the radius at the foot
struct Strand {
    at: Vec<Vec3>,
    out: Vec<Vec3>,
    r: f32,
}

impl Strand {
    fn long(&self) -> f32 {
        self.at.windows(2).map(|w| w[0].distance(w[1])).sum()
    }
    /// Place, direction along, and direction out, at s from 0 to 1 of the length
    fn point(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let x = s.clamp(0.0, 1.0) * (self.at.len() - 1) as f32;
        let k = (x as usize).min(self.at.len() - 2);
        let t = x - k as f32;
        let (a, b) = (self.at[k], self.at[k + 1]);
        (a.lerp(b, t), (b - a).normalize_or(Vec3::Y), self.out[k].lerp(self.out[k + 1], t).normalize_or(Vec3::Y))
    }
}

struct Skins {
    stem: u16,
    leaf: [u16; 2],
    dead: u16,
    mat: u16,
    flower: u16,
    fruit: u16,
    root: u16,
    thorn: u16,
}

pub fn build(p: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Vine::read(v);
    let len = f.length * level;
    let habit = p.habit(who.kind);
    let leaf = Dice(who.kind ^ 0x6c66).pick(p.leaf);
    let mut d = Dice(who.me ^ who.kind ^ 0x7669);
    let big = len / pen.px;
    let near = big > 80.0;

    let k = skins(&f, world, len, leaf == Leaf::Thread, pen);
    // the strands: few far, all near
    let n = f.strands.max(1.0) as usize;
    let most = if big < 25.0 { 3 } else if big < 80.0 { 8 } else if big < 250.0 { 20 } else { 40 };
    let m = n.min(most);
    // thinner when there are many: the sum of the cross sections stays nearly the same
    let r = 0.5 * f.width * len / (n as f32).powf(0.35) * (n as f32 / m as f32).powf(0.2);
    let mut all: Vec<Strand> = (0..m).map(|i| walk(habit, &f, len, i, m, r, &mut d)).collect();
    // forks: a short strand from a point of a long one
    let forks = (m as f32 * f.forks * 0.8).round() as usize;
    for j in 0..forks {
        let from = &all[j % m];
        let (at, _, out) = from.point(d.between(0.2, 0.7));
        let mut s = walk(habit, &f, len * 0.5, j + 7, m, from.r * 0.6, &mut d);
        let shift = at - s.at[0];
        s.at.iter_mut().for_each(|p| *p += shift);
        s.out.iter_mut().for_each(|o| *o = (*o + out).normalize_or(out));
        all.push(s);
    }

    // stems
    pen.same_skin(k.stem);
    let px = pen.px;
    for (i, s) in all.iter().enumerate() {
        let pts: Vec<[f32; 3]> = s.at.iter().map(|p| p.to_array()).collect();
        let r0 = s.r;
        // the first strands always show, also far: a vine is never gone while its place shows
        if i < 3 {
            pen.px = px.min(r0);
        }
        let steps = pen.steps(s.long(), 1.5 + 12.0 * f.coil).min(pts.len() * 2).min(47);
        tube(pen, steps, |t| Vec3::from_array(through(&pts, t)), |t| r0 * (1.0 - 0.65 * t));
        pen.px = px;
    }

    // leaves and the rest along the strands
    let gap = (f.leaf_gap * len).max(len * 0.012);
    let size = f.leaf_size * len * if habit == Habit::Hang { 1.1 } else { 0.7 };
    let total: usize = all.iter().map(|s| (s.long() / gap) as usize + 1).sum();
    let shown_leaves = if near { total.min(1400) } else { 0 };
    let keep = shown_leaves as f32 / total.max(1) as f32;
    let widen = (1.0 / keep.max(0.05)).sqrt().min(2.2);
    // a dead vine has no leaves: only its stems
    let leaves = near && f.dead_part < 0.95;
    for (i, s) in all.iter().enumerate() {
        let long = s.long();
        let steps = (long / gap) as usize + 1;
        for j in 0..steps {
            let t = (j as f32 + d.between(0.2, 0.8)) / steps as f32;
            let (at, along, out) = s.point(t);
            let side = if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
            if f.thorns > 0.0 && near && d.u() < f.thorns * 0.7 {
                let tip = at + (out * 0.7 + along * 0.5 + along.cross(out) * side * 0.3).normalize() * s.r * 4.0;
                pen.same_skin(k.thorn);
                pen.stick(at, tip, s.r * 0.7, s.r * 0.05);
            }
            if f.air_roots > 0.0 && near && d.u() < f.air_roots * 0.25 {
                air_root(pen, habit, &k, at, out, len, s.r, &mut d);
            }
            if leaves && d.u() < keep {
                let s_leaf = size * d.between(0.7, 1.2) * (0.6 + 0.4 * t.min(0.6) / 0.6) * widen;
                if f.flowers > 0.0 && d.u() < f.flowers * 0.25 {
                    flower(pen, &k, at, out, s_leaf * 0.9, &mut d);
                } else if f.fruit > 0.0 && d.u() < f.fruit * 0.15 {
                    fruit(pen, &k, at, s_leaf * 0.6, &mut d);
                } else if f.tendrils > 0.0 && d.u() < f.tendrils * 0.3 {
                    tendril(pen, &k, at, along, out, s_leaf * 1.5, s.r, &mut d);
                } else {
                    let dead = d.u() < f.dead_part;
                    one_leaf(pen, leaf, habit, if dead { k.dead } else { k.leaf[(d.u() < 0.4) as usize] }, at, along, out, side, s_leaf, s.r);
                }
            }
        }
    }

    // mats of leaves: they fill the gaps near, and they are the vine far
    // near, only a vine that lies on a surface has mats; a hanging one has its leaves
    let flat = habit == Habit::Climb || habit == Habit::Cover && f.hold >= 0.5;
    // a beard of moss is soft tufts along its threads
    let beard = leaf == Leaf::Thread && habit == Habit::Hang;
    let leafy = (1.0 - f.dead_part) * ss(0.0, 0.05, f.leaf_size) * ss(0.14, 0.02, f.leaf_gap) * if beard { 1.0 } else if leaf == Leaf::Thread { 0.4 } else { 1.0 } * (1.0 - 0.6 * f.bark);
    if leafy > 0.05 && (flat || beard || !near) {
        pen.same_skin(k.mat);
        let wide = if beard { len * 0.025 } else { (size * 1.6).clamp(len * 0.03, len * 0.06) };
        for s in all.iter().take(if near { 40 } else { m.min(12) }) {
            let long = s.long();
            let n = ((long / (wide * 1.6)) as usize).clamp(1, if near { 24 } else { 8 });
            for j in 0..n {
                if d.u() > leafy {
                    continue;
                }
                let t = (j as f32 + 0.5) / n as f32;
                let (at, along, out) = s.point(t);
                let w = wide * d.between(0.7, 1.2) * (0.5 + 0.5 * t.min(0.4) / 0.4);
                // flat on the support: thin along `out`
                let y = along;
                let z = out;
                let x = y.cross(z).normalize_or(Vec3::X);
                let frame = Affine3A::from_mat3_translation(Mat3::from_cols(x, y, z), at);
                let r = if beard { vec3(0.35, 2.2, 0.35) * w } else if flat { vec3(1.0, 1.3, 0.3) * w } else { vec3(0.6, 0.8, 0.36) * w };
                lump_always(pen, frame, r, 0.8, (d.u() * 65536.0) as u32);
            }
        }
    }
}

/// The skins in order: stem, two leaves, dead leaf, mat, flower, fruit, root, thorn
fn skins(f: &Vine, world: &World, len: f32, thread: bool, pen: &mut Pen) -> Skins {
    // the hue of the item, moved by the plants of the world
    let hue = f.hue + world.palette.plant_shift * 0.6;
    let green = |light: f32, c: f32| oklch(light, c, hue);
    let wood = oklch(0.36, 0.035, 0.15);
    let mut stem = Skin::new(if f.bark > 0.5 { Stuff::Bark } else { Stuff::Horn }, green(0.42, 0.07).lerp(wood, ss(0.0, 0.8, f.bark).max(f.dead_part * 0.7)));
    stem.count = vec2(6.0, 4.0);
    stem.size = len;
    stem.glow = 0.5 * f.glow;
    pen.skin(stem);
    let first = pen.skin_number();
    for (l, c) in [(0.36, 0.10), (0.44, 0.11)] {
        let mut s = leaf_skin(green(l, c), green(l + 0.12, c * 0.9), len * f.leaf_size);
        s.gloss = 0.45;
        s.glow = 0.6 * f.glow;
        pen.skin(s);
    }
    pen.skin(leaf_skin(oklch(0.44, 0.07, 0.13), oklch(0.55, 0.06, 0.15), len * f.leaf_size));
    // a mat: bunches of leaves with dark gaps, as a crown of TREE
    // moss and threads are pale and grey
    let mut mat = Skin::new(Stuff::Crown, if thread { green(0.56, 0.035) } else { green(0.30, 0.09) });
    mat.mark = mat.base * 1.4;
    mat.count = vec2(1.0 / (len * f.leaf_size * 0.8).clamp(0.03, 0.4), 0.35);
    mat.size = len;
    mat.glow = 0.5 * f.glow;
    pen.skin(mat);
    let mut flower = Skin::new(Stuff::Leaf, oklch(0.72, 0.15, bright(world, f.flower_hue)));
    flower.mark = oklch(0.9, 0.05, 0.25);
    flower.glow = 0.7 * f.glow;
    pen.skin(flower);
    let mut fruit = Skin::new(Stuff::Horn, oklch(0.40, 0.14, 0.95 + 0.25 * (world.palette.accent_shift - 0.5)));
    fruit.gloss = 0.8;
    fruit.glow = f.glow;
    pen.skin(fruit);
    pen.skin(Skin::new(Stuff::Horn, oklch(0.48, 0.03, 0.14)));
    pen.skin(Skin::new(Stuff::Horn, oklch(0.38, 0.06, 0.08)));
    Skins { stem: first, leaf: [first + 1, first + 2], dead: first + 3, mat: first + 4, flower: first + 5, fruit: first + 6, root: first + 7, thorn: first + 8 }
}

/// The path of strand `i` of `n` on the support of the habit
fn walk(habit: Habit, f: &Vine, len: f32, i: usize, n: usize, r: f32, d: &mut Dice) -> Strand {
    const K: usize = 36;
    let (mut at, mut out) = (Vec::with_capacity(K + 8), Vec::with_capacity(K + 8));
    let seed = (d.u() * 9000.0) as u32;
    let wobble = |t: f32, k: u32| noise(vec3(t * 3.0, 0.0, k as f32 * 7.1), seed ^ k);
    match habit {
        Habit::Climb => {
            let post = POST * len;
            let l = len * d.between(0.55, 1.0);
            let a0 = i as f32 * 2.39996 + d.between(-0.4, 0.4);
            // up and round: a helix of pitch coil_gap widths, or a slow walk to the side
            let climb = l * (1.0 - 0.45 * f.droop);
            // at most three turns: a helix needs points to be round
            let pitch = ((f.coil_gap * 2.0 * r).max(len * 0.02) * 4.0).max(climb / 3.0);
            let mut a = a0;
            for k in 0..=K {
                let t = k as f32 / K as f32;
                let y = climb * t;
                if k > 0 {
                    let dy = climb / K as f32;
                    a += f.coil * TAU * dy / pitch + (1.0 - f.coil) * f.wander * 1.6 * wobble(t, 1) * dy / post;
                }
                let loose = (1.0 - f.hold) * len * 0.06 * ss(0.0, 1.0, t) * (0.6 + wobble(t, 2)) + f.light * len * 0.05 * t * t;
                let o = vec3(a.cos(), 0.0, a.sin());
                // a trunk is thinner at the top
                at.push(o * (post * (1.0 - 0.25 * t) + r * 1.2 + loose.max(0.0)) + Vec3::Y * y);
                out.push(o);
            }
            // the tip leaves the post and falls down
            if f.droop > 0.15 {
                let top = *at.last().unwrap();
                let o = *out.last().unwrap();
                let fall = l * 0.45 * f.droop;
                for k in 1..=8 {
                    let t = k as f32 / 8.0;
                    at.push(top + o * fall * 0.35 * (t * PI * 0.5).sin() + Vec3::Y * fall * (0.25 * t - 1.25 * t * t).min(0.0).max(-top.y + 0.01 * len));
                    out.push(o);
                }
            }
        }
        Habit::Hang => {
            let ring = RING * len;
            let a = i as f32 * 2.39996 + d.between(-0.3, 0.3);
            let rho = ring * (0.25 + 0.75 * ((i as f32 + 0.5) / n as f32).sqrt());
            let o = vec3(a.cos(), 0.0, a.sin());
            let start = o * rho + Vec3::Y * len;
            let loop_ = d.u() < f.sag * 0.8;
            if loop_ {
                // a loop between two holds of the crown: a cosh curve
                let b = a + d.between(0.6, 2.2);
                let end = vec3(b.cos(), 0.0, b.sin()) * rho * d.between(0.7, 1.0) + Vec3::Y * len * d.between(0.92, 1.0);
                let deep = len * (0.25 + 0.6 * f.sag) * d.between(0.7, 1.0);
                let c = 2.0f32;
                for k in 0..=K {
                    let t = k as f32 / K as f32;
                    let y = ((c * (2.0 * t - 1.0)).cosh() - c.cosh()) / (c.cosh() - 1.0);
                    let p = start.lerp(end, t) + Vec3::Y * deep * y;
                    at.push(p);
                    out.push((p * vec3(1.0, 0.0, 1.0)).normalize_or(o));
                }
            } else {
                // a tail that falls; the wind and its own weight make a soft S
                let l = len * d.between(0.35, 1.0) * (0.45 + 0.55 * f.droop.max(0.3));
                let side = vec3(-o.z, 0.0, o.x);
                for k in 0..=K {
                    let t = k as f32 / K as f32;
                    let sway = f.wander * len * 0.05 * wobble(t, 3) * t;
                    let p = start + o * (len * 0.04 * (t * PI).sin() + (1.0 - f.hold) * len * 0.03 * t) + side * sway - Vec3::Y * l * t;
                    at.push(vec3(p.x, p.y.max(0.01 * len), p.z));
                    out.push(o);
                }
            }
        }
        Habit::Span => {
            let z = (i as f32 / n.max(1) as f32 - 0.5) * len * 0.12 + d.between(-0.02, 0.02) * len;
            let high = len * 0.75;
            let (a, b) = (vec3(-0.5 * len, high * d.between(0.95, 1.0), z), vec3(0.5 * len, high * d.between(0.95, 1.0), z + d.between(-0.03, 0.03) * len));
            let deep = len * (0.05 + 0.5 * f.sag) * d.between(0.85, 1.0);
            let c = 1.5f32;
            for k in 0..=K {
                let t = k as f32 / K as f32;
                let y = ((c * (2.0 * t - 1.0)).cosh() - c.cosh()) / (c.cosh() - 1.0);
                at.push(a.lerp(b, t) + Vec3::Y * deep * y + Vec3::Z * f.wander * len * 0.03 * wobble(t, 4));
                out.push(Vec3::Y);
            }
        }
        Habit::Cover => {
            let dome = len * 0.45;
            let tall = len * lerp(0.35, 0.18, f.hold);
            let a = i as f32 * 2.39996 + d.between(-0.4, 0.4);
            if f.hold >= 0.5 {
                // over the dome from its edge, to the far side
                let to = a + PI + d.between(-1.2, 1.2);
                let (s, e) = (vec2(a.cos(), a.sin()) * dome, vec2(to.cos(), to.sin()) * dome * d.between(0.3, 1.0));
                for k in 0..=K {
                    let t = k as f32 / K as f32;
                    let mut q = s.lerp(e, t);
                    q += vec2(-q.y, q.x).normalize_or(Vec2::X) * f.wander * dome * 0.3 * wobble(t, 5);
                    let rho = (q.length() / dome).min(1.0);
                    let y = tall * (1.0 - rho * rho).max(0.0).sqrt();
                    let n = vec3(q.x / dome, y / tall * 0.8, q.y / dome).normalize_or(Vec3::Y);
                    at.push(vec3(q.x, y, q.y) + n * r * 1.2);
                    out.push(n);
                }
            } else {
                // an arch that roots at its tip: a bramble cane
                let base = vec2(a.cos(), a.sin()) * dome * 0.6 * d.u().sqrt();
                let b = d.u() * TAU;
                let way = vec2(b.cos(), b.sin());
                let l = len * d.between(0.3, 0.6);
                let h = tall * d.between(0.5, 1.2);
                for k in 0..=K {
                    let t = k as f32 / K as f32;
                    let q = base + way * l * t + vec2(-way.y, way.x) * f.wander * l * 0.15 * wobble(t, 6);
                    let y = h * (t * PI).sin().powf(0.8) * (1.0 - 0.15 * t);
                    at.push(vec3(q.x, y.max(0.005 * len), q.y));
                    out.push((Vec3::Y + vec3(way.x, 0.0, way.y) * (0.5 - t)).normalize());
                }
            }
        }
    }
    Strand { at, out, r }
}

/// A leaf at `at` on a strand: its face out from the support, a short stalk, on alternate sides
#[allow(clippy::too_many_arguments)]
fn one_leaf(pen: &mut Pen, leaf: Leaf, habit: Habit, skin: u16, at: Vec3, along: Vec3, out: Vec3, side: f32, size: f32, r: f32) {
    if !pen.shows(size * 0.5) {
        return;
    }
    let across = along.cross(out).normalize_or(Vec3::X) * side;
    // ivy leaves on a wall turn down like tiles; on a hanging strand they turn out and a little down
    let down = if habit == Habit::Climb { 0.55 } else { 0.25 };
    let dir = (across * 0.75 + out * 0.45 - Vec3::Y * down + along * 0.1).normalize_or(across);
    let face = (out - dir * out.dot(dir)).normalize_or(Vec3::Y);
    let wide_dir = dir.cross(face).normalize_or(Vec3::X);
    let root = at + out * r + dir * size * 0.15;
    pen.same_skin(skin);
    let near = pen.shows(size * 0.1);
    let steps = if near { 5 } else { 2 };
    let cup = if near { 0.25 } else { 0.0 };
    match leaf {
        Leaf::Lobed => ribbon(pen, steps, |s| root + dir * size * s, |_| wide_dir, |s| size * 0.5 * (0.55 + 0.45 * (s * PI * 3.0).cos().abs()) * (PI * s.max(0.05).powf(0.6)).sin() * 1.1, cup),
        Leaf::Heart => ribbon(pen, steps, |s| root + dir * size * s, |_| wide_dir, |s| size * 0.42 * (PI * s.max(0.04).powf(0.55)).sin(), cup),
        Leaf::Round => ribbon(pen, steps, |s| root + dir * size * s, |_| wide_dir, |s| size * 0.48 * (s * (1.0 - s)).max(0.0).sqrt() * 2.0, cup),
        Leaf::Thread => ribbon(pen, 2, |s| root + (dir * 0.4 - Vec3::Y).normalize() * size * 1.4 * s, |_| wide_dir, |s| size * 0.06 * (1.0 - s), 0.0),
    }
}

/// A flower: five petals round a centre, open to `out`
fn flower(pen: &mut Pen, k: &Skins, at: Vec3, out: Vec3, size: f32, d: &mut Dice) {
    pen.same_skin(k.flower);
    let c = at + out * size * 0.3;
    if !pen.shows(size * 0.4) {
        return lump_always(pen, frame(c, out), Vec3::splat(size * 0.35), 0.3, (d.u() * 999.0) as u32);
    }
    let x = out.any_orthonormal_vector();
    let turn = d.u() * TAU;
    for p in 0..5 {
        let a = turn + p as f32 * TAU / 5.0;
        let o = Quat::from_axis_angle(out, a) * x;
        let dir = (o + out * 0.35).normalize();
        let w = o.cross(out).normalize_or(Vec3::X);
        ribbon(pen, 3, |s| c + dir * size * 0.5 * s, |_| w, |s| size * 0.22 * (PI * s.max(0.05).powf(0.7)).sin(), 0.2);
    }
}

/// A bunch of berries that hangs
fn fruit(pen: &mut Pen, k: &Skins, at: Vec3, size: f32, d: &mut Dice) {
    pen.same_skin(k.fruit);
    let n = 3 + (d.u() * 4.0) as usize;
    for b in 0..n {
        let a = b as f32 * 2.39996;
        let p = at - Vec3::Y * size * (0.5 + 0.25 * b as f32 / n as f32 * 3.0) + vec3(a.cos(), 0.0, a.sin()) * size * 0.3;
        pen.ball(p, Vec3::splat(size * 0.28));
    }
}

/// A tendril: a coil that grows smaller to its tip
#[allow(clippy::too_many_arguments)]
fn tendril(pen: &mut Pen, k: &Skins, at: Vec3, along: Vec3, out: Vec3, size: f32, r: f32, d: &mut Dice) {
    if !pen.shows(size * 0.1) {
        return;
    }
    pen.same_skin(k.stem);
    let dir = (along + out * 0.8).normalize();
    let (x, y) = (dir.any_orthonormal_vector(), dir.cross(dir.any_orthonormal_vector()));
    let turns = d.between(2.0, 4.0);
    tube(pen, 24, |s| at + dir * size * s + (x * (s * turns * TAU).cos() + y * (s * turns * TAU).sin()) * size * 0.18 * (1.0 - s) * s.min(0.2) * 5.0, |s| r * 0.3 * (1.0 - 0.7 * s));
}

/// An air root: a short foot that holds the post, or a long thread that falls
#[allow(clippy::too_many_arguments)]
fn air_root(pen: &mut Pen, habit: Habit, k: &Skins, at: Vec3, out: Vec3, len: f32, r: f32, d: &mut Dice) {
    pen.same_skin(k.root);
    match habit {
        Habit::Climb | Habit::Cover => {
            let tip = at - out * r * 2.5 + Vec3::Y * d.between(-1.0, 0.5) * r * 2.0;
            pen.stick(at, tip, r * 0.3, r * 0.15);
        }
        Habit::Hang | Habit::Span => {
            let l = (at.y * d.between(0.3, 0.95)).min(len * 0.6);
            if l > r * 4.0 {
                let wave = d.between(-1.0, 1.0) * l * 0.04;
                let side = out.cross(Vec3::Y).normalize_or(Vec3::X);
                tube(pen, 6, |s| at - Vec3::Y * l * s + side * wave * (s * PI).sin(), |s| r * 0.25 * (1.0 - 0.6 * s));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each habit stays near its support, and over the ground
    #[test]
    fn strands_stay_on_their_support() {
        let mut v = [0.0; MOST];
        Vine::SPECS.iter().zip(&mut v).for_each(|(s, v)| *v = 0.5 * (s.lo + s.hi));
        let f = Vine::read(&v);
        for habit in [Habit::Climb, Habit::Hang, Habit::Span, Habit::Cover] {
            let mut d = Dice(3);
            for i in 0..20 {
                let s = walk(habit, &f, 1.0, i, 20, 0.01, &mut d);
                assert!(s.at.iter().all(|p| p.y >= 0.0 && p.y <= 1.1 && p.x.abs() < 0.8 && p.z.abs() < 0.8), "{habit:?}");
            }
        }
    }
}
