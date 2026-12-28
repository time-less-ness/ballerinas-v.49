//! The light that is not a point: the disc of the galaxy and the clouds. A small picture of its own, then behind all.
//!
//! A ray has only about 25 steps in a cloud, and the gas has much smaller detail. So each frame takes other places on the
//! rays, and the picture is the mean of many frames: each one moves the old picture to where its gas is now, and mixes
//! itself in. For this there are two pictures that take turns, because a picture cannot read itself.

use super::*;
use ballerinas_core::galaxy::Galaxy;
use ballerinas_core::space::disc;
use ballerinas_core::form::tools::oklch;
use ballerinas_core::space::disc::{Mist, MIST};
use ballerinas_core::space::gas::{Form, BONES, CORE_SOFT, SUNS, THREADS};
use ballerinas_core::space::sight::{Look, Sight, MOST};
use godot::classes::image::Format;
use godot::classes::sub_viewport::{ClearMode, UpdateMode};
use godot::classes::{ColorRect, Image, ImageTexture, ImageTexture3D, RenderingServer, SubViewport};

/// The picture has at most so many lines
const LINES: f32 = 400.0;
/// ... and not fewer than so many, when the graphics card is slow
const FEWEST: f32 = 220.0;
/// Milliseconds of the graphics card for the gas in a frame (README section 8)
const BUDGET: f64 = 5.0;
const ARMS: usize = 1024;
/// PROTOTYPE: nebulae, shells, sheets and threads from voxels. The same numbers are in space_glow.gdshader: pixels of a block, and blocks.
const BLOCK: i32 = 64 * 8;
/// Pixels of the texture with the picture of each cloud
const PARTS: i32 = 2048;
/// There is one for each cloud that can be in the picture.
const BLOCKS: (i32, i32) = (8, MOST as i32 / 8);
/// So many frames are in the mean when the eye moves, and when it is still
const MOVING: u32 = 10;
const STILL: u32 = 64;

pub struct Glow {
    /// They take turns
    pages: [Page; 2],
    now: usize,
    back: Gd<ShaderMaterial>,
    /// The eye of the frame before; None: there is no old picture
    old: Option<Old>,
    /// Frames in the mean, and all frames
    frames: u32,
    count: u32,
    sight: Sight,
    /// Lines of the picture now: fewer when the gas takes more than `BUDGET`. Measured: its mean time.
    lines: f32,
    measured: f64,
    since: f64,
    /// PROTOTYPE: nebulae, shells, sheets, threads (and jets, with no voxels) in the new way, and no mean of many frames
    voxels: Option<Voxels>,
    /// Always all lines: for pictures, which must be the same on all computers
    pub full: bool,
}

struct Page {
    view: Gd<SubViewport>,
    rect: Gd<ColorRect>,
    look: Gd<ShaderMaterial>,
}

struct Voxels {
    page: Page,
    /// The picture of each cloud by itself, and what draws their rectangles
    parts: Page,
    quads: Gd<Node2D>,
    /// The cloud of each block, and the frame when it was last in the picture
    blocks: Vec<(u64, u32)>,
    /// All clouds that must have a block have one
    done: bool,
}

struct Old {
    eye: Spot,
    gaze: Gaze,
    slope: Vector2,
    /// How much of all clouds was there
    there: f64,
}

fn page<T: Inherits<Node>>(root: &mut Gd<T>, look: Gd<ShaderMaterial>) -> Page {
    let mut view = SubViewport::new_alloc();
    view.set_disable_3d(true);
    view.set_use_hdr_2d(true);
    // the fourth number of a pixel is the dust, for the stars
    view.set_transparent_background(true);
    // the one that rests draws nothing and keeps its picture
    view.set_clear_mode(ClearMode::NEVER);
    let mut rect = ColorRect::new_alloc();
    rect.set_material(&look);
    view.add_child(&rect);
    root.upcast_mut::<Node>().add_child(&view);
    RenderingServer::singleton().viewport_set_measure_render_time(view.get_viewport_rid(), true);
    Page { view, rect, look }
}

