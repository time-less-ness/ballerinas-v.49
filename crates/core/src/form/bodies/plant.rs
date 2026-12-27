//! Tools for the small plants (GRASS, FROND, SUCCULENT, FLOWER, FUNGUS): the plant colours of a world, and thin
//! parts such as blades, leaflets and petals.

use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use super::super::World;
use glam::*;

/// The green hue of the plants of this world, moved a little by a hue step of the item (as TREE)
pub fn green(world: &World, step: f32) -> f32 {
    0.36 + world.palette.plant_shift * 0.6 + 0.10 * (step - 0.5)
}

/// The hue of a flower or a fungus: its own hue, pulled a little to the hue of the world
pub fn bright(world: &World, hue: f32) -> f32 {
    hue + 0.10 * (world.palette.base - 0.5)
}

/// Light green or straw; `dry` from 0 (fresh) to 1 (dead)
pub fn leaf_colour(world: &World, step: f32, light: f32, dry: f32) -> Vec3 {
    let g = green(world, step);
    oklch(light + 0.18 * dry, lerp(0.11, 0.07, dry), lerp(g, 0.23, dry))
}

/// A leaf skin with a lighter tip and a dark foot, along u
pub fn leaf_skin(base: Vec3, tip: Vec3, size: f32) -> Skin {
    let mut s = Skin::new(Stuff::Leaf, base)
        .band(Band { along: Axis::U, from: 0.55, to: 9.0, soft: 0.35, colour: tip })
        .band(Band { along: Axis::U, from: -9.0, to: 0.08, soft: 0.08, colour: base * 0.55 });
    s.mark = base * 1.2;
    s.count = vec2(0.0, 1.0);
    s.size = size;
    s
}

/// The points of a curve that bends at an even rate, for a length of 1: x is out, y is up. `a0` is the angle from
/// up at the root, `bend` the turn (radians) from root to end: more out, then down.
pub fn arc(a0: f32, bend: f32, s: f32) -> Vec2 {
    if bend.abs() < 1e-3 {
        return vec2(a0.sin(), a0.cos()) * s;
    }
    vec2((a0.cos() - (a0 + bend * s).cos()) / bend, ((a0 + bend * s).sin() - a0.sin()) / bend)
}

/// The direction of `arc` at s
pub fn arc_dir(a0: f32, bend: f32, s: f32) -> Vec2 {
    vec2((a0 + bend * s).sin(), (a0 + bend * s).cos())
}

/// A thin part along a line: a blade, a leaflet, a petal. `wide(s)` is the half width, `across(s)` the direction
/// of the width. `lift` raises the middle line (a fold) by that part of the width.
pub fn ribbon(pen: &mut Pen, steps: usize, line: impl Fn(f32) -> Vec3, across: impl Fn(f32) -> Vec3, wide: impl Fn(f32) -> f32, lift: f32) {
    let nv = if lift != 0.0 { 2 } else { 1 };
    pen.sheet(steps.max(1), nv, false, |u, v| {
        let x = v * 2.0 - 1.0;
        let a = across(u);
        let t = (line((u + 0.02).min(1.0)) - line((u - 0.02).max(0.0))).normalize_or(Vec3::Y);
        let n = t.cross(a).normalize_or(Vec3::Y);
        let w = wide(u);
        line(u) + a * (w * x) + n * (lift * w * (1.0 - x.abs()))
    });
}

/// A tube along a curve
pub fn tube(pen: &mut Pen, steps: usize, line: impl Fn(f32) -> Vec3, r: impl Fn(f32) -> f32) {
    let d = (line(1.0) - line(0.0)).normalize_or(Vec3::Y);
    let up = if d.y.abs() > 0.8 { Vec3::X } else { Vec3::Y };
    pen.loft(steps.clamp(1, 48), up, line, |s| Section::round(r(s)));
}

/// A frame with y along `dir`, at `at`
pub fn frame(at: Vec3, dir: Vec3) -> Affine3A {
    let y = dir.normalize_or(Vec3::Y);
    let x = y.any_orthonormal_vector();
    Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), at)
}

/// A lump that always shows, as the clumps of TREE: it stands for the small parts of a far plant
pub fn lump_always(pen: &mut Pen, at: Affine3A, r: Vec3, lumps: f32, seed: u32) {
    let px = pen.px;
    pen.px = px.min(r.max_element() * 0.3);
    pen.inside(at, |pen| pen.lump(Vec3::ZERO, r, lumps, seed));
    pen.px = px;
}

/// How many of `n` small parts to draw when the whole is `big` pixels: few when far, all when near
pub fn shown(n: usize, big: f32) -> usize {
    let most = if big < 10.0 { 5 } else if big < 30.0 { 12 } else if big < 100.0 { 40 } else if big < 300.0 { 120 } else { 400 };
    n.min(most).max(1)
}
