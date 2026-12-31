//! All of space in one scene: the galaxy, its clouds and stars, and the star system near the target (README 2 to 8).
//!
//! - The eye is always at the origin of the Godot scene. All places come as a difference from it, made with 64 bits.
//! - Nothing here uses the depth of the graphics card. The scene draws from back to front: glow, stars, orbits, then
//!   the bodies in the order of their distance.
//! - Nothing comes or goes in one frame: stars fade with distance, layers and systems with time.

mod bodies;
mod glow;
mod marks;
mod stars;

pub use marks::{About, Found, Mark};

use crate::camera::{pixel, Drift, Gaze};
use ballerinas_core::atlas::Atlas;
use ballerinas_core::space::gas::{self, Gas};
use ballerinas_core::space::suns::{Spark, Sun, BANDS};
use ballerinas_core::space::system::{good_distance, star_view, System};
use ballerinas_core::space::{Spot, LIGHT_YEAR};
use ballerinas_core::time::Time;
use glam::{DVec2, DVec3};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Material, MeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::EngineEnum;
use godot::prelude::*;

/// A star has its planets when the view is smaller than this
const SYSTEM_FROM: f64 = 1.2 * LIGHT_YEAR;
/// Lowest view of a planet, metres over the ground
pub const LOWEST: f64 = 45_000.0;
/// Seconds between two looks at what is near
const LOOK: f64 = 0.2;
/// The zoom goes to a star with no system that is so near to the mouse, in pixels, and so near to the eye
const CATCH: (f64, f64) = (14.0, 2.0 * LIGHT_YEAR);

/// From the axes of the galaxy (z up) to those of Godot (y up)
fn turn(v: DVec3) -> Vector3 {
    Vector3::new(v.x as f32, v.z as f32, -v.y as f32)
}
/// The same as two parts: the 32-bit number, and what it leaves out. A shader that takes the first parts from each other
/// first, and the second parts after, has nearly the 64-bit difference.
fn turn_two(v: DVec3) -> (Vector3, Vector3) {
    let hi = turn(v);
    let back = DVec3::new(hi.x as f64, -hi.z as f64, hi.y as f64);
    (hi, turn(v - back))
}

/// What the target is fixed to
#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Point(Spot),
    Star,
    Body(usize),
}

/// A place to go to
#[derive(Clone, Debug)]
pub enum Goal {
    /// A point, seen from so many metres
    Point(Spot, f64),
    /// The star itself, or all of its system
    Star(Box<Sun>, bool),
    /// A planet or a moon, by its path: "b5.1"
    Body(Box<Sun>, String),
}

pub struct Space {
    atlas: &'static Atlas,
    root: Gd<Node3D>,
    glow: glow::Glow,
    stars: stars::Stars,
    bodies: bodies::Bodies,
    marks: marks::Marks,
    system: Option<System>,
    anchor: Anchor,
    /// The star with no system that the view is fixed to
    lone: Option<Spark>,
    pub cam: Drift,
    /// The planets are where this time says
    pub time: Time,
    /// The time is that of the clock of the computer
    pub real: bool,
    /// Time goes faster than real, so that the planets move
    pub runs: bool,
    rate: f64,
    wait: f64,
    eye: Spot,
    high: f32,
    /// How bright the light round the eye is: 1 hides the stars
    glare: f64,
}

impl Space {
    /// Milliseconds of the graphics card for the gas: its picture has a time of its own
    pub fn gas_cost(&self) -> f64 {
        self.glow.cost()
    }
    pub fn new(parent: &mut Gd<Node3D>, atlas: &'static Atlas) -> Result<Self, String> {
        let mut root = Node3D::new_alloc();
        parent.add_child(&root);
        let g = &atlas.galaxy;
        let glow = glow::Glow::new(&mut root, g)?;
        Ok(Space {
            stars: stars::Stars::new(&mut root, g, glow.picture())?,
            glow,
            bodies: bodies::Bodies::new(&mut root, g)?,
            marks: marks::Marks::default(),
            system: None,
            anchor: Anchor::Point(Spot::CORE),
            lone: None,
            cam: Drift::new(Gaze { yaw: 25.0, pitch: 35.0, far: 1.2e21, off: DVec3::ZERO }),
            time: Time::now(),
            real: true,
            runs: false,
            rate: 1.0,
            wait: 0.0,
            eye: Spot::CORE,
            high: 1000.0,
            glare: 0.0,
            atlas,
            root,
        })
    }
    /// The gas always has all its lines (for pictures), or fewer on a slow graphics card
    pub fn glow_lines(&self) -> f32 {
        self.glow.lines()
    }
    pub fn full_glow(&mut self, on: bool) {
        self.glow.full = on;
    }
    pub fn show(&mut self, on: bool) {
        self.root.set_visible(on);
        self.glow.run(on);
    }

