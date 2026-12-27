//! A question with a line of text for the answer. Enter gives it, Esc closes.

use super::look::*;
use super::Inbox;
use godot::classes::control::LayoutPreset;
use godot::classes::{Control, Label, LineEdit, PanelContainer, VBoxContainer};
use godot::prelude::*;

pub struct Ask {
    root: Gd<PanelContainer>,
    title: Gd<Label>,
    field: Gd<LineEdit>,
}

impl Ask {
    pub fn new(parent: &mut Gd<Control>, inbox: Inbox<String>) -> Self {
        let mut root = PanelContainer::new_alloc();
        let mut all = VBoxContainer::new_alloc();
        all.set_custom_minimum_size(Vector2::new(560.0, 0.0));
        all.add_theme_constant_override("separation", 10);
        let title = text(17, ACCENT);
        let mut field = LineEdit::new_alloc();
        let mut note = text(13, FAINT);
        note.set_text("Enter: save.   Esc: close");
        field.connect("text_submitted", &Callable::from_fn("answer", move |v| inbox.put(v[0].to::<GString>().to_string())));
        all.add_child(&title);
        all.add_child(&field);
        all.add_child(&note);
        root.add_child(&all);
        root.hide();
        parent.add_child(&root);
        Ask { root, title, field }
    }
    pub fn is_open(&self) -> bool {
        self.root.is_visible()
    }
    pub fn open(&mut self, title: &str, hint: &str) {
        self.title.set_text(title);
        self.field.set_placeholder(hint);
        self.field.set_text("");
        self.root.show();
        self.root.reset_size();
        self.root.set_anchors_and_offsets_preset(LayoutPreset::CENTER);
        self.field.grab_focus();
    }
    pub fn close(&mut self) {
        self.field.release_focus();
        self.root.hide();
    }
}
