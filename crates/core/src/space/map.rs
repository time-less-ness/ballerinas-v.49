//! A galaxy drawn from a picture: a PNG in data/GalaxyMap (the folder is not in git). The explorer chooses one with
//! --map=NAME (the menu "Galactic Maps"), before the galaxy loads; then the stars, the arms, the gas and the far picture
//! of the disc follow it. With none the galaxy is the formula of section 5.
//!
//! The brightest small place near the middle of the picture is the core, and the picture fills the disc. Each pixel
//! gives four layers: stars (its light), young blue stars (blue), dust (dark where the places round it are bright),
//! pink gas (magenta and red); and its colour, at full light.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The map is this wide, in light years: as the picture of the disc (`disc::WIDE`); this many pixels on a side
pub const WIDE: f64 = 110_000.0;
const SIDE: usize = 512;
/// The picture fills the disc: its long side is this many light years
const ACROSS: f64 = 100_000.0;
/// The mean of the layer of stars, at most: about that of the arms of the formula
const MEAN_STARS: f32 = 0.3;

static CHOICE: OnceLock<PathBuf> = OnceLock::new();

/// The folder of the pictures
pub fn folder() -> PathBuf {
    crate::data_dir().join("GalaxyMap")
}
/// The names of the pictures in the folder, in order
pub fn list() -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(folder()).into_iter().flatten().flatten()
        .map(|f| f.file_name().to_string_lossy().into_owned())
        .filter(|n| n.to_lowercase().ends_with(".png"))
        .collect();
    all.sort();
    all
}
/// The picture of the galaxy, before the galaxy loads (`Galaxy::load`). Once only.
pub fn choose(name: &str) -> Result<(), String> {
    let file = folder().join(name);
    if !file.is_file() {
        return Err(format!("no picture {} (the pictures: {})", file.display(), list().join(", ")));
    }
    CHOICE.set(file).map_err(|_| "a picture was chosen already".into())
}

pub struct Map {
    pub side: usize,
    /// 4 bytes for each pixel: stars, young, dust, pink
    pub layers: Vec<u8>,
    /// 3 bytes for each pixel
    pub tint: Vec<u8>,
    /// The name of the picture
    pub source: String,
    /// The month and day that the file was made, local time
    pub born: Option<(u32, u32)>,
}

impl Map {
    /// The map of the chosen picture, if there is one
    pub fn load() -> Option<Map> {
        let file = CHOICE.get()?;
        let p = Picture::read(file).map_err(|e| eprintln!("{}: {e}", file.display())).ok()?;
        let mut m = Map::from_picture(&p, file.file_name()?.to_string_lossy().into_owned());
        m.born = std::fs::metadata(file).and_then(|f| f.created()).ok().and_then(month_day);
        Some(m)
    }

    /// The name of the galaxy: the name of the picture, with no extension
    pub fn name(&self) -> String {
        Path::new(&self.source).file_stem().map_or_else(|| self.source.clone(), |s| s.to_string_lossy().into_owned())
    }
    /// The name of the core and of its black hole: "{name} Core.MMDD", MMDD the day that the file was made
    pub fn core_name(&self) -> String {
        match self.born {
            Some((m, d)) => format!("{} Core.{m:02}{d:02}", self.name()),
            None => format!("{} Core", self.name()),
        }
    }

    /// The four layers at a point in light years from the centre, 0 to 1. Outside the map: nothing.
    pub fn at(&self, x: f64, y: f64) -> [f64; 4] {
        let n = self.side;
        let (u, v) = ((x / WIDE + 0.5) * n as f64 - 0.5, (y / WIDE + 0.5) * n as f64 - 0.5);
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let px = |a: f64, b: f64| -> [f64; 4] {
            if a < 0.0 || b < 0.0 || a >= n as f64 || b >= n as f64 {
                return [0.0; 4];
            }
            let k = 4 * (b as usize * n + a as usize);
            std::array::from_fn(|c| self.layers[k + c] as f64 / 255.0)
        };
        let (p00, p10, p01, p11) = (px(i, j), px(i + 1.0, j), px(i, j + 1.0), px(i + 1.0, j + 1.0));
        std::array::from_fn(|c| (p00[c] * (1.0 - fu) + p10[c] * fu) * (1.0 - fv) + (p01[c] * (1.0 - fu) + p11[c] * fu) * fv)
    }

