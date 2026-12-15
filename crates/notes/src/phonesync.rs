//! Sync with another device and Sync through a folder (Settings › Plenty Connect › Other ways to sync): the
//! person's own notes, folders and templates, with their photos and files, as 0.20.4 sends them, so a 0.20.4 phone
//! and a 0.21.0 phone keep each other in step. Each record is named by its path (`n/<path>`, `f/<path>`,
//! `t/<path>`), and known on both devices by the hash of its place (`note.<id>`, `folder.<id>`, `template.<id>`):
//! the same note at the same place is one note, the last change wins, and what the other one said goes to Old
//! versions. Notes shared with the person, the household's and ones kept on this phone only never go; a locked note
//! goes sealed as it is.
//!
//! ```
//! use notes::phonesync::{note_id, sync_id_of, sendable};
//! assert_eq!(note_id("Work/Plan.md"), "n/Work/Plan.md");
//! assert!(sync_id_of("n/Work/Plan.md").unwrap().starts_with("note."));
//! assert!(sendable("n/Work/Plan.md") && !sendable("n/Work/Plan?.md"));
//! ```

use serde_json::{Map, Value};

use crate::names::{folder_key, id_of, safe_path};
use crate::sync::FileRef;
use crate::templates::DIR as TEMPLATES;
use crate::words::fill;

/// A note's local id starts with this.
pub const NOTE: &str = "n/";
/// A folder's.
pub const FOLDER: &str = "f/";
/// A template's.
pub const TEMPLATE: &str = "t/";
/// The setting listing notes too big to send (`plenty_notes_sync` › `phone_too_big`, names a line each).
pub const TOO_BIG: &str = "phone_too_big";
/// Room for what goes round a record in a page (its sync id, time and collection).
pub const SLACK: usize = 1024;

/// A note's local id.
pub fn note_id(path: &str) -> String {
    format!("{NOTE}{path}")
}

/// A folder's local id.
pub fn folder_id(path: &str) -> String {
    format!("{FOLDER}{path}")
}

/// A template's local id.
pub fn template_id(path: &str) -> String {
    format!("{TEMPLATE}{path}")
}

/// The id every device knows a record by, from its place.
pub fn sync_id_of(local: &str) -> Option<String> {
    if let Some(p) = local.strip_prefix(NOTE) {
        Some(format!("note.{}", id_of(p)))
    } else if let Some(p) = local.strip_prefix(FOLDER) {
        Some(format!("folder.{}", id_of(&folder_key(p))))
    } else {
        local
            .strip_prefix(TEMPLATE)
            .map(|p| format!("template.{}", id_of(p)))
    }
}

/// Whether the other device can keep it under the same name (else it'd come back as a second one).
pub fn sendable(local: &str) -> bool {
    if let Some(p) = local.strip_prefix(NOTE) {
        safe_path(Some(p), true).as_deref() == Some(p)
    } else if let Some(p) = local.strip_prefix(FOLDER) {
        safe_path(Some(p), false).as_deref() == Some(p)
    } else if let Some(p) = local.strip_prefix(TEMPLATE) {
        p.strip_prefix(&format!("{TEMPLATES}/"))
            .is_some_and(|n| !n.contains('/') && safe_path(Some(n), true).as_deref() == Some(n))
    } else {
        false
    }
}

fn files_into(o: &mut Map<String, Value>, files: &[FileRef]) {
    if !files.is_empty() {
        o.insert(
            "files".into(),
            Value::Array(files.iter().map(FileRef::to_json).collect()),
        );
    }
}

/// A record kept on this phone only: listed (so it isn't taken for deleted) but never sent.
pub fn local_record(kind: &str, path: &str) -> Value {
    serde_json::json!({"kind": kind, "path": path, "local": true})
}

/// A folder's record: its share when shared, and which device sends it to Plenty Connect (`home`).
pub fn folder_record(path: &str, share: Option<&str>, home: Option<&str>) -> Value {
    let mut o = Map::new();
    o.insert("kind".into(), "folder".into());
    o.insert("name".into(), plenty_store::tree::name(path).into());
    o.insert("path".into(), path.into());
    if let Some(s) = share {
        o.insert("share".into(), s.into());
    }
    if let Some(h) = home {
        o.insert("home".into(), h.into());
    }
    Value::Object(o)
}

/// A note's record.
pub fn note_record(
    path: &str,
    text: &str,
    pinned: bool,
    share: Option<&str>,
    home: Option<&str>,
    files: &[FileRef],
) -> Value {
    let mut o = Map::new();
    o.insert("kind".into(), "note".into());
    o.insert("path".into(), path.into());
    o.insert("text".into(), text.into());
    if pinned {
        o.insert("pinned".into(), true.into());
    }
    if let Some(s) = share {
        o.insert("share".into(), s.into());
    }
    if let Some(h) = home {
        o.insert("home".into(), h.into());
    }
    files_into(&mut o, files);
    Value::Object(o)
}

