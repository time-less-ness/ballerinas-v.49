//! The command `ballerinas`: lists, checks and pictures, without an engine.

mod check;
mod draw;
mod language_seed;
mod languages;
mod picture;
mod places;

const HELP: &str = "The generator of Ballerinas-v.49

    ballerinas places [--seed N] [--places 20] [--things 5]   things and their names at each LOD, at random places
    ballerinas show [LANGUAGE]                                example names of each language
    ballerinas language-seed FIRST SECOND ...                 the seed of the languages of zones, in the order you like
                                                              them: the first at the core (devtools/language_seed.sh)
    ballerinas check                                          test the rules for names, and the speed
    ballerinas bench                                          the speed of each kind of name

    ballerinas draw FILE.png \"ash gull\" ... [--worlds 4]      pictures of things: a row for each, a column for each world
    ballerinas film FILE.png \"heron\" [--frames 8]            one beat of a movement, 5 to 10 frames
    ballerinas forms                                          the formulas in Rust: counts, checks and speed";


fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["places", ref rest @ ..] => places::run(rest),
        ["language-seed", ref rest @ ..] => language_seed::run(rest),
        ["show"] => languages::show(None),
        ["show", ref l @ ..] => languages::show(Some(l.join(" "))),
        ["check"] => std::process::exit(!check::names::check() as i32),
        ["bench"] => check::names::bench(),
        ["draw", file, ref things @ ..] if !things.is_empty() => draw::run(file, things),
        ["film", file, name] => draw::film(file, name, 8),
        ["film", file, name, "--frames", n] => draw::film(file, name, n.parse().unwrap_or(0)),
        ["forms"] => std::process::exit(!check::forms::check() as i32),
        _ => stop(HELP),
    }
}

fn stop(text: &str) -> ! {
    eprintln!("{text}");
    std::process::exit(2)
}