    // ---- places

    fn spot_of(&self, a: Anchor) -> Spot {
        match (a, &self.system) {
            (Anchor::Point(p), _) => p,
            (Anchor::Star, Some(s)) => s.sun.spot,
            (Anchor::Body(k), Some(s)) => s.sun.spot.plus(s.at(k, self.time)),
            _ => Spot::CORE,
        }
    }
    fn set_anchor(&mut self, a: Anchor) {
        if a != self.anchor {
            let d = self.spot_of(a).minus(&self.spot_of(self.anchor));
            self.anchor = a;
            self.cam.shift(d);
        }
        (self.cam.floor, self.cam.least) = match (a, &self.system) {
            (Anchor::Body(k), Some(s)) => (s.bodies[k].radius, LOWEST.min(0.05 * s.bodies[k].radius)),
            (Anchor::Star, Some(s)) if self.cam.goal.off.length() < s.sun.metres() => (s.sun.metres(), 0.15 * s.sun.metres()),
            (Anchor::Point(p), _) if self.lone.is_some_and(|l| l.spot == p) => { let r = self.lone.unwrap().metres(); (r, 0.15 * r) }
            // the hole
            _ if self.cam.goal.far < 1000.0 * self.atlas.galaxy.hole() && self.spot_of(a).plus(self.cam.goal.off).minus(&Spot::CORE).length() < self.atlas.galaxy.hole() => (self.atlas.galaxy.hole(), 3.0 * self.atlas.galaxy.hole()),
            _ => (0.0, 1e6),
        };
    }
    /// The target
    pub fn eye(&self) -> Spot {
        self.eye
    }
    pub fn target(&self) -> Spot {
        self.spot_of(self.anchor).plus(self.cam.now.off)
    }
    /// The planet or moon in the middle of the view, and its star
    pub fn body(&self) -> Option<(&Sun, &ballerinas_core::space::system::Body)> {
        match (self.anchor, &self.system) {
            (Anchor::Body(k), Some(s)) => Some((&s.sun, &s.bodies[k])),
            _ => None,
        }
    }
    pub fn system(&self) -> Option<&System> {
        // at a star with no system, the system of its neighbour is only near
        self.system.as_ref().filter(|_| self.lone.is_none())
    }
    /// What `far` of `go` is for the goal of the camera
    pub fn far(&self) -> f64 {
        self.cam.goal.far - if self.body().is_some() { self.cam.floor } else { 0.0 }
    }
    pub fn hole_near(&self) -> bool {
        self.cam.goal.far < 300.0 * self.atlas.galaxy.hole() && self.target().minus(&Spot::CORE).length() < 20.0 * self.atlas.galaxy.hole()
    }

