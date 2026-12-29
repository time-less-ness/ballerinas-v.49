//! The node `Explorer`: events in, commands done, a picture out.

use crate::args::Args;
use crate::command::{of_key, Cmd, Level, Life};
use crate::sky;
use crate::hud::{length, Hud};
use crate::menus::{Menu, State};
use crate::selftest::Robot;
use crate::view::*;
use ballerinas_core::atlas::Atlas;
use ballerinas_core::form::recipes;
use ballerinas_core::place::Place;
use ballerinas_core::seed::seed;
use ballerinas_core::space::{ladder, Spot, LIGHT_YEAR};
use ballerinas_core::time::Time;
use ballerinas_stage::camera::{Orbit, OrbitPose, Walk, FIELD};
use ballerinas_stage::input::{Act, Pointer, Sign};
use ballerinas_stage::render::{v3, Paint};
use ballerinas_stage::scene::{About, Found, Goal, Land, Light, Living, Shown, Space, Stage, LOWEST};
use ballerinas_stage::ui::{theme, Ask, Finder, Inbox, NameTags, Pie, Row, Shelf, ShelfRow, Slice};
use crate::catalogue::{Catalogue, Entry};
use glam::{vec2, vec3, DVec2, DVec3, Vec3};
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{Camera3D, CanvasLayer, Control, DisplayServer, Engine, INode3D, Input, InputEvent, InputEventKey, InputEventMouseButton, Node3D, Os, ProjectSettings, RenderingServer, Time as Clock};
use godot::classes::display_server::VSyncMode;
use godot::global::{Key, MouseButton};
use godot::prelude::*;
use std::sync::OnceLock;

static ATLAS: OnceLock<Atlas> = OnceLock::new();

/// The first look: from the front and a little from above
const START: OrbitPose = OrbitPose { yaw: 38.0, pitch: 14.0, distance: 3.0, target: Vec3::ZERO };
/// Views that B (back) remembers
const MEMORY: usize = 100;
/// Rows in the finder
const ROWS: usize = 200;
/// The keys that are held down: forward, back, left, right, up, down
const HELD: [Key; 6] = [Key::W, Key::S, Key::A, Key::D, Key::R, Key::F];
/// Left, right, up, down: they turn the view
const ARROWS: [Key; 4] = [Key::LEFT, Key::RIGHT, Key::UP, Key::DOWN];
/// Pixels of a drag each second
const ARROW_SPEED: f32 = 250.0;
/// Farther and nearer; the second ones are on the number block
const ZOOMS: [[Key; 2]; 2] = [[Key::MINUS, Key::KP_SUBTRACT], [Key::EQUAL, Key::KP_ADD]];
/// The white of the clouds between a land and space
const CLOUDS: Color = Color::from_rgb(0.86, 0.90, 0.94);

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct Explorer {
    it: Option<App>,
    base: Base<Node3D>,
}

/// What exists when the program has started
struct App {
    args: Args,
    view: View,
    detail: Detail,
    history: Vec<View>,
    // what there is to see
    place: Place,
    things: Vec<Shown<'static>>,
    stage: Stage,
    land: Option<Land>,
    /// Made at the first look, and then kept
    space: Option<Space>,
    /// Frames of --flight
    flown: u32,
    names: NameTags,
    light: Light,
    paint: Paint,
    // the eyes
    camera: Gd<Camera3D>,
    orbit: Orbit,
    walk: Walk,
    /// Frame the things when their meshes are there
    fresh: bool,
    /// The camera is on the side for a line-up
    fresh_pose: bool,
    // the interface
    pointer: Pointer,
    hud: Hud,
    pie: Pie,
    menu: Option<Menu>,
    /// The commands of the open menu
    slices: Vec<Cmd>,
    menu_at: Vector2,
    picked: Inbox<usize>,
    finder: Finder,
    /// The interest catalogue, its list at the left (`rows`: the entries that it shows), and the question for words
    catalogue: Catalogue,
    shelf: Shelf,
    shelf_box: Inbox<ShelfRow>,
    rows: Vec<usize>,
    /// The words of its search, and the column it is sorted by (A to Z: true)
    shelf_words: String,
    shelf_sort: (usize, bool),
    ask: Ask,
    answers: Inbox<String>,
    /// The view that waits for its words: its title and its line
    adding: Option<(String, String)>,
    /// Open the card when the thing of --select is there
    card_wanted: bool,
    /// The regions that the names are about: they change a little after the edge
    regions: sky::Held,
    found: Vec<usize>,
    family: Option<usize>,
    /// The thing in space that the card tells about: the last one that was clicked, or that the view came to
    selected: Option<Found>,
    /// --select: the name of a thing to select when it is there (clouds come a little after the start), and frames left
    want: Option<(String, u32)>,
    /// What the view is fixed to
    fixed: Option<u64>,
    /// The menu that stays open after a step
    again: Option<Menu>,
    typed: Inbox<Row>,
    labels: bool,
    bare: bool,
    all_inputs: bool,
    /// A letter for a menu does not also walk: these keys wait until they come up
    blocked: Vec<Key>,
    todo: Vec<Cmd>,
    /// The next change in space is a flight, not a cut
    flies: bool,
    /// The next land comes from above
    falls: bool,
    // time
    clock: f64,
    dice: u64,
    frames: u32,
    /// For --bench: frames, seconds, and milliseconds of the two processors
    sums: [f64; 5],
    /// For --bench in space: the lines of the gas, for how long they are the same, and all seconds
    steady: (f32, f64, f64),
    worst: f64,
    facts_wait: f32,
    robot: Option<Robot>,
    /// For the robot: yaw, distance, place
    mark: (f32, f32, glam::DVec2),
    mark_far: f64,
}

#[godot_api]
impl INode3D for Explorer {
    fn ready(&mut self) {
        let given: Vec<String> = Os::singleton().get_cmdline_user_args().as_slice().iter().map(GString::to_string).collect();
        // the picture of the galaxy goes before the galaxy
        let made = crate::args::map_of(&given).and_then(|_| {
            let atlas = ATLAS.get_or_init(Atlas::load);
            Args::parse(given, atlas).and_then(|a| App::new(&mut self.to_gd().upcast(), atlas, a))
        });
        match made {
            Ok(a) => self.it = Some(a),
            Err(e) => {
                println!("{e}");
                self.quit(if e == crate::args::USE { 0 } else { 2 });
            }
        }
    }

