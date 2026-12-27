//! SUCCULENT: cacti, agaves, aloes, pads. Fat plants that keep water.
//!
//! Four forms (`form`): a rosette of thick leaves by the golden angle; a column with ribs and arms that bend up;
//! a ball with ribs; and flat pads that grow from the top edge of the pad below. A ribbed body is a tube whose
//! radius is `r · (1 + rib · cos(ribs · φ))`. Spines stand in groups on the crests of the ribs.
//!
//! Far, the ribs and spines go: the body is a smooth tube of few faces, with the same outline.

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
    Succulent {
        size: 0.3, 3.0, Log;
        /// 0 rosette, 1 column, 2 ball, 3 pads
        form: 0.0, 3.0, Count;
        /// Height for each width
        tall: 0.3, 12.0, Log;
        leaves: 5.0, 200.0, CountLog;
        leaf_thick: 0.05, 0.6;
        leaf_width: 0.1, 1.0;
        leaf_curl: -1.0, 1.0;
        ribs: 0.0, 40.0, Count;
        rib: 0.0, 0.3;
        rib_twist: 0.0, 2.0;
        arms: 0.0, 12.0, Count;
        arm_height: 0.2, 0.9;
        spines: 0.0, 20.0, Count;
        spine_length: 0.0, 0.5;
        spine_curve: 0.0, 1.0;
        wool: 0.0, 1.0;
        wax: 0.0, 1.0;
        window: 0.0, 1.0;
        flower: 0.0, 1.0;
        /// A flower stalk, for each size
        mast: 0.0, 6.0;
        offsets: 0.0, 20.0, Count;
        hue: 0.0, 1.0, Hue;
        tip_hue: 0.0, 1.0, Hue;
        spots: 0.0, 1.0;
        wrinkle: 0.0, 1.0;
    }
}

pub struct Parts {
    /// Offsets stand close round the mother: a clump
    pub clump: bool,
}

impl Parts {
    pub const ANY: Parts = Parts { clump: false };
}

/// Half of the largest size, for a size of 1
pub fn reach(_: &Parts, v: &Values) -> f32 {
    let f = Succulent::read(v);
    let arms = if f.arms >= 1.0 { 1.4 } else { 1.0 };
    let groups = 1.0 + 0.25 * f.offsets.min(8.0).sqrt();
    0.5 * f.size * (arms * groups).max(if f.form.round() == 0.0 { f.mast.max(0.6) } else { 0.0 })
}

struct Grow<'a> {
    f: &'a Succulent,
    skin: u16,
    spine: u16,
    bloom: u16,
    big: f32,
    d: Dice,
}

pub fn build(p: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Succulent::read(v);
    let size = f.size * level;
    // the colours: green of the world, paler and bluer with wax; red or purple tips
    let g = green(world, f.hue);
    let body = oklch(0.40 + 0.14 * f.wax, 0.09 * (1.0 - 0.55 * f.wax), g + 0.10 * f.wax);
    let tip = oklch(0.48, 0.13, bright(world, f.tip_hue * 0.3 - 0.05));
    let mut skin = Skin::new(Stuff::Skin, body).band(Band { along: Axis::U, from: 0.86, to: 9.0, soft: 0.08, colour: body.lerp(tip, 0.4 + 0.6 * f.tip_hue) });
    skin.count = vec2(3.0 + 10.0 * f.wrinkle, 3.0 + 10.0 * f.wrinkle);
    skin.mark = oklch(0.75, 0.04, g + 0.05);
    skin.coat = Pattern { amount: f.spots.max(if f.form.round() == 3.0 { 0.6 } else { 0.0 }), scale: 12.0 / size.max(0.01), stretch: 1.0, warp: 0.3, stripe: 0.0, level: 0.65, soft: 0.08 };
    skin.gloss = 0.3 * (1.0 - f.wax);
    skin.size = size;
    pen.skin(skin);
    let first = pen.skin_number();
    let mut spine = Skin::new(Stuff::Horn, oklch(0.82 - 0.3 * f.tip_hue, 0.05 + 0.05 * f.tip_hue, 0.2 - 0.12 * f.tip_hue));
    spine.size = size;
    pen.skin(spine);
    let mut bloom = Skin::new(Stuff::Leaf, oklch(0.68, 0.17, bright(world, 0.05 + 0.3 * f.tip_hue)));
    bloom.mark = oklch(0.85, 0.12, 0.28);
    bloom.size = size;
    pen.skin(bloom);
    let mut g = Grow { f: &f, skin: first, spine: first + 1, bloom: first + 2, big: size / pen.px, d: Dice(who.me ^ who.kind ^ 0x5c) };
    g.one(pen, size, true);
    // young plants round the mother
    let n = (f.offsets as usize).min(if g.big < 30.0 { 3 } else { 20 });
    for k in 0..n {
        let a = k as f32 * 2.39996 + g.d.u();
        let away = size * if p.clump { g.d.between(0.3, 0.55) } else { g.d.between(0.45, 1.0) };
        let s = g.d.between(0.3, 0.6);
        let m = Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(g.d.u() * TAU), vec3(a.cos(), 0.0, a.sin()) * away);
        pen.inside(m, |pen| g.one(pen, size, false));
    }
}

