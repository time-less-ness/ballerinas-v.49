//! The place and size of the window: as at the last quit, else 80% of the screen. In ~/.config/ballerinas-v49/window.

use godot::classes::{DisplayServer, Window};
use godot::prelude::*;
use std::path::PathBuf;

fn file() -> Option<PathBuf> {
    crate::config_file("window")
}

/// x, y, width, height in pixels, if all of it is on a screen
fn last() -> Option<Rect2i> {
    let t = std::fs::read_to_string(file()?).ok()?;
    let n: Vec<i32> = t.split_whitespace().map(|v| v.parse().ok()).collect::<Option<_>>()?;
    let [x, y, w, h] = n[..] else { return None };
    let r = Rect2i::new(Vector2i::new(x, y), Vector2i::new(w, h));
    let d = DisplayServer::singleton();
    let on = (0..d.get_screen_count()).any(|s| d.screen_get_usable_rect_ex().screen(s).done().encloses(r));
    (w >= 200 && h >= 150 && on).then_some(r)
}

/// A screen with small pixels (Retina): the texts keep their size. `keep`: where it was at the last quit, if it was.
pub fn open(w: &mut Gd<Window>, keep: bool) {
    let d = DisplayServer::singleton();
    let screen = w.get_current_screen();
    w.set_content_scale_factor(d.screen_get_scale_ex().screen(screen).done().max(1.0));
    let r = keep.then(last).flatten().unwrap_or_else(|| {
        let room = d.screen_get_usable_rect_ex().screen(screen).done();
        let size = (room.size.to_vector2() * 0.8).to_vector2i();
        Rect2i::new(room.position + (room.size - size) / 2, size)
    });
    w.set_size(r.size);
    w.set_position(r.position);
}

/// At the quit
pub fn keep(w: &Gd<Window>) {
    let Some(f) = file() else { return };
    if w.get_mode() != godot::classes::window::Mode::WINDOWED {
        return;
    }
    let (p, s) = (w.get_position(), w.get_size());
    let ok = f.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&f, format!("{} {} {} {}\n", p.x, p.y, s.x, s.y)).is_ok();
    if !ok {
        godot_warn!("could not save the window in {}", f.display());
    }
}
