//! `ballerinas forms`: every item with a formula in Rust must give a good mesh, quickly.

use ballerinas_core::catalogue::library::Library;
use rayon::prelude::*;
use std::time::Instant;

/// `ballerinas forms`: how many items have a formula in Rust, if all meshes are good, and the speed
pub fn check() -> bool {
    use ballerinas_core::form::{pen::Pen, recipes::ALL, Pose, World};
    let t = Instant::now();
    let l = Library::load();
    println!("{} recipes; {} items have one, {} wait for their formula; loaded in {:.0} ms", ALL.len(), l.items.len(), l.waiting, t.elapsed().as_secs_f64() * 1e3);
    let mut bad = l.faults.clone();
    let mut used = vec![0; ALL.len()];
    l.items.iter().for_each(|i| used[i.recipe as usize] += 1);
    bad.extend(ALL.iter().zip(&used).filter(|u| *u.1 == 0).map(|u| format!("no item uses the recipe {}", u.0.name)));
    let world = World::new(1);
    // all items at the size of 200 pixels, and of 10: far meshes are coarse, and a coarse mesh must be clean too.
    // A triangle of no area has no true normal: its pixel can be NaN, and the glow makes it a flash.
    bad.par_extend(l.items.par_iter().flat_map_iter(|i| [100.0, 5.0].map(|high| {
        let reach = i.recipe().make.reach(&i.values(&world, 1), i.level());
        let mut pen = Pen::new(reach / high);
        i.build(&world, 1, Pose::Move(0.3), &mut pen);
        let m = &pen.mesh;
        let far = m.vertices.iter().map(|v| v.at.length()).fold(0.0, f32::max) / reach;
        let flat = m.indices.chunks_exact(3).filter(|t| {
            let [a, b, c] = [0, 1, 2].map(|k| m.vertices[t[k] as usize].at);
            (b - a).cross(c - a).length() <= 1e-12 * reach * reach
        }).count();
        let ok = !m.indices.is_empty() && m.vertices.iter().all(|v| v.at.is_finite() && (v.normal.length() - 1.0).abs() < 0.01) && far < 12.0 && flat == 0;
        (!ok).then(|| format!("{} at {} px: {} triangles, {flat} with no area, reach {far:.1}", i.name, 2.0 * high, m.triangles()))
    }).into_iter().flatten()));
    for formula in ["FLYER", "WALKER", "TREE", "TERRAIN", "GRASS", "FROND", "SUCCULENT", "FLOWER", "FUNGUS", "VINE"] {
        let some: Vec<_> = l.items.iter().filter(|i| i.recipe().make.formula() == formula).take(400).collect();
        let t = Instant::now();
        let s: f32 = some.iter().map(|i| i.values(&world, 1)[0]).sum();
        print!("{formula:8} inputs {:5.2} us", t.elapsed().as_secs_f64() * 1e6 / some.len() as f64);
        for high in [500.0, 100.0, 20.0, 5.0] {
            let mut pen = Pen::new(1.0);
            let (mut n, t) = (0, Instant::now());
            for i in &some {
                pen.reset(2.0 * i.recipe().make.reach(&i.values(&world, 1), i.level()) / high);
                i.build(&world, 1, Pose::Move(0.3), &mut pen);
                n += pen.mesh.triangles();
            }
            print!("   {high} px: {:7} triangles {:7.0} us", n / some.len(), t.elapsed().as_secs_f64() * 1e6 / some.len() as f64);
        }
        println!("{}", if s < 0.0 { "!" } else { "" });
    }
    bad.iter().take(40).for_each(|b| println!("BAD  {b}"));
    println!("{}", if bad.is_empty() { "all ok".into() } else { format!("{} faults", bad.len()) });
    bad.is_empty()
}
