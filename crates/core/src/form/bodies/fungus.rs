//! FUNGUS: mushrooms, toadstools, brackets, rings of caps.
//!
//! A cap turns a curve round the stem: `y(r) = dome · (1 − r²)^cap_power + knob · e^(−(r / 0.15)²)`, and its edge
//! curls under. Gills are plates under the cap. The stem is a tube with a bulb at the foot and a ring. A shelf
//! fungus is half caps, one over the other, on a stump of dead wood. A group stands in a heap or in a ring.
//!
//! Far, a cap is a lump and a stem; the gills, warts and ring go.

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
    Fungus {
        height: 0.3, 3.0, Log;
        /// Width of the cap, for each height
        cap: 0.2, 3.0;
        dome: -0.6, 1.2 = 0.6;
        cap_power: 0.3, 2.0;
        knob: 0.0, 0.4;
        stem_width: 0.03, 0.5;
        bulb: 0.0, 1.0;
        ring: 0.0, 1.0;
        ring_height: 0.4, 0.95;
        veil: 0.0, 1.0;
        gills: 0.0, 120.0, Count;
        pores: 0.0, 1.0;
        edge_curl: -1.0, 1.0;
        edge_split: 0.0, 1.0;
        shelf: 0.0, 1.0 = 0.0;
        branch: 0.0, 1.0 = 0.0;
        count: 1.0, 60.0, Count;
        gnarl: 0.0, 1.0;
        warts: 0.0, 1.0;
        hue: 0.0, 1.0, Hue;
        gill_hue: 0.0, 1.0, Hue;
        bands: 0.0, 12.0, Count;
        slime: 0.0, 1.0;
        glow: 0.0, 1.0;
        drip: 0.0, 1.0;
        spores_fall: 0.0, 1.0;
        age: 0.0, 1.0;
    }
}

pub struct Parts {
    /// The caps of a group stand in a ring (a fairy ring)
    pub ring: bool,
}

impl Parts {
    pub const ANY: Parts = Parts { ring: false };
}

/// The width of a group, for a height of 1
fn spread(p: &Parts, f: &Fungus) -> f32 {
    let n = f.count.max(1.0);
    if p.ring && n > 2.0 { 1.0 + 0.35 * n } else { f.cap * 0.6 * n.sqrt() }
}

/// Half of the largest size, for a size of 1
pub fn reach(p: &Parts, v: &Values) -> f32 {
    let f = Fungus::read(v);
    0.5 * f.height * (1.0 + 0.3 * f.cap).max(f.cap).max(spread(p, &f))
}

struct Grow<'a> {
    f: &'a Fungus,
    cap: u16,
    under: u16,
    stem: u16,
    big: f32,
    d: Dice,
}

pub fn build(p: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Fungus::read(v);
    let high = f.height * level;
    let mut d = Dice(who.me ^ who.kind ^ 0xf0);
    let hue = bright(world, f.hue);
    let base = oklch(0.42 + 0.3 * (f.hue - 0.5).abs() + 0.1 * f.glow, 0.05 + 0.1 * (1.0 - f.age * 0.5), hue);
    let mut cap = Skin::new(Stuff::Skin, base);
    cap.count = vec2(2.0, 2.0);
    for k in 0..(f.bands as usize).min(3) {
        let from = 0.2 + 0.25 * k as f32;
        cap = cap.band(Band { along: Axis::U, from, to: from + 0.1, soft: 0.04, colour: base * if k % 2 == 0 { 0.7 } else { 1.3 } });
    }
    cap.gloss = 0.2 + 0.7 * f.slime;
    cap.glow = f.glow;
    cap.size = high;
    pen.skin(cap);
    let first = pen.skin_number();
    let mut under = Skin::new(Stuff::Skin, oklch(lerp(0.35, 0.85, f.gill_hue), 0.04, 0.12 + 0.1 * f.gill_hue));
    under.glow = 0.7 * f.glow;
    under.size = high;
    pen.skin(under);
    let mut stem = Skin::new(Stuff::Horn, oklch(0.84 - 0.2 * f.age, 0.03, 0.22));
    stem.size = high;
    pen.skin(stem);
    let mut g = Grow { f: &f, cap: first, under: first + 1, stem: first + 2, big: high / pen.px, d: Dice(who.kind) };
    if f.shelf > 0.5 {
        return g.shelves(pen, high);
    }
    let n = f.count.max(1.0) as usize;
    let m = shown(n, g.big * 2.0);
    let wide = spread(p, &f) * high * 0.5;
    for k in 0..m {
        let (at, s) = if n == 1 {
            (Vec3::ZERO, 1.0)
        } else if p.ring && n > 2 {
            let a = TAU * k as f32 / m as f32 + d.between(-0.1, 0.1);
            (vec3(a.cos(), 0.0, a.sin()) * wide * d.between(0.9, 1.05), d.between(0.6, 1.1))
        } else {
            let t = (k as f32 + 0.5) / m as f32;
            let a = k as f32 * 2.39996;
            (vec3(a.cos(), 0.0, a.sin()) * wide * t.sqrt(), d.between(0.5, 1.1) * (1.0 - 0.3 * t))
        };
        let lean = vec3(d.between(-1.0, 1.0), 0.0, d.between(-1.0, 1.0)) * (0.1 + 0.4 * f.gnarl) + at.normalize_or(Vec3::ZERO) * 0.15 * (n > 1) as i32 as f32;
        g.d = Dice(d.0);
        g.mushroom(pen, at, high * s, lean);
    }
}

