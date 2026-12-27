//! Single large feathers.

use super::super::pen::*;
use super::super::tools::*;
use glam::*;

/// One feather as a curved card. It starts at the origin and lies along +x; `across` is its width, `droop` bends
/// the tip down, `point` from 0 (round) to 1 (sharp).
pub fn feather(pen: &mut Pen, len: f32, across: f32, droop: f32, point: f32, side: f32) {
    if !pen.shows(across) && !pen.shows(len * 0.5) {
        return;
    }
    let nu = pen.steps(len, 1.2).clamp(4, 12);
    let nv = if pen.shows(across * 0.3) { 4 } else { 2 };
    let end = lerp(6.0, 1.6, point);
    pen.sheet(nu, nv, false, |u, v| {
        let half = across * 0.5 * (0.35 + 0.65 * ss(0.0, 0.25, u)) * (1.0 - u.powf(end)).max(0.0).sqrt();
        let y = v * 2.0 - 1.0;
        vec3(len * u, -droop * len * u * u - across * 0.16 * y * y, half * y + side * len * u * u)
    });
}
