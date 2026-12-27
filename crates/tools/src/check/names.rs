//! `ballerinas check`: the promises of section 14.2. `ballerinas bench`: the speed.

use ballerinas_core::names::*;
use ballerinas_core::seed::*;
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

/// 64-bit mark of the plain letters of a name
fn mark(b: &[u8]) -> u64 {
    b.chunks(8).fold(b.len() as u64, |h, c| {
        let mut w = [0; 8];
        w[..c.len()].copy_from_slice(c);
        mix(h ^ u64::from_le_bytes(w))
    })
}

/// (equal names, names with a version number, the largest one) of L1 or L2
fn unique(n: &Names, level: usize) -> (usize, usize, u64) {
    let side = 10u64.pow(level as u32);
    let mut all: Vec<(u64, u64)> = (0..side * side).into_par_iter()
        .flat_map_iter(|xy| {
            let mut buf = Buf::default();
            let zone = n.zone_of_cell([xy / side, xy % side, 0], side).with_rate(0);
            (0..side * 8).map(move |zi| {
                buf.clear();
                let v = n.unique(level, [xy / side, xy % side, zi / 8], zi % 8, &zone, &mut buf);
                buf.lower();
                (mark(buf.bytes()), v)
            }).collect::<Vec<_>>()
        })
        .collect();
    let versions = all.iter().filter(|a| a.1 > 1).count();
    let top = all.iter().map(|a| a.1).max().unwrap();
    all.par_sort_unstable();
    (all.windows(2).filter(|w| w[0].0 == w[1].0).count(), versions, top)
}

pub fn disc_zones(n: &Names) -> Vec<Zone> {
    let grid = || (-50..=50).map(|v| v as f64 * 1000.0);
    let ids: BTreeSet<(i32, i32)> = grid().flat_map(|x| grid().map(move |y| (x, y))).filter(|p| p.0.hypot(p.1) < 50000.0)
        .map(|p| { let z = n.zone_at(p.0, p.1); (z.ix, z.iy) }).collect();
    ids.into_iter().map(|(x, y)| n.zone(x, y)).collect()
}

