//! The star system near the target, and the hole in the centre of the galaxy.

use super::*;
use crate::camera::pixel;
use ballerinas_core::biome::sea_level;
use ballerinas_core::galaxy::Galaxy;
use ballerinas_core::space::suns::{heat_colour, Spark, SUN_RADIUS};
use ballerinas_core::space::system::Body;
use glam::Vec3;
use std::f64::consts::TAU;

/// A body is never smaller than this in the window: pixels for its radius
const DOT: f64 = 2.6;
/// Points of an orbit
const LINE: usize = 512;
/// Seconds until the gas round the hole looks the same again: ROUND of space_hole.gdshader, at 0.02 for a second
const HOLE_ROUND: f64 = 1200.0;

struct Ball {
    node: Gd<MeshInstance3D>,
    look: Gd<ShaderMaterial>,
    order: i32,
}
impl Ball {
    fn new(root: &mut Gd<Node3D>, quad: &Gd<ArrayMesh>, look: Gd<ShaderMaterial>) -> Self {
        Ball { node: put(root, quad, &look, 0), look, order: 0 }
    }
    fn set(&mut self, k: &str, v: Variant) {
        self.look.set_shader_parameter(k, &v);
    }
    /// `d`: from the eye. `r`: the radius to draw. `wide`: how far the light goes, in radii.
    fn place(&mut self, d: DVec3, r: f64, wide: f64, high: f32) {
        self.set("at", turn(d / r).to_variant());
        // what is before the middle looks larger; near it, a square in space cannot hold it
        let away = d.length() / r;
        let full = away < 2.0 * wide;
        self.set("half_wide", (if full { wide } else { wide * away / (away - wide) } as f32).to_variant());
        self.set("full", full.to_variant());
        self.set("px", pixel(1.0, high).to_variant());
    }
    /// How a star looks: its colour, its grain
    fn star(&mut self, heat: f64, metres: f64, seed: u64) {
        self.set("tint", v(heat_colour(heat)).to_variant());
        self.set("seed", (seed as i32 & 0xffff).to_variant());
        // a giant has few and large bubbles
        self.set("grain", ((90.0 / (metres / SUN_RADIUS).powf(0.45)).clamp(7.0, 90.0) as f32).to_variant());
    }
    /// A star at `from` the eye: a point with a glare far away, a ball near it. `light`: its brightness for the eye.
    fn shine(&mut self, from: DVec3, r: f64, light: f64, px: f64, high: f32, t: Time) {
        let away = from.length();
        let glare = 3.0 + 16.0 * smooth(12.0, 30.0, (1.0 + light).log2()) + 0.6 * r / away / px;
        let unit = r.max(2.0 * px * away);
        self.place(from, unit, ((r + 9.0 * glare * px * away) / unit).max(1.5), high);
        self.set("real", ((r / unit) as f32).to_variant());
        self.set("wide_px", ((unit / away / px) as f32).to_variant());
        self.set("bright", (light as f32).to_variant());
        self.set("time", ((t.swing(1e6) * 0.01) as f32).to_variant());
    }
    fn order(&mut self, k: i32) {
        if self.order != k {
            self.order = k;
            self.look.set_render_priority(k);
        }
    }
}

struct Shown {
    ball: Ball,
    line: Gd<MeshInstance3D>,
    line_look: Gd<ShaderMaterial>,
}

struct Set {
    root: Gd<Node3D>,
    system: System,
    sun: Ball,
    all: Vec<Shown>,
    there: f64,
    goes: bool,
}

pub struct Bodies {
    root: Gd<Node3D>,
    quad: Gd<ArrayMesh>,
    looks: [Gd<ShaderMaterial>; 3],
    sets: Vec<Set>,
    /// The stars with no system that are near
    lone: Vec<Ball>,
    hole: Ball,
    hole_wide: f64,
}

impl Bodies {
    pub fn new(root: &mut Gd<Node3D>, g: &Galaxy) -> Result<Self, String> {
        let quad = square();
        let mut hole = Ball::new(root, &quad, material("space_hole")?);
        // the disc of the hole leans, so that it is not flat in the first view; the jet goes along the same pole
        hole.set("pole", turn(ballerinas_core::space::gas::hole_pole()).to_variant());
        let looks = [material("space_body")?, material("space_sun")?, material("space_line")?];
        let lone = (0..super::stars::BALLS).map(|_| {
            let mut b = Ball::new(root, &quad, looks[1].duplicate_resource());
            // before all planets are drawn
            b.order(-25);
            b.node.set_visible(false);
            b
        }).collect();
        Ok(Bodies { root: root.clone(), quad, looks, lone, sets: vec![], hole, hole_wide: g.hole() })
    }