impl Grow<'_> {
    fn mushroom(&mut self, pen: &mut Pen, foot: Vec3, high: f32, lean: Vec3) {
        let f = self.f;
        let rc = f.cap * high * 0.5;
        let rs = (f.stem_width * rc).max(high * 0.03);
        let line = move |s: f32| foot + lean * high * s * s + Vec3::Y * (high * s);
        // the stem, with a bulb at its foot
        pen.same_skin(self.stem);
        let px = pen.px;
        pen.px = px.min(rs);
        tube(pen, if pen.shows(rs) { 6 } else { 3 }, line, |s| rs * (1.0 + 0.8 * f.bulb * (1.0 - s * 4.0).max(0.0).powi(2)) * (1.0 - 0.2 * s));
        pen.px = px;
        let top = line(1.0);
        let dir = (line(1.0) - line(0.97)).normalize_or(Vec3::Y);
        let m = frame(top, dir);
        let near = pen.shows(rc * 0.15);
        // the ring on the stem
        if f.ring > 0.3 && near {
            let at = line(f.ring_height);
            pen.same_skin(self.stem);
            pen.sheet(2, 12, true, |u, v| { let a = v * TAU; at + vec3(a.cos(), 0.0, a.sin()) * rs * (1.1 + 1.2 * u) - Vec3::Y * (rs * 1.2 * u * u) });
        }
        // the cap: a curve turned round the stem
        let y = |r: f32| rc * (f.dome * (1.0 - r * r).max(0.0).powf(f.cap_power) + f.knob * (-(r / 0.15).powi(2)).exp() - 0.2 * f.edge_curl * r.powi(6));
        let thick = rc * 0.12;
        let round = if near { pen.sides(rc).clamp(10, 32) } else { 8 };
        let rows = if near { 8 } else { 3 };
        let split = f.edge_split * 0.12;
        let seed = (self.d.u() * 65536.0) as u32;
        pen.same_skin(self.cap);
        let px = pen.px;
        pen.px = px.min(rc * 0.3);
        pen.inside(m, |pen| {
            pen.sheet(rows, round, true, |u, v| {
                let r = u.max(1e-3);
                let a = v * TAU;
                let w = 1.0 - split * (a * 7.0).sin().abs() * u.powi(4);
                vec3(a.cos() * r * rc * w, y(r) - thick * (1.0 - u) * 0.0, a.sin() * r * rc * w)
            });
        });
        // the underside with its gills
        pen.same_skin(self.under);
        pen.inside(m, |pen| {
            if !near {
                return;
            }
            pen.sheet(2, round, true, |u, v| { let a = v * TAU; let r = 1.0 - u * 0.85; vec3(a.sin() * r * rc, y(r) - thick * u * 1.5, a.cos() * r * rc) });
            let n = (f.gills as usize).min(if self.big > 150.0 { 32 } else { 0 });
            for k in 0..n {
                let a = TAU * k as f32 / n as f32;
                let o = vec3(a.cos(), 0.0, a.sin());
                ribbon(pen, 2, |s| { let r = lerp(0.2, 0.95, s); o * r * rc + Vec3::Y * (y(r) - thick * 0.5) }, |_| Vec3::Y, |s| thick * 0.5 * (PI * s).sin().max(0.05), 0.0);
            }
        });
        pen.px = px;
        // warts on the cap
        if f.warts > 0.0 && near {
            pen.same_skin(self.stem);
            for k in 0..(4.0 + 24.0 * f.warts) as usize {
                let r = (k as f32 + 0.5).sqrt() / (4.0 + 24.0 * f.warts).sqrt() * 0.85;
                let a = k as f32 * 2.39996;
                let p = m.transform_point3(vec3(a.cos() * r * rc, y(r), a.sin() * r * rc));
                pen.lump(p, Vec3::splat(rc * 0.06), 0.3, seed + k as u32);
            }
        }
    }

    /// Half caps, one over the other, on a stump of dead wood
    fn shelves(&mut self, pen: &mut Pen, high: f32) {
        let f = self.f;
        let r = high * 0.28;
        let mut bark = Skin::new(Stuff::Bark, oklch(0.34, 0.03, 0.15));
        bark.count = vec2(4.0, 6.0);
        bark.size = high;
        pen.skin(bark);
        let px = pen.px;
        pen.px = px.min(r * 0.5);
        tube(pen, 3, |s| Vec3::Y * (high * s), |s| r * (1.0 + 0.4 * (1.0 - s * 5.0).max(0.0).powi(2)) * (1.0 - ((s - 0.95) * 20.0).max(0.0).powi(2)).max(0.3));
        pen.px = px;
        let n = (f.count as usize).clamp(2, 12).min(if self.big < 30.0 { 4 } else { 12 });
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let a = self.d.between(-0.9, 0.9) + if k % 3 == 2 { PI } else { 0.0 };
            let y = high * lerp(0.2, 0.9, t);
            let w = f.cap * high * 0.22 * self.d.between(0.6, 1.1);
            let out = vec3(a.cos(), 0.0, a.sin());
            let side = vec3(-a.sin(), 0.0, a.cos());
            let at = Vec3::Y * y + out * r * 0.9;
            let thick = w * 0.35 * (0.5 + 0.5 * f.dome.max(0.0));
            // the top: a half dome; the bottom: flat, with pores
            pen.same_skin(self.cap);
            pen.sheet(4, 10, false, |u, v| { let b = (v - 0.5) * PI; let rr = u * w; at + (out * b.cos() * 0.8 + side * b.sin()) * rr + Vec3::Y * thick * (1.0 - u * u) });
            pen.same_skin(self.under);
            pen.sheet(1, 10, false, |u, v| { let b = (v - 0.5) * PI; let rr = (1.0 - u) * w; at + (out * b.cos() * 0.8 + side * b.sin()) * rr - Vec3::Y * thick * 0.1 });
        }
    }
}
