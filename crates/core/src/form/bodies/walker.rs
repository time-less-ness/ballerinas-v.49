//! WALKER: animals on legs. Deer, wolves, bears, two-leg hunters, mice, elephants, and all that other worlds make.
//!
//! The trunk, the neck and the back of the head are one loft, so there are no seams; it bends by the place of each
//! point (see `stride`). Legs have three parts and a foot. Head, ears, horns, tusks, trunk, tail, sail, plates and
//! mane are parts on the bones. x is forward, y is up, z is right. All sizes come from the length.

use super::super::inputs::*;
use super::super::parts::*;
use super::super::pen::*;
use super::super::rig::Role;
use super::super::stride;
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Coat, Pose, Who, World};
use crate::inputs;
use crate::motion::{Act, Band as Group};
use glam::*;
use std::f32::consts::{PI, TAU};

inputs! {
    Walker {
        /// Nose to rump, in sizes of the level
        length: 0.3, 3.0, Log;
        legs: 2.0, 8.0, Count = 4.0;
        /// Height of the hips, for a trunk of 1
        leg: 0.15, 2.5;
        /// Thickness of the legs, for their length
        leg_width: 0.02, 0.25;
        /// 0: the knee of a hind leg bends back, as some strange walkers have it
        knee_back: 0.0, 1.0 = 1.0;
        /// Size of the feet
        foot: 0.0, 4.0;
        claws: 0.0, 1.0;
        /// 0 on four legs, 1 straight up on two
        upright: 0.0, 1.0 = 0.0;
        /// Depth of the trunk, for its length
        body_deep: 0.1, 0.6;
        /// Length of the trunk, for the length of the animal
        body_long: 0.3, 1.2;
        back_arch: -0.4, 0.5;
        hump: 0.0, 0.5 = 0.0;
        belly: 0.0, 1.0;
        /// For a trunk of 1
        neck: 0.0, 1.8;
        neck_curve: -1.0, 1.0;
        head: 0.08, 0.45;
        /// For a head of 1
        snout: 0.0, 1.2;
        jaw: 0.0, 1.0;
        /// The long nose: 1 is to the ground
        trunk: 0.0, 1.2 = 0.0;
        tusks: 0.0, 4.0, Count = 0.0;
        horns: 0.0, 5.0, Count = 0.0;
        horn_length: 0.0, 1.0;
        horn_curl: 0.0, 3.0;
        ears: 0.0, 0.8;
        eyes: 1.0, 8.0, Count = 2.0;
        eye_size: 0.02, 0.35;
        eyes_front: 0.0, 1.0;
        tail: 0.0, 1.8;
        tail_club: 0.0, 1.0 = 0.0;
        tail_fluff: 0.0, 1.0;
        arms: 0.0, 4.0, Count = 0.0;
        plates: 0.0, 1.0;
        sail: 0.0, 0.8 = 0.0;
        mane: 0.0, 1.0;
        muscle: 0.0, 1.0;
        wool: 0.0, 1.0;
        /// Top speed
        speed: 0.1, 30.0, Log;
        meat_eater: 0.0, 1.0;
        moss: 0.0, 1.0 = 0.0;
    }
}

/// How the tail is held
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    /// Down and back: dog, cow
    Hang,
    /// Short and up: deer, goat
    Up,
    /// Straight back, as a beam: two-leg hunters, lizards
    Level,
    /// On the ground behind: mouse, rat
    Trail,
    /// Up and over the back: pig, husky, squirrel
    Curl,
}

/// Which places of the body have another colour
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marks {
    Plain,
    /// Light below, dark above: most animals
    Counter,
    /// A light patch at the back end: deer
    Rump,
    /// Other colour on the lower legs
    Socks,
    /// Dark ears, legs and tail tip, as a wolf or a fox
    Points,
    /// A band over the eyes
    Mask,
    /// A dark back
    Saddle,
    /// A line along the back
    Stripe,
    /// The pattern of COAT on the whole body: spots, stripes
    Pattern,
}

/// The pigments of the main colour
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The colour of the rock and soil of this world: it hides well
    Earth,
    Brown,
    Rust,
    Sand,
    Grey,
    Black,
    White,
    /// Colours of this world
    Soft,
    Vivid,
}

/// What a walker is made of. A list means: each kind on each world takes one. A name twice counts double.
pub struct Parts {
    pub stance: &'static [Stance],
    pub horn: &'static [Horn],
    pub ear: &'static [Ear],
    pub eye: &'static [Eye],
    pub carry: &'static [Carry],
    /// The cover of the body: Fur, Skin or Scales
    pub cover: &'static [Stuff],
    pub marks: &'static [Marks],
    pub tone: &'static [Tone],
    /// The movement of its own
    pub act: Act,
    /// How it lives with others
    pub band: Group,
}

impl Parts {
    /// Any animal on legs: a furry thing on paws or hoofs
    pub const ANY: Parts = Parts {
        stance: &[Stance::Paw, Stance::Hoof, Stance::Pad],
        horn: &[Horn::Spiral, Horn::Spike, Horn::Antler],
        ear: &[Ear::Point, Ear::Round],
        eye: &[Eye::Bead, Eye::Bead, Eye::Ring],
        carry: &[Carry::Hang, Carry::Hang, Carry::Up, Carry::Level],
        cover: &[Stuff::Fur, Stuff::Fur, Stuff::Skin],
        marks: &[Marks::Counter, Marks::Counter, Marks::Points, Marks::Socks, Marks::Saddle, Marks::Stripe, Marks::Pattern, Marks::Plain],
        tone: &[Tone::Earth, Tone::Earth, Tone::Brown, Tone::Grey, Tone::Rust, Tone::Sand, Tone::Soft],
        act: Act::Sit,
        band: Group::Herd,
    };
}

/// Metres. The trunk is drawn round the hip joint of the hind legs, then turned up for an upright walker.
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub long: f32,
    pub trunk: f32,
    pub deep: f32,
    /// Half of the width
    pub wide: f32,
    /// The hip joint over the ground
    pub hip: f32,
    pub neck: f32,
    pub head: f32,
    pub tail: f32,
    /// Radians that the trunk turns up
    pub pitch: f32,
    pub two_legs: bool,
}

