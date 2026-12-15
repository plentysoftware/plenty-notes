//! Notes' own settings, with 0.20.4's names and defaults, so they travel in settings files, Choose what to export
//! and Transfer between devices as before; this phone's own (the folders picked, when it last tidied, whether the
//! starter templates were made, the backup's state) never do.
//!
//! - `plenty_notes`: `sort` (recent, oldest, made, az, za), `view` (list, compact, grid), `pinned` (paths).
//!   This phone's own: `folder_tree_uri` (older `folder`), `tidied`, `templates_started`.
//! - `plenty_notes_backup`: `daily` (off), `back_up_to_connect` (on; older `server`). This phone's own:
//!   `folder_tree_uri` (older `folder`), `last_backup` (older `last`), `last_problem` (older `problem`).
//!
//! ```
//! use notes::settings::Settings;
//! let mut s = Settings::default();
//! assert!(s.set_text("sort", "az"));
//! assert!(!s.set_text("view", "cards"));
//! assert_eq!(s.to_file()["plenty_notes"]["sort"], "az");
//! ```

use serde_json::{json, Value};

use crate::views::{Sort, View};

/// The main settings file.
pub const NOTES: &str = "plenty_notes";
/// The backups' settings file.
pub const BACKUP: &str = "plenty_notes_backup";
/// The widgets' file (this phone's own: `w<widget id>` → the note's path).
pub const WIDGETS: &str = "plenty_notes_widgets";
/// Keys in [`NOTES`] that are this phone's own.
pub const NOTES_PHONE_ONLY: [&str; 4] =
    ["folder", "folder_tree_uri", "tidied", "templates_started"];
/// Keys in [`BACKUP`] that are this phone's own.
pub const BACKUP_PHONE_ONLY: [&str; 3] = ["folder_tree_uri", "last_backup", "last_problem"];

/// The settings that travel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The sort.
    pub sort: Sort,
    /// How notes show.
    pub view: View,
    /// Pinned notes' paths.
    pub pinned: Vec<String>,
    /// Back up every day (when the app opens and the last backup is more than a day old).
    pub daily: bool,
    /// Keep a copy on Plenty Connect.
    pub to_connect: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sort: Sort::Recent,
            view: View::List,
            pinned: Vec::new(),
            daily: false,
            to_connect: true,
        }
    }
}

impl Settings {
    /// A text setting from a file or another device; whether it was one Notes takes (only its own sorts and views).
    pub fn set_text(&mut self, key: &str, value: &str) -> bool {
        match key {
            "sort" if Sort::ALL.iter().any(|s| s.key() == value) => {
                self.sort = Sort::from_key(value);
                true
            }
            "view" if View::ALL.iter().any(|v| v.key() == value) => {
                self.view = View::from_key(value);
                true
            }
            _ => false,
        }
    }

    /// Pins a note or takes its pin off.
    pub fn pin(&mut self, path: &str, on: bool) {
        self.pinned.retain(|p| p != path);
        if on {
            self.pinned.push(path.into());
            self.pinned.sort();
        }
    }

    /// A note renamed or moved: its pin goes with it.
    pub fn moved(&mut self, from: &str, to: &str) {
        if self.pinned.iter().any(|p| p == from) {
            self.pin(from, false);
            self.pin(to, true);
        }
    }

    /// As the family's settings file holds Notes' two files (plain values).
    pub fn to_file(&self) -> Value {
        json!({
            NOTES: {"sort": self.sort.key(), "view": self.view.key(), "pinned": self.pinned},
            BACKUP: {"daily": self.daily, "back_up_to_connect": self.to_connect},
        })
    }

    /// From a settings file's Notes parts (`plenty_notes`, `plenty_notes_backup`), each value plain or typed
    /// (`{"t": "s", "v": …}`); anything Notes doesn't know or this phone's own is left out.
    pub fn from_file(&mut self, file: &Value) {
        let plain = |v: &Value| v.get("v").cloned().unwrap_or_else(|| v.clone());
        if let Some(n) = file.get(NOTES).and_then(Value::as_object) {
            for (k, v) in n {
                let v = plain(v);
                match (k.as_str(), &v) {
                    ("sort" | "view", Value::String(s)) => {
                        self.set_text(k, s);
                    }
                    ("pinned", Value::Array(a)) => {
                        self.pinned = a
                            .iter()
                            .filter_map(|p| p.as_str().map(str::to_string))
                            .collect();
                        self.pinned.sort();
                    }
                    _ => {}
                }
            }
        }
        if let Some(b) = file.get(BACKUP).and_then(Value::as_object) {
            for (k, v) in b {
                match (k.as_str(), plain(v)) {
                    ("daily", Value::Bool(on)) => self.daily = on,
                    ("back_up_to_connect" | "server", Value::Bool(on)) => self.to_connect = on,
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_travel_and_phone_ones_dont() {
        let mut s = Settings::default();
        s.pin("b.md", true);
        s.pin("a.md", true);
        s.moved("b.md", "c.md");
        assert_eq!(s.pinned, ["a.md", "c.md"]);
        let file = json!({
            "plenty_notes": {"sort": {"t": "s", "v": "za"}, "view": "nonsense", "pinned": ["x.md"], "folder_tree_uri": "content://x", "templates_started": true},
            "plenty_notes_backup": {"daily": {"t": "b", "v": true}, "server": false, "last_backup": 5}
        });
        let mut t = Settings::default();
        t.from_file(&file);
        assert_eq!(
            (t.sort, t.view, t.pinned.clone(), t.daily, t.to_connect),
            (Sort::Za, View::List, vec!["x.md".to_string()], true, false)
        );
        let out = t.to_file();
        assert!(out["plenty_notes"].get("folder_tree_uri").is_none());
        assert_eq!(out["plenty_notes_backup"]["back_up_to_connect"], false);
        let mut back = Settings::default();
        back.from_file(&out);
        assert_eq!(back, t);
    }
}
