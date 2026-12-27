//! GRASS: tufts, reeds, canes and sedges. Blades from one root, and stems with a head of seeds.
//!
//! A blade is a ribbon along an arc: it leaves the root at an angle and bends out and down by its weight. The
//! blades of a tuft stand on a small disc, by the golden angle. A stem is a tube with joints. Its head is a spray,
//! a spike, a plume or an umbrella of rays.
//!
//! Far, a tuft is a few wide blades and one lump for each head: the outline stays, the faces go.

use super::super::inputs::*;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Who, World};
use super::plant::*;
use crate::inputs;
use glam::*;

inputs! {
    Grass {
        length: 0.3, 3.0, Log;
        length_mix: 0.0, 0.6;
        /// Of the length
        width: 0.002, 0.08;
        taper: 1.0, 6.0;
        lean: 0.0, 1.2;
        blades: 5.0, 400.0, Log;
        /// Of the length
        spread: 0.05, 1.0;
        stiff: 0.0, 1.0;
        fold: 0.0, 1.0;
        joints: 0.0, 20.0;
        joint_size: 1.0, 1.6;
        head: 0.0, 1.0;
        head_length: 0.05, 0.5;
        head_fluff: 0.0, 1.0;
        head_droop: 0.0, 1.0;
        base_hue: 0.0, 1.0, Hue;
        tip_hue: 0.0, 1.0, Hue;
        dry: 0.0, 1.0;
        gloss: 0.0, 1.0;
        saw_edge: 0.0, 1.0;
        glass: 0.0, 1.0;
        glow: 0.0, 1.0;
        whistle: 0.0, 1.0;
        flowers: 0.0, 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    /// Thin rays with small seeds at their ends: most grasses
    Spray,
    /// Seeds in two rows, close on the stem: wheat
    Spike,
    /// A soft, long cloud of hairs: pampas, reed
    Plume,
    /// Many rays from the top in a ball: papyrus
    Umbrella,
}

pub struct Parts {
    pub head: &'static [Head],
    /// The stems are thick canes with leaves at the joints: bamboo
    pub cane: bool,
    /// Stems for each blade, when the grass has heads
    pub stems: f32,
    /// A step of hue away from the green of the world: blue grass
    pub shift: f32,
}

impl Parts {
    pub const ANY: Parts = Parts { head: &[Head::Spray, Head::Spike], cane: false, stems: 0.12, shift: 0.0 };
}

/// Half of the largest size, for a length of 1
pub fn reach(p: &Parts, v: &Values) -> f32 {
    let f = Grass::read(v);
    let high = if p.cane { 1.0 } else if f.head > 0.0 || f.joints >= 1.0 { 1.3 + 0.3 * f.head_length } else { 0.9 };
    let wide = f.spread + 1.4 * f.lean.min(1.2).sin();
    0.5 * f.length * high.max(wide)
}

pub fn build(p: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Grass::read(v);
    let len = f.length * level;
    let head = Dice(who.kind).pick(p.head);
    let mut d = Dice(who.me ^ who.kind ^ 0x6772);
    let big = len / pen.px;
    let near = big > 60.0;

    // the skins: two greens, dead blades, stems, heads
    let skin = |base: Vec3, tip: Vec3| {
        let mut s = leaf_skin(base, tip, len);
        s.gloss = 0.15 + 0.5 * f.gloss;
        s.glow = 0.5 * f.glow;
        s
    };
    let tip = (f.tip_hue - 0.5) * 0.6 + 0.5 + p.shift * 10.0;
    let base = f.base_hue + p.shift * 10.0;
    pen.skin(skin(leaf_colour(world, base, 0.40, f.dry * 0.5), leaf_colour(world, tip, 0.52, f.dry * 0.7)));
    let first = pen.skin_number();
    pen.skin(skin(leaf_colour(world, base - 0.3, 0.45, f.dry * 0.6), leaf_colour(world, tip, 0.56, f.dry * 0.8)));
    pen.skin(skin(leaf_colour(world, f.base_hue, 0.50, 0.9), leaf_colour(world, f.base_hue, 0.62, 1.0)));
    let mut stem = Skin::new(Stuff::Horn, leaf_colour(world, base, if p.cane { 0.52 } else { 0.48 }, f.dry * 0.8 + 0.1));
    stem.size = len;
    pen.skin(stem);
    // seeds: straw to rust; a plume is pale; flowers bring colour
    let seed_hue = 0.10 + 0.16 * f.tip_hue;
    let mut seeds = match head {
        Head::Plume => Skin::new(Stuff::Crown, oklch(0.5 + 0.36 * f.head_fluff, 0.07 - 0.04 * f.head_fluff, seed_hue - 0.1 * (1.0 - f.head_fluff))),
        Head::Umbrella => Skin::new(Stuff::Crown, leaf_colour(world, tip, 0.5, f.dry * 0.6)),
        _ => Skin::new(Stuff::Crown, oklch(0.62 + 0.1 * f.dry, 0.06 + 0.08 * f.flowers, seed_hue)),
    };
    seeds.mark = seeds.base * 1.3;
    seeds.count = vec2(1.0 / (len * 0.03).max(0.002), 1.0);
    seeds.size = len;
    seeds.glow = 0.6 * f.glow;
    pen.skin(seeds);
    let [dead, stems, heads] = [first + 2, first + 3, first + 4];

    // blades
    let n = f.blades.round().max(1.0) as usize;
    let n = if p.cane { (n / 6).max(3) } else { n };
    let m = shown(n, big);
    let widen = (n as f32 / m as f32).sqrt().min(2.5);
    let rim = f.spread * len * 0.5;
    for i in 0..m {
        let t = (i as f32 + 0.5) / m as f32;
        let a = i as f32 * 2.39996 + d.between(-0.3, 0.3);
        let out = vec3(a.cos(), 0.0, a.sin());
        let side = vec3(-a.sin(), 0.0, a.cos());
        let root = out * rim * t.sqrt();
        let l = len * (1.0 - f.length_mix * d.u()) * (0.8 + 0.2 * (1.0 - t));
        let a0 = f.lean * (0.15 + 0.85 * t.sqrt()) * d.between(0.7, 1.15) + 0.05;
        let bend = (1.0 - f.stiff) * d.between(0.5, 1.4) * (0.3 + a0);
        let twist = d.between(-0.8, 0.8);
        let w = 0.5 * f.width * len * widen * d.between(0.8, 1.2);
        pen.same_skin(if d.u() < f.dry * 0.5 { dead } else { first + (d.u() < 0.5) as u16 });
        let steps = pen.steps(l, a0 + bend).min(if near { 7 } else { 3 }).max(2);
        ribbon(pen, steps,
            |s| { let q = arc(a0, bend, s) * l; root + out * q.x + Vec3::Y * q.y },
            |s| { let q = arc_dir(a0, bend, s); let n = (out * q.x + Vec3::Y * q.y).cross(side); side * (twist * s).cos() + n * (twist * s).sin() },
            |s| w * (1.0 - s.powf(f.taper)) * (0.55 + 0.45 * ss(0.0, 0.15, s)),
            if near { 0.5 * f.fold } else { 0.0 });
    }

    // stems: canes, reeds, and the stems of heads
    let with_head = f.head > 0.0;
    let ns = if p.cane {
        (f.blades * 0.1).clamp(3.0, 24.0)
    } else if with_head || f.joints >= 1.0 {
        (f.blades * p.stems * (0.4 + f.head)).clamp(1.0, 40.0)
    } else {
        0.0
    } as usize;
    let ms = ns.min(if big < 12.0 { 2 } else if big < 40.0 { 6 } else { 40 });
    let joints = f.joints.round() as usize;
    for j in 0..ms {
        let t = (j as f32 + 0.5) / ns.max(1) as f32;
        let a = j as f32 * 2.39996 + 1.0 + d.between(-0.3, 0.3);
        let out = vec3(a.cos(), 0.0, a.sin());
        let root = out * rim * 0.7 * t.sqrt();
        let high = len * if p.cane { d.between(0.75, 1.0) } else { (1.15 + 0.3 * f.head) * d.between(0.85, 1.05) };
        let a0 = (if p.cane { 0.08 } else { 0.25 * f.lean }) * (0.3 + t.sqrt()) + 0.02;
        let nod = if head == Head::Umbrella { 0.2 * f.head_droop } else { 0.9 * f.head_droop };
        let bend = 0.25 * (1.0 - f.stiff) + nod;
        let r = f.width * len * if p.cane { 0.45 } else { 0.12 } * d.between(0.85, 1.1);
        let at = |s: f32| { let q = arc(a0, bend * s, s) * high; root + out * q.x + Vec3::Y * q.y };
        let dir = |s: f32| (at((s + 0.01).min(1.0)) - at((s - 0.01).max(0.0))).normalize_or(Vec3::Y);
        pen.same_skin(stems);
        let knots = near && joints > 0 && pen.shows(r * (f.joint_size - 1.0) * 4.0);
        let steps = if knots { (joints * 4).min(48) } else { pen.steps(high, bend + 0.1).min(6) };
        tube(pen, steps, at, |s| {
            let k = if knots { edge((s * joints as f32).fract() - 0.5, 0.5, 0.06).max(edge((s * joints as f32).fract(), 0.0, 0.06)) } else { 0.0 };
            r * (1.0 - 0.45 * s) * (1.0 + (f.joint_size - 1.0) * k)
        });
        // leaves at the joints: on reeds along the stem, on canes in sprays near the top
        if joints > 0 && (near || p.cane) {
            let leaf_skin = first + (j % 2) as u16;
            for k in 1..joints {
                let s = k as f32 / joints as f32;
                if s < if p.cane { 0.45 } else { 0.2 } {
                    continue;
                }
                let base = at(s);
                for e in 0..if p.cane && near { 3 } else { 1 } {
                    let turn = k as f32 * 2.6 + e as f32 * 1.9 + a;
                    let o = vec3(turn.cos(), 0.0, turn.sin());
                    let sd = vec3(-turn.sin(), 0.0, turn.cos());
                    let l = len * if p.cane { 0.22 } else { 0.32 } * (1.1 - 0.4 * s) * d.between(0.8, 1.2);
                    let (a1, b1) = (if p.cane { 1.2 } else { 0.7 }, (1.0 - f.stiff) * 1.2 + 0.3);
                    let w = 0.5 * f.width * len * if p.cane { 1.4 } else { 1.0 };
                    pen.same_skin(leaf_skin);
                    ribbon(pen, if near { 4 } else { 2 },
                        |s| { let q = arc(a1, b1, s) * l; base + o * q.x + Vec3::Y * q.y },
                        |_| sd,
                        |s| w * (1.0 - s.powf(f.taper)) * (0.4 + 0.6 * ss(0.0, 0.2, s)), 0.0);
                }
            }
        }
        if with_head && !p.cane {
            self::head(pen, head, &f, at(1.0), dir(1.0), high * f.head_length * (0.6 + 0.4 * f.head), heads, near, &mut d);
        }
    }
}

/// The head of seeds at the top of a stem, which ends at `top` in the direction `dir`
#[allow(clippy::too_many_arguments)]
fn head(pen: &mut Pen, kind: Head, f: &Grass, top: Vec3, dir: Vec3, long: f32, skin: u16, near: bool, d: &mut Dice) {
    pen.same_skin(skin);
    let seed = (d.u() * 65536.0) as u32;
    let far = !pen.shows(long * 0.25);
    let side = dir.any_orthonormal_vector();
    match kind {
        Head::Spike => {
            if far || !near {
                return lump_always(pen, frame(top - dir * long * 0.5, dir), vec3(0.12, 0.5, 0.12) * long * (1.0 + 0.4 * f.head_fluff), 0.2, seed);
            }
            // two rows of grains, each a little turned
            let n = 12;
            for k in 0..n {
                let s = k as f32 / n as f32;
                let o = Quat::from_axis_angle(dir, k as f32 * 3.14159 + 0.3) * side;
                let at = top - dir * long * (1.0 - s) + o * long * 0.05;
                let r = long * 0.075 * (1.0 - 0.4 * s) * (1.0 + 0.3 * f.head_fluff);
                pen.inside(frame(at, (dir + o * 0.6).normalize()), |p| p.lump(Vec3::ZERO, vec3(r * 0.7, r * 1.3, r * 0.7), 0.1, seed + k));
                // awns: long hairs on a bearded head
                if f.head_fluff > 0.4 && pen.shows(long * 0.01) {
                    pen.stick(at, at + (dir * 0.8 + o * 0.3).normalize() * long * 0.7 * f.head_fluff, long * 0.006, long * 0.002);
                }
            }
        }
        Head::Plume => {
            let fat = long * (0.07 + 0.08 * f.head_fluff);
            if far || !near {
                return lump_always(pen, frame(top - dir * long * 0.4, dir), vec3(fat, long * 0.5, fat), 0.3, seed);
            }
            // a soft spindle that nods at its tip, with a few loose tufts
            let droop = 0.15 + 0.6 * f.head_droop;
            let line = move |s: f32| top - dir * long * 0.8 + dir * long * s - Vec3::Y * droop * long * 0.5 * s * s;
            tube(pen, 8, line, |s| fat * (std::f32::consts::PI * (0.08 + 0.92 * s)).sin().max(0.0).powf(0.6) * (1.0 - 0.3 * s));
            for k in 0..5 {
                let s = 0.2 + 0.15 * k as f32;
                let o = Quat::from_axis_angle(dir, k as f32 * 2.39996) * side;
                pen.inside(frame(line(s) + o * fat * 0.6, dir), |p| p.lump(Vec3::ZERO, vec3(fat * 0.55, long * 0.12, fat * 0.55), 0.5, seed + k));
            }
        }
        Head::Spray => {
            if far || !near {
                return lump_always(pen, frame(top - dir * long * 0.4, dir), vec3(0.22, 0.5, 0.22) * long, 0.7, seed);
            }
            let n = 9;
            for k in 0..n {
                let s = k as f32 / n as f32;
                let at = top - dir * long * (1.0 - s) * 0.85;
                let o = Quat::from_axis_angle(dir, k as f32 * 2.39996) * side;
                let ray = (dir * (0.6 + 0.4 * s) + o * 0.7 - Vec3::Y * f.head_droop * 0.8).normalize();
                let l = long * 0.45 * (1.1 - 0.7 * s);
                let end = at + ray * l;
                pen.stick(at, end, long * 0.008, long * 0.005);
                pen.inside(frame(end, ray), |p| p.lump(Vec3::ZERO, vec3(0.03, 0.09, 0.03) * long, 0.2, seed + k));
            }
        }
        Head::Umbrella => {
            if far || !near {
                return lump_always(pen, frame(top + dir * long * 0.05, dir), vec3(long, long * 0.45, long) * 0.9, 0.6, seed);
            }
            let n = 40;
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                let o = Quat::from_axis_angle(dir, k as f32 * 2.39996) * side;
                let up = 1.5 * (1.0 - t.sqrt()) + 0.1;
                let ray = (dir * up.cos().max(0.1) * 0.9 + o * up.sin().max(0.4)).normalize();
                let droop = 0.4 + 0.6 * f.head_droop;
                let l = long * d.between(0.8, 1.1);
                let line = |s: f32| top + ray * l * s - Vec3::Y * droop * l * 0.5 * s * s;
                pen.stick(top, line(0.5), long * 0.006, long * 0.004);
                ribbon(pen, 3, |s| line(0.5 + 0.5 * s), |_| ray.cross(Vec3::Y).normalize_or(Vec3::X), |s| long * 0.012 * (1.0 - s * s), 0.0);
            }
        }
    }
}
