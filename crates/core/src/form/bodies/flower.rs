//! FLOWER: a stem with leaves and one or more blooms.
//!
//! Petal k of ring j stands at `360° · k / petals + j · 180° / petals` round the middle. It leaves the plane of the
//! bloom by `90° − open`; the inner rings open less. `curl` bends the petal along its length. A tube lifts the
//! petals on a cup, so a closed bloom with a tube is a bell. The middle is a dome of seeds.
//!
//! The blooms stand on their own stems, along one spire (the lower ones open first), or in an umbrella.
//! Far, a bloom is one flat lump of its colour.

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
    Flower {
        size: 0.3, 3.0, Log;
        petals: 3.0, 34.0, Count = 5.0;
        rings: 1.0, 12.0, Count = 1.0;
        petal_width: 0.1, 1.2;
        petal_tip: 0.2, 3.0;
        open: 0.0, 100.0;
        curl: -2.0, 2.0;
        tube: 0.0, 1.0;
        mirror: 0.0, 1.0;
        lip: 0.0, 1.0;
        ruffle: 0.0, 1.0;
        fringe: 0.0, 1.0;
        spiral: 0.0, 1.0;
        centre_size: 0.03, 0.6;
        centre_dome: 0.0, 1.0;
        stamens: 0.0, 80.0, Count;
        stamen_length: 0.0, 1.0;
        spur: 0.0, 1.0;
        blooms: 1.0, 60.0, Count = 1.0;
        bloom_form: 0.0, 3.0;
        hue: 0.0, 1.0, Hue;
        tip_hue: 0.0, 1.0, Hue;
        throat_hue: 0.0, 1.0, Hue;
        stripe: 0.0, 1.0;
        spots: 0.0, 1.0;
        uv_target: 0.0, 1.0;
        glow: 0.0, 1.0;
        see_through: 0.0, 0.8;
        trap: 0.0, 1.0;
        day_close: 0.0, 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Each bloom on its own stem
    Stems,
    /// Blooms along the top of one stem: foxglove
    Spire,
    /// Blooms on short rays from the top: an umbrella
    Umbel,
}

pub struct Parts {
    pub form: &'static [Form],
    /// 0 bright petals, 1 white
    pub pale: f32,
}

impl Parts {
    pub const ANY: Parts = Parts { form: &[Form::Stems, Form::Stems, Form::Spire, Form::Umbel], pale: 0.0 };
}

/// Half of the largest size, for a size of 1
pub fn reach(_: &Parts, v: &Values) -> f32 {
    0.55 * Flower::read(v).size
}

struct Bloom<'a> {
    f: &'a Flower,
    petal: u16,
    middle: u16,
    stem: u16,
    big: f32,
}

