//! What's kept beside the notes folder: one file of the app's own, `files/plenty-notes/notes-app.json`, holding what
//! 0.20.4 spread over seven settings files and four files (the takeover reads those once and leaves them as they
//! are), and the app's own state ([`Own`]: the shared settings and App lock as Plenty Core keeps them for every app,
//! Plenty Connect's and Backups' choices, what went up). Old versions stay where 0.20.4 kept them
//! (`files/note_history`), and the notes folder is never touched.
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
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};

/// The app's own folder in `files/`.
pub const DIR: &str = "plenty-notes";
/// The kept file's name.
pub const FILE: &str = "notes-app.json";

/// Everything the app keeps beside the notes folder: what 0.20.4 kept, and the app's own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept(pub Taken, pub Own);

/// The app's own state, beside what 0.20.4 kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// The shared settings (look, accessibility, region, screenshots, the bin): Plenty Core's.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// First open is done (a phone that had 0.20.4 skips it).
    pub welcomed: bool,
    /// Plenty Connect: sync every so many minutes.
    pub sync_minutes: i64,
    /// When Plenty Connect last synced (ms), or 0.
    pub last_sync: i64,
    /// Plenty Connect's last problem, in words.
    pub sync_problem: Option<String>,
    /// Notes go to Plenty Connect.
    pub send_notes: bool,
    /// The settings copy goes to Plenty Connect.
    pub send_settings: bool,
    /// Backups: how often (`OFF`, `DAILY`, `WEEKLY`, Plenty Core's).
    pub backup_every: String,
    /// Backups: how many stay in the folder (None: Plenty Core's for how often).
    pub backup_keep: Option<usize>,
    /// What each of the person's own records said when it last went up (server id → hash of its data), so only
    /// changes go and a deleted note is taken off.
    pub pushed: BTreeMap<String, String>,
    /// How far the pull of things shared with the person got.
    pub since: i64,
}

impl Default for Own {
    fn default() -> Own {
        Own {
            shared: Shared::default(),
            lock: Lock::default(),
            welcomed: false,
            sync_minutes: 60,
            last_sync: 0,
            sync_problem: None,
            send_notes: true,
            send_settings: true,
            backup_every: "OFF".into(),
            backup_keep: None,
            pushed: BTreeMap::new(),
            since: 0,
        }
    }
}

impl Own {
    fn to_json(&self) -> Value {
        json!({
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "welcomed": self.welcomed,
            "sync_minutes": self.sync_minutes,
            "last_sync": self.last_sync,
            "sync_problem": self.sync_problem,
            "send_notes": self.send_notes,
            "send_settings": self.send_settings,
            "backup_every": self.backup_every,
            "backup_keep": self.backup_keep,
            "pushed": map(&self.pushed),
            "since": self.since,
        })
    }

    fn from_json(v: &Value) -> Own {
        let d = Own::default();
        let obj = |k: &str| {
            v.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let b = |k: &str, or: bool| v.get(k).and_then(Value::as_bool).unwrap_or(or);
        Own {
            shared: if v.get("Prefs").is_some() {
                Shared::from_prefs(&obj("Prefs"))
            } else {
                d.shared
            },
            lock: Lock::from_prefs(&obj("lock")),
            welcomed: b("welcomed", false),
            sync_minutes: v
                .get("sync_minutes")
                .and_then(Value::as_i64)
                .unwrap_or(d.sync_minutes),
            last_sync: v.get("last_sync").and_then(Value::as_i64).unwrap_or(0),
            sync_problem: v
                .get("sync_problem")
                .and_then(Value::as_str)
                .map(str::to_string),
            send_notes: b("send_notes", true),
            send_settings: b("send_settings", true),
            backup_every: v
                .get("backup_every")
                .and_then(Value::as_str)
                .unwrap_or("OFF")
                .to_string(),
            backup_keep: v
                .get("backup_keep")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok()),
            pushed: read_map(v.get("pushed")),
            since: v.get("since").and_then(Value::as_i64).unwrap_or(0),
        }
    }
}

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

/// The takeover's part for the app's own state: the shared settings and App lock as Plenty Core reads them for
/// every app (0.20.4's `Prefs`), first open skipped on a phone that had 0.20.4, and Back up every day as Plenty
/// Core's daily backups.
pub fn take_shared(k: &mut Kept, app_dir: &Path) {
    let left = plenty_store::takeover::read_left(app_dir, &[plenty_store::takeover::MAIN_PREFS]);
    if let Some(main) = left
        .prefs
        .get(plenty_store::takeover::MAIN_PREFS)
        .filter(|m| !m.is_empty())
    {
        let plain: Map<String, Value> = main.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
        k.1.shared = Shared::from_prefs(&plain);
        k.1.lock = Lock::from_prefs(&plain);
    }
    let had = app_dir
        .join("shared_prefs")
        .join(format!("{}.xml", notes::settings::NOTES))
        .exists()
        || app_dir
            .join("files")
            .join(notes::takeover::NOTES_DIR)
            .exists();
    k.1.welcomed = had;
    if k.0.settings.daily {
        k.1.backup_every = "DAILY".into();
    }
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
            "own": self.1.to_json(),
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
        let own = Own::from_json(&v.get("own").cloned().unwrap_or_default());
        Kept(
            Taken {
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
            },
            own,
        )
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
        let mut o = Own::default();
        o.pushed.insert("p.abc".into(), "h".into());
        o.backup_every = "DAILY".into();
        let k = Kept(t, o);
        let d = tempfile::tempdir().unwrap();
        assert!(Kept::load(d.path()).is_none());
        k.save(d.path()).unwrap();
        assert_eq!(Kept::load(d.path()).unwrap(), k);
        assert_eq!(Kept::from_json("junk"), Kept::default());
    }
}
