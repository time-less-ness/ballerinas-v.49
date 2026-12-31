//! The interest catalogue: views that a person keeps, each with a line that opens it again ("Copy this view") and words
//! of their own. A JSON file in ~/.config/ballerinas-v49/catalogue.json, so a person can also edit it.

use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// What the view was about: the selected thing, or the place
    pub title: String,
    pub description: String,
    /// make explore ARGS="..."
    pub view: String,
    /// Seconds since 1970
    pub added: u64,
    /// `ballerinas_core::GENERATOR` when it was saved
    pub version: u32,
}

#[derive(Default)]
pub struct Catalogue {
    pub all: Vec<Entry>,
}

impl Catalogue {
    pub fn load() -> Self {
        let Some(t) = crate::config_file("catalogue.json").and_then(|f| std::fs::read_to_string(f).ok()) else { return Self::default() };
        Catalogue { all: read(&t) }
    }
    pub fn save(&self) -> Result<(), String> {
        let f = crate::config_file("catalogue.json").ok_or("no home folder")?;
        std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(&f, write(&self.all)).map_err(|e| format!("{}: {e}", f.display()))
    }
    /// The places in `all` of the entries that have all the words of `text`, newest first
    pub fn find(&self, text: &str) -> Vec<usize> {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        let mut out: Vec<usize> = (0..self.all.len()).filter(|&k| {
            let e = &self.all[k];
            let all = format!("{} {} {}", e.title, e.description, e.view).to_lowercase();
            words.iter().all(|w| all.contains(w))
        }).collect();
        out.reverse();
        out
    }
}

fn read(t: &str) -> Vec<Entry> {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(t) else { return vec![] };
    all.iter().filter_map(|v| {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let view = s("view");
        (!view.is_empty()).then(|| Entry { title: s("title"), description: s("description"), view, added: v.get("added").and_then(Value::as_u64).unwrap_or(0), version: v.get("version").and_then(Value::as_u64).unwrap_or(1) as u32 })
    }).collect()
}

fn write(all: &[Entry]) -> String {
    let v: Vec<Value> = all.iter().map(|e| json!({ "title": e.title, "description": e.description, "view": e.view, "added": e.added, "version": e.version })).collect();
    serde_json::to_string_pretty(&v).unwrap_or_default() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes_and_finds_by_words() {
        let all = vec![
            Entry { title: "Coluso".into(), description: "pink comb, from below".into(), view: "make explore ARGS=\"--mode=space --at=core\"".into(), added: 5, version: 1 },
            Entry { title: "Sinelia".into(), description: String::new(), view: "make explore ARGS=\"--mode=space --select='Sinelia'\"".into(), added: 9, version: 2 },
        ];
        let c = Catalogue { all: read(&write(&all)) };
        assert_eq!(c.all, all);
        assert_eq!(c.find(""), [1, 0], "newest first");
        assert_eq!(c.find("PINK below"), [0]);
        assert_eq!(c.find("space"), [1, 0]);
        assert!(c.find("nothing").is_empty());
        assert!(read("not json").is_empty());
        assert_eq!(read(r#"[{"view": "x"}]"#)[0].version, 1, "from before there were versions");
    }
}