pub fn build(p: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Flower::read(v);
    let size = f.size * level;
    let form = Dice(who.kind).pick(p.form);
    let mut d = Dice(who.me ^ who.kind ^ 0xf1);
    let big = size / pen.px;

    // skins: petal, middle, stem, leaf
    let chroma = 0.17 * (1.0 - 0.9 * p.pale);
    let base = oklch(lerp(0.62, 0.93, p.pale) + 0.05 * f.glow, chroma, bright(world, f.hue));
    let throat = oklch(lerp(0.3, 0.8, f.throat_hue), 0.12, lerp(0.10, 0.30, f.throat_hue));
    let mut petal = Skin::new(Stuff::Leaf, base)
        .band(Band { along: Axis::U, from: 0.7, to: 9.0, soft: 0.2, colour: base.lerp(oklch(0.65, chroma, bright(world, f.tip_hue)), 0.6) })
        .band(Band { along: Axis::U, from: -9.0, to: 0.12 + 0.2 * f.spots, soft: 0.08, colour: throat.lerp(base, 0.4) });
    petal.mark = base.lerp(throat, 0.5 * f.stripe);
    petal.count = vec2(8.0 * f.stripe, 1.0);
    petal.glow = f.glow;
    petal.gloss = 0.3;
    petal.size = size;
    pen.skin(petal);
    let first = pen.skin_number();
    let mut middle = Skin::new(Stuff::Crown, throat);
    middle.mark = throat * 1.4;
    middle.count = vec2(1.0 / (size * 0.01).max(1e-4), 1.0);
    middle.glow = 0.6 * f.glow;
    middle.size = size;
    pen.skin(middle);
    let mut stem = Skin::new(Stuff::Horn, leaf_colour(world, 0.5, 0.42, 0.0));
    stem.size = size;
    pen.skin(stem);
    let lc = leaf_colour(world, 0.5, 0.38, 0.0);
    pen.skin(leaf_skin(lc, lc * 1.2, size));
    let leaf = first + 3;
    let mut b = Bloom { f: &f, petal: first, middle: first + 1, stem: first + 2, big };

    // leaves round the foot
    pen.same_skin(leaf);
    let n = if big < 20.0 { 3 } else { 6 };
    for k in 0..n {
        let a = k as f32 * 2.39996 + d.u();
        let (out, side) = (vec3(a.cos(), 0.0, a.sin()), vec3(-a.sin(), 0.0, a.cos()));
        let l = size * d.between(0.2, 0.32);
        let (a0, bend) = (d.between(0.6, 1.1), d.between(0.3, 0.9));
        ribbon(pen, if big > 60.0 { 5 } else { 2 }, |s| { let q = arc(a0, bend, s) * l; out * q.x + Vec3::Y * q.y }, |_| side, |s| l * 0.12 * (PI * s.powf(0.7)).sin().max(0.0), if big > 60.0 { 0.3 } else { 0.0 });
    }

    let blooms = f.blooms.max(1.0) as usize;
    match form {
        Form::Stems => {
            let n = blooms.min(if big < 20.0 { 3 } else { 12 });
            let r = size * 0.14 / (blooms as f32).powf(0.35);
            for k in 0..n {
                let a = k as f32 * 2.39996 + d.u();
                let out = vec3(a.cos(), 0.0, a.sin());
                let lean = if n > 1 { d.between(0.1, 0.35) } else { d.between(0.0, 0.1) };
                let high = size * if k == 0 { 1.0 } else { d.between(0.7, 0.95) } - r * 0.3;
                let line = move |s: f32| { let q = arc(lean, lean * 0.5, s) * high; out * q.x + Vec3::Y * q.y };
                b.stalk(pen, &line, size * 0.006 * (1.0 + 3.0 * r / size));
                // big heads face to the side, small ones up
                let face = (Vec3::Y + out * (0.3 + 2.0 * r / size)).normalize();
                b.bloom(pen, line(1.0), face, r, &mut d);
            }
        }
        Form::Spire => {
            let line = |s: f32| Vec3::Y * (size * s);
            b.stalk(pen, &line, size * 0.008);
            let n = blooms.min(if big < 20.0 { 6 } else if big < 80.0 { 14 } else { 40 });
            let r = size * 0.05;
            for k in 0..n {
                let t = k as f32 / n as f32;
                let a = k as f32 * 2.39996;
                let out = vec3(a.cos(), 0.0, a.sin());
                let at = line(0.45 + 0.52 * t) + out * r * 0.6;
                // the lower blooms are open and hang; the top ones are buds
                let face = (out * 0.8 - Vec3::Y * 0.5 * (1.0 - t) + Vec3::Y * 0.4 * t).normalize();
                if t > 0.8 {
                    pen.same_skin(b.petal);
                    lump_always(pen, frame(at, Vec3::Y), Vec3::splat(r * 0.35), 0.2, k as u32);
                } else {
                    b.bloom(pen, at, face, r * (1.0 - 0.4 * t), &mut d);
                }
            }
        }
        Form::Umbel => {
            let line = |s: f32| Vec3::Y * (size * 0.85 * s);
            b.stalk(pen, &line, size * 0.008);
            let n = blooms.min(if big < 20.0 { 5 } else { 30 });
            let r = size * 0.15 / (n as f32).sqrt();
            let top = line(1.0);
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                let a = k as f32 * 2.39996;
                let dir = (Vec3::Y * (1.0 - t) + vec3(a.cos(), 0.0, a.sin()) * t.sqrt() * 1.2).normalize();
                let end = top + dir * size * 0.15;
                pen.same_skin(b.stem);
                pen.stick(top, end, size * 0.004, size * 0.003);
                b.bloom(pen, end, (dir + Vec3::Y).normalize(), r, &mut d);
            }
        }
    }
}