impl Size {
    pub fn new(w: &Walker, c: &Coat, level: f32) -> Self {
        let long = w.length * level;
        let trunk = long * w.body_long * 0.62;
        let deep = trunk * w.body_deep * lerp(0.9, 1.15, w.belly);
        let fur = 1.0 + 1.5 * c.fur_length + 0.25 * w.wool;
        let two_legs = w.legs < 2.5;
        Size {
            long,
            trunk,
            deep: deep * fur,
            wide: deep * 0.5 * lerp(0.6, 0.95, w.belly) * fur,
            hip: w.leg * trunk * if two_legs { 1.0 } else { 0.8 },
            neck: 0.55 * w.neck * trunk,
            head: w.head * trunk,
            tail: w.tail * trunk * 0.8,
            pitch: w.upright * 1.35,
            two_legs,
        }
    }
    /// The middle of the trunk, from the hip joint, before the trunk turns up
    fn middle(&self) -> Vec2 {
        if self.two_legs && self.pitch < 0.4 { vec2(0.08 * self.trunk, 0.1 * self.deep) } else { vec2(0.3 * self.trunk, 0.04 * self.deep) }
    }
    /// The hip joint, in the space of the object: the animal stands round x = 0
    fn joint(&self) -> Vec3 {
        let m = self.middle();
        vec3(-m.x * self.pitch.cos() + m.y * self.pitch.sin() * 0.5, self.hip, 0.0)
    }
    /// A place of the trunk, from its middle (x along it, y up), into the space of the object
    fn at(&self, x: f32, y: f32) -> Vec3 {
        let p = self.middle() + vec2(x, y);
        let (s, c) = self.pitch.sin_cos();
        self.joint() + vec3(p.x * c - p.y * s, p.x * s + p.y * c, 0.0)
    }
}

/// Half of the largest size, in metres
pub fn reach(v: &Values, level: f32) -> f32 {
    let (w, c) = (Walker::read(v), Coat::read(&v[Walker::SPECS.len()..]));
    let s = Size::new(&w, &c, level);
    0.5 * (s.long + 0.5 * s.tail).max(s.hip + s.deep + s.neck + s.head) + 0.1 * s.long
}

/// The sizes, for `motion`
pub fn size(v: &Values, level: f32) -> Size {
    Size::new(&Walker::read(v), &Coat::read(&v[Walker::SPECS.len()..]), level)
}

/// The colours of one kind
struct Dress {
    back: Vec3,
    belly: Vec3,
    mark: Vec3,
    /// Nose, hoofs, claws
    dark: Vec3,
    inner: Vec3,
    iris: Vec3,
    marks: [Marks; 2],
}

fn tone(t: Tone, world: &World, hue: f32, d: &mut Dice) -> Vec3 {
    let p = &world.palette;
    match t {
        Tone::Earth => oklch(d.between(0.36, 0.56), lerp(0.03, 0.065, 1.0 - p.rock_grey), p.base + d.between(-0.04, 0.04)),
        Tone::Brown => oklch(d.between(0.34, 0.52), d.between(0.04, 0.075), d.between(0.15, 0.2)),
        Tone::Rust => oklch(d.between(0.46, 0.6), d.between(0.08, 0.12), d.between(0.12, 0.16)),
        Tone::Sand => oklch(d.between(0.62, 0.76), d.between(0.035, 0.065), d.between(0.2, 0.25)),
        Tone::Grey => oklch(d.between(0.42, 0.66), 0.012, p.base),
        Tone::Black => oklch(d.between(0.17, 0.25), 0.012, hue),
        Tone::White => oklch(d.between(0.86, 0.94), 0.015, hue),
        Tone::Soft => oklch(d.between(0.45, 0.68), 0.3 * p.chroma + 0.03, hue),
        Tone::Vivid => oklch(d.between(0.5, 0.7), 0.4 * p.chroma + 0.08, hue),
    }
}

impl Dress {
    fn new(p: &Parts, c: &Coat, world: &World, d: &mut Dice) -> Self {
        let (hue, other) = (world.hue(c.back_hue), world.hue(c.mark_hue));
        // a little of the colour of the land in each: it belongs there
        let land = tone(Tone::Earth, world, hue, d);
        let main = tone(d.pick(p.tone), world, hue, d).lerp(land, 0.42);
        let light = main.dot(vec3(0.3, 0.6, 0.1));
        let far = if light > 0.25 { tone(d.pick(&[Tone::Black, Tone::Brown]), world, other, d) } else { tone(d.pick(&[Tone::White, Tone::Sand]), world, other, d) };
        let k = 0.3 + 0.7 * c.contrast;
        Dress {
            back: main,
            belly: main.lerp(vec3(0.86, 0.82, 0.74), 0.2 + c.belly_light),
            mark: main.lerp(far, k),
            dark: vec3(0.035, 0.03, 0.028),
            inner: main.lerp(vec3(0.75, 0.55, 0.5), 0.5),
            iris: d.pick(&[vec3(0.25, 0.12, 0.04), vec3(0.6, 0.4, 0.08), vec3(0.08, 0.05, 0.03), vec3(0.7, 0.55, 0.1)]),
            marks: [d.pick(p.marks), d.pick(p.marks)],
        }
    }
    fn has(&self, m: Marks) -> bool {
        self.marks.contains(&m)
    }
}

pub fn build(parts: &Parts, v: &Values, level: f32, world: &World, who: Who, pose: Pose, pen: &mut Pen) {
    draw(parts, v, level, world, who, pen);
    fit_graze(&mut pen.mesh);
    if let Pose::Move(t) = pose {
        let s = crate::motion::Stride::new(parts, v, level);
        pen.mesh.pose_at(&s.walking(t).limbs(), t);
    }
}

/// A row of the trunk loft: place, half width, up, down
type Row = [f32; 6];

