//! One thing or some things on a floor. The largest one is about one unit from its middle to its end, for any size
//! from a mite to a mountain. Each mesh is made again when the camera needs more or less detail.

use crate::camera::pixel;
use crate::render::{fade, fill, set_limbs, shader, v3, Paint, Rigged, Units};
use crate::ui::{ACCENT, FAINT};
use ballerinas_core::atlas::Thing;
use ballerinas_core::form::mesh::Mesh;
use ballerinas_core::form::pen::Pen;
use ballerinas_core::form::rig::Limbs;
use ballerinas_core::form::Pose;
use ballerinas_core::motion::{Model, Parade};
use glam::{vec3, Vec3};
use godot::classes::base_material_3d::BillboardMode;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{ArrayMesh, Label3D, MeshInstance3D, Node3D, PlaneMesh, ShaderMaterial};
use godot::prelude::*;
use rayon::prelude::*;

/// How high a thing flies over the floor, in units
const UP: f32 = 0.75;
/// The space for one thing in a row, in units
const STEP: f32 = 2.2;
/// The finest pixel, as a part of the reach: a tree at 2 mm for each leaf would be millions of triangles
const FINEST: [(&str, f32); 3] = [("TREE", 1.0 / 900.0), ("TERRAIN", 1.0 / 700.0), ("", 1.0 / 20000.0)];

/// A thing with its label
pub struct Shown<'a> {
    pub thing: Thing<'a>,
    pub label: String,
}

/// One mesh of a thing
struct Look {
    node: Gd<MeshInstance3D>,
    material: Gd<ShaderMaterial>,
    /// The pixel size that it was made for, in metres
    px: f32,
    flies: bool,
    triangles: usize,
}

impl Look {
    fn fade(&mut self, there: f32, gone: f32) {
        self.material.set_shader_parameter("there", &there.to_variant());
        self.material.set_shader_parameter("gone", &gone.to_variant());
    }
}

struct Exhibit {
    root: Gd<Node3D>,
    label: Gd<Label3D>,
    place: Vec3,
    reach: f32,
    /// Its own unit: in a line-up of mice and giants all have one size
    unit: Units,
    /// The ends of the mesh, in units, on the stage
    ends: (Vec3, Vec3),
    now: Option<Look>,
    /// The mesh before this one, while it fades away
    old: Option<Look>,
    /// Seconds since `now` came
    age: f32,
    /// How it flies, if it can
    model: Option<Model>,
    /// How it walks, if it can: its movements in turn, on the spot
    parade: Option<Parade>,
    /// The label comes with the first mesh
    first: bool,
}

/// A mesh to make
struct Job {
    k: usize,
    px: f32,
    flies: bool,
}

pub struct Stage {
    root: Gd<Node3D>,
    floor: Gd<MeshInstance3D>,
    floor_look: Gd<ShaderMaterial>,
    all: Vec<Exhibit>,
    pub unit: Units,
    /// Width and depth of all, in units
    pub wide: glam::Vec2,
    /// No mesh is on its way
    pub settled: bool,
    /// The things are not at one scale, so the floor is no ruler
    pub same_size: bool,
}

fn square(unit: Units) -> f32 {
    10f32.powf((unit.0 * 0.8).log10().floor())
}

