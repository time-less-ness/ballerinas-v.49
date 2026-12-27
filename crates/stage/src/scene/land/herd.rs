//! The animals on legs of a land: herds, packs and crowds. The core moves them (`motion::Herd`), this draws them.
//!
//! A kind has one mesh in 3 steps of detail, each one draw call. Every animal has its own pose: 8 numbers next to its
//! transform (phase, power, gait, rest in the custom data; look, down, act, there in the colour). The graphics card
//! bends the mesh (`walker` in skin.gdshader).

use super::plants::matrix;
use super::Living;
use crate::render::fade::Bands;
use crate::render::{fill, limbs, Paint, Rigged, Units};
use ballerinas_core::form::bodies::terrain::Ground;
use ballerinas_core::form::pen::Pen;
use ballerinas_core::form::Pose;
use ballerinas_core::motion::{self, Show};
use ballerinas_core::seed::*;
use glam::{DVec2, Vec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, Node3D};
use godot::prelude::*;
use rayon::prelude::*;

/// Distances of the 3 meshes, for an animal with a reach of 1 m; after the last it is smaller than a pixel
const BANDS: [f64; 3] = [10.0, 45.0, 1200.0];
/// One pixel of each mesh, for the same animal: low poly is the usual look
const DETAIL: [f32; 3] = [0.012, 0.04, 0.16];
/// Numbers for one animal: transform, look and the rest, phase and the rest
const ROW: usize = 20;
/// When you are farther from a group than this, it moves its home to you, in metres
const LEFT: f32 = 300.0;

struct Kind {
    meshes: [Gd<MultiMesh>; 3],
    triangles: [usize; 3],
}

/// What moves: apart from the objects of Godot, so that all cores can work
struct Life {
    bands: Bands<3>,
    group: motion::Herd,
    dice: Rng,
}

pub struct Herds {
    form: Ground,
    centre: DVec2,
    kinds: Vec<Kind>,
    lives: Vec<Life>,
}

fn many(parent: &mut Gd<Node3D>, mesh: &Gd<ArrayMesh>, shadow: bool) -> Gd<MultiMesh> {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(TransformFormat::TRANSFORM_3D);
    m.set_use_colors(true);
    m.set_use_custom_data(true);
    m.set_mesh(mesh);
    let mut node = MultiMeshInstance3D::new_alloc();
    node.set_multimesh(&m);
    node.set_custom_aabb(Aabb::new(Vector3::ONE * -3e4, Vector3::ONE * 6e4));
    node.set_cast_shadows_setting(if shadow { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
    parent.add_child(&node);
    m
}

impl Herds {
    /// `ground`: the colour of the ground at a foot, so the feet go into it with no line
    pub fn new(parent: &mut Gd<Node3D>, living: &Living, paint: &Paint, form: Ground, centre: DVec2, ground: Vector3, time: f64) -> Self {
        let floor = |p: Vec2| form.height(centre + p.as_dvec2(), 0.2);
        let made: Vec<_> = living.walkers.par_iter().enumerate().map(|(k, t)| {
            let meshes = DETAIL.map(|d| { let mut pen = Pen::new(d * t.reach()); t.build(Pose::Open, &mut pen); pen.mesh });
            let s = seed(&[t.entry.plan.item, t.world.seed, 11]);
            let lot = Rng::new(s, 5);
            let stride = t.walks().expect("a walker");
            // in front of the start, round it; large ones farther away
            let far = 7.0 + 6.0 * t.reach() + 0.25 * stride.habit.shy.min(25.0);
            let home = Vec2::from_angle(0.15 + 1.1 * k as f32) * far;
            let group = motion::Herd::new(stride, motion::Herd::count(&stride), home, s, time, &floor);
            (meshes, group, lot, t.reach())
        }).collect();
        let (kinds, lives) = made.into_iter().map(|(meshes, group, dice, reach)| {
            let bands = Bands(BANDS.map(|b| b * reach as f64));
            let triangles = std::array::from_fn(|k| meshes[k].triangles());
            let put = |k: usize, parent: &mut Gd<Node3D>| {
                let mut m = ArrayMesh::new_gd();
                fill(&mut m, &meshes[k], Units(1.0));
                if m.get_surface_count() > 0 {
                    let mut look = paint.rigged(&meshes[k], Units(1.0), Rigged::Each);
                    bands.set(k, &mut look);
                    // the feet stand in the ground and take its colour
                    look.set_shader_parameter("touch", &(0.035 * reach).max(0.004).to_variant());
                    look.set_shader_parameter("ground_colour", &ground.to_variant());
                    m.surface_set_material(0, &look);
                }
                many(parent, &m, k < 2)
            };
            let meshes = [put(0, parent), put(1, parent), put(2, parent)];
            (Kind { meshes, triangles }, Life { bands, group, dice })
        }).unzip();
        Herds { form, centre, kinds, lives }
    }

    /// The direction to the first group, for the first look
    pub fn look_from(&self, at: DVec2) -> Option<f32> {
        self.lives.first().map(|k| {
            let d = k.group.home() - (at - self.centre).as_vec2();
            d.y.atan2(d.x).to_degrees()
        })
    }
    pub fn triangles(&self) -> usize {
        self.kinds.iter().flat_map(|k| k.meshes.iter().zip(k.triangles)).map(|(m, t)| m.get_instance_count() as usize * t).sum()
    }

    /// `eye`: the height of the eyes
    pub fn update(&mut self, at: DVec2, eye: f32, anchor: DVec2, time: f64) {
        let (form, centre) = (self.form, self.centre);
        let floor = |p: Vec2| form.height(centre + p.as_dvec2(), 0.2);
        let you = (at - centre).as_vec2();
        let eyes = Vec3::new(you.x, eye, you.y);
        let shift = (centre - anchor).as_vec2();
        let rows: Vec<[Vec<f32>; 3]> = self.lives.par_iter_mut().map(|k| {
            let mut rows: [Vec<f32>; 3] = Default::default();
            let g = &mut k.group;
            if g.home().distance(you) > LEFT {
                let mut u = || u01(k.dice.next()) as f32;
                let to = you + Vec2::from_angle(u() * std::f32::consts::TAU) * (50.0 + 100.0 * u());
                g.move_home(to, eyes, k.bands.far() as f32, &floor);
            }
            g.update(time, &floor, Some(eyes));
            for (s, size) in g.shows().zip(g.sizes()) {
                let away = s.at.distance(eyes) as f64;
                for b in k.bands.shown(away, 2.0) {
                    put(&mut rows[b], &s, size, shift);
                }
            }
            rows
        }).collect();
        for (k, rows) in self.kinds.iter_mut().zip(&rows) {
            for (m, r) in k.meshes.iter_mut().zip(rows) {
                let n = (r.len() / ROW) as i32;
                if m.get_instance_count() != n {
                    m.set_instance_count(n);
                }
                if n > 0 {
                    m.set_buffer(&PackedFloat32Array::from(r.as_slice()));
                }
            }
        }
    }
}

fn put(to: &mut Vec<f32>, s: &Show, size: f32, shift: Vec2) {
    let q = s.turn;
    let basis = Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w)).scaled(Vector3::ONE * size);
    let t = Transform3D::new(basis, Vector3::new(s.at.x + shift.x, s.at.y, s.at.z + shift.y));
    to.extend(matrix(&t));
    let [a, b] = limbs(&s.limbs);
    to.extend(b);
    to.extend(a);
}