    fn exit_tree(&mut self) {
        // not `person()`: a picture is no longer one when it is saved
        if let (true, Some(w)) = (self.it.as_ref().is_some_and(|a| a.args.keep_window), self.base().get_window()) {
            crate::window::keep(&w);
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if let Some(a) = &mut self.it {
            a.event(&event);
        }
    }

    /// Before the interface: an open menu or list takes the keys first
    fn input(&mut self, event: Gd<InputEvent>) {
        if self.it.as_mut().is_some_and(|a| a.first(&event)) {
            if let Some(mut v) = self.base().get_viewport() {
                v.set_input_as_handled();
            }
        }
    }

    fn process(&mut self, dt: f64) {
        let Some(mut a) = self.it.take() else { return };
        a.frame(dt);
        self.it = Some(a);
        // the robot looks at the program from outside
        if let Some(mut r) = self.it.as_mut().and_then(|a| a.robot.take()) {
            match r.step(self, dt) {
                Some(ok) => {
                    godot_print!("self-test: {}", if ok { "ok" } else { "failed" });
                    self.quit(if ok { 0 } else { 1 });
                }
                None => self.it.as_mut().unwrap().robot = Some(r),
            }
        }
        self.shot();
        self.bench(dt);
    }
}

impl Explorer {
    fn quit(&self, code: i32) {
        if let Some(mut t) = self.base().get_tree_or_null() {
            t.quit_ex().exit_code(code).done();
        }
    }
    /// --shot: when all is there, save the picture and stop
    fn shot(&mut self) {
        let Some(a) = &mut self.it else { return };
        let Some(file) = a.args.shot.clone() else { return };
        // the first frames have no fonts and no shaders yet; a moving thing must be in the middle of a beat
        if a.flown == 0 && (a.frames < 40 || !a.settled() || a.in_space() && !a.space.as_ref().unwrap().calm()) {
            return;
        }
        if a.args.flight > 0 {
            // it flies for a second before the first one
            a.flown += 1;
            if a.flown > 30 {
                a.save(&file.replace(".png", &format!("-{}.png", a.flown - 30)));
            }
            if a.flown < 30 + a.args.flight {
                return;
            }
        }
        a.args.shot = None;
        let ok = a.args.flight > 0 || a.save(&file);
        self.quit(if ok { 0 } else { 1 });
    }
}

impl Explorer {
    /// --bench: the mean of 60 frames, about 2 seconds with the start. The view stands still in space. There it waits until
    /// the number of lines of the gas is steady (6 seconds at most), or the mean is of pictures of different sizes.
    fn bench(&mut self, dt: f64) {
        let Some(a) = self.it.as_mut().filter(|a| a.args.bench) else { return };
        let mut server = RenderingServer::singleton();
        let port = a.camera.get_viewport().expect("a window").get_viewport_rid();
        let gas = a.space.as_ref().map(|s| s.gas_cost());
        if a.frames == 1 {
            DisplayServer::singleton().window_set_vsync_mode(VSyncMode::DISABLED);
            server.viewport_set_measure_render_time(port, true);
        }
        let lines = a.space.as_ref().filter(|_| a.in_space()).map(|s| s.glow_lines() as f32);
        a.steady.2 += dt;
        if let Some(l) = lines {
            if l != a.steady.0 && a.steady.2 < 6.0 {
                a.steady = (l, 0.0, a.steady.2);
                a.sums = [0.0; 5];
                a.worst = 0.0;
            }
            a.steady.1 += dt;
        }
        if a.frames > 60 && (lines.is_none() || a.steady.1 > 0.8 || a.steady.2 > 6.0) {
            a.worst = a.worst.max(dt);
            let s = &mut a.sums;
            for (s, v) in s.iter_mut().zip([1.0, dt, server.viewport_get_measured_render_time_cpu(port), server.viewport_get_measured_render_time_gpu(port) + gas.unwrap_or(0.0), gas.unwrap_or(0.0)]) {
                *s += v;
            }
        }
        if a.sums[0] >= 60.0 {
            let [n, s, cpu, gpu, gas] = a.sums;
            let lines = a.space.as_ref().filter(|_| a.in_space()).map_or(String::new(), |s| format!(", gas {:.2} ms at {} lines", gas / n, s.glow_lines()));
            println!("bench: {:.2} ms a frame, the slowest {:.1} (drawing: CPU {:.2}, GPU {:.2}), {} triangles{lines}", s / n * 1000.0, a.worst * 1000.0, cpu / n, gpu / n, a.triangles());
            a.args.bench = false;
            self.quit(0);
        }
    }
}

/// For the robot
impl Explorer {
    fn a(&self) -> &App {
        self.it.as_ref().expect("the program has started")
    }
    pub fn give(&mut self, c: Cmd) {
        self.it.as_mut().unwrap().todo.push(c);
    }
    pub fn atlas(&self) -> &'static Atlas {
        ATLAS.get().unwrap()
    }
    pub fn view(&self) -> &View {
        &self.a().view
    }
    pub fn menu(&self) -> Option<Menu> {
        self.a().menu
    }
    pub fn finding(&self) -> bool {
        self.a().finder.is_open()
    }
    pub fn card_open(&self) -> bool {
        self.a().hud.card.is_open()
    }
    /// The thing that the card in space tells about, and if it is a cloud
    pub fn selected(&self) -> Option<(&str, bool)> {
        self.a().selected.as_ref().map(|f| (f.title.as_str(), matches!(f.about, About::Cloud(_))))
    }
    /// The place in the window of the name of a cloud
    pub fn a_cloud(&self) -> Option<Vector2> {
        let half = self.a().size() / 2.0;
        let s = self.space()?;
        s.marks(None).iter().find(|m| s.under(m.at).is_some_and(|u| u.2.title == m.title && matches!(u.2.about, About::Cloud(_)))).map(|m| half + Vector2::new(m.at.x as f32, m.at.y as f32))
    }
    pub fn item_name(&self) -> &str {
        &self.atlas().library.items[self.view().item].name
    }
    pub fn triangles(&self) -> usize {
        self.a().triangles()
    }
    /// No mesh is on its way
    pub fn settled(&self) -> bool {
        self.a().land.is_some() || self.a().settled()
    }
    pub fn ready(&self) -> bool {
        self.a().land.as_ref().is_some_and(|l| l.ready())
    }
    pub fn mark(&mut self) {
        let a = self.it.as_mut().unwrap();
        a.mark = (a.yaw(), a.orbit.goal.distance, a.walk.at);
        a.mark_far = a.space.as_ref().map_or(0.0, |s| s.cam.now.far);
    }
    /// Metres from the target in space
    pub fn far(&self) -> f64 {
        self.a().space.as_ref().map_or(0.0, |s| s.cam.now.far)
    }
    pub fn farther(&self) -> f64 {
        self.far() / self.a().mark_far
    }
    pub fn space(&self) -> Option<&Space> {
        self.a().space.as_ref().filter(|_| self.a().in_space())
    }
    /// What the window has, for a fault
    pub fn names(&self) -> String {
        format!("{} {:?}", self.a().size(), self.space().map(|s| s.marks(None)))
    }
    /// The place in the window of a name that is not the one in the middle
    pub fn a_name(&self) -> Option<Vector2> {
        let half = self.a().size() / 2.0;
        self.space()?.marks(None).iter().filter(|m| m.at.length() > 60.0).map(|m| half + Vector2::new(m.at.x as f32, m.at.y as f32)).next()
    }
    pub fn turned(&self) -> f32 {
        (self.a().yaw() - self.a().mark.0).abs()
    }
    pub fn nearer(&self) -> f32 {
        self.a().mark.1 / self.a().orbit.goal.distance
    }
    pub fn walked(&self) -> f64 {
        self.a().walk.at.distance(self.a().mark.2)
    }
}

