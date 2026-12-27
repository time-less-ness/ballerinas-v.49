//! `ballerinas draw`: pictures of things, with the small renderer of `picture`.

use crate::picture::*;
use ballerinas_core::atlas::Atlas;
use ballerinas_core::catalogue::library::*;
use ballerinas_core::form::{pen::Pen, recipes::ALL, Pose, World};
use ballerinas_core::place::Place;
use ballerinas_core::seed::*;
use glam::{vec3, Vec3};
use rayon::prelude::*;

/// A row for each item: it stands on some worlds, and it moves on the last one. "recipe:NAME" shows a recipe.
pub fn run(file: &str, args: &[&str]) {
    let l = Library::load();
    let (mut worlds, mut things) = (4, vec![]);
    let mut a = args.iter();
    while let Some(x) = a.next() {
        match *x {
            "--worlds" => worlds = a.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| crate::stop(crate::HELP)),
            x => things.push(match x.strip_prefix("recipe:") {
                Some(r) => l.items.iter().find(|i| i.recipe().name == r).unwrap_or_else(|| crate::stop(&format!("no item uses the recipe {r}"))),
                None => l.find(x).unwrap_or_else(|| crate::stop(&format!("no item {x} with a formula in Rust"))),
            }),
        }
    }
    let size = 320;
    let jobs: Vec<(&Entry, u64)> = things.iter().flat_map(|i| (0..worlds).map(move |w| (*i, w))).collect();
    let pictures: Vec<Picture> = jobs.par_iter().map(|&(i, w)| {
        let world = World::new(seed(&[w + 1]));
        let r = &ALL[i.recipe as usize].make;
        let reach = r.reach(&i.values(&world, 1), i.level());
        let mut pen = Pen::new(reach * 2.0 / size as f32);
        let flyer = r.formula() == "FLYER";
        i.build(&world, 1, if flyer && w + 1 == worlds { Pose::Move(0.0) } else { Pose::Rest }, &mut pen);
        let (turn, above) = match r.formula() { "FLYER" if w + 1 == worlds => (0.9, 0.75), "TERRAIN" => (0.8, 0.5), _ => (0.95, 0.22) };
        picture(&pen.mesh, size, turn, above, glam::vec3(0.42, 0.52, 0.60))
    }).collect();
    things.iter().for_each(|i| println!("L{} {:40} recipe {}", i.lod, i.name, i.recipe().name));
    save(&grid(&pictures, worlds as usize), std::path::Path::new(file));
}

/// Frames in a film: enough to judge a movement, and still quick to look at
const FRAMES: std::ops::RangeInclusive<usize> = 5..=10;

/// One beat of a thing that moves, frame by frame, with one camera for all
pub fn film(file: &str, name: &str, frames: usize) {
    if !FRAMES.contains(&frames) {
        crate::stop(&format!("--frames must be from {} to {}", FRAMES.start(), FRAMES.end()));
    }
    let atlas = Atlas::load();
    let k = *atlas.search(name).first().unwrap_or_else(|| crate::stop(&format!("no item {name} with a formula in Rust")));
    let thing = atlas.thing(k, &Place::random(&atlas, 7, 0), 1);
    if let Some(stride) = thing.walks() {
        return film_walker(file, &thing, &stride, frames);
    }
    let size = 300;
    let meshes: Vec<Pen> = (0..frames).into_par_iter().map(|i| {
        let mut pen = Pen::new(thing.reach() * 2.0 / size as f32);
        thing.build(Pose::Move(i as f32 / frames as f32 / thing.beats()), &mut pen);
        pen
    }).collect();
    let ends = meshes.iter().flat_map(|p| &p.mesh.vertices).fold((Vec3::MAX, Vec3::MIN), |b, v| (b.0.min(v.at), b.1.max(v.at)));
    let pictures: Vec<Picture> = meshes.par_iter().map(|p| picture_in(&p.mesh, ends, size, 0.5, 0.12, vec3(0.42, 0.52, 0.60))).collect();
    println!("{}: {frames} frames of one beat, {:.2} s", thing.entry.name, 1.0 / thing.beats());
    save(&grid(&pictures, frames.div_ceil(2)), std::path::Path::new(file));
}

/// An animal on legs: a row for each of its movements (stand, walk, run, feed, its own, lie), one round each
fn film_walker(file: &str, thing: &ballerinas_core::atlas::Thing, stride: &ballerinas_core::motion::Stride, frames: usize) {
    use ballerinas_core::motion::Move;
    let size = 200;
    let mut rest = Pen::new(thing.reach() * 2.0 / size as f32);
    thing.build(Pose::Rest, &mut rest);
    let jobs: Vec<(Move, usize)> = Move::ALL.iter().flat_map(|m| (0..frames).map(move |i| (*m, i))).collect();
    let meshes: Vec<_> = jobs.par_iter().map(|&(m, i)| {
        let x = i as f32 / frames as f32;
        let mut mesh = ballerinas_core::form::mesh::Mesh { vertices: rest.mesh.vertices.clone(), indices: rest.mesh.indices.clone(), skins: rest.mesh.skins.clone(), joints: rest.mesh.joints.clone() };
        mesh.pose_at(&stride.show(m, x).limbs(), x * stride.round(m));
        mesh
    }).collect();
    let ends = meshes.iter().flat_map(|m| &m.vertices).fold((Vec3::MAX, Vec3::MIN), |b, v| (b.0.min(v.at), b.1.max(v.at)));
    let pictures: Vec<Picture> = meshes.par_iter().map(|m| picture_in(m, ends, size, 1.3, 0.12, vec3(0.42, 0.52, 0.60))).collect();
    println!("{}: rows stand, walk, run, feed, own ({:?}), lie; {frames} frames of one round each. Walk {:.1} m/s, a stride {:.2} s; run {:.1} m/s", thing.entry.name, stride.act, stride.walk, stride.beat(), stride.run);
    save(&grid(&pictures, frames), std::path::Path::new(file));
}