    /// Flies to a place. `far` is the height over the ground of a planet, or the distance. `at_once`: no flight.
    pub fn go(&mut self, goal: &Goal, far: Option<f64>, turned: Option<(f64, f64)>, at_once: bool) {
        let old = self.cam.now;
        let (mut yaw, mut pitch) = turned.unwrap_or((old.yaw, old.pitch));
        let (anchor, own) = match goal {
            Goal::Point(p, far) => (Anchor::Point(*p), *far),
            Goal::Star(sun, near) => {
                self.enter(sun);
                let s = self.system.as_ref().unwrap();
                (Anchor::Star, if *near { star_view(sun) } else { 2.4 * s.wide() })
            }
            Goal::Body(sun, path) => {
                self.enter(sun);
                let s = self.system.as_ref().unwrap();
                match s.bodies.iter().position(|b| b.path() == *path) {
                    Some(k) => {
                        // arrive with the light from the side (README 9.4)
                        if turned.is_none() && !(self.anchor == Anchor::Body(k)) {
                            let sun = -s.at(k, self.time).normalize();
                            yaw = (-sun.y).atan2(sun.x).to_degrees() + 48.0;
                            pitch = 16.0;
                        }
                        let b = &s.bodies[k];
                        (Anchor::Body(k), good_distance(b.radius) * b.ring.map_or(1.15, |r| 0.75 * r.1 as f64))
                    }
                    None => (Anchor::Star, 2.4 * s.wide()),
                }
            }
        };
        self.lone = None;
        // the flight ends at the new anchor
        let d = self.spot_of(anchor).minus(&self.spot_of(self.anchor));
        self.anchor = anchor;
        self.cam.shift(d);
        self.set_anchor(anchor);
        let ground = if matches!(anchor, Anchor::Body(_)) { self.cam.floor } else { 0.0 };
        let far = far.map_or(own, |f| f + ground).max(self.cam.floor + self.cam.least);
        let to = Gaze { yaw, pitch: pitch.clamp(-89.0, 89.0), far, off: DVec3::ZERO };
        if at_once { self.cam.jump(to) } else { self.cam.fly(to) }
        self.wait = 0.0;
    }

    /// Makes the planets of a star. The anchor stays where it is.
    fn enter(&mut self, sun: &Sun) {
        if self.system.as_ref().is_some_and(|s| s.sun.seed == sun.seed) {
            return;
        }
        self.leave();
        let s = self.atlas.galaxy.system(sun);
        self.bodies.set(Some(&s));
        self.system = Some(s);
    }
    fn leave(&mut self) {
        if self.system.is_some() {
            self.set_anchor(Anchor::Point(self.spot_of(self.anchor)));
            self.system = None;
            self.bodies.set(None);
        }
    }

    /// Finds the star and the planet that the view belongs to
    fn look_round(&mut self) {
        let target = self.spot_of(self.anchor).plus(self.cam.goal.off);
        let far = self.cam.goal.far;
        if self.cam.flies() {
            return;                                     // the goal knows
        }
        if self.system.is_none() || far > SYSTEM_FROM || self.system.as_ref().is_some_and(|s| s.sun.spot.minus(&target).length() > 0.6 * SYSTEM_FROM) {
            let near = (far < SYSTEM_FROM).then(|| self.stars.nearest(&self.atlas.galaxy, &target)).flatten();
            match near.filter(|s| s.spot.minus(&target).length() < 0.6 * SYSTEM_FROM) {
                Some(s) => self.enter(&s),
                None => self.leave(),
            }
        }
        // a star with no system that is in the middle of a near view
        self.lone = self.stars.sparks()
            .map(|s| (s.spot.minus(&target).length(), s))
            .filter(|(d, s)| far < 200.0 * s.metres() && *d < (0.3 * far).max(s.metres()))
            .min_by(|a, b| a.0.total_cmp(&b.0)).map(|s| *s.1);
        let point = |other: Anchor| self.lone.map_or(other, |l| Anchor::Point(l.spot));
        let anchor = match &self.system {
            None => point(Anchor::Point(target)),
            Some(s) => {
                let from_sun = target.minus(&s.sun.spot);
                // the body that rules the view
                let near = (0..s.bodies.len())
                    .map(|k| (k, (s.at(k, self.time) - from_sun).length() + far * 0.02, s.bodies[k].radius))
                    .filter(|(k, d, r)| *d < 25.0 * r && far < if s.bodies[*k].moon.is_some() { 60.0 } else { 150.0 } * r)
                    .min_by(|a, b| (a.1 / a.2).total_cmp(&(b.1 / b.2)));
                near.map_or(point(Anchor::Star), |n| Anchor::Body(n.0))
            }
        };
        if matches!(anchor, Anchor::Body(_)) {
            self.lone = None;
        }
        self.set_anchor(anchor);
        // the target stays in the galaxy
        let ly = target.ly();
        if ly.length() > 60_000.0 {
            self.cam.goal.off += (Spot::from_ly(ly * (60_000.0 / ly.length()))).minus(&target);
        }
    }

