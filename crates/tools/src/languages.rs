//! `ballerinas show`: example names of each language.

use ballerinas_core::names::*;
use ballerinas_core::seed::*;

pub fn show(only: Option<String>) {
    let n = &Names::load();
    if only.as_ref().is_some_and(|l| n.lang(l).is_none()) {
        crate::stop("no such language");
    }
    let b = &mut Buf::default();
    for (i, l) in n.langs.iter().enumerate().filter(|l| only.as_ref().is_none_or(|o| *o == l.1.name)) {
        let i = i as u8;
        // a real zone of this language, or else any zone
        let z = (-15..=15).flat_map(|x| (-15..=15).map(move |y| n.zone(x, y))).find(|z| z.lang == i).unwrap_or(n.zone(3, 3).with_lang(i));
        let mut row = |title: &str, f: &mut dyn FnMut(u64, &mut Buf) -> Option<Made>| {
            let names: Vec<String> = (0..10).map(|k| {
                b.clear();
                let m = f(k, b).map(|m| n.meaning(&m)).unwrap_or_default();
                if m.is_empty() { b.text().to_string() } else { format!("{} ({m})", b.text()) }
            }).collect();
            println!("  {title:8}{}", names.join(", "));
        };
        println!("\n{}{}", l.name, if z.rate > 0 { "    (a zone with accents)" } else { "" });
        let c = [z.x, z.y].map(|v| ((v + WIDE / 2.0) / WIDE * 10.0).clamp(0.0, 9.0) as u64);
        row("L1", &mut |k, b| { n.unique(1, [c[0], c[1], k % 10], 1, &z, b); None });
        row("L2", &mut |k, b| { n.unique(2, [c[0] * 10, c[1] * 10, 50 + k / 8], k % 8, &z, b); None });
        let mut stem = None;
        row("stars", &mut |k, b| { let m = n.free(seed(&[5, i as u64, k]), Style::Star, i, &z, 0, &n.star_kind, b); stem.get_or_insert(m.stem); Some(m) });
        row("planets", &mut |k, b| Some(n.planet(seed(&[6, i as u64, k]), k as usize, i, &z, 1, i, &stem.unwrap(), b)));
        for (title, words) in [("lakes", "lake pond"), ("hills", "hill mountain peak"), ("towns", "any")] {
            let (kind, style) = (n.kind(words.split(' ')), if words == "any" { Style::Town } else { Style::Land });
            row(title, &mut |k, b| Some(n.free(seed(&[7, i as u64, k, text_hash(title)]), style, i, &z, 3, &kind, b)));
        }
        for (title, item, head, spec) in [("birds", "ash-winged red river bird", "bird", "animal; wing, bird"), ("flowers", "blue desert flower", "flower", "plant; flower, cup"),
            ("winds", "black winter storm", "storm", "weather; storm, wind")] {
            let t = n.type_of_item(item, head, spec).unwrap();
            row(title, &mut |k, b| Some(n.type_name(seed(&[8, i as u64, k]), text_hash(title), Mix::of(i), &z, &t, b).1));
        }
    }
}