    fn from_picture(p: &Picture, source: String) -> Map {
        let (w, h) = (p.w, p.h);
        let lights: Vec<f32> = p.rgb.iter().map(|c| light(*c)).collect();
        // the core: a small place brighter than the places round it (a light in the dark, not a wide bright part), and
        // the nearer to the middle the better
        let spot = blur(&lights, w, h, (w.max(h) / 200).max(1));
        let near = blur(&lights, w, h, (w.max(h) / 40).max(2));
        let wide = 0.12 * w.max(h) as f32;
        let score = |k: usize| {
            let (dx, dy) = ((k % w) as f32 - w as f32 / 2.0, (k / w) as f32 - h as f32 / 2.0);
            // how many times brighter than round it: a light in the dark, not the edge of a bright part
            ((spot[k] - near[k]).max(0.0) / (near[k] + 0.05) + 0.1 * spot[k]) * (-(dx * dx + dy * dy) / (2.0 * wide * wide)).exp()
        };
        let core = (0..w * h).max_by(|&a, &b| score(a).total_cmp(&score(b))).unwrap_or(w * h / 2 + w / 2);
        // and in that small place its brightest pixel
        let r = (w.max(h) / 200).max(1) as i64;
        let (x0, y0) = ((core % w) as i64, (core / w) as i64);
        let core = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (x0 + dx, y0 + dy)))
            .filter(|&(x, y)| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h)
            .map(|(x, y)| y as usize * w + x as usize)
            .max_by(|&a, &b| lights[a].total_cmp(&lights[b])).unwrap_or(core);
        let (cx, cy) = ((core % w) as f64 + 0.5, (core / w) as f64 + 0.5);

        // light years for each pixel of the picture; a pixel of the map is the mean of the pixels of the picture under it
        let ly = ACROSS / w.max(h) as f64;
        let under = ((WIDE / SIDE as f64 / ly) / 2.0).floor() as usize;
        let soft = blur(&p.rgb.iter().map(|c| Rgb(*c)).collect::<Vec<_>>(), w, h, under);
        let round = blur(&lights, w, h, w.max(h) / 30);
        // the colour, the light round it, and how far from the edge of the picture (the outer 6% fades)
        let read = |x: f64, y: f64| -> Option<(Rgb, f32, f32)> {
            let (i, j) = ((cx + x / ly).floor(), (cy - y / ly).floor());
            let edge = (i.min(w as f64 - 1.0 - i) / w as f64).min(j.min(h as f64 - 1.0 - j) / h as f64) as f32;
            (i >= 0.0 && j >= 0.0 && (i as usize) < w && (j as usize) < h).then(|| { let k = j as usize * w + i as usize; (soft[k], round[k], ss(0.0, 0.06, edge)) })
        };
        let (mut layer, mut tint) = (vec![0u8; SIDE * SIDE * 4], vec![0u8; SIDE * SIDE * 3]);
        for k in 0..SIDE * SIDE {
            let at = |k: usize| ((k as f64 + 0.5) / SIDE as f64 - 0.5) * WIDE;
            let (x, y) = (at(k % SIDE), at(k / SIDE));
            let Some((c, around, edge)) = read(x, y) else { continue };
            // the disc ends softly, and so does the picture
            let rim = (1.0 - ss(47_000.0, 54_000.0, x.hypot(y) as f32)) * edge;
            for (q, v) in layers(c.0, around).iter().enumerate() {
                layer[4 * k + q] = (v * rim * 255.0) as u8;
            }
            let top = c.0.iter().copied().fold(0.04, f32::max);
            for q in 0..3 {
                tint[3 * k + q] = ((c.0[q] / top).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        // a light picture is bright everywhere, and from inside the disc the sky would be white: only darker, so the
        // picture keeps its contrast
        let lit: Vec<f32> = (0..SIDE * SIDE).filter(|&k| layer[4 * k + 3] > 0 || layer[4 * k] > 0).map(|k| layer[4 * k] as f32 / 255.0).collect();
        let gain = (MEAN_STARS / (lit.iter().sum::<f32>() / lit.len().max(1) as f32).max(1e-3)).min(1.0);
        for k in 0..SIDE * SIDE {
            layer[4 * k] = (layer[4 * k] as f32 * gain) as u8;
        }
        Map { side: SIDE, layers: layer, tint, source, born: None }
    }
}

/// The month and day of a time, local time (UTC where the local zone is not known)
fn month_day(t: std::time::SystemTime) -> Option<(u32, u32)> {
    let secs = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    #[cfg(unix)]
    {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let t = secs as libc::time_t;
        if !unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
            return Some((tm.tm_mon as u32 + 1, tm.tm_mday as u32));
        }
    }
    // days to a date (Howard Hinnant, civil_from_days)
    let z = secs.div_euclid(86_400) + 719_468;
    let doy = (z - z.div_euclid(146_097) * 146_097) as u32;
    let yoe = (doy - doy / 1460 + doy / 36_524 - doy / 146_096) / 365;
    let doy = doy - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    Some((if mp < 10 { mp + 3 } else { mp - 9 }, doy - (153 * mp + 2) / 5 + 1))
}

