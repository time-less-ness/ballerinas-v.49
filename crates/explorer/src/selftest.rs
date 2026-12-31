//! A robot: it gives each command and each key, and it looks at the result. No window is necessary.

use crate::app::Explorer;
use crate::command::*;
use crate::menus::Menu;
use crate::view::Mode;
use ballerinas_stage::scene::Hour;
use godot::classes::{Input, InputEventKey, InputEventMagnifyGesture, InputEventMouseButton, InputEventMouseMotion, InputEventPanGesture};
use godot::global::{Key, MouseButton, MouseButtonMask};
use godot::prelude::*;
use std::time::Instant;

type Check = fn(&Explorer) -> bool;

enum Step {
    Do(Cmd),
    Key(Key),
    Type(&'static str),
    /// From, to, and what must be true
    Drag(Vector2, Vector2),
    Fingers(Vector2),
    Pinch(f32),
    /// Go near a star with no system, and a pinch on it
    GoLone,
    PinchLone(f32),
    ClickLone,
    Click(Vector2),
    /// A click on a name in space
    ClickName,
    ClickCloud,
    /// Hold a key for some frames
    Hold(Key, u32),
    Wait(u32),
    /// What must be true now
    See(&'static str, Check),
    /// Keep the camera to compare
    Mark,
}

pub struct Robot {
    steps: Vec<Step>,
    next: usize,
    wait: u32,
    /// Frames that it waited for a fade
    patience: u32,
    since: Option<Instant>,
    held: Option<Key>,
    worst: f64,
    faults: Vec<String>,
}

const MIDDLE: Vector2 = Vector2::new(400.0, 300.0);

/// Lands, menus and all commands
fn lands() -> Vec<Step> {
    use Step::*;
    let middle = MIDDLE;
    let mut s = vec![
        Wait(20), See("the land is complete", |e| e.ready() && e.triangles() > 1000),
        Mark, Drag(middle, middle + Vector2::new(120.0, 30.0)), Wait(20), See("a drag looks round", |e| e.turned() > 5.0),
        Mark, Fingers(Vector2::new(6.0, 3.0)), Wait(20), See("two fingers look round", |e| e.turned() > 2.0),
        Mark, Pinch(1.5), Wait(60), See("a pinch brings the eyes lower", |e| e.lower() > 1.3),
        Mark, Hold(self::Key::RIGHT, 20), See("an arrow key looks round", |e| e.turned() > 5.0),
        Do(Cmd::Frame),
        // a pie by keys: V, L(ight), E(vening)
        Key(self::Key::V), See("V opens a menu", |e| e.menu() == Some(Menu::View)),
        Key(self::Key::L), See("L opens the light", |e| e.menu() == Some(Menu::Hour)),
        Key(self::Key::BACKSPACE), See("Backspace goes up", |e| e.menu() == Some(Menu::View)),
        Key(self::Key::L), Key(self::Key::E), See("it is evening", |e| e.menu().is_none() && e.view().hour == Hour::Evening),
        Key(self::Key::N), Key(self::Key::ESCAPE), See("Esc closes", |e| e.menu().is_none()),
        Key(self::Key::QUOTELEFT), Click(Vector2::new(2.0, 2.0)), See("a click beside closes", |e| e.menu().is_none()),
        // find
        Key(self::Key::N), See("N opens a menu", |e| e.menu() == Some(Menu::Navigation)), Key(self::Key::ESCAPE),
        Do(Cmd::FindLand), Wait(2), See("the finder is open", |e| e.finding()), Type("plain"), Key(self::Key::ENTER), Wait(5),
        See("a plain", |e| !e.finding() && e.view().land.is_some() && !e.land_name().is_empty()),
        Key(self::Key::B), Wait(5), See("back to the land that fits", |e| e.view().land.is_none() && e.view().mode == Mode::Land),
        Key(self::Key::SPACE), Wait(5), See("it moves", |e| e.view().moves), Key(self::Key::SPACE),
        Key(self::Key::I), See("a card", |e| e.card_open()), Key(self::Key::TAB), Key(self::Key::I), See("no card", |e| !e.card_open()),
        Key(self::Key::SLASH), Key(self::Key::ESCAPE),
    ];
    for m in Mode::ALL {
        s.extend([Do(Cmd::Mode(m)), Wait(4), See("a mesh in each mode", |e| e.triangles() > 100)]);
    }
    s.extend([
        // in space now: over the planet
        Wait(5), See("the living planet", |e| e.space().is_some_and(|s| s.body().is_some_and(|(_, b)| b.living.is_some()))),
        Do(Cmd::Mode(Mode::Land)), Wait(5),
        // on the land now
        Wait(20), See("the land is complete", |e| e.ready()),
        Mark, Hold(self::Key::W, 40), See("W walks", |e| e.walked() > 0.5),
        Mark, Drag(middle, middle + Vector2::new(100.0, 0.0)), Wait(20), See("a drag looks round", |e| e.turned() > 5.0),
        Do(Cmd::World(1)), Wait(5), See("the next land", |e| e.view().world == 1 && e.view().mode == Mode::Land),
        Do(Cmd::Back), Wait(5), See("back to the land before", |e| e.view().world == 0 && e.view().mode == Mode::Land),
        Do(Cmd::World(1)), Wait(5),
    ]);
    s.extend(Hour::ALL.map(|h| Do(Cmd::Hour(h))));
    // all commands of the table, and some random worlds
    s.extend(KEYS.iter().filter(|b| !matches!(b.cmd, Cmd::Snapshot | Cmd::Copy)).flat_map(|b| [Do(b.cmd), Wait(1), Key(self::Key::ESCAPE)]));
    s.extend([Do(Cmd::Mode(Mode::Land)), Wait(5)]);
    s.extend((0..6).flat_map(|_| [Do(Cmd::RandomWorld), Wait(5), See("a random land", |e| e.ready() && e.triangles() > 1000)]));
    s
}

/// From the land to the galaxy and back
fn space() -> Vec<Step> {
    use Step::*;
    let middle = MIDDLE;
    let mut s = vec![
        Do(Cmd::Mode(Mode::Land)), Wait(5), See("a land", |e| e.ready()),
        // up with one key: from the land to the galaxy
        Hold(self::Key::MINUS, 700), See("the zoom leaves the land", |e| e.view().mode == Mode::Space),
    ];
    // in space each key is one level of detail
    s.extend((0..16).flat_map(|_| [Key(self::Key::MINUS), Wait(70)]));
    s.push(See("and goes to the galaxy", |e| e.far() > 1e21));
    // each level, and what must be there
    let levels: [(self::Key, &'static str, Check); 7] = [
        (self::Key::KEY_2, "2: a planet", |e| e.space().is_some_and(|s| s.body().is_some())),
        (self::Key::KEY_3, "3: a system", |e| e.space().is_some_and(|s| s.system().is_some() && s.body().is_none()) && (1e9..1e15).contains(&e.far())),
        (self::Key::KEY_4, "4: stars", |e| (4e17..6e17).contains(&e.far())),
        (self::Key::KEY_5, "5: clouds", |e| (1e19..2e19).contains(&e.far())),
        (self::Key::KEY_6, "6: the galaxy", |e| e.far() > 1e21),
        (self::Key::KEY_7, "7: the core", |e| (4e17..6e17).contains(&e.far()) && e.space().unwrap().target().ly().length() < 1.0),
        (self::Key::KEY_8, "8: the hole", |e| e.space().unwrap().hole_near()),
    ];
    s.extend(levels.into_iter().flat_map(|(k, what, check)| [Key(k), Wait(3), See(what, check)]));
    s.extend([
        Key(self::Key::B), Wait(3), See("B flies back to the core", |e| (4e17..6e17).contains(&e.far())),
        Mark, Drag(middle, middle + Vector2::new(100.0, 0.0)), Wait(20), See("a drag turns space", |e| e.turned() > 5.0),
        Mark, Pinch(1.5), Wait(60), See("a pinch goes nearer in space", |e| e.farther() < 0.75),
        Key(self::Key::KEY_4), Wait(40), See("stars", |e| e.triangles() > 1000), ClickName, Wait(3),
        See("a click on a name flies to it", |e| e.far() < 3e17),
        Key(self::Key::I), See("a card in space", |e| e.card_open()), Key(self::Key::I),
        Key(self::Key::SPACE), Wait(30), Key(self::Key::SPACE),
        Do(Cmd::RandomWorld), Wait(5), See("another planet, and it is selected", |e| e.selected().is_some_and(|s| !s.1)), See("another planet", |e| e.space().is_some_and(|s| s.body().is_some())),
        Do(Cmd::Closest), Wait(5), See("the closest living world", |e| e.space().is_some_and(|s| s.body().is_some_and(|(_, b)| b.living.is_some())) && e.view().star.is_some()),
        Do(Cmd::Now), Wait(3), See("it is now", |e| e.space().is_some_and(|s| s.real)),
        // 1 goes down to the selected planet with life
        Do(Cmd::Level(Level::Land)), Wait(10), See("1 lands on the selected planet", |e| e.view().mode == Mode::Land),
        Do(Cmd::Mode(Mode::Space)), Wait(10),
        // the card stays with the cloud that was clicked
        Key(self::Key::KEY_7), Wait(400), Key(self::Key::KEY_5), Wait(400), See("a cloud has a name", |e| e.a_cloud().is_some()), ClickCloud, Wait(3), See("a click selects a cloud", |e| e.selected().is_some_and(|s| s.1)),
        GoLone, Wait(30), See("a star with no system is near", |e| e.a_lone().is_some()),
        ClickLone, Wait(400), See("a click flies to that star", |e| e.space().is_some_and(|s| s.lone().is_some_and(|l| (40.0..80.0).contains(&(s.cam.now.far / l.metres()))))),
        GoLone, Wait(400),
    ]);
    s.extend((0..34).flat_map(|_| [PinchLone(1.5), Wait(12)]));
    s.extend([
        Wait(60), See("the zoom comes to that star, and not into it", |e| e.space().is_some_and(|s| s.lone().is_some_and(|l| (1.0..3.0).contains(&(s.cam.now.far / l.metres()))))),
        Key(self::Key::KEY_5), Wait(400), ClickCloud, Wait(3),
        Key(self::Key::I), Wait(20), See("the card of the cloud", |e| e.card_open() && e.selected().is_some_and(|s| s.1)), Key(self::Key::I),
        Do(Cmd::RandomWorld), Wait(5),
    ]);
    // and down again, a level at a time: through the clouds to the ground
    s.extend((0..10).flat_map(|_| [Key(self::Key::EQUAL), Wait(70)]));
    s.extend([See("the zoom lands", |e| e.view().mode == Mode::Land)]);
    s
}

impl Robot {
    /// Part 1: lands and menus. Part 2: space. They can run at the same time.
    pub fn new(part: u8) -> Self {
        Robot { steps: match part { 1 => lands(), _ => space() }, next: 0, wait: 8, patience: 0, since: None, held: None, worst: 0.0, faults: vec![] }
    }
}

fn key(k: Key, down: bool, c: Option<char>) {
    let mut e = InputEventKey::new_gd();
    e.set_keycode(k);
    e.set_pressed(down);
    e.set_unicode(c.map_or(0, |c| c as u32));
    Input::singleton().parse_input_event(&e);
}
fn tap(k: Key, c: Option<char>) {
    key(k, true, c);
    key(k, false, c);
}
fn button(at: Vector2, down: bool) {
    let mut e = InputEventMouseButton::new_gd();
    e.set_button_index(MouseButton::LEFT);
    e.set_position(at);
    e.set_global_position(at);
    e.set_pressed(down);
    Input::singleton().parse_input_event(&e);
}

impl Robot {
    /// One frame. Some(true): all is well, and it is finished.
    pub fn step(&mut self, app: &mut Explorer, dt: f64) -> Option<bool> {
        self.worst = self.worst.max(dt);
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        if let Some(k) = self.held.take() {
            key(k, false, None);
        }
        let Some(step) = self.steps.get(self.next) else {
            self.faults.iter().for_each(|f| godot_print!("self-test: FAULT: {f}"));
            godot_print!("self-test: {} steps, slowest frame {:.0} ms", self.steps.len(), self.worst * 1000.0);
            return Some(self.faults.is_empty());
        };
        // look only when the fades are over; a fade that never ends is a fault
        if matches!(step, Step::See(..)) && !app.settled() {
            self.patience += 1;
            // the frames are fast here, but the other threads are not
            if self.patience < 1500 || self.since.get_or_insert_with(Instant::now).elapsed().as_secs() < 15 {
                return None;
            }
            self.faults.push("a mesh never settles".into());
        }
        (self.patience, self.since) = (0, None);
        self.next += 1;
        self.wait = 2;
        match step {
            Step::Do(c) => app.give(*c),
            Step::Key(k) => tap(*k, None),
            Step::Type(t) => t.chars().for_each(|c| tap(self::Key::NONE, Some(c))),
            Step::Drag(a, b) => {
                button(*a, true);
                for k in 1..=5 {
                    let mut e = InputEventMouseMotion::new_gd();
                    e.set_position(*a + (*b - *a) * (k as f32 / 5.0));
                    e.set_relative((*b - *a) / 5.0);
                    e.set_button_mask(MouseButtonMask::LEFT);
                    Input::singleton().parse_input_event(&e);
                }
                button(*b, false);
            }
            Step::Fingers(d) => {
                let mut e = InputEventPanGesture::new_gd();
                e.set_delta(*d);
                Input::singleton().parse_input_event(&e);
            }
            Step::Pinch(f) => {
                let mut e = InputEventMagnifyGesture::new_gd();
                e.set_factor(*f);
                Input::singleton().parse_input_event(&e);
            }
            Step::GoLone => if !app.go_lone() {
                self.faults.push("no star with no system".into());
            },
            Step::PinchLone(f) => if let Some(at) = app.a_lone() {
                let mut e = InputEventMagnifyGesture::new_gd();
                e.set_factor(*f);
                e.set_position(at);
                Input::singleton().parse_input_event(&e);
            },
            Step::ClickLone => if let Some(at) = app.a_lone() {
                button(at, true);
                button(at, false);
            },
            Step::Click(at) => {
                button(*at, true);
                button(*at, false);
            }
            Step::ClickName | Step::ClickCloud => match if matches!(step, Step::ClickName) { app.a_name() } else { app.a_cloud() } {
                Some(at) => {
                    button(at, true);
                    button(at, false);
                }
                None => self.faults.push(format!("no name to click: {}", app.names())),
            },
            Step::Hold(k, n) => {
                key(*k, true, None);
                self.held = Some(*k);
                self.wait = *n;
            }
            Step::Wait(n) => self.wait = *n,
            Step::Mark => app.mark(),
            Step::See(what, check) => {
                self.wait = 0;
                if !check(app) {
                    self.faults.push(format!("{what} (now: {})", app.view().line(app.atlas(), &Default::default())));
                }
            }
        }
        None
    }
}
