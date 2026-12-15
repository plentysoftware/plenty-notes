//! Plenty Connect's records for Notes (collection `notes`, protocol v1 unchanged), exactly as 0.20.4 sends and reads
//! them, and what this phone keeps about things shared with the person (`files/household_notes.json`, what each of
//! theirs said when it went up in `files/notes_sent.json`).
//!
//! - **A note:** `{title, path, text, tags, pinned, modified, locked?, files?, folder?}`. `text` is the sealed text
//!   when it's locked. `files` is `[{name, hash, size, type}]`, or `null` once a note that had files has none (the
//!   server keeps what it has when `files` is left out, so an older phone can't wipe them); a note that never had
//!   any leaves it out. `folder` is the shared folder's record id when the note is in one.
//! - **A folder:** `{kind: "folder", name, path}` (only shared folders go up). **A template:** `{kind: "template",
//!   name, path, text, files?}`, always private.
//! - Ids: the phone's prefix (12 of its id, then `.`) and [`crate::names::id_of`], [`crate::names::folder_id_of`] or
//!   [`crate::names::template_id_of`].
//!
//! ```
//! use notes::sync::{folder_record, FileRef};
//! assert_eq!(folder_record("Work/Plans").to_string(), r#"{"kind":"folder","name":"Plans","path":"Work/Plans"}"#);
//! ```

use serde_json::{json, Map, Value};

use crate::files::{safe_name, MAX_FILE};
use crate::names::{folder_of, title_of};
use crate::words::{fill, w};

/// The collection.
pub const NOTES: &str = "notes";
/// The household's notes (made on the server's web page) come down into this folder.
pub const HOUSEHOLD: &str = "Household";
/// Ids of notes put in Household or in someone's shared folder start with this (not a phone's prefix).
pub const NEW_IN_THEIRS: &str = "note_";
/// Plenty Connect at most this often by itself (10 minutes).
pub const EVERY: i64 = 10 * 60 * 1000;
/// This phone's file of things shared with the person.
pub const SHARED_FILE: &str = "household_notes.json";
/// This phone's file of what each of the person's own notes said when it went up.
pub const SENT_FILE: &str = "notes_sent.json";
/// The settings file with the admin flag and the too-big list (`plenty_notes_sync`).
pub const SYNC_PREFS: &str = "plenty_notes_sync";
/// The settings file of files sent and hashes known (`plenty_notes_files`).
pub const FILE_PREFS: &str = "plenty_notes_files";

/// A photo or file in a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRef {
    /// Its name in `.attachments`.
    pub name: String,
    /// Its SHA-256, base64url (43 long).
    pub hash: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its kind.
    pub kind: String,
}

impl FileRef {
    /// As the record holds it.
    pub fn to_json(&self) -> Value {
        json!({"name": self.name, "hash": self.hash, "size": self.size, "type": self.kind})
    }
}

/// Whether a hash is one a record may name: 43 base64url characters.
pub fn good_hash(h: &str) -> bool {
    h.len() == 43
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The files a record names, each checked: a safe name, a proper hash, at most 50 MB (others left out).
pub fn files_of(data: &Value) -> Vec<FileRef> {
    let Some(list) = data.get("files").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|f| {
            let name = safe_name(f.get("name")?.as_str()?);
            let hash = f
                .get("hash")?
                .as_str()
                .filter(|h| good_hash(h))?
                .to_string();
            let size = f.get("size").and_then(Value::as_i64).unwrap_or(-1);
            if size > MAX_FILE as i64 {
                return None;
            }
            let kind = f
                .get("type")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| crate::files::mime(&name).to_string());
            Some(FileRef {
                name,
                hash,
                size: u64::try_from(size).unwrap_or(0),
                kind,
            })
        })
        .collect()
}

fn put_files(o: &mut Map<String, Value>, files: &[FileRef], had_files: bool) {
    if !files.is_empty() {
        o.insert(
            "files".into(),
            Value::Array(files.iter().map(FileRef::to_json).collect()),
        );
    } else if had_files {
        o.insert("files".into(), Value::Null);
    }
}