/// The rectangle of the screen (x and y from -1 to 1, y down) round an ellipsoid; None: it is not in the picture.
/// `c`: its middle, `axes`: its half axes; both: to the right, down, ahead. `slope`: of the corner of the window.
fn frame(c: DVec3, axes: [DVec3; 3], slope: (f64, f64)) -> Option<[f64; 4]> {
    // the outline of a quadric: the ends of x / z on it are the roots of a square equation
    let m = |a: usize, b: usize| axes.iter().map(|v| v[a] * v[b]).sum::<f64>() - c[a] * c[b];
    let zz = m(2, 2);
    if zz >= 0.0 {
        // the eye is beside it or in it: all of the screen
        return Some([-1.0, -1.0, 1.0, 1.0]);
    }
    if c.z <= 0.0 {
        return None;
    }
    let ends = |a: usize, s: f64| {
        let (h, w) = (m(a, 2) / zz, (m(a, 2).powi(2) - zz * m(a, a)).max(0.0).sqrt() / -zz);
        (((h - w) / s).max(-1.0), ((h + w) / s).min(1.0))
    };
    let ((x0, x1), (y0, y1)) = (ends(0, slope.0), ends(1, slope.1));
    (x0 < x1 && y0 < y1).then_some([x0, y0, x1, y1])
}

/// Places for rectangles in a square, in rows, the highest first. None: they do not fit.
fn pack(sizes: &[(i32, i32)], side: i32) -> Option<Vec<(i32, i32)>> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|k| (-sizes[*k].1, *k));
    let (mut at, mut x, mut y, mut row) = (vec![(0, 0); sizes.len()], 0, 0, 0);
    for k in order {
        let (w, h) = sizes[k];
        if x + w > side {
            (x, y, row) = (0, y + row, 0);
        }
        if w > side || y + h > side {
            return None;
        }
        at[k] = (x, y);
        x += w;
        row = row.max(h);
    }
    Some(at)
}

