//! What there is between the ground and the full galaxy (sections 2 to 7), as numbers. No engine.
//!
//! - `Spot`: a place in the galaxy, exact enough for a planet
//! - `suns`: the stars of each size band
//! - `gas`: clouds, shells and clusters of L2 to L6, from the formulas and the catalogue
//! - `system`: the bodies round a star, at any time
//! - `disc`: the picture of the arms
//! - `ladder`: names for sizes and speeds

pub mod disc;
pub mod gas;
pub mod gas_inputs;
pub mod sight;
pub mod ladder;
pub mod map;
pub mod suns;
pub mod system;

use glam::{dvec3, DVec3};

/// Metres in a light year, and from the Earth to the Sun
pub const LIGHT_YEAR: f64 = 9.4607e15;
pub const AU: f64 = 1.496e11;
/// Metres of one L4 cell
pub const CELL: f64 = 1e17;
/// L4 cells from the corner of the galaxy to its centre
const MIDDLE: i64 = 5000;

/// A place in the galaxy: an L4 cell, and metres from its middle. A 64-bit number alone has steps of 100 km at the rim.
/// The axes are those of the galaxy: z is up out of the disc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub cell: [i64; 3],
    pub at: DVec3,
}

impl Spot {
    pub const CORE: Spot = Spot { cell: [MIDDLE; 3], at: DVec3::splat(-CELL / 2.0) };

    pub fn new(cell: [i64; 3], at: DVec3) -> Self {
        let step = (at / CELL).round();
        let s = step.to_array().map(|v| v as i64);
        Spot { cell: [cell[0] + s[0], cell[1] + s[1], cell[2] + s[2]], at: at - step * CELL }
    }
    /// From light years from the centre
    pub fn from_ly(p: DVec3) -> Self {
        Spot::CORE.plus(p * LIGHT_YEAR)
    }
    pub fn ly(&self) -> DVec3 {
        self.minus(&Spot::CORE) / LIGHT_YEAR
    }
    pub fn plus(&self, metres: DVec3) -> Self {
        Spot::new(self.cell, self.at + metres)
    }
    /// Metres from `other` to this
    pub fn minus(&self, other: &Spot) -> DVec3 {
        let d = [0, 1, 2].map(|k| (self.cell[k] - other.cell[k]) as f64);
        dvec3(d[0], d[1], d[2]) * CELL + (self.at - other.at)
    }
    /// The cell of a level. Its size is 10^`exponent` metres.
    pub fn cell_of(&self, exponent: u32) -> [i64; 3] {
        [0, 1, 2].map(|k| {
            if exponent >= 17 {
                self.cell[k].div_euclid(10i64.pow(exponent - 17))
            } else {
                let n = 10i64.pow(17 - exponent);
                self.cell[k] * n + (((self.at[k] / CELL + 0.5) * n as f64).floor() as i64).clamp(0, n - 1)
            }
        })
    }
    /// The middle of a cell of a level
    pub fn of_cell(exponent: u32, cell: [i64; 3]) -> Self {
        let size = 10f64.powi(exponent as i32);
        if exponent >= 17 {
            let n = 10i64.pow(exponent - 17);
            Spot::new(cell.map(|c| c * n), DVec3::splat((size - CELL) / 2.0))
        } else {
            let n = 10i64.pow(17 - exponent);
            let r = cell.map(|c| (c.rem_euclid(n) as f64 + 0.5) * size - CELL / 2.0);
            Spot { cell: cell.map(|c| c.div_euclid(n)), at: DVec3::from(r) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_is_exact_and_cells_agree() {
        let far = Spot::from_ly(dvec3(41_000.0, -20_500.0, 300.0));
        let near = far.plus(dvec3(3.0, -250.0, 9e15));
        assert!((near.minus(&far) - dvec3(3.0, -250.0, 9e15)).length() < 40.0);
        for e in [16, 17, 18, 19, 20] {
            let c = near.cell_of(e);
            let d = near.minus(&Spot::of_cell(e, c)).abs().max_element();
            assert!(d <= 0.5001 * 10f64.powi(e as i32), "{e}: {d}");
            assert_eq!(Spot::of_cell(e, c).cell_of(e), c);
        }
        assert!(Spot::CORE.ly().length() < 1e-9);
        // the same light years as galaxy.rs
        let c = Spot::of_cell(17, [5210, 6886, 5001]).ly();
        assert!((c.x - (5210.0 - 4999.5) * crate::galaxy::LY).abs() < 0.2, "{c}");
    }
}