impl App {
    fn new(root: &mut Gd<Node3D>, atlas: &'static Atlas, args: Args) -> Result<Self, String> {
        let paint = Paint::load()?;
        let light = Light::new(root);
        let stage = Stage::new(root)?;
        let mut camera = Camera3D::new_alloc();
        camera.set_fov(FIELD);
        // ragged edges on a land and a stage; not in space (`light.space`)
        let rough = ballerinas_stage::render::rough::effect(args.rough);
        let mut comp = godot::classes::Compositor::new_gd();
        comp.set_compositor_effects(&array![&rough.clone().upcast::<godot::classes::CompositorEffect>()]);
        camera.set_compositor(&comp);
        root.add_child(&camera);

        if args.self_test > 0 {
            // with no window the picture is 64 pixels wide, and names have no room
            if let Some(mut w) = root.get_window() {
                w.set_size(Vector2i::new(1600, 1000));
            }
        } else if let (true, Some(mut w)) = (args.person(), root.get_window()) {
            crate::window::open(&mut w, args.keep_window);
        }
        let mut layer = CanvasLayer::new_alloc();
        root.add_child(&layer);
        let mut screen = Control::new_alloc();
        screen.set_anchors_preset(LayoutPreset::FULL_RECT);
        screen.set_mouse_filter(MouseFilter::IGNORE);
        screen.set_theme(&theme());
        layer.add_child(&screen);
        let names = NameTags::new(&mut screen);
        let hud = Hud::new(&mut screen);
        let typed = Inbox::default();
        let finder = Finder::new(&mut screen, "Type a name: gull, oak, dune ...", typed.clone());
        let (shelf_box, answers) = (Inbox::default(), Inbox::default());
        let shelf = Shelf::new(&mut screen, "Interest catalogue", &["Thing", "Your words"], shelf_box.clone());
        let ask = Ask::new(&mut screen, answers.clone());
        let pie = Pie::new(&mut screen);
        DisplayServer::singleton().call_deferred("window_set_title", &["Ballerinas explorer".to_variant()]);

        let (place, things) = args.view.things(atlas);
        let mut a = App {
            view: args.view.clone(),
            detail: args.detail,
            history: vec![],
            place,
            things,
            stage,
            land: None,
            space: None,
            flown: 0,
            names,
            light,
            paint,
            camera,
            orbit: Orbit::new(START),
            walk: Walk::new(glam::DVec2::ZERO, 0.0),
            fresh: true,
            fresh_pose: false,
            pointer: Pointer::default(),
            hud,
            pie,
            menu: None,
            slices: vec![],
            menu_at: Vector2::ZERO,
            picked: Inbox::default(),
            finder,
            catalogue: Catalogue::load(),
            shelf,
            shelf_box,
            rows: vec![],
            shelf_words: String::new(),
            // by the words that the person gave each view
            shelf_sort: (1, true),
            ask,
            answers,
            adding: None,
            card_wanted: false,
            regions: Default::default(),
            found: vec![],
            family: None,
            selected: None,
            want: args.select.clone().map(|n| (n, 600)),
            fixed: None,
            again: None,
            typed,
            labels: true,
            bare: args.bare,
            all_inputs: false,
            blocked: vec![],
            todo: vec![],
            flies: false,
            falls: false,
            clock: 0.0,
            // a new order of random things for each start, but not for the robot
            dice: if args.self_test > 0 { 1 } else { Clock::singleton().get_unix_time_from_system() as u64 },
            frames: 0,
            sums: [0.0; 5],
            steady: (0.0, 0.0, 0.0),
            worst: 0.0,
            facts_wait: 0.0,
            robot: (args.self_test > 0).then(|| Robot::new(args.self_test)),
            mark: Default::default(),
            mark_far: 0.0,
            args,
        };
        a.set_scene();
        a.hud.show(!a.bare);
        let (turn, zoom) = (a.args.turn, a.args.zoom);
        if a.in_space() {
            let s = a.space.as_mut().unwrap();
            s.cam.turn(turn.0 as f64, turn.1 as f64);
            s.cam.now = s.cam.goal;
        } else if a.land.is_some() {
            a.walk.turn(turn.0, turn.1);
            a.walk.zoom(zoom);
            // a picture has no time to rise or sink
            a.walk.height /= zoom;
        } else {
            a.orbit.turn(turn.0, turn.1);
        }
        if a.args.card && a.want.is_some() {
            a.card_wanted = true;
        } else if a.args.card {
            a.todo.push(Cmd::Card);
        }
        if a.args.help {
            a.todo.push(Cmd::Help);
        }
        if let Some(m) = a.args.menu {
            a.todo.push(Cmd::Open(match m { 'N' => Menu::Navigation, 'P' => Menu::Place, _ => Menu::View }));
        }
        Ok(a)
    }