    // ---- each frame

    /// `go`: forward, right, up. `zoom`: 1 is nearer.
    pub fn update(&mut self, dt: f64, go: DVec3, zoom: f64, fast: f64, size: (f32, f32), fine: f32) {
        self.high = size.1;
        // one hour each second near a planet, days in the view of a system: slow enough to see, and never a jump
        let want = if self.runs { (self.cam.now.far / 1e8).powf(0.55).clamp(1.0, 4000.0) * 240.0 } else { 1.0 };
        self.rate *= (want / self.rate).powf(1.0 - (-2.0 * dt).exp());
        self.real &= !self.runs;
        self.time = if self.real { Time::now() } else { self.time.plus(dt * self.rate) };
        self.wait -= dt;
        let look = self.wait <= 0.0;
        if look {
            self.wait = LOOK;
            self.look_round();
        }
        self.cam.update(dt, go, zoom, fast);
        let gaze = self.cam.now;
        let base = self.spot_of(self.anchor);
        self.eye = base.plus(gaze.eye());
        let target = base.plus(gaze.off);
        // the hole bends the light of what is behind it (space_stars, space_glow): its way from the eye (z up), its
        // radius and its distance in light years
        let hole = Spot::CORE.minus(&self.eye);
        let (way, ly) = (hole.normalize_or_zero(), hole.length() / LIGHT_YEAR);
        let mut rs = godot::classes::RenderingServer::singleton();
        rs.global_shader_parameter_set("hole_lens", &Vector4::new(way.x as f32, way.y as f32, way.z as f32, (self.atlas.galaxy.hole() / LIGHT_YEAR) as f32).to_variant());
        rs.global_shader_parameter_set("hole_far", &(ly as f32).to_variant());
        // bright ground in view closes the eye (README 7): the stars go
        let px = pixel(1.0, self.high) as f64;
        let lone = self.stars.balls(&self.eye, &target, gaze.far, px);
        let bright = self.bodies.light(self.system.as_ref(), &lone, &self.eye, &gaze, self.time);
        self.glare += (bright - self.glare) * (1.0 - (-1.8 * dt).exp());
        self.stars.update(&self.atlas.galaxy, &self.eye, &target, gaze.far, self.glare, px, fine, dt);
        self.glow.update(&self.eye, &target, &gaze, size, self.glare, &self.stars, dt);
        self.stars.dust(&self.glow.picture());
        self.bodies.update(self.system.as_ref(), &lone, &self.eye, &gaze, self.time, self.stars.power(), self.high, fine, dt);
        if look {
            self.marks.choose(self.atlas, &self.stars, self.system.as_ref(), &self.eye, &target, &gaze, self.time, size);
        }
    }
    /// Names for the window, and what they lead to
    pub fn marks(&self, mouse: Option<DVec2>) -> Vec<Mark> {
        self.marks.place(self.system.as_ref(), &self.eye, &self.cam.now, self.time, self.high, mouse)
    }
    /// The thing near a point of the window, in pixels from the middle: where it is (from the anchor), and the way there
    /// A thing by the name that its card shows
    pub fn find(&mut self, name: &str) -> Option<Found> {
        self.marks.find(self.atlas, &self.stars, name)
    }
    pub fn under(&self, at: DVec2) -> Option<(DVec3, Goal, Found)> {
        let m = self.marks.under(self.system.as_ref(), &self.eye, &self.cam.now, self.time, self.high, at)?;
        Some((m.0 + self.eye.minus(&self.spot_of(self.anchor)), m.1, m.2))
    }
    /// For the robot: the star with no system that is nearest to the target, and where it is from the eye
    pub fn a_lone(&self) -> Option<(Spark, Option<DVec2>)> {
        let to = self.target();
        let s = self.stars.sparks().min_by(|a, b| a.spot.minus(&to).length().total_cmp(&b.spot.minus(&to).length()))?;
        Some((*s, self.cam.now.seen(s.spot.minus(&self.eye), self.high)))
    }
    /// The star with no system that the view is fixed to
    pub fn lone(&self) -> Option<&Spark> {
        self.lone.as_ref()
    }
    /// The way to the star with no system near a point of the window. It has no name, so a name there goes first.
    pub fn lone_goal(&self, at: DVec2) -> Option<Goal> {
        if self.marks.on_mark(self.system.as_ref(), &self.eye, &self.cam.now, self.time, self.high, at) {
            return None;
        }
        self.lone_under(at).map(|(_, s)| Goal::Point(s.spot, 60.0 * s.metres()))
    }
    /// The star with no system near a point of the window, and where it is, from the anchor
    fn lone_under(&self, at: DVec2) -> Option<(DVec3, Spark)> {
        let g = &self.cam.now;
        self.stars.sparks()
            .map(|s| (s.spot.minus(&self.eye), s))
            .filter(|(d, _)| d.length() < CATCH.1)
            .filter_map(|(d, s)| g.seen(d, self.high).map(|p| (p.distance(at), d, s)))
            .filter(|(p, ..)| *p < CATCH.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, d, s)| (d + self.eye.minus(&self.spot_of(self.anchor)), *s))
    }
    pub fn zoom(&mut self, factor: f64, at: DVec2) {
        let on = if factor > 1.0 {
            // a star with a name, then a star with no system, then a cloud
            let named = self.under(at);
            let lone = if named.as_ref().is_some_and(|u| matches!(u.2.about, About::Star(_) | About::Body(..))) { None } else { self.lone_under(at).map(|l| l.0) };
            lone.or(named.map(|u| u.0))
        } else {
            None
        };
        self.cam.zoom(factor, at, on, self.high);
    }
    pub fn pan(&mut self, by: DVec2) {
        self.cam.pan(by.x, by.y, self.high);
    }
    /// All gas is there and nothing changes: enough for a picture
    pub fn calm(&self) -> bool {
        self.glow.calm()
    }
    pub fn stars(&self) -> usize {
        self.stars.count()
    }
    /// All that belongs to the view is there
    pub fn ready(&self) -> bool {
        self.stars.ready() && !self.cam.flies()
    }
    /// Seconds of the galaxy for each real second
    pub fn rate(&self) -> f64 {
        self.rate
    }
}

