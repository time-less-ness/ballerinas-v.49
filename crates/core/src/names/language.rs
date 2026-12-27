//! One language as compact tables.

use super::*;

pub(super) struct Piece {
    pub(super) text: [u8; 16],
    pub(super) len: u8,
    /// A run of vowels
    pub(super) soft: bool,
    /// Some of its letters can change to another alphabet
    pub(super) swaps: bool,
    pub(super) hash: u64,
    /// The ways to write it, with accents
    pub(super) looks: Span,
}

/// What can follow one piece: often a piece that followed it in a real name (`near`), and sometimes any
/// common piece of the language
#[derive(Clone, Default)]
pub(super) struct After {
    pub(super) near: Span,
    pub(super) p_near: u32,
    /// The most common one
    pub(super) top: u16,
}

/// The same as `After`, in the form that `Reader` needs
#[derive(Default)]
pub(super) struct AfterSums {
    pub(super) near: Sums,
    /// Rows of the common table that are in `near` already: (from, width), in order
    pub(super) gone: Vec<(u64, u64)>,
    pub(super) gone_width: u64,
}

/// A word of the language in four forms: as the start of a name or inside it, with accents or plain
#[derive(Clone, Copy)]
pub(super) struct Form(pub(super) [(u32, u16); 4]);

pub(super) enum Bit {
    Fixed(Form),
    Name { start: bool },
    Given { start: bool },
    Surname { start: bool },
    /// `thing`: this slot says what the thing is
    Word { from: Source, bound: bool, joined: bool, start: bool, thing: bool },
}

#[derive(Clone, Copy)]
pub(super) enum Source {
    One(u16),
    Group(u8),
    /// Slots of a name for a type: the thing itself, how it looks, what it belongs to
    Thing,
    Look,
    Of,
}

pub(super) struct Pattern {
    pub(super) bits: Vec<Bit>,
    /// The fixed words say what the thing is: one bit for each place word
    pub(super) says: u128,
    /// Fits everything: it says nothing, or it has a `thing` slot
    pub(super) free: bool,
    /// An adjective comes before its noun, so the noun must be known first
    pub(super) late: bool,
}

pub struct Lang {
    pub name: String,
    pub(super) pieces: Vec<Piece>,
    pub(super) cells: Vec<Cell>,
    pub(super) first: Span,
    /// [middle, last][soft]: common pieces
    pub(super) common: [[Span; 2]; 2],
    /// [piece before][middle, last]
    pub(super) after: Vec<[After; 2]>,
    pub(super) lengths: [Span; LENGTHS],
    /// Can a word end on [a consonant, a vowel]
    pub(super) last_ok: [bool; 2],
    pub(super) looks: Vec<([u8; 24], u8)>,
    pub(super) swaps: Vec<(String, String)>,
    /// Marks of the real names, open addressing
    pub(super) known: Vec<u32>,
    // for L1 and L2
    pub(super) first_sums: Sums,
    pub(super) common_sums: [[Sums; 2]; 2],
    pub(super) after_sums: [Vec<AfterSums>; 2],
    pub(super) end_sums: Sums,
    /// Endings that belong to this language only, as pieces
    pub ends: Vec<Vec<u16>>,
    // names with a meaning
    pub(super) text: String,
    pub(super) forms: Vec<Form>,
    /// [concept][bound][joined]
    pub(super) words: Vec<[[Span; 2]; 2]>,
    pub(super) given: Span,
    pub(super) surnames: Span,
    pub(super) patterns: Vec<Pattern>,
    pub(super) pattern_cells: Span,
    pub(super) types: Vec<(Vec<Bit>, bool)>,
    pub(super) type_cells: Span,
    /// [form]: 0 masculine, 1 feminine, 2 neuter. Empty if the adjectives of the language do not change.
    pub(super) gender: Vec<u8>,
    /// [form][feminine, neuter]: the form of an adjective
    pub(super) agree: Vec<[u32; 2]>,
}

/// The pieces of a name. The planets of a star start from its stem.
#[derive(Clone, Copy)]
pub struct Stem {
    pub(super) piece: [u16; 40],
    pub(super) n: u8,
    /// Where each word ends
    pub(super) end: [u8; 4],
    pub(super) words: u8,
}

