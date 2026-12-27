//! Weighted choice with one random number, and whole numbers read as pieces (names that are never equal).

use super::*;

/// One cell of an alias table: `id` below the cut, `other` above it. One random number makes a choice,
/// for a table of any size.
#[derive(Clone, Copy)]
pub(super) struct Cell {
    pub(super) cut: u32,
    pub(super) id: u16,
    pub(super) other: u16,
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Span {
    pub(super) start: u32,
    pub(super) len: u32,
}

impl Span {
    #[inline(always)]
    pub(super) fn of<T>(self, v: &[T]) -> &[T] {
        &v[self.start as usize..(self.start + self.len) as usize]
    }
}

pub(super) fn alias(rows: &[(u16, f64)], cells: &mut Vec<Cell>) -> Span {
    let span = Span { start: cells.len() as u32, len: rows.len() as u32 };
    let total: f64 = rows.iter().map(|r| r.1).sum();
    let mut p: Vec<f64> = rows.iter().map(|r| r.1 / total * rows.len() as f64).collect();
    let mut out: Vec<Cell> = rows.iter().map(|r| Cell { cut: u32::MAX, id: r.0, other: r.0 }).collect();
    let (mut small, mut large): (Vec<usize>, Vec<usize>) = (0..rows.len()).partition(|&i| p[i] < 1.0);
    while let (Some(&s), Some(&l)) = (small.last(), large.last()) {
        small.pop();
        out[s].cut = part(p[s]);
        out[s].other = rows[l].0;
        p[l] -= 1.0 - p[s];
        if p[l] < 1.0 {
            large.pop();
            small.push(l);
        }
    }
    cells.extend(out);
    span
}

#[inline(always)]
pub(super) fn pick(cells: &[Cell], r: &mut Rng) -> u16 {
    choose_cell(cells, r.next())
}

/// Bits 43 to 63 choose the cell, bits 11 to 42 the side of the cut. The low bits are free for the caller.
#[inline(always)]
pub(super) fn choose_cell(cells: &[Cell], x: u64) -> u16 {
    let c = cells[((x >> 43) * cells.len() as u64 >> 21) as usize];
    let first = ((x >> 11) as u32) < c.cut;
    std::hint::select_unpredictable(first, c.id, c.other)
}

/// Reads a whole number (0 <= code < size) as pieces. Each piece takes a share of the numbers as large as
/// its weight. Different codes give different pieces, or leave different numbers over.
pub(super) struct Reader {
    pub(super) code: u64,
    pub(super) lo: u64,
    pub(super) hi: u64,
}

impl Reader {
    /// The place in 0..total that the code points at
    #[inline(always)]
    pub(super) fn at(&self, total: u64) -> u64 {
        (self.code - self.lo) * total / (self.hi - self.lo)
    }
    /// Take the part a..b of 0..total
    #[inline(always)]
    pub(super) fn take(&mut self, a: u64, b: u64, total: u64) {
        let n = self.hi - self.lo;
        self.hi = self.lo + (n * b).div_ceil(total);
        self.lo += (n * a).div_ceil(total);
    }
}

/// Rows with running sums: row k has the numbers sums[k - 1]..sums[k]
#[derive(Default)]
pub(super) struct Sums(pub(super) Vec<(u64, u16)>);

impl Sums {
    pub(super) fn new(rows: &[(u16, u64)]) -> Self {
        let mut t = 0;
        Sums(rows.iter().map(|&(id, w)| { t += w; (t, id) }).collect())
    }
    pub(super) fn total(&self) -> u64 {
        self.0.last().map_or(0, |r| r.0)
    }
    /// (from, to, id) of the row that has x
    #[inline]
    pub(super) fn find(&self, x: u64) -> (u64, u64, u16) {
        let k = self.0.partition_point(|r| r.0 <= x);
        (if k > 0 { self.0[k - 1].0 } else { 0 }, self.0[k].0, self.0[k].1)
    }
    pub(super) fn read(&self, r: &mut Reader) -> u16 {
        let (a, b, id) = self.find(r.at(self.total()));
        r.take(a, b, self.total());
        id
    }
}