/// True if all is well
pub fn check() -> bool {
    let n = &Names::load();
    let mut good = true;
    let mut show = |ok: bool, text: String| {
        println!("{} {text}", if ok { "ok   " } else { "WRONG" });
        good &= ok;
    };
    let zones = disc_zones(n);
    let mut use_: HashMap<u8, usize> = HashMap::new();
    zones.iter().for_each(|z| *use_.entry(z.lang).or_default() += 1);
    let mut top: Vec<_> = use_.iter().map(|(l, c)| (*c, n.langs[*l as usize].name.as_str())).collect();
    top.sort_unstable_by(|a, b| b.cmp(a));
    show(true, format!("{} zones in the disc, {} of {} languages in use; most: {}; {:.0} % use plain letters only", zones.len(), top.len(), n.langs.len(),
        top.iter().take(7).map(|(c, l)| format!("{l} {c}")).collect::<Vec<_>>().join(", "), 100.0 * zones.iter().filter(|z| z.rate == 0).count() as f64 / zones.len() as f64));

    let mut families: std::collections::BTreeMap<&str, f64> = Default::default();
    zones.iter().for_each(|z| *families.entry(n.family(z.lang)).or_default() += 100.0 / zones.len() as f64);
    show(true, format!("zones by family: {}", families.iter().map(|(f, p)| format!("{f} {p:.0} %")).collect::<Vec<_>>().join(", ")));

    for level in [1, 2] {
        let (same, versions, top) = unique(n, level);
        let all = 8 * 1000usize.pow(level as u32);
        show(same == 0, format!("L{level}: {all} places, {same} equal names; {:.0} % have a version number, the largest is v.{top}", 100.0 * versions as f64 / all as f64));
    }

    // the accents must not change the name
    let bad = (0..200_000u64).into_par_iter().filter(|&k| {
        let z = zones[k as usize % zones.len()];
        let (mut a, mut b) = (Buf::default(), Buf::default());
        n.free(mix(k), Style::Star, z.lang, &z.with_rate(0), 0, &n.star_kind, &mut a);
        n.free(mix(k), Style::Star, z.lang, &z.with_rate(u32::MAX), 0, &n.star_kind, &mut b);
        flat(a.text()) != flat(b.text()) && !n.langs[z.lang as usize].has_swaps()
    }).count();
    show(bad == 0, format!("200000 stars with and without accents: {bad} are not the same name"));

    let low = (0..3000u64).filter(|&k| {
        let z = zones[k as usize % zones.len()];
        let mut b = Buf::default();
        let star = n.free(seed(&[66, k]), Style::Star, z.lang, &z, 0, &n.star_kind, &mut b).stem;
        let names: BTreeSet<String> = (0..7).map(|j| {
            b.clear();
            n.planet_of(z.lang, k, &star, j, &mut b);
            b.text().to_string()
        }).collect();
        !star.is_empty() && names.len() < 7
    }).count();
    show(low == 0, format!("3000 stars: {low} have two planets of one name among the first 7 (named after the star)"));

    for (text, style, count, sample) in [("L3 to L6 things in one zone", Style::Cloud, 30000, 12), ("stars within 100 ly", Style::Star, 3000, 40),
        ("lands of a planet", Style::Land, 1000, 60), ("towns of a planet", Style::Town, 20000, 12)] {
        let any = n.kind([if style == Style::Land { "mountain" } else { "any" }]);
        let parts: Vec<(f64, f64)> = zones.par_iter().step_by(zones.len() / sample).map(|z| {
            let (mut c, mut b): (HashMap<String, usize>, _) = (HashMap::new(), Buf::default());
            for i in 0..count {
                b.clear();
                n.free(seed(&[77, z.ix as u64, z.iy as u64, i]), style, z.lang, z, 9, &any, &mut b);
                *c.entry(flat(b.text())).or_default() += 1;
            }
            (1.0 - c.len() as f64 / count as f64, *c.values().max().unwrap() as f64)
        }).collect();
        let mean = |f: fn(&(f64, f64)) -> f64| parts.iter().map(f).sum::<f64>() / parts.len() as f64;
        show(true, format!("{text} ({count}): {:.1} % repeat a name; the most common one is used {:.0} times", 100.0 * mean(|p| p.0), mean(|p| p.1)));
    }

    let (levels, all) = ballerinas_core::catalogue::levels(n, &ballerinas_core::catalogue::formulas());
    let types = &all.list;
    let items: Vec<_> = levels.iter().flat_map(|l| &l.items).filter(|i| all.choices(i) > 0).collect();
    let lots: Vec<_> = zones.par_iter().map(|z| {
        let (mut b, home) = (Buf::default(), seed(&[99, z.ix as u64, z.iy as u64]));
        let mut one = |home: u64, i: &ballerinas_core::catalogue::Local| {
            b.clear();
            n.type_name(home, i.hash, Mix::of(z.lang), z, &i.words, &mut b);
            flat(b.text())
        };
        // 300 types on each of two planets
        let mut names: HashMap<String, usize> = HashMap::new();
        let mut same = 0;
        for k in 0..300u64 {
            let i = &types[(seed(&[home, k]) % types.len() as u64) as usize];
            let name = one(home, i);
            same += (name == one(home + 1, i)) as usize;
            *names.entry(name).or_default() += 1;
        }
        (300 - names.len(), same)
    }).collect();
    let part = |f: fn(&(usize, usize)) -> usize| lots.iter().map(f).sum::<usize>() as f64 / lots.len() as f64 / 3.0;
    show(part(|l| l.0) < 5.0 && part(|l| l.1) < 5.0, format!("{} types have a local name; of 300 on one planet {:.1} % repeat a name; {:.1} % have the same name on the next planet",
        types.len(), part(|l| l.0), part(|l| l.1)));

    // a moment and a herd have the name of a type that is there
    let many = items.iter().filter(|i| all.choices(i) > 1).count();
    let own = items.iter().filter(|i| all.choices(i) == 1 && all.of(i, 1).unwrap().name == i.name).count();
    let steady = items.iter().all(|i| std::ptr::eq(all.of(i, 5).unwrap(), all.of(i, 5).unwrap()));
    show(steady, format!("{} items take a local name: {own} are types, {} show a moment of one type, {many} take a type of their world (herds too)", items.len(), items.len() - own - many));

    let steps = [("star", Style::Star), ("planet", Style::Planet), ("land", Style::Land), ("town", Style::Town)];
    let mut hits = [0.0; 4];
    for k in 0..200_000u64 {
        let z = zones[k as usize % zones.len()];
        let (mut mix, mut s) = (Mix::of(z.lang), seed(&[88, k]));
        for (i, (_, style)) in steps.iter().enumerate() {
            s = mix_seed(s);
            let (lang, next) = n.step(mix, s, *style, &z);
            mix = next;
            hits[i] += (lang == z.lang) as u8 as f64 / 2000.0;
        }
    }
    show(hits.windows(2).all(|h| h[0] > h[1]) && hits[0] > 99.0,
        format!("names in the language of the zone: {}", steps.iter().zip(hits).map(|(s, h)| format!("{} {h:.1} %", s.0)).collect::<Vec<_>>().join(", ")));

    let (one, all) = speed(n, 2_000_000);
    show(one < 400.0 && all < 100.0, format!("speed with all steps: 10 000 names in {:.2} ms on one core, {:.2} ms on all cores", one / 100.0, all / 100.0));
    good
}