impl Stem {
    pub(super) const EMPTY: Stem = Stem { piece: [0; 40], n: 0, end: [0; 4], words: 0 };
    #[inline(always)]
    pub(super) fn push(&mut self, p: u16) {
        self.piece[self.n as usize & 31] = p;
        self.n += 1;
    }
    #[inline(always)]
    pub(super) fn close(&mut self) {
        self.end[self.words as usize & 3] = self.n;
        self.words += 1;
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
}

pub(super) struct Common<'a> {
    pub(super) groups: &'a [(String, Vec<u16>)],
    pub(super) concept: &'a HashMap<String, u16>,
    pub(super) place: &'a HashMap<String, u8>,
    pub(super) group_of: &'a [u8],
}

impl Common<'_> {
    pub(super) fn of_group(&self, concept: &str) -> &str {
        let id = self.concept[concept];
        &self.groups[self.group_of[id as usize] as usize].0
    }
}

pub(super) fn list<'a>(v: &'a Value, k: &str) -> impl Iterator<Item = &'a str> {
    v[k].as_array().into_iter().flatten().filter_map(Value::as_str)
}

impl Lang {
    pub(super) fn new(d: &Value, ends: &Value, c: &Common) -> Self {
        let name = d["name"].as_str().unwrap().to_string();
        let mut vowels: Vec<char> = "aeiou".chars().collect();
        vowels.extend(d["vowels"].as_str().unwrap_or("").chars().filter(|c| *c != ' '));

        // cut the real names into pieces and count them
        let (mut ids, mut texts): (HashMap<String, u16>, Vec<(String, bool)>) = Default::default();
        let mut looks: Vec<BTreeMap<String, u64>> = vec![];
        let mut cut = |word: &str, looks: &mut Vec<BTreeMap<String, u64>>, w: u64| -> Vec<u16> {
            let mut runs: Vec<(String, String, bool)> = vec![];
            for ch in word.chars() {
                let mut p = String::new();
                flat_char(ch, &mut p);
                let Some(f) = p.chars().next() else { continue };
                let soft = vowels.contains(&f);
                match runs.last_mut() {
                    Some(r) if r.2 == soft && r.0.len() + p.len() <= 16 => {
                        r.0 += &p;
                        r.1.push(ch);
                    }
                    _ => runs.push((p, ch.to_string(), soft)),
                }
            }
            runs.into_iter()
                .map(|(p, look, soft)| {
                    let id = *ids.entry(p.clone()).or_insert_with(|| {
                        texts.push((p, soft));
                        looks.push(BTreeMap::new());
                        texts.len() as u16 - 1
                    });
                    if w > 0 {
                        *looks[id as usize].entry(look).or_default() += w;
                    }
                    id
                })
                .collect()
        };
        // counts x 10, because the last piece of a word counts a tenth in the middle
        type Count = BTreeMap<u16, u64>;
        let mut first = Count::new();
        let mut after: [BTreeMap<u16, Count>; 2] = Default::default();
        let mut common: [Vec<Count>; 2] = [vec![Count::new(); 2], vec![Count::new(); 2]];
        let mut length: BTreeMap<usize, u64> = BTreeMap::new();
        let mut known = vec![];
        for (key, w) in [("places", 3), ("given", 1)] {
            for real in list(d, key) {
                let mut h = 0;
                for word in real.to_lowercase().split([' ', '-']).filter(|w| !w.is_empty()) {
                    let ps = cut(word, &mut looks, w);
                    h = ps.iter().fold(h, |h, p| known_step(h, *p));
                    h = known_step(h, NONE);
                    if ps.len() < 2 {
                        continue;
                    }
                    *length.entry(ps.len()).or_default() += w;
                    *first.entry(ps[0]).or_default() += w * 10;
                    for i in 1..ps.len() {
                        let (p, last) = (ps[i], (i == ps.len() - 1) as usize);
                        let soft = (i % 2 == 0) == is_soft(&vowels, word);
                        *after[last].entry(ps[i - 1]).or_default().entry(p).or_default() += w * 10;
                        *common[last][soft as usize].entry(p).or_default() += w * 10;
                        if last == 1 {
                            *common[0][soft as usize].entry(p).or_default() += w;
                        }
                    }
                }
                known.push(h);
            }
        }
        let ends: Vec<Vec<u16>> = list(ends, &name).map(|e| cut(e, &mut looks, 0)).collect();

        let sorted = |c: &Count| -> Vec<(u16, u64)> {
            let mut v: Vec<_> = c.iter().map(|(k, w)| (*k, *w)).collect();
            v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| texts[a.0 as usize].0.cmp(&texts[b.0 as usize].0)));
            v
        };
        let mut l = Lang {
            name,
            pieces: vec![],
            cells: vec![],
            first: Span::default(),
            common: Default::default(),
            after: vec![Default::default(); texts.len()],
            lengths: Default::default(),
            last_ok: [0, 1].map(|s| !common[1][s].is_empty()),
            looks: vec![],
            swaps: d["swaps"].as_object().into_iter().flatten().map(|(a, b)| (a.clone(), b.as_str().unwrap().to_string())).collect(),
            known: vec![],
            first_sums: Sums::new(&sorted(&first)),
            common_sums: Default::default(),
            after_sums: [0, 1].map(|_| texts.iter().map(|_| AfterSums::default()).collect()),
            end_sums: Sums::new(&(0..ends.len()).map(|k| (k as u16, 1_000_000 / (k as u64 + 3))).collect::<Vec<_>>()),
            ends,
            text: String::new(),
            forms: vec![],
            words: vec![],
            given: Span::default(),
            surnames: Span::default(),
            patterns: vec![],
            pattern_cells: Span::default(),
            types: vec![],
            type_cells: Span::default(),
            gender: vec![],
            agree: vec![],
        };
        let float = |v: &[(u16, u64)]| v.iter().map(|&(i, w)| (i, w as f64)).collect::<Vec<_>>();
        l.first = alias(&float(&sorted(&first)), &mut l.cells);
        for u in 0..2 {
            for s in 0..2 {
                // the common pieces count 3, and those that followed this piece 1500 more
                let rows: Vec<_> = sorted(&common[u][s]).into_iter().map(|(i, w)| (i, w * 3)).collect();
                l.common[u][s] = alias(&float(&rows), &mut l.cells);
                l.common_sums[u][s] = Sums::new(&rows);
            }
            for p in 0..texts.len() {
                let soft = !texts[p].1 as usize;
                let base = l.common_sums[u][soft].total();
                let near = after[u].get(&(p as u16)).map(&sorted).unwrap_or_default();
                let weight = 1500 * near.iter().map(|r| r.1).sum::<u64>();
                l.after[p][u] = After {
                    near: alias(&float(&near), &mut l.cells),
                    p_near: part(weight as f64 / (weight + base).max(1) as f64),
                    top: near.first().map(|r| r.0).or(l.common_sums[u][soft].0.first().map(|r| r.1)).unwrap_or(NONE),
                };
                let a = &mut l.after_sums[u][p];
                let mut rows = vec![];
                let mut from = 0;
                for &(to, id) in &l.common_sums[u][soft].0 {
                    if let Some(r) = near.iter().find(|r| r.0 == id) {
                        rows.push((id, r.1 * 1500 + to - from));
                        a.gone.push((from, to - from));
                        a.gone_width += to - from;
                    }
                    from = to;
                }
                rows.sort_by_key(|r| (std::cmp::Reverse(r.1), r.0));
                a.near = Sums::new(&rows);
            }
        }
        for (k, slot) in l.lengths.iter_mut().enumerate() {
            let (least, most) = RULES.get(k).map_or((3, 5), |r| (r.least, r.most));
            let ok: Vec<_> = length.iter().filter(|(n, _)| (2..=most).contains(*n)).map(|(n, w)| (*n as u16, *w as f64)).collect();
            let mut long: Vec<_> = ok.iter().copied().filter(|r| r.0 as usize >= least).collect();
            if long.is_empty() {
                let max = ok.iter().map(|r| r.0).max().unwrap();
                long = ok.iter().copied().filter(|r| r.0 + 1 >= max).collect();
            }
            *slot = alias(&long, &mut l.cells);
        }
        for (i, (t, soft)) in texts.iter().enumerate() {
            let mut text = [0; 16];
            text[..t.len()].copy_from_slice(t.as_bytes());
            let start = l.looks.len() as u32;
            // a look is there once for each time that it was seen, up to 64
            let all: u64 = looks[i].values().sum();
            for (k, w) in looks[i].iter().filter(|(k, _)| k.len() <= 24) {
                let mut b = [0; 24];
                b[..k.len()].copy_from_slice(k.as_bytes());
                for _ in 0..(w * 64).div_ceil(all.max(64)) {
                    l.looks.push((b, k.len() as u8));
                }
            }
            l.pieces.push(Piece {
                text,
                len: t.len() as u8,
                soft: *soft,
                swaps: l.swaps.iter().any(|(a, _)| t.contains(a.as_str())),
                hash: text_hash(t),
                looks: Span { start, len: l.looks.len() as u32 - start },
            });
        }
        let size = (known.len() * 2).next_power_of_two();
        l.known = vec![0; size];
        for h in known {
            let mut i = h as usize & (size - 1);
            while l.known[i] != 0 {
                i = (i + 1) & (size - 1);
            }
            l.known[i] = (h >> 32) as u32 | 1;
        }
        l.read_words(d, c);
        l
    }

    pub(super) fn form(&mut self, start: &str, inner: &str) -> Form {
        Form([start.to_string(), inner.to_string(), plain(start), plain(inner)].map(|s| {
            let at = self.text.len() as u32;
            self.text += &s;
            (at, s.len() as u16)
        }))
    }

    pub(super) fn add_forms(&mut self, words: &[String]) -> Span {
        let start = self.forms.len() as u32;
        for w in words {
            let f = self.form(&titled(w), &w.to_lowercase());
            self.forms.push(f);
        }
        Span { start, len: words.len() as u32 }
    }

    /// The words with a meaning, and the patterns
    pub(super) fn read_words(&mut self, d: &Value, c: &Common) {
        self.words = vec![[[Span::default(); 2]; 2]; c.concept.len()];
        for (k, &id) in c.concept {
            let free: Vec<String> = list(&d["words"], k).map(str::to_string).collect();
            let bound: Vec<String> = list(&d["bound"], k).map(str::to_string).collect();
            for (b, forms) in [&free, if bound.is_empty() { &free } else { &bound }].into_iter().enumerate() {
                if b == 1 && bound.is_empty() {
                    self.words[id as usize][1] = self.words[id as usize][0];
                    continue;
                }
                let mut joined: Vec<String> = forms.iter().filter(|f| !f.contains(' ')).cloned().collect();
                if joined.is_empty() {
                    joined = forms.iter().map(|f| f.replace(' ', "")).collect();
                }
                let all = self.add_forms(forms);
                let one = if joined == *forms { all } else { self.add_forms(&joined) };
                self.words[id as usize][b] = [all, one];
            }
        }
        let names = |k| list(d, k).map(capital).collect::<Vec<_>>();
        self.given = self.add_forms(&names("given"));
        self.surnames = self.add_forms(&names("surnames"));

        if d["genders"].is_object() {
            self.read_genders(d, c);
        }
        for key in ["patterns", "types"] {
            let mut weights = vec![];
            for (i, p) in d[key].as_array().unwrap_or_else(|| panic!("{}: no {key}", self.name)).iter().enumerate() {
                weights.push((i as u16, p[0].as_f64().unwrap()));
                let (bits, says) = self.read_pattern(p[1].as_str().unwrap(), &p[2], key == "types", c);
                let slot = |f: &dyn Fn(Source) -> bool| bits.iter().position(|b| matches!(b, Bit::Word { from, .. } if f(*from)));
                let adjective = slot(&|f| match f {
                    Source::Look => true,
                    Source::Group(g) => ["colour", "quality"].contains(&c.groups[g as usize].0.as_str()),
                    _ => false,
                });
                let noun = slot(&|f| match f {
                    Source::Thing => true,
                    Source::Group(g) => ["terrain", "water", "built"].contains(&c.groups[g as usize].0.as_str()),
                    Source::One(o) => c.place.keys().any(|k| c.concept[k] == o),
                    _ => false,
                });
                let late = !self.gender.is_empty() && adjective.is_some_and(|a| noun.is_some_and(|n| a < n));
                if key == "types" {
                    self.types.push((bits, late));
                } else {
                    self.patterns.push(Pattern { bits, says, free: says == 0, late });
                }
            }
            let cells = alias(&weights, &mut self.cells);
            *(if key == "types" { &mut self.type_cells } else { &mut self.pattern_cells }) = cells;
        }
    }

    /// The gender of each noun, and the forms of each adjective ("genders" in the language file)
    pub(super) fn read_genders(&mut self, d: &Value, c: &Common) {
        let sorts = ["f", "n"].map(|k| &d["genders"][k]);
        self.gender = vec![0; self.forms.len()];
        self.agree = (0..self.forms.len() as u32).map(|i| [i; 2]).collect();
        let change = |w: &str, v: &Value| -> String {
            if let Some(x) = v["adj_words"][w].as_str() {
                return x.to_string();
            }
            v["adj"].as_array().into_iter().flatten()
                .find_map(|r| w.strip_suffix(r[0].as_str()?).map(|t| format!("{t}{}", r[1].as_str().unwrap())))
                .unwrap_or_else(|| w.to_string())
        };
        for (k, &id) in c.concept {
            let adjective = ["colour", "quality"].contains(&c.of_group(k));
            let free: Vec<&str> = list(&d["words"], k).collect();
            let spans = self.words[id as usize];
            // [free, bound][all, joined]. A bound form of an adjective is made for its noun already.
            for (b, both) in spans.iter().enumerate() {
                let own: Vec<&str> = list(&d["bound"], k).collect();
                let from = if b == 1 && !own.is_empty() { &own } else { &free };
                if adjective && b == 1 && !own.is_empty() {
                    continue;
                }
                for (joined, span) in both.iter().enumerate() {
                    let mut texts: Vec<&str> = from.iter().copied().filter(|f| joined == 0 || !f.contains(' ')).collect();
                    if texts.is_empty() {
                        texts.clone_from(from);
                    }
                    for (i, t) in texts.iter().enumerate().take(span.len as usize) {
                        let at = span.start as usize + i;
                        if adjective {
                            for (g, v) in sorts.iter().enumerate().filter(|(_, v)| v.is_object()) {
                                let new = change(t, v);
                                if new != *t && self.agree[at][g] == at as u32 {
                                    let f = self.form(&titled(&new), &new.to_lowercase());
                                    self.agree[at][g] = self.forms.len() as u32;
                                    self.forms.push(f);
                                }
                            }
                        } else {
                            let first = t.split(' ').next().unwrap();
                            let is = |v: &Value| list(v, "words").any(|w| w == *t || w == first)
                                || list(v, "ends").any(|e| first.ends_with(e)) && !list(v, "not").any(|w| w == first);
                            self.gender[at] = if is(sorts[1]) && sorts[1].is_object() { 2 } else { is(sorts[0]) as u8 };
                        }
                    }
                }
            }
        }
        let n = self.forms.len() as u32;
        self.agree.extend((self.agree.len() as u32..n).map(|i| [i; 2]));
        self.gender.resize(n as usize, 0);
    }

    pub(super) fn read_pattern(&mut self, text: &str, what: &Value, types: bool, c: &Common) -> (Vec<Bit>, u128) {
        let mut says = what.as_str().map_or(0, |w| w.split(' ').fold(0, |m, w| m | 1 << c.place[w]));
        let (mut bits, mut rest, mut slot, mut before) = (vec![], text, 0, None);
        while !rest.is_empty() {
            if let Some(tail) = rest.strip_prefix('{') {
                let (inner, tail) = tail.split_once('}').unwrap();
                let bound = inner.ends_with('~');
                let word = inner.trim_end_matches('~');
                let letter = |c: Option<char>| c.is_some_and(|c| c.is_alphabetic() || c == '{' || c == '}');
                let start = !letter(before);
                let mut thing = what.as_u64() == Some(slot);
                if let (true, Some(p)) = (thing, c.place.get(word)) {
                    says |= 1 << p;         // "La {tower} Royer" is a tower: no other word goes there
                    thing = false;
                }
                let from = match word {
                    "thing" if types => Source::Thing,        // in @patterns it is a group of words
                    "look" if types => Source::Look,
                    "of" if types => Source::Of,
                    "name" | "given" | "surname" => Source::One(NONE),
                    _ => match c.groups.iter().position(|g| g.0 == word) {
                        Some(g) => Source::Group(g as u8),
                        None => Source::One(c.concept[word]),
                    },
                };
                bits.push(match word {
                    "name" => Bit::Name { start },
                    "given" => Bit::Given { start },
                    "surname" => Bit::Surname { start },
                    _ => Bit::Word { from, bound, joined: letter(before) || letter(tail.chars().next()), start, thing },
                });
                slot += 1;
                before = Some('}');
                rest = tail;
            } else {
                let (now, tail) = rest.split_at(rest.find('{').unwrap_or(rest.len()));
                bits.push(Bit::Fixed(self.form(now, now)));
                before = now.chars().last();
                rest = tail;
            }
        }
        (bits, says)
    }

    #[inline(always)]
    pub(super) fn next_piece(&self, last: bool, before: u16, r: &mut Rng) -> u16 {
        let a = &self.after[before as usize][last as usize];
        let x = r.next();
        if (x as u32 & 2047) < a.p_near >> 21 {
            return choose_cell(a.near.of(&self.cells), x);
        }
        let table = self.common[last as usize][!self.pieces[before as usize].soft as usize];
        if table.len == 0 {
            return a.top;
        }
        choose_cell(table.of(&self.cells), x)
    }

    /// Some languages end a word only on a vowel. Then a word gets one piece more.
    #[inline(always)]
    pub(super) fn room(&self, first: u16, n: usize) -> usize {
        let soft = self.pieces[first as usize].soft == (n % 2 == 1);
        n + !self.last_ok[soft as usize] as usize
    }

    /// A new name with the sound of the language. A language with short words takes two or three. Real
    /// places from the lists are not used again.
    pub(super) fn sound(&self, r: &mut Rng, lengths: usize, dialect: &[Cell]) -> Stem {
        let least = RULES.get(lengths).map_or(3, |r| r.least) as u8;
        for t in 0.. {
            let (mut stem, mut h) = (Stem::EMPTY, 0);
            while stem.n < least && stem.words < 3 {
                let mut n = pick(self.lengths[lengths].of(&self.cells), r) as usize;
                // the first piece gives a zone its dialect
                let mut p = pick(if stem.words == 0 { dialect } else { self.first.of(&self.cells) }, r);
                n = self.room(p, n);
                stem.push(p);
                h = known_step(h, p);
                for i in 1..n {
                    p = self.next_piece(i == n - 1, p, r);
                    stem.push(p);
                    h = known_step(h, p);
                }
                stem.close();
                h = known_step(h, NONE);
            }
            if t == 3 || !self.is_known(h) {
                return stem;
            }
        }
        unreachable!()
    }

    #[inline(always)]
    pub(super) fn is_known(&self, h: u64) -> bool {
        let m = self.known.len() - 1;
        let mut i = h as usize & m;
        while self.known[i] != 0 {
            if self.known[i] == (h >> 32) as u32 | 1 {
                return true;
            }
            i = (i + 1) & m;
        }
        false
    }

    /// Write the words with capitals. `rate`: how often a word keeps its accents, or takes letters of
    /// another alphabet.
    #[inline]
    pub(super) fn write(&self, stem: &Stem, rate: u32, s: u64, out: &mut Buf) {
        let (mut r, mut i) = (Rng::new(s, 11), 0);
        for w in 0..stem.words as usize {
            if w > 0 {
                out.push(b" ");
            }
            let start = out.n;
            let end = stem.end[w] as usize;
            if rate == 0 {
                for p in &stem.piece[i..end] {
                    let p = &self.pieces[*p as usize];
                    out.short(&p.text, p.len);
                }
            } else {
                let marked = r.chance(rate);        // the full word or nothing
                for p in &stem.piece[i..end] {
                    let p = &self.pieces[*p as usize];
                    let from = out.n;
                    if marked && p.looks.len > 0 {
                        let l = &self.looks[p.looks.start as usize + r.below(p.looks.len as usize)];
                        out.push(&l.0[..l.1 as usize]);
                    } else {
                        out.short(&p.text, p.len);
                    }
                    if p.swaps {
                        self.swap(from, rate, &mut r, out);
                    }
                }
            }
            i = end;
            out.capital(start);
        }
    }

    #[cold]
    pub(super) fn swap(&self, from: usize, rate: u32, r: &mut Rng, out: &mut Buf) {
        let mut t = String::from_utf8_lossy(&out.b[from..out.n]).into_owned();
        for (a, b) in &self.swaps {
            if t.contains(a.as_str()) && r.chance(rate / 4) {
                t = t.replace(a.as_str(), b);
            }
        }
        out.n = from;
        out.push(t.as_bytes());
    }

    #[inline]
    pub(super) fn write_form(&self, f: Form, start: bool, rich: bool, out: &mut Buf) {
        let (at, len) = f.0[!start as usize + 2 * !rich as usize];
        out.push(&self.text.as_bytes()[at as usize..at as usize + len as usize]);
    }
}

/// Does the word start with a vowel
pub(super) fn is_soft(vowels: &[char], word: &str) -> bool {
    word.chars().find_map(|c| flat(&c.to_string()).chars().next()).is_some_and(|c| vowels.contains(&c))
}

#[inline(always)]
pub(super) fn known_step(h: u64, p: u16) -> u64 {
    let x = (h ^ p as u64 ^ 0x5555).wrapping_mul(0x9FB21C651E98DF25);
    x ^ (x >> 29)
}