/// A picture as light from 0 to 1, three numbers for each pixel
struct Picture {
    w: usize,
    h: usize,
    rgb: Vec<[f32; 3]>,
}

impl Picture {
    fn read(file: &Path) -> Result<Picture, String> {
        let f = std::fs::File::open(file).map_err(|e| e.to_string())?;
        let mut d = png::Decoder::new(std::io::BufReader::new(f));
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0; r.output_buffer_size().ok_or("too large")?];
        let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let n = info.color_type.samples();
        let (w, h) = (info.width as usize, info.height as usize);
        let rgb = buf[..w * h * n].chunks(n).map(|p| {
            let v = |k: usize| p[if n < 3 { 0 } else { k }] as f32 / 255.0;
            [v(0), v(1), v(2)]
        }).collect();
        Ok(Picture { w, h, rgb })
    }
}

fn light(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}
fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The mean of the pixels not farther than `r` on each side (rows, then columns)
fn blur<T: Copy + Default + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>>(v: &[T], w: usize, h: usize, r: usize) -> Vec<T> {
    if r == 0 {
        return v.to_vec();
    }
    let line = |get: &dyn Fn(usize) -> T, n: usize, out: &mut dyn FnMut(usize, T)| {
        let mut sum = T::default();
        let at = |k: i64| get(k.clamp(0, n as i64 - 1) as usize);
        for k in -(r as i64)..=r as i64 {
            sum = sum + at(k);
        }
        for k in 0..n {
            out(k, sum * (1.0 / (2 * r + 1) as f32));
            sum = sum + at(k as i64 + r as i64 + 1) - at(k as i64 - r as i64);
        }
    };
    let mut a = vec![T::default(); w * h];
    for y in 0..h {
        line(&|x| v[y * w + x], w, &mut |x, s| a[y * w + x] = s);
    }
    let mut b = vec![T::default(); w * h];
    for x in 0..w {
        line(&|y| a[y * w + x], h, &mut |y, s| b[y * w + x] = s);
    }
    b
}

#[derive(Clone, Copy, Default)]
struct Rgb([f32; 3]);
impl std::ops::Add for Rgb { type Output = Rgb; fn add(self, o: Rgb) -> Rgb { Rgb(std::array::from_fn(|k| self.0[k] + o.0[k])) } }
impl std::ops::Sub for Rgb { type Output = Rgb; fn sub(self, o: Rgb) -> Rgb { Rgb(std::array::from_fn(|k| self.0[k] - o.0[k])) } }
impl std::ops::Mul<f32> for Rgb { type Output = Rgb; fn mul(self, f: f32) -> Rgb { Rgb(self.0.map(|v| v * f)) } }

