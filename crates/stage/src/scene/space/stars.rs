//! Stars as points, in layers. Each layer has the stars of one brightness round the target. Other threads make them.

use super::*;
use ballerinas_core::galaxy::Galaxy;
use ballerinas_core::space::suns::{heat_colour, Spark, SUN_RADIUS};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Cells from the target to the end of a layer
const REACH: f64 = 16.0;
/// Seconds to change from an old layer to a new one
const CHANGE: f64 = 0.8;
/// A star with no system changes from a point to a ball while its radius grows from the first to the second, in pixels.
/// The same numbers are in space_stars.gdshader.
const BALL: (f64, f64) = (0.7, 2.0);
/// Balls at one time
pub const BALLS: usize = 4;

/// One mesh of points
struct Sheet {
    node: Gd<MeshInstance3D>,
    look: Gd<ShaderMaterial>,
    /// The second picture of each star that is behind the black hole: the same stars again
    inner: Gd<ShaderMaterial>,
    middle: Spot,
    /// Metres; f64::INFINITY: all of them
    reach: f64,
    there: f64,
    goes: bool,
    count: usize,
}

/// The stars of one band near a place
struct Fresh {
    band: usize,
    middle: Spot,
    suns: Vec<Sun>,
    points: Points,
    clouds: Vec<Gas>,
    sparks: Vec<Spark>,
}
#[derive(Default)]
struct Points {
    at: Vec<Vector3>,
    colour: Vec<Color>,
    bright: Vec<Vector2>,
    /// What the 32-bit place leaves out: x in `bright`, y and z here
    rest: Vec<Vector2>,
}
impl Points {
    fn add(&mut self, spot: &Spot, middle: &Spot, unit: f64, bright: f64, heat: f64) {
        // Far from the middle of a layer a 32-bit place is coarse: at 22 000 ly from the core, 0.001 ly. From near, the
        // star would jump from step to step when the eye moves. So the shader also has the rest.
        let (at, rest) = turn_two(spot.minus(middle) / unit);
        self.at.push(at);
        let c = heat_colour(heat);
        // 8 bits hold the radius well enough: from 0.001 to 10 000 Suns
        let r = Spark { spot: *spot, bright, heat }.metres() / SUN_RADIUS;
        self.colour.push(Color::from_rgba(c.x, c.y, c.z, ((r.log10() + 3.0) / 7.0).clamp(0.0, 1.0) as f32));
        self.bright.push(Vector2::new(bright.log10() as f32, rest.x));
        self.rest.push(Vector2::new(rest.y, rest.z));
    }
}

struct Layer {
    /// A band of stars, and after those the levels of gas and clusters
    band: usize,
    sheets: Vec<Sheet>,
    suns: Arc<Vec<Sun>>,
    clouds: Vec<Gas>,
    /// The stars of the clouds and clusters: they have no system
    sparks: Vec<Spark>,
    asked: Option<Spot>,
}

pub struct Stars {
    root: Gd<Node3D>,
    /// Bands 0 (all of the galaxy) to 3
    layers: Vec<Layer>,
    core: Sheet,
    core_clouds: Vec<Gas>,
    inbox: Receiver<Fresh>,
    outbox: Sender<Fresh>,
    power: f64,
    shader: Gd<ShaderMaterial>,
}

fn sheet(root: &mut Gd<Node3D>, shader: &Gd<ShaderMaterial>, middle: Spot, reach: f64, unit: f64, p: &Points) -> Sheet {
    let (mut look, mut inner) = (shader.duplicate_resource(), shader.duplicate_resource());
    for l in [&mut look, &mut inner] {
        l.set_shader_parameter("unit", &((unit / LIGHT_YEAR) as f32).to_variant());
        l.set_shader_parameter("there", &0f32.to_variant());
    }
    inner.set_shader_parameter("inner", &true.to_variant());
    look.set_next_pass(&inner);
    let node = put(root, &mesh_with(PrimitiveType::POINTS, &p.at, &p.colour, &p.bright, &p.rest), &look, -50);
    // behind the hole and its disc, as the stars are
    inner.set_render_priority(look.get_render_priority());
    Sheet { node, look, inner, middle, reach, there: 0.0, goes: false, count: p.at.len() }
}