/// One of the person's own notes as its record.
pub struct NoteRecord<'a> {
    /// Where it is.
    pub path: &'a str,
    /// Its text (sealed when locked).
    pub text: &'a str,
    /// Its tags.
    pub tags: &'a [String],
    /// Pinned.
    pub pinned: bool,
    /// When it last changed (ms).
    pub modified: i64,
    /// Locked.
    pub locked: bool,
    /// Its photos and files on the server.
    pub files: &'a [FileRef],
    /// It has sent files before (so none now is `null`).
    pub had_files: bool,
    /// The shared folder's record id it's in (with the phone's prefix).
    pub folder: Option<&'a str>,
}

impl NoteRecord<'_> {
    /// The record's data, in 0.20.4's key order.
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("title".into(), title_of(self.path).into());
        o.insert("path".into(), self.path.into());
        o.insert("text".into(), self.text.into());
        o.insert(
            "tags".into(),
            Value::Array(self.tags.iter().map(|t| Value::from(t.as_str())).collect()),
        );
        o.insert("pinned".into(), self.pinned.into());
        o.insert("modified".into(), self.modified.into());
        if self.locked {
            o.insert("locked".into(), true.into());
        }
        put_files(&mut o, self.files, self.had_files);
        if let Some(f) = self.folder {
            o.insert("folder".into(), f.into());
        }
        Value::Object(o)
    }
}

/// A shared folder's record.
pub fn folder_record(path: &str) -> Value {
    json!({"kind": "folder", "name": plenty_store::tree::name(path), "path": path})
}

/// A template's record (always private).
pub fn template_record(
    name: &str,
    path: &str,
    text: &str,
    files: &[FileRef],
    had_files: bool,
) -> Value {
    let mut o = Map::new();
    o.insert("kind".into(), "template".into());
    o.insert("name".into(), name.into());
    o.insert("path".into(), path.into());
    o.insert("text".into(), text.into());
    put_files(&mut o, files, had_files);
    Value::Object(o)
}

/// A change to someone else's note (or one in the household) going back up: their record's own fields kept
/// (unknown ones too), with the title, path, text, tags, lock and files from here. The path keeps their folder; a
/// note new in the household says `household: true`.
pub fn their_note(path: &str, text: &str, theirs: Option<&Value>, files: &[FileRef]) -> Value {
    let mut o = theirs
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let title = title_of(path);
    let their_path = theirs.and_then(|t| t.get("path")).and_then(Value::as_str);
    let had_files = theirs
        .and_then(|t| t.get("files"))
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    let new_path = match their_path {
        Some(p) => plenty_store::tree::join(folder_of(p), &format!("{title}.md")),
        None => path.to_string(),
    };
    o.insert("title".into(), title.into());
    o.insert("path".into(), new_path.into());
    o.insert("text".into(), text.into());
    o.insert(
        "tags".into(),
        Value::Array(
            crate::text::tags(text)
                .into_iter()
                .map(Value::from)
                .collect(),
        ),
    );
    if plenty_crypto::notelock::is_locked(text) {
        o.insert("locked".into(), true.into());
    }
    o.remove("files");
    put_files(&mut o, files, had_files);
    if theirs.is_none() {
        o.insert("household".into(), true.into());
    }
    Value::Object(o)
}

/// A record's name for people: a note's or template's title, a folder's name, else its path's last part, else the
/// id.
pub fn name_of(data: Option<&Value>, fallback: &str) -> String {
    let get = |k: &str| {
        data.and_then(|d| d.get(k))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
    };
    if let Some(n) = get("title").or_else(|| get("name")) {
        return n.to_string();
    }
    if let Some(p) = get("path") {
        let t = title_of(p);
        if !t.trim().is_empty() {
            return t.to_string();
        }
    }
    fallback.to_string()
}

/// What the server didn't keep, for the Plenty Connect page: "Not synced: “Trip”. …", or with "and 2 more" and the
/// reason most of them share. Each `(name, problem code, words)`. None when it kept everything.
pub fn not_kept_words(not_kept: &[(String, String, String)]) -> Option<String> {
    match not_kept {
        [] => None,
        [(name, _, why)] => Some(fill("ns_not_kept_one", &[name, why])),
        _ => {
            let mut counts: Vec<(&str, usize, usize)> = Vec::new();
            for (i, (_, code, _)) in not_kept.iter().enumerate() {
                match counts.iter_mut().find(|c| c.0 == code) {
                    Some(c) => c.1 += 1,
                    None => counts.push((code, 1, i)),
                }
            }
            // the reason most share (the first such, as 0.20.4's maxBy)
            let mut best = counts.first().copied().unwrap_or(("", 0, 0));
            for c in &counts {
                if c.1 > best.1 {
                    best = *c;
                }
            }
            let (name, _, why) = not_kept.get(best.2)?;
            let others = (not_kept.len() - 1).to_string();
            Some(fill("ns_not_kept_more", &[name, &others, why]))
        }
    }
}