impl Grow<'_> {
    fn one(&mut self, pen: &mut Pen, size: f32, main: bool) {
        match self.f.form.round() as i32 {
            0 => self.rosette(pen, size, main),
            1 => self.column(pen, size, main),
            2 => self.ball(pen, size),
            _ => self.pads(pen, size),
        }
    }

    /// A tube with ribs along `line`. `r(s)` is the radius; it is 0 at the top.
    fn ribbed(&mut self, pen: &mut Pen, line: &dyn Fn(f32) -> Vec3, r: &dyn Fn(f32) -> f32, high: f32, wide: f32) {
        let f = self.f;
        let ribs = f.ribs.round().max(0.0);
        let show = ribs > 0.0 && pen.shows(wide * f.rib * 2.0);
        let round = if show { (ribs as usize * 4).clamp(8, 160) } else { pen.sides(wide).min(24) };
        let along = if show { pen.steps(high, 1.5).clamp(6, 24) } else { pen.steps(high, 1.0).clamp(4, 10) };
        let px = pen.px;
        pen.px = px.min(wide * 0.5);
        pen.same_skin(self.skin);
        pen.sheet(along, round, true, |u, v| {
            // more rings near the top, where it turns round
            let u = (u * PI * 0.5).sin();
            let t = (line((u + 0.01).min(1.0)) - line((u - 0.01).max(0.0))).normalize_or(Vec3::Y);
            let side = t.cross(Vec3::Z).normalize_or(Vec3::X);
            let up = side.cross(t);
            let a = v * TAU;
            let k = if show { 1.0 + f.rib * ((ribs * a + f.rib_twist * TAU * u).cos() - 0.3) } else { 1.0 };
            line(u) + (side * a.cos() + up * a.sin()) * r(u) * k
        });
        pen.px = px;
        // spines in groups on the crests
        if show && f.spines >= 1.0 && pen.shows(wide * f.spine_length * 0.3) && self.big > 80.0 {
            pen.same_skin(self.spine);
            let rows = ((high / (wide * 0.25)) as usize).clamp(3, 30);
            for i in 1..rows {
                let u = i as f32 / rows as f32;
                let t = (line((u + 0.01).min(1.0)) - line((u - 0.01).max(0.0))).normalize_or(Vec3::Y);
                let side = t.cross(Vec3::Z).normalize_or(Vec3::X);
                let up = side.cross(t);
                for j in 0..ribs as usize {
                    let a = (j as f32 * TAU - f.rib_twist * TAU * u) / ribs + (i % 2) as f32 * 0.0;
                    let o = side * a.cos() + up * a.sin();
                    let at = line(u) + o * r(u) * (1.0 + 0.7 * f.rib);
                    let l = wide * f.spine_length * 0.6;
                    for s in 0..(f.spines as usize).min(5) {
                        let fan = (s as f32 - 2.0) * 0.4;
                        let dir = (o + t * fan * 0.8 + t.cross(o) * (s as f32 * 1.3).sin() * 0.5 + Vec3::Y * f.spine_curve * 0.3).normalize();
                        pen.stick(at, at + dir * l, l * 0.05, l * 0.01);
                    }
                }
            }
        }
    }

    fn column(&mut self, pen: &mut Pen, size: f32, main: bool) {
        let f = self.f;
        let high = size;
        let r = size / f.tall.max(1.5) * 0.5;
        let top = move |s: f32| r * (1.0 - ((s * high - (high - r)) / r).max(0.0).powi(2)).max(0.0).sqrt() * (0.9 + 0.1 * s.min(0.5) * 2.0);
        self.ribbed(pen, &|s| Vec3::Y * (high * s), &top, high, r);
        if main {
            let n = (f.arms as usize).min(if self.big < 30.0 { 2 } else { 8 });
            for k in 0..n {
                let a = k as f32 * 2.39996 + self.d.u();
                let out = vec3(a.cos(), 0.0, a.sin());
                let y0 = high * lerp(f.arm_height, 0.9, self.d.u() * 0.5).min(0.85);
                let ra = r * self.d.between(0.6, 0.8);
                let up = (high - y0) * self.d.between(0.45, 0.85);
                let wide = r * self.d.between(1.6, 2.6);
                let p0 = Vec3::Y * y0;
                let line = move |s: f32| {
                    // a quarter round out, then straight up
                    let k = (s * 3.0).min(1.0);
                    let b = k * PI * 0.5;
                    p0 + out * (wide * b.sin()) + Vec3::Y * (wide * (1.0 - b.cos()) * 0.6 + (s * 3.0 - 1.0).max(0.0) / 2.0 * up)
                };
                let rad = move |s: f32| ra * (1.0 - ((s - 0.9) / 0.1).max(0.0).powi(2)).max(0.0).sqrt();
                self.ribbed(pen, &line, &rad, wide + up, ra);
            }
        }
        self.crown(pen, Vec3::Y * high, r);
    }

    fn ball(&mut self, pen: &mut Pen, size: f32) {
        let f = self.f;
        let (high, r) = if f.tall >= 1.0 { (size, size / f.tall * 0.5) } else { (size * f.tall, size * 0.5) };
        // wide in the middle, a little narrow at the foot, flat at the top
        let shape = move |s: f32| r * (0.82 + 0.18 * (s * 3.0).min(1.0)) * (1.0 - s.powi(4)).max(0.0).sqrt();
        self.ribbed(pen, &|s| Vec3::Y * (high * s), &shape, high, r);
        self.crown(pen, Vec3::Y * high, r);
    }

    /// Wool and flowers on the top of a column or a ball
    fn crown(&mut self, pen: &mut Pen, top: Vec3, r: f32) {
        let f = self.f;
        let seed = (self.d.u() * 65536.0) as u32;
        if f.wool > 0.0 {
            pen.same_skin(self.spine);
            pen.lump(top - Vec3::Y * r * 0.1, vec3(r * 0.5, r * 0.25, r * 0.5) * (0.5 + f.wool), 0.6, seed);
        }
        if f.flower > 0.0 {
            pen.same_skin(self.bloom);
            let n = (3.0 + 8.0 * f.flower) as usize;
            for k in 0..n {
                let a = k as f32 * TAU / n as f32;
                let at = top + vec3(a.cos(), 0.0, a.sin()) * r * 0.45 - Vec3::Y * r * 0.12;
                pen.lump(at, Vec3::splat(r * 0.16), 0.4, seed + k as u32);
            }
        }
    }

    fn rosette(&mut self, pen: &mut Pen, size: f32, main: bool) {
        let f = self.f;
        let n = (f.leaves as usize).min(if self.big < 15.0 { 8 } else if self.big < 60.0 { 20 } else { 120 });
        let leaf = size * 0.55;
        let teeth = f.spines >= 1.0 && self.big > 120.0;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            // old leaves are outside, long and low; young ones inside, short and up
            let a = i as f32 * 2.39996;
            let out = vec3(a.cos(), 0.0, a.sin());
            let side = vec3(-a.sin(), 0.0, a.cos());
            let l = leaf * lerp(1.0, 0.45, t) * self.d.between(0.9, 1.1);
            let a0 = lerp(1.35, 0.15, t.powf(0.8));
            let bend = -0.9 * f.leaf_curl * (1.0 - t * 0.5);
            let w = f.leaf_width * l * 0.22;
            let root = out * size * 0.04 * (1.0 - t);
            let line = move |s: f32| { let q = arc(a0, bend, s) * l; root + out * q.x + Vec3::Y * q.y };
            let up = (Vec3::Y - out).normalize();
            pen.same_skin(self.skin);
            let wide = move |s: f32| w * (PI * (0.18 + 0.82 * s)).sin().max(0.0).powf(0.5) * (1.0 - s).powf(0.25);
            let px = pen.px;
            pen.px = px.min(w);
            pen.loft(if self.big > 60.0 { 6 } else { 3 }, up, line, |s| { let k = wide(s); Section { wide: k, up: k * f.leaf_thick * 0.6, down: k * f.leaf_thick } });
            pen.px = px;
            if teeth && pen.shows(w * 0.1) {
                pen.same_skin(self.spine);
                let tip = line(1.0);
                let dir = (tip - line(0.95)).normalize_or(out);
                pen.stick(tip - dir * l * 0.02, tip + dir * l * (0.04 + 0.12 * f.spine_length), w * 0.08, w * 0.02);
                for k in 1..6 {
                    let s = k as f32 / 6.0;
                    for e in [-1.0, 1.0] {
                        let at = line(s) + side * (e * wide(s));
                        pen.stick(at, at + (side * e + dir * 0.6).normalize() * w * 0.25, w * 0.04, w * 0.01);
                    }
                }
            }
        }
        // the flower stalk: agave branches, or an aloe spike
        if main && f.mast > 0.0 {
            let high = size * f.mast.max(0.5);
            pen.same_skin(self.skin);
            let lean = vec3(self.d.between(-0.1, 0.1), 0.0, self.d.between(-0.1, 0.1)) * high;
            let line = move |s: f32| lean * s * s + Vec3::Y * (high * s);
            let r = size * 0.025 * (1.0 + f.mast * 0.2);
            tube(pen, 5, line, |s| r * (1.0 - 0.6 * s));
            pen.same_skin(self.bloom);
            let seed = (self.d.u() * 65536.0) as u32;
            if f.mast > 2.0 {
                for k in 0..8 {
                    let s = 0.6 + 0.05 * k as f32;
                    let a = k as f32 * 2.39996;
                    let o = vec3(a.cos(), 0.3, a.sin()).normalize();
                    let l = high * 0.12 * (1.2 - s);
                    pen.stick(line(s), line(s) + o * l, r * 0.4, r * 0.2);
                    lump_always(pen, frame(line(s) + o * l + Vec3::Y * l * 0.15, Vec3::Y), vec3(l * 0.35, l * 0.25, l * 0.35), 0.6, seed + k);
                }
            } else {
                lump_always(pen, frame(line(0.85), Vec3::Y), vec3(r * 3.0, high * 0.18, r * 3.0), 0.4, seed);
            }
        }
    }

    fn pads(&mut self, pen: &mut Pen, size: f32) {
        let f = self.f;
        let n = (f.leaves as usize).clamp(3, 30).min(if self.big < 20.0 { 6 } else { 30 });
        let h = size * 0.32;
        let w = h * (0.45 + 0.35 * f.leaf_width);
        let thin = h * (0.06 + 0.08 * f.leaf_thick);
        // (place of the foot, direction up the pad, turn round y, scale)
        let mut pads: Vec<(Vec3, Vec3, f32, f32)> = vec![];
        let first = (1 + n / 8).min(3);
        for k in 0..first {
            let a = k as f32 * 2.1 + self.d.u();
            pads.push((vec3(a.cos(), 0.0, a.sin()) * h * 0.25 * k as f32, (Vec3::Y + vec3(a.cos(), 0.0, a.sin()) * 0.25 * k as f32).normalize(), a, 1.0));
        }
        let mut i = 0;
        while pads.len() < n && i < pads.len() {
            let (foot, up, turn, s) = pads[i];
            let kids = 1 + (self.d.u() * 2.2) as usize;
            for _ in 0..kids {
                if pads.len() >= n {
                    break;
                }
                let flat = Quat::from_rotation_y(turn) * Vec3::X;
                let tilt = self.d.between(-0.7, 0.7);
                let top = foot + up * h * s * 1.8 + flat * tilt * w * s * 0.9;
                let dir = (up + flat * tilt * 0.9 + Vec3::Y * 0.3).normalize();
                pads.push((top - dir * h * s * 0.15, dir, turn + self.d.between(-0.8, 0.8), s * self.d.between(0.8, 0.95)));
            }
            i += 1;
        }
        let seed = (self.d.u() * 65536.0) as u32;
        for (k, (foot, up, turn, s)) in pads.iter().enumerate() {
            let flat = Quat::from_rotation_y(*turn) * Vec3::X;
            let x = (flat - up * flat.dot(*up)).normalize_or(Vec3::X);
            let z = x.cross(*up);
            let m = Affine3A::from_mat3_translation(Mat3::from_cols(x, *up, z), *foot + *up * h * s);
            pen.same_skin(self.skin);
            let px = pen.px;
            pen.px = px.min(w * s * 0.4);
            pen.inside(m, |pen| pen.ball(Vec3::ZERO, vec3(w, h, thin) * *s));
            pen.px = px;
            // fruit on the top edge
            if f.flower > 0.0 && k + 4 > pads.len() {
                pen.same_skin(self.bloom);
                pen.inside(m, |pen| for j in 0..3 { let a = (j as f32 - 1.0) * 0.5; pen.lump(vec3(a.sin() * w, a.cos() * h, 0.0) * *s, Vec3::splat(w * 0.16 * s), 0.3, seed + j); });
            }
        }
    }
}