impl Sheet {
    fn update(&mut self, eye: &Spot, target: &Spot, unit: f64, power: f64, part: f64, far: f64, fine: f32, dt: f64) {
        self.there = (self.there + if self.goes { -dt } else { dt } / CHANGE).clamp(0.0, 1.0);
        let there = part * self.there;
        self.node.set_visible(there > 0.002 && self.count > 0);
        if there <= 0.002 {
            return;
        }
        let mut set = |k: &str, v: Variant| {
            self.look.set_shader_parameter(k, &v);
            self.inner.set_shader_parameter(k, &v);
        };
        let from = target.minus(&self.middle);
        let (hi, lo) = turn_two(eye.minus(&self.middle) / unit);
        set("eye", hi.to_variant());
        set("eye_rest", lo.to_variant());
        set("target", turn(from / unit).to_variant());
        // the target can be away from the middle of the layer: only what surely is complete shows
        set("reach", (if self.reach.is_finite() { ((self.reach - from.length()) / unit).max(0.01) as f32 } else { 1e9 }).to_variant());
        set("power", (power as f32).to_variant());
        set("there", (there as f32).to_variant());
        set("fine", fine.to_variant());
        set("view", ((far / LIGHT_YEAR) as f32).to_variant());
    }
}

impl Stars {
    pub fn new(root: &mut Gd<Node3D>, g: &Galaxy, dust: Variant) -> Result<Self, String> {
        let mut shader = material("space_stars")?;
        shader.set_shader_parameter("glow", &dust);
        let (outbox, inbox) = channel();
        let mut root = root.clone();
        let mut crowd = Points::default();
        for s in g.core_crowd(45_000) {
            crowd.add(&s.spot, &Spot::CORE, LIGHT_YEAR, s.bright, s.heat);
        }
        let core = sheet(&mut root, &shader, Spot::CORE, f64::INFINITY, LIGHT_YEAR, &crowd);
        let layers = (0..BANDS.len() + gas::LEVELS.len()).map(|band| Layer { band, sheets: vec![], suns: Arc::default(), clouds: vec![], sparks: vec![], asked: None }).collect();
        Ok(Stars { core, layers, core_clouds: g.core_clouds(), inbox, outbox, power: 1.0, shader, root })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, g: &'static Galaxy, eye: &Spot, target: &Spot, far: f64, glare: f64, px: f64, fine: f32, dt: f64) {
        // far from all stars the picture is brighter, as with a camera that waits longer
        let wide = far / (60.0 * LIGHT_YEAR);
        self.power = 5000.0 * (1.0 + wide * wide).powf(0.33) * 10f64.powf(-3.6 * glare);
        // one in a frame: a new mesh costs some milliseconds
        for new in self.inbox.try_iter().take(1) {
            let l = &mut self.layers[new.band];
            l.sheets.iter_mut().for_each(|s| s.goes = true);
            let reach = if new.band == 0 { f64::INFINITY } else { REACH * cell(new.band) };
            l.sheets.push(sheet(&mut self.root, &self.shader, new.middle, reach, cell(new.band), &new.points));
            l.suns = Arc::new(new.suns);
            l.clouds = new.clouds;
            l.sparks = new.sparks;
        }
        for l in &mut self.layers {
            let unit = cell(l.band);
            // a layer that is small in the window goes: the larger ones are there
            let part = if l.band == 0 { 1.0 } else { 1.0 - smooth(0.6, 1.5, far / (REACH * unit)) };
            let old = l.asked.is_some_and(|a| l.band == 0 || a.minus(target).length() < if l.band < BANDS.len() { 1.2 } else { 2.0 } * unit);
            // one job at a time for each layer
            let busy = l.asked.is_some() && l.sheets.last().is_none_or(|s| Some(s.middle) != l.asked);
            if part > 0.0 && !old && !busy {
                let middle = if l.band == 0 { Spot::CORE } else { *target };
                l.asked = Some(middle);
                let (band, out) = (l.band, self.outbox.clone());
                rayon::spawn(move || drop(out.send(make(g, band, middle))));
            }
            l.sheets.retain_mut(|s| {
                // only the layers of the clouds have stars with no system
                let ball = if l.band < BANDS.len() { 0.0 } else { px as f32 };
                s.look.set_shader_parameter("ball", &ball.to_variant());
                s.inner.set_shader_parameter("ball", &ball.to_variant());
                s.update(eye, target, unit, self.power, part, far, fine, dt);
                let over = s.goes && s.there <= 0.0;
                if over {
                    s.node.queue_free();
                }
                !over
            });
        }
        let away = eye.minus(&Spot::CORE).length() / LIGHT_YEAR;
        self.core.update(eye, target, LIGHT_YEAR, self.power * 0.10, 1.0 - smooth(1500.0, 5000.0, away), far, fine, dt);
    }

