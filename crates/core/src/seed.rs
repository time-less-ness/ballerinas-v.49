//! Seeds (section 3). All numbers come from here, and only from whole-number steps.

pub const GALAXY: u64 = 830007985;
const GOLDEN: u64 = 0x9E3779B97F4A7C15;

/// One step of SplitMix64
#[inline(always)]
pub const fn mix(z: u64) -> u64 {
    let z = z.wrapping_add(GOLDEN);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

#[inline(always)]
pub fn seed(words: &[u64]) -> u64 {
    words.iter().fold(0, |h, w| mix(h ^ w))
}

pub const fn text_hash(s: &str) -> u64 {
    let (b, mut h, mut i) = (s.as_bytes(), 0, 0);
    while i < b.len() {
        h = mix(h ^ b[i] as u64);
        i += 1;
    }
    h
}

#[inline(always)]
pub fn u01(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// The seed of a cell. The exponent (cell size = 10^exponent m) stays when LODs get new numbers.
pub fn cell_seed(frame: u64, exponent: u64, cell: [i64; 3], channel: &str) -> u64 {
    seed(&[GALAXY, frame, exponent, cell[0] as u64, cell[1] as u64, cell[2] as u64, text_hash(channel)])
}

/// The lot of one item (section 3.3): the lowest lot wins. A new item only takes what it wins.
#[inline]
pub fn lot(cell: u64, name: u64, weight: f64) -> f64 {
    -libm::log(1.0 - u01(seed(&[cell, name]))) / weight
}

/// The index of the winner among (hash of the name, weight)
pub fn choose(cell: u64, items: &[(u64, f64)]) -> usize {
    let mut best = (f64::INFINITY, 0);
    for (i, &(name, w)) in items.iter().enumerate() {
        let l = lot(cell, name, w);
        if l < best.0 {
            best = (l, i);
        }
    }
    best.1
}

/// A fast row of numbers for one object: a counter through `mix`
#[derive(Clone, Copy)]
pub struct Rng(u64);

impl Rng {
    /// `use_` keeps the different decisions about one object apart
    #[inline(always)]
    pub const fn new(s: u64, use_: u64) -> Self {
        Rng(s ^ use_.wrapping_mul(0xD6E8FEB86659FD93))
    }
    #[inline(always)]
    pub fn next(&mut self) -> u64 {
        let r = mix(self.0);
        self.0 = self.0.wrapping_add(GOLDEN);
        r
    }
    #[inline(always)]
    pub fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 32) * n as u64 >> 32) as usize
    }
    /// True with the chance p / 2^32
    #[inline(always)]
    pub fn chance(&mut self, p: u32) -> bool {
        (self.next() >> 32) < p as u64
    }
}

/// A chance from 0 to 1 as a part of 2^32
pub const fn part(p: f64) -> u32 {
    (p * 4294967295.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readme_values() {
        // the table of README section 3; devtools/check_docs.py --seeds prints the same
        for (exp, cell, ch, want) in [READ[0], READ[1], READ[2], READ[3]] {
            assert_eq!(cell_seed(0, exp, cell, ch), want);
        }
    }
    const READ: [(u64, [i64; 3], &str, u64); 4] = include!("readme_seeds.in");
}
