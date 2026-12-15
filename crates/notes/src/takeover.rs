//! The takeover of 0.20.4: the rewrite has the same app ID, so the same private folder, and carries on with what
//! the old app left. **The notes folder is the data:** nothing in it is moved or rewritten; the app keeps reading
//! the folder the old app used (`files/Notes`, or the picked folder, whose permission Android keeps across the
//! update). Beside it, the old app's settings files and its own files are read once, never changed or deleted:
//!
//! | Kept by 0.20.4 | Read here |
//! |---|---|
//! | `plenty_notes` | sort, view, pins; the picked folder (`folder_tree_uri`, older `folder`), `tidied`, `templates_started` |
//! | `plenty_notes_backup` | daily, a copy on Plenty Connect (older `server`); the backup folder, last backup, last problem (older `folder`, `last`, `problem`) |
//! | `plenty_note_shares` | `shares`, `local` |
//! | `plenty_notes_sync` | `admin`, `phone_too_big` |
//! | `plenty_notes_files` | files sent (`sent_<hash>`), hashes known (`m_<path>`), `had_files`, `old_server` |
//! | `plenty_notes_home` | which device sends each note, folder and template |
//! | `plenty_notes_widgets` | which note each widget shows (`w<id>`) |
//! | `files/notes_made.json`, `household_notes.json`, `notes_sent.json`, `notes_pair_files.json` | made dates, what's shared with the person, what went up, files awaited from another device |
//! | `files/note_history/` | old versions: used where they are |
//!
//! ```
//! use notes::takeover::NOTES_DIR;
//! assert_eq!(NOTES_DIR, "Notes");
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use plenty_store::takeover::{read_left, Pref};

use crate::made::MadeDates;
use crate::settings::{Settings, BACKUP, NOTES, WIDGETS};
use crate::shares::{Shares, PREFS as SHARES};
use crate::sync::{read_shared, SharedHere, FILE_PREFS, SENT_FILE, SHARED_FILE, SYNC_PREFS};
use crate::views::{Sort, View};

/// The notes folder inside the app (`files/Notes`).
pub const NOTES_DIR: &str = "Notes";
/// Old versions inside the app (`files/note_history`).
pub const HISTORY_DIR: &str = crate::history::DIR;
/// Files awaited from another device.
pub const PAIR_FILES: &str = "notes_pair_files.json";

/// Every settings file the takeover reads.
pub const PREFS_FILES: [&str; 7] = [
    NOTES,
    BACKUP,
    SHARES,
    SYNC_PREFS,
    FILE_PREFS,
    crate::phonesync::home::PREFS,
    WIDGETS,
];

/// What 0.20.4 left, read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Taken {
    /// The settings that travel.
    pub settings: Settings,
    /// The picked notes folder's address (None: `files/Notes`).
    pub folder: Option<String>,
    /// When the attachments were last tidied.
    pub tidied: i64,
    /// The starter templates were made.
    pub templates_started: bool,
    /// The backup folder's address.
    pub backup_folder: Option<String>,
    /// When the last backup was made.
    pub last_backup: i64,
    /// How the last backup went wrong, in words.
    pub last_problem: Option<String>,
    /// Sharing and "this phone only".
    pub shares: Shares,
    /// The person is a household admin (from the last hello).
    pub admin: bool,
    /// Notes too big to send to another device (a line each).
    pub too_big: String,
    /// Hashes of files already on Plenty Connect.
    pub sent_files: Vec<String>,
    /// Hashes known by `size:modified:hash`, by path.
    pub known_hashes: BTreeMap<String, String>,
    /// Records that have sent files before.
    pub had_files: Vec<String>,
    /// When an older server last refused a big file (ms).
    pub old_server: i64,
    /// Which device sends each note, folder and template.
    pub home: BTreeMap<String, String>,
    /// Which note each widget shows, by widget id.
    pub widgets: BTreeMap<i32, String>,
    /// Made dates.
    pub made: MadeDates,
    /// What's shared with the person.
    pub shared: Vec<SharedHere>,
    /// What each of the person's notes said when it went up (id → text hash).
    pub sent: BTreeMap<String, String>,
    /// Files awaited from another device, as 0.20.4 kept them (JSON text).
    pub pair_files: Option<String>,
}