    /// The stars with no system that are balls now, and how much of each is there. The largest in the window first.
    pub fn balls(&self, eye: &Spot, target: &Spot, far: f64, px: f64) -> Vec<(Spark, f64)> {
        let mut all: Vec<(f64, Spark, f64)> = vec![];
        for l in &self.layers[BANDS.len()..] {
            let reach = REACH * cell(l.band);
            // as its points: see `update`, and `reach` in the shader
            let there = (1.0 - smooth(0.6, 1.5, far / reach)) * l.sheets.iter().map(|s| s.there).sum::<f64>().min(1.0);
            let Some(middle) = l.sheets.last().map(|s| s.middle).filter(|_| there > 0.0) else { continue };
            let whole = (reach - target.minus(&middle).length()).max(0.01 * cell(l.band));
            for s in &l.sparks {
                let disc = s.metres() / s.spot.minus(eye).length().max(1.0) / px;
                if disc > BALL.0 {
                    let part = there * smooth(BALL.0, BALL.1, disc) * (1.0 - smooth(0.75, 1.0, s.spot.minus(target).length() / whole));
                    all.push((disc, *s, part));
                }
            }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.truncate(BALLS);
        all.into_iter().map(|b| (b.1, b.2)).collect()
    }
    /// All stars with no system
    pub fn sparks(&self) -> impl Iterator<Item = &Spark> {
        self.layers.iter().flat_map(|l| &l.sparks)
    }
    /// The star that is nearest to a place, of all bands
    pub fn nearest(&self, g: &Galaxy, p: &Spot) -> Option<Sun> {
        let mut all = g.suns_near(2, p, SYSTEM_FROM);
        all.extend(g.suns_near(3, p, SYSTEM_FROM));
        // the large bands are in memory
        all.extend(self.layers[..2].iter().flat_map(|l| l.suns.iter()).filter(|s| s.spot.minus(p).length() < SYSTEM_FROM).cloned());
        all.into_iter().min_by(|a, b| a.spot.minus(p).length().total_cmp(&b.spot.minus(p).length()))
    }
    pub fn suns(&self, band: usize) -> &[Sun] {
        &self.layers[band].suns
    }
    pub fn clouds(&self) -> impl Iterator<Item = &Gas> {
        self.layers.iter().flat_map(|l| &l.clouds)
    }
    /// The picture that has the dust: it is another one in each frame
    pub fn dust(&mut self, picture: &Variant) {
        self.shader.set_shader_parameter("glow", picture);
        for s in std::iter::once(&mut self.core).chain(self.layers.iter_mut().flat_map(|l| &mut l.sheets)) {
            s.look.set_shader_parameter("glow", picture);
            s.inner.set_shader_parameter("glow", picture);
        }
    }
    pub fn core_clouds(&self) -> &[Gas] {
        &self.core_clouds
    }
    /// The brightness of the picture: see space_stars.gdshader
    pub fn power(&self) -> f64 {
        self.power
    }
    pub fn count(&self) -> usize {
        self.core.count + self.layers.iter().flat_map(|l| &l.sheets).map(|s| s.count).sum::<usize>()
    }
    pub fn ready(&self) -> bool {
        self.layers[0].asked.is_some() && self.layers.iter().all(|l| l.asked.is_none() || l.sheets.last().is_some_and(|s| Some(s.middle) == l.asked && s.there >= 1.0))
    }
}

/// Runs on another thread
fn make(g: &Galaxy, band: usize, middle: Spot) -> Fresh {
    let (unit, mut points) = (cell(band), Points::default());
    let (suns, (clouds, sparks)) = match band.checked_sub(BANDS.len()) {
        Some(level) => (vec![], g.gas_near(level, &middle, gas::MADE * unit)),
        None if band == 0 => (g.supergiants(), (vec![], vec![])),
        None => (g.suns_near(band, &middle, REACH * unit), (vec![], vec![])),
    };
    for s in &suns {
        points.add(&s.spot, &middle, unit, s.bright, s.heat);
    }
    let sparks: Vec<Spark> = sparks.into_iter().filter(|s| s.spot.minus(&middle).length() < REACH * unit).collect();
    for s in &sparks {
        points.add(&s.spot, &middle, unit, s.bright, s.heat);
    }
    Fresh { band, middle, suns, points, clouds, sparks }
}
