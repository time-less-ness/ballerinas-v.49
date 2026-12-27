//! A small renderer without a graphics card. It is a test tool: it shows what the formulas make.

use ballerinas_core::form::mesh::Mesh;
use ballerinas_core::form::tools::*;
use glam::*;
use rayon::prelude::*;

pub struct Picture {
    pub wide: usize,
    pub high: usize,
    pub rgb: Vec<u8>,
}

/// Draws one mesh, seen from `turn` (radians round it) and `above` (radians)
pub fn picture(mesh: &Mesh, size: usize, turn: f32, above: f32, back: Vec3) -> Picture {
    let ends = mesh.vertices.iter().fold((Vec3::MAX, Vec3::MIN), |b, v| (b.0.min(v.at), b.1.max(v.at)));
    picture_in(mesh, ends, size, turn, above, back)
}

/// The same, but `lo` and `hi` are the ends of what the camera shows: frames of a film need one camera for all
pub fn picture_in(mesh: &Mesh, (lo, hi): (Vec3, Vec3), size: usize, turn: f32, above: f32, back: Vec3) -> Picture {
    let n = size * 2;                                                   // 4 samples for each pixel
    let mid = (lo + hi) * 0.5;
    let eye = vec3(turn.cos() * above.cos(), above.sin(), turn.sin() * above.cos());
    let right = Vec3::Y.cross(eye).normalize();
    let up = eye.cross(right);
    let flat: Vec<Vec3> = mesh.vertices.iter().map(|v| { let d = v.at - mid; vec3(d.dot(right), d.dot(up), d.dot(eye)) }).collect();
    let corners = (0..8).map(|k| { let d = vec3([lo.x, hi.x][k & 1], [lo.y, hi.y][k >> 1 & 1], [lo.z, hi.z][k >> 2]) - mid; vec3(d.dot(right), d.dot(up), d.dot(eye)) });
    let (a, b) = corners.fold((Vec3::MAX, Vec3::MIN), |b, v| (b.0.min(v), b.1.max(v)));
    let scale = n as f32 * 0.92 / (b - a).truncate().max_element().max(1e-9);
    let shift = (a + b) * 0.5;
    let at: Vec<Vec3> = flat.iter().map(|v| vec3((v.x - shift.x) * scale + n as f32 / 2.0, n as f32 / 2.0 - (v.y - shift.y) * scale, v.z)).collect();
    let hits = raster(&mesh.indices, &at, n);
    // a second view from the sun, for shadows
    let sun = (eye * 0.35 + up * 0.9 - right * 0.55).normalize();
    let sx = sun.any_orthonormal_vector();
    let sy = sun.cross(sx);
    let reach = (hi - lo).length() * 0.5 + 1e-9;
    let sn = 1024;
    let to_sun = |p: Vec3| { let d = (p - mid) / reach; vec3((d.dot(sx) + 1.0) * sn as f32 / 2.0, (d.dot(sy) + 1.0) * sn as f32 / 2.0, d.dot(sun)) };
    let shade = raster(&mesh.indices, &mesh.vertices.iter().map(|v| to_sun(v.at)).collect::<Vec<_>>(), sn);

    let colours: Vec<Vec3> = hits.par_iter().enumerate().map(|(i, h)| {
        if h.0 == f32::MIN {
            return back * (1.15 - 0.4 * (i / n) as f32 / n as f32);
        }
        let v = [0, 1, 2].map(|k| &mesh.vertices[mesh.indices[h.1 as usize * 3 + k] as usize]);
        let w = [1.0 - h.2 - h.3, h.2, h.3];
        let p = v[0].at * w[0] + v[1].at * w[1] + v[2].at * w[2];
        let uv = v[0].uv * w[0] + v[1].uv * w[1] + v[2].uv * w[2];
        let mut nn = (v[0].normal * w[0] + v[1].normal * w[1] + v[2].normal * w[2]).normalize_or(eye);
        if nn.dot(eye) < 0.0 {
            nn = -nn;
        }
        let l = mesh.skins[v[0].skin as usize].look(p, uv, nn, nn.dot(eye), 2.0 / scale);
        let s = to_sun(p + nn * reach * 0.006);
        let mut lit = 0.0;
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            let (x, y) = (((s.x + dx) as usize).min(sn - 1), ((s.y + dy) as usize).min(sn - 1));
            lit += 0.25 * (shade[y * sn + x].0 < s.z + 0.012) as i32 as f32;
        }
        let d = nn.dot(sun);
        let sky = lerp(0.20, 0.55, 0.5 + 0.5 * nn.y);
        let half = (sun + eye).normalize();
        let shine = nn.dot(half).max(0.0).powf(2.0 / l.rough.powi(4).max(0.0004)) * (0.05 + 0.6 * l.metal) * (1.2 - l.rough) * 6.0;
        l.colour * (sky * vec3(0.85, 0.95, 1.1) + vec3(2.3, 2.15, 1.9) * (d.max(0.0) * lit + l.through * (-d).max(0.0) * 0.6)) + Vec3::splat(shine * lit) + l.colour * l.glow * 2.0
    }).collect();
    let mut rgb = vec![0; size * size * 3];
    for y in 0..size {
        for x in 0..size {
            let c = (0..4).map(|k| colours[(y * 2 + k / 2) * n + x * 2 + k % 2]).map(|c| c / (c * 0.35 + 0.8)).sum::<Vec3>() / 4.0;
            (0..3).for_each(|k| rgb[(y * size + x) * 3 + k] = (c[k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
        }
    }
    Picture { wide: size, high: size, rgb }
}

/// For each point: (depth, triangle, two weights). A larger depth is nearer.
fn raster(indices: &[u32], at: &[Vec3], n: usize) -> Vec<(f32, u32, f32, f32)> {
    let mut out = vec![(f32::MIN, 0u32, 0.0, 0.0); n * n];
    for (t, i) in indices.chunks_exact(3).enumerate() {
        let [a, b, c] = [at[i[0] as usize], at[i[1] as usize], at[i[2] as usize]];
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        if area.abs() < 1e-9 {
            continue;
        }
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        for y in (lo.y - 0.5).ceil().max(0.0) as usize..((hi.y + 0.5).floor().max(0.0) as usize).min(n) {
            for x in (lo.x - 0.5).ceil().max(0.0) as usize..((hi.x + 0.5).floor().max(0.0) as usize).min(n) {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                let (u, v) = (p.perp_dot((c - a).truncate()) / area, (b - a).truncate().perp_dot(p) / area);
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                    let z = a.z + u * (b.z - a.z) + v * (c.z - a.z);
                    let o = &mut out[y * n + x];
                    if z > o.0 {
                        *o = (z, t as u32, u, v);
                    }
                }
            }
        }
    }
    out
}

/// Puts equal pictures in rows
pub fn grid(p: &[Picture], columns: usize) -> Picture {
    let (w, h) = (p[0].wide, p[0].high);
    let rows = p.len().div_ceil(columns);
    let mut g = Picture { wide: w * columns, high: h * rows, rgb: vec![40; w * columns * h * rows * 3] };
    for (i, q) in p.iter().enumerate() {
        for y in 0..h {
            let to = ((i / columns * h + y) * g.wide + i % columns * w) * 3;
            g.rgb[to..to + w * 3].copy_from_slice(&q.rgb[y * w * 3..(y + 1) * w * 3]);
        }
    }
    g
}

pub fn save(p: &Picture, path: &std::path::Path) {
    let file = std::fs::File::create(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), p.wide as u32, p.high as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&p.rgb).unwrap();
}
