//! The birds of a land: groups in the air and groups on the ground. The core moves them (`motion`), this draws them.
//!
//! A kind has a flying and a standing mesh, each in 3 steps of detail, and each step is one draw call. Every bird has
//! its own pose: 8 numbers for the bones, next to its transform. So 700 starlings cost 14 000 numbers for a frame.

use super::plants::matrix;
use super::Living;
use crate::render::fade::Bands;
use crate::render::{fill, limbs, Paint, Rigged, Units};
use ballerinas_core::form::bodies::terrain::Ground;
use ballerinas_core::form::pen::Pen;
use ballerinas_core::form::rig::Limbs;
use ballerinas_core::form::Pose;
use ballerinas_core::motion::{self, Show};
use ballerinas_core::seed::*;
use glam::{DVec2, Vec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, Node3D};
use godot::prelude::*;
use rayon::prelude::*;

/// Distances of the 3 meshes, for a bird with a reach of 1 m; after the last it is smaller than a pixel. The fine
/// mesh is only for a bird very near: low poly is the usual look.
const BANDS: [f64; 3] = [8.0, 40.0, 1500.0];
/// One pixel of each mesh, for the same bird: 1.5 to 5 pixels of the screen, so the facets show
const DETAIL: [f32; 3] = [0.012, 0.045, 0.2];
/// Numbers for one bird: transform, look and the rest, phase and the rest
const ROW: usize = 20;
/// When you are farther from a group than this, it moves its home to you, in metres
const LEFT: f32 = 320.0;

/// What Godot has of a kind
struct Kind {
    fly: [Gd<MultiMesh>; 3],
    stand: [Gd<MultiMesh>; 3],
    triangles: [[usize; 3]; 2],
}

/// What moves: apart from the objects of Godot, so that all cores can work
struct Life {
    bands: Bands<3>,
    groups: Vec<motion::Flock>,
    dice: Rng,
}

