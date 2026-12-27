//! The texts round the picture.

use crate::command::{HAND, KEYS};
use ballerinas_core::atlas::{Atlas, Thing};
use ballerinas_core::place::Place;
use ballerinas_stage::render::fade::ease;
use ballerinas_stage::ui::*;
use godot::builtin::Side;
use godot::classes::control::{GrowDirection, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::{ColorRect, Control, HBoxContainer, Label, PanelContainer, StyleBoxFlat, VBoxContainer};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

pub struct Hud {
    texts: Gd<Control>,
    /// The bar at the bottom
    bar: Gd<PanelContainer>,
    way: Gd<Label>,
    title: Gd<Label>,
    what: Gd<Label>,
    facts: Gd<Label>,
    note: Gd<Label>,
    /// Seconds that the note stays
    note_left: f32,
    /// Black over a new land, for a moment: nothing comes in one frame
    veil: Gd<ColorRect>,
    veil_age: f32,
    pub card: Panel,
    pub help: Panel,
}

impl Hud {
    pub fn new(root: &mut Gd<Control>) -> Self {
        let mut veil = ColorRect::new_alloc();
        veil.set_color(Color::BLACK);
        veil.set_anchors_preset(LayoutPreset::FULL_RECT);
        veil.set_mouse_filter(MouseFilter::IGNORE);
        veil.hide();
        root.add_child(&veil);
        let mut texts = Control::new_alloc();
        texts.set_anchors_preset(LayoutPreset::FULL_RECT);
        texts.set_mouse_filter(MouseFilter::IGNORE);
        root.add_child(&texts);
        // at the bottom: the note, and under it a bar with what this is (left) and the facts (right)
        let mut bottom = VBoxContainer::new_alloc();
        bottom.set_mouse_filter(MouseFilter::IGNORE);
        bottom.add_theme_constant_override("separation", 12);
        texts.add_child(&bottom);
        bottom.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_WIDE);
        bottom.set_v_grow_direction(GrowDirection::BEGIN);
        let mut note = text(17, ACCENT);
        note.set_horizontal_alignment(HorizontalAlignment::CENTER);
        bottom.add_child(&note);
        let mut bar = PanelContainer::new_alloc();
        bar.set_mouse_filter(MouseFilter::IGNORE);
        bar.add_theme_stylebox_override("panel", &paper());
        bottom.add_child(&bar);
        let mut row = HBoxContainer::new_alloc();
        row.set_mouse_filter(MouseFilter::IGNORE);
        bar.add_child(&row);
        // the way: the two places above this one, small, over its name
        let (way, title, what) = (ink(13, INK_SOFT), ink(34, INK), ink(16, INK_SOFT));
        let mut names = VBoxContainer::new_alloc();
        names.set_mouse_filter(MouseFilter::IGNORE);
        names.set_h_size_flags(SizeFlags::EXPAND_FILL);
        names.add_theme_constant_override("separation", 0);
        names.add_child(&way);
        names.add_child(&title);
        names.add_child(&what);
        let mut facts = ink(13, INK_SOFT);
        facts.set_horizontal_alignment(HorizontalAlignment::RIGHT);
        facts.set_vertical_alignment(VerticalAlignment::BOTTOM);
        facts.set_v_size_flags(SizeFlags::SHRINK_END);
        row.add_child(&names);
        row.add_child(&facts);
        Hud { bar: bar.clone(), veil, veil_age: 0.0, card: Panel::new(root, LayoutPreset::TOP_RIGHT, 1), help: Panel::new(root, LayoutPreset::CENTER, 2), texts, way, title, what, facts, note, note_left: 0.0 }
    }

    /// Where the bar at the bottom begins, from the top of the window; the bottom when the texts are hidden
    pub fn bar_top(&self) -> Option<f32> {
        (self.texts.is_visible() && self.bar.is_visible_in_tree()).then(|| self.bar.get_global_rect().position.y)
    }
    pub fn show(&mut self, on: bool) {
        self.texts.set_visible(on);
    }
    pub fn name(&mut self, atlas: &Atlas, place: &Place, title: &str, thing: &Thing, more: &str) {
        let w = &place.names;
        self.way(&[w.l1.clone(), w.l2.clone(), w.star.clone(), w.planet.clone(), w.land.clone()]);
        self.title.set_text(title);
        self.what.set_text(&format!("{}{more}", describe(atlas, thing)));
    }
    /// The same for a view of space
    pub fn place(&mut self, way: &[String], title: &str, what: &str) {
        self.way(way);
        self.title.set_text(title);
        self.what.set_text(what);
    }
    /// The last two places of the way, the larger one first
    fn way(&mut self, all: &[String]) {
        let all: Vec<&str> = all.iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
        self.way.set_text(&all[all.len().saturating_sub(2)..].join("  ›  "));
    }
    pub fn facts(&mut self, t: &str) {
        self.facts.set_text(&format!("{t}\nN  `  V  menus     /  help"));
    }
    /// A short message
    pub fn say(&mut self, t: &str) {
        self.note.set_text(t);
        self.note_left = 4.0;
    }
    /// A colour over all, that goes away
    pub fn veil(&mut self, c: Color) {
        self.veil_age = 0.0;
        self.veil.show();
        self.veil.set_color(c);
    }
    pub fn update(&mut self, dt: f32) {
        if self.veil.is_visible() {
            self.veil_age += dt;
            let k = ease(self.veil_age);
            let c = self.veil.get_color();
            self.veil.set_color(Color::from_rgba(c.r, c.g, c.b, 1.0 - k));
            self.veil.set_visible(k < 1.0);
        }
        if self.note_left > 0.0 {
            self.note_left -= dt;
            if self.note_left <= 0.0 {
                self.note.set_text("");
            }
        }
    }
    pub fn show_help(&mut self) {
        let hand = HAND.iter().map(|h| (h.0.to_string(), h.1.to_string()));
        let keys = KEYS.iter().map(|b| (b.shows.to_string(), b.text.to_string()));
        self.help.show("Keys", &keys.chain(hand).collect::<Vec<_>>());
    }
    pub fn show_card(&mut self, atlas: &Atlas, thing: &Thing, all: bool) {
        self.card.show(&thing.title().to_uppercase(), &card(atlas, thing, all));
    }
}