impl Bloom<'_> {
    fn stalk(&self, pen: &mut Pen, line: &dyn Fn(f32) -> Vec3, r: f32) {
        pen.same_skin(self.stem);
        let px = pen.px;
        pen.px = px.min(r * 1.5);
        tube(pen, 4, line, |s| r * (1.0 - 0.4 * s));
        pen.px = px;
    }

    /// One bloom at `at`, facing `face`, of radius `r`
    fn bloom(&mut self, pen: &mut Pen, at: Vec3, face: Vec3, r: f32, d: &mut Dice) {
        let f = self.f;
        let seed = (d.u() * 65536.0) as u32;
        let open = f.open.min(100.0).to_radians();
        // far: one flat lump of the colour of the petals
        if !pen.shows(r * 0.5) || self.big < 25.0 {
            pen.same_skin(self.petal);
            let flat = 0.25 + 0.6 * (1.0 - open / 1.6).max(0.0) + 0.4 * f.tube;
            return lump_always(pen, frame(at, face), vec3(r, r * flat, r), 0.3, seed);
        }
        let x = face.any_orthonormal_vector();
        let z = face.cross(x);
        // a tube or cup under the petals
        let cup = r * f.tube * 0.8;
        let c = r * f.centre_size;
        let ring = c.max(r * 0.25 * f.tube);
        let base = at + face * cup;
        if f.tube > 0.25 {
            pen.same_skin(self.petal);
            tube(pen, 4, |s| at + face * (cup * s), |s| lerp(ring * 0.4, ring, s.sqrt()));
        }
        // the middle
        pen.same_skin(self.middle);
        if c > 0.0 && pen.shows(c * 0.3) {
            pen.inside(frame(base, face), |p| p.lump(Vec3::ZERO, vec3(c, c * (0.2 + 0.5 * f.centre_dome), c), 0.1, seed));
        }
        // petals
        pen.same_skin(self.petal);
        let rings = (f.rings as usize).max(1).min(if self.big < 80.0 { 1 } else { 5 });
        let petals = (f.petals as usize).max(3);
        let steps = if pen.shows(r * 0.2) { 4 } else { 2 };
        for j in 0..rings {
            let l = (r - c * 0.7) * (1.0 - 0.15 * j as f32);
            let up = PI * 0.5 - open * (1.0 - 0.6 * j as f32 / rings as f32);
            for k in 0..petals {
                let a = if f.spiral > 0.5 { k as f32 * 2.39996 } else { TAU * k as f32 / petals as f32 + j as f32 * PI / petals as f32 };
                let out = x * a.cos() + z * a.sin();
                let side = face.cross(out);
                // a lip: the lower petal is larger
                let lip = 1.0 + f.lip * (a.sin().max(0.0)).powi(4);
                let l = l * lip * d.between(0.92, 1.05);
                let w = 0.5 * f.petal_width * l * lip;
                let a0 = PI * 0.5 - up;
                let bend = f.curl * 0.8;
                ribbon(pen, steps,
                    |s| { let q = arc(a0, bend, s) * l; base + out * (ring * 0.8 + q.x) + face * q.y },
                    |s| side + face * (f.ruffle * 0.4 * (s * 9.0 + a * 3.0).sin()),
                    |s| w * 1.5 * s.powf(0.4) * (1.0 - s).max(0.0).powf(0.35 / f.petal_tip),
                    0.0);
            }
        }
        // stamens
        let n = (f.stamens as usize).min(12);
        if n > 0 && f.stamen_length > 0.0 && pen.shows(r * 0.05) {
            pen.same_skin(self.middle);
            for k in 0..n {
                let a = k as f32 * 2.39996;
                let dir = (face + (x * a.cos() + z * a.sin()) * 0.4).normalize();
                let end = base + dir * r * 0.6 * f.stamen_length;
                pen.stick(base, end, r * 0.015, r * 0.01);
                pen.lump(end, Vec3::splat(r * 0.04), 0.1, seed + k as u32);
            }
        }
    }
}