pub struct Flock {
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
    // birds are all round you: to look for the ends of 700 of them in each frame costs more than it saves
    node.set_custom_aabb(Aabb::new(Vector3::ONE * -3e4, Vector3::ONE * 6e4));
    node.set_cast_shadows_setting(if shadow { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
    parent.add_child(&node);
    m
}

impl Flock {
    /// `trees`: the usual height of the trees, in metres
    pub fn new(parent: &mut Gd<Node3D>, living: &Living, paint: &Paint, form: Ground, centre: DVec2, trees: f32, time: f64) -> Self {
        let floor = |p: Vec2| form.height(centre + p.as_dvec2(), 0.2);
        // the meshes and the first seconds of the groups, on all cores
        let made: Vec<_> = living.birds.par_iter().enumerate().map(|(k, t)| {
            let mesh = |pose: Pose| DETAIL.map(|d| { let mut pen = Pen::new(d * t.reach()); t.build(pose, &mut pen); pen.mesh });
            let s = seed(&[t.entry.plan.item, t.world.seed]);
            let mut lot = Rng::new(s, 3);
            let mut u = || u01(lot.next()) as f32;
            let groups = t.moves().map_or(vec![], |(style, build)| {
                let (air, ground) = motion::Flock::counts(&style, &build);
                // in front of the start, giants farther away
                let at = |far: f32, turn: f32| Vec2::from_angle(0.9 * k as f32 + turn) * far;
                let near = at(5.0 + 7.0 * t.reach() + 1.2 * style.shy, 0.0);
                let sky = at((1.6 * style.roam).min(90.0) + 6.0 * build.span, 0.8 * (u() - 0.5));
                [(ground, true, near), (air, false, sky)].into_iter().filter(|g| g.0 > 0)
                    .map(|(n, feeds, home)| motion::Flock::new(style, build, n, feeds, home, trees, seed(&[s, feeds as u64]), time, &floor)).collect()
            });
            (mesh(Pose::Open), mesh(Pose::Rest), groups, lot, t.reach() as f64)
        }).collect();
        let (kinds, lives) = made.into_iter().map(|(fly, stand, groups, dice, reach)| {
            let bands = Bands(BANDS.map(|b| b * reach));
            let triangles = [&fly, &stand].map(|m| std::array::from_fn(|k| m[k].triangles()));
            let mut put = |meshes: &[ballerinas_core::form::mesh::Mesh; 3]| std::array::from_fn(|k| {
                let mut m = ArrayMesh::new_gd();
                fill(&mut m, &meshes[k], Units(1.0));
                if m.get_surface_count() > 0 {
                    let mut look = paint.rigged(&meshes[k], Units(1.0), Rigged::Each);
                    bands.set(k, &mut look);
                    m.surface_set_material(0, &look);
                }
                many(parent, &m, k < 2)
            });
            (Kind { fly: put(&fly), stand: put(&stand), triangles }, Life { bands, groups, dice })
        }).unzip();
        Flock { form, centre, kinds, lives }
    }

    /// The direction to the first group, for the first look
    pub fn look_from(&self, at: DVec2) -> f32 {
        self.lives.iter().flat_map(|k| &k.groups).next().map_or(0.0, |g| {
            let d = g.home() - (at - self.centre).as_vec2();
            d.y.atan2(d.x).to_degrees()
        })
    }
    pub fn triangles(&self) -> usize {
        self.kinds.iter().flat_map(|k| [(&k.fly, k.triangles[0]), (&k.stand, k.triangles[1])]).flat_map(|(m, t)| m.iter().zip(t)).map(|(m, t)| m.get_instance_count() as usize * t).sum()
    }

    /// `eye`: the height of the eyes
    pub fn update(&mut self, at: DVec2, eye: f32, anchor: DVec2, time: f64) {
        let (form, centre) = (self.form, self.centre);
        let floor = |p: Vec2| form.height(centre + p.as_dvec2(), 0.2);
        let you = (at - centre).as_vec2();
        let eyes = Vec3::new(you.x, eye, you.y);
        let shift = (centre - anchor).as_vec2();
        let rows: Vec<[[Vec<f32>; 3]; 2]> = self.lives.par_iter_mut().map(|k| {
            let mut rows: [[Vec<f32>; 3]; 2] = Default::default();
            for g in &mut k.groups {
                if g.home().distance(you) > LEFT + g.style.roam {
                    // they come to live near you; those that are far enough to be invisible start there
                    let mut u = || u01(k.dice.next()) as f32;
                    let to = you + Vec2::from_angle(u() * std::f32::consts::TAU) * (60.0 + 120.0 * u());
                    g.move_home(to, eyes, k.bands.far() as f32, &floor);
                }
                g.update(time, &floor, Some(eyes));
                for s in g.shows() {
                    let away = s.at.distance(eyes) as f64;
                    for b in k.bands.shown(away, 2.0) {
                        if s.air > 0.0 {
                            put(&mut rows[0][b], &s, &Limbs { there: s.air, ..s.limbs }, shift);
                        }
                        if s.air < 1.0 {
                            put(&mut rows[1][b], &s, &Limbs { there: if s.air > 0.0 { -s.air } else { 1.0 }, ..s.on_foot() }, shift);
                        }
                    }
                }
            }
            rows
        }).collect();
        for (k, rows) in self.kinds.iter_mut().zip(&rows) {
            for (m, r) in k.fly.iter_mut().chain(&mut k.stand).zip(rows.iter().flatten()) {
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

fn put(to: &mut Vec<f32>, s: &Show, l: &Limbs, shift: Vec2) {
    let q = s.turn;
    let t = Transform3D::new(Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w)), Vector3::new(s.at.x + shift.x, s.at.y, s.at.z + shift.y));
    to.extend(matrix(&t));
    let [a, b] = limbs(l);
    to.extend(b);
    to.extend(a);
}
