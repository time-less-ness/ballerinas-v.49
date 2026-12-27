//! A list at the left side that stays open while the view moves: rows in columns, a field that filters them, a column
//! title that sorts them, and a button that deletes a row. The program sorts and filters; this only shows and tells.

use super::look::*;
use super::Inbox;
use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, SizeFlags};
use godot::classes::{Button, Control, HBoxContainer, LineEdit, PanelContainer, Tree, VBoxContainer};
use godot::prelude::*;

/// What the person did in it
#[derive(Clone, Debug, PartialEq)]
pub enum ShelfRow {
    /// The text of the field changed
    Typed(String),
    /// Row k of the list, as it was given
    Chosen(usize),
    Delete(usize),
    /// The title of column k was clicked
    Sort(usize),
    Close,
}

pub struct Shelf {
    root: Gd<PanelContainer>,
    field: Gd<LineEdit>,
    list: Gd<Tree>,
    titles: Vec<String>,
}

const WIDE: f32 = 560.0;
/// From the top and the left of the window, and from what is under it
const GAP: f32 = 24.0;

impl Shelf {
    pub fn new(parent: &mut Gd<Control>, title: &str, columns: &[&str], inbox: Inbox<ShelfRow>) -> Self {
        let mut root = PanelContainer::new_alloc();
        let mut all = VBoxContainer::new_alloc();
        all.add_theme_constant_override("separation", 8);
        let mut name = text(17, ACCENT);
        name.set_text(title);
        let mut field = LineEdit::new_alloc();
        field.set_placeholder("Search");
        let mut list = Tree::new_alloc();
        list.set_v_size_flags(SizeFlags::EXPAND_FILL);
        list.set_columns(columns.len() as i32);
        list.set_column_titles_visible(true);
        list.set_hide_root(true);
        list.set_select_mode(godot::classes::tree::SelectMode::ROW);
        for k in 0..columns.len() as i32 {
            list.set_column_expand(k, true);
            list.set_column_clip_content(k, true);
        }
        let mut buttons = HBoxContainer::new_alloc();
        let (mut delete, mut close) = (Button::new_alloc(), Button::new_alloc());
        delete.set_text("Delete");
        close.set_text("Close");
        close.set_h_size_flags(SizeFlags::SHRINK_END | SizeFlags::EXPAND);
        // the row that is selected: its number is in its first column
        let selected = |t: &Gd<Tree>| t.get_selected().map(|i| i.get_metadata(0).to::<i64>() as usize);
        let (a, b, c, d, e) = (inbox.clone(), inbox.clone(), inbox.clone(), inbox.clone(), inbox);
        field.connect("text_changed", &Callable::from_fn("typed", move |v| a.put(ShelfRow::Typed(v[0].to::<GString>().to_string()))));
        let (t1, t2) = (list.clone(), list.clone());
        list.connect("item_selected", &Callable::from_fn("chosen", move |_| {
            if let Some(k) = selected(&t1) {
                b.put(ShelfRow::Chosen(k));
            }
        }));
        list.connect("column_title_clicked", &Callable::from_fn("sort", move |v| c.put(ShelfRow::Sort(v[0].to::<i64>() as usize))));
        delete.connect("pressed", &Callable::from_fn("delete", move |_| {
            if let Some(k) = selected(&t2) {
                d.put(ShelfRow::Delete(k));
            }
        }));
        close.connect("pressed", &Callable::from_fn("close", move |_| e.put(ShelfRow::Close)));
        buttons.add_child(&delete);
        buttons.add_child(&close);
        for c in [name.upcast::<Control>(), field.clone().upcast(), list.clone().upcast(), buttons.upcast()] {
            all.add_child(&c);
        }
        root.add_child(&all);
        root.hide();
        parent.add_child(&root);
        Shelf { root, field, list, titles: columns.iter().map(|c| c.to_string()).collect() }
    }
    pub fn is_open(&self) -> bool {
        self.root.is_visible()
    }
    /// The field has the keyboard: keys are letters, not moves
    pub fn typing(&self) -> bool {
        self.is_open() && self.field.has_focus()
    }
    pub fn open(&mut self) {
        self.root.show();
        self.root.set_anchors_preset(LayoutPreset::LEFT_WIDE);
        self.fit(None);
        self.field.grab_focus();
    }
    /// At the left, from the top to `bottom` (pixels from the top of the window; None: its bottom), the same gap at
    /// the left, at the top and over the bottom
    pub fn fit(&mut self, bottom: Option<f32>) {
        let high = self.root.get_parent_area_size().y;
        let under = bottom.map_or(0.0, |b| (high - b).max(0.0));
        for (s, v) in [(Side::LEFT, GAP), (Side::TOP, GAP), (Side::RIGHT, GAP + WIDE), (Side::BOTTOM, -(under + GAP))] {
            self.root.set_offset(s, v);
        }
    }
    pub fn close(&mut self) {
        self.field.release_focus();
        self.root.hide();
    }
    /// The rows in the order to show, a text for each column; and the column they are sorted by, A to Z or Z to A
    pub fn fill(&mut self, rows: &[Vec<String>], sorted: (usize, bool)) {
        for (k, t) in self.titles.iter().enumerate() {
            let mark = if k == sorted.0 { if sorted.1 { "  ▲" } else { "  ▼" } } else { "" };
            self.list.set_column_title(k as i32, &format!("{t}{mark}"));
        }
        self.list.clear();
        let Some(root) = self.list.create_item() else { return };
        for (n, r) in rows.iter().enumerate() {
            let Some(mut item) = self.list.create_item_ex().parent(&root).done() else { continue };
            item.set_metadata(0, &(n as i64).to_variant());
            for (k, t) in r.iter().enumerate() {
                item.set_text(k as i32, t);
                item.set_tooltip_text(k as i32, t);
            }
        }
    }
}