fn mix_seed(s: u64) -> u64 {
    seed(&[s, 1])
}

/// One name of the usual mixture: find the zone, choose the language, write the name
#[inline(always)]
fn one_name(n: &Names, k: u64, lake: &Kind, b: &mut Buf) {
    let s = mix(k);
    let (x, y) = ((s as u32 as f64 / 4294967296.0 - 0.5) * 70000.0, ((s >> 32) as f64 / 4294967296.0 - 0.5) * 70000.0);
    let z = n.zone_at(x, y);
    let style = [Style::Star, Style::Star, Style::Land, Style::Town][k as usize & 3];
    let (lang, _) = n.step(Mix::of(z.lang), s, style, &z);
    b.clear();
    n.free(s, style, lang, &z, 7, lake, b);
}

/// ns for a name: (on one core, on all cores)
fn speed(n: &Names, count: u64) -> (f64, f64) {
    let lake = n.kind(["lake", "pond"]);
    let run = |from: u64, to: u64| {
        let (mut b, mut sum) = (Buf::default(), 0usize);
        for k in from..to {
            one_name(n, k, &lake, &mut b);
            sum += b.bytes().len();
        }
        std::hint::black_box(sum)
    };
    let t = Instant::now();
    run(0, count);
    let one = t.elapsed().as_nanos() as f64 / count as f64;
    let t = Instant::now();
    (0..count * 8 / 10000).into_par_iter().for_each(|c| { run(c * 10000, (c + 1) * 10000); });
    (one, t.elapsed().as_nanos() as f64 / (count * 8) as f64)
}

pub fn bench() {
    let t = Instant::now();
    let n = &Names::load();
    println!("load of {} languages     {:8.1} ms", n.langs.len(), t.elapsed().as_secs_f64() * 1e3);
    let zones = disc_zones(n);
    let count = 1_000_000u64;
    let time = |text: &str, f: &dyn Fn(u64, &mut Buf)| {
        let (mut b, mut sum) = (Buf::default(), 0usize);
        let t = Instant::now();
        for k in 0..count {
            b.clear();
            f(k, &mut b);
            sum += b.bytes().len();
        }
        let ns = t.elapsed().as_nanos() as f64 / count as f64;
        println!("{text:24} {ns:8.0} ns    10 000 in {:.2} ms    {:.1} letters", ns / 100.0, sum as f64 / count as f64);
    };
    let zone = |k: u64| &zones[(k / 1000) as usize % zones.len()];      // things come in groups from one place
    let lake = n.kind(["lake", "pond"]);
    time("zone of a point", &|k, _| { std::hint::black_box(n.zone_at((mix(k) as u32 % 80000) as f64 - 40000.0, (k % 80000) as f64 - 40000.0)); });
    time("L1", &|k, b| { n.unique(1, [k / 80 % 10, k / 8 % 10, k / 800 % 10], k % 8, zone(k), b); });
    time("L2", &|k, b| { n.unique(2, [k / 800 % 100, k / 8 % 100, k / 80000 % 100], k % 8, zone(k), b); });
    for (text, style, kind) in [("L3 to L6", Style::Cloud, lake), ("star", Style::Star, n.star_kind), ("planet", Style::Planet, n.planet_kind),
        ("land", Style::Land, lake), ("town", Style::Town, n.kind(["any"]))] {
        time(text, &|k, b| { let z = zone(k); n.free(mix(k), style, z.lang, z, 7, &kind, b); });
    }
    let t = Instant::now();
    let (levels, all) = ballerinas_core::catalogue::levels(n, &ballerinas_core::catalogue::formulas());
    println!("load of the catalogue    {:8.1} ms", t.elapsed().as_secs_f64() * 1e3);
    let types = &all.list;
    let herds: Vec<_> = levels.iter().flat_map(|l| &l.items).filter(|i| all.choices(i) > 1).collect();
    time("type of a moment, a herd", &|k, _| { std::hint::black_box(all.of(herds[k as usize % herds.len()], k / 300)); });
    time("type of life or weather", &|k, b| {
        let (z, i) = (zone(k), &types[k as usize % types.len()]);
        n.type_name(k / 300, i.hash, Mix::of(z.lang), z, &i.words, b);
    });
    let (one, all) = speed(n, 4_000_000);
    println!("all steps, mixed         {one:8.0} ns    10 000 in {:.2} ms    on all cores {:.3} ms", one / 100.0, all / 100.0);
}
