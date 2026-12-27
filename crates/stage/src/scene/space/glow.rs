//! The light that is not a point: the disc of the galaxy and the clouds. A small picture of its own, then behind all.

use super::*;
use ballerinas_core::galaxy::Galaxy;
use ballerinas_core::space::disc;
use ballerinas_core::form::tools::oklch;
use ballerinas_core::space::disc::{Mist, MIST};
use ballerinas_core::space::gas::{Form, BONES, CORE_SOFT, SUNS, THREADS};
use ballerinas_core::space::sight::{Look, Sight, MOST};
use godot::classes::image::Format;
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::{ColorRect, Image, ImageTexture, ImageTexture3D, RenderingServer, SubViewport};

/// The picture has at most so many lines
const LINES: f32 = 400.0;
/// ... and not fewer than so many, when the graphics card is slow
const FEWEST: f32 = 220.0;
/// Milliseconds of the graphics card for the gas in a frame (README section 8)
const BUDGET: f64 = 5.0;
const ARMS: usize = 1024;

pub struct Glow {
    view: Gd<SubViewport>,
    rect: Gd<ColorRect>,
    look: Gd<ShaderMaterial>,
    sight: Sight,
    /// Lines of the picture now: fewer when the gas takes more than `BUDGET`. Measured: its mean time.
    lines: f32,
    measured: f64,
    since: f64,
    /// Always all lines: for pictures, which must be the same on all computers
    pub full: bool,
}

impl Glow {
    pub fn new(root: &mut Gd<Node3D>, g: &Galaxy) -> Result<Self, String> {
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
        let mut view = SubViewport::new_alloc();
        view.set_disable_3d(true);
        view.set_use_hdr_2d(true);
        // the fourth number of a pixel is the dust, for the stars
        view.set_transparent_background(true);
        let mut rect = ColorRect::new_alloc();
        rect.set_material(&look);
        view.add_child(&rect);
        root.add_child(&view);
        let mut back = material("space_back")?;
        back.set_shader_parameter("glow", &view.get_texture().to_variant());
        put(root, &square(), &back, -100);
        RenderingServer::singleton().viewport_set_measure_render_time(view.get_viewport_rid(), true);
        Ok(Glow { view, rect, look, sight: Sight::default(), lines: LINES, measured: 0.0, since: 0.0, full: false })
    }
    /// Its picture: the light, and the dust
    pub fn picture(&self) -> Variant {
        self.view.get_texture().to_variant()
    }
    /// Lines of its picture now
    pub fn lines(&self) -> f32 {
        self.lines
    }
    /// The graphics card measures its time by this number
    pub fn port(&self) -> Rid {
        self.view.get_viewport_rid()
    }
    pub fn run(&mut self, on: bool) {
        self.view.set_update_mode(if on { UpdateMode::ALWAYS } else { UpdateMode::DISABLED });
    }

    /// Fewer lines when the gas is slow on this graphics card, more when it is fast. Slowly, and in steps of 8 lines, or
    /// the picture changes all the time.
    fn adapt(&mut self, dt: f64) {
        if self.full {
            self.lines = LINES;
            return;
        }
        let t = RenderingServer::singleton().viewport_get_measured_render_time_gpu(self.view.get_viewport_rid());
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
        if self.view.get_size() != Vector2i::new(w, h) {
            self.view.set_size(Vector2i::new(w, h));
            self.rect.set_size(Vector2::new(w as f32, h as f32));
        }
        let galaxy = |v: DVec3| Vector3::new(v.x as f32, v.y as f32, v.z as f32);
        let slope = crate::camera::pixel(1.0, size.1) * size.1 / 2.0;
        let dark = 1.0 - 0.985 * glare;
        // inside the disc its light comes from all sides: less of it, or the stars have no black behind them
        let inside = eye.ly();
        let deep = (1.0 - smooth(300.0, 6000.0, inside.z.abs())) * (1.0 - smooth(40_000.0, 60_000.0, inside.length()));
        let core = 1.0 - smooth(800.0, 6000.0, inside.length());
        let power = 1.7 * (1.0 - 0.95 * deep) * (1.0 - 0.97 * core) * dark;
        let mut set = |k: &str, v: Variant| self.look.set_shader_parameter(k, &v);
        set("eye", galaxy(inside / 1000.0).to_variant());
        set("right", galaxy(gaze.right()).to_variant());
        set("up", galaxy(gaze.up()).to_variant());
        set("back", galaxy(gaze.back()).to_variant());
        set("slope", Vector2::new(slope * size.0 / size.1, slope).to_variant());
        set("power", (power as f32).to_variant());
        set("view", ((gaze.far / LIGHT_YEAR / 1000.0) as f32).to_variant());

        // how much of each cloud shows: crates/core/src/space/sight.rs
        let corner = (slope as f64 * ((size.0 / size.1) as f64).hypot(1.0)).atan();
        self.sight.update(stars.clouds().chain(stars.core_clouds()), &Look { eye: *eye, target: *target, far: gaze.far, ahead: -gaze.back(), corner }, dt);
        let all = self.sight.all(eye);
        const NAMES: [&str; 19] = ["at", "x", "y", "z", "limit", "half", "star", "noise", "near", "mid", "far", "a", "b", "c", "tide", "long", "fine", "d", "e"];
        let mut lists: [PackedVector4Array; 19] = Default::default();
        let mut bones = PackedVector4Array::new();
        let mut suns = PackedVector4Array::new();
        for (there, c) in &all {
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
                of(c.colours[0], w[0]), of(c.colours[1], w[1]), of(c.colours[2], w[2]), a, b, e, tide, [c.long.0, c.long.1, odd, 0.0], fine, more_d, more_e,
            ];
            for (list, v) in lists.iter_mut().zip(rows) {
                list.push(Vector4::new(v[0], v[1], v[2], v[3]));
            }
        }
        bones.resize(MOST * BONES * 2);
        suns.resize(MOST * SUNS);
        self.look.set_shader_parameter("cloud_sun", &suns.to_variant());
        self.look.set_shader_parameter("cloud_bone", &bones.to_variant());
        self.look.set_shader_parameter("clouds", &(all.len() as i32).to_variant());
        for (list, name) in lists.iter_mut().zip(NAMES) {
            while list.len() < MOST {
                list.push(Vector4::ZERO);
            }
            self.look.set_shader_parameter(&format!("cloud_{name}"), &list.to_variant());
        }
    }
}
