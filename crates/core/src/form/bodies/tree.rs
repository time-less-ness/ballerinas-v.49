//! TREE: trees, bushes, corals: all that grows by a fork.
//!
//! A branch is a tube along a curve. It turns to the light, forks, and its children are thinner by the rule of
//! da Vinci: the sum of the cross sections stays nearly the same.
//!
//! Leaves are clumps: lumpy low-poly balls round the last forks. A clump stands for all twigs past it. Near, a
//! clump is a spray of small puffs with gaps between them, and the skin opens holes where the sky shows through.
//! When a part of the tree is small on the screen, one larger clump takes the place of its smaller ones, so a far
//! tree keeps its full crown and its outline with few faces.
//!
//! The habit gives the outline: a round crown, a cone, a curtain, a flame, a flat roof, a mound or a ball.

use super::super::inputs::*;
use super::super::pen::*;
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Who, World};
use crate::inputs;
use glam::*;
use std::f32::consts::{PI, TAU};

inputs! {
    Tree {
        height: 0.3, 3.0, Log;
        /// Thickness, for a height of 1
        trunk: 0.01, 0.15;
        /// The part of the trunk without branches
        bare: 0.0, 0.8;
        levels: 2.0, 7.0, Count;
        fork: 2.0, 6.0, Count = 3.0;
        fork_angle: 10.0, 90.0;
        shrink: 0.5, 0.9;
        gnarl: 0.0, 1.0;
        up_pull: -0.6, 0.8;
        crown_low: 0.0, 3.0;
        crown_high: 0.0, 3.0;
        crown_width: 0.1, 2.0;
        trunks: 1.0, 8.0, Count = 1.0;
        twist: 0.0, 3.0 = 0.0;
        flare: 0.0, 1.0;
        roots_above: 0.0, 1.0 = 0.0;
        bark_rough: 0.0, 1.0;
        bark_hue: 0.0, 1.0, Hue;
        leaf_density: 0.0, 1.0;
        leaf_size: 0.005, 0.2;
        leaf_hue: 0.0, 1.0, Hue;
        leaf_second_hue: 0.0, 1.0, Hue;
        autumn: 0.0, 1.0;
        flowers: 0.0, 1.0;
        fruit: 0.0, 1.0;
        vines: 0.0, 1.0;
        glow: 0.0, 1.0;
        glass: 0.0, 1.0;
        hollow: 0.0, 1.0;
        lean: 0.0, 30.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// The trunk ends in a few large branches, a round crown of lobes: an oak
    Spread,
    /// One trunk to the top, with rings of side branches: a fir
    Mast,
    /// Branches arch out, and curtains of leaves hang nearly to the ground: a willow
    Weep,
    /// A narrow flame of leaves round one trunk: a cypress
    Column,
    /// A bare trunk forks into a flat, thin roof: a thorn tree of the savanna
    Flat,
    /// A tall bare trunk, a few long limbs with flat tufts at their ends: an old pine
    Pine,
    /// Many stems from the ground under a dome of clumps that sits on the ground: a bush
    Mound,
    /// A round ball of thin twigs: a tumbleweed
    Ball,
}

/// The form of the trunk
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trunk {
    Plain,
    /// Thick, it narrows fast at the top: a baobab
    Bottle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bark {
    /// Plates and cracks
    Plain,
    /// White with dark marks across: a birch
    White,
    /// Smooth and grey: a beech, a fig
    Smooth,
}

pub struct Parts {
    pub habit: &'static [Habit],
    /// Length / width of a leaf: 1.5 is a beech, 12 a needle
    pub leaf_long: f32,
    /// Leaves for each twig at full density
    pub leaves: usize,
    pub trunk: Trunk,
    pub bark: Bark,
    /// Roots hang from the limbs down to the ground: a fig
    pub hang: bool,
    /// Grey or silver leaves: 0 green, 1 silver
    pub silver: f32,
}

impl Parts {
    /// A bush or a small plant that sits on the ground, with no trunk under a crown
    pub fn low(&self) -> bool {
        self.habit.iter().all(|h| matches!(h, Habit::Mound | Habit::Ball | Habit::Column))
    }
    pub const ANY: Parts = Parts { habit: &[Habit::Spread], leaf_long: 1.7, leaves: 9, trunk: Trunk::Plain, bark: Bark::Plain, hang: false, silver: 0.0 };
}

struct Grow<'a> {
    f: &'a Tree,
    p: &'a Parts,
    habit: Habit,
    height: f32,
    dice: Dice,
    bark: u16,
    /// Two greens and the blossom
    leaf: [u16; 3],
    berry: u16,
    /// Points on the limbs where a root hangs down
    hangs: Vec<Vec3>,
}

pub fn build(parts: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let f = Tree::read(v);
    let mut dice = Dice(who.kind);
    let height = f.height * level;
    let habit = dice.pick(parts.habit);
    let bark_hue = 0.14 + 0.12 * f.bark_hue;
    let mut bark = match parts.bark {
        Bark::Plain => Skin::new(Stuff::Bark, oklch(dice.between(0.32, 0.6), 0.045, bark_hue)),
        Bark::Smooth => Skin::new(Stuff::Bark, oklch(dice.between(0.55, 0.66), 0.018, bark_hue)),
        Bark::White => {
            // white with dark marks across the trunk
            let mut s = Skin::new(Stuff::Bark, oklch(0.9, 0.012, bark_hue));
            s.mark = oklch(0.2, 0.015, bark_hue);
            s.coat = Pattern { amount: 1.0, scale: 4.0 / height.max(1.0).sqrt(), stretch: 0.25, warp: 0.4, stripe: 0.0, level: 0.6, soft: 0.06 };
            s
        }
    };
    bark.count = if parts.bark == Bark::Plain { vec2(9.0, 7.0) } else { vec2(2.0, 2.0) };
    bark.glow = 0.3 * f.glow;
    // leaves: the plant colour of this world, moved a little by the item
    let green = 0.36 + world.palette.plant_shift * 0.6 + 0.10 * (f.leaf_hue - 0.5);
    let grey = parts.silver;
    let mut leaf = [0.0, 1.0].map(|k| {
        let old = f.autumn * (0.4 + 0.6 * k);
        let c = oklch(0.47 + 0.10 * k + 0.1 * old + 0.2 * grey, (0.10 + 0.04 * old) * (1.0 - 0.7 * grey), lerp(green + 0.04 * k * (f.leaf_second_hue - 0.5), 0.12, old));
        Skin::new(Stuff::Leaf, c)
    });
    // a clump of leaves: one cell of the pattern is a small bunch of leaves
    let bunch = (height * f.leaf_size * 0.45).clamp(0.08, 0.5);
    // how much sky shows through a crown near the eyes (count.y of a crown: skin.gdshader)
    let open = lerp(0.25, 0.85, 1.0 - f.leaf_density) + if habit == Habit::Ball { 0.6 } else { 0.0 };
    // blossom: pale, its hue near pink, moved by the accent of the world
    let mut bloom = Skin::new(Stuff::Leaf, oklch(0.84, 0.07, 0.95 + 0.25 * (world.palette.accent_shift - 0.5)));
    for l in leaf.iter_mut().chain([&mut bloom]) {
        l.stuff = Stuff::Crown;
        l.mark = l.base * 1.45;
        l.count = vec2(1.0 / bunch, open.min(1.0));
        l.glow = 0.5 * f.glow;
        l.size = height;
    }
    bloom.mark = bloom.base * 0.8;
    // berries: shiny, red to purple
    let mut berry = Skin::new(Stuff::Horn, oklch(0.42, 0.17, 0.03 + 0.12 * (world.palette.accent_shift - 0.5)));
    berry.gloss = 0.8;
    pen.skin(bark);
    let b = pen.skin_number();
    for s in [leaf[0], leaf[1], bloom, berry] {
        pen.skin(s);
    }
    let mut g = Grow { f: &f, p: parts, habit, height, dice: Dice(who.me ^ who.kind), bark: b, leaf: [b + 1, b + 2, b + 3], berry: b + 4, hangs: vec![] };
    // stilt roots lift the trunk from the ground
    let lift = height * 0.14 * f.roots_above;
    match habit {
        Habit::Mound => return g.mound(pen),
        Habit::Ball => return g.ball(pen),
        _ => {}
    }
    let n = f.trunks.max(1.0) as usize;
    for i in 0..n {
        let a = i as f32 * 2.4;
        let out = if n > 1 { 0.35 } else { f.lean.to_radians().sin() };
        let dir = vec3(a.cos() * out, 1.0, a.sin() * out).normalize();
        let root = vec3(a.cos(), 0.0, a.sin()) * height * f.trunk * if n > 1 { 0.8 } else { 0.0 } + Vec3::Y * lift;
        let r = height * f.trunk * 0.5 / (n as f32).sqrt();
        if lift > 0.0 {
            g.stilts(pen, root, r);
        }
        match habit {
            Habit::Mast => g.mast(pen, root, dir, r),
            Habit::Column => g.column(pen, root, dir, r),
            _ => {
                // the trunk, then branches; all lengths together make the height
                let k = f.shrink.min(0.8);
                let first = (height - lift) * f.bare.max(0.12);
                let rest = (height - lift - first) * (1.0 - k) / (1.0 - k.powi(f.levels as i32 - 1));
                g.branch(pen, root, dir, first, r, 0, rest * 1.15);
            }
        }
    }
    g.hanging_roots(pen);
}

impl Grow<'_> {
    fn tube(&mut self, pen: &mut Pen, from: Vec3, dir: Vec3, len: f32, r: f32, end: f32, base: bool) -> (Vec3, Vec3) {
        let d = &mut self.dice;
        let wild = 0.35 * self.f.gnarl;
        let w = vec3(d.between(-1.0, 1.0), d.between(-0.4, 0.6), d.between(-1.0, 1.0)) * wild;
        let last = (dir + w + Vec3::Y * 0.5 * self.f.up_pull).normalize_or(dir);
        let (b, c) = (from + dir * len * 0.5, from + dir * len * 0.5 + last * len * 0.5);
        let line = [from.to_array(), b.to_array(), c.to_array()];
        pen.same_skin(self.bark);
        // a lone trunk always shows, also far: a crown does not float. A tree with no leaves has only its trunks.
        let lone = base && (self.f.trunks <= 1.0 || self.f.leaf_density <= 0.0);
        if lone || pen.shows(r * 2.0) || pen.shows(len * 0.15) {
            let steps = pen.steps(len, 0.6 + wild).min(6);
            let px = pen.px;
            if lone {
                pen.px = px.min(r);
            }
            // the base flares into the ground; a branch has a collar where it grows from its parent, so no join
            // is a hard line
            let (flare, reach) = if base { (0.5 + 0.8 * self.f.flare, 7.0) } else { (0.45, (len / r).clamp(4.0, 12.0)) };
            let bottle = base && self.p.trunk == Trunk::Bottle;
            let up = if dir.y.abs() > 0.8 { Vec3::X } else { Vec3::Y };
            pen.loft(steps.max(if bottle { 6 } else { 2 }), up, |s| Vec3::from_array(through(&line, s)), |s| {
                // a bottle: thick and a little round, then narrow fast at the top
                let wide = if bottle { lerp(r, end, s.powi(5)) * (1.0 + 0.18 * (s * PI).sin()) } else { lerp(r, end, s) };
                Section::round(wide * (1.0 + flare * (1.0 - s * reach).max(0.0).powi(2)))
            });
            pen.px = px;
        }
        (c, last)
    }

    fn branch(&mut self, pen: &mut Pen, from: Vec3, dir: Vec3, len: f32, r: f32, k: usize, next: f32) {
        let f = self.f;
        let n = (f.fork as usize).max(2);
        // da Vinci: r^2.3 of the parent is the sum of r^2.3 of the children
        let child = r * (1.0 / n as f32).powf(1.0 / 2.3);
        let (end, d) = self.tube(pen, from, dir, len, r, child * 1.25, k == 0);
        if self.p.hang && (1..=3).contains(&k) && self.dice.u() < 0.8 {
            self.hangs.push(from.lerp(end, self.dice.between(0.3, 1.0)));
        }
        // all that grows past this fork, as a length
        let s = f.shrink.min(0.8);
        let left = f.levels as usize - (k + 1).min(f.levels as usize);
        let past = next * (1.0 - s.powi(left as i32)) / (1.0 - s);
        // the last two forks are in the clump; and a part that is small on the screen is one clump
        let leafy = f.leaf_density > 0.0;
        if left == 0 || (leafy && (left <= 2 || !pen.shows(past * 0.35))) || !pen.shows(len * 0.1) {
            return self.clump(pen, end, d, past.max(len * 0.6), left > 2);
        }
        // leaves inside the crown too, round the forks before the last: the crown is deep, not a shell
        if leafy && left == 3 && matches!(self.habit, Habit::Spread | Habit::Weep) {
            self.clump(pen, end, d, past * 0.55, false);
        }
        let turn = self.dice.u() * TAU;
        let side = d.any_orthonormal_vector();
        for i in 0..n {
            let a = turn + i as f32 * 2.4;
            // one child goes on, the others turn away more
            let open = f.fork_angle.to_radians() * 0.5 * if i == 0 { 0.4 } else { self.dice.between(0.8, 1.2) };
            let out = Quat::from_axis_angle(d, a) * side;
            let to = (d * open.cos() + out * open.sin() * f.crown_width.clamp(0.5, 1.3)).normalize();
            // the large limbs grow from the trunk at different heights
            let start = if i > 0 { end - d * len * self.dice.between(0.0, if k == 0 { 0.35 } else { 0.3 }) } else { end };
            let long = next * self.dice.between(0.8, 1.1);
            self.branch(pen, start, to, long, child, k + 1, next * s);
        }
    }

    /// The skin of one clump: mostly the first green, some of the second, and blossom on a tree in flower
    fn leaf_skin(&mut self) -> u16 {
        let u = self.dice.u();
        if u < (self.f.flowers - 0.4).max(0.0) * 1.4 { self.leaf[2] } else { self.leaf[(self.dice.u() > 0.6) as usize] }
    }

    /// Leaves round the end of a branch, for twigs that would reach `past` metres. `merged`: it stands for a
    /// part with more forks, so it is a few lumps, not one ball.
    fn clump(&mut self, pen: &mut Pen, at: Vec3, dir: Vec3, past: f32, merged: bool) {
        let f = self.f;
        if f.leaf_density <= 0.0 {
            return;
        }
        let skin = self.leaf_skin();
        let d = &mut self.dice;
        let size = past * lerp(0.4, 0.6, f.leaf_density) * d.between(0.85, 1.15) * if self.habit == Habit::Pine { 1.6 } else { 1.0 };
        let lumps = (1.15 - 0.08 * self.p.leaf_long).clamp(0.5, 1.0);
        let turn = Quat::from_rotation_y(d.u() * TAU);
        // the flat roof of a thorn tree, the flat tufts of a pine
        let squash = match self.habit { Habit::Flat => 0.32, Habit::Pine => 0.5, _ => d.between(0.75, 0.95) };
        let w = f.crown_width.clamp(0.7, 1.3);
        let r = vec3(size * w, size * squash, size);
        // the clump is round the twigs, a little below them; a flat one is on top of them
        let mid = at + dir * past * if squash < 0.55 { 0.25 } else { 0.45 } - Vec3::Y * size * if squash < 0.55 { -0.05 } else { 0.1 };
        let seed = |d: &mut Dice| (d.u() * 65536.0) as u32;
        // small on the screen: one lump. Far, a few lumps for a part with more forks. Near: a spray of puffs
        // with gaps between them, where the sky and the branches show.
        let parts: Vec<(Vec3, Vec3, u32)> = if !pen.shows(size * 0.6) {
            vec![(Vec3::ZERO, r, seed(d))]
        } else if merged || !pen.shows(size * 0.15) {
            let a = d.u() * TAU;
            (0..3).map(|k| {
                let b = a + k as f32 * 2.1;
                (vec3(b.cos(), 0.3 * (k as f32 - 1.0), b.sin()) * size * 0.42, r * 0.7, seed(d))
            }).collect()
        } else {
            let n = 4 + (f.leaf_density * 3.0) as usize;
            let a = d.u() * TAU;
            (0..n).map(|k| {
                let b = a + k as f32 * 2.4;
                let up = d.between(-0.35, 0.8) * squash.min(0.7) / 0.7;
                let o = vec3(b.cos() * w, up, b.sin()).normalize() * size * d.between(0.3, 0.62);
                (o, r * d.between(0.4, 0.55), seed(d))
            }).collect()
        };
        pen.same_skin(skin);
        // a clump always shows: when it is small, the larger ones of the far mesh took the place of the small ones
        let px = pen.px;
        pen.px = px.min(size * 0.3);
        let weep = self.habit == Habit::Weep;
        let fruit = (f.fruit - 0.3).max(0.0);
        let berry = self.berry;
        let drop = (mid.y - self.height * 0.06).max(0.0);
        let mut strands = vec![];
        pen.inside(Affine3A::from_rotation_translation(turn, mid), |pen| {
            for (o, k, seed) in &parts {
                pen.lump(*o, *k, lumps, *seed);
            }
        });
        if weep {
            // curtains of leaves that hang from the clump
            let n = if pen.shows(size * 0.2) { 7 } else { 1 };
            for _ in 0..n {
                let a = d.u() * TAU;
                let o = vec3(a.cos(), 0.0, a.sin()) * size * if n > 1 { d.between(0.3, 0.8) } else { 0.0 };
                let long = drop * d.between(0.35, 0.75);
                let wide = size * if n > 1 { d.between(0.12, 0.2) } else { 0.6 };
                strands.push((mid + o - Vec3::Y * long * 0.5, vec3(wide, long * 0.5 + size * 0.2, wide * 0.8), (d.u() * 65536.0) as u32));
            }
        }
        for (c, rr, seed) in strands {
            pen.lump(c, rr, lumps * 0.6, seed);
        }
        // berries on the outside of the clump, near the eyes only
        if fruit > 0.0 && pen.shows(self.height * 0.02) && !parts.is_empty() {
            let bead = (self.height * 0.012).clamp(0.006, 0.05);
            pen.same_skin(berry);
            for (o, k, _) in &parts {
                let m = (fruit * 6.0) as usize;
                for _ in 0..m {
                    let a = d.u() * TAU;
                    let q = vec3(a.cos(), d.between(-0.6, 0.5), a.sin()).normalize() * k.max_element() * 0.95;
                    pen.ball(mid + turn * (*o + q), Vec3::splat(bead));
                }
            }
        }
        pen.px = px;
    }

    fn mast(&mut self, pen: &mut Pen, root: Vec3, dir: Vec3, r: f32) {
        let (f, h) = (self.f, self.height - root.y);
        let mut end = root;
        let mut d = dir;
        for i in 0..4 {
            let k = |x: usize| r * (1.0 - x as f32 * 0.24);
            (end, d) = self.tube(pen, end, d.lerp(Vec3::Y, 0.6), h / 4.0, k(i), k(i + 1), i == 0);
        }
        let rings = 9 + 5 * f.levels as usize;
        let top = f.crown_low.powf(0.5).max(0.3);
        let low = f.bare * 0.6 + 0.06;
        // the outline of the crown: s^low (1 - s)^high
        let wide = |s: f32| h * f.crown_width.min(0.9) * 0.42 * (s + 0.12).powf(top * 0.3).min(1.0) * (1.0 - s).powf(0.35 + 0.25 * f.crown_high) + h * 0.015;
        let most = (0..8).map(|k| wide(k as f32 / 8.0)).fold(0.0, f32::max);
        if f.leaf_density > 0.0 && !pen.shows(most * 0.5) {
            // far: the crown is one cone of few faces
            let skin = self.leaf[0];
            pen.same_skin(skin);
            let up = if d.y.abs() > 0.8 { Vec3::X } else { Vec3::Y };
            let (a, b) = (root.lerp(end, low), root.lerp(end, 1.02));
            // it always shows, as the clumps do
            let px = pen.px;
            pen.px = px.min(most * 0.3);
            pen.loft(4, up, |s| a.lerp(b, s), |s| Section::round(wide(s) * 1.1));
            pen.px = px;
            return;
        }
        let near = pen.shows(most * 0.12);
        for i in 0..rings {
            let s = (i as f32 + 0.5) / rings as f32;
            let y = lerp(low, 0.99, s);
            let wide = wide(s);
            let n = f.fork as usize + 3;
            for j in 0..n {
                let a = i as f32 * 2.4 + j as f32 * TAU / n as f32 + self.dice.between(-0.2, 0.2);
                let to = vec3(a.cos(), 0.6 * f.up_pull - 0.15, a.sin()).normalize();
                let at = root.lerp(end, y);
                let len = wide * self.dice.between(0.8, 1.1);
                let (e, t) = if near { self.tube(pen, at, to, len, r * 0.28 * (1.0 - s) + r * 0.03, r * 0.03, false) } else { (at + to * len, to) };
                self.bough(pen, at.lerp(e, 0.2), e, t);
            }
        }
    }

    /// The leaves of a side branch of a fir: a long, flat, drooping clump, a spray of smaller ones near the eyes
    fn bough(&mut self, pen: &mut Pen, from: Vec3, to: Vec3, dir: Vec3) {
        if self.f.leaf_density <= 0.0 {
            return;
        }
        let len = from.distance(to);
        let x = dir;
        let z = x.cross(Vec3::Y).normalize_or(Vec3::Z);
        let y = z.cross(x);
        let skin = self.leaf[(self.dice.u() > 0.6) as usize];
        pen.same_skin(skin);
        let m = Affine3A::from_mat3_translation(Mat3::from_cols(x, y, z), from.lerp(to, 0.55) - Vec3::Y * len * 0.08);
        let d = &mut self.dice;
        let spray = pen.shows(len * 0.25);
        let open = 1.0 - self.f.leaf_density;
        let parts: Vec<(Vec3, Vec3, u32)> = if spray {
            // the bough droops, and its tip turns up a little
            (0..3).map(|k| {
                let s = k as f32 - 1.0;
                (vec3(s * len * 0.3, -0.05 * len * s * s + 0.03 * len * s, d.between(-0.1, 0.1) * len), vec3(len * 0.28, len * 0.13, len * lerp(0.26, 0.18, open)), (d.u() * 65536.0) as u32)
            }).collect()
        } else {
            vec![(Vec3::ZERO, vec3(len * 0.6, len * 0.16, len * 0.32), (d.u() * 65536.0) as u32)]
        };
        pen.inside(m, |pen| parts.iter().for_each(|(o, r, s)| pen.lump(*o, *r, 0.7, *s)));
    }

    /// A narrow flame of leaves round one trunk: a cypress, a poplar
    fn column(&mut self, pen: &mut Pen, root: Vec3, dir: Vec3, r: f32) {
        let (f, h) = (self.f, self.height - root.y);
        let mut end = root;
        let mut d = dir;
        for i in 0..3 {
            let k = |x: usize| r * (1.0 - x as f32 * 0.3);
            (end, d) = self.tube(pen, end, d.lerp(Vec3::Y, 0.7), h * 0.95 / 3.0, k(i), k(i + 1), i == 0);
        }
        if f.leaf_density <= 0.0 {
            return;
        }
        let low = f.bare.min(0.5) * 0.6;
        let w = h * f.crown_width.min(0.5) * 0.5;
        // widest at a third, a round foot and a pointed top
        let wide = |s: f32| w * ss(-0.15, 0.3, s).sqrt() * (1.0 - s).powf(0.55 + 0.3 * f.crown_high) + h * 0.01;
        let (a, b) = (root.lerp(end, low), root.lerp(end, 1.04));
        let skin = self.leaf[0];
        let px = pen.px;
        pen.px = px.min(w * 0.3);
        if !pen.shows(w * 0.5) {
            // far: one spindle of few faces
            pen.same_skin(skin);
            pen.loft(5, Vec3::X, |s| a.lerp(b, s), |s| Section::round(wide(s) * 1.1));
            pen.px = px;
            return;
        }
        // rings of tall puffs up the trunk; more and smaller near the eyes
        let near = pen.shows(w * 0.15);
        let step = w * if near { 0.4 } else { 1.1 };
        let rings = ((a.distance(b) / step) as usize).clamp(3, 40);
        let lumps = (1.15 - 0.08 * self.p.leaf_long).clamp(0.5, 1.0);
        for i in 0..rings {
            let s = (i as f32 + 0.5) / rings as f32;
            let c = a.lerp(b, s);
            let wd = wide(s);
            let n = if near { 4 } else { 2 };
            let turn = self.dice.u() * TAU;
            for j in 0..n {
                let skin = self.leaf_skin();
                pen.same_skin(skin);
                let t = turn + j as f32 * TAU / n as f32;
                let o = vec3(t.cos(), 0.0, t.sin()) * wd * self.dice.between(0.3, 0.5);
                let k = wd * self.dice.between(0.5, 0.65);
                pen.px = px.min(k * 0.3);
                pen.lump(c + o, vec3(k, k * 1.15, k), lumps, (self.dice.u() * 65536.0) as u32);
            }
        }
        pen.px = px;
    }

    /// A bush: stems from the ground under a dome of clumps. The lowest clumps touch the ground, so the bush
    /// never floats, also far away.
    fn mound(&mut self, pen: &mut Pen) {
        let (f, h) = (self.f, self.height);
        let w = h * f.crown_width.clamp(0.4, 1.4) * 0.55;
        let n = f.trunks.max(3.0) as usize;
        // stems, near the eyes: they show through the gaps
        let r = h * f.trunk * 0.5 / (n as f32).sqrt();
        // a bush with no leaves is only its stems: they show also far
        let px = pen.px;
        if f.leaf_density <= 0.0 {
            pen.px = px.min(r);
        }
        if pen.shows(r * 2.0) {
            for i in 0..n {
                let a = i as f32 * 2.4 + self.dice.u();
                let lean = self.dice.between(0.3, 0.8) * f.crown_width.clamp(0.5, 1.2);
                let dir = vec3(a.cos() * lean, 1.0, a.sin() * lean).normalize();
                let len = h * self.dice.between(0.35, 0.55);
                let (end, d) = self.tube(pen, vec3(a.cos(), 0.0, a.sin()) * r, dir, len, r, r * 0.5, false);
                for k in 0..2 {
                    let b = a + (k as f32 - 0.5) * 1.6;
                    let to = (d + vec3(b.cos(), 0.2, b.sin()) * 0.5).normalize();
                    self.tube(pen, end, to, len * 0.6, r * 0.5, r * 0.2, false);
                }
            }
        }
        pen.px = px;
        if f.leaf_density <= 0.0 {
            return;
        }
        let lumps = (1.15 - 0.08 * self.p.leaf_long).clamp(0.5, 1.0);
        pen.px = px.min(w * 0.3);
        // points on a dome, by area; the lowest touch the ground
        let count = if !pen.shows(w * 0.5) { 1 } else if !pen.shows(w * 0.12) { 5 } else { 12 + (f.leaf_density * 14.0) as usize };
        let mut puffs = vec![];
        if count == 1 {
            puffs.push((vec3(0.0, h * 0.48, 0.0), vec3(w, h * 0.55, w)));
        } else {
            let a0 = self.dice.u() * TAU;
            for i in 0..count {
                let s = (i as f32 + 0.5) / count as f32;
                let y = 1.0 - s;
                let ring = (1.0 - y * y).sqrt();
                let a = a0 + i as f32 * 2.4 + self.dice.between(-0.3, 0.3);
                let k = lerp(0.16, 0.36, f.leaf_density) * self.dice.between(0.8, 1.2) * if count <= 5 { 1.7 } else { 1.0 };
                let m = (w + h * 0.5) * 0.65 * k;
                let rr = vec3(m, m * 0.85, m);
                let c = vec3(a.cos() * ring * w * 0.72, (y * h * 0.7 + rr.y * 0.6).min(h - rr.y * 0.8), a.sin() * ring * w * 0.72);
                puffs.push((c, rr));
            }
        }
        for (c, rr) in &puffs {
            let skin = self.leaf_skin();
            pen.same_skin(skin);
            // each puff always shows: a few puffs are the whole bush far away
            pen.px = px.min(rr.x * 0.3);
            pen.lump(*c, *rr, lumps, (self.dice.u() * 65536.0) as u32);
        }
        // berries on the outside, near the eyes only
        if f.fruit > 0.3 && count > 5 && pen.shows(h * 0.02) {
            let bead = (h * 0.025).clamp(0.008, 0.05);
            pen.same_skin(self.berry);
            for (c, rr) in &puffs {
                for _ in 0..(f.fruit * 7.0) as usize {
                    let a = self.dice.u() * TAU;
                    let q = vec3(a.cos(), self.dice.between(-0.4, 0.7), a.sin()).normalize() * rr.min_element() * 0.97;
                    pen.ball(*c + q, Vec3::splat(bead));
                }
            }
        }
        pen.px = px;
    }

    /// A tumbleweed: a ball of thin twigs that sits on the ground. Far, one see-through lump.
    fn ball(&mut self, pen: &mut Pen) {
        let h = self.height;
        let c = Vec3::Y * h * 0.47;
        let r = h * self.f.trunk * 0.25;
        if !pen.shows(h * 0.06) || !pen.shows(r * 6.0) {
            pen.same_skin(self.leaf[0]);
            let px = pen.px;
            pen.px = px.min(h * 0.15);
            pen.lump(c, Vec3::splat(h * 0.47), 0.6, (self.dice.u() * 65536.0) as u32);
            pen.px = px;
            return;
        }
        let n = 14;
        for i in 0..n {
            // directions spread over the sphere
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            let a = i as f32 * 2.4;
            let ring = (1.0 - y * y).sqrt();
            let dir = vec3(a.cos() * ring, y, a.sin() * ring);
            let (end, d) = self.tube(pen, c, dir, h * 0.25, r, r * 0.6, false);
            for k in 0..3 {
                let b = a + k as f32 * 2.1;
                let to = (d + vec3(b.cos(), self.dice.between(-0.5, 0.5), b.sin()) * 0.8).normalize();
                let (e2, d2) = self.tube(pen, end, to, h * 0.15, r * 0.6, r * 0.35, false);
                // a twig bends back along the sphere
                let back = (d2 - (e2 - c).normalize() * 0.6).normalize_or(d2);
                self.tube(pen, e2, back, h * 0.12, r * 0.35, r * 0.2, false);
            }
        }
    }

    /// Arched roots from the trunk down to the ground, which hold the trunk up: a mangrove
    fn stilts(&mut self, pen: &mut Pen, root: Vec3, r: f32) {
        let lift = root.y;
        // they hold the tree, so they show also far: then a few, of few faces
        let near = pen.shows(r * 0.5);
        let n = if near { 7 + (self.dice.u() * 4.0) as usize } else { 3 };
        let px = pen.px;
        pen.px = px.min(r * 0.4);
        pen.same_skin(self.bark);
        for i in 0..n {
            let a = i as f32 * TAU / n as f32 + self.dice.between(-0.3, 0.3);
            let out = vec3(a.cos(), 0.0, a.sin());
            let top = root + Vec3::Y * lift * self.dice.between(-0.1, 0.5) + out * r * 0.5;
            let foot = root.with_y(-0.02 * self.height) + out * lift * self.dice.between(0.9, 1.5);
            let knee = top.lerp(foot, 0.4) + out * lift * 0.3 + Vec3::Y * lift * 0.25;
            let line = [top.to_array(), knee.to_array(), foot.to_array()];
            let rr = r * self.dice.between(0.22, 0.32);
            pen.px = if near { px.min(r * 0.4) } else { px.min(rr * 2.0) };
            pen.loft(if near { 6 } else { 2 }, Vec3::Y, |s| Vec3::from_array(through(&line, s)), |s| Section::round(rr * (1.0 - 0.35 * s) * (1.0 + 0.6 * (s - 0.85).max(0.0) * 6.0)));
        }
        pen.px = px;
    }

    /// Thin roots that hang straight down from the limbs into the ground: a fig
    fn hanging_roots(&mut self, pen: &mut Pen) {
        let r = self.height * self.f.trunk * 0.08;
        if !pen.shows(r * 2.0) {
            return;
        }
        pen.same_skin(self.bark);
        for p in std::mem::take(&mut self.hangs) {
            if p.y < self.height * 0.15 {
                continue;
            }
            // most hang free; some are old and thick, and stand in the ground as a second trunk
            let old = self.dice.u() < 0.3;
            let end = if old { p.with_y(-0.02 * self.height) } else { p.with_y(p.y * self.dice.between(0.05, 0.6)) };
            let (a, b) = if old { (r * 1.6, r * 2.4) } else { (r, r * 0.5) };
            pen.loft(3, Vec3::X, |s| p.lerp(end, s), |s| Section::round(lerp(a, b, s)));
        }
    }
}