fn row(p: Vec3, w: f32, up: f32, down: f32) -> Row {
    [p.x, p.y, p.z, w, up, down]
}

/// The trunk: a loft whose rings can be rough (wool), with no seam
fn hide(pen: &mut Pen, rows: &[Row], steps: usize, rough: f32, seed: u32) {
    let most = rows.iter().map(|r| r[3].max(r[4]).max(r[5])).fold(0.0, f32::max);
    let sides = pen.sides(most).max(6);
    let ring = |s: f32| {
        let r = through(rows, s);
        let along = (Vec3::from_slice(&through(rows, (s + 0.01).min(1.0))[..3]) - Vec3::from_slice(&through(rows, (s - 0.01).max(0.0))[..3])).normalize_or(Vec3::X);
        (Vec3::from_slice(&r[..3]), Vec3::Z.cross(along).normalize_or(Vec3::Y), r[3].max(0.0), r[4].max(0.0), r[5].max(0.0))
    };
    pen.sheet(steps, sides, true, |u, v| {
        let (c, top, w, up, down) = ring(u);
        let (a, b) = (v * TAU).sin_cos();
        let k = 1.0 + rough * noise(vec3(u * 11.0, a * 2.2, b * 2.2), seed);
        c + Vec3::Z * (a * w * k) + top * (b * if b > 0.0 { up } else { down } * k)
    });
}

