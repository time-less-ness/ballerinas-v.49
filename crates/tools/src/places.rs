//! `ballerinas places`: things and their names at each LOD.

use ballerinas_core::atlas::Atlas;
use ballerinas_core::catalogue::Context;
use ballerinas_core::galaxy::Galaxy;
use ballerinas_core::names::*;
use ballerinas_core::place::Place;
use ballerinas_core::seed::*;
use rayon::prelude::*;
use std::fmt::Write;
use std::time::Instant;

const SIZE: [&str; 28] = ["100 000 ly", "10 000 ly", "1000 ly", "100 ly", "10 ly", "1 ly", "0.1 ly", "670 AU", "67 AU", "6.7 AU", "0.67 AU",
    "10 million km", "1 million km", "100 000 km", "10 000 km", "1000 km", "100 km", "10 km", "1 km", "100 m", "10 m", "1 m", "10 cm", "1 cm",
    "1 mm", "0.1 mm", "10 um", "1 um"];

pub fn run(args: &[&str]) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64;
    let (mut run, mut count, mut things) = (mix(now) % 1_000_000, 20, 5);
    for a in args.chunks(2) {
        let v = a.get(1).and_then(|v| v.parse::<u64>().ok()).unwrap_or_else(|| crate::stop(crate::HELP));
        match a[0] {
            "--seed" => run = v,
            "--places" => count = v,
            "--things" => things = v.clamp(1, 50) as usize,
            _ => crate::stop(crate::HELP),
        }
    }
    let t = Instant::now();
    let atlas = Atlas::load();
    let load = t.elapsed();
    let t = Instant::now();
    let text: Vec<String> = (0..count).into_par_iter().map(|k| place(&atlas, run, k, things)).collect();
    let work = t.elapsed();
    println!("HOW THINGS ARE NAMED NOW            repeat this list with:  examples/names.sh --seed {run}

Left: the proper name. Right: what the thing is (its item in the catalogue), then the meaning of the name in
quotes, if it has one, and the language in [ ] if it is not the language of the naming zone.

The rule for a name depends on the size of the thing (README section 14.2):
  L0          only the galaxy itself has a name        L13 to L14  planet: 6 of 10 use the stem of their star
  L1 to L2    never two equal names, thus \" v.<n>\"     L15 to L19  land, or town for works of builders
  L3 to L6    the zone's language, no drift            L20 to L27  only types have a name
  L7 to L12   star
A type of animal, plant or lasting weather has a local name: one for each planet (weather: each region).
\"= paper bat\" at the end: the thing is one moment, or a herd, of that type.
A single animal, plant or cloud has none. \"-\" means no name.
An L1 or L2 thing takes the zone at its own centre, so its language can differ from that of the place.

The choice of things uses a simple test of their needs, not the full world. All places have a living planet.
");
    text.iter().for_each(|t| println!("{t}"));
    eprintln!("Loaded the data in {:.0} ms, made {} places in {:.1} ms.", load.as_secs_f64() * 1e3, count, work.as_secs_f64() * 1e3);
}

fn place(atlas: &Atlas, run: u64, k: u64, things: usize) -> String {
    let n = &atlas.names;
    let p = Place::random(atlas, run, k);
    let (zone, r, star, home, w) = (&p.zone, p.radius, &p.star, &p.home, &p.names);
    let one = star.cell.map(|c| c as u64 / 1000);
    let two = star.cell.map(|c| c as u64 / 100);
    let b = &mut Buf::default();
    let mut text = |f: &mut dyn FnMut(&mut Buf)| { b.clear(); f(b); b.text().to_string() };

    let mut out = format!("{}\nPLACE {}    {r:.0} ly from the centre    naming zone: {}{}\n  the way down:  Ballerinas-v.49 > {} > {} > star {} > planet {} > {}\n\n",
        "=".repeat(118), k + 1, n.langs[zone.lang as usize].name, if zone.rate == 0 { "" } else if zone.rate == u32::MAX { ", many accents" } else { ", some accents" },
        w.l1, w.l2, w.star, w.planet, w.land);

    let mut not = vec!["halo", "hearth", if r < 8000.0 { "arm" } else { "core" }];
    let planets: Vec<usize> = (0..=2 * things).filter(|j| *j != home.index).collect();
    for (lod, level) in atlas.levels.iter().enumerate() {
        if lod == 15 {
            not.extend(["gas giant", "no air", "methane", "ammonia", "deep space"]);        // from here on we are on the living planet
        }
        let context = Context { life: if lod < 15 { 5.0 } else { home.life }, tech: if lod < 15 { 5.0 } else { home.tech }, not: &not };
        let s = seed(&[run, k, lod as u64]);
        writeln!(out, "  L{lod}  {}", SIZE[lod]).unwrap();
        for (j, item) in level.draw(s, things, &context).into_iter().enumerate() {
            let q = seed(&[s, j as u64, text_hash("example")]);
            let (mut lang, mut made, mut local) = (zone.lang, None, None);
            let mut name = text(&mut |b| match lod {
                0 => {}
                3.. if atlas.types.choices(item) > 0 => local = p.local_name(atlas, lod, item),
                20.. => {}
                1 | 2 => {
                    let side = 10u64.pow(lod as u32);
                    let c = (if lod == 1 { one } else { two }).map(|v| (v + j as u64 / 8) % side);
                    lang = n.zone_of_cell(c, side).lang;
                    n.unique(lod, c, j as u64 % 8, &n.zone_of_cell(c, side), b);
                }
                3..=14 if !item.in_space => {}
                3..=6 => made = Some(n.free(q, Style::Cloud, zone.lang, zone, 0, &n.star_kind, b)),
                7..=12 => {
                    lang = n.step(Mix::of(zone.lang), q, Style::Star, zone).0;
                    made = Some(n.free(q, Style::Star, lang, zone, 0, &n.star_kind, b));
                }
                13 | 14 => {
                    let i = planets[j + if lod == 13 { things } else { 0 }];
                    let q = Galaxy::planet_seed(star.seed, i);
                    lang = n.step(p.star_mix, q, Style::Planet, zone).0;
                    made = Some(n.planet(q, i, lang, zone, star.seed, p.star_lang, &p.stem, b));
                }
                _ => local = p.land_name(atlas, item, q),
            });
            let (mut what, mut meaning, mut kind) = (item.name.as_str(), made.map(|m| n.meaning(&m)).unwrap_or_default(), item.name.clone());
            if let Some(l) = local {
                (name, meaning, lang, kind) = (l.text, l.meaning, l.lang, l.kind);
            }
            if (lod, j) == (0, 0) {
                (name, what) = ("Ballerinas-v.49".to_string(), "the galaxy: spiral with 6 arms");
            }
            let mut note = if meaning.is_empty() { String::new() } else { format!("\"{meaning}\"") };
            if kind != item.name {
                note += &format!("  = {kind}");
            }
            if lang != zone.lang && !name.is_empty() {
                note += &format!("  [{}]", n.langs[lang as usize].name);
            }
            writeln!(out, "{}", format!("      {:34} {what:52} {note}", if name.is_empty() { "-" } else { &name }).trim_end()).unwrap();
        }
    }
    out
}
