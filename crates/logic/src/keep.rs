//! What's kept beside the notes folder: one file of the app's own, `files/plenty-notes/notes-app.json`, holding what
//! 0.20.4 spread over seven settings files and four files (the takeover reads those once and leaves them as they
//! are). Old versions stay where 0.20.4 kept them (`files/note_history`), and the notes folder is never touched.
//!
//! ```
//! use notes_logic::keep::Kept;
//! let k = Kept::default();
//! assert_eq!(Kept::from_json(&k.to_json()), k);
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use notes::made::MadeDates;
use notes::settings::Settings;
use notes::shares::Shares;
use notes::sync::{read_shared, write_shared};
use notes::takeover::Taken;
use serde_json::{json, Map, Value};

/// The app's own folder in `files/`.
pub const DIR: &str = "plenty-notes";
/// The kept file's name.
pub const FILE: &str = "notes-app.json";

/// Everything the app keeps beside the notes folder.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept(pub Taken);

fn strings(v: &[String]) -> Value {
    Value::Array(v.iter().map(|s| Value::from(s.as_str())).collect())
}

fn read_strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn map(m: &BTreeMap<String, String>) -> Value {
    Value::Object(
        m.iter()
            .map(|(k, v)| (k.clone(), Value::from(v.as_str())))
            .collect(),
    )
}

fn read_map(v: Option<&Value>) -> BTreeMap<String, String> {
    v.and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

impl Kept {
    /// As the kept file holds it.
    pub fn to_json(&self) -> String {
        let t = &self.0;
        let (shares, local) = t.shares.to_prefs();
        let widgets: Map<String, Value> = t
            .widgets
            .iter()
            .map(|(k, v)| (k.to_string(), Value::from(v.as_str())))
            .collect();
        json!({
            "settings": t.settings.to_file(),
            "folder": t.folder,
            "tidied": t.tidied,
            "templates_started": t.templates_started,
            "backup_folder": t.backup_folder,
            "last_backup": t.last_backup,
            "last_problem": t.last_problem,
            "shares": shares,
            "local": local,
            "made": t.made.to_json(),
            "admin": t.admin,
            "too_big": t.too_big,
            "sent_files": strings(&t.sent_files),
            "known_hashes": map(&t.known_hashes),
            "had_files": strings(&t.had_files),
            "old_server": t.old_server,
            "home": map(&t.home),
            "widgets": widgets,
            "shared": write_shared(&t.shared),
            "sent": map(&t.sent),
            "pair_files": t.pair_files,
        })
        .to_string()
    }

    /// From the kept file's text (anything unreadable starts as new).
    pub fn from_json(text: &str) -> Kept {
        let v: Value = serde_json::from_str(text).unwrap_or_default();
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
        let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        let mut settings = Settings::default();
        if let Some(f) = v.get("settings") {
            settings.from_file(f);
        }
        Kept(Taken {
            settings,
            folder: s("folder"),
            tidied: i("tidied"),
            templates_started: b("templates_started"),
            backup_folder: s("backup_folder"),
            last_backup: i("last_backup"),
            last_problem: s("last_problem"),
            shares: Shares::from_prefs(s("shares").as_deref(), &read_strings(v.get("local"))),
            made: MadeDates::from_json(&s("made").unwrap_or_default()),
            admin: b("admin"),
            too_big: s("too_big").unwrap_or_default(),
            sent_files: read_strings(v.get("sent_files")),
            known_hashes: read_map(v.get("known_hashes")),
            had_files: read_strings(v.get("had_files")),
            old_server: i("old_server"),
            home: read_map(v.get("home")),
            widgets: v
                .get("widgets")
                .and_then(Value::as_object)
                .map(|o| {
                    o.iter()
                        .filter_map(|(k, p)| Some((k.parse().ok()?, p.as_str()?.to_string())))
                        .collect()
                })
                .unwrap_or_default(),
            shared: read_shared(&s("shared").unwrap_or_default()),
            sent: read_map(v.get("sent")),
            pair_files: s("pair_files"),
        })
    }

    /// The kept file's place in the app's folder.
    pub fn path(app_dir: &Path) -> PathBuf {
        app_dir.join("files").join(DIR).join(FILE)
    }

    /// Reads the kept file (None when there's none yet: the first open, or the update from 0.20.4).
    pub fn load(app_dir: &Path) -> Option<Kept> {
        std::fs::read_to_string(Kept::path(app_dir))
            .ok()
            .map(|t| Kept::from_json(&t))
    }

    /// Writes the kept file (through a new file, so a crash never leaves half of one).
    pub fn save(&self, app_dir: &Path) -> std::io::Result<()> {
        let p = Kept::path(app_dir);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, self.to_json())?;
        std::fs::rename(tmp, p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_kept_comes_back() {
        let mut t = Taken::default();
        t.settings.pin("a.md", true);
        t.folder = Some("content://tree/x".into());
        t.shares
            .set("Work/", "household", notes::shares::Place::Family);
        t.made.made("a.md", 5);
        t.widgets.insert(7, "a.md".into());
        t.known_hashes
            .insert("a/.attachments/p.jpg".into(), "1:2:h".into());
        t.sent_files.push("h".into());
        t.pair_files = Some("{}".into());
        let k = Kept(t);
        let d = tempfile::tempdir().unwrap();
        assert!(Kept::load(d.path()).is_none());
        k.save(d.path()).unwrap();
        assert_eq!(Kept::load(d.path()).unwrap(), k);
        assert_eq!(Kept::from_json("junk"), Kept::default());
    }
}