/// Refusals that are how sharing works (a view-only note put back), never told to anyone.
pub const QUIET: &[&str] = &["view-only", "not-owner", "conflict"];

/// A note's text as kept in `notes_sent.json`: 22 of its SHA-256's base64url.
pub fn text_hash(text: &str) -> String {
    let h = plenty_crypto::encoding::b64u(&plenty_crypto::encoding::sha256(text.as_bytes()));
    h.get(..22).unwrap_or(&h).to_string()
}

/// Something shared with the person, here (one entry of `household_notes.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedHere {
    /// Its record id.
    pub id: String,
    /// Where it is on this phone.
    pub path: String,
    /// The revision last in step.
    pub rev: i64,
    /// The text's hash last in step.
    pub hash: String,
    /// View only.
    pub view: bool,
    /// Whose it is (a person's id, or `household`).
    pub owner: String,
    /// Its share string.
    pub share: String,
    /// `note` or `folder`.
    pub kind: String,
    /// The folder record it's in, if any.
    pub folder: Option<String>,
    /// The server's copy of its data, as JSON text ("" when none).
    pub data: String,
}

/// `household_notes.json` read (a list of entries as 0.20.4's kotlinx writes them; anything unreadable is empty).
pub fn read_shared(text: &str) -> Vec<SharedHere> {
    let v: Value = serde_json::from_str(text).unwrap_or_default();
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let s = |k: &str| e.get(k).and_then(Value::as_str).map(str::to_string);
                    Some(SharedHere {
                        id: s("id")?,
                        path: s("path")?,
                        rev: e.get("rev")?.as_i64()?,
                        hash: s("hash")?,
                        view: e.get("view")?.as_bool()?,
                        owner: s("owner")?,
                        share: s("share")?,
                        kind: s("kind").unwrap_or_else(|| "note".into()),
                        folder: s("folder"),
                        data: s("data").unwrap_or_default(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `household_notes.json` written as 0.20.4 writes it (defaults left out).
pub fn write_shared(list: &[SharedHere]) -> String {
    Value::Array(
        list.iter()
            .map(|s| {
                let mut o = Map::new();
                o.insert("id".into(), s.id.clone().into());
                o.insert("path".into(), s.path.clone().into());
                o.insert("rev".into(), s.rev.into());
                o.insert("hash".into(), s.hash.clone().into());
                o.insert("view".into(), s.view.into());
                o.insert("owner".into(), s.owner.clone().into());
                o.insert("share".into(), s.share.clone().into());
                if s.kind != "note" {
                    o.insert("kind".into(), s.kind.clone().into());
                }
                if let Some(f) = &s.folder {
                    o.insert("folder".into(), f.clone().into());
                }
                if !s.data.is_empty() {
                    o.insert("data".into(), s.data.clone().into());
                }
                Value::Object(o)
            })
            .collect(),
    )
    .to_string()
}

/// Whether a path is in the household's folder.
pub fn is_household(path: &str) -> bool {
    path == HOUSEHOLD || path.starts_with(&format!("{HOUSEHOLD}/"))
}

fn in_folder(path: &str, folder: &str) -> bool {
    path == folder || path.starts_with(&format!("{folder}/"))
}

/// Whether a note or folder is someone else's (shared with the person): never sent up as theirs.
pub fn is_theirs(shared: &[SharedHere], path: &str) -> bool {
    is_household(path)
        || shared.iter().any(|s| {
            if s.kind == "folder" {
                in_folder(path, &s.path)
            } else {
                s.path == path
            }
        })
}

/// Whose a note or folder is: their name (from `name_of`, a person's id → name), or None when it's the person's
/// own (`me`).
pub fn owner_of(
    shared: &[SharedHere],
    path: &str,
    me: Option<&str>,
    name_of_person: &dyn Fn(&str) -> String,
) -> Option<String> {
    let s = shared
        .iter()
        .find(|s| s.kind == "note" && s.path == path)
        .or_else(|| {
            shared
                .iter()
                .find(|s| s.kind == "folder" && in_folder(path, &s.path))
        });
    match s {
        None => is_household(path).then(|| HOUSEHOLD.to_string()),
        Some(s) if Some(s.owner.as_str()) == me => None,
        Some(s) => Some(owner_name(&s.owner, name_of_person)),
    }
}

/// A person's name for the words: "Household" for the household's, the name the server gave, or "Someone".
pub fn owner_name(owner: &str, name_of_person: &dyn Fn(&str) -> String) -> String {
    match owner {
        "household" => HOUSEHOLD.to_string(),
        o => {
            let n = name_of_person(o);
            if n.trim().is_empty() {
                w("nt_someone")
            } else {
                n
            }
        }
    }
}

/// Whether a note is view only (shared with the person, who can't change it; a note in a view-only folder too).
pub fn view_only(shared: &[SharedHere], path: &str) -> bool {
    if let Some(s) = shared.iter().find(|s| s.kind == "note" && s.path == path) {
        return s.view;
    }
    shared
        .iter()
        .any(|s| s.kind == "folder" && s.view && path.starts_with(&format!("{}/", s.path)))
}

/// Whether new notes can go in a folder: not in someone's folder the person can only view.
pub fn can_add_to(shared: &[SharedHere], folder: &str) -> bool {
    !shared
        .iter()
        .any(|s| s.kind == "folder" && s.view && in_folder(folder, &s.path))
}

/// A note or folder here renamed or moved: things shared with the person stay in step with the server's.
pub fn shared_moved(shared: &mut [SharedHere], from: &str, to: &str, folder: bool) {
    for s in shared.iter_mut() {
        if folder {
            if s.path == from {
                s.path = to.into();
            } else if let Some(rest) = s.path.strip_prefix(&format!("{from}/")) {
                s.path = format!("{to}/{rest}");
            }
        } else if s.kind == "note" && s.path == from {
            s.path = to.into();
            break;
        }
    }
}

/// The folder a shared folder comes down into: "Recipes · Sarah", or with " 2"… when that's taken by one of the
/// person's own.
pub fn their_folder(name: &str, owner: &str, mine: &[String]) -> String {
    let wanted = format!("{name} · {owner}");
    if !mine.contains(&wanted) {
        return wanted;
    }
    let mut n = 2;
    loop {
        let c = format!("{wanted} {n}");
        if !mine.contains(&c) {
            return c;
        }
        n += 1;
    }
}

/// The folder a note shared on its own comes down into: "From Sarah".
pub fn from_folder(owner: &str) -> String {
    fill("nt_from_person", &[owner])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h() -> String {
        "A".repeat(43)
    }

    #[test]
    fn records_as_0_20_4_sends_them() {
        let files = [FileRef {
            name: "p.jpg".into(),
            hash: h(),
            size: 3,
            kind: "image/jpeg".into(),
        }];
        let tags = vec!["home".to_string()];
        let r = NoteRecord {
            path: "Work/Plan.md",
            text: "x #home",
            tags: &tags,
            pinned: true,
            modified: 5,
            locked: false,
            files: &files,
            had_files: false,
            folder: Some("abcdefabcdef.fXYZ"),
        };
        assert_eq!(
            r.to_json().to_string(),
            format!(
                r#"{{"title":"Plan","path":"Work/Plan.md","text":"x #home","tags":["home"],"pinned":true,"modified":5,"files":[{{"name":"p.jpg","hash":"{}","size":3,"type":"image/jpeg"}}],"folder":"abcdefabcdef.fXYZ"}}"#,
                h()
            )
        );
        let none = NoteRecord {
            files: &[],
            had_files: true,
            folder: None,
            locked: true,
            ..r
        };
        assert_eq!(
            none.to_json().to_string(),
            r#"{"title":"Plan","path":"Work/Plan.md","text":"x #home","tags":["home"],"pinned":true,"modified":5,"locked":true,"files":null}"#
        );
        let never = NoteRecord {
            had_files: false,
            ..none
        };
        assert!(never.to_json().get("files").is_none());
        assert_eq!(
            template_record("To do", ".templates/To do.md", "t", &[], false).to_string(),
            r#"{"kind":"template","name":"To do","path":".templates/To do.md","text":"t"}"#
        );
    }

    #[test]
    fn files_from_records_are_checked() {
        let data = serde_json::json!({"files": [
            {"name": "a b.jpg", "hash": h(), "size": 3},
            {"name": "x", "hash": "short", "size": 3},
            {"name": "big", "hash": h(), "size": MAX_FILE + 1},
            {"hash": h()}
        ]});
        let f = files_of(&data);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].name.as_str(), f[0].kind.as_str()),
            ("a-b.jpg", "image/jpeg")
        );
    }

    #[test]
    fn their_notes_keep_their_folder_and_fields() {
        let theirs = serde_json::json!({"title": "Old", "path": "Recipes/Old.md", "text": "a", "extra": 1, "files": [{"name": "p.jpg"}]});
        let v = their_note("Recipes · Sarah/New.md", "b #tea", Some(&theirs), &[]);
        assert_eq!(v["path"], "Recipes/New.md");
        assert_eq!(v["extra"], 1);
        assert_eq!(v["tags"][0], "tea");
        assert!(v["files"].is_null());
        let hh = their_note("Household/Note.md", "x", None, &[]);
        assert_eq!(hh["household"], true);
        assert_eq!(hh["path"], "Household/Note.md");
    }

    #[test]
    fn words_for_what_wasnt_kept() {
        assert_eq!(not_kept_words(&[]), None);
        let one = [(
            "Trip".to_string(),
            "too-big".to_string(),
            "Too big.".to_string(),
        )];
        assert_eq!(
            not_kept_words(&one).unwrap(),
            "Not synced: “Trip”. Too big."
        );
        let many = [
            ("A".to_string(), "x".to_string(), "X.".to_string()),
            (
                "B".to_string(),
                "too-big".to_string(),
                "Too big.".to_string(),
            ),
            (
                "C".to_string(),
                "too-big".to_string(),
                "Too big.".to_string(),
            ),
        ];
        assert_eq!(
            not_kept_words(&many).unwrap(),
            "Not synced: “B” and 2 more. Too big."
        );
        assert_eq!(
            name_of(Some(&serde_json::json!({"path": "W/Plan.md"})), "id1"),
            "Plan"
        );
        assert_eq!(name_of(None, "id1"), "id1");
        assert_eq!(text_hash("x").len(), 22);
    }

    #[test]
    fn whats_shared_with_you() {
        let text = r#"[{"id":"n1","path":"From Sarah/Tea.md","rev":3,"hash":"hh","view":true,"owner":"per_sarah","share":"people:per_me=view"},
                       {"id":"f1","path":"Recipes · Sarah","rev":1,"hash":"","view":false,"owner":"per_sarah","share":"household","kind":"folder","data":"{}"}]"#;
        let mut s = read_shared(text);
        assert_eq!(s.len(), 2);
        assert_eq!(read_shared(&write_shared(&s)), s);
        assert!(write_shared(&s).contains(r#""share":"people:per_me=view"}"#));
        assert!(is_theirs(&s, "Recipes · Sarah/Soup.md"));
        assert!(is_theirs(&s, "Household/x.md"));
        assert!(!is_theirs(&s, "Mine.md"));
        assert!(view_only(&s, "From Sarah/Tea.md"));
        assert!(!view_only(&s, "Recipes · Sarah/Soup.md"));
        assert!(can_add_to(&s, "Recipes · Sarah"));
        let names = |_: &str| "Sarah".to_string();
        assert_eq!(
            owner_of(&s, "Recipes · Sarah/Soup.md", Some("per_me"), &names).as_deref(),
            Some("Sarah")
        );
        assert_eq!(
            owner_of(&s, "Household/a.md", None, &names).as_deref(),
            Some("Household")
        );
        assert_eq!(owner_of(&s, "Mine.md", None, &names), None);
        shared_moved(&mut s, "Recipes · Sarah", "Food", true);
        assert!(is_theirs(&s, "Food/Soup.md"));
        assert_eq!(
            their_folder("Recipes", "Sarah", &["Recipes · Sarah".into()]),
            "Recipes · Sarah 2"
        );
        assert_eq!(from_folder("Sarah"), "From Sarah");
        assert!(read_shared("junk").is_empty());
        assert_eq!(owner_name("per_x", &|_| " ".into()), "Someone");
    }
}