// ---- shared by the parts

/// A square that a vertex shader puts where it wants
fn square() -> Gd<ArrayMesh> {
    let v = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| Vector3::new(x, y, 0.0));
    mesh(PrimitiveType::TRIANGLES, &v, &[], &[])
}
fn mesh(kind: PrimitiveType, at: &[Vector3], colour: &[Color], uv: &[Vector2]) -> Gd<ArrayMesh> {
    mesh_with(kind, at, colour, uv, &[])
}
/// The same, with a second set of two numbers for each point
fn mesh_with(kind: PrimitiveType, at: &[Vector3], colour: &[Color], uv: &[Vector2], uv2: &[Vector2]) -> Gd<ArrayMesh> {
    let mut m = ArrayMesh::new_gd();
    if at.is_empty() {
        return m;
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(at).to_variant());
    if !colour.is_empty() {
        a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(colour).to_variant());
    }
    if !uv.is_empty() {
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
    }
    if !uv2.is_empty() {
        a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(uv2).to_variant());
    }
    m.add_surface_from_arrays(kind, &a);
    m
}
/// The shaders move the points, so Godot cannot know where a thing is: it always draws it
fn put(root: &mut Gd<Node3D>, mesh: &Gd<ArrayMesh>, look: &Gd<ShaderMaterial>, order: i32) -> Gd<MeshInstance3D> {
    let mut look = look.clone();
    look.set_render_priority(order);
    let mut n = MeshInstance3D::new_alloc();
    n.set_mesh(mesh);
    n.set_material_override(&look.upcast::<Material>());
    n.set_custom_aabb(Aabb::new(Vector3::splat(-1e4), Vector3::splat(2e4)));
    root.add_child(&n);
    n
}
fn material(name: &str) -> Result<Gd<ShaderMaterial>, String> {
    let mut m = ShaderMaterial::new_gd();
    m.set_shader(&crate::render::shader(name)?);
    Ok(m)
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// The size of the cells of a band in metres
fn cell(band: usize) -> f64 {
    10f64.powi(BANDS.get(band).map_or_else(|| gas::LEVELS[band - BANDS.len()].0, |b| b.exponent) as i32)
}