impl Glow {
    pub fn new(root: &mut Gd<Node3D>, g: &Galaxy, voxels: bool) -> Result<Self, String> {
        let mut look = material("space_glow")?;
        let (arms, mist) = rayon::join(|| disc::picture(g, ARMS), Mist::get);
        let arms = Image::create_from_data(ARMS as i32, ARMS as i32, false, Format::RGBA8, &PackedByteArray::from(arms.as_slice())).ok_or("no picture of the arms")?;
        look.set_shader_parameter("arms", &ImageTexture::create_from_image(&arms).to_variant());
        let slices: Array<Gd<Image>> = mist.bytes().chunks(2 * MIST * MIST)
            .filter_map(|s| Image::create_from_data(MIST as i32, MIST as i32, false, Format::RG8, &PackedByteArray::from(s))).collect();
        let mut solid = ImageTexture3D::new_gd();
        solid.create(Format::RG8, MIST as i32, MIST as i32, MIST as i32, false, &slices);
        look.set_shader_parameter("mist", &solid.to_variant());
        // a galaxy drawn from a picture: its colours
        if let Some(m) = g.map() {
            let tint = Image::create_from_data(m.side as i32, m.side as i32, false, Format::RGB8, &PackedByteArray::from(m.tint.as_slice())).ok_or("no picture of the map")?;
            look.set_shader_parameter("map_tint", &ImageTexture::create_from_image(&tint).to_variant());
            look.set_shader_parameter("drawn", &1f32.to_variant());
        }
        let voxels = voxels.then(|| {
            let mut page = page(root, look.duplicate_resource());
            page.view.set_size(Vector2i::new(BLOCK * BLOCKS.0, BLOCK * BLOCKS.1));
            page.view.set_update_mode(UpdateMode::ALWAYS);
            page.rect.set_size(Vector2::new(BLOCK as f32, BLOCK as f32));
            page.rect.set_visible(false);
            look.set_shader_parameter("voxels", &page.view.get_texture().to_variant());
            // it is a child of the block picture only to be drawn before the pages
            let mut parts = self::page(&mut page.view, look.duplicate_resource());
            parts.view.set_size(Vector2i::new(PARTS, PARTS));
            parts.view.set_update_mode(UpdateMode::ALWAYS);
            parts.rect.set_visible(false);
            parts.look.set_shader_parameter("bake", &(-2).to_variant());
            let mut quads = Node2D::new_alloc();
            quads.set_material(&parts.look);
            parts.view.add_child(&quads);
            look.set_shader_parameter("part_picture", &parts.view.get_texture().to_variant());
            look.set_shader_parameter("by_parts", &1.to_variant());
            Voxels { page, parts, quads, blocks: vec![], done: false }
        });
        let mut pages = [page(root, look.duplicate_resource()), page(root, look)];
        for k in 0..2 {
            let other = pages[1 - k].view.get_texture().to_variant();
            pages[k].look.set_shader_parameter("before_", &other);
        }
        let back = material("space_back")?;
        put(root, &square(), &back, -100);
        Ok(Glow { pages, now: 0, back, old: None, frames: 0, count: 0, sight: Sight::default(), lines: LINES, measured: 0.0, since: 0.0, voxels, full: false })
    }
    /// Its picture in this frame: the light, and the dust
    pub fn picture(&self) -> Variant {
        self.pages[self.now].view.get_texture().to_variant()
    }
    /// Lines of its picture now
    pub fn lines(&self) -> f32 {
        self.lines
    }
    /// The picture is the mean of enough frames
    pub fn calm(&self) -> bool {
        self.frames >= STILL && self.voxels.as_ref().is_none_or(|v| v.done)
    }
    /// Milliseconds of the graphics card in a frame. The time comes some frames later, and then it is not known which of
    /// the two it was; the one that rests takes nearly none.
    pub fn cost(&self) -> f64 {
        let rs = RenderingServer::singleton();
        self.pages.iter().chain(self.voxels.iter().map(|v| &v.parts)).map(|p| rs.viewport_get_measured_render_time_gpu(p.view.get_viewport_rid())).sum()
    }
    pub fn run(&mut self, on: bool) {
        self.old = self.old.take().filter(|_| on);
        self.pages.iter_mut().chain(self.voxels.iter_mut().map(|v| &mut v.parts)).for_each(|p| p.view.set_update_mode(if on { UpdateMode::ALWAYS } else { UpdateMode::DISABLED }));
    }

    /// The eye moved or turned since the frame before
    fn flies(&self, eye: &Spot, gaze: &Gaze) -> bool {
        self.old.as_ref().is_some_and(|o| eye.minus(&o.eye).length() > 1e-6 * gaze.far || o.gaze.back().dot(gaze.back()) < 1.0 - 1e-12)
    }