#[allow(clippy::too_many_lines)]
fn draw(parts: &Parts, v: &Values, level: f32, world: &World, who: Who, pen: &mut Pen) {
    let w = Walker::read(v);
    let c = Coat::read(&v[Walker::SPECS.len()..]);
    let mut dice = Dice(who.kind);
    let dress = Dress::new(parts, &c, world, &mut dice);
    let s = Size::new(&w, &c, level);
    let Size { trunk: t, deep: d, wide: wd, .. } = s;
    let g = parts.act.gains();
    let seed = who.kind as u32;

    // ---- skins
    let cover = if c.fur_length > 0.05 || w.wool > 0.4 { Stuff::Fur } else { dice.pick(parts.cover) };
    let mut fur = Skin::new(cover, dress.back);
    fur.mark = dress.mark;
    fur.seed = seed;
    fur.size = t;
    fur.gloss = c.gloss * if cover == Stuff::Fur { 0.2 } else { 0.6 };
    fur.sheen = c.sheen * 0.5;
    fur.sheen_hue = world.hue(c.sheen_hue);
    fur.glow = c.glow * 0.5;
    fur.count = match cover { Stuff::Fur => vec2(30.0, 24.0), Stuff::Scales => vec2(48.0, 28.0), _ => vec2(9.0, 7.0) };
    if dress.has(Marks::Pattern) {
        fur.coat = c.pattern(t * 0.5, c.contrast.max(0.45));
    }
    let mut body_skin = fur;
    if !dress.has(Marks::Plain) {
        body_skin = body_skin.band(Band { along: Axis::Down, from: lerp(0.92, 0.68, c.belly_width), to: 2.0, soft: 0.1, colour: dress.belly });
    }
    // a saddle or a line on the back is always darker than the back
    let dark_mark = if dress.mark.element_sum() > dress.back.element_sum() { dress.back * 0.5 } else { dress.mark };
    if dress.has(Marks::Saddle) {
        body_skin = body_skin.band(Band { along: Axis::Down, from: -1.0, to: 0.3, soft: 0.08, colour: dark_mark });
    } else if dress.has(Marks::Stripe) {
        body_skin = body_skin.band(Band { along: Axis::Down, from: -1.0, to: 0.07, soft: 0.02, colour: dark_mark });
    }
    if dress.has(Marks::Rump) {
        body_skin = body_skin.band(Band { along: Axis::U, from: -1.0, to: 0.07, soft: 0.03, colour: dress.belly.lerp(Vec3::splat(0.9), 0.6) });
    }
    let mut leg_skin = fur;
    leg_skin.count = vec2(10.0, 12.0);
    // socks: the lower legs and the feet have the colour of the marks
    let mut sock = leg_skin;
    if dress.has(Marks::Socks) || dress.has(Marks::Points) {
        sock.base = dress.mark;
    }
    let mut horn = Skin::new(Stuff::Horn, dress.dark.lerp(dress.back, 0.15));
    horn.gloss = 0.4;
    let mut pad = Skin::new(Stuff::Skin, dress.dark * 1.5);
    pad.count = vec2(6.0, 6.0);
    let mut bone = Skin::new(Stuff::Horn, vec3(0.62, 0.56, 0.45));
    bone.gloss = 0.3;

    // ---- the bones of the trunk: hips, spine, neck, head, tail (see `stride`)
    let middle = s.at(0.0, 0.0);
    let shoulders = s.at(0.32 * t, -0.1 * d);
    let root = s.at(0.47 * t, 0.12 * d);
    // the neck rises from the chest: a long one high, a low one forward. An upright animal holds its head over it.
    let rise = (0.5 + 0.55 * w.neck_curve + 0.25 * (w.neck - 0.5)).clamp(-0.3, 1.35) + s.pitch * 0.75;
    let rise = rise.min(1.5);
    let dir = vec3(rise.cos(), rise.sin(), 0.0);
    let skull = s.head * 0.29 * (1.0 + 0.15 * w.meat_eater);
    let nape = root + dir * (s.neck + skull * 0.3);
    let lie = ((s.hip - 0.5 * d) / s.hip).clamp(0.0, 0.9);
    pen.mesh.joints[0] = Joint { role: Role::Hips, at: s.joint(), side: g.sit, gain: g.rear, late: 0.05, soft: lie, ..Joint::default() };
    let add = |pen: &mut Pen, j: Joint| {
        pen.mesh.joints.push(j);
        (pen.mesh.joints.len() - 1) as u16
    };
    let bend = if w.meat_eater > 0.5 { 0.3 } else { 0.22 };
    let spine = add(pen, Joint { parent: 0, at: middle, role: Role::Spine, late: 0.1 + 0.1 * w.meat_eater, soft: bend, more: shoulders, ..Joint::default() });
    let neck = add(pen, Joint { parent: spine, at: root, role: Role::Neck, soft: g.neck, more: nape, ..Joint::default() });
    let head = add(pen, Joint { parent: neck, at: nape, role: Role::Head, ..Joint::default() });
    let carry = if w.tail < 0.05 { Carry::Hang } else { dice.pick(parts.carry) };
    let tail_root = s.at(-0.48 * t, 0.12 * d);
    let tail_path = tail_line(carry, tail_root, s.tail, s.hip);
    let tail = add(pen, Joint { parent: 0, at: tail_root, role: Role::Tail, gain: if carry == Carry::Level { 0.12 } else { 0.5 }, late: g.tail, soft: if carry == Carry::Level || parts.act == Act::Sprint { 0.7 } else { 0.0 }, more: tail_path(1.0), ..Joint::default() });

    // ---- trunk, neck and the back of the head: one loft
    let tuck = lerp(0.72, 1.1, w.belly);
    let hump = |x: f32| w.hump * d * 1.3 * edge(x, 0.15, 0.22);
    let arch = |x: f32| w.back_arch * d * 0.35 * (1.0 - (x / 0.5).powi(2)).max(0.0);
    let brawn = 1.0 + 0.25 * w.muscle;
    let trunk_row = |x: f32, y: f32, wi: f32, up: f32, down: f32| row(s.at(x * t, y * d + arch(x)), wi * wd, up * d + hump(x), down * d);
    let thick = (wd * 0.75).min(d * 0.42) * (1.0 + 0.3 * w.muscle + 0.5 * w.mane * c.fur_length * 4.0);
    let end = skull * if w.neck > 1.0 { 0.62 } else { 0.85 };
    let bow = vec3(-dir.y, dir.x, 0.0) * w.neck_curve * 0.1 * s.neck;
    let mut rows = vec![
        trunk_row(-0.52, 0.12, 0.25, 0.18, 0.22),
        trunk_row(-0.42, 0.07, 0.82 * brawn, 0.42, 0.44),
        trunk_row(-0.2, 0.02, 0.88, 0.42, 0.42 * tuck),
        trunk_row(0.06, 0.02, 0.96, 0.45, 0.48 * tuck.max(0.95)),
        trunk_row(0.28, 0.0, 0.94 * brawn, 0.46, 0.56),
        trunk_row(0.46, 0.05, 0.74 * brawn, 0.4, 0.46),
    ];
    for k in [0.3, 0.65] {
        let p = root.lerp(nape, k) + bow * (k * PI).sin();
        let r = lerp(thick, end, k);
        rows.push(row(p, r, r, r * 1.05));
    }
    rows.push(row(nape, end, end, end));
    rows.push(row(nape + dir * skull * 0.35, end * 0.6, end * 0.6, end * 0.6));
    pen.skin(body_skin);
    let steps = pen.steps(t + s.neck, 6.0).clamp(7, 18);
    let px = pen.px;
    pen.px = px.min(d * 0.25).max(px * 0.3);
    pen.with_joint(spine, |pen| hide(pen, &rows, steps, 0.22 * w.wool + 0.04 * w.muscle, seed));

    // ---- on the back: mane, sail, plates, shell, moss. They are on the spine, so they bend with it.
    pen.with_joint(spine, |pen| back(pen, &w, &s, &dress, fur, horn, &rows, root, nape, thick, &mut dice));
    pen.px = px;

    // ---- head
    let pitch = -(0.25 + 0.5 * rise.clamp(0.0, 1.2)) + 0.25 * w.meat_eater - if w.trunk > 0.3 { 0.35 } else { 0.0 };
    let frame = Affine3A::from_rotation_translation(Quat::from_rotation_z(pitch), nape);
    pen.px = px.min(skull * 0.4).max(px * 0.3);
    pen.with_joint(head, |pen| pen.inside(frame, |pen| draw_head(pen, parts, &w, &c, &s, &dress, fur, horn, bone, pad, skull, frame, &g, &mut dice)));
    pen.px = px;

    // ---- tail
    if s.tail > 0.0 {
        pen.with_joint(tail, |pen| draw_tail(pen, &w, &s, &dress, fur, horn, &tail_path, carry));
    }

    // ---- legs. The thinnest stays a few facets far away, so the outline keeps its legs.
    let stance = dice.pick(parts.stance);
    let legs = w.legs as usize;
    let pairs = legs.div_ceil(2);
    let r_low = w.leg_width * s.hip * 0.5;
    let taper = lerp(1.8, 1.15, ss(0.05, 0.2, w.leg_width));
    pen.px = px.min(r_low * 1.5).max(px * 0.25);
    for k in 0..pairs {
        let at = if pairs == 1 { 0.0 } else { k as f32 / (pairs - 1) as f32 };
        let front = pairs > 1 && at > 0.5;
        for side in [-1.0f32, 1.0] {
            let odd = legs % 2 == 1 && k == pairs - 1;
            if odd && side > 0.0 {
                continue;
            }
            let z = if odd { 0.0 } else { side };
            let hip = if pairs == 1 { s.joint() } else { s.at(lerp(-0.3, 0.31, at) * t, lerp(0.0, -0.12, at) * d) } + vec3(0.0, 0.0, z * wd * 0.62);
            let late = stride::lates(legs, k, z, s.pitch > 0.6);
            let mut bones = stance.bones(front);
            if w.knee_back < 0.5 && !front {
                bones.angle = bones.angle.map(|a| -a);
            }
            let fat = if front { wd * 0.42 } else { wd * 0.52 + d * 0.1 } * (0.75 + 0.5 * w.muscle);
            let radius = [fat.min(r_low * taper * lerp(2.6, 1.4, ss(0.1, 0.2, w.leg_width))).max(r_low * taper * 1.4), r_low * taper, r_low, r_low * (0.85 + 0.12 * w.foot)];
            // a column stays a column
            let radius = if stance == Stance::Pillar { [r_low * 1.3, r_low * 1.15, r_low, r_low * 1.05] } else { radius };
            draw_leg(pen, &bones, stance, hip, z * wd * 0.55, radius, &late, front, &w, &s, [leg_skin, sock], horn, pad);
        }
    }
    // ---- arms that do not walk
    let arm = if s.pitch > 0.6 { 0.75 * s.hip } else { 0.32 * t };
    for k in 0..(w.arms as usize).div_ceil(2) {
        for side in [-1.0f32, 1.0] {
            if w.arms as usize % 2 == 1 && k == (w.arms as usize).div_ceil(2) - 1 && side > 0.0 {
                continue;
            }
            let at = s.at(0.36 * t, (-0.05 - 0.15 * k as f32) * d) + vec3(0.0, 0.0, side * wd * 0.8);
            pen.bone(Joint { at, role: Role::Arm, side, gain: g.arms, late: if side > 0.0 { PI } else { 0.0 }, ..Joint::default() }, |pen| {
                let elbow = at + vec3(0.12, -0.5, side * 0.05) * arm;
                let hand = elbow + vec3(0.3, -0.42, 0.0) * arm;
                let r = r_low * taper * 0.8;
                pen.skin(fur);
                limb(pen, at, elbow, r * 1.3, r);
                limb(pen, elbow, hand, r, r * 0.8);
                pen.skin(pad);
                pen.ball(hand, Vec3::splat(r * 1.1));
                if w.claws > 0.2 {
                    pen.skin(horn);
                    pen.stick(hand, hand + vec3(0.6, -0.6, 0.0) * r * (1.0 + 3.0 * w.claws), r * 0.3, r * 0.05);
                }
            });
        }
    }
    pen.px = px;
}

