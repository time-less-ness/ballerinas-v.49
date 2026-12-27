//! The inputs of a formula, and how an item on a world gets its values (sections 6.1 to 6.3).
//!
//! `inputs!` writes the ranges once. It makes a plain struct with a field for each input, so a formula reads
//! `self.wing_long`, and a constant with the same name, so a recipe can say `Flyer::wing_long`. A wrong name
//! does not compile.

use crate::seed::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scale {
    Flat,
    /// Even on a log scale
    Log,
    /// A whole number
    Count,
    /// A whole number, even on a log scale
    CountLog,
    /// A step round the colour wheel: 0 is a colour, not "off"
    Hue,
}

/// The number of an input in its formula
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct In(pub u16);

#[derive(Debug)]
pub struct Spec {
    pub name: &'static str,
    /// The hash of the name: its channel. A new input changes no other input.
    pub key: u64,
    pub lo: f32,
    pub hi: f32,
    pub scale: Scale,
    /// The body plan that is normal on Earth. NaN: none.
    pub usual: f32,
}

/// A block of inputs that a formula reads
pub trait Inputs: Sized {
    const SPECS: &'static [Spec];
    fn read(v: &[f32]) -> Self;
}

#[macro_export]
macro_rules! inputs {
    ($(#[$doc:meta])* $name:ident { $($(#[$d:meta])* $f:ident: $lo:literal, $hi:literal $(, $scale:ident)? $(= $usual:literal)?;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        pub struct $name { $($(#[$d])* pub $f: f32,)* }

        #[allow(non_upper_case_globals, dead_code)]
        impl $name {
            $crate::inputs!(@number 0u16; $($f)*);
        }

        impl $crate::form::inputs::Inputs for $name {
            const SPECS: &'static [$crate::form::inputs::Spec] = &[$($crate::form::inputs::Spec {
                name: stringify!($f),
                key: $crate::seed::text_hash(stringify!($f)),
                lo: $lo as f32,
                hi: $hi as f32,
                scale: $crate::inputs!(@scale $($scale)?),
                usual: $crate::inputs!(@usual $($usual)?),
            },)*];
            #[inline]
            fn read(v: &[f32]) -> Self {
                let mut v = v.iter().copied();
                $name { $($f: v.next().unwrap(),)* }
            }
        }
    };
    (@number $n:expr; $f:ident $($rest:ident)*) => {
        pub const $f: $crate::form::inputs::In = $crate::form::inputs::In($n);
        $crate::inputs!(@number $n + 1; $($rest)*);
    };
    (@number $n:expr;) => {};
    (@scale) => { $crate::form::inputs::Scale::Flat };
    (@scale $s:ident) => { $crate::form::inputs::Scale::$s };
    (@usual) => { f32::NAN };
    (@usual $u:literal) => { $u as f32 };
}

/// What is fixed about an item before it meets a world: made once, when the data loads
#[derive(Default, Clone, Debug)]
pub struct Plan {
    /// The hash of the item (of its type, for a moment or a herd)
    pub item: u64,
    /// Inputs with one value: from the group, from words in the name, from the item itself
    pub fixed: Vec<(In, f32)>,
    /// Inputs with a smaller range: from the recipe and the group
    pub range: Vec<(In, f32, f32)>,
}

pub const MOST: usize = 96;
/// The values of all inputs, on the stack
pub type Values = [f32; MOST];

/// How strange this item is on this world: 0 Earth-like, 1 notable, 2 very strange (70 : 21 : 8)
pub fn strangeness(item: u64, world: u64) -> usize {
    const S: u64 = text_hash("strangeness");
    let u = 99.0 * u01(seed(&[world, item, S]));
    (u >= 70.0) as usize + (u >= 91.0) as usize
}

/// All values of one object. The same rules as `make` in devtools/check_docs.py. About 1 us.
pub fn resolve(blocks: &[&'static [Spec]], plan: &Plan, world: u64, me: u64) -> Values {
    const BREAK: u64 = text_hash("break");
    const WORLD: u64 = text_hash("world");
    const FREE: u64 = text_hash("free");
    const FEATURE: u64 = text_hash("feature");
    const ON: [f64; 3] = [0.35, 0.50, 0.80];
    let here = seed(&[world, plan.item]);
    let lot = |key: u64, what: u64| u01(seed(&[here, key, what]));
    let step = strangeness(plan.item, world);
    let (mut fixed, mut lo_hi) = ([f32::NAN; MOST], [(f32::NAN, f32::NAN); MOST]);
    plan.range.iter().for_each(|r| lo_hi[r.0 .0 as usize] = (r.1, r.2));
    plan.fixed.iter().for_each(|f| fixed[f.0 .0 as usize] = f.1);

    // which usual things are not usual here
    let mut broken = [false; MOST];
    let specs = || blocks.iter().flat_map(|b| b.iter()).enumerate();
    if step == 2 {
        specs().for_each(|(i, s)| broken[i] = !s.usual.is_nan() && lot(s.key, BREAK) < 0.7);
    } else if step == 1 {
        for _ in 0..1 + (lot(0, BREAK) > 0.5) as usize {
            let free = specs().filter(|(i, s)| !s.usual.is_nan() && fixed[*i].is_nan() && !broken[*i]);
            if let Some((i, _)) = free.min_by(|a, b| lot(a.1.key, BREAK).total_cmp(&lot(b.1.key, BREAK))) {
                broken[i] = true;
            }
        }
    }

    let mut out = [0.0; MOST];
    for (i, s) in specs() {
        if !fixed[i].is_nan() {
            out[i] = fixed[i];
            continue;
        }
        let ranged = !lo_hi[i].0.is_nan();
        let (lo, hi) = if ranged { lo_hi[i] } else { (s.lo, s.hi) };
        let count = matches!(s.scale, Scale::Count | Scale::CountLog);
        if !s.usual.is_nan() && !broken[i] && (!ranged || (lo..=hi).contains(&s.usual)) {
            out[i] = s.usual;
            continue;
        }
        if s.usual.is_nan() && lo == 0.0 && s.scale != Scale::Hue && lot(s.key, FEATURE) > ON[step] {
            continue;                   // an optional feature that is off
        }
        let t = if broken[i] {
            lot(s.key, FREE)
        } else {
            // species, world, self. Counts do not change from one gull to the next.
            let own = if count { 0.0 } else { 0.10 * (u01(seed(&[me, s.key])) - 0.5) };
            let t = (u01(seed(&[plan.item, s.key])) + 0.35 * (lot(s.key, WORLD) - 0.5) + own).abs() % 2.0;
            if t > 1.0 { 2.0 - t } else { t }
        } as f32;
        let mut v = if matches!(s.scale, Scale::Log | Scale::CountLog) { lo * (hi / lo).powf(t) } else { lo + (hi - lo) * t };
        if count {
            v = v.round();
            if broken[i] && v == s.usual {
                v += if v < hi { 1.0 } else { -1.0 };       // odd must not be normal by accident
            }
        }
        out[i] = v;
    }
    out
}