    /// Fewer lines when the gas is slow on this graphics card, more when it is fast. Slowly, and in steps of 8 lines, or
    /// the picture changes all the time.
    fn adapt(&mut self, dt: f64) {
        if self.full {
            self.lines = LINES;
            return;
        }
        let t = self.cost();
        if t <= 0.0 {
            return;
        }
        self.measured += (t - self.measured) * (1.0 - (-4.0 * dt).exp());
        self.since += dt;
        if self.since < 0.25 {
            return;
        }
        self.since = 0.0;
        // the time goes as the number of pixels: as the square of the lines
        let want = (self.lines * (BUDGET / self.measured.max(0.1)).sqrt() as f32).clamp(FEWEST, LINES);
        let step = (want - self.lines).clamp(-0.2 * self.lines, 0.08 * self.lines);
        if (want - self.lines).abs() > 0.06 * self.lines {
            self.lines = ((self.lines + step) / 8.0).round() * 8.0;
        }
    }
    pub fn update(&mut self, eye: &Spot, target: &Spot, gaze: &Gaze, size: (f32, f32), glare: f64, stars: &super::stars::Stars, dt: f64) {
        self.adapt(dt);
        let k = (self.lines / size.1).min(1.0);
        let (w, h) = (((size.0 * k) as i32).max(8), ((size.1 * k) as i32).max(8));
        // the other picture is the old one now, and can have another size
        self.pages[self.now].rect.set_visible(false);
        self.now = 1 - self.now;
        let page = &mut self.pages[self.now];
        page.rect.set_visible(true);
        if page.view.get_size() != Vector2i::new(w, h) {
            page.view.set_size(Vector2i::new(w, h));
            page.rect.set_size(Vector2::new(w as f32, h as f32));
        }
        let mut look = page.look.clone();
        let mut part_look = self.voxels.as_ref().map(|v| v.parts.look.clone());
        let picture = self.picture();
        self.back.set_shader_parameter("glow", &picture);
        let galaxy = |v: DVec3| Vector3::new(v.x as f32, v.y as f32, v.z as f32);
        let slope = crate::camera::pixel(1.0, size.1) * size.1 / 2.0;
        let dark = 1.0 - 0.985 * glare;
        // inside the disc its light comes from all sides: less of it, or the stars have no black behind them
        let inside = eye.ly();
        let deep = (1.0 - smooth(300.0, 6000.0, inside.z.abs())) * (1.0 - smooth(40_000.0, 60_000.0, inside.length()));
        let core = 1.0 - smooth(800.0, 6000.0, inside.length());
        let power = 1.7 * (1.0 - 0.95 * deep) * (1.0 - 0.97 * core) * dark;
        let wide = Vector2::new(slope * size.0 / size.1, slope);
        let mut set = |k: &str, v: Variant| {
            look.set_shader_parameter(k, &v);
            if let Some(l) = &mut part_look {
                l.set_shader_parameter(k, &v);
            }
        };
        set("screen", Vector2::new(w as f32, h as f32).to_variant());
        set("eye", galaxy(inside / 1000.0).to_variant());
        set("right", galaxy(gaze.right()).to_variant());
        set("up", galaxy(gaze.up()).to_variant());
        set("back", galaxy(gaze.back()).to_variant());
        set("slope", wide.to_variant());
        set("power", (power as f32).to_variant());
        set("view", ((gaze.far / LIGHT_YEAR / 1000.0) as f32).to_variant());

        // how much of each cloud shows: crates/core/src/space/sight.rs
        let corner = (slope as f64 * ((size.0 / size.1) as f64).hypot(1.0)).atan();
        let see = Look { eye: *eye, target: *target, far: gaze.far, ahead: -gaze.back(), corner };
        let still = !self.flies(eye, gaze) && self.old.as_ref().is_some_and(|o| o.slope == wide);
        self.sight.update(stars.clouds().chain(stars.core_clouds()), &see, if self.full && still { 1e3 } else { dt });
        let all = self.sight.all(eye);
        let there = all.iter().map(|a| a.0).sum::<f64>();

        // the old picture
        let still = still && self.old.as_ref().is_some_and(|o| (o.there - there).abs() < 1e-6);
        let shift = self.old.as_ref().map(|o| eye.minus(&o.eye) / gaze.far);
        // a jump: nothing of it is in its place
        if self.old.as_ref().is_none_or(|o| shift.unwrap().length() > 0.5 || o.gaze.back().dot(gaze.back()) < 0.9) {
            self.frames = 0;
        }
        if !still {
            // for a picture nothing may be left of a frame that had other clouds
            self.frames = if self.full && !self.flies(eye, gaze) { 0 } else { self.frames.min(MOVING - 1) };
        }
        self.frames = (self.frames + 1).min(STILL);
        self.count = (self.count + 1) % 4096;
        if let (Some(o), Some(shift)) = (&self.old, shift) {
            set("before_right", galaxy(o.gaze.right()).to_variant());
            set("before_up", galaxy(o.gaze.up()).to_variant());
            set("before_back", galaxy(o.gaze.back()).to_variant());
            set("before_slope", o.slope.to_variant());
            set("moved", galaxy(shift).to_variant());
        }
        set("fresh", (if self.voxels.is_some() { 1.0 } else { 1.0 / self.frames as f32 }).to_variant());
        // steps of the golden ratio (and of its kin for two numbers) fill a line evenly, however many frames there are
        let lot = |step: f64| (self.count as f64 * step).fract() as f32;
        set("lots", if self.voxels.is_some() { Vector4::new(0.0, 0.5, 0.5, 0.5) } else { Vector4::new(lot(0.618034), lot(0.754878), lot(0.569840), lot(0.414214)) }.to_variant());

        // PROTOTYPE: one block of voxels in a frame. A cloud uses its block from the next frame on.
        let mut block_of = vec![0f32; all.len()];
        let mut bake = None;
        if let Some(v) = &mut self.voxels {
            v.page.rect.set_visible(false);
            v.done = true;
            // these are made of exact forms: they need no block, only the new way to draw them
            for (k, _) in all.iter().enumerate().filter(|(_, (_, c))| matches!(c.form, Form::Jet(_) | Form::Wake(_) | Form::Disc(_) | Form::Core)) {
                block_of[k] = 1.0;
            }
            for (k, (_, c)) in all.iter().enumerate().filter(|(_, (_, c))| matches!(c.form, Form::Nebula(_) | Form::Shell(_) | Form::Sheet(_) | Form::Thread(_))) {
                if let Some(n) = v.blocks.iter().position(|b| b.0 == c.seed) {
                    v.blocks[n].1 = self.count;
                    block_of[k] = n as f32 + 1.0;
                } else {
                    v.done = false;
                    bake = Some((k, c.seed));       // the last one: the nearest
                }
            }
            if let Some((_, seed)) = bake {
                let n = if v.blocks.len() < (BLOCKS.0 * BLOCKS.1) as usize {
                    v.blocks.push((seed, self.count));
                    Some(v.blocks.len() - 1)
                } else {
                    // the block that rests longest; none if all are in the picture
                    let now = self.count;
                    let age = |b: &(u64, u32)| (now + 4096 - b.1) % 4096;
                    let n = (0..v.blocks.len()).max_by_key(|n| age(&v.blocks[*n])).filter(|n| age(&v.blocks[*n]) > 0);
                    if let Some(n) = n {
                        v.blocks[n] = (seed, now);
                    }
                    n
                };
                if let Some(n) = n {
                    let n = n as i32;
                    v.page.rect.set_position(Vector2::new((n % BLOCKS.0 * BLOCK) as f32, (n / BLOCKS.0 * BLOCK) as f32));
                    v.page.rect.set_visible(true);
                } else {
                    bake = None;
                }
            }
        }
        self.old = Some(Old { eye: *eye, gaze: *gaze, slope: wide, there });
        const NAMES: [&str; 19] = ["at", "x", "y", "z", "limit", "half", "star", "noise", "near", "mid", "far", "a", "b", "c", "tide", "long", "fine", "d", "e"];
        let mut lists: [PackedVector4Array; 19] = Default::default();
        let mut bones = PackedVector4Array::new();
        let mut suns = PackedVector4Array::new();
        for (k, (there, c)) in all.iter().enumerate() {
            let d = c.spot.minus(eye) / c.radius;
            // `own`: what more there is in w of limit, half and star
            let (form, own, w, a, b, e) = match &c.form {
                Form::Nebula(f) => (0.0, [f.fade, f.squash, f.comb], [f.gain, f.knots / 80.0, (f.stars_inside > 0.5) as i32 as f32], [f.warp, f.fold, f.rough, f.grain],
                    [f.cavity, 2.0 * f.hole * c.half.y, f.skin, f.filament], [f.pillars, f.pillar_length, f.dust, f.dark_lane]),
                Form::Shell(f) => (1.0, [0.0, f.oval, 0.0], [f.knots, f.wind_power, f.dust], [f.bipolar, f.waist, f.waist_width, f.rough],
                    [f.thick, f.shells, f.shell_gap, f.spiral], [f.filament, f.net, f.broken_side, f.inner_glow]),
                Form::Core => (2.0, [0.0; 3], [0.0; 3], [0.0; 4], [0.0; 4], [0.0; 4]),
                Form::Jet(f) => (3.0, [0.0; 3], [f.far_jet, f.sheath, 0.0], [f.base, f.open, f.collimate, f.wobble],
                    [f.turns, f.knots, f.knot_gap, f.knot_size], [f.knot_gain, f.bend, f.head_size, f.head_glow]),
                Form::Sheet(f) => (4.0, [0.0; 3], [f.layers, f.layer_gap, f.dust], [f.thin, f.fold, f.folds, f.curve],
                    [f.wave_high, f.waves, f.rolls, f.roll_size], [f.comb, f.teeth, f.torn, f.soft]),
                Form::Thread(f) => (5.0, [f.cross_angle.to_radians(), f.branch, 0.0], [f.short_side, f.kinks, f.dust], [f.threads.min(THREADS as f32), f.thin, f.gap, f.uneven],
                    [f.bend, f.arch, f.twist, f.fan], [f.bead, f.beads, f.fade, f.cross]),
                Form::Wake(f) => (6.0, [0.0; 3], [f.bows, f.street, 0.0], [f.body, f.stand_off, f.bow_thick, f.bow_gain],
                    [f.length, f.open, f.sway, f.turns], [f.knots, f.strands, f.drift, f.dust]),
                Form::Disc(f) => (7.0, [0.0; 3], [0.0, 0.0, f.opacity], [f.inner, f.fall, f.thick, f.flare],
                    [f.gaps, f.gap_width, f.gap_depth, f.clumps], [f.arms, f.arm_pitch.to_radians().tan(), f.arm_gain, f.warp]),
            };
            // the detail that is smaller than the formula, and how often it is odd
            macro_rules! fine { ($f:expr) => { ([$f.fine_h, $f.fine_long, $f.fine_ridge, $f.fine_curl], $f.oddity) } }
            let (fine, odd) = match &c.form {
                Form::Nebula(f) => fine!(f), Form::Shell(f) => fine!(f), Form::Jet(f) => fine!(f), Form::Sheet(f) => fine!(f),
                Form::Thread(f) => fine!(f), Form::Wake(f) => fine!(f), Form::Disc(f) => fine!(f), Form::Core => ([0.6, 3.0, 0.6, 0.4], 0.0),
            };
            // what more the forms have, in d and e
            let (more_d, more_e) = match &c.form {
                Form::Shell(f) => ([f.side_lobes, f.side_lobe_size, f.lobe_bend, f.lobe_pairs], [f.rings, f.blowout, f.radial, f.ansae]),
                Form::Jet(f) => ([f.cocoon, f.flicker, 0.0, 0.0], [0.0; 4]),
                Form::Sheet(f) => ([f.twist, f.fringe, 0.0, 0.0], [0.0; 4]),
                Form::Thread(f) => { let h = oklch(0.70, 0.10, f.braid_hue); ([f.braid, f.braid_turns, 0.0, 0.0], [h.x, h.y, h.z, 0.0]) }
                Form::Wake(f) => ([f.tail_split, f.split_angle.to_radians(), f.puffs, f.neck], [0.0; 4]),
                Form::Disc(f) => ([f.spokes, f.shepherds, f.clumps, f.clump_count], [f.off_centre, 0.0, 0.0, 0.0]),
                // the hot stars that shape it, the part of its own light that is left; the light of each
                Form::Nebula(_) => ([c.suns.iter().filter(|s| s.w > 0.0).count() as f32, c.own_light, 0.0, 0.0], c.sun_light.to_array()),
                _ => ([0.0; 4], [0.0; 4]),
            };
            for s in &c.suns {
                suns.push(Vector4::new(s.x, s.y, s.z, s.w));
            }
            for b in &c.bones {
                bones.push(Vector4::new(b.a.x, b.a.y, b.a.z, b.wide_a));
                bones.push(Vector4::new(b.b.x, b.b.y, b.b.z, b.wide_b));
            }
            let of = |v: glam::Vec3, w: f32| [v.x, v.y, v.z, w];
            // the core and its tide, in radii: `Gas::wound`
            let (core, unit) = (c.spot.ly() * LIGHT_YEAR / c.radius, c.radius / LIGHT_YEAR);
            let tide = [core.x as f32, core.y as f32, (c.tide as f64 / unit) as f32, (CORE_SOFT / unit) as f32];
            let rows = [
                [d.x as f32, d.y as f32, d.z as f32, (there * dark) as f32],
                of(c.turn.row(0), form), of(c.turn.row(1), c.power), of(c.turn.row(2), c.reach()),
                of(c.limit, own[0]), of(c.half, own[1]), of(c.star, own[2]), of(c.noise, (c.radius / gaze.far) as f32),
                of(c.colours[0], w[0]), of(c.colours[1], w[1]), of(c.colours[2], w[2]), a, b, e, tide, [c.long.0, c.long.1, odd, block_of[k]], fine, more_d, more_e,
            ];
            for (list, v) in lists.iter_mut().zip(rows) {
                list.push(Vector4::new(v[0], v[1], v[2], v[3]));
            }
        }
        bones.resize(MOST * BONES * 2);
        suns.resize(MOST * SUNS);
        for (list, _) in lists.iter_mut().zip(NAMES) {
            while list.len() < MOST {
                list.push(Vector4::ZERO);
            }
        }
        // a rectangle for the picture of each cloud, cut to the screen
        let (mut part, mut from) = (PackedVector4Array::new(), PackedVector4Array::new());
        if let Some(v) = &mut self.voxels {
            let eyes = |v: DVec3| DVec3::new(v.dot(gaze.right()), -v.dot(gaze.up()), -v.dot(gaze.back()));
            let (sw, sh) = (w as f64, h as f64);
            let boxes: Vec<Option<[f64; 4]>> = all.iter().map(|(there, c)| {
                // the same ellipsoid as in the shader
                let torn = c.tide > 0.0;
                let wide = if torn { c.reach().min(1.5) } else { c.reach() };
                let half = if torn { glam::Vec3::new(c.long.0, c.long.0, c.long.1) } else { c.limit } + glam::Vec3::splat(wide);
                let axes = [0, 1, 2].map(|k| {
                    let side = if torn { glam::Vec3::AXES[k] } else { c.turn.row(k) };
                    eyes(side.as_dvec3() * half[k] as f64)
                });
                let b = (*there > 0.0).then(|| frame(eyes(c.spot.minus(eye) / c.radius), axes, ((slope * size.0 / size.1) as f64, slope as f64))).flatten()?;
                // whole pixels, and one more
                let (x0, y0) = ((((b[0] + 1.0) / 2.0 * sw).floor() - 1.0).max(0.0), (((b[1] + 1.0) / 2.0 * sh).floor() - 1.0).max(0.0));
                let (x1, y1) = ((((b[2] + 1.0) / 2.0 * sw).ceil() + 1.0).min(sw), (((b[3] + 1.0) / 2.0 * sh).ceil() + 1.0).min(sh));
                Some([x0, y0, x1 - x0, y1 - y0])
            }).collect();
            // smaller pictures if there is no place for all
            let mut k = 1.0;
            let (sizes, places) = loop {
                let sizes: Vec<(i32, i32)> = boxes.iter().map(|b| b.map_or((0, 0), |b| ((b[2] * k).ceil() as i32, (b[3] * k).ceil() as i32))).collect();
                if let Some(places) = pack(&sizes, PARTS) {
                    break (sizes, places);
                }
                k *= 0.85;
            };
            let mut rs = RenderingServer::singleton();
            let item = v.quads.get_canvas_item();
            rs.canvas_item_clear(item);
            let (mut points, mut colours, mut uvs, mut corners) = (PackedVector2Array::new(), PackedColorArray::new(), PackedVector2Array::new(), PackedInt32Array::new());
            for (i, ((b, (w, h)), (x, y))) in boxes.iter().zip(sizes).zip(places).enumerate() {
                part.push(Vector4::new(x as f32, y as f32, w as f32, h as f32));
                from.push(b.map_or(Vector4::ZERO, |b| Vector4::new(b[0] as f32, b[1] as f32, k as f32, 0.0)));
                if w > 0 {
                    let n = points.len() as i32;
                    for (dx, dy) in [(0, 0), (w, 0), (w, h), (0, h)] {
                        points.push(Vector2::new((x + dx) as f32, (y + dy) as f32));
                        colours.push(Color::WHITE);
                        uvs.push(Vector2::new(i as f32, 0.0));      // the shader reads its number here
                    }
                    [0, 1, 2, 0, 2, 3].iter().for_each(|c| corners.push(n + c));
                }
            }
            if !points.is_empty() {
                rs.canvas_item_add_triangle_array_ex(item, &corners, &points, &colours).uvs(&uvs).done();
            }
            part.resize(MOST);
            from.resize(MOST);
        }
        let mut looks = vec![look];
        looks.extend(part_look);
        if let (Some(v), Some((k, _))) = (&mut self.voxels, bake) {
            v.page.look.set_shader_parameter("bake", &(k as i32).to_variant());
            looks.push(v.page.look.clone());
        }
        for mut look in looks {
            if self.voxels.is_some() {
                look.set_shader_parameter("cloud_part", &part.to_variant());
                look.set_shader_parameter("cloud_from", &from.to_variant());
            }
            look.set_shader_parameter("cloud_sun", &suns.to_variant());
            look.set_shader_parameter("cloud_bone", &bones.to_variant());
            look.set_shader_parameter("clouds", &(all.len() as i32).to_variant());
            for (list, name) in lists.iter().zip(NAMES) {
                look.set_shader_parameter(&format!("cloud_{name}"), &list.to_variant());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_holds_all_of_its_ellipsoid() {
        let axes = [DVec3::new(2.0, 0.4, 0.3), DVec3::new(-0.2, 0.9, 0.1), DVec3::new(0.1, -0.3, 0.7)];
        for c in [DVec3::new(0.0, 0.0, 5.0), DVec3::new(3.0, -2.0, 4.0), DVec3::new(-1.0, 0.5, 1.5)] {
            let [x0, y0, x1, y1] = frame(c, axes, (10.0, 10.0)).expect("in view");
            let (mut lo, mut hi) = (DVec2::splat(9.0), DVec2::splat(-9.0));
            for k in 0..40_000 {
                let (z, a) = (1.0 - (k as f64 + 0.5) / 20_000.0, k as f64 * 2.399963);
                let s = (1.0 - z * z).sqrt();
                let p = c + axes[0] * (s * a.cos()) + axes[1] * (s * a.sin()) + axes[2] * z;
                let q = DVec2::new(p.x, p.y) / p.z / 10.0;
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            for (a, b) in [(x0, lo.x), (y0, lo.y), (x1, hi.x), (y1, hi.y)] {
                assert!((a - b).abs() < 1e-3, "{a} {b}");
            }
        }
        assert!(frame(DVec3::new(0.0, 0.0, -9.0), axes, (1.0, 1.0)).is_none());
        assert_eq!(frame(DVec3::new(0.1, 0.0, 0.0), axes, (1.0, 1.0)), Some([-1.0, -1.0, 1.0, 1.0]));
    }

    #[test]
    fn packed_rectangles_do_not_touch() {
        let sizes: Vec<(i32, i32)> = (0..48).map(|k| (k * 37 % 300 + 1, k * 53 % 200 + 1)).collect();
        let at = pack(&sizes, 1024).expect("they fit");
        for a in 0..48 {
            assert!(at[a].0 + sizes[a].0 <= 1024 && at[a].1 + sizes[a].1 <= 1024);
            for b in 0..a {
                let apart = |p: i32, w: i32, q: i32, v: i32| p + w <= q || q + v <= p;
                assert!(apart(at[a].0, sizes[a].0, at[b].0, sizes[b].0) || apart(at[a].1, sizes[a].1, at[b].1, sizes[b].1));
            }
        }
        assert!(pack(&[(1025, 1)], 1024).is_none() && pack(&[(1024, 600), (1024, 600)], 1024).is_none());
    }
}