    /// The old system fades away while the new one comes
    pub fn set(&mut self, s: Option<&System>) {
        self.sets.iter_mut().for_each(|s| s.goes = true);
        let Some(s) = s else { return };
        let mut root = Node3D::new_alloc();
        self.root.add_child(&root);
        let copy = |m: &Gd<ShaderMaterial>| m.duplicate_resource();
        let mut sun = Ball::new(&mut root, &self.quad, copy(&self.looks[1]));
        let c = heat_colour(s.sun.heat);
        sun.star(s.sun.heat, s.sun.metres(), s.sun.seed);
        let all = s.bodies.iter().map(|b| {
            let mut ball = Ball::new(&mut root, &self.quad, copy(&self.looks[0]));
            paint(&mut ball, b, c);
            let points: Vec<Vector3> = (0..=LINE).map(|k| turn(b.orbit.point(TAU * k as f64 / LINE as f64) / b.orbit.size)).collect();
            let uv: Vec<Vector2> = (0..=LINE).map(|k| Vector2::new(k as f32 / LINE as f32, 0.0)).collect();
            let mut line_look = copy(&self.looks[2]);
            let tint = if b.living.is_some() { Vector3::new(0.25, 0.62, 0.38) } else if b.moon.is_some() { Vector3::new(0.22, 0.27, 0.32) } else { Vector3::new(0.20, 0.36, 0.48) };
            line_look.set_shader_parameter("tint", &tint.to_variant());
            line_look.set_shader_parameter("there", &0f32.to_variant());
            let line = put(&mut root, &mesh(PrimitiveType::LINE_STRIP, &points, &[], &uv), &line_look, -30);
            Shown { ball, line, line_look }
        }).collect();
        self.sets.push(Set { root, system: s.clone(), sun, all, there: 0.0, goes: false });
    }

    /// How much light comes from the things in the window, 0 to 1
    pub fn light(&self, s: Option<&System>, lone: &[(Spark, f64)], eye: &Spot, gaze: &Gaze, t: Time) -> f64 {
        let part = |d: DVec3, r: f64| {
            let wide = (r / d.length().max(r)).asin();
            let off = (d.normalize().dot(-gaze.back())).clamp(-1.0, 1.0).acos();
            smooth(0.015, 0.30, wide) * (1.0 - smooth(0.55, 0.95, off - wide))
        };
        let alone = lone.iter().map(|(l, there)| part(l.spot.minus(eye), l.metres()) * 1.2 * there).sum::<f64>();
        let Some(s) = s else { return alone.min(1.0) * 0.85 };
        let from = s.sun.spot.minus(eye);
        let mut sum = alone + part(from, s.sun.metres()) * 1.2;
        for (k, b) in s.bodies.iter().enumerate() {
            let at = s.at(k, t);
            // only the side with the sun
            let day = 0.5 + 0.5 * (from + at).normalize().dot(at.normalize());
            sum += part(from + at, b.radius) * smooth(0.10, 0.75, day);
        }
        sum.min(1.0) * 0.85
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, now: Option<&System>, lone: &[(Spark, f64)], eye: &Spot, gaze: &Gaze, t: Time, power: f64, high: f32, fine: f32, dt: f64) {
        let px = pixel(1.0, high) as f64;
        self.sets.retain_mut(|s| {
            s.there = (s.there + if s.goes { -dt } else { dt } / 0.5).clamp(0.0, 1.0);
            let over = s.goes && s.there <= 0.0;
            if over {
                s.root.queue_free();
            } else {
                s.update(eye, gaze, t, power, px, high, fine);
            }
            !over
        });
        debug_assert!(now.is_none() || self.sets.last().is_some_and(|s| !s.goes));
        for (k, ball) in self.lone.iter_mut().enumerate() {
            let star = lone.get(k).filter(|l| l.1 > 0.0);
            ball.node.set_visible(star.is_some());
            if let Some((s, there)) = star {
                let from = s.spot.minus(eye);
                ball.star(s.heat, s.metres(), s.bright.to_bits() >> 20);
                ball.shine(from, s.metres(), s.bright / (from.length() / LIGHT_YEAR).powi(2) * power, px, high, t);
                ball.set("there", (*there as f32).to_variant());
            }
        }
        // the hole
        let d = Spot::CORE.minus(eye);
        let there = smooth(1.5, 6.0, 15.0 * self.hole_wide / d.length() / px);
        self.hole.node.set_visible(there > 0.0);
        if there > 0.0 {
            self.hole.place(d, self.hole_wide, 15.0, high);
            self.hole.set("there", (there as f32).to_variant());
            self.hole.set("time", ((t.turn(HOLE_ROUND) * 24.0) as f32).to_variant());
        }
    }
}

