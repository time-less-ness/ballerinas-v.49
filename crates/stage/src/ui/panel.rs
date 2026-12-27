//! A glass panel with a title and lines in two columns: a card, a help list.

use super::look::*;
use godot::classes::control::{LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::{Control, GridContainer, Label, PanelContainer, VBoxContainer};
use godot::prelude::*;

pub struct Panel {
    root: Gd<PanelContainer>,
    title: Gd<Label>,
    grid: Gd<GridContainer>,
    place: LayoutPreset,
}

impl Panel {
    /// `columns` pairs of (name, value) side by side
    pub fn new(parent: &mut Gd<Control>, place: LayoutPreset, columns: i32) -> Self {
        let mut root = PanelContainer::new_alloc();
        root.set_mouse_filter(MouseFilter::IGNORE);
        root.hide();
        let mut all = VBoxContainer::new_alloc();
        all.set_mouse_filter(MouseFilter::IGNORE);
        all.add_theme_constant_override("separation", 10);
        let title = text(19, ACCENT);
        let mut grid = GridContainer::new_alloc();
        grid.set_mouse_filter(MouseFilter::IGNORE);
        grid.set_columns(columns * 2);
        grid.add_theme_constant_override("h_separation", 16);
        grid.add_theme_constant_override("v_separation", 3);
        all.add_child(&title);
        all.add_child(&grid);
        root.add_child(&all);
        parent.add_child(&root);
        Panel { root, title, grid, place }
    }
    pub fn is_open(&self) -> bool {
        self.root.is_visible()
    }
    pub fn close(&mut self) {
        self.root.hide();
    }
    pub fn show(&mut self, title: &str, rows: &[(String, String)]) {
        self.title.set_text(title);
        // free now, not later: the size of the panel comes from what is in it
        self.grid.get_children().iter_shared().for_each(|c| { self.grid.remove_child(&c); let mut c = c; c.queue_free(); });
        for (name, value) in rows {
            let (mut a, mut b) = (text(14, FAINT), text(14, TEXT));
            a.set_text(name);
            b.set_text(value);
            b.set_h_size_flags(SizeFlags::EXPAND_FILL);
            self.grid.add_child(&a);
            self.grid.add_child(&b);
        }
        self.root.show();
        self.root.reset_size();
        self.root.set_anchors_and_offsets_preset_ex(self.place).margin(24).done();
    }
}