impl Stage {
    pub fn new(parent: &mut Gd<Node3D>) -> Result<Self, String> {
        let mut root = Node3D::new_alloc();
        let mut floor = MeshInstance3D::new_alloc();
        let mut plane = PlaneMesh::new_gd();
        plane.set_size(Vector2::new(400.0, 400.0));
        let mut floor_look = ShaderMaterial::new_gd();
        floor_look.set_shader(&shader("floor")?);
        plane.set_material(&floor_look);
        floor.set_mesh(&plane);
        floor.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        root.add_child(&floor);
        parent.add_child(&root);
        Ok(Stage { root, floor, floor_look, all: vec![], unit: Units(1.0), wide: glam::Vec2::ONE, settled: false, same_size: false })
    }
    pub fn show(&mut self, on: bool) {
        self.root.set_visible(on);
    }
    pub fn labels(&mut self, on: bool) {
        self.all.iter_mut().for_each(|e| e.label.set_visible(on));
    }
    /// The ends of all that is there, in units
    pub fn ends(&self) -> (Vec3, Vec3) {
        self.all.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, e| (a.0.min(e.ends.0), a.1.max(e.ends.1)))
    }
    /// The middle of each thing, and half of its largest size
    pub fn places(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.all.iter().map(|e| ((e.ends.0 + e.ends.1) / 2.0, (e.ends.1 - e.ends.0).max_element() / 2.0))
    }
    /// The size of a small square of the floor, in metres
    pub fn square(&self) -> f32 {
        square(self.unit)
    }
    pub fn triangles(&self) -> usize {
        self.all.iter().flat_map(|e| &e.now).map(|l| l.triangles).sum()
    }

    /// Puts new things on the stage, in rows
    pub fn set(&mut self, things: &[Shown], labels: bool) {
        self.all.drain(..).for_each(|mut e| e.root.queue_free());
        let largest = things.iter().map(|t| t.thing.reach()).fold(1e-12, f32::max);
        self.unit = Units(largest);
        let smallest = things.iter().map(|t| t.thing.reach()).fold(f32::MAX, f32::min);
        self.same_size = largest > 3.0 * smallest;
        let columns = (things.len() as f32 * 1.6).sqrt().ceil().max(1.0) as usize;
        let rows = things.len().div_ceil(columns);
        self.wide = glam::vec2(columns as f32, rows as f32) * STEP;
        for (k, t) in things.iter().enumerate() {
            // the front of a thing is +x, so a row runs along z: the first is at the left, in the row at the back
            let in_row = columns.min(things.len() - k / columns * columns);
            let place = vec3(((k / columns) as f32 - (rows - 1) as f32 / 2.0) * STEP, 0.0, (in_row - 1) as f32 / 2.0 * STEP - (k % columns) as f32 * STEP);
            let mut root = Node3D::new_alloc();
            root.set_position(v3(place));
            let mut label = Label3D::new_alloc();
            label.set_text(&t.label);
            label.set_billboard_mode(BillboardMode::ENABLED);
            label.set_font_size(44);
            label.set_pixel_size(0.0034);
            label.set_outline_size(14);
            // the floor is see-through too: draw the label after it
            label.set_render_priority(10);
            label.set_outline_render_priority(9);
            label.set_modulate(if k == 0 && things.len() > 1 { ACCENT } else { FAINT.lightened(0.7) });
            label.set_position(Vector3::new(1.15, 0.12, 0.0));
            label.set_visible(labels);
            label.set_transparency(1.0);
            root.add_child(&label);
            self.root.add_child(&root);
            self.all.push(Exhibit { root, label, place, reach: t.thing.reach(), unit: if self.same_size { Units(t.thing.reach()) } else { self.unit }, ends: (place, place), model: t.thing.moves().map(|(s, b)| Model::new(s, b, t.thing.me)), parade: t.thing.walks().map(|s| Parade::new(s, t.thing.me)), now: None, old: None, age: 0.0, first: true });
        }
        // the ruler of the floor: a fine line for each 1, 10, 100 ... metres that fits
        let cell = square(self.unit);
        self.floor_look.set_shader_parameter("cell", &(cell / largest).to_variant());
        let ground = things.iter().any(|t| t.thing.entry.recipe().make.formula() == "TERRAIN");
        self.floor.set_visible(!ground);
    }

    /// Makes the meshes that need it. `high` is the height of the window in pixels; `detail` is 1 for one triangle
    /// edge in some pixels, more for less detail. `moves`: the time, if the things move.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, things: &[Shown], paint: &Paint, eye: Vec3, high: f32, detail: f32, moves: Option<f64>, dt: f32) {
        let mut jobs = vec![];
        self.settled = true;
        for (k, (e, t)) in self.all.iter_mut().zip(things).enumerate() {
            e.age += dt;
            let done = e.age >= fade::TIME;
            if let (true, Some(mut old)) = (done, if done { e.old.take() } else { None }) {
                old.node.queue_free();
            }
            let formula = t.thing.entry.recipe().make.formula();
            let finest = FINEST.iter().find(|f| f.0 == formula || f.0.is_empty()).unwrap().1;
            let px = (pixel((eye.distance(e.place) - 0.6).max(0.05), high) * e.unit.0 * detail).max(e.reach * finest);
            let flies = moves.is_some() && (e.model.is_some() || e.parade.is_some());
            // a new mesh when the detail is wrong, or when it starts or stops to fly; but one change at a time
            let change = e.now.as_ref().is_none_or(|l| l.flies != flies || (px / l.px).max(l.px / px) > 1.4);
            self.settled &= done && !change;
            if change && (done || e.now.is_none()) {
                e.old = e.now.take();
                jobs.push(Job { k, px, flies });
            }
        }
        let made: Vec<(Job, Mesh)> = jobs.into_par_iter()
            .map(|j| {
                let mut pen = Pen::new(j.px);
                things[j.k].thing.build(if j.flies { Pose::Open } else { Pose::Rest }, &mut pen);
                (j, pen.mesh)
            })
            .collect();
        for (j, mesh) in made {
            let e = &mut self.all[j.k];
            let mut node = MeshInstance3D::new_alloc();
            let mut shape = ArrayMesh::new_gd();
            fill(&mut shape, &mesh, e.unit);
            let material = paint.rigged(&mesh, e.unit, Rigged::One);
            if shape.get_surface_count() > 0 {
                shape.surface_set_material(0, &material);
            }
            node.set_mesh(&shape);
            // the wings go farther than the open mesh
            node.set_extra_cull_margin(1.0);
            let up = if j.flies && e.model.is_some() { UP } else { 0.0 };
            node.set_position(Vector3::new(0.0, up, 0.0));
            e.root.add_child(&node);
            e.now = Some(Look { node, material, px: j.px, flies: j.flies, triangles: mesh.triangles() });
            e.age = 0.0;
            let place = e.place + Vec3::Y * up;
            let ends = mesh.vertices.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, v| (a.0.min(v.at), a.1.max(v.at)));
            if ends.0.is_finite() {
                e.ends = (place + ends.0 / e.unit.0, place + ends.1 / e.unit.0);
            }
        }
        for e in &mut self.all {
            if let (Some(t), Some(m)) = (moves, &mut e.model) {
                let s = m.update(t);
                for l in e.now.iter_mut().chain(&mut e.old).filter(|l| l.flies) {
                    set_limbs(&mut l.material, &Limbs { there: 1.0, ..s.limbs });
                    let q = s.turn;
                    l.node.set_transform(Transform3D::new(Basis::from_quaternion(Quaternion::new(q.x, q.y, q.z, q.w)), Vector3::new(0.0, UP, 0.0) + v3(s.at / e.unit.0)));
                }
            }
            if let (Some(t), Some(p)) = (moves, &mut e.parade) {
                let s = p.update(t);
                for l in e.now.iter_mut().chain(&mut e.old).filter(|l| l.flies) {
                    set_limbs(&mut l.material, &s.limbs);
                }
            }
            let k = fade::ease(e.age);
            if let Some(l) = &mut e.now {
                l.fade(k, 0.0);
            }
            match &mut e.old {
                Some(l) => l.fade(1.0, k),
                None if e.first => {
                    e.label.set_transparency(1.0 - k);
                    e.first = k < 1.0;
                }
                None => {}
            }
        }
    }
}
