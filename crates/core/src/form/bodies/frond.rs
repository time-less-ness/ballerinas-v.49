//! FROND: ferns, palms, cycads, banana and giant leaves, horsetails. Fronds from the top of a stem, or from the
//! ground.
//!
//! A frond is a rib that arches and, when young, coils at its tip. Leaflets stand on both sides of the rib; their
//! length follows `side · s^low · (1 − s)^high`. A deeper frond has toothed leaflets. A whole leaf is one blade
//! that can tear into strips. Fronds turn by the golden angle; the old ones hang low, the young ones stand up.
//!
//! Far, each frond is one blade with the outline of its leaflets: few faces, the same shape.

use super::super::inputs::*;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Who, World};
use super::plant::*;
use crate::inputs;
use glam::*;

inputs! {
    Frond {
        fronds: 1.0, 60.0, Count;
        length: 0.3, 3.0, Log;
        /// Of the length
        stem: 0.0, 15.0;
        stem_width: 0.01, 0.2;
        arch: 0.0, 3.0;
        coil: 0.0, 12.0;
        age: 0.0, 1.0;
        leaflets: 4.0, 80.0, Count;
        /// Of the length
        side: 0.05, 0.8;
        low: 0.0, 2.0;
        high: 0.2, 2.0;
        depth: 1.0, 4.0, Count;
        leaflet_angle: 20.0, 90.0;
        leaflet_width: 0.02, 0.5;
        leaflet_droop: 0.0, 1.0;
        split_tip: 0.0, 1.0;
        fan: 0.0, 1.0;
        ring_stem: 0.0, 1.0;
        hair: 0.0, 1.0;
        spores: 0.0, 1.0;
        hue: 0.0, 1.0, Hue;
        young_hue: 0.0, 1.0, Hue;
        gloss: 0.0, 1.0;
        metal: 0.0, 1.0;
        trap: 0.0, 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// Leaflets on both sides of the rib: ferns, palms, cycads
    Feather,
    /// One blade along the rib: banana, giant leaves
    Whole,
    /// Upright jointed stems with rings of needles: horsetails
    Whorl,
}

pub struct Parts {
    pub habit: &'static [Habit],
    /// The part of the rib with no leaflets: the leaf stalk
    pub stalk: f32,
}

impl Parts {
    pub const ANY: Parts = Parts { habit: &[Habit::Feather], stalk: 0.15 };
}

/// Half of the largest size, for a length of 1
pub fn reach(p: &Parts, v: &Values) -> f32 {
    let f = Frond::read(v);
    if p.habit == [Habit::Whorl] {
        return 0.5 * f.length;
    }
    0.5 * f.length * (f.stem + 0.6).max(1.6 * (0.4 + f.side))
}

/// The rib of one frond: points from the root to the tip
struct Rib {
    at: [Vec3; 17],
}

impl Rib {
    fn new(root: Vec3, out: Vec3, long: f32, a0: f32, bend: f32, curl: f32) -> Self {
        let mut at = [root; 17];
        let mut p = root;
        for (k, q) in at.iter_mut().enumerate().skip(1) {
            let s = k as f32 / 16.0;
            let a = a0 + bend * s + curl * s.powi(3);
            p += (out * a.sin() + Vec3::Y * a.cos()) * long / 16.0;
            *q = p;
        }
        Rib { at }
    }
    fn point(&self, s: f32) -> Vec3 {
        let x = s.clamp(0.0, 1.0) * 16.0;
        let k = (x as usize).min(15);
        self.at[k].lerp(self.at[k + 1], x - k as f32)
    }
    fn dir(&self, s: f32) -> Vec3 {
        let k = ((s.clamp(0.0, 1.0) * 16.0) as usize).min(15);
        (self.at[k + 1] - self.at[k]).normalize_or(Vec3::Y)
    }
}

pub fn build(p: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Frond::read(v);
    let lf = f.length * level;
    let habit = Dice(who.kind).pick(p.habit);
    let mut d = Dice(who.me ^ who.kind ^ 0x46);
    let big = lf * (f.stem + 1.0) / pen.px;

    // skins: the leaf, a young leaf, the rib, the stem
    let mut leaf = [0.0, 1.0].map(|k| {
        let base = leaf_colour(world, lerp(f.hue, f.young_hue, k), 0.36 + 0.1 * k, 0.0);
        let mut s = leaf_skin(base, base * 1.15, lf);
        s.gloss = 0.15 + 0.6 * f.gloss;
        s.sheen = 0.5 * f.metal;
        s.count = vec2(if habit == Habit::Whole { 14.0 } else { 0.0 }, 1.0);
        s
    });
    leaf[1].mark = leaf[1].base * 1.3;
    pen.skin(leaf[0]);
    let first = pen.skin_number();
    pen.skin(leaf[1]);
    let mut rib = Skin::new(Stuff::Horn, leaf_colour(world, f.hue, 0.42, 0.15));
    rib.size = lf;
    pen.skin(rib);
    let ht = f.stem * lf;
    let rt = f.stem_width * lf * 0.5;
    let hairy = f.hair > 0.5;
    let mut bark = Skin::new(if hairy { Stuff::Fur } else { Stuff::Bark }, oklch(0.36 + 0.12 * f.ring_stem, 0.04, 0.16 + 0.06 * f.hue));
    bark.count = vec2(6.0 + 60.0 * f.ring_stem * (ht / (rt * 30.0)).clamp(0.3, 3.0), 5.0);
    bark.size = ht.max(lf);
    pen.skin(bark);
    let [ribs, stem] = [first + 2, first + 3];

    // the stem: it leans a little, and is wider at its foot
    let mut crown = Vec3::ZERO;
    if habit != Habit::Whorl && ht > lf * 0.05 {
        let lean = vec3(d.between(-1.0, 1.0), 0.0, d.between(-1.0, 1.0)) * 0.12 * ht;
        let line = move |s: f32| lean * s * s + Vec3::Y * (ht * s);
        pen.same_skin(stem);
        let px = pen.px;
        pen.px = px.min(rt);
        tube(pen, pen.steps(ht, 0.3).min(8).max(3), line, |s| rt * (1.0 + 0.7 * (1.0 - s * 6.0).max(0.0).powi(2)) * (1.0 - 0.25 * s) * (1.0 - ((s - 0.97) * 33.0).max(0.0).powi(2)).max(0.05));
        pen.px = px;
        crown = line(1.0);
        // a hairy knob or the bases of old fronds round the top
        if f.hair > 0.0 || f.ring_stem > 0.3 {
            lump_always(pen, frame(crown - Vec3::Y * rt * 0.6, Vec3::Y), vec3(rt * 1.5, rt * 2.2, rt * 1.5), 0.6, d.u().to_bits());
        }
    }

    let n = f.fronds.max(1.0) as usize;
    let m = shown(n, big * 0.6).max(n.min(6));
    for i in 0..m {
        let t = (i as f32 + 0.5) / m as f32;
        let az = i as f32 * 2.39996 + d.between(-0.25, 0.25);
        let out = vec3(az.cos(), 0.0, az.sin());
        let side = vec3(-az.sin(), 0.0, az.cos());
        let skin = first + (t > 0.8 && d.u() < 0.7) as u16;
        if habit == Habit::Whorl {
            whorl(pen, &f, lf, out * lf * 0.12 * t.sqrt(), out, side, skin, ribs, big, &mut d);
            continue;
        }
        // old fronds low and long, young ones high; the youngest coil
        let stemmed = ht > lf * 0.05;
        let a0 = if stemmed { lerp(1.55, 0.3, t) } else { lerp(1.15, 0.2, t) } * (0.55 + 0.5 * f.age) + d.between(-0.1, 0.1);
        let bend = f.arch * (0.45 + 0.55 * (1.0 - t)) * 0.8;
        let young = (t - (0.55 + 0.45 * f.age)).max(0.0) / 0.45;
        let curl = f.coil * young * 1.2;
        let long = lf * d.between(0.85, 1.1) * (1.0 - 0.35 * young);
        let root = crown + out * rt * 0.5;
        let r = Rib::new(root, out, long, a0, bend, curl);
        pen.same_skin(ribs);
        let rr = (f.stem_width * lf * 0.08).max(lf * 0.006);
        if pen.shows(rr * 1.5) {
            let steps = pen.steps(long, bend + curl + 0.2).clamp(3, 10);
            tube(pen, steps, |s| r.point(s), |s| rr * (1.0 - 0.8 * s));
        }
        let shrink = 1.0 - (curl / 6.0).min(0.9);
        match habit {
            Habit::Whole => whole(pen, &f, &r, p.stalk, long, side, skin, big),
            _ => feather(pen, &f, &r, p.stalk, long * shrink, side, skin, big),
        }
    }
}

/// The outline of leaflets along the leaf: 0 to 1
fn outline(f: &Frond, s: f32) -> f32 {
    let top = if f.low + f.high > 0.0 { f.low / (f.low + f.high) } else { 0.5 };
    let most = top.powf(f.low) * (1.0 - top).powf(f.high);
    (s.max(1e-4).powf(f.low) * (1.0 - s).max(0.0).powf(f.high) / most.max(1e-4)).min(1.0)
}

/// Leaflets on both sides of a rib
#[allow(clippy::too_many_arguments)]
fn feather(pen: &mut Pen, f: &Frond, r: &Rib, stalk: f32, long: f32, side: Vec3, skin: u16, big: f32) {
    pen.same_skin(skin);
    let leaflet = f.side * long;
    let angle = f.leaflet_angle.to_radians();
    let droop = f.leaflet_droop;
    // far: one blade with the outline of the leaflets, its sides hang as the leaflets do
    if !pen.shows(leaflet * 0.5) || big < 40.0 {
        let half = |s: f32| leaflet * outline(f, s) * angle.sin() * (1.0 - 0.4 * droop);
        let lift = 0.15 + 0.6 * droop;
        let px = pen.px;
        pen.px = px.min(leaflet * 0.3);
        ribbon(pen, if big < 15.0 { 3 } else { 5 }, |u| r.point(lerp(stalk, 1.0, u)), |u| { let t = r.dir(lerp(stalk, 1.0, u)); t.cross(Vec3::Y).normalize_or(side) }, |u| half(u) * (1.0 - u.powi(4)), lift);
        pen.px = px;
        return;
    }
    let n = (f.leaflets as usize).min(if big < 150.0 { 14 } else { 80 });
    let teeth = if f.depth >= 2.0 && pen.shows(leaflet * 0.04) { 3 + 3 * f.depth as usize } else { 0 };
    for k in 0..n {
        let s = lerp(stalk, 1.0, (k as f32 + 0.5) / n as f32);
        let l = leaflet * outline(f, (k as f32 + 0.5) / n as f32);
        if !pen.shows(l * 0.2) {
            continue;
        }
        let at = r.point(s);
        let t = r.dir(s);
        let up = t.cross(side).normalize_or(Vec3::Y);
        let up = if up.y < 0.0 { -up } else { up };
        let across = t.cross(up).normalize_or(side);
        for e in [-1.0f32, 1.0] {
            let dir = (t * angle.cos() + across * e * angle.sin() - up * droop * 0.7).normalize();
            let w = 0.5 * f.leaflet_width * l;
            let flat = dir.cross(up).normalize_or(t);
            let steps = if teeth > 0 { 2 * teeth + 1 } else { 3 };
            ribbon(pen, steps,
                |u| at + dir * (l * u) - up * (droop * l * 0.35 * u * u),
                |_| flat,
                |u| {
                    let tooth = if teeth > 0 { let x = (u * teeth as f32).fract(); 0.55 + 0.45 * (1.0 - x) } else { 1.0 };
                    w * (std::f32::consts::PI * u.powf(0.7)).sin().max(0.0).powf(0.6) * tooth
                }, 0.0);
        }
    }
}

/// One blade along the rib, torn into strips at the edge when `split_tip` is high
#[allow(clippy::too_many_arguments)]
fn whole(pen: &mut Pen, f: &Frond, r: &Rib, stalk: f32, long: f32, side: Vec3, skin: u16, big: f32) {
    pen.same_skin(skin);
    let half = |u: f32| f.side * long * outline(f, u) * (1.0 - u.powi(6));
    let across = |u: f32| { let t = r.dir(lerp(stalk, 1.0, u)); t.cross(Vec3::Y).normalize_or(side) };
    let line = |u: f32| r.point(lerp(stalk, 1.0, u));
    let lift = 0.2 + 0.5 * f.leaflet_droop;
    let strips = if f.split_tip > 0.15 && big > 80.0 { (4.0 + 10.0 * f.split_tip) as usize } else { 0 };
    if strips == 0 {
        let px = pen.px;
        pen.px = px.min(f.side * long * 0.3);
        ribbon(pen, if big > 80.0 { 10 } else { 5 }, line, across, half, lift);
        pen.px = px;
        return;
    }
    // each half is cut into strips from the rib to the edge, with gaps that open to the edge
    for e in [-1.0f32, 1.0] {
        for k in 0..strips {
            let (a, b) = (k as f32 / strips as f32, (k as f32 + 1.0 - 0.25 * f.split_tip) / strips as f32);
            pen.sheet(3, 1, false, |u, v| {
                let s = lerp(a, b, u) + 0.4 * v * (b - a) * f.split_tip;
                let w = half(s);
                let c = line(s);
                let n = r.dir(lerp(stalk, 1.0, s)).cross(across(s)).normalize_or(Vec3::Y);
                let n = if n.y < 0.0 { -n } else { n };
                c + across(s) * (e * w * v) - n * (lift * w * v * v)
            });
        }
    }
}

/// A horsetail stem: joints with a ring of needles at each
#[allow(clippy::too_many_arguments)]
fn whorl(pen: &mut Pen, f: &Frond, lf: f32, root: Vec3, out: Vec3, side: Vec3, skin: u16, ribs: u16, big: f32, d: &mut Dice) {
    let long = lf * d.between(0.7, 1.05);
    let r = Rib::new(root, out, long, d.between(0.0, 0.25), f.arch * 0.3, 0.0);
    let rr = (f.stem_width * lf * 0.06).max(lf * 0.006);
    pen.same_skin(ribs);
    let px = pen.px;
    pen.px = px.min(rr * 2.0);
    tube(pen, 4, |s| r.point(s), |s| rr * (1.0 - 0.7 * s));
    pen.px = px;
    let levels = (f.leaflets as usize).min(if big < 60.0 { 3 } else { 24 });
    let needle = f.side * long;
    let spokes = if big < 150.0 { 5 } else { 9 };
    pen.same_skin(skin);
    for k in 1..levels {
        let s = k as f32 / levels as f32;
        let at = r.point(s);
        let l = needle * (1.15 - s);
        if !pen.shows(l * 0.3) {
            continue;
        }
        let angle = f.leaflet_angle.to_radians();
        for j in 0..spokes {
            let a = j as f32 * std::f32::consts::TAU / spokes as f32 + k as f32 * 0.4;
            let o = out * a.cos() + side * a.sin();
            let dir = (Vec3::Y * angle.cos() + o * angle.sin()).normalize();
            let flat = dir.cross(Vec3::Y).normalize_or(side);
            let w = (0.5 * f.leaflet_width * l).max(px * 0.5);
            ribbon(pen, 2, |u| at + dir * (l * u) - Vec3::Y * (f.leaflet_droop * l * 0.5 * u * u), |_| flat, |u| w * (1.0 - u), 0.0);
        }
    }
}
