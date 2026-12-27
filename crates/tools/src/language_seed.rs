//! ballerinas language-seed FIRST SECOND THIRD...: finds the language seed of _Zones.json for languages in the order a
//! person likes them. The region of the core has the first; of the 8 large regions round it, 2 more have the first, 2
//! the second, and 1 each of the others while there is room. It tries seeds for at most 30 seconds (less when one is
//! perfect), then writes the best one.

use ballerinas_core::names::Names;
use ballerinas_core::place::{region_cell, region_middle, region_name};
use ballerinas_core::seed::{seed, text_hash};
use ballerinas_core::space::Spot;
use std::time::{Duration, Instant};

const MOST: Duration = Duration::from_secs(30);
/// How many of the 8 round the core each language should have, in the order they are liked; then 1 each
const WANT: [usize; 2] = [2, 2];

pub fn run(args: &[&str]) {
    if args.is_empty() {
        crate::stop("ballerinas language-seed FIRST SECOND ...   as: English French Italian German Spanish");
    }
    let n = Names::load();
    let lang = |name: &str| n.lang(name).unwrap_or_else(|| crate::stop(&format!("no language {name}: {}", n.langs.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", "))));
    let liked: Vec<u8> = args.iter().map(|f| lang(f)).collect();
    let core = liked[0];
    // how many of the 8 each one wants, while there is room
    let mut room = 8;
    let want: Vec<usize> = (0..liked.len()).map(|k| { let w = WANT.get(k).copied().unwrap_or(1).min(room); room -= w; w }).collect();

    // the zone of the region of the core, and of the 8 round it in the disc (a zone has one language)
    let c = region_cell(1, &Spot::CORE);
    let zone = |cell: [i64; 3]| { let m = region_middle(1, cell).ly(); let z = n.zone_at(m.x, m.y); (z.ix, z.iy) };
    let cells: Vec<[i64; 3]> = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| [c[0] + dx, c[1] + dy, c[2]])).filter(|&x| x != c).collect();
    let (middle, round) = (zone(c), cells.iter().map(|&x| zone(x)).collect::<Vec<_>>());

    // each region that a language wants and has counts, and more for a language that is liked more
    let worth = |k: usize| liked.len() - k;
    let perfect: usize = (0..liked.len()).map(|k| want[k] * worth(k)).sum();
    let score = |s: u64| -> Option<usize> {
        if n.zone_language(middle.0, middle.1, s) != core {
            return None;
        }
        let langs: Vec<u8> = round.iter().map(|z| n.zone_language(z.0, z.1, s)).collect();
        Some((0..liked.len()).map(|k| langs.iter().filter(|&&l| l == liked[k]).count().min(want[k]) * worth(k)).sum())
    };
    let start = Instant::now();
    let (mut best, mut tried) = (None::<(usize, u64)>, 0u64);
    for k in 1u64.. {
        let s = seed(&[text_hash("language seed"), k]).max(1);
        tried += 1;
        if let Some(v) = score(s).filter(|v| best.is_none_or(|b| *v > b.0)) {
            best = Some((v, s));
        }
        if best.is_some_and(|b| b.0 == perfect) || start.elapsed() > MOST {
            break;
        }
    }
    let Some((value, s)) = best else { crate::stop(&format!("no seed of {tried} gives {} at the core", args[0])) };
    let wants: Vec<String> = (0..liked.len()).filter(|&k| want[k] > 0).map(|k| format!("{} {}", want[k], args[k])).collect();
    println!("wanted round the core: {}", wants.join(", "));
    println!("{tried} seeds in {:.1} s; the best: {s} ({}, {value} of {perfect})", start.elapsed().as_secs_f64(), if value == perfect { "all as wanted" } else { "not all as wanted" });

    write(s);
    // the names with the new seed
    let n = Names::load();
    let say = |cell: [i64; 3]| { let m = region_middle(1, cell).ly(); format!("{} ({})", region_name(&n, 1, cell), n.langs[n.zone_at(m.x, m.y).lang as usize].name) };
    println!("the core: {}", say(c));
    for x in cells {
        println!("  {:+},{:+}: {}", x[0] - c[0], x[1] - c[1], say(x));
    }
}

/// Puts the seed in data/LanguageModule/_Zones.json
fn write(s: u64) {
    let file = ballerinas_core::data_dir().join("LanguageModule/_Zones.json");
    let mut v = ballerinas_core::read_json(&file);
    v["language_seed"] = s.into();
    // one space for each step in, as the other files of the folder
    let out: String = serde_json::to_string_pretty(&v).expect("JSON").lines().map(|l| {
        let deep = l.len() - l.trim_start().len();
        format!("{}{}\n", " ".repeat(deep / 2), l.trim_start())
    }).collect();
    std::fs::write(&file, out).unwrap_or_else(|e| crate::stop(&format!("{}: {e}", file.display())));
    println!("written: {}", file.display());
}
