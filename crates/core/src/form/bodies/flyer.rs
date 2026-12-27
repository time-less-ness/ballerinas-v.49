//! FLYER: birds, bats and all else with wings and a spine.
//!
//! The body, the neck and the head root are one loft through a few points, so there are no seams. Wings, tail,
//! legs, beak, eyes and crest are parts. x is forward, y is up, z is right. All sizes come from the span.

use super::super::inputs::*;
use super::super::parts::*;
use super::super::pen::*;
use super::super::rig::{Limbs, Role};
use super::super::surface::*;
use super::super::tools::*;
use super::super::{Coat, Pose, Who, World};
use crate::inputs;
use crate::motion::Way;
use glam::*;
use std::f32::consts::{PI, TAU};

inputs! {
    Flyer {
        /// Wing tip to wing tip, in sizes of the level
        span: 0.3, 3.0, Log;
        wings: 2.0, 6.0, Count = 2.0;
        /// Span / mean depth of the wing: 2 is a pheasant, 12 an albatross
        wing_long: 1.5, 12.0;
        /// How far the hand points back, in degrees
        sweep: -20.0, 50.0;
        /// Gaps between the last feathers
        tip_slots: 0.0, 8.0, Count;
        tip_round: 0.0, 1.0;
        skin_wing: 0.0, 1.0 = 0.0;
        fingers: 0.0, 5.0, Count = 0.0;
        /// Degrees up and down
        beat: 10.0, 75.0;
        hover: 0.0, 1.0;
        glide_ratio: 3.0, 25.0;
        /// Length of the trunk, for a span of 1
        body: 0.15, 0.7;
        body_round: 0.0, 1.0;
        /// Neck and head, for a trunk of 1
        neck: 0.0, 1.2 = 0.2;
        head: 0.1, 0.4;
        /// Length, for a head of 1
        beak: 0.0, 1.5 = 0.4;
        beak_curve: -1.0, 1.0 = 0.2;
        beak_width: 0.05, 0.8 = 0.3;
        crest: 0.0, 1.0;
        legs: 0.0, 4.0, Count = 2.0;
        /// For a trunk of 1
        leg: 0.05, 2.0;
        webbed: 0.0, 1.0;
        talons: 0.0, 1.0;
        tail: 0.0, 2.5 = 0.6;
        tail_fan: 0.0, 1.0;
        tail_fork: 0.0, 1.0;
        tail_ribbon: 0.0, 1.0 = 0.0;
        /// For a head of 1
        eye_size: 0.05, 0.4;
        song: 0.0, 1.0;
        flock: 0.0, 1.0;
        metal_sheen: 0.0, 1.0;
        swim: 0.0, 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail {
    Round,
    Square,
    /// The middle feathers are long
    Wedge,
    /// The outer feathers are long
    Fork,
    /// Two very long thin feathers
    Wire,
    /// Long soft ribbons
    Ribbon,
    /// Stands up as a wheel
    Wheel,
    /// A thin tail of skin, with a leaf at the end
    Whip,
    None,
}

/// Which places of the body have another colour
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marks {
    Plain,
    /// Light below, dark above: most animals
    Counter,
    Cap,
    Mask,
    Hood,
    Bib,
    Collar,
    /// White patches on wing and tail
    Pied,
    WingBar,
    TailBand,
    /// The pattern of COAT on the whole back
    Pattern,
}

/// The pigments of the main colour
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    White,
    Black,
    Grey,
    Brown,
    Rust,
    /// Colours of this world
    Soft,
    Vivid,
}

/// What a flyer is made of. A list means: each kind on each world takes one. A name twice counts double.
pub struct Parts {
    pub beak: &'static [Beak],
    pub eye: &'static [Eye],
    pub foot: &'static [Foot],
    pub tail: &'static [Tail],
    pub crest: &'static [Crest],
    pub cover: &'static [Stuff],
    pub marks: &'static [Marks],
    pub tone: &'static [Tone],
    /// 0 lies flat like a duck, 1 stands straight like a penguin
    pub stand: f32,
    /// How it lives with others: see `motion::style`
    pub way: Way,
}

impl Parts {
    /// Any small or middle bird
    pub const ANY: Parts = Parts {
        beak: &[Beak::Cone, Beak::Tweezer, Beak::Dagger, Beak::Hook, Beak::Probe],
        eye: &[Eye::Bead, Eye::Bead, Eye::Ring, Eye::Bare],
        foot: &[Foot::Perch],
        tail: &[Tail::Round, Tail::Square, Tail::Wedge, Tail::Fork],
        crest: &[Crest::Swept, Crest::Fan, Crest::Plume, Crest::Tufts],
        cover: &[Stuff::Plumage],
        marks: &[Marks::Counter, Marks::Counter, Marks::Cap, Marks::Mask, Marks::Hood, Marks::Bib, Marks::Collar, Marks::Pied, Marks::WingBar, Marks::TailBand, Marks::Pattern, Marks::Pattern, Marks::Plain],
        tone: &[Tone::Brown, Tone::Brown, Tone::Grey, Tone::Black, Tone::Rust, Tone::Soft, Tone::Vivid, Tone::White],
        stand: 0.45,
        way: Way::Loose,
    };
}

/// The colours of one kind
struct Dress {
    back: Vec3,
    belly: Vec3,
    mark: Vec3,
    /// Beak, legs and bare skin
    bare: Vec3,
    horn: Vec3,
    iris: Vec3,
    marks: [Marks; 2],
}

fn tone(t: Tone, hue: f32, chroma: f32, d: &mut Dice) -> Vec3 {
    match t {
        Tone::White => oklch(d.between(0.88, 0.96), 0.012, hue),
        Tone::Black => oklch(d.between(0.17, 0.26), 0.015, hue),
        Tone::Grey => oklch(d.between(0.45, 0.72), 0.015, 0.7),
        Tone::Brown => oklch(d.between(0.36, 0.58), d.between(0.035, 0.07), d.between(0.15, 0.22)),
        Tone::Rust => oklch(d.between(0.45, 0.6), d.between(0.09, 0.14), d.between(0.11, 0.16)),
        Tone::Soft => oklch(d.between(0.5, 0.75), 0.35 * chroma + 0.03, hue),
        Tone::Vivid => oklch(d.between(0.52, 0.76), 0.5 * chroma + 0.10, hue),
    }
}

impl Dress {
    fn new(p: &Parts, c: &Coat, world: &World, d: &mut Dice) -> Self {
        let chroma = world.palette.chroma;
        let (hue, other) = (world.hue(c.back_hue), world.hue(c.mark_hue));
        let main = tone(d.pick(p.tone), hue, chroma, d);
        let light = main.dot(vec3(0.3, 0.6, 0.1));
        // the mark is much darker or much lighter, or it is a strong colour
        let far = match (d.u() < 0.35, light > 0.25) {
            (true, _) => tone(Tone::Vivid, other, chroma, d),
            (_, true) => tone(d.pick(&[Tone::Black, Tone::Brown]), other, chroma, d),
            _ => tone(d.pick(&[Tone::White, Tone::White, Tone::Rust]), other, chroma, d),
        };
        let k = 0.35 + 0.65 * c.contrast;
        let bare = d.pick(&[vec3(0.03, 0.03, 0.035), vec3(0.75, 0.32, 0.04), vec3(0.8, 0.55, 0.08), vec3(0.45, 0.33, 0.25), vec3(0.3, 0.33, 0.36), vec3(0.65, 0.07, 0.05)]);
        Dress {
            back: main,
            belly: main.lerp(vec3(0.85, 0.82, 0.75), 0.25 + c.belly_light),
            mark: main.lerp(far, k),
            bare,
            horn: if d.u() < 0.55 { bare } else { vec3(0.05, 0.045, 0.045) },
            iris: d.pick(&[vec3(0.9, 0.6, 0.05), vec3(0.8, 0.25, 0.03), vec3(0.25, 0.1, 0.03), vec3(0.8, 0.78, 0.65), vec3(0.5, 0.05, 0.03), vec3(0.3, 0.5, 0.6)]),
            marks: [d.pick(p.marks), d.pick(p.marks)],
        }
    }
    fn has(&self, m: Marks) -> bool {
        self.marks.contains(&m)
    }
}

/// Kilograms for a wing span in metres: the mean of the birds of Earth
pub fn mass(span: f32) -> f32 {
    (span / 1.17).powf(2.56)
}

/// Beats in one second, from mass, span and wing area (Pennycuick 1996). Faster than 15 the eye sees only a blur.
pub fn beats(f: &Flyer, level: f32) -> f32 {
    let span = (f.span * level).max(1e-4);
    let area = span * span / f.wing_long;
    (mass(span).powf(0.375) * 9.81f32.sqrt() * span.powf(-0.958) * area.powf(-0.333) * 0.93).min(15.0)
}

/// Height of the hips over the ground when it stands, in metres
pub fn hip(parts: &Parts, v: &Values, level: f32) -> f32 {
    let (f, c) = (Flyer::read(v), Coat::read(&v[Flyer::SPECS.len()..]));
    let s = Size::new(&f, &c, level);
    s.place(-0.06 * s.trunk, -0.45 * s.fat, lerp(0.12, 1.25, parts.stand), s.stand()).y
}

/// Does it hop on the ground, with both feet at once?
pub fn hops(f: &Flyer, parts: &Parts, span: f32) -> bool {
    span < 0.45 && f.leg < 0.66 && matches!(parts.foot[0], Foot::Perch | Foot::Climb)
}

/// Metres
struct Size {
    span: f32,
    trunk: f32,
    fat: f32,
    leg: f32,
}

impl Size {
    fn new(f: &Flyer, c: &Coat, level: f32) -> Self {
        let span = f.span * level;
        let trunk = span * f.body;
        Size { span, trunk, fat: trunk * lerp(0.15, 0.30, f.body_round) + trunk * c.fur_length * 0.4, leg: trunk * f.leg * 0.75 }
    }
    fn stand(&self) -> f32 {
        self.leg * 0.86 + self.fat * 0.75
    }
    fn place(&self, x: f32, y: f32, pitch: f32, lift: f32) -> Vec3 {
        let (sin, cos) = pitch.sin_cos();
        vec3(x * cos - y * sin, x * sin + y * cos + lift, 0.0)
    }
}

pub fn build(parts: &Parts, v: &Values, level: f32, world: &World, who: Who, pose: Pose, pen: &mut Pen) {
    let f = Flyer::read(v);
    draw(parts, v, f, level, world, who, pose != Pose::Rest || f.legs < 1.0, pen);
    if pose == Pose::Rest && f.legs >= 1.0 {
        pen.mesh.fit_peck();
    }
    if let Pose::Move(t) = pose {
        pen.mesh.pose(&Limbs { phase: TAU * beats(&f, level) * t, power: 1.0, ..Limbs::STILL });
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(parts: &Parts, v: &Values, f: Flyer, level: f32, world: &World, who: Who, flies: bool, pen: &mut Pen) {
    let c = Coat::read(&v[Flyer::SPECS.len()..]);
    let mut dice = Dice(who.kind);
    let dress = Dress::new(parts, &c, world, &mut dice);
    let bat = f.skin_wing > 0.5;

    // ---- sizes in metres
    let size = Size::new(&f, &c, level);
    let Size { span, trunk, fat, leg } = size;
    let head = trunk * f.head * 0.80;
    let neck = trunk * f.neck;

    // ---- how the body is held
    let pitch = if flies { lerp(0.05, 1.1, f.hover) } else { lerp(0.12, 1.25, parts.stand) };
    let lift = if flies { 0.0 } else { size.stand() };
    let along = |x: f32, y: f32| size.place(x, y, pitch, lift);
    let beat = f.beat.to_radians() * 0.5;
    pen.mesh.joints[0] = Joint { at: along(-trunk * 0.06, -fat * 0.45), gain: 0.045 * span * beat, late: !flies as i32 as f32, ..Joint::default() };
    // the neck: a long one makes an S when the bird stands, and lies straight when it flies
    let chest = along(trunk * 0.40, fat * 0.12);
    let rise = if flies { vec3(1.0, 0.12, 0.0) } else { vec3(0.42, 1.0, 0.0).lerp(vec3(0.9, 0.6, 0.0), (0.45 - f.neck).clamp(0.0, 0.4)) }.normalize();
    let face = chest + rise * (neck + head * 0.75 + fat * 0.35);
    let bow = if flies { 0.0 } else { neck * 0.20 };

    // ---- plumage
    let mut plume = Skin::new(parts.cover[0], dress.back);
    plume.stuff = if c.fur_length > 0.07 && dice.u() < 0.7 { Stuff::Fur } else { dice.pick(parts.cover) };
    plume.mark = dress.mark;
    plume.seed = who.kind as u32;
    plume.size = trunk;
    plume.gloss = c.gloss * 0.6;
    plume.sheen = c.sheen.max(f.metal_sheen);
    plume.sheen_hue = world.hue(c.sheen_hue);
    plume.glow = c.glow * 0.6;
    if dress.has(Marks::Pattern) {
        plume.coat = c.pattern(trunk * 0.35, c.contrast.max(0.4));
    }
    let full = plume.count;
    let body_skin = {
        let mut s = plume;
        s.count = vec2(26.0, 22.0);
        if !dress.has(Marks::Plain) {
            s = s.band(Band { along: Axis::Down, from: lerp(0.85, 0.42, c.belly_width), to: 2.0, soft: 0.10, colour: dress.belly });
        }
        // u: 0 is the tail root, 1 the face
        if dress.has(Marks::Bib) {
            s = s.band(Band { along: Axis::U, from: 0.62, to: 0.85, soft: 0.04, colour: dress.mark });
        }
        if dress.has(Marks::Collar) {
            s = s.band(Band { along: Axis::U, from: 0.80, to: 0.86, soft: 0.012, colour: dress.mark });
        } else if dress.has(Marks::Hood) {
            s = s.band(Band { along: Axis::U, from: 0.80, to: 2.0, soft: 0.03, colour: dress.mark });
        }
        s
    };

    // ---- trunk, neck and back of the head in one loft: x, y, z, wide, up, down
    let row = |p: Vec3, w: f32, u: f32, d: f32| [p.x, p.y, p.z, w, u, d];
    let thin = (head * 0.52).min(fat * 0.8).max(fat * 0.22);
    let (low, half) = (chest.lerp(face, 0.28), chest.lerp(face, 0.66));
    // where the neck meets the head it is nearly as thick as the head: no ball on a tube. Only a long neck is thin.
    let slim = lerp(head * 0.40, thin.min(head * 0.40), ss(0.4, 0.9, f.neck));
    let base = lerp(slim, fat * 0.70, (0.5 - f.neck).clamp(0.0, 0.5) + 0.15);
    let rows = [
        row(along(-trunk * 0.52, 0.0), fat * 0.10, fat * 0.10, fat * 0.10),
        row(along(-trunk * 0.32, fat * 0.10), fat * 0.55, fat * 0.42, fat * 0.50),
        row(along(-trunk * 0.02, fat * 0.10), fat * 0.96, fat * 0.72, fat * 0.95),
        row(along(trunk * 0.22, fat * 0.10), fat * 0.98, fat * 0.72, fat * 1.02),
        row(chest, fat * 0.70, fat * 0.60, fat * 0.72),
        row(low + vec3(bow * 0.9, 0.0, 0.0), base, base, base),
        row(half - vec3(bow * 0.5, 0.0, 0.0), lerp(base, slim, 0.6), lerp(base, slim, 0.6), lerp(base, slim, 0.6)),
        row(face - rise * head * 0.35, head * 0.42, head * 0.44, head * 0.44),
        row(face, head * 0.36, head * 0.38, head * 0.36),
    ];
    pen.skin(body_skin);
    // Low poly: few rings. Far away the body is still there, as a few facets.
    let steps = pen.steps(trunk + neck, 6.0).clamp(4, 16);
    let px = pen.px;
    pen.px = px.min(fat * 0.7);
    // the head is on the neck, so its bone is inside
    pen.bone(Joint { at: chest, role: Role::Neck, ..Joint::default() }, |pen| {
    pen.loft_spine(steps, |s| Vec3::from_slice(&through(&rows, s)[..3]), |s| {
        let r = through(&rows, s);
        Section { wide: r[3].max(0.0), up: r[4].max(0.0), down: r[5].max(0.0) }
    });
    pen.px = px;

    // ---- head
    let nod = if flies { -0.05 } else { 0.05 };
    pen.bone(Joint { at: face, role: Role::Head, ..Joint::default() }, |pen| {
        pen.inside(Affine3A::from_rotation_translation(Quat::from_rotation_z(nod), face), |pen| {
            draw_head(pen, &f, &c, parts, &dress, plume, head, bat, &mut dice);
        });
    });
    });

    // ---- wings
    let pairs = (f.wings / 2.0).ceil().max(1.0) as usize;
    // far away a wing is one sheet, with no hand
    let one_sheet = bat || !pen.shows(span / f.wing_long * 0.10);
    for k in 0..pairs {
        let back = trunk * 0.40 * k as f32 / pairs as f32;
        let root = along(trunk * 0.24 - back, fat * 0.35);
        for side in [-1.0f32, 1.0] {
            if f.wings as usize % 2 == 1 && k == pairs - 1 && side > 0.0 {
                continue;               // an odd wing: the last pair is one wing
            }
            let at = root + vec3(0.0, 0.0, side * fat * 0.62);
            // mirror the right wing to make the left one
            let mirror = Affine3A::from_scale(vec3(1.0, 1.0, side));
            if flies {
                let frame = Quat::from_rotation_z(pitch * 0.35);
                let turn = frame * Quat::from_rotation_x(-side * (0.12 + 0.22 * k as f32));
                let half = (span * 0.5 - fat * 0.62) * (1.0 - 0.18 * k as f32);
                // the pair behind follows the one in front
                let bone = Joint { at, role: Role::Wing, side, gain: beat, late: 0.7 * k as f32, soft: if one_sheet { half } else { 0.0 }, turn: frame, ..Joint::default() };
                pen.bone(bone, |pen| pen.inside(Affine3A::from_rotation_translation(turn, at) * mirror, |pen| {
                    let size = Wing { half, deep: span / f.wing_long };
                    if bat { skin_wing(pen, &f, &c, &dress, size, trunk) } else { feather_wing(pen, &f, &dress, plume, size) }
                }));
            } else if k == 0 {
                pen.inside(Affine3A::from_rotation_translation(Quat::from_rotation_z(pitch), at) * mirror, |pen| folded_wing(pen, &f, &dress, plume, trunk, fat, span, bat));
            }
        }
    }

    // ---- tail
    let kind = if f.tail < 0.05 { Tail::None } else if f.tail_ribbon > 0.0 { Tail::Ribbon } else if bat { Tail::Whip } else if f.tail_fan > 0.7 { Tail::Wheel } else if f.tail_fork > 0.4 { Tail::Fork } else { dice.pick(parts.tail) };
    let root = along(-trunk * 0.44, fat * 0.02);
    let droop = if flies { pitch * 0.5 } else { pitch * 0.9 };
    pen.bone(Joint { at: root, role: Role::Tail, ..Joint::default() }, |pen| {
        let f3 = Affine3A::from_rotation_translation(Quat::from_rotation_z(droop) * Quat::from_rotation_y(PI), root);
        pen.inside(f3, |pen| draw_tail(pen, kind, &f, &c, &dress, plume, trunk, fat, flies));
    });

    // ---- legs
    let mut scales = Skin::new(Stuff::Scutes, dress.bare);
    scales.count = vec2(18.0, 4.0);
    let claw = Skin::new(Stuff::Horn, vec3(0.03, 0.028, 0.025));
    let mut thigh = plume;
    thigh.base = dress.belly.lerp(dress.back, 0.4);
    thigh.count = full * 0.5;
    let foot = if f.webbed > 0.5 { Foot::Web } else if f.talons > 0.6 { Foot::Grab } else { dice.pick(parts.foot) };
    for k in 0..(f.legs / 2.0).ceil() as usize {
        for side in [-1.0f32, 1.0] {
            if f.legs as usize % 2 == 1 && k == (f.legs / 2.0).ceil() as usize - 1 && side > 0.0 {
                continue;
            }
            let x = -trunk * 0.06 + trunk * 0.32 * k as f32;
            let hip = along(x, -fat * 0.45) + vec3(0.0, 0.0, side * fat * 0.45);
            // birds of the trees hop: both feet at once. Others walk; the next pair is a quarter behind.
            let late = if hops(&f, parts, span) { 0.0 } else { (side > 0.0) as i32 as f32 * PI + k as f32 * PI * 0.5 };
            pen.bone(Joint { at: hip, role: if flies { Role::Tucked } else { Role::Leg }, side, late, ..Joint::default() }, |pen| {
                // hip, ankle (it looks like a knee that bends the wrong way), foot
                let (ankle, sole) = if flies {
                    let a = hip + along(-leg * 0.40, -leg * 0.10) - vec3(0.0, lift, 0.0);
                    (a, a + along(-leg * 0.50, -leg * 0.02) - vec3(0.0, lift, 0.0))
                } else {
                    let s = vec3(hip.x + trunk * (0.10 + 0.12 * parts.stand), 0.0, hip.z * 1.1);
                    let m = hip.lerp(s, 0.45);
                    (m - vec3((leg * 0.22).min(trunk * 0.2), 0.0, 0.0), s)
                };
                pen.skin(thigh);
                let thick = (fat * 0.34).min(leg * 0.5 + fat * 0.12);
                pen.loft(3, Vec3::X, |s| hip.lerp(ankle, s), |s| Section::round(lerp(thick, trunk * 0.022, ss(0.0, 1.0, s))));
                pen.skin(scales);
                let shank = trunk * lerp(0.018, 0.03, f.talons);
                pen.loft(2, Vec3::X, |s| ankle.lerp(sole + vec3(0.0, shank, 0.0), s), |s| Section::round(shank * (1.15 - 0.3 * (s * PI).sin())));
                let turn = if flies { Quat::from_rotation_z(-2.4 + pitch) } else { Quat::from_rotation_y(-side * 0.18) };
                let size = trunk * lerp(0.17, 0.21, f.talons) * (0.7 + 0.3 * f.leg.min(1.0));
                pen.inside(Affine3A::from_rotation_translation(turn, sole), |pen| foot.draw(pen, size, 0.25 + 0.75 * f.talons, if flies { 0.8 } else { 0.0 }, scales, claw));
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_head(pen: &mut Pen, f: &Flyer, c: &Coat, parts: &Parts, dress: &Dress, plume: Skin, size: f32, bat: bool, dice: &mut Dice) {
    let r = size * 0.5;
    let mut skin = plume;
    skin.count = vec2(12.0, 14.0);
    if dress.has(Marks::Hood) {
        skin.base = dress.mark;
    }
    if !dress.has(Marks::Hood) && !dress.has(Marks::Plain) {
        skin = skin.band(Band { along: Axis::Down, from: 0.72, to: 2.0, soft: 0.08, colour: dress.belly });
    }
    if dress.has(Marks::Cap) {
        skin = skin.band(Band { along: Axis::Down, from: -1.0, to: 0.24, soft: 0.02, colour: dress.mark });
    }
    if dress.has(Marks::Mask) {
        skin = skin.band(Band { along: Axis::Down, from: 0.34, to: 0.54, soft: 0.025, colour: dress.mark });
    }
    pen.skin(skin);
    // the skull: high at the back, low at the beak
    let owl = parts.eye.contains(&Eye::Owl);
    let deep = if owl { 0.62 } else { 0.85 };
    let rows = [[-r * 0.95, 0.0, r * 0.05], [-r * 0.75, r * 0.06, r * 0.66], [-r * 0.1, r * 0.12, r * 0.92], [r * 0.45, r * 0.06, r * 0.70], [r * deep, -r * 0.02, r * if owl { 0.42 } else { 0.26 }], [r * (deep + 0.12), -r * 0.04, r * 0.05]];
    pen.loft(pen.steps(size, 3.0).clamp(4, 8), Vec3::Y, |s| { let p = through(&rows, s); vec3(p[0], p[1], 0.0) }, |s| {
        let h = through(&rows, s)[2].max(0.0);
        Section { wide: h * if owl { 1.12 } else { 0.86 }, up: h * 0.95, down: h * 0.92 }
    });

    // eyes
    let eye = dice.pick(parts.eye);
    let e = size * f.eye_size * 0.42;
    let mut lid = skin;
    lid.bands = [NO_BAND; 3];
    for side in [-1.0f32, 1.0] {
        let (at, out) = if owl { (vec3(r * 0.62, r * 0.18, side * r * 0.45), 0.35) } else { (vec3(r * 0.34, r * 0.22, side * r * 0.60), 1.25) };
        if eye == Eye::Owl && pen.shows(r * 0.6) {
            // the disc of the face: rings of stiff feathers
            let mut disc = plume;
            disc.stuff = Stuff::Feather;
            disc.base = dress.belly;
            disc.bands = [NO_BAND; 3];
            let disc = disc.band(Band { along: Axis::U, from: 0.86, to: 2.0, soft: 0.05, colour: dress.mark * 0.6 });
            pen.skin(disc);
            pen.inside(Affine3A::from_rotation_translation(Quat::from_rotation_y(-side * out), at - vec3(r * 0.02, r * 0.04, side * r * 0.03)), |pen| {
                pen.sheet(3, 12, true, |u, v| { let (a, b) = (v * TAU).sin_cos(); vec3(r * (0.06 * u - 0.34 * u * u), b * r * 0.74 * u, a * r * 0.58 * u) });
            });
        }
        pen.inside(Affine3A::from_rotation_translation(Quat::from_rotation_y(-side * out), at), |pen| eye.draw(pen, e, dress.iris, lid));
    }

    // beak, or the nose of a bat
    let mut horn = Skin::new(Stuff::Horn, dress.horn);
    horn.gloss = 0.5;
    horn = horn.band(Band { along: Axis::U, from: 0.72, to: 2.0, soft: 0.12, colour: dress.horn * 0.35 });
    let mut bag = Skin::new(Stuff::Skin, dress.bare);
    bag.count = vec2(8.0, 6.0);
    if f.beak > 0.02 {
        let kind = dice.pick(parts.beak);
        let at = vec3(r * (deep - 0.10), -r * 0.04, 0.0);
        pen.inside(Affine3A::from_translation(at), |pen| kind.draw(pen, size * f.beak * 1.15, r * (0.35 + 0.8 * f.beak_width), f.beak_curve, 0.10 * f.song, horn, bag));
    } else if bat {
        pen.skin(lid);
        pen.ball(vec3(r * 0.85, -r * 0.12, 0.0), vec3(r * 0.38, r * 0.28, r * 0.30));
        let mut ear = bag;
        ear.stuff = Stuff::Membrane;
        ear.base = dress.back.lerp(vec3(0.5, 0.25, 0.2), 0.5);
        pen.skin(ear);
        let long = size * lerp(0.6, 1.5, dice.u());
        for side in [-1.0f32, 1.0] {
            pen.inside(Affine3A::from_rotation_translation(Quat::from_rotation_x(side * 0.45), vec3(-r * 0.15, r * 0.62, side * r * 0.45)), |pen| {
                pen.sheet(8, 6, false, |u, v| { let (y, w) = (v * 2.0 - 1.0, (u * PI).sin().max(0.0).powf(0.6) * (1.1 - 0.5 * u)); vec3(-r * 0.35 * y * y * w - 0.12 * long * u * u, long * u, side * r * 0.42 * y * w) });
            });
        }
    }
    if f.crest > 0.0 && !bat {
        let mut p = plume;
        p.stuff = Stuff::Feather;
        p.base = if dress.has(Marks::Cap) || dress.has(Marks::Hood) || dice.u() < 0.5 { dress.mark } else { dress.back };
        let mut red = Skin::new(Stuff::Skin, if dice.u() < 0.6 { vec3(0.6, 0.04, 0.03) } else { dress.bare });
        red.count = vec2(20.0, 20.0);
        let kind = dice.pick(parts.crest);
        pen.inside(Affine3A::from_translation(vec3(-r * 0.05, r * 0.86, 0.0)), |pen| kind.draw(pen, size * (0.4 + 0.9 * f.crest), p, red, dice));
    }
    let _ = c;
}

/// One wing in its own space: the root at the origin, the tip along +z, forward is +x
struct Wing {
    half: f32,
    /// Mean depth
    deep: f32,
}

impl Wing {
    /// Shoulder, elbow, wrist, tip of the bones
    fn bones(&self, sweep: f32) -> [Vec3; 4] {
        let (h, s) = (self.half, sweep.to_radians());
        let hand = h * 0.52;
        [Vec3::ZERO, vec3(-0.10 * h, 0.02 * h, 0.24 * h), vec3(0.06 * h, 0.03 * h, 0.48 * h),
         vec3(0.06 * h - hand * s.sin(), 0.02 * h, 0.48 * h + hand * s.cos())]
    }
}

fn feather_wing(pen: &mut Pen, f: &Flyer, dress: &Dress, plume: Skin, w: Wing) {
    let [a, b, c, tip] = w.bones(f.sweep);
    let dark = if dress.has(Marks::Pied) { dress.mark } else { dress.back * 0.55 };
    let mut quill = plume;
    quill.stuff = Stuff::Feather;
    quill.coat.amount *= 0.5;
    quill.base = dress.back * 0.8;
    quill = quill.band(Band { along: Axis::U, from: 0.75, to: 2.0, soft: 0.08, colour: dark });
    // the front half: a thick sheet of small feathers from the front edge back
    let mut cover = plume;
    cover.count = vec2(20.0, 9.0);
    if dress.has(Marks::WingBar) {
        quill = quill.band(Band { along: Axis::U, from: 0.30, to: 0.48, soft: 0.03, colour: dress.mark });
    }
    let edge_line = [[a.x + w.deep * 0.12, a.y, a.z], [b.x + w.deep * 0.18, b.y, b.z], [c.x + w.deep * 0.04, c.y, c.z], [lerp(c.x, tip.x, 0.55), c.y, lerp(c.z, tip.z, 0.55)], [tip.x, tip.y, tip.z]];
    let front = |s: f32| Vec3::from_array(through(&edge_line, s));
    let depth = |s: f32| w.deep * lerp(1.12, 0.55, ss(0.2, 1.0, s));

    // the outline: a sharp wing keeps its depth nearly to the tip, a round one narrows early
    let end = lerp(2.5, 7.0, 1.0 - f.tip_round);
    let chord = move |s: f32| depth(s) * 1.05 * (1.0 - s.powf(end)).max(0.0).sqrt();
    if !pen.shows(w.deep * 0.10) {
        // far away: the whole wing is one sheet
        pen.skin(cover);
        pen.sheet(4, 1, false, |u, v| front(u) - Vec3::X * chord(u) * v);
        return;
    }
    // the coverts: a thick front half
    pen.skin(cover);
    let near = pen.shows(w.deep * 0.4);
    let (nu, nv) = if near { (8, 3) } else { (5, 2) };
    let cover_sheet = |pen: &mut Pen, y: f32| {
        pen.sheet(nu, nv, false, |u, v| {
            let d = chord(u) * 0.50;
            let thick = w.deep * 0.09 * (1.0 - u * 0.8);
            front(u * 0.98) + vec3(-d * v, y * thick * ((1.0 - v) * v * 4.0).max(0.0).sqrt() + 0.15 * thick * y, 0.0)
        });
    };
    cover_sheet(pen, 1.0);
    let mut under = cover;
    under.base = dress.belly * 0.9;
    under.bands = [NO_BAND; 3];
    pen.skin(under);
    cover_sheet(pen, -0.5);

    // The flight feathers: one sheet behind the coverts, not one card for each. The arm part is on the wing bone,
    // the hand part on the hand bone; they overlap a little at the wrist, so no gap opens when the hand bends.
    pen.skin(quill);
    let flight = |u: f32, v: f32| front(u) - Vec3::X * chord(u) * lerp(0.22, 1.0, v) - Vec3::Y * w.deep * 0.03 * v * v;
    pen.sheet(nu / 2, 1, false, |u, v| flight(u * 0.5, v));
    let slots = if near { f.tip_slots as usize } else { 0 };
    pen.bone(Joint { at: c, role: Role::Hand, ..Joint::default() }, |pen| {
        pen.sheet(nu / 2 + 1, 1, false, |u, v| flight(lerp(0.46, 1.0, u), v));
        // the fingers of a soaring wing: the last feathers stand apart at the tip
        let out = (tip - c).normalize();
        for i in 0..slots {
            let k = 1.0 - (i as f32 + 0.5) / 10.0;
            let dir = (-Vec3::X).slerp(out, k.powf(0.8) * 0.97).normalize();
            let at = c.lerp(tip, 0.42 * k);
            let len = (c.distance(tip) - at.distance(c) * 0.9) * 1.08;
            let turn = Quat::from_rotation_y((-dir.z).atan2(dir.x));
            pen.inside(Affine3A::from_rotation_translation(turn, at), |pen| feather(pen, len, w.deep * 0.16, -0.03 * k, 0.6, -0.05 * k));
        }
    });
}

/// A hand with long fingers and skin between them, as a bat has, or one finger, as a flying reptile has
fn skin_wing(pen: &mut Pen, f: &Flyer, c: &Coat, dress: &Dress, w: Wing, trunk: f32) {
    let [a, b, wrist, tip] = w.bones(f.sweep.max(0.0) + 8.0);
    let fingers = (f.fingers as usize).clamp(1, 5);
    let mut film = Skin::new(Stuff::Membrane, dress.back.lerp(dress.bare, 0.25) * 0.45);
    film.mark = dress.mark;
    film.coat = c.pattern(trunk, 0.5 * c.contrast);
    film.glow = c.glow * 0.5;
    let bone = { let mut s = Skin::new(Stuff::Skin, dress.back.lerp(dress.bare, 0.4) * 0.8); s.count = vec2(12.0, 5.0); s };
    // the rays: they start at a joint and end at the back edge
    let mut rays = vec![(a, vec3(-trunk * 0.62, 0.0, -trunk * 0.03)), (b, vec3(-w.deep * 0.95, 0.0, b.z * 0.9))];
    for i in 0..fingers {
        let k = (i + 1) as f32 / fingers as f32;
        let back = vec3(wrist.x - w.deep * 1.05, 0.0, wrist.z);
        let dir = (back - wrist).normalize().slerp((tip - wrist).normalize(), k.powf(0.85));
        rays.push((wrist, wrist + dir * lerp(w.deep * 1.0, wrist.distance(tip), k * k)));
    }
    pen.skin(film);
    let (nu, nv) = if pen.shows(w.deep * 0.3) { (4, 4) } else { (1, 1) };
    for r in rays.windows(2) {
        let ((a0, a1), (b0, b1)) = (r[0], r[1]);
        pen.sheet(nu, nv, false, |u, v| {
            // the edge hangs in a curve between two rays, and the skin has a small belly
            let bay = 1.0 - 0.45 * u * (1.0 - u) * v;
            let hang = -0.05 * w.deep * (u * (1.0 - u) * 4.0) * v;
            a0.lerp(b0, u).lerp(a1.lerp(b1, u), v * bay) + vec3(0.0, hang, 0.0)
        });
    }
    pen.skin(bone);
    let r = trunk * 0.045;
    [(a, b, r, r * 0.7), (b, wrist, r * 0.7, r * 0.55)].iter().for_each(|x| pen.stick(x.0, x.1, x.2, x.3));
    rays[2..].iter().for_each(|x| pen.stick(x.0, x.1, r * 0.35, r * 0.10));
    pen.stick(wrist, wrist + vec3(w.deep * 0.18, w.deep * 0.04, 0.0), r * 0.4, r * 0.05);      // the thumb
}

#[allow(clippy::too_many_arguments)]
fn folded_wing(pen: &mut Pen, f: &Flyer, dress: &Dress, plume: Skin, trunk: f32, fat: f32, span: f32, bat: bool) {
    // the shell of the closed wing lies on the side of the body: x runs back
    let long = (trunk * 0.80).max(span * 0.20).min(trunk * 1.2);
    let mut s = plume;
    s.count = vec2(12.0, 14.0);
    if bat {
        s = Skin::new(Stuff::Membrane, dress.back * 0.6);
    }
    if dress.has(Marks::WingBar) {
        s = s.band(Band { along: Axis::U, from: 0.42, to: 0.52, soft: 0.02, colour: dress.mark });
    }
    pen.skin(s);
    let lie = |s: f32| vec3(trunk * 0.12 - long * s, fat * (0.02 - 0.10 * s), fat * (0.36 * (s * 2.4).sin() - 0.10 * s));
    pen.loft(6, Vec3::Y, lie, |s| {
        let k = (s * 1.02 + 0.03).min(1.0);
        let r = (k * PI).sin().max(0.0).powf(0.55) * (1.0 - 0.45 * k);
        Section { wide: fat * 0.20 * r, up: fat * 0.55 * r, down: fat * 0.80 * r }
    });
    let mut quill = plume;
    quill.stuff = if bat { Stuff::Membrane } else { Stuff::Feather };
    quill.base = if dress.has(Marks::Pied) { dress.mark } else { dress.back * 0.55 };
    pen.skin(quill);
    // the long hand feathers stick out behind: far in fast flyers
    let out = (span * 0.5 * (0.35 + 0.02 * f.wing_long)).min(trunk * 1.3);
    // one card for all of them: closed, they lie on each other
    let at = lie(0.45) + vec3(0.0, fat * 0.01, fat * 0.05);
    let turn = Quat::from_rotation_y(PI + 0.10) * Quat::from_rotation_z(0.05) * Quat::from_rotation_x(1.25);
    pen.inside(Affine3A::from_rotation_translation(turn, at), |pen| feather(pen, out, fat * 0.55, 0.0, 0.5, 0.0));
}

#[allow(clippy::too_many_arguments)]
fn draw_tail(pen: &mut Pen, kind: Tail, f: &Flyer, c: &Coat, dress: &Dress, plume: Skin, trunk: f32, fat: f32, flies: bool) {
    let long = trunk * f.tail;
    if kind == Tail::None || !pen.shows(long) {
        return;
    }
    let mut quill = plume;
    quill.stuff = Stuff::Feather;
    quill.base = dress.back * 0.8;
    if dress.has(Marks::TailBand) || dress.has(Marks::Pied) || c.ring_tail > 0.5 {
        quill = quill.band(Band { along: Axis::U, from: 0.70, to: 0.90, soft: 0.03, colour: dress.mark });
    }
    if c.eye_spot > 0.3 {
        quill = quill.band(Band { along: Axis::U, from: 0.80, to: 0.93, soft: 0.02, colour: vec3(0.02, 0.12, 0.45) });
    }
    if kind == Tail::Whip {
        let mut s = Skin::new(Stuff::Skin, dress.back * 0.7);
        s.count = vec2(30.0, 4.0);
        pen.skin(s);
        pen.loft(6, Vec3::Y, |s| vec3(long * s, long * 0.12 * (s * 3.0).sin(), 0.0), |s| {
            let leaf = edge(s, 0.93, 0.06) * trunk * 0.09;
            Section { wide: fat * 0.14 * (1.0 - s) + leaf, up: fat * 0.12 * (1.0 - s) + 0.001 * trunk, down: fat * 0.12 * (1.0 - s) + 0.001 * trunk }
        });
        return;
    }
    pen.skin(quill);
    // half of the opening angle
    let open = match kind { Tail::Wheel => if flies { 0.7 } else { 1.45 }, Tail::Fork => 0.25, _ => 0.18 + 0.5 * f.tail_fan } * if flies { 1.5 } else { 1.0 };
    let len = |x: f32| {
        let out = x.abs();
        long * match kind {
            Tail::Wedge => 1.0 - 0.5 * out,
            Tail::Fork => 0.45 + 0.55 * out * out,
            Tail::Square => 0.95,
            Tail::Wire | Tail::Ribbon => 0.35,
            _ => 1.0 - 0.15 * out * out,
        }
    };
    // One fan, not a card for each feather: x from -1 to 1 across it. Its outline is the shape of the tail.
    let tilt = if kind == Tail::Wheel && !flies { Quat::from_rotation_z(1.25) } else { Quat::IDENTITY };
    let across = if pen.shows(long * 0.3) { 8 } else { 4 };
    pen.sheet(3, across, false, |u, v| {
        let x = v * 2.0 - 1.0;
        let l = len(x);
        tilt * (vec3(0.0, fat * 0.03 * (1.0 - x.abs()), fat * 0.25 * x) + Quat::from_rotation_y(-open * x) * vec3(l * u, -0.03 * l * u * u, 0.0))
    });
    if matches!(kind, Tail::Wire | Tail::Ribbon) {
        for x in [-1.0f32, 1.0] {
            let wide = if kind == Tail::Wire { fat * 0.05 } else { fat * 0.28 };
            let nu = if pen.shows(long * 0.08) { 12 } else { 3 };
            pen.sheet(nu, 1, false, |u, v| {
                let flag = if kind == Tail::Wire { 1.0 + 6.0 * edge(u, 0.93, 0.06) } else { 1.0 - 0.6 * u };
                vec3(long * u, -0.18 * long * u * u + 0.03 * long * (u * 9.0).sin() * u, x * (fat * 0.1 + 0.10 * long * u) + (v - 0.5) * wide * flag)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::catalogue::library::Library;
    use crate::form::{pen::Pen, Pose, World};

    /// Every mesh of a flyer at the three steps of detail (crates/stage/src/scene/land/flock.rs), flying and
    /// standing: places and normals finite, normals of unit length. A bad normal can light a far pixel NaN or far
    /// past white, and the glow spreads it into a flash. (Triangles with no area, at the ends of lofts, are no
    /// fault: they cover no pixel.)
    #[test]
    fn meshes_are_clean() {
        let l = Library::load();
        let world = World::new(1);
        let mut bad = vec![];
        for i in l.items.iter().filter(|i| i.recipe().make.formula() == "FLYER").step_by(5) {
            for me in [1, 5] {
                let reach = i.recipe().make.reach(&i.values(&world, me), i.level());
                for detail in [0.016, 0.06, 0.25] {
                    for pose in [Pose::Open, Pose::Rest, Pose::Move(0.3)] {
                        let mut pen = Pen::new(detail * reach);
                        i.build(&world, me, pose, &mut pen);
                        let m = &pen.mesh;
                        let n = m.vertices.iter().filter(|v| !v.normal.is_finite() || (v.normal.length() - 1.0).abs() > 0.01 || !v.at.is_finite() || !v.rest.is_finite()).count();
                        if n > 0 || m.indices.is_empty() {
                            bad.push(format!("{} me {me} detail {detail} {pose:?}: {n} bad points of {}", i.name, m.vertices.len()));
                        }
                    }
                }
            }
        }
        bad.iter().take(30).for_each(|b| eprintln!("{b}"));
        assert!(bad.is_empty(), "{} bad meshes", bad.len());
    }
}
