//! The pie menu: a key opens it at the mouse, each item shows its letter, and a letter or a click picks it.
//! It behaves as the one in adviser-botarena, but it is new code with an own look.

use super::look::*;
use godot::classes::control::{FocusMode, LayoutPreset, MouseFilter};
use godot::classes::text_server::AutowrapMode;
use godot::classes::{Button, Control, Font, RichTextLabel};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

const HIGH: f32 = 36.0;
/// The least space between two items
const GAP: f32 = 9.0;
/// From the side of an item to its text
const SIDE: f32 = 16.0;
const SIZE: i32 = 17;

/// One item
#[derive(Clone, Debug, PartialEq)]
pub struct Slice {
    pub label: String,
    /// Small text after the label: "on", "3 of 7"
    pub note: String,
    /// It opens another pie
    pub deeper: bool,
}

/// The letter of each label (its place in the label), all different: first the starts of words, then any letter
pub fn letters(labels: &[&str]) -> Vec<Option<usize>> {
    let mut used = Vec::new();
    labels.iter().map(|l| {
        let c: Vec<char> = l.chars().collect();
        let starts = (0..c.len()).filter(|&i| i == 0 || !c[i - 1].is_alphanumeric());
        let at = starts.chain(0..c.len()).find(|&i| c[i].is_alphanumeric() && !used.contains(&c[i].to_ascii_lowercase()))?;
        used.push(c[at].to_ascii_lowercase());
        Some(at)
    }).collect()
}

/// The middle of each item from the middle of the pie: the first is at the top, then clockwise. The ring grows
/// until no item touches another one or the title.
fn ring(wide: &[f32], title: f32) -> Vec<Vector2> {
    let step = std::f32::consts::TAU / wide.len().max(1) as f32;
    let (mut rx, mut ry) = (100.0f32, 78.0f32);
    loop {
        let at: Vec<Vector2> = (0..wide.len()).map(|k| { let (s, c) = (k as f32 * step).sin_cos(); Vector2::new(s * rx, -c * ry) }).collect();
        let free = |a: Vector2, wa: f32, b: Vector2, wb: f32| (a.x - b.x).abs() >= (wa + wb) / 2.0 + GAP || (a.y - b.y).abs() >= HIGH + GAP;
        if (0..at.len()).all(|i| free(at[i], wide[i], Vector2::ZERO, title) && (0..i).all(|j| free(at[i], wide[i], at[j], wide[j]))) {
            return at;
        }
        (rx, ry) = (rx * 1.05, ry * 1.025);
    }
}

pub struct Pie {
    root: Gd<Control>,
    letters: Vec<Option<char>>,
}

impl Pie {
    /// `parent` fills the window
    pub fn new(parent: &mut Gd<Control>) -> Self {
        let mut root = Control::new_alloc();
        root.set_anchors_preset(LayoutPreset::FULL_RECT);
        root.set_mouse_filter(MouseFilter::IGNORE);
        root.hide();
        parent.add_child(&root);
        Pie { root, letters: vec![] }
    }
    pub fn is_open(&self) -> bool {
        self.root.is_visible()
    }
    pub fn close(&mut self) {
        self.root.get_children().iter_shared().for_each(|mut c| c.queue_free());
        self.root.hide();
        self.letters.clear();
    }
    /// The item with this letter
    pub fn key(&self, c: char) -> Option<usize> {
        self.letters.iter().position(|l| *l == Some(c.to_ascii_lowercase()))
    }