impl Set {
    #[allow(clippy::too_many_arguments)]
    fn update(&mut self, eye: &Spot, gaze: &Gaze, t: Time, power: f64, px: f64, high: f32, fine: f32) {
        let s = &self.system;
        let from = s.sun.spot.minus(eye);
        let (away, r) = (from.length(), s.sun.metres());
        // the star: a point of the sky far away, so it takes over from space_stars with the same light
        let ly = away / LIGHT_YEAR;
        let bright = s.sun.bright / (ly * ly) * power;
        self.sun.shine(from, r, bright, px, high, t);
        // no fade with time for the light: the point goes at the same distance
        let part = 1.0 - smooth(0.05, 0.1, ly);
        self.sun.set("there", (part as f32).to_variant());
        self.sun.node.set_visible(part > 0.0);

        let at: Vec<DVec3> = (0..s.bodies.len()).map(|k| s.at(k, t)).collect();
        let mut row: Vec<(f64, usize)> = at.iter().enumerate().map(|(k, a)| ((from + *a).length(), k)).collect();
        row.push((away, usize::MAX));
        row.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (order, (away, k)) in row.into_iter().enumerate() {
            let order = (order as i32 - 20).min(120);
            let Some(shown) = self.all.get_mut(k) else {
                self.sun.order(order);
                continue;
            };
            let b = &s.bodies[k];
            let d = from + at[k];
            // a body shows when its orbit is not too small in the window
            let middle = b.parent.map_or(from, |p| from + at[p]);
            let orbit = b.orbit.size / middle.length().max(0.2 * b.orbit.size) / px;
            let there = self.there * smooth(5.0, 16.0, orbit);
            let ball = &mut shown.ball;
            ball.node.set_visible(there > 0.0);
            if there > 0.0 {
                let r = b.radius.max(DOT * px * away * if b.moon.is_some() { 0.7 } else { 1.0 });
                // a body that is only a dot has no ring
                let ring = b.ring.filter(|_| b.radius / away / px > 2.0 * DOT);
                ball.place(d, r, ring.map_or(1.12, |r| r.1 as f64 * 1.02), high);
                ball.set("ring", ring.map_or(Vector2::ZERO, |r| Vector2::new(r.0, r.1)).to_variant());
                ball.set("dot_px", ((r / away / px) as f32 * fine).to_variant());
                ball.set("there", (there as f32).to_variant());
                ball.set("sun", turn(-at[k].normalize()).to_variant());
                ball.set("time", (t.swing(20_000.0) as f32).to_variant());
                ball.set("turned", spin(b, t).to_variant());
                ball.order(order);
            }
            // the orbit: not from so near that it is a wall of light, or not exact
            let near = smooth(0.012, 0.06, gaze.far / b.orbit.size);
            let line = there * near * smooth(14.0, 60.0, orbit) * if b.moon.is_some() { 1.0 - smooth(4000.0, 20_000.0, orbit) } else { 1.0 };
            shown.line.set_visible(line > 0.004);
            if line > 0.004 {
                shown.line_look.set_shader_parameter("there", &(line as f32).to_variant());
                // the scale does not change the picture, and all is near the eye
                let k = 100.0 / middle.length().max(b.orbit.size);
                shown.line.set_transform(Transform3D::new(Basis::from_scale(Vector3::splat((b.orbit.size * k) as f32)), turn(middle * k)));
            }
        }
    }
}

fn v(c: Vec3) -> Vector3 {
    Vector3::new(c.x, c.y, c.z)
}

/// From the scene to the ground of a body
fn spin(b: &Body, t: Time) -> Basis {
    let [x, y, z] = b.frame(t);
    Basis::from_rows(turn(x), turn(y), turn(z))
}

fn paint(ball: &mut Ball, b: &Body, sun: Vec3) {
    let f = &b.face;
    ball.set("sort", (b.sort as i32).to_variant());
    for (k, c) in [("low", f.colours[0]), ("middle", f.colours[1]), ("high", f.colours[2]), ("sea", f.sea), ("air", f.air), ("sunlight", Vec3::ONE.lerp(sun, 0.45))] {
        ball.set(k, v(c).to_variant());
    }
    for (k, x) in [("ice", f.ice), ("cloud", f.cloud), ("craters", f.craters), ("thick", f.thick), ("glow", f.glow), ("bands", f.bands), ("wild", f.wild), ("level", sea_level(f.seed, f.cover))] {
        ball.set(k, x.to_variant());
    }
    ball.set("seed", ((f.seed & 0xffff) as i32).to_variant());
    ball.set("pole", turn(b.axis).to_variant());
}
