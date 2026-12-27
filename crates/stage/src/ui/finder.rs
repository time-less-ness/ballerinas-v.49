//! A field to type in, and the list of what fits.

use super::look::*;
use super::Inbox;
use godot::classes::control::LayoutPreset;
use godot::classes::{Control, ItemList, Label, LineEdit, PanelContainer, VBoxContainer};
use godot::prelude::*;

/// What the person did in it
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// The text changed
    Typed(String),
    /// Row k of the list
    Chosen(usize),
}

pub struct Finder {
    root: Gd<PanelContainer>,
    field: Gd<LineEdit>,
    list: Gd<ItemList>,
    count: Gd<Label>,
}

const SIZE: Vector2 = Vector2::new(620.0, 460.0);

impl Finder {
    pub fn new(parent: &mut Gd<Control>, hint: &str, inbox: Inbox<Row>) -> Self {
        let mut root = PanelContainer::new_alloc();
        let mut all = VBoxContainer::new_alloc();
        all.set_custom_minimum_size(SIZE);
        let mut field = LineEdit::new_alloc();
        field.set_placeholder(hint);
        let mut list = ItemList::new_alloc();
        list.set_v_size_flags(godot::classes::control::SizeFlags::EXPAND_FILL);
        let count = text(13, FAINT);
        let (a, b, c) = (inbox.clone(), inbox.clone(), inbox);
        field.connect("text_changed", &Callable::from_fn("typed", move |v| a.put(Row::Typed(v[0].to::<GString>().to_string()))));
        field.connect("text_submitted", &Callable::from_fn("enter", { let l = list.clone(); move |_| {
            let k = l.clone().get_selected_items();
            b.put(Row::Chosen(k.get(0).unwrap_or(0) as usize));
        } }));
        list.connect("item_clicked", &Callable::from_fn("click", move |v| c.put(Row::Chosen(v[0].to::<i64>() as usize))));
        all.add_child(&field);
        all.add_child(&list);
        all.add_child(&count);
        root.add_child(&all);
        root.hide();
        parent.add_child(&root);
        Finder { root, field, list, count }
    }
    pub fn is_open(&self) -> bool {
        self.root.is_visible()
    }
    pub fn open(&mut self) {
        self.root.show();
        self.root.set_anchors_and_offsets_preset(LayoutPreset::CENTER);
        self.field.set_text("");
        self.field.grab_focus();
    }
    pub fn close(&mut self) {
        self.field.release_focus();
        self.root.hide();
    }
    pub fn fill(&mut self, rows: &[String], all: usize) {
        self.list.clear();
        rows.iter().for_each(|r| { self.list.add_item(r); });
        if !rows.is_empty() {
            self.list.select(0);
        }
        self.count.set_text(&format!("{all} things.   Up, Down, Enter: choose.   Esc: close"));
    }
    /// Up and down keys: the field keeps the keyboard
    pub fn step(&mut self, by: i32) {
        let n = self.list.get_item_count();
        if n > 0 {
            let k = (self.list.get_selected_items().get(0).unwrap_or(0) + by).clamp(0, n - 1);
            self.list.select(k);
            self.list.ensure_current_is_visible();
        }
    }
}
