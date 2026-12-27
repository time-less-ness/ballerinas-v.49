//! Letters: plain forms, capitals, and the buffer that a name is written to.

use super::*;

/// Plain letters for one letter: no accents, "ø" is "o"
pub(super) fn flat_char(c: char, out: &mut String) {
    for l in c.to_lowercase() {
        for d in std::iter::once(l).nfd().filter(|d| !is_combining_mark(*d)) {
            match d {
                'ø' => out.push('o'),
                'æ' => out.push_str("ae"),
                'œ' => out.push_str("oe"),
                'ß' => out.push_str("ss"),
                'þ' => out.push_str("th"),
                'ð' | 'đ' | 'ɗ' => out.push('d'),
                'ł' => out.push('l'),
                'ħ' => out.push('h'),
                'ŋ' => out.push_str("ng"),
                'ə' => out.push('e'),
                'ı' => out.push('i'),
                'ɓ' => out.push('b'),
                'ƙ' => out.push('k'),
                '’' | 'ʻ' | 'ʼ' => out.push('\''),
                d => out.push(d),
            }
        }
    }
}

/// Two names are equal if they are equal in this form
pub fn flat(s: &str) -> String {
    let mut out = String::new();
    s.chars().for_each(|c| flat_char(c, &mut out));
    out
}

/// Plain letters, but capitals stay
pub(super) fn plain(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let mut f = String::new();
        flat_char(c, &mut f);
        out += &if c.is_uppercase() { capital(&f) } else { f };
    }
    out
}

pub(super) fn capital(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some('\'') => format!("'{}", capital(c.as_str())),
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Capitals for a word or a few. Articles before it stay small (y-bryn), and so do the Irish letters
/// before a capital (tSleibhe).
pub(super) fn titled(w: &str) -> String {
    let many = w.contains([' ', '-']);
    w.split_inclusive([' ', '-'])
        .map(|p| {
            let short = p.trim_end_matches([' ', '-']).chars().count() < 3;
            if many && short || p.chars().skip(1).any(char::is_uppercase) { p.to_string() } else { capital(p) }
        })
        .collect()
}

/// Where a name is written. It does not grow: a name that is too long is cut.
#[derive(Clone)]
pub struct Buf {
    pub(super) b: [u8; 192],
    pub(super) n: usize,
}

impl Default for Buf {
    fn default() -> Self {
        Buf { b: [0; 192], n: 0 }
    }
}

impl Buf {
    #[inline(always)]
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
    pub fn text(&self) -> &str {
        std::str::from_utf8(self.bytes()).unwrap_or("?")
    }
    /// Copies 16 bytes always, and counts `len` of them: faster than a copy of the exact length
    #[inline(always)]
    pub(super) fn short(&mut self, t: &[u8; 16], len: u8) {
        if self.n + 16 <= self.b.len() {
            self.b[self.n..self.n + 16].copy_from_slice(t);
            self.n += len as usize;
        }
    }
    #[inline]
    pub(super) fn push(&mut self, t: &[u8]) {
        if self.n + t.len() <= self.b.len() {
            self.b[self.n..self.n + t.len()].copy_from_slice(t);
            self.n += t.len();
        }
    }
    /// The letter at `at` becomes a capital
    #[inline(always)]
    pub(super) fn capital(&mut self, at: usize) {
        let c = self.b[at];
        if c.is_ascii_lowercase() && at < self.n {
            self.b[at] = c - 32;
        } else if at < self.n && !c.is_ascii_uppercase() {
            self.capital_rare(at);
        }
    }
    #[cold]
    pub(super) fn capital_rare(&mut self, at: usize) {
        let new = capital(std::str::from_utf8(&self.b[at..self.n]).unwrap_or(""));
        self.n = at;
        self.push(new.as_bytes());
    }
    /// Small letters; only for names without accents
    pub fn lower(&mut self) {
        self.b[..self.n].make_ascii_lowercase();
    }
    pub(super) fn number(&mut self, mut v: u64) {
        let (mut d, mut i) = ([0u8; 20], 20);
        while i == 20 || v > 0 {
            i -= 1;
            d[i] = b'0' + (v % 10) as u8;
            v /= 10;
        }
        self.push(&d[i..]);
    }
}
