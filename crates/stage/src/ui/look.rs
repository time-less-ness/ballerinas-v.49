//! The look: dark glass, thin lines, one cold accent colour.

use godot::builtin::{Color, Side};
use godot::classes::{FontVariation, Label, StyleBoxFlat, SystemFont, Theme};
use godot::classes::control::MouseFilter;
use godot::prelude::*;

pub const TEXT: Color = Color::from_rgb(0.90, 0.94, 0.97);
pub const FAINT: Color = Color::from_rgb(0.58, 0.66, 0.73);
pub const ACCENT: Color = Color::from_rgb(0.48, 0.86, 0.95);
const GLASS: Color = Color::from_rgba(0.035, 0.05, 0.075, 0.86);
const LIT: Color = Color::from_rgba(0.10, 0.22, 0.29, 0.95);
const LINE: Color = Color::from_rgba(0.48, 0.70, 0.80, 0.45);

/// A box with a thin line round it
pub fn glass(lit: bool, round: i32, side: f32, top: f32) -> Gd<StyleBoxFlat> {
    let mut b = StyleBoxFlat::new_gd();
    b.set_bg_color(if lit { LIT } else { GLASS });
    b.set_border_color(if lit { ACCENT } else { LINE });
    b.set_border_width_all(1);
    b.set_corner_radius_all(round);
    for s in [Side::LEFT, Side::RIGHT] {
        b.set_content_margin(s, side);
    }
    for s in [Side::TOP, Side::BOTTOM] {
        b.set_content_margin(s, top);
    }
    b
}

fn font(weight: i32) -> Gd<SystemFont> {
    let mut f = SystemFont::new_gd();
    let names = ["Avenir Next", "Segoe UI", "Inter", "Noto Sans", "sans-serif"];
    f.set_font_names(&names.iter().map(|n| GString::from(*n)).collect::<PackedStringArray>());
    f.set_font_weight(weight);
    f
}

pub fn theme() -> Gd<Theme> {
    let mut t = Theme::new_gd();
    // names have many accents: let the system give the letters that the font does not have
    let mut plain = FontVariation::new_gd();
    plain.set_base_font(&font(500));
    t.set_default_font(&plain);
    t.set_default_font_size(16);
    t.set_font("bold_font", "RichTextLabel", &font(700));
    t.set_color("default_color", "RichTextLabel", TEXT);
    t.set_color("font_color", "Label", TEXT);
    for (state, lit) in [("normal", false), ("hover", true), ("pressed", true), ("hover_pressed", true)] {
        t.set_stylebox(state, "Button", &glass(lit, 9, 16.0, 7.0));
    }
    for (state, colour) in [("font_color", TEXT), ("font_hover_color", Color::WHITE), ("font_pressed_color", ACCENT)] {
        t.set_color(state, "Button", colour);
    }
    t.set_stylebox("panel", "PanelContainer", &glass(false, 12, 20.0, 16.0));
    t.set_stylebox("normal", "LineEdit", &glass(false, 8, 12.0, 8.0));
    t.set_stylebox("focus", "LineEdit", &glass(true, 8, 12.0, 8.0));
    t.set_color("font_color", "LineEdit", TEXT);
    t.set_color("font_placeholder_color", "LineEdit", FAINT);
    t.set_color("caret_color", "LineEdit", ACCENT);
    let mut none = StyleBoxFlat::new_gd();
    none.set_bg_color(Color::TRANSPARENT_BLACK);
    t.set_stylebox("panel", "ItemList", &none);
    t.set_stylebox("focus", "ItemList", &none);
    for state in ["selected", "selected_focus", "hovered", "hovered_selected", "hovered_selected_focus"] {
        t.set_stylebox(state, "ItemList", &glass(true, 6, 8.0, 3.0));
    }
    t.set_color("font_color", "ItemList", TEXT);
    t.set_color("font_selected_color", "ItemList", Color::WHITE);
    // a list in columns: the same, with titles that are buttons
    t.set_stylebox("panel", "Tree", &none);
    t.set_stylebox("focus", "Tree", &none);
    for state in ["selected", "selected_focus", "hovered", "hovered_selected", "hovered_selected_focus"] {
        t.set_stylebox(state, "Tree", &glass(true, 6, 8.0, 3.0));
    }
    for state in ["title_button_normal", "title_button_hover", "title_button_pressed"] {
        t.set_stylebox(state, "Tree", &glass(state != "title_button_normal", 4, 8.0, 4.0));
    }
    t.set_color("font_color", "Tree", TEXT);
    t.set_color("font_selected_color", "Tree", Color::WHITE);
    t.set_color("title_button_color", "Tree", ACCENT);
    t.set_color("guide_color", "Tree", Color::TRANSPARENT_BLACK);
    t
}

/// A line of text that does not take the mouse. It has a dark edge, so it is clear on any sky.
pub fn text(size: i32, colour: Color) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.add_theme_font_size_override("font_size", size);
    l.add_theme_color_override("font_color", colour);
    l.add_theme_color_override("font_outline_color", Color::from_rgba(0.0, 0.02, 0.04, 0.65));
    l.add_theme_constant_override("outline_size", 4);
    l.set_mouse_filter(MouseFilter::IGNORE);
    l
}
