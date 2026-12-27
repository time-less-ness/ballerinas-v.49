//! Names beside things in the window. They fade in and out.

use super::look::{text, FAINT, TEXT};
use crate::render::fade::TIME;
use crate::scene::Mark;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{Control, Label};
use godot::prelude::*;
use std::collections::HashMap;

struct Tag {
    title: Gd<Label>,
    note: Gd<Label>,
    there: f32,
    on: bool,
    /// 1, and up to 2 when the mouse is near the thing
    scale: f32,
}

pub struct NameTags {
    root: Gd<Control>,
    tags: HashMap<u64, Tag>,
}

impl NameTags {
    pub fn new(parent: &mut Gd<Control>) -> Self {
        let mut root = Control::new_alloc();
        root.set_anchors_preset(LayoutPreset::FULL_RECT);
        root.set_mouse_filter(MouseFilter::IGNORE);
        // under all other texts and panels: a name that grows near the mouse comes before the other names only
        root.set_z_index(-100);
        parent.add_child(&root);
        NameTags { root, tags: HashMap::new() }
    }
    /// The names that are in the window now. An empty list: all fade away.
    pub fn update(&mut self, marks: &[Mark], size: Vector2, dt: f32) {
        self.tags.values_mut().for_each(|t| t.on = false);
        for m in marks {
            let root = &mut self.root;
            let tag = self.tags.entry(m.key).or_insert_with(|| {
                let (title, note) = (text(15, TEXT), text(11, FAINT.lightened(0.2)));
                root.add_child(&title);
                root.add_child(&note);
                Tag { title, note, there: 0.0, on: true, scale: 1.0 }
            });
            tag.on = true;
            tag.title.set_text(&m.title);
            tag.note.set_text(&m.note);
            // beside the thing; a thing that fills the window has its name inside
            let side = (m.edge as f32 * 0.75).min(size.y * 0.30) + 9.0;
            // near the mouse a name grows, smoothly, from the middle of the name and its note; the largest is on top
            tag.scale += (1.0 + m.near - tag.scale) * (1.0 - (-10.0 * dt).exp());
            let k = tag.scale;
            let at = (size / 2.0 + Vector2::new(m.at.x as f32 + side, m.at.y as f32)).round();
            let (title_at, note_at) = (Vector2::new(0.0, -11.0), Vector2::new(1.0, 8.0));
            let wide = tag.title.get_size().x.max(note_at.x + tag.note.get_size().x);
            let middle = Vector2::new(wide / 2.0, (title_at.y + note_at.y + tag.note.get_size().y) / 2.0);
            for (l, own) in [(&mut tag.title, title_at), (&mut tag.note, note_at)] {
                l.set_position(at + own);
                l.set_pivot_offset(middle - own);
                l.set_scale(Vector2::new(k, k));
                l.set_z_index((k * 10.0) as i32);
            }
        }
        self.tags.retain(|_, t| {
            t.there = (t.there + if t.on { dt } else { -dt } / TIME).clamp(0.0, 1.0);
            let c = Color::from_rgba(1.0, 1.0, 1.0, t.there * t.there * (3.0 - 2.0 * t.there));
            t.title.set_modulate(c);
            t.note.set_modulate(c);
            let over = !t.on && t.there <= 0.0;
            if over {
                t.title.queue_free();
                t.note.queue_free();
            }
            !over
        });
    }
    pub fn count(&self) -> usize {
        self.tags.len()
    }
}