/// The four layers of one pixel: its colour, and the mean light round it
fn layers(c: [f32; 3], round: f32) -> [f32; 4] {
    let [r, g, b] = c;
    let l = light(c);
    // nearly black is empty
    let stars = (1.1 * ((l - 0.04) / 0.96).max(0.0).powf(1.2)).clamp(0.0, 1.0);
    let young = (2.5 * (b - r.max(g)).max(0.0) + 0.8 * (b - g).max(0.0) * l).clamp(0.0, 1.0);
    let dust = (2.5 * (round - l)).clamp(0.0, 1.0) * ss(0.45, 0.05, l);
    let pink = ((2.2 * (r.min(b) - g).max(0.0) + 0.7 * (r - g.max(b)).max(0.0)) * (0.4 + 0.6 * l)).clamp(0.0, 1.0);
    [stars, young, dust, pink]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_reads_between_its_pixels_and_is_empty_outside() {
        // 2 x 2: stars only in the left column
        let m = Map { side: 2, layers: vec![255, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0], tint: vec![0; 12], source: String::new(), born: None };
        let q = WIDE / 4.0;
        assert!((m.at(-q, -q)[0] - 1.0).abs() < 1e-9 && m.at(q, q)[0] < 1e-9);
        assert!((m.at(0.0, -q)[0] - 0.5).abs() < 1e-9, "half way");
        assert_eq!(m.at(WIDE, 0.0), [0.0; 4]);
    }

    #[test]
    fn the_names_come_from_the_file() {
        let mut m = Map { side: 0, layers: vec![], tint: vec![], source: "Eye-2.png".into(), born: Some((12, 6)) };
        assert_eq!((m.name(), m.core_name()), ("Eye-2".to_string(), "Eye-2 Core.1206".to_string()));
        m.born = None;
        assert_eq!(m.core_name(), "Eye-2 Core");
    }

    #[test]
    fn colours_become_layers() {
        let [stars, young, dust, pink] = layers([0.2, 0.3, 0.9], 0.3);
        assert!(young > 0.5 && pink < 0.1 && dust < 0.1 && stars > 0.0, "blue");
        let [_, young, _, pink] = layers([0.9, 0.2, 0.8], 0.4);
        assert!(pink > 0.5 && young < 0.3, "magenta");
        let [stars, _, dust, _] = layers([0.03, 0.03, 0.03], 0.6);
        assert!(dust > 0.8 && stars < 0.01, "a dark lane in bright places");
        let [_, _, dust, _] = layers([0.03, 0.03, 0.03], 0.03);
        assert!(dust < 0.01, "dark everywhere is empty, not dust");
        let [stars, young, dust, pink] = layers([1.0, 1.0, 1.0], 0.5);
        assert!(stars > 0.95 && young < 0.01 && dust < 0.01 && pink < 0.01, "white");
        let [_, _, _, pink] = layers([0.92, 0.72, 0.62], 0.7);
        assert!(pink < 0.25, "skin is not much gas: {pink}");
    }

    /// A picture with a bright dot in a dark middle: the dot is the core
    #[test]
    fn the_core_is_the_light_in_the_dark_middle() {
        let (w, h) = (200, 100);
        let mut rgb = vec![[0.6f32, 0.5, 0.4]; w * h];
        for y in 30..70 {
            for x in 80..120 {
                rgb[y * w + x] = [0.02; 3];
            }
        }
        rgb[50 * w + 104] = [1.0; 3];
        let m = Map::from_picture(&Picture { w, h, rgb }, String::new());
        // the core is dark round a point of light; a little way off it is the dark middle, then the light picture
        assert!(m.at(0.0, 0.0)[0] > m.at(5_000.0, 0.0)[0], "the dot is at the core");
        assert!(m.at(30_000.0, 0.0)[0] > m.at(5_000.0, 0.0)[0], "light round the dark middle");
    }
}