    fn atlas(&self) -> &'static Atlas {
        ATLAS.get().unwrap()
    }
    fn size(&self) -> Vector2 {
        self.camera.get_viewport().map_or(Vector2::new(1600.0, 1000.0), |v| v.get_visible_rect().size)
    }
    fn mouse(&self) -> Vector2 {
        self.camera.get_viewport().map_or(Vector2::ZERO, |v| v.get_mouse_position())
    }
    /// All of the view is there
    fn settled(&self) -> bool {
        match (&self.land, &self.space) {
            (_, Some(s)) if self.in_space() => s.ready(),
            (Some(l), _) => l.ready(),
            _ => self.stage.settled,
        }
    }
    fn in_space(&self) -> bool {
        self.view.mode == Mode::Space && self.space.is_some()
    }
    fn triangles(&self) -> usize {
        if let (true, Some(s)) = (self.in_space(), &self.space) {
            return s.stars();
        }
        self.land.as_ref().map_or_else(|| self.stage.triangles(), |l| l.triangles())
    }
    fn yaw(&self) -> f32 {
        if let (true, Some(s)) = (self.in_space(), &self.space) {
            return s.cam.goal.yaw as f32;
        }
        if self.land.is_some() { self.walk.yaw } else { self.orbit.goal.yaw }
    }

    // ---- events

    /// An open menu or list, before the buttons get the event. True: it is used.
    fn first(&mut self, event: &Gd<InputEvent>) -> bool {
        if let Ok(k) = event.clone().try_cast::<InputEventKey>() {
            if !k.is_pressed() {
                return false;
            }
            let key = k.get_keycode();
            if self.ask.is_open() && key == Key::ESCAPE {
                self.ask.close();
                self.adding = None;
                return true;
            }
            if self.finder.is_open() {
                match key {
                    Key::ESCAPE => self.finder.close(),
                    Key::DOWN => self.finder.step(1),
                    Key::UP => self.finder.step(-1),
                    _ => return false,
                }
                return true;
            }
            if let (Some(menu), false) = (self.menu, k.is_echo()) {
                self.blocked.push(key);
                match key {
                    Key::ESCAPE => self.close_menu(),
                    Key::BACKSPACE => match menu.above() { Some(m) => self.open_menu(m), None => self.close_menu() },
                    _ => {
                        let letter = char::from_u32(key.ord() as u32).filter(|c| c.is_ascii_alphanumeric());
                        // the letters of the menu go before the key that opened it
                        match (letter.and_then(|c| self.pie.key(c)), of_key(key)) {
                            (Some(i), _) => self.picked.put(i),
                            (None, Some(Cmd::Open(m))) if m == menu => self.close_menu(),
                            (None, Some(c @ Cmd::Open(_))) => self.todo.push(c),
                            _ => return false,
                        }
                    }
                }
                return true;
            }
            // the catalogue at the left, after a menu
            if self.shelf.is_open() && key == Key::ESCAPE {
                self.shelf.close();
                return true;
            }
        }
        false
    }

    fn event(&mut self, event: &Gd<InputEvent>) {
        if let Ok(k) = event.clone().try_cast::<InputEventKey>() {
            if k.is_pressed() && !k.is_ctrl_pressed() && !k.is_meta_pressed() {
                let key = k.get_keycode();
                let lod = match key { Key::MINUS | Key::KP_SUBTRACT => -1, Key::EQUAL | Key::PLUS | Key::KP_ADD => 1, _ => 0 };
                if key == Key::ESCAPE {
                    self.hud.help.close();
                } else if lod != 0 && self.in_space() {
                    if !k.is_echo() {
                        self.todo.push(Cmd::Lod(lod));
                    }
                } else if let Some(c) = of_key(key) {
                    if !k.is_echo() {
                        self.todo.push(c);
                    }
                }
            }
            return;
        }
        // a click beside an open menu or list closes it, and does nothing else
        if self.menu.is_some() || self.finder.is_open() {
            if let Ok(b) = event.clone().try_cast::<InputEventMouseButton>() {
                if b.is_pressed() && matches!(b.get_button_index(), MouseButton::LEFT | MouseButton::RIGHT) {
                    self.close_menu();
                    self.finder.close();
                }
            }
            return;
        }
        let Some(sign) = self.pointer.read(event) else { return };
        match sign {
            Sign::Press(_) => {}
            Sign::Click(at) => self.go(at),
            Sign::Do(act, at) => self.act(act, at),
        }
    }
    /// A move of the hand, at a place of the window
    fn act(&mut self, act: Act, at: Vector2) {
        let size = self.size();
        if self.in_space() {
            let s = self.space.as_mut().unwrap();
            let from_middle = at - size / 2.0;
            match act {
                Act::Turn(v) => s.cam.turn(v.x as f64, v.y as f64),
                Act::Pan(v) => s.pan(DVec2::new(v.x as f64, v.y as f64)),
                Act::Zoom(f) => s.zoom(f as f64, DVec2::new(from_middle.x as f64, from_middle.y as f64)),
            }
        } else if self.land.is_some() {
            match act {
                Act::Turn(v) => self.walk.turn(v.x, v.y),
                Act::Pan(v) => self.walk.pan(v.x, v.y),
                Act::Zoom(f) => self.walk.zoom(f),
            }
        } else {
            let from_middle = at - size / 2.0;
            match act {
                Act::Turn(v) => self.orbit.turn(v.x, v.y),
                Act::Pan(v) => self.orbit.pan(v.x, v.y, size.y),
                Act::Zoom(f) => self.orbit.zoom(f, vec2(from_middle.x, from_middle.y), size.y),
            }
        }
    }

    // ---- menus and the finder

    fn open_menu(&mut self, m: Menu) {
        if self.menu.is_none() {
            self.menu_at = self.mouse();
            if self.args.menu.is_some() {
                self.menu_at = self.size() / 2.0;
            }
        }
        self.finder.close();
        self.hud.help.close();
        let maps = ballerinas_core::space::map::list();
        let map = self.atlas().galaxy.map().map(|m| m.source.as_str());
        let state = State { view: &self.view, detail: self.detail, labels: self.labels, card: self.hud.card.is_open(), maps: &maps, map, weather: self.args.weather };
        let (slices, cmds): (Vec<Slice>, Vec<Cmd>) = m.items(&state).into_iter().unzip();
        self.slices = cmds;
        self.menu = Some(m);
        let picked = self.picked.clone();
        self.pie.open(m.title(), self.menu_at, self.size(), &slices, move |k| picked.put(k));
    }
    fn close_menu(&mut self) {
        self.menu = None;
        self.pie.close();
    }

    fn find(&mut self, text: &str) {
        let atlas = self.atlas();
        let items = &atlas.library.items;
        self.found = atlas.search(text);
        if let Some(f) = self.family {
            self.found.retain(|&k| recipes::family(items[k].recipe as usize) == f);
        }
        let all = self.found.len();
        if text.trim().is_empty() {
            // no text: one thing of each recipe, so the list shows how much there is
            let mut seen = vec![false; recipes::ALL.len()];
            self.found.retain(|&k| !std::mem::replace(&mut seen[items[k].recipe as usize], true));
        }
        self.found.truncate(ROWS);
        let rows: Vec<String> = self.found.iter().map(|&k| format!("{}      {}", items[k].name, items[k].group.to_lowercase())).collect();
        self.finder.fill(&rows, all);
    }

    // ---- commands

    fn change(&mut self, v: View) {
        // in space the camera is free: the same goal again is a way back to it
        if v == self.view && v.mode != Mode::Space {
            return;
        }
        let old = self.here();
        self.history.push(old);
        self.view = v;
        if self.history.len() > MEMORY {
            self.history.remove(0);
        }
        self.show_view();
    }
    fn show_view(&mut self) {
        let atlas = self.atlas();
        (self.place, self.things) = self.view.things(atlas);
        self.set_scene();
    }

    fn set_scene(&mut self) {
        let atlas = self.atlas();
        let from_land = self.land.is_some();
        if let Some(l) = self.land.take() {
            l.free();
        }
        if self.view.mode == Mode::Space {
            match self.open_space(from_land) {
                Ok(()) => return,
                Err(e) => {
                    self.hud.say(&e);
                    self.view.mode = Mode::One;
                }
            }
        }
        if let Some(s) = &mut self.space {
            s.show(false);
            self.flies = false;
        }
        self.light.space(false);
        self.rough(true);
        if self.view.mode == Mode::Land {
            let first = &self.things[0];
            let landing = self.view.landing(atlas, &self.place);
            let living = Living::choose(atlas, &self.place, self.view.chosen(atlas), &landing.biome);
            // the clock of a line that was copied
            if self.args.shot.is_none() {
                self.clock = self.args.time.take().unwrap_or(self.clock);
            }
            let mut root = self.camera.get_parent().expect("a parent").cast::<Node3D>();
            match Land::new(&mut root, &first.thing, &living, &self.paint, self.clock, &landing) {
                Ok(mut l) => {
                    l.sky.force = self.args.weather;
                    let clock = if self.args.shot.is_some() { self.shot_clock() } else { self.clock };
                    // the date of a copied line, or of space where we come from
                    let date = self.args.land_date.take().or(self.space.as_ref().map(|s| s.time));
                    let date = date.unwrap_or_else(|| if self.args.person() { Time::now() } else { Time::from_seconds(3.0) });
                    let star = ballerinas_core::space::suns::Sun::from_star(&self.place.star);
                    l.sky.under(ballerinas_core::heavens::Heavens::new(&atlas.galaxy, &star, landing.biome.at).filter(|_| landing.real()), date, clock);
                    // what a copied line tells holds for this land only
                    match (self.args.day.take(), self.args.hour) {
                        (Some(d), _) => l.sky.set(d, clock),
                        (None, Some(h)) => l.sky.jump(h, clock),
                        _ => {}
                    }
                    self.walk = l.start();
                    if let Some((yaw, pitch)) = self.args.look.take() {
                        (self.walk.yaw, self.walk.pitch) = (yaw as f32, pitch.clamp(-89.0, 89.0) as f32);
                    }
                    let (at, eyes) = (self.args.walk.take(), self.args.eyes.take());
                    if at.is_some() || eyes.is_some() {
                        let at = at.unwrap_or(self.walk.at);
                        self.walk.stand(at, eyes.unwrap_or(self.walk.height), l.height(at));
                    }
                    self.land = Some(l);
                    self.hud.veil(if std::mem::take(&mut self.falls) { self.walk.sink(3200.0, 60.0); CLOUDS } else { Color::BLACK });
                }
                Err(e) => self.hud.say(&e),
            }
        } else {
            self.stage.set(&self.things, self.labels && !self.bare);
            // a line-up is clearer from higher up, and less from the side
            if self.fresh_pose != (self.things.len() > 1) {
                self.fresh_pose = !self.fresh_pose;
                self.first_side();
            }
        }
        self.fresh = self.land.is_none();
        self.stage.show(self.land.is_none());
        self.set_light();
        let first = &self.things[0];
        let more = match self.view.mode {
            Mode::One | Mode::Land => String::new(),
            m => format!("   ({})", m.label().to_lowercase()),
        };
        let title = if self.view.mode == Mode::Kinds { first.thing.entry.recipe().name } else { first.thing.title() };
        self.hud.name(atlas, &self.place, title, &first.thing, &more);
        if self.hud.card.is_open() {
            self.hud.show_card(atlas, &self.things[0].thing, self.all_inputs);
        }
    }
    /// Ragged edges on or off: the effect of the camera (render/rough.rs)
    fn rough(&mut self, on: bool) {
        if let Some(c) = self.camera.get_compositor() {
            for mut e in c.get_compositor_effects().iter_shared() {
                e.set_enabled(on);
            }
        }
    }
    /// Shows space. From another view it starts there at once; in space it flies.
    fn open_space(&mut self, from_land: bool) -> Result<(), String> {
        let atlas = self.atlas();
        let flies = self.flies;
        if self.space.is_none() {
            let mut root = self.camera.get_parent().expect("a parent").cast::<Node3D>();
            let mut s = Space::new(&mut root, atlas)?;
            // for a picture, a measure or the robot it is always the same moment
            if let Some(t) = self.args.date.or((!self.args.person()).then(|| Time::from_seconds(3.0))) {
                (s.time, s.real) = (t, false);
            }
            self.space = Some(s);
        }
        let s = self.space.as_mut().unwrap();
        let goal = self.view.goal(atlas);
        s.show(true);
        s.runs = self.view.moves;
        if from_land {
            // up through the clouds, and then away from the ground
            s.go(&goal, Some(0.0), None, true);
            s.cam.jump(ballerinas_stage::camera::Gaze { far: s.cam.floor + 1.3 * LOWEST, ..s.cam.now });
            s.cam.fly(ballerinas_stage::camera::Gaze { far: s.cam.floor + self.view.far.unwrap_or(1.2 * s.cam.floor), ..s.cam.now });
            if !matches!(self.view.at, At::Planet) {
                s.go(&goal, self.view.far, self.view.look, false);
            }
            self.hud.veil(CLOUDS);
        } else {
            s.go(&goal, self.view.far, self.view.look, !flies);
            if !flies {
                self.hud.veil(Color::BLACK);
            }
        }
        self.flies = true;
        self.stage.show(false);
        self.light.space(true);
        self.rough(false);
        self.camera.set_near(0.01);
        self.camera.set_far(1000.0);
        self.fresh = false;
        // from a bird or a land: that card is about another thing
        if !flies {
            self.hud.card.close();
        }
        self.name_space();
        Ok(())
    }
    /// The moment of a picture
    fn shot_clock(&self) -> f64 {
        self.args.time.unwrap_or(3.0)
    }
    /// The line that opens this view again, with what is selected
    fn copy_line(&self) -> String {
        self.here().line(self.atlas(), &self.extra())
    }
    /// What else is on the screen, for the line of the view
    fn extra(&self) -> Extra {
        let space = self.space.as_ref().filter(|_| self.in_space());
        Extra {
            select: self.selected.as_ref().filter(|_| space.is_some()).map(|f| f.title.clone()),
            date: space.map_or(Time::default(), |s| s.time),
            card: self.hud.card.is_open(),
            bare: self.bare,
            map: self.atlas().galaxy.map().map(|m| m.source.clone()),
            stand: self.land.as_ref().map(|l| {
                let w = &self.walk;
                Stand { at: w.at, look: (w.yaw.rem_euclid(360.0), w.pitch), eyes: w.height, clock: self.clock, date: l.sky.date(self.clock).unwrap_or_default(), day: l.sky.day(self.clock), weather: self.args.weather }
            }),
        }
    }
    /// What this view is about, in a few words: the selected thing, or the place, or the animal
    fn title_now(&self) -> String {
        match (self.space.as_ref().filter(|_| self.in_space()), &self.selected) {
            (Some(_), Some(f)) => f.title.clone(),
            (Some(s), None) => sky::title(self.atlas(), s, &self.regions).title,
            _ => self.things.first().map_or_else(String::new, |t| t.thing.title().to_string()),
        }
    }
    /// The list at the left: the entries with the words of the search, sorted by a column. Empty places go last.
    fn fill_shelf(&mut self) {
        self.rows = self.catalogue.find(&self.shelf_words);
        let (column, up) = self.shelf_sort;
        let all = &self.catalogue.all;
        let key = |i: usize| { let e = &all[i]; if column == 0 { &e.title } else { &e.description }.to_lowercase() };
        self.rows.sort_by(|&a, &b| {
            let (a, b) = (key(a), key(b));
            a.is_empty().cmp(&b.is_empty()).then(if up { a.cmp(&b) } else { b.cmp(&a) })
        });
        let rows: Vec<Vec<String>> = self.rows.iter().map(|&i| vec![all[i].title.clone(), all[i].description.clone()]).collect();
        self.shelf.fill(&rows, self.shelf_sort);
    }
    /// Flies to a view of the catalogue
    fn open_entry(&mut self, e: &Entry) {
        let a = match Args::parse(crate::args::words(&e.view), self.atlas()) {
            Ok(a) => a,
            Err(err) => return self.hud.say(&format!("This view cannot open: {}", err.lines().next().unwrap_or(""))),
        };
        self.want = a.select.clone().map(|n| (n, 600));
        self.card_wanted = a.card;
        if !a.card {
            self.hud.card.close();
        }
        // a land: also where one stood, and when
        if a.view.mode == Mode::Land {
            (self.args.walk, self.args.look, self.args.eyes, self.args.day, self.args.time) = (a.walk, a.look, a.eyes, a.day, a.time);
            (self.args.hour, self.args.weather, self.args.land_date) = (a.hour, a.weather, a.land_date);
            self.history.push(self.here());
            self.view = a.view;
            self.show_view();
        } else {
            self.change(a.view);
        }
        if let (Some(t), true) = (a.date, self.in_space()) {
            let s = self.space.as_mut().unwrap();
            (s.time, s.real) = (t, false);
        }
        if e.version != ballerinas_core::GENERATOR {
            self.hud.say(&format!("Saved with version {} of the galaxy; this is {}. It can look different", e.version, ballerinas_core::GENERATOR));
        }
    }
    /// The galaxy loads once, at the start: another picture of it is a new start, at the same view
    fn restart_with_map(&mut self, map: Option<String>) {
        if map.as_deref() == self.atlas().galaxy.map().map(|m| m.source.as_str()) {
            return self.hud.say("This galaxy is shown now");
        }
        let line = self.here().line(self.atlas(), &Extra { map, ..self.extra() });
        let mut args: Vec<String> = vec!["--path".into(), ProjectSettings::singleton().globalize_path("res://").to_string(), "--".into()];
        args.extend(crate::args::words(&line));
        if !self.args.keep_window {
            args.push("--test-window".into());
        }
        let exe = Os::singleton().get_executable_path();
        if Os::singleton().create_process(&exe, &args.iter().map(GString::from).collect::<PackedStringArray>()) < 0 {
            return self.hud.say("Cannot start the explorer again");
        }
        self.camera.get_tree().quit();
    }
    /// A field has the keyboard, or a menu is open: keys do not move the view
    fn typing(&self) -> bool {
        self.menu.is_some() || self.finder.is_open() || self.ask.is_open() || self.shelf.typing()
    }
    /// The view, with the place where the free camera is now
    fn here(&self) -> View {
        let mut v = self.view.clone();
        let (true, Some(s)) = (self.in_space(), &self.space) else { return v };
        let g = &s.cam.goal;
        (v.far, v.look) = (Some(s.far()), Some((g.yaw, g.pitch)));
        if let Some(y) = s.system() {
            v.star = Some(y.sun.address());
        }
        v.at = match (s.body(), s.system()) {
            (Some((_, b)), _) => At::Body(b.path()),
            // a star, and the target is not far from it
            (_, Some(_)) => At::Star,
            _ => { let p = s.target().ly(); if p.length() < 1e-3 { At::Core } else { At::Point(p.to_array()) } }
        };
        v
    }
    fn name_space(&mut self) {
        let Some(s) = &self.space else { return };
        let t = sky::at_selected(s, self.selected.as_ref(), sky::title(self.atlas(), s, &self.regions));
        let place = sky::place(self.atlas(), s);
        self.hud.place(&t.way, &t.title, format!("{}\n{place}", t.what).trim_end());
        // a star or a planet that the view comes to is selected too
        let fixed = sky::fixed(self.atlas(), s);
        let key = fixed.as_ref().map(|f| f.0);
        if key != self.fixed {
            self.fixed = key;
            self.selected = fixed.map(|f| f.1).or(self.selected.take());
        }
        if let (true, Some(f)) = (self.hud.card.is_open(), &self.selected) {
            self.hud.card.show(&f.title.to_uppercase(), &sky::card(self.atlas(), s, f));
        }
    }
    /// Flies to a thing with a name
    fn visit(&mut self, goal: &Goal) {
        let mut v = View { far: None, look: None, ..self.here() };
        match goal {
            Goal::Point(p, far) => {
                let ly = p.ly();
                (v.at, v.far) = (if ly.length() < 1e-3 { At::Core } else { At::Point(ly.to_array()) }, Some(*far));
            }
            Goal::Star(sun, near) => {
                (v.at, v.star) = (At::Star, Some(sun.address()));
                if *near {
                    v.far = Some(ballerinas_core::space::system::star_view(sun));
                }
            }
            Goal::Body(sun, b) => (v.at, v.star) = (At::Body(b.clone()), Some(sun.address())),
        }
        self.change(v);
    }
    fn level(&mut self, l: Level) {
        let mut v = View { far: None, look: None, ..self.here() };
        let here = self.space.as_ref().filter(|_| self.in_space());
        let point = here.map_or_else(|| ballerinas_core::space::suns::Sun::from_star(&self.place.star).spot, |s| s.target()).ly();
        // from a land or a thing, all levels are round its own star
        if here.is_none() && v.star.is_none() {
            v.star = Some(ballerinas_core::space::suns::Sun::from_star(&self.place.star).address());
        }
        v.mode = Mode::Space;
        let from = |ly: f64| Some(ly * LIGHT_YEAR);
        match l {
            Level::Land => {
                // from a menu: a good place of the planet; from above: the place under the eyes (`on_space`)
                if !self.falls {
                    v.spot = None;
                }
                // the selected planet, or the world with life of the selected star: there, if it has life
                let chosen = match self.selected.as_ref().filter(|_| here.is_some()).map(|f| &f.about) {
                    Some(About::Body(sun, path)) => Some((sun.as_ref(), Some(path.as_str()))),
                    Some(About::Star(sun)) => Some((sun.as_ref(), None)),
                    _ => None,
                };
                if let Some((sun, path)) = chosen {
                    let y = self.atlas().galaxy.system(sun);
                    let living = y.living().map(|k| y.bodies[k].path());
                    if living.is_none() || path.is_some_and(|p| Some(p.to_string()) != living) {
                        return self.hud.say("Only a planet with life has a land to stand on, for now");
                    }
                    v.star = Some(sun.address());
                    v.mode = Mode::Land;
                    return self.change(v);
                }
                let body = here.and_then(|s| s.body());
                if body.is_some_and(|(_, b)| b.living.is_none()) || here.is_some_and(|s| s.system().is_some_and(|y| y.living().is_none())) {
                    return self.hud.say("Only a planet with life has a land to stand on, for now");
                }
                v.mode = Mode::Land;
            }
            Level::Planet => {
                v.at = match here {
                    Some(s) => match (s.body(), s.system()) {
                        (Some((_, b)), _) => At::Body(b.path()),
                        (_, Some(y)) if y.living().is_some() => At::Planet,
                        (_, Some(y)) if y.planets() > 0 => At::Body(y.bodies[0].path()),
                        (_, Some(_)) => return self.hud.say("This star has no planets"),
                        // far from all stars: home
                        _ => { v.star = None; At::Planet }
                    },
                    None => At::Planet,
                }
            }
            Level::System => {
                if here.is_some_and(|s| s.system().is_none()) {
                    v.star = None;
                }
                (v.at, v.look) = (At::Star, Some((v.look.map_or(30.0, |l| l.0), 32.0)));
            }
            Level::Stars => (v.at, v.far) = (At::Point(point.to_array()), from(50.0)),
            Level::Clouds => (v.at, v.far) = (At::Point(point.to_array()), from(1500.0)),
            Level::Galaxy => (v.at, v.far, v.look) = (At::Core, from(125_000.0), Some((25.0, 52.0))),
            Level::Core => (v.at, v.far, v.look) = (At::Core, from(50.0), Some((25.0, 24.0))),
            Level::Hole => (v.at, v.far, v.look) = (At::Core, Some(38.0 * self.atlas().galaxy.hole()), Some((25.0, 9.0))),
        }
        self.change(v);
    }
    /// The address of the star with the nearest living world: to the selected thing, or to the middle of the view. Not the
    /// world where the view is now.
    fn closest(&mut self) -> Option<String> {
        use ballerinas_core::space::suns::Sun;
        let g = &self.atlas().galaxy;
        let home = Sun::from_star(&self.place.star);
        let (from, not) = match self.space.as_ref().filter(|_| self.in_space()) {
            None => (home.spot, Some(home.seed)),
            Some(s) => {
                let from = match self.selected.as_ref().map(|f| &f.about) {
                    Some(About::Cloud(c)) => c.spot,
                    Some(About::Star(sun) | About::Body(sun, _)) => sun.spot,
                    Some(About::Core) => Spot::CORE,
                    Some(About::Region(spot, _)) => *spot,
                    None => s.target(),
                };
                (from, s.body().filter(|(_, b)| b.living.is_some()).map(|(sun, _)| sun.seed))
            }
        };
        match g.closest(&from, not) {
            Some((star, _)) => {
                let sun = Sun::from_star(&star);
                self.hud.say(&format!("The closest living world: {} ly", ladder::number(sun.spot.minus(&from).length() / LIGHT_YEAR)));
                Some(sun.address())
            }
            None => {
                self.hud.say(&format!("No living world within {} ly", ladder::number(ballerinas_core::galaxy::SEARCH as f64 * ballerinas_core::space::CELL / LIGHT_YEAR)));
                None
            }
        }
    }
    fn first_side(&mut self) {
        (self.orbit.goal.yaw, self.orbit.goal.pitch) = if self.fresh_pose { (22.0, 30.0) } else { (START.yaw, START.pitch) };
    }
    fn set_light(&mut self) {
        // shadows and air: metres on the land, units on the stage
        let (reach, haze) = if self.land.is_some() { (260.0, 0.00022) } else { (self.stage.wide.length() * 1.5 + 12.0, 0.0) };
        self.light.set(&self.things[0].thing.world, self.view.hour, reach, haze);
    }

    /// Shows the thing of a line-up that is at a place in the window
    fn go(&mut self, at: Vector2) {
        if self.in_space() {
            let p = at - self.size() / 2.0;
            if let Some((_, goal, found)) = self.space.as_ref().unwrap().under(DVec2::new(p.x as f64, p.y as f64)) {
                self.visit(&goal);
                // after the start of the flight, or the thing that we leave would take its place
                self.selected = Some(found);
                self.name_space();
            }
            return;
        }
        if self.land.is_some() || self.things.len() < 2 {
            return;
        }
        let near = self.stage.places().enumerate()
            .filter(|(_, (p, _))| !self.camera.is_position_behind(v3(*p)))
            .map(|(k, (p, _))| (self.camera.unproject_position(v3(p)).distance_to(at), k))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, k)) = near {
            self.change(self.view.pick(self.atlas(), k));
        }
    }

    fn random(&mut self) -> u64 {
        self.dice = seed(&[self.dice, 5]);
        self.dice
    }

    fn run(&mut self, c: Cmd) {
        let atlas = self.atlas();
        let n = atlas.library.items.len();
        let mut v = self.view.clone();
        let lives = |k: usize, life: Life| life.families().contains(&recipes::family(atlas.library.items[k].recipe as usize));
        match c {
            Cmd::Open(m) => return if self.menu == Some(m) { self.close_menu() } else { self.open_menu(m) },
            Cmd::Item(life, by) => {
                // the next one of this sort, in the order of the catalogue
                let step = |k: usize| (k as i64 + by.signum()).rem_euclid(n as i64) as usize;
                v.item = step(v.item);
                while !lives(v.item, life) {
                    v.item = step(v.item);
                }
                v.mode = v.mode.of_things();
            }
            Cmd::World(by) => (v.world, v.star, v.at, v.far, v.look) = (v.world.saturating_add_signed(by), None, At::Planet, None, None),
            Cmd::Me(by) => v.me = v.me.saturating_add_signed(by),
            Cmd::RandomItem(life) => {
                // each recipe has the same chance: else most things are of the few large groups
                let all: Vec<usize> = (0..recipes::ALL.len()).filter(|&r| life.families().contains(&recipes::family(r))).collect();
                let r = all[self.random() as usize % all.len()];
                let of: Vec<usize> = (0..n).filter(|&k| atlas.library.items[k].recipe as usize == r).collect();
                if !of.is_empty() {
                    v.item = of[self.random() as usize % of.len()];
                }
                v.mode = v.mode.of_things();
            }
            Cmd::RandomWorld => (v.world, v.star, v.at, v.far, v.look) = (self.random() % 100_000, None, At::Planet, None, None),
            Cmd::Closest => {
                let Some(star) = self.closest() else { return };
                (v.star, v.at, v.far, v.look, v.spot) = (Some(star), At::Planet, None, None, None);
            }
            Cmd::Now => {
                if !self.in_space() {
                    return self.hud.say("Only space has a date, for now");
                }
                self.view.moves = false;
                let s = self.space.as_mut().unwrap();
                (s.runs, s.real, s.time) = (false, true, Time::now());
                let date = s.time.short();
                return self.hud.say(&format!("It is now: {date}"));
            }
            Cmd::Mode(m) => {
                v = self.here();
                v.mode = m;
                if m == Mode::Space && !self.in_space() {
                    return self.level(Level::Planet);
                }
            }
            Cmd::Level(l) => return self.level(l),
            Cmd::Hour(h) => {
                self.view.hour = h;
                self.set_light();
                if let Some(l) = &mut self.land {
                    l.sky.jump(h, self.clock);
                }
                return;
            }
            Cmd::Weather(k) => {
                self.args.weather = k;
                if let Some(l) = &mut self.land {
                    l.sky.force = k;
                }
                return;
            }
            Cmd::Detail(d) => return self.detail = d,
            Cmd::Moves => {
                self.view.moves = !self.view.moves;
                if self.in_space() {
                    let on = self.view.moves;
                    let s = self.space.as_mut().unwrap();
                    s.runs = on;
                    let date = s.time.short();
                    return self.hud.say(&if on { "The planets move: time is fast".to_string() } else { format!("Time is as slow as real. It is {date}. V, Now: back to today") });
                }
                self.fresh = self.land.is_none();
                return;
            }
            Cmd::Labels => {
                self.labels = !self.labels;
                return self.stage.labels(self.labels);
            }
            Cmd::Card | Cmd::Inputs if self.in_space() => {
                if self.hud.card.is_open() {
                    self.hud.card.close();
                    return;
                }
                if self.selected.is_none() {
                    // nothing yet: what is in the middle of the window
                    self.selected = self.space.as_ref().unwrap().under(DVec2::ZERO).map(|u| u.2);
                }
                if self.selected.is_none() && self.frames < 90 {
                    self.todo.push(c);                      // --card: the names are not there yet
                } else if self.selected.is_none() {
                    self.hud.say("Click a name first: the card tells about what you selected");
                } else {
                    self.hud.card.show("", &[]);
                    self.name_space();
                }
                return;
            }
            Cmd::Card | Cmd::Inputs => {
                let all = c == Cmd::Inputs && !(self.all_inputs && self.hud.card.is_open());
                if self.hud.card.is_open() && (c == Cmd::Card || !all) {
                    self.hud.card.close();
                } else {
                    self.all_inputs = all;
                    self.hud.show_card(atlas, &self.things[0].thing, all);
                }
                return;
            }
            Cmd::Bare => {
                self.bare = !self.bare;
                self.hud.show(!self.bare);
                self.hud.card.close();
                return self.stage.labels(self.labels && !self.bare);
            }
            Cmd::Help => return if self.hud.help.is_open() { self.hud.help.close() } else { self.hud.show_help() },
            Cmd::Find(family) => {
                self.family = Some(family);
                self.finder.open();
                return self.find("");
            }
            Cmd::Go => return self.go(self.mouse()),
            Cmd::Back => {
                if let Some(v) = self.history.pop() {
                    let v = View { hour: self.view.hour, moves: self.view.moves, ..v };
                    self.view = v;
                    self.show_view();
                }
                return;
            }
            Cmd::Frame => {
                if self.in_space() {
                    self.view.look = None;
                    return self.show_view();
                }
                if let Some(l) = &self.land {
                    self.walk = l.start();
                } else {
                    self.first_side();
                    self.fresh = true;
                }
                return;
            }
            Cmd::Copy => {
                DisplayServer::singleton().clipboard_set(&self.copy_line());
                return self.hud.say("Copied: the command for this view");
            }
            Cmd::Lod(n) => {
                let space = self.in_space();
                let Some(s) = self.space.as_mut().filter(|_| space) else { return };
                let (g, floor) = (s.cam.goal, if s.body().is_some() { s.cam.floor } else { 0.0 });
                let high = ((g.far - floor).max(1.0) * 10f64.powi(-n)).clamp(s.cam.least, 4e21);
                s.cam.fly(ballerinas_stage::camera::Gaze { far: floor + high, ..g });
                // nearer than the lowest place: over a world with life, down to the land when the flight ends
                s.cam.bumps = n > 0 && high <= 1.001 * s.cam.least;
                return;
            }
            Cmd::AddToCatalogue => {
                let title = self.title_now();
                self.ask.open(&format!("Add to the catalogue: {title}"), "Words about it (or leave it empty)");
                self.adding = Some((title, self.copy_line()));
                return;
            }
            Cmd::Map(k) => return self.restart_with_map(usize::try_from(k).ok().and_then(|k| ballerinas_core::space::map::list().get(k).cloned())),
            Cmd::ViewCatalogue => {
                self.shelf.open();
                self.shelf_words.clear();
                return self.fill_shelf();
            }
            Cmd::Snapshot => {
                let name: String = atlas.library.items[self.view.item].name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
                let dir = format!("{}../out", ProjectSettings::singleton().globalize_path("res://"));
                let file = format!("{dir}/{name}-{}.png", Clock::singleton().get_unix_time_from_system() as u64);
                let ok = std::fs::create_dir_all(&dir).is_ok() && self.save(&file);
                return self.hud.say(&if ok { format!("Saved: out{}", &file[dir.len()..]) } else { format!("Cannot save {file}") });
            }
        }
        self.change(v);
    }

    fn save(&self, file: &str) -> bool {
        let image = self.camera.get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image());
        let ok = image.is_some_and(|i| i.save_png(file) == godot::global::Error::OK);
        godot_print!("{} {file}: {} triangles", if ok { "saved" } else { "CANNOT SAVE" }, self.triangles());
        ok
    }

    // ---- each frame

    /// Forward, right and up from the keys that are down, and the speed
    fn held(&mut self) -> (Vec3, f32) {
        let input = Input::singleton();
        self.blocked.retain(|k| input.is_key_pressed(*k));
        if self.typing() {
            return (Vec3::ZERO, 1.0);
        }
        let k = HELD.map(|k| (input.is_key_pressed(k) && !self.blocked.contains(&k)) as i32 as f32);
        let fast = if input.is_key_pressed(Key::SHIFT) { 10.0 } else if input.is_key_pressed(Key::CTRL) { 0.1 } else { 1.0 };
        (vec3(k[0] - k[1], k[3] - k[2], k[4] - k[5]), fast)
    }
    /// The arrow keys: left and right as a drag that way; up and down the other way (up looks up). Pixels each second.
    fn held_turn(&self) -> Vector2 {
        if self.typing() {
            return Vector2::ZERO;
        }
        let input = Input::singleton();
        let k = ARROWS.map(|k| (input.is_key_pressed(k) && !self.blocked.contains(&k)) as i32 as f32);
        Vector2::new(k[1] - k[0], k[2] - k[3]) * ARROW_SPEED
    }
    /// 1 while the key for nearer is down, -1 for farther. In space a key goes one level of detail (`Cmd::Lod`).
    fn held_zoom(&self) -> f32 {
        if self.typing() || self.in_space() {
            return 0.0;
        }
        let input = Input::singleton();
        let [out, near] = ZOOMS.map(|z| z.iter().any(|k| input.is_key_pressed(*k)) as i32 as f32);
        near - out
    }

    fn frame(&mut self, dt: f64) {
        self.frames += 1;
        let step = (dt as f32).min(0.1);
        for k in self.picked.take() {
            let cmd = self.slices.get(k).copied();
            match (cmd, self.menu) {
                (Some(Cmd::Open(_)), _) => {}
                // N, F, then N N N: from kind to kind
                (Some(c), Some(m)) if c.steps() => self.again = Some(m),
                _ => self.close_menu(),
            }
            self.todo.extend(cmd);
        }
        for words in self.answers.take() {
            self.ask.close();
            if let Some((title, view)) = self.adding.take() {
                let added = Clock::singleton().get_unix_time_from_system() as u64;
                self.catalogue.all.push(Entry { title: title.clone(), description: words.trim().to_string(), view, added, version: ballerinas_core::GENERATOR });
                let said = match self.catalogue.save() { Ok(()) => format!("In the catalogue: {title}"), Err(e) => format!("Cannot save the catalogue: {e}") };
                self.hud.say(&said);
                if self.shelf.is_open() {
                    self.fill_shelf();
                }
            }
        }
        for r in self.shelf_box.take() {
            match r {
                ShelfRow::Typed(t) => {
                    self.shelf_words = t;
                    self.fill_shelf();
                }
                // the same column again: the other way
                ShelfRow::Sort(k) => {
                    self.shelf_sort = (k, if self.shelf_sort.0 == k { !self.shelf_sort.1 } else { true });
                    self.fill_shelf();
                }
                ShelfRow::Chosen(k) => {
                    if let Some(e) = self.rows.get(k).and_then(|&i| self.catalogue.all.get(i)).cloned() {
                        self.open_entry(&e);
                    }
                }
                ShelfRow::Delete(k) => {
                    if let Some(&i) = self.rows.get(k) {
                        let e = self.catalogue.all.remove(i);
                        if let Err(err) = self.catalogue.save() {
                            self.hud.say(&format!("Cannot save the catalogue: {err}"));
                        } else {
                            self.hud.say(&format!("Deleted from the catalogue: {}", e.title));
                        }
                        self.fill_shelf();
                    }
                }
                ShelfRow::Close => self.shelf.close(),
            }
        }
        for r in self.typed.take() {
            match r {
                Row::Typed(t) => self.find(&t),
                Row::Chosen(k) => {
                    self.finder.close();
                    if let Some(&item) = self.found.get(k) {
                        self.change(View { item, mode: self.view.mode.of_things(), ..self.view.clone() });
                    }
                }
            }
        }
        for c in std::mem::take(&mut self.todo) {
            self.run(c);
            if let Some(m) = self.again.take() {
                self.open_menu(m);          // with its new numbers
            }
        }
        if self.view.moves || self.land.is_some() {
            self.clock += dt;
        }
        if self.args.shot.is_some() {
            // the same picture in each run; with --flight, 30 pictures for each second
            self.clock = self.shot_clock() + self.flown.saturating_sub(30) as f64 / 30.0;
        }
        let full = self.args.shot.is_some() || self.args.self_test > 0;
        if let Some(s) = self.space.as_mut() {
            s.full_glow(full);
        }
        let (mut go, mut fast) = self.held();
        if self.args.bench {
            (go.x, fast) = (if self.land.is_some() { 1.0 } else { 0.0 }, 4.0);
        }
        let zoom = self.held_zoom();
        let turn = self.held_turn();
        if turn != Vector2::ZERO && self.args.shot.is_none() {
            let middle = self.size() / 2.0;
            self.act(Act::Turn(turn * step), middle);
        }
        if self.in_space() {
            self.on_space(step, go, fast, zoom)
        } else if self.land.is_some() {
            self.walk.zoom((zoom * step * 1.8).exp());
            self.on_land(step, go, fast)
        } else {
            go.x += zoom;
            self.on_stage(step, go, fast)
        }
        if !self.in_space() {
            let size = self.size();
            self.names.update(&[], size, step);
        }
        self.hud.update(step);
        // the catalogue ends over the bar at the bottom, and the bar changes
        if self.shelf.is_open() {
            self.shelf.fit(self.hud.bar_top());
        }
        self.facts_wait -= step;
        if self.facts_wait <= 0.0 {
            self.facts_wait = 0.25;
            let where_ = if self.in_space() {
                self.name_space();
                sky::facts(self.space.as_ref().unwrap(), fast as f64)
            } else if self.land.is_some() { format!("eyes {} over the ground", length(self.walk.height)) } else if self.stage.same_size { "not at one scale".into() } else { format!("1 square: {}", length(self.stage.square())) };
            let what = if self.in_space() { "stars" } else { "triangles" };
            self.hud.facts(&format!("{where_}\n{} {what}, {:.0} frames/s", thousands(self.triangles()), Engine::singleton().get_frames_per_second()));
        }
    }

    fn on_land(&mut self, dt: f32, go: Vec3, fast: f32) {
        let land = self.land.as_mut().unwrap();
        self.walk.update(dt, go, fast, |p| land.height(p));
        let time = self.clock;
        let eye = land.update(&self.walk, time, &mut self.light);
        let h = self.walk.height;
        self.camera.set_near((h * 0.05).clamp(0.02, 20.0));
        self.camera.set_far((h * 200.0).clamp(30_000.0, 400_000.0));
        self.camera.look_at_from_position(v3(eye), v3(eye + self.walk.looks()));
        // higher than this is space
        if self.walk.at_top() && self.args.shot.is_none() && !self.args.bench {
            self.level(Level::Planet);
        }
    }

    fn on_space(&mut self, dt: f32, go: Vec3, fast: f32, zoom: f32) {
        let size = self.size();
        let (fine, labels) = (self.fine(), self.labels && !self.bare);
        // not for a picture: there the mouse is anywhere
        let mouse = (self.args.shot.is_none() && self.args.self_test == 0).then(|| self.mouse() - size / 2.0).map(|m| glam::DVec2::new(m.x as f64, m.y as f64));
        let s = self.space.as_mut().unwrap();
        let (mut go, mut dt) = (go, dt);
        if self.args.shot.is_some() {
            s.time = self.args.date.unwrap_or(Time::from_seconds(3.0));
            if self.flown > 0 {
                (go.x, dt) = (1.0, 1.0 / 30.0);
            }
        }
        s.update(dt as f64, DVec3::new(go.x as f64, go.y as f64, go.z as f64), zoom as f64, fast as f64, (size.x, size.y), fine);
        // --select: the thing comes when its clouds are made
        if let Some((name, left)) = self.want.take() {
            match s.find(&name) {
                Some(f) => {
                    self.selected = Some(f);
                    if std::mem::take(&mut self.card_wanted) {
                        self.hud.card.show("", &[]);
                    }
                    self.name_space();
                }
                None if left > 0 => self.want = Some((name, left - 1)),
                None => self.hud.say(&format!("Nothing here has the name {name}")),
            }
        }
        let s = self.space.as_mut().unwrap();
        let marks = if labels { s.marks(mouse) } else { vec![] };
        self.names.update(&marks, size, dt);
        let g = &s.cam.now;
        let turn = |v: DVec3| Vector3::new(v.x as f32, v.z as f32, -v.y as f32);
        self.camera.look_at_from_position_ex(Vector3::ZERO, turn(-g.back())).up(turn(g.up())).done();
        // very low over a world with life: down through the clouds
        let low = s.cam.bumps && s.cam.height() < 1.25 * s.cam.least && !s.cam.flies();
        if let (true, Some((_, b))) = (low, s.body().filter(|(_, b)| b.living.is_some())) {
            // the place under the eyes, on the ground of the planet; over the sea, the nearest shore
            let planet = ballerinas_core::biome::Planet::new(&b.face, b.radius, b.heat);
            let at = planet.shore(b.on_ground(s.time, s.cam.now.eye()));
            let sun = b.on_ground(s.time, -b.orbit.at(s.time));
            self.view.spot = Some(ballerinas_core::biome::to_degrees(at));
            let day = ballerinas_core::biome::hour(at, sun);
            (self.view.hour, self.args.day) = (hour_of(day), Some(day));
            self.falls = true;
            self.level(Level::Land);
        }
    }
    /// Pixels of the picture for each unit of the window
    fn fine(&self) -> f32 {
        self.camera.get_window().map_or(1.0, |w| w.get_size().y as f32 / self.size().y.max(1.0)).max(0.5)
    }

    fn on_stage(&mut self, dt: f32, go: Vec3, fast: f32) {
        let size = self.size();
        self.orbit.zoom((go.x * dt * 1.5 * fast.min(3.0)).exp(), glam::Vec2::ZERO, size.y);
        self.orbit.turn(go.y * dt * 360.0 * fast.min(3.0), go.z * dt * 240.0 * fast.min(3.0));
        self.orbit.update(dt);
        let moves = self.view.moves.then_some(self.clock);
        // the first mesh is for the distance that the camera will have, about
        let eye = if self.fresh { Vec3::X * (1.2 + 0.7 * self.stage.wide.max_element()) } else { self.orbit.now.eye() };
        self.stage.update(&self.things, &self.paint, eye, size.y, self.detail.pixels(), moves, dt);
        if std::mem::take(&mut self.fresh) {
            self.orbit.frame(self.stage.ends(), size.x / size.y);
            if self.frames <= 1 {
                self.orbit.goal.distance /= self.args.zoom;
            }
            self.orbit.now = self.orbit.goal;
        }
        let p = &self.orbit.now;
        self.camera.set_near((p.distance * 0.02).min(0.05));
        self.camera.set_far(p.distance * 10.0 + 400.0);
        self.camera.look_at_from_position(v3(p.eye()), v3(p.target));
    }
}

fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}
