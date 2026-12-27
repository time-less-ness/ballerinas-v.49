//! The rule: nothing appears, goes away or changes its mesh in one frame. The old and the new share the pixels while
//! they change (see `fade` in skin.gdshader).

use godot::classes::ShaderMaterial;
use godot::prelude::*;

/// Seconds for a change that has no distance
pub const TIME: f32 = 0.35;
/// The part of a distance band in which two meshes share the pixels
const SHARE: f64 = 0.25;

/// Meshes for a thing at different distances: mesh k is for up to `ends[k]` metres. After the last: nothing.
#[derive(Clone, Copy, Debug)]
pub struct Bands<const N: usize>(pub [f64; N]);

impl<const N: usize> Bands<N> {
    /// Where mesh k comes and where it goes: from, to, from, to
    pub fn range(&self, k: usize) -> [f64; 4] {
        let share = |end: f64| [end * (1.0 - SHARE), end];
        let [a, b] = if k == 0 { [-2.0, -1.0] } else { share(self.0[k - 1]) };
        let [c, d] = share(self.0[k]);
        [a, b, c, d]
    }
    /// The meshes that show at a distance, or can show before the eyes have moved by `slack`
    pub fn shown(&self, away: f64, slack: f64) -> impl Iterator<Item = usize> + '_ {
        (0..N).filter(move |&k| { let r = self.range(k); away + slack >= r[0] && away - slack <= r[3] })
    }
    pub fn far(&self) -> f64 {
        self.0[N - 1]
    }
    pub fn set(&self, k: usize, look: &mut Gd<ShaderMaterial>) {
        let r = self.range(k).map(|v| v as f32);
        look.set_shader_parameter("fade_range", &Vector4::new(r[0], r[1], r[2], r[3]).to_variant());
    }
}

/// From 0 to 1 with a soft start and end
pub fn ease(age: f32) -> f32 {
    let x = (age / TIME).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BANDS: Bands<3> = Bands([40.0, 150.0, 750.0]);

    /// What part of the pixels mesh k has: as in the shader
    fn part(k: usize, away: f64) -> f64 {
        let s = |a: f64, b: f64| { let x = ((away - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let r = BANDS.range(k);
        (s(r[0], r[1]) - s(r[2], r[3])).max(0.0)
    }

    #[test]
    fn a_thing_is_always_whole_and_never_jumps() {
        let all = |d: f64| (0..3).map(|k| part(k, d)).sum::<f64>();
        for d in 0..560 {
            assert!((all(d as f64) - 1.0).abs() < 1e-9, "a hole at {d} m");
        }
        assert_eq!(all(750.0), 0.0);
        for k in 0..3 {
            for i in 0..8000 {
                let d = i as f64 * 0.1;
                assert!((part(k, d + 0.1) - part(k, d)).abs() < 0.02, "mesh {k} jumps at {d} m");
            }
        }
    }

    /// A mesh is in the list before any pixel of it shows, for eyes that moved by less than the slack
    #[test]
    fn a_mesh_is_there_before_it_shows() {
        for i in 0..900 {
            let listed: Vec<usize> = BANDS.shown(i as f64, 12.0).collect();
            for moved in [-12.0, -5.0, 0.0, 5.0, 12.0] {
                assert!((0..3).all(|k| part(k, i as f64 + moved) == 0.0 || listed.contains(&k)), "{i} {moved}");
            }
        }
    }
}