/// Dark text on the light bar
const INK: Color = Color::from_rgb(0.05, 0.08, 0.11);
const INK_SOFT: Color = Color::from_rgb(0.20, 0.25, 0.30);

/// The light bar at the bottom: 90% white, 80% of it covers the picture
fn paper() -> Gd<StyleBoxFlat> {
    let mut b = StyleBoxFlat::new_gd();
    b.set_bg_color(Color::from_rgba(0.9, 0.9, 0.9, 0.8));
    b.set_border_color(Color::from_rgba(0.35, 0.42, 0.48, 0.9));
    b.set_border_width_all(1);
    for (s, m) in [(Side::LEFT, 24.0), (Side::RIGHT, 24.0), (Side::TOP, 10.0), (Side::BOTTOM, 14.0)] {
        b.set_content_margin(s, m);
    }
    b
}
/// A text on the bar: no dark edge
fn ink(size: i32, colour: Color) -> Gd<Label> {
    let mut l = text(size, colour);
    l.add_theme_constant_override("outline_size", 0);
    l
}

/// "ash gull: fog wing, in Icelandic"
fn describe(atlas: &Atlas, thing: &Thing) -> String {
    let Some(n) = &thing.name else { return format!("{}, {}", thing.entry.name, thing.entry.group.to_lowercase()) };
    let mut t = thing.entry.name.clone();
    if !n.meaning.is_empty() {
        t += &format!(": \"{}\"", n.meaning);
    }
    t + &format!(", {} name", atlas.names.langs[n.lang as usize].name)
}

/// The lines of the card: what it is, then the inputs. All inputs, or those that this kind sets.
pub fn card(atlas: &Atlas, thing: &Thing, all: bool) -> Vec<(String, String)> {
    let e = thing.entry;
    let mut rows: Vec<(String, String)> = vec![
        ("Kind".into(), e.name.clone()),
        ("Group".into(), format!("{}, L{}", e.group, e.lod)),
        ("Size".into(), length(2.0 * thing.reach())),
        ("Formula".into(), format!("{}, recipe \"{}\"", e.recipe().make.formula(), e.recipe().name)),
    ];
    if let Some(n) = &thing.name {
        rows.insert(0, ("Name".into(), format!("{} ({})", n.text, atlas.names.langs[n.lang as usize].name)));
        if !n.meaning.is_empty() {
            rows.insert(1, ("Meaning".into(), n.meaning.clone()));
        }
    }
    let recipe = e.recipe();
    for (k, (spec, v)) in thing.inputs().enumerate() {
        // the inputs of the body come first, and `set` counts in the same way
        let own = recipe.set.iter().any(|s| s.0.0 as usize == k) || e.plan.fixed.iter().any(|s| s.0.0 as usize == k) || e.plan.range.iter().any(|s| s.0.0 as usize == k);
        if all || own {
            rows.push((spec.name.replace('_', " "), number(v)));
        }
    }
    rows
}

fn number(v: f32) -> String {
    let digits = (2 - v.abs().max(1e-6).log10().floor() as i32).clamp(0, 6) as usize;
    let t = format!("{v:.digits$}");
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
}

/// A length with a unit that fits
pub fn length(m: f32) -> String {
    let (k, unit) = match m {
        m if m >= 1000.0 => (0.001, "km"),
        m if m >= 1.0 => (1.0, "m"),
        m if m >= 0.01 => (100.0, "cm"),
        m if m >= 0.001 => (1000.0, "mm"),
        _ => (1e6, "µm"),
    };
    format!("{} {unit}", number(m * k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_numbers() {
        assert_eq!([12_345.0, 1.5, 0.25, 0.004, 0.00002].map(length), ["12.3 km", "1.5 m", "25 cm", "4 mm", "20 µm"]);
        assert_eq!([0.0, 0.123456, 100.0, 1234.5].map(number), ["0", "0.123", "100", "1234"]);
    }
}