fn text(p: &BTreeMap<String, Pref>, k: &str) -> Option<String> {
    match p.get(k) {
        Some(Pref::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

fn texts(p: &BTreeMap<String, Pref>, k: &str) -> Vec<String> {
    match p.get(k) {
        Some(Pref::Texts(v)) => v.clone(),
        _ => Vec::new(),
    }
}

fn boolean(p: &BTreeMap<String, Pref>, k: &str) -> Option<bool> {
    match p.get(k) {
        Some(Pref::Bool(b)) => Some(*b),
        _ => None,
    }
}

fn long(p: &BTreeMap<String, Pref>, k: &str) -> Option<i64> {
    match p.get(k) {
        Some(Pref::Long(l)) => Some(*l),
        Some(Pref::Int(i)) => Some(i64::from(*i)),
        _ => None,
    }
}

/// What 0.20.4 left, from its settings files (by name) and its own files' texts (by name).
pub fn from_left(
    prefs: &BTreeMap<String, BTreeMap<String, Pref>>,
    files: &dyn Fn(&str) -> Option<String>,
) -> Taken {
    let empty = BTreeMap::new();
    let get = |n: &str| prefs.get(n).unwrap_or(&empty);
    let mut t = Taken::default();

    let n = get(NOTES);
    if let Some(s) = text(n, "sort") {
        t.settings.sort = Sort::from_key(&s);
    }
    if let Some(v) = text(n, "view") {
        t.settings.view = View::from_key(&v);
    }
    t.settings.pinned = texts(n, "pinned");
    t.settings.pinned.sort();
    t.folder = text(n, "folder_tree_uri").or_else(|| text(n, "folder"));
    t.tidied = long(n, "tidied").unwrap_or(0);
    t.templates_started = boolean(n, crate::templates::STARTED).unwrap_or(false);

    let b = get(BACKUP);
    t.settings.daily = boolean(b, "daily").unwrap_or(false);
    t.settings.to_connect = boolean(b, "back_up_to_connect")
        .or_else(|| boolean(b, "server"))
        .unwrap_or(true);
    t.backup_folder = text(b, "folder_tree_uri").or_else(|| text(b, "folder"));
    t.last_backup = long(b, "last_backup")
        .or_else(|| long(b, "last"))
        .unwrap_or(0);
    t.last_problem = text(b, "last_problem").or_else(|| text(b, "problem"));

    let s = get(SHARES);
    t.shares = Shares::from_prefs(text(s, "shares").as_deref(), &texts(s, "local"));

    let y = get(SYNC_PREFS);
    t.admin = boolean(y, "admin").unwrap_or(false);
    t.too_big = text(y, crate::phonesync::TOO_BIG).unwrap_or_default();

    let f = get(FILE_PREFS);
    for (k, v) in f {
        if let (Some(h), Pref::Bool(true)) = (k.strip_prefix("sent_"), v) {
            t.sent_files.push(h.to_string());
        }
        if let (Some(p), Pref::Text(s)) = (k.strip_prefix("m_"), v) {
            t.known_hashes.insert(p.to_string(), s.clone());
        }
    }
    t.had_files = texts(f, "had_files");
    t.old_server = long(f, "old_server").unwrap_or(0);

    for (k, v) in get(crate::phonesync::home::PREFS) {
        if let Pref::Text(s) = v {
            t.home.insert(k.clone(), s.clone());
        }
    }
    for (k, v) in get(WIDGETS) {
        if let (Some(id), Pref::Text(p)) = (k.strip_prefix('w').and_then(|i| i.parse().ok()), v) {
            t.widgets.insert(id, p.clone());
        }
    }

    t.made = MadeDates::from_json(&files(crate::made::FILE).unwrap_or_default());
    t.shared = read_shared(&files(SHARED_FILE).unwrap_or_default());
    let sent: serde_json::Value =
        serde_json::from_str(&files(SENT_FILE).unwrap_or_default()).unwrap_or_default();
    if let Some(o) = sent.as_object() {
        for (k, v) in o {
            if let Some(h) = v.as_str() {
                t.sent.insert(k.clone(), h.to_string());
            }
        }
    }
    t.pair_files = files(PAIR_FILES);
    t
}

/// Reads what 0.20.4 left in the app's folder (`shared_prefs/` and `files/`). Files bigger than 4 MB, missing or
/// unreadable count as not there.
pub fn read(app_dir: &Path) -> Taken {
    let left = read_left(app_dir, &PREFS_FILES);
    let files = |name: &str| {
        let p = app_dir.join("files").join(name);
        match std::fs::metadata(&p) {
            Ok(m) if m.len() <= plenty_store::takeover::MAX_BYTES as u64 => {
                std::fs::read_to_string(p).ok()
            }
            _ => None,
        }
    };
    from_left(&left.prefs, &files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, rel: &str, text: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    #[test]
    fn what_0_20_4_left_is_read() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path();
        write(
            a,
            "shared_prefs/plenty_notes.xml",
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="sort">made</string>
    <string name="view">grid</string>
    <set name="pinned"><string>Work/Plan.md</string><string>A.md</string></set>
    <string name="folder">content://com.android.externalstorage.documents/tree/primary%3ANotes</string>
    <boolean name="templates_started" value="true" />
    <long name="tidied" value="1700000000000" />
</map>"#,
        );
        write(
            a,
            "shared_prefs/plenty_notes_backup.xml",
            r#"<map><boolean name="daily" value="true" /><boolean name="server" value="false" /><long name="last" value="99" /><string name="problem">The backup folder can't be opened any more.</string></map>"#,
        );
        write(
            a,
            "shared_prefs/plenty_note_shares.xml",
            r#"<map><string name="shares">{&quot;Work/&quot;:&quot;household&quot;}</string><set name="local"><string>Diary.md</string></set></map>"#,
        );
        write(
            a,
            "shared_prefs/plenty_notes_sync.xml",
            r#"<map><boolean name="admin" value="true" /><string name="phone_too_big">Big</string></map>"#,
        );
        write(
            a,
            "shared_prefs/plenty_notes_files.xml",
            r#"<map><boolean name="sent_AAA" value="true" /><boolean name="sent_BBB" value="false" /><string name="m_a/.attachments/p.jpg">3:5:AAA</string><set name="had_files"><string>id1</string></set><long name="old_server" value="7" /></map>"#,
        );
        write(
            a,
            "shared_prefs/plenty_notes_home.xml",
            r#"<map><string name="n:A.md">home1</string></map>"#,
        );
        write(
            a,
            "shared_prefs/plenty_notes_widgets.xml",
            r#"<map><string name="w42">Work/Plan.md</string><string name="other">x</string></map>"#,
        );
        write(a, "files/notes_made.json", r#"{"A.md":5}"#);
        write(
            a,
            "files/household_notes.json",
            r#"[{"id":"n1","path":"From Emily/Tea.md","rev":3,"hash":"h","view":true,"owner":"p","share":"household"}]"#,
        );
        write(a, "files/notes_sent.json", r#"{"abc.id1":"hash22"}"#);
        let t = read(a);
        assert_eq!((t.settings.sort, t.settings.view), (Sort::Made, View::Grid));
        assert_eq!(t.settings.pinned, ["A.md", "Work/Plan.md"]);
        assert!(t.folder.as_deref().unwrap().ends_with("primary%3ANotes"));
        assert!(t.templates_started);
        assert_eq!(t.tidied, 1_700_000_000_000);
        assert!(t.settings.daily && !t.settings.to_connect);
        assert_eq!(
            (t.last_backup, t.last_problem.as_deref()),
            (99, Some("The backup folder can't be opened any more."))
        );
        assert_eq!(t.shares.effective("Work/x.md"), "household");
        assert!(t.shares.is_local("Diary.md"));
        assert!(t.admin);
        assert_eq!(t.too_big, "Big");
        assert_eq!(t.sent_files, ["AAA"]);
        assert_eq!(t.known_hashes["a/.attachments/p.jpg"], "3:5:AAA");
        assert_eq!(
            (t.had_files.clone(), t.old_server),
            (vec!["id1".to_string()], 7)
        );
        assert_eq!(t.home["n:A.md"], "home1");
        assert_eq!(t.widgets.get(&42).map(String::as_str), Some("Work/Plan.md"));
        assert_eq!(t.widgets.len(), 1);
        assert_eq!(t.made.get("A.md"), Some(5));
        assert_eq!(t.shared.len(), 1);
        assert_eq!(t.sent["abc.id1"], "hash22");
        assert_eq!(t.pair_files, None);
    }

    #[test]
    fn a_new_install_has_the_defaults() {
        let d = tempfile::tempdir().unwrap();
        let t = read(d.path());
        assert_eq!(t.settings, Settings::default());
        assert_eq!(t.folder, None);
        assert!(!t.templates_started);
    }
}