    /// Opens it round `at` in a window of `size`. A click on item k calls `pick(k)`.
    pub fn open(&mut self, title: &str, at: Vector2, size: Vector2, items: &[Slice], pick: impl Fn(usize) + Clone + 'static) {
        self.close();
        let font = self.root.get_theme_default_font();
        let wide = |t: &str| font.as_ref().map_or(80.0, |f: &Gd<Font>| f.get_string_size_ex(t).font_size(SIZE).done().x).ceil() + 2.0 * SIDE;
        let full = |s: &Slice| format!("{}{}{}{}", s.label, if s.note.is_empty() { "" } else { "  " }, s.note, if s.deeper { "  ›" } else { "" });
        let sizes: Vec<f32> = items.iter().map(|s| wide(&full(s)) + 6.0).collect();
        let title_wide = wide(title);
        let places = ring(&sizes, title_wide);
        let marks = letters(&items.iter().map(|s| s.label.as_str()).collect::<Vec<_>>());
        self.letters = items.iter().zip(&marks).map(|(s, m)| m.and_then(|i| s.label.chars().nth(i)).map(|c| c.to_ascii_lowercase())).collect();

        // all of it stays in the window
        let mut need = Vector2::new(title_wide / 2.0, HIGH / 2.0);
        for (p, w) in places.iter().zip(&sizes) {
            need = need.coord_max(Vector2::new(p.x.abs() + w / 2.0, p.y.abs() + HIGH / 2.0));
        }
        need += Vector2::new(GAP, GAP);
        let keep = |v: f32, need: f32, size: f32| if 2.0 * need > size { size / 2.0 } else { v.clamp(need, size - need) };
        let middle = Vector2::new(keep(at.x, need.x, size.x), keep(at.y, need.y, size.y));

        let mut name = text(SIZE, ACCENT);
        name.set_text(title);
        name.set_horizontal_alignment(HorizontalAlignment::CENTER);
        name.set_vertical_alignment(VerticalAlignment::CENTER);
        self.put(&name.upcast(), middle, title_wide);
        for (k, slice) in items.iter().enumerate() {
            let mut b = Button::new_alloc();
            b.set_focus_mode(FocusMode::NONE);
            let pick = pick.clone();
            b.connect("pressed", &Callable::from_fn("pick", move |_| pick(k)));
            let mut t = RichTextLabel::new_alloc();
            t.set_use_bbcode(true);
            t.set_mouse_filter(MouseFilter::IGNORE);
            t.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
            t.set_scroll_active(false);
            t.set_autowrap_mode(AutowrapMode::OFF);
            t.set_vertical_alignment(VerticalAlignment::CENTER);
            t.add_theme_font_size_override("normal_font_size", SIZE);
            t.add_theme_font_size_override("bold_font_size", SIZE);
            t.set_text(&marked(slice, marks[k]));
            b.add_child(&t);
            self.put(&b.upcast(), middle + places[k], sizes[k]);
        }
        self.root.show();
    }

    fn put(&mut self, c: &Gd<Control>, middle: Vector2, wide: f32) {
        let (mut c, size) = (c.clone(), Vector2::new(wide, HIGH));
        self.root.add_child(&c);
        c.set_position((middle - size / 2.0).round());
        c.set_size(size);
    }
}

fn hex(c: Color) -> String {
    [c.r, c.g, c.b].iter().map(|v| format!("{:02x}", (v * 255.0).round() as u8)).collect()
}

/// The label with its letter underlined, and the note in a faint colour
fn marked(s: &Slice, letter: Option<usize>) -> String {
    let safe = |t: String| t.replace('[', "[lb]");
    let part = |from: usize, to: usize| safe(s.label.chars().skip(from).take(to - from).collect());
    let label = match letter {
        Some(i) => format!("{}[color=#{}][u][b]{}[/b][/u][/color]{}", part(0, i), hex(ACCENT), part(i, i + 1), part(i + 1, usize::MAX)),
        None => safe(s.label.clone()),
    };
    let faint = |t: String| if t.is_empty() { t } else { format!("  [color=#{}]{}[/color]", hex(FAINT), safe(t)) };
    format!("[center]{label}{}{}[/center]", faint(s.note.clone()), faint(if s.deeper { "›".into() } else { String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_all_different() {
        let l = ["Single", "Several worlds", "Stand on ground", "Back", "10 km"];
        let at = letters(&l);
        let chars: Vec<char> = at.iter().zip(l).map(|(i, l)| l.chars().nth(i.unwrap()).unwrap().to_ascii_lowercase()).collect();
        assert_eq!(chars, ['s', 'w', 'o', 'b', '1']);
        assert_eq!(letters(&["a", "a"]), [Some(0), None]);
    }

    #[test]
    fn items_do_not_touch() {
        for n in 1..=20 {
            let wide: Vec<f32> = (0..n).map(|k| if k % 3 == 0 { 260.0 } else { 70.0 }).collect();
            let at = ring(&wide, 120.0);
            assert!(at[0].y < 0.0 && at[0].x.abs() < 0.01, "the first is at the top");
            for i in 0..n {
                for j in 0..i {
                    assert!((at[i].x - at[j].x).abs() >= (wide[i] + wide[j]) / 2.0 || (at[i].y - at[j].y).abs() >= HIGH, "{n}: {i} {j}");
                }
            }
        }
    }

    #[test]
    fn labels_are_safe() {
        let t = marked(&Slice { label: "Go [x]".into(), note: "a[b".into(), deeper: false }, Some(0));
        assert!(t.contains("[b]G[/b]") && t.contains("o [lb]x]") && t.contains("a[lb]b"), "{t}");
    }
}