/// A template's record.
pub fn template_record(path: &str, text: &str, home: Option<&str>, files: &[FileRef]) -> Value {
    let mut o = Map::new();
    o.insert("kind".into(), "template".into());
    o.insert("path".into(), path.into());
    o.insert("text".into(), text.into());
    if let Some(h) = home {
        o.insert("home".into(), h.into());
    }
    files_into(&mut o, files);
    Value::Object(o)
}

/// Whether a record goes to the other device: not one kept here only, and only names it can keep.
pub fn include(local: &str, data: &Value) -> bool {
    data.get("local").is_none() && sendable(local)
}

/// Whether a record is too big for one page of the phone-to-phone sync (`page_bytes`, Plenty Core's
/// `PAGE_BYTES`), with room for its id and time. A note under a sixth of a page can't be (a character is at most 6
/// bytes in JSON), so only long ones are measured. A folder sync still takes it.
pub fn too_big(record: &Value, text_chars: usize, page_bytes: usize) -> bool {
    if text_chars * 6 + SLACK < page_bytes {
        return false;
    }
    record.to_string().len() + SLACK > page_bytes
}

/// The too-big list as kept (names sorted, a line each).
pub fn too_big_list(names: &[String]) -> String {
    let mut n = names.to_vec();
    n.sort();
    n.join("\n")
}

/// Plain words about notes too big to go to another device (they stay here; the rest syncs), from the kept list;
/// None when there are none or no device is paired.
pub fn too_big_words(kept: &str, paired: bool) -> Option<String> {
    let names: Vec<&str> = kept.split('\n').filter(|n| !n.trim().is_empty()).collect();
    match names.as_slice() {
        _ if !paired => None,
        [] => None,
        [one] => Some(fill("ns_too_big_for_phone_one", &[one])),
        [first, rest @ ..] => Some(fill(
            "ns_too_big_for_phone_more",
            &[first, &rest.len().to_string()],
        )),
    }
}

/// Which device sends each note, folder and template to Plenty Connect when two of the person's devices keep them
/// in step (`plenty_notes_home`): keys `n:<path>`, `f:<folder>/`, `t:<path>`.
pub mod home {
    use crate::names::folder_key;

    /// The settings file.
    pub const PREFS: &str = "plenty_notes_home";
    /// The key holding this device's own home name.
    pub const ME: &str = "\u{0}me";

    /// A note's key.
    pub fn note_key(path: &str) -> String {
        format!("n:{path}")
    }

    /// A folder's key.
    pub fn folder_key_of(folder: &str) -> String {
        format!("f:{}", folder_key(folder))
    }

    /// A template's key.
    pub fn template_key(path: &str) -> String {
        format!("t:{path}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_ids() {
        assert_eq!(
            sync_id_of("f/Work").unwrap(),
            format!("folder.{}", id_of("Work/"))
        );
        assert_eq!(
            sync_id_of("t/.templates/x.md").unwrap(),
            format!("template.{}", id_of(".templates/x.md"))
        );
        assert_eq!(sync_id_of("x"), None);
        assert!(sendable("t/.templates/To do.md"));
        assert!(!sendable("t/.templates/a/b.md"));
        assert!(!sendable("t/x.md"));
        assert!(sendable("f/Work/Plans") && !sendable("f/.hidden"));
        let n = note_record("a.md", "x", true, Some("household"), Some("home1"), &[]);
        assert_eq!(
            n.to_string(),
            r#"{"kind":"note","path":"a.md","text":"x","pinned":true,"share":"household","home":"home1"}"#
        );
        assert!(!include("n/a.md", &local_record("note", "a.md")));
        assert!(include("n/a.md", &n));
        assert_eq!(
            folder_record("W/P", None, None).to_string(),
            r#"{"kind":"folder","name":"P","path":"W/P"}"#
        );
        assert_eq!(
            template_record(".templates/T.md", "t", None, &[]).to_string(),
            r#"{"kind":"template","path":".templates/T.md","text":"t"}"#
        );
        assert_eq!(home::folder_key_of("Work"), "f:Work/");
    }

    #[test]
    fn too_big_for_a_page() {
        let page = 4000;
        let short = note_record("a.md", "x", false, None, None, &[]);
        assert!(!too_big(&short, 1, page));
        let long = "é".repeat(3000);
        let rec = note_record("a.md", &long, false, None, None, &[]);
        assert!(too_big(&rec, 3000, page));
        assert_eq!(too_big_list(&["b".into(), "a".into()]), "a\nb");
        assert_eq!(too_big_words("a\nb\nc", true).unwrap(), "“a” and 2 more are too big to sync with another device, so they stay on this phone only. Split them into smaller notes to sync them.");
        assert_eq!(too_big_words("a", false), None);
        assert_eq!(too_big_words("", true), None);
    }
}