/// The middle line of the tail, from the root, for s from 0 to 1
fn tail_line(carry: Carry, root: Vec3, long: f32, hip: f32) -> impl Fn(f32) -> Vec3 + Copy {
    // the angle over the line straight back, at the root and at the tip
    let (a, b) = match carry {
        Carry::Hang => (-0.5, -1.35),
        Carry::Up => (0.7, 0.2),
        Carry::Level => (0.05, -0.12),
        Carry::Trail => (-0.6, 0.1),
        Carry::Curl => (1.0, 3.6),
    };
    let floor = -root.y + 0.03 * hip;
    move |s: f32| {
        let (n, mut p) = (10, Vec3::ZERO);
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * s;
            let ang = a + (b - a) * x;
            p += vec3(-ang.cos(), ang.sin(), 0.0) * s * long / n as f32;
            p.y = p.y.max(floor);
        }
        root + p
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tail(pen: &mut Pen, w: &Walker, s: &Size, dress: &Dress, fur: Skin, horn: Skin, path: &impl Fn(f32) -> Vec3, carry: Carry) {
    let base = s.deep * lerp(0.16, 0.36, ss(0.6, 1.5, w.tail)) * if carry == Carry::Trail { 0.5 } else { 1.0 };
    let bush = w.tail_fluff * s.trunk * 0.09 * (1.0 + 2.0 * (s.hip < 0.0) as i32 as f32);
    let mut skin = fur;
    skin.count = vec2(14.0, 8.0);
    if dress.has(Marks::Points) {
        skin = skin.band(Band { along: Axis::U, from: 0.82, to: 2.0, soft: 0.05, colour: dress.mark });
    }
    if w.tail_fluff > 0.4 && w.tail < 0.5 {
        skin.base = dress.belly.lerp(Vec3::splat(0.9), 0.5);
    }
    pen.skin(skin);
    let steps = pen.steps(s.tail, 2.0).clamp(4, 14);
    let tuft = w.tail_fluff > 0.05 && w.tail_fluff < 0.35;
    pen.loft(steps, Vec3::Y, path, |x| {
        let r = base * (1.0 - 0.85 * x) + bush * (PI * x.powf(0.6)).sin() * (!tuft) as i32 as f32;
        let tip = (1.0 - ((x - 0.85).max(0.0) / 0.15).powi(2)).max(0.0).sqrt();
        Section { wide: r * tip, up: r * tip, down: r * tip * 1.1 }
    });
    let end = path(1.0);
    if tuft {
        let mut t = skin;
        t.base = dress.back.lerp(dress.dark, 0.7);
        pen.skin(t);
        pen.lump(end, Vec3::splat(base * 0.9 + s.trunk * 0.03), 0.6, 3);
    }
    if w.tail_club > 0.0 {
        pen.skin(horn);
        pen.lump(end, Vec3::splat(s.deep * 0.35 * w.tail_club), 0.4, 5);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_leg(pen: &mut Pen, b: &Bones, stance: Stance, hip: Vec3, foot_z: f32, r: [f32; 4], late: &[f32; 4], front: bool, w: &Walker, s: &Size, [skin, sock]: [Skin; 2], horn: Skin, pad: Skin) {
    // from the hip down; then all parts so long that the foot is on the ground
    let down = b.long.iter().zip(b.angle).map(|(l, a)| l * a.cos()).sum::<f32>() + b.ankle;
    let k = hip.y / down;
    let mut p = [hip; 4];
    for i in 0..3 {
        let (sa, ca) = b.angle[i].sin_cos();
        p[i + 1] = p[i] + vec3(sa, -ca, 0.0) * b.long[i] * k;
    }
    // the feet stand a little nearer to the middle than the hips
    for (i, q) in p.iter_mut().enumerate() {
        q.z = lerp(hip.z, foot_z, i as f32 / 3.0);
    }
    let ankle = p[3].y;
    let side = hip.z.signum();
    let lift = if front { 0.3 } else { 0.26 };
    let top = hip + vec3(0.0, s.deep * 0.18, -hip.z * 0.3);
    pen.bone(Joint { at: p[0], role: Role::Leg, side, gain: front as i32 as f32, late: late[0], soft: lift, more: vec3(late[1], late[2], late[3]), ..Joint::default() }, |pen| {
        pen.skin(skin);
        limb(pen, top, p[1], r[0], r[1] * 1.15);
        pen.bone(Joint { at: p[1], role: Role::Shin, side, ..Joint::default() }, |pen| {
            limb(pen, p[1], p[2], r[1] * 1.1, r[2] * 1.05);
            pen.bone(Joint { at: p[2], role: Role::Cannon, side, ..Joint::default() }, |pen| {
                pen.skin(sock);
                if p[2].distance(p[3]) > r[2] * 0.5 {
                    limb(pen, p[2], p[3], r[2], r[3] * 0.9);
                }
                pen.bone(Joint { at: p[3], role: Role::Paw, side, gain: stance.curl(), ..Joint::default() }, |pen| {
                    let foot = b.foot * hip.y * (0.7 + 0.18 * w.foot) / 0.9;
                    pen.inside(Affine3A::from_translation(p[3]), |pen| stance.draw(pen, ankle, r[3], foot, w.claws, sock, horn, pad));
                });
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn back(pen: &mut Pen, w: &Walker, s: &Size, dress: &Dress, fur: Skin, horn: Skin, rows: &[Row], root: Vec3, nape: Vec3, thick: f32, dice: &mut Dice) {
    let top = |x: f32| {
        // the top of the trunk loft at x (0 rump, 1 nape)
        let r = through(rows, x);
        vec3(r[0], r[1] + r[4] * 0.92, r[2])
    };
    let (t, d) = (s.trunk, s.deep);
    if w.mane > 0.05 {
        let mut m = fur;
        m.stuff = Stuff::Fur;
        m.base = dress.back.lerp(dress.mark, 0.5);
        m.count = vec2(12.0, 30.0);
        pen.skin(m);
        let high = thick * (0.15 + 0.9 * w.mane);
        pen.loft(6, Vec3::Y, |x| root.lerp(nape, x * 1.05) + vec3(0.0, thick * 0.75 - high * 0.2 * x, 0.0), |x| {
            let k = (PI * (0.1 + 0.9 * x)).sin().max(0.0).sqrt();
            Section { wide: thick * 0.25 * k, up: high * k, down: thick * 0.2 }
        });
        if w.mane > 0.6 {
            // a ruff round the neck
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU;
                let at = root.lerp(nape, 0.6) + vec3(0.0, a.cos() * thick * 1.1, a.sin() * thick * 1.1);
                pen.lump(at, Vec3::splat(thick * 0.75 * w.mane), 0.7, i);
            }
        }
    }
    if w.sail > 0.0 {
        let mut sk = Skin::new(Stuff::Membrane, dress.back.lerp(dress.mark, 0.6));
        sk.seed = fur.seed;
        pen.skin(sk);
        let high = w.sail * d * 1.4;
        pen.sheet(10, 2, false, |u, v| top(0.08 + 0.55 * u) + Vec3::Y * high * v * (PI * u).sin().max(0.0).powf(0.7));
        pen.skin(horn);
        for i in 1..8 {
            let u = i as f32 / 8.0;
            let a = top(0.08 + 0.55 * u);
            pen.stick(a, a + Vec3::Y * high * (PI * u).sin().max(0.0).powf(0.7) * 1.05, d * 0.02, d * 0.005);
        }
    }
    let shell = w.plates > 0.8 && w.hump > 0.25;
    if shell {
        let mut sk = Skin::new(Stuff::Scutes, dress.back.lerp(dress.mark, 0.3));
        sk.count = vec2(5.0, 6.0);
        sk.coat = fur.coat;
        sk.mark = dress.mark;
        pen.skin(sk);
        let c = s.at(-0.02 * t, 0.05 * d);
        pen.loft(8, Vec3::Y, |x| c + vec3((x - 0.5) * t * 1.15, 0.0, 0.0), |x| {
            let k = (1.0 - (2.0 * x - 1.0).powi(2)).max(0.0).sqrt();
            Section { wide: s.wide * 1.25 * k.max(0.05), up: (d * 0.5 + w.hump * d) * k, down: d * 0.05 }
        });
    } else if w.plates > 0.55 {
        pen.skin(horn);
        let n = 9;
        for i in 0..n {
            let x = 0.1 + 0.6 * i as f32 / (n - 1) as f32;
            let high = w.plates * d * 0.55 * (PI * (x - 0.05) / 0.7).sin().max(0.2);
            let at = top(x);
            let z = if i % 2 == 0 { 1.0 } else { -1.0 } * d * 0.05;
            pen.sheet(3, 2, false, |u, v| at + vec3((v - 0.5) * high * 0.9 * (1.0 - u), u * high, z));
        }
    } else if w.plates > 0.15 {
        pen.skin(horn);
        for i in 0..12 {
            for z in [-1.0, 1.0] {
                let at = top(0.05 + 0.6 * i as f32 / 11.0) + vec3(0.0, -d * 0.05, z * s.wide * 0.35);
                pen.lump(at, Vec3::splat(d * 0.06 * w.plates.sqrt()), 0.3, i * 2 + (z > 0.0) as u32);
            }
        }
    }
    if w.moss > 0.15 {
        let mut m = Skin::new(Stuff::Crown, oklch(0.42, 0.09, 0.36));
        m.mark = oklch(0.3, 0.07, 0.3);
        m.count = vec2(4.0 / d.max(1e-6), 0.0);
        pen.skin(m);
        for i in 0..(4.0 + 8.0 * w.moss) as usize {
            let x = dice.between(0.05, 0.65);
            pen.lump(top(x), vec3(1.0, 0.5, 1.0) * d * dice.between(0.12, 0.25), 0.8, i as u32);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_head(pen: &mut Pen, parts: &Parts, w: &Walker, c: &Coat, s: &Size, dress: &Dress, fur: Skin, horn: Skin, bone: Skin, pad: Skin, rc: f32, frame: Affine3A, g: &crate::motion::Gains, dice: &mut Dice) {
    let hl = s.head;
    // the part in front of the eyes
    let sn = 0.22 + 0.45 * (w.snout / 1.2).min(1.0);
    let eye_x = (1.0 - sn) * hl;
    let mz = rc * lerp(0.42, 0.72, w.jaw) * if w.trunk > 0.3 { 1.2 } else { 1.0 };
    let mut skin = fur;
    skin.count = vec2(14.0, 14.0);
    skin.bands = [NO_BAND; 3];
    if dress.has(Marks::Mask) {
        skin = skin.band(Band { along: Axis::U, from: 0.45, to: 0.62, soft: 0.04, colour: dress.mark });
    }
    if !dress.has(Marks::Plain) {
        skin = skin.band(Band { along: Axis::Down, from: 0.7, to: 2.0, soft: 0.1, colour: dress.belly });
    }
    pen.skin(skin);
    let rows: [Row; 7] = [
        [-0.1 * hl, 0.0, 0.0, rc * 0.4, rc * 0.4, rc * 0.4],
        [0.05 * hl, rc * 0.08, 0.0, rc * 0.85, rc * 0.85, rc * 0.8],
        [eye_x * 0.5, rc * 0.12, 0.0, rc, rc * 0.92, rc * 0.82],
        [eye_x, rc * 0.04, 0.0, rc * 0.78, rc * 0.68, rc * 0.7],
        [eye_x + sn * hl * 0.55, -rc * 0.08, 0.0, mz, mz * 0.7, mz * 0.55],
        [hl * 0.96, -rc * 0.12, 0.0, mz * 0.82, mz * 0.6, mz * 0.45],
        [hl, -rc * 0.14, 0.0, mz * 0.3, mz * 0.25, mz * 0.2],
    ];
    let steps = pen.steps(hl, 2.0).clamp(5, 12);
    hide(pen, &rows, steps, 0.0, fur.seed);

    // lower jaw: it can open
    let hinge = vec3(eye_x * 0.55, -rc * 0.5, 0.0);
    pen.bone(Joint { at: hinge, role: Role::Jaw, gain: g.jaw, ..Joint::default() }, |pen| {
        pen.skin(skin);
        let tip = vec3(hl * 0.92, -rc * 0.32 - mz * 0.3, 0.0);
        let deep = rc * (0.22 + 0.3 * w.jaw);
        pen.loft(4, Vec3::Y, |x| hinge.lerp(tip, x), |x| Section { wide: lerp(rc * 0.7, mz * 0.65, x), up: deep * 0.4, down: deep * (1.0 - 0.4 * x) });
        if w.meat_eater > 0.5 && pen.shows(rc * 0.08) {
            let mut teeth = bone;
            teeth.base = vec3(0.85, 0.82, 0.72);
            pen.skin(teeth);
            for z in [-1.0, 1.0] {
                let at = tip + vec3(-hl * 0.06, deep * 0.3, z * mz * 0.4);
                pen.stick(at, at + Vec3::Y * rc * 0.3, rc * 0.05, rc * 0.01);
            }
        }
    });
    // the nose
    if w.trunk < 0.3 && pen.shows(mz * 0.3) {
        let mut n = pad;
        n.gloss = 0.5;
        pen.skin(n);
        pen.ball(vec3(hl * 0.98, -rc * 0.08, 0.0), vec3(mz * 0.22, mz * 0.28, mz * 0.42));
    }
    // eyes: two at the sides; more stand in rows behind and above
    let eye = dice.pick(parts.eye);
    let n = w.eyes as usize;
    let e = (hl * w.eye_size * 0.33).max(rc * 0.06);
    let mut lid = skin;
    lid.bands = [NO_BAND; 3];
    for i in 0..n {
        let (pair, side) = if n % 2 == 1 && i == n - 1 { (i / 2, 0.0) } else { (i / 2, if i % 2 == 0 { -1.0 } else { 1.0 }) };
        let k = pair as f32;
        let out = (1.0 - w.eyes_front) * 1.15 + 0.15;
        let at = vec3(eye_x * (0.95 - 0.12 * k), rc * (0.28 + 0.2 * k + 0.5 * (side == 0.0) as i32 as f32), side * rc * 0.74 * (1.0 - 0.1 * k));
        let size = e * (1.0 - 0.2 * k);
        pen.inside(Affine3A::from_rotation_translation(Quat::from_rotation_y(-side * out) * Quat::from_rotation_z(0.15), at), |pen| eye.draw(pen, size, dress.iris, lid));
    }
    // ears
    if w.ears > 0.02 {
        let kind = dice.pick(parts.ear);
        let len = w.ears * hl * if kind == Ear::Flap { 1.6 } else { 1.1 };
        let mut out = skin;
        out.bands = [NO_BAND; 3];
        if dress.has(Marks::Points) {
            out = out.band(Band { along: Axis::U, from: 0.6, to: 2.0, soft: 0.06, colour: dress.mark });
        }
        let mut inner = Skin::new(Stuff::Skin, dress.inner);
        inner.count = vec2(4.0, 4.0);
        for side in [-1.0f32, 1.0] {
            let (at, turn) = if kind == Ear::Flap {
                (vec3(eye_x * 0.2, rc * 0.45, side * rc * 0.8), Quat::from_rotation_x(side * 1.9) * Quat::from_rotation_y(side * 0.4))
            } else {
                (vec3(eye_x * 0.3, rc * 0.72, side * rc * 0.55), Quat::from_rotation_x(side * 0.55) * Quat::from_rotation_z(-0.45) * Quat::from_rotation_y(side * 0.5))
            };
            pen.bone(Joint { at, role: Role::Ear, side, gain: g.ears, late: 0.35, ..Joint::default() }, |pen| {
                pen.inside(Affine3A::from_rotation_translation(turn, at), |pen| kind.draw(pen, len, out, inner));
            });
        }
    }
    // horns
    let n = w.horns as usize;
    if n > 0 && w.horn_length > 0.02 {
        let kind = dice.pick(parts.horn);
        let len = w.horn_length * hl * if kind == Horn::Antler { 2.2 } else { 1.6 };
        let thick = rc * if kind == Horn::Antler { 0.12 } else { 0.22 } * (0.6 + 0.6 * w.horn_length);
        let mut h = horn;
        h.base = if kind == Horn::Antler || kind == Horn::Knob { dress.back.lerp(vec3(0.5, 0.42, 0.32), 0.6) } else { horn.base.lerp(vec3(0.5, 0.45, 0.38), 0.5) };
        let mut spots: Vec<(Vec3, f32)> = vec![];
        for i in 0..n {
            let (pair, side) = if n % 2 == 1 && i == n - 1 { (i / 2, 0.0) } else { (i / 2, if i % 2 == 0 { -1.0 } else { 1.0 }) };
            spots.push((vec3(eye_x * (0.45 - 0.25 * pair as f32), rc * 0.85, side * rc * (0.42 + 0.1 * pair as f32)), side));
        }
        for (at, side) in spots {
            let (at, turn, kind) = if side == 0.0 {
                // one in the middle: on the nose
                (vec3(eye_x + sn * hl * 0.55, mz * 0.6, 0.0), Quat::from_rotation_z(-0.2), Horn::Nose)
            } else {
                (at, Quat::from_rotation_y(side * 0.0) * Quat::from_rotation_x(side * 0.55) * Quat::from_rotation_z(-0.25), kind)
            };
            let mirror = Affine3A::from_scale(vec3(1.0, 1.0, if side < 0.0 { -1.0 } else { 1.0 }));
            pen.inside(Affine3A::from_rotation_translation(turn, at) * mirror, |pen| kind.draw(pen, len, thick, w.horn_curl, h, dice));
        }
    }
    // tusks
    let n = w.tusks as usize;
    if n > 0 {
        let len = hl * (0.4 + 0.9 * (w.trunk > 0.3) as i32 as f32);
        for i in 0..n {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let at = vec3(hl * (0.82 - 0.15 * (i / 2) as f32), -rc * 0.3, side * mz * 0.5);
            let mirror = Affine3A::from_scale(vec3(1.0, 1.0, side));
            pen.inside(Affine3A::from_translation(at) * mirror, |pen| tusk(pen, len, rc * 0.1, 0.8, bone));
        }
    }
    // the trunk: it hangs to the ground, and bends
    if w.trunk > 0.02 {
        let up = frame.matrix3.inverse();
        let to_head = |v: Vec3| Vec3::from(up * v);
        let high = frame.translation.y;
        let long = w.trunk * high * 0.95;
        let at = vec3(hl * 0.97, -rc * 0.1, 0.0);
        let path = move |x: f32| {
            let (n, mut p) = (10, Vec3::ZERO);
            for i in 0..n {
                let k = (i as f32 + 0.5) / n as f32 * x;
                // forward, then down, the tip a little forward
                let a = -0.4 - 1.1 * ss(0.0, 0.4, k) + 0.35 * ss(0.8, 1.0, k);
                p += vec3(a.cos(), a.sin(), 0.0) * x * long / n as f32;
            }
            at + to_head(p)
        };
        let tip = frame.transform_point3(path(1.0));
        pen.bone(Joint { at, role: Role::Snout, gain: g.trunk, more: tip, ..Joint::default() }, |pen| {
            let mut sk = skin;
            sk.stuff = if fur.stuff == Stuff::Fur { Stuff::Fur } else { Stuff::Skin };
            sk.count = vec2(40.0, 6.0);
            pen.skin(sk);
            let steps = pen.steps(long, 2.0).clamp(5, 14);
            pen.loft(steps, Vec3::Y, path, |x| Section::round(mz * lerp(0.7, 0.28, x) * (1.0 - ((x - 0.95).max(0.0) * 20.0).powi(2)).max(0.1).sqrt()));
        });
    }
    let _ = c;
}

/// How far the neck must turn until the mouth is on the ground: 1 for `Walk::down`
pub fn fit_graze(m: &mut Mesh) {
    let Some(tip) = m.vertices.iter().filter(|v| matches!(m.joints[v.joint as usize].role, Role::Head | Role::Jaw)).max_by(|a, b| a.at.x.total_cmp(&b.at.x)).map(|v| *v) else { return };
    let high = m.joints[0].at.y;
    let walk = stride::Walk { down: 1.0, ..stride::Walk::STILL };
    for k in 1..=40 {
        m.joints[2].gain = k as f32 * 0.05;
        if stride::bend(&m.joints, tip.joint as usize, tip.at, tip.normal, &walk.limbs(), 0.0).0.y < 0.08 * high {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::catalogue::library::Library;
    use crate::form::{pen::Pen, Pose, World};

    /// Every walker at three steps of detail, still and moving: places and normals finite
    #[test]
    fn meshes_are_clean() {
        let l = Library::load();
        let world = World::new(1);
        let mut bad = vec![];
        for i in l.items.iter().filter(|i| i.recipe().make.formula() == "WALKER").step_by(7) {
            let reach = i.recipe().make.reach(&i.values(&world, 1), i.level());
            for detail in [0.012, 0.045, 0.2] {
                for pose in [Pose::Rest, Pose::Move(0.3)] {
                    let mut pen = Pen::new(detail * reach);
                    i.build(&world, 1, pose, &mut pen);
                    let m = &pen.mesh;
                    let n = m.vertices.iter().filter(|v| !v.normal.is_finite() || (v.normal.length() - 1.0).abs() > 0.01 || !v.at.is_finite()).count();
                    if n > 0 || m.indices.is_empty() {
                        let b = m.vertices.iter().find(|v| !v.normal.is_finite() || (v.normal.length() - 1.0).abs() > 0.01 || !v.at.is_finite()).map(|v| (m.joints[v.joint as usize].role, v.at, v.normal, v.uv, m.skins[v.skin as usize].stuff));
                        bad.push(format!("{} detail {detail} {pose:?}: {n} bad points of {} {b:?}", i.name, m.vertices.len()));
                    }
                }
            }
        }
        bad.iter().take(30).for_each(|b| eprintln!("{b}"));
        assert!(bad.is_empty(), "{} bad meshes", bad.len());
    }
}
