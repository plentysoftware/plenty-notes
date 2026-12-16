//! Your data (handover §7.4, §8): Choose what to export and import (the .zip in 0.20.4's layout, both ways), Bring
//! in notes (`.md`, `.txt`, `.zip`), Transfer between devices (everything, as a backup), Backups (Plenty Core's
//! schedule and page; the copy on Plenty Connect up to 48 MB, or any size where the server says so), the settings
//! file and Plenty Connect's settings copy, and What's stored.

use std::io::Cursor;

use notes::data::Part;
use notes::store::NotesFolder;
use plenty_backup::schedule::{self, Every};
use serde_json::{json, Map, Value};

use crate::keep::Kept;
use crate::phone::Phone;
use crate::session::Session;
use crate::{count, w};

/// The most a backup on Plenty Connect may be on a server that doesn't say `backup-any-size` (handover §2).
pub const CONNECT_MAX: usize = 48 * 1024 * 1024;

/// The settings file's name inside a .zip.
pub const SETTINGS_IN_ZIP: &str = notes::data::SETTINGS_FILE;

/// Settings as a settings file and the settings copy: the shared ones and Notes' two files (this phone's own keys
/// left out).
pub fn settings_json(k: &Kept) -> Value {
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(k.1.shared.to_prefs()));
    if let Value::Object(n) = k.0.settings.to_file() {
        for (key, v) in n {
            o.insert(key, v);
        }
    }
    Value::Object(o)
}

/// Takes settings from a settings file or another device's copy: every shared one but this phone's screenshots,
/// and Notes' own. Returns how many shared ones changed.
pub fn take_settings(k: &mut Kept, v: &Value) -> usize {
    let mut n = 0;
    if let Some(p) = v.get("Prefs").and_then(Value::as_object) {
        for (key, val) in p {
            let value = match val {
                Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                _ => continue,
            };
            if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
                continue;
            }
            if k.1.shared.set(key, &value) {
                n += 1;
            }
        }
    }
    k.0.settings.from_file(v);
    k.1.backup_every = if k.0.settings.daily {
        if k.1.backup_every == "OFF" {
            "DAILY".into()
        } else {
            k.1.backup_every.clone()
        }
    } else {
        "OFF".into()
    };
    n
}

/// The parts picked (Choose what to export), with the settings file when asked: a .zip in 0.20.4's layout.
pub fn export(
    s: &Session,
    phone: &dyn Phone,
    parts: &[Part],
    with_settings: bool,
) -> Result<Vec<u8>, String> {
    let t = s.tree(phone);
    let f = NotesFolder::new(t.as_ref());
    let mut extra = Vec::new();
    if with_settings {
        extra.push((
            SETTINGS_IN_ZIP.to_string(),
            settings_json(&s.kept).to_string().into_bytes(),
        ));
    }
    notes::data::zip_to(&f, &s.kept.0.made, parts, &extra, Cursor::new(Vec::new()))
        .map(Cursor::into_inner)
        .map_err(|_| w("nx_cant_make"))
}

/// Everything (notes, their photos and files, templates, the bin, settings), for Backups and Transfer between devices:
/// (name, bytes).
pub fn backup(
    s: &Session,
    phone: &dyn Phone,
    local: jiff::civil::DateTime,
) -> Result<(String, Vec<u8>), String> {
    let bytes = export(s, phone, &notes::data::EVERYTHING, true)?;
    Ok((notes::backup::file_name(local), bytes))
}

/// Brings in a file of notes (Bring in notes, Choose what to import, a backup, a transfer): a .zip (only the parts
/// in `only`, None for all of it with its settings), or one `.md` or `.txt`. What to say.
pub fn bring_in(
    s: &mut Session,
    phone: &dyn Phone,
    name: &str,
    bytes: &[u8],
    only: Option<&[Part]>,
) -> Result<String, String> {
    if notes::data::is_zip(bytes) {
        let got = {
            let t = s.tree(phone);
            notes::data::import_zip(&NotesFolder::new(t.as_ref()), Cursor::new(bytes), only)
                .map_err(|e| e.words())?
        };
        let now = phone.now();
        for (_, to) in &got.added {
            s.kept.0.made.made(to, now);
        }
        if let Some(text) = &got.settings {
            if let Ok(v) = serde_json::from_str::<Value>(text) {
                take_settings(&mut s.kept, &v);
            }
        }
        s.changed(phone);
        return Ok(got.words());
    }
    let lower = name.to_lowercase();
    let text_file =
        lower.ends_with(".md") || lower.ends_with(".txt") || lower.ends_with(".markdown");
    let text = std::str::from_utf8(bytes).map_err(|_| w("nt_import_unknown"))?;
    if !text_file && text.contains('\0') {
        return Err(w("nt_import_unknown"));
    }
    let stem = name
        .rsplit_once('.')
        .map(|(b, _)| b)
        .filter(|b| !b.is_empty());
    match s
        .add_text(phone, text, stem)
        .map_err(|_| w("notes_cant_save"))?
    {
        Some(p) => Ok(notes::data::imported_one_words(&p)),
        None => Err(w("nt_import_unknown")),
    }
}

/// Backups: how often.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.1.backup_every)
}

/// How many stay in the folder.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.1.backup_keep)
}

/// Whether a scheduled backup is due now.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let somewhere = k.0.backup_folder.is_some() || (joined && k.0.settings.to_connect);
    somewhere && schedule::due(every(k), k.0.last_backup, now_ms)
}

/// Notes how a backup went.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.0.last_backup = now_ms;
            k.0.last_problem = None;
        }
        Err(e) => k.0.last_problem = Some(e.clone()),
    }
}

/// A picked folder's name from its address.
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// The Backups page (Plenty Core's), with Notes' words for the copy on Plenty Connect.
pub fn backups_page(
    k: &Kept,
    password: bool,
    joined: bool,
    now_ms: i64,
) -> plenty_ui::settings::Page {
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: k.0.backup_folder.as_deref().map(folder_name),
        every: k.1.backup_every.clone(),
        password,
        joined,
        to_connect: k.0.settings.to_connect,
        last: k.0.last_backup,
        now: now_ms,
        problem: k.0.last_problem.clone(),
        keep: keep(k),
    });
    p.description = w("nb_desc");
    if joined {
        p.sections.push(plenty_ui::settings::make::section(
            None,
            vec![plenty_ui::settings::make::note(&w("nb_server_info"))],
        ));
    }
    p
}

/// Sets one of Backups' choices; false when it isn't one.
pub fn set_backup(k: &mut Kept, key: &str, v: &plenty_ui::settings::Value) -> bool {
    use plenty_ui::settings::Value as V;
    match (key, v) {
        ("every", V::Text(e)) => {
            k.1.backup_every = e.clone();
            k.0.settings.daily = e != "OFF";
        }
        ("keep", V::Int(n)) => k.1.backup_keep = usize::try_from(*n).ok(),
        ("to_connect", V::Bool(on)) => k.0.settings.to_connect = *on,
        _ => return false,
    }
    true
}

/// What's stored, for its dialog (counts only).
pub fn whats_stored(s: &mut Session, phone: &dyn Phone) -> String {
    let all = s.notes(phone).unwrap_or_default();
    let folders = s.folders(phone).len();
    let templates = s.templates(phone).len();
    let bin = s.bin(phone).len();
    let files: usize = all.iter().map(|n| n.files).sum();
    [
        count("nd_notes_count", all.len() as i64),
        count("nd_folders_count", folders as i64),
        count("nd_templates_count", templates as i64),
        count("nf_count", files as i64),
        format!("{} · {bin}", w("plenty_bin")),
        format!("{} · {}", w("nh_on_phone"), size_words(s.versions_size())),
    ]
    .join("\n")
}

/// A size in words ("1.2 MB", "340 KB").
pub fn size_words(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    } else if bytes >= 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn notes_go_out_and_come_back_once() {
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_000, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        s.new_note(&phone, "Work", "Plan", "# Plan\n- [ ] one")
            .unwrap();
        s.kept.0.settings.sort = notes::views::Sort::Za;
        let at = jiff::civil::date(2026, 12, 15).at(9, 30, 0, 0);
        let (name, bytes) = backup(&s, &phone, at).unwrap();
        assert_eq!(name, "plenty-notes-2026-12-15-0930.zip");
        let d2 = tempfile::tempdir().unwrap();
        let phone2 = Fake::new(2_000, d2.path().to_path_buf());
        let mut s2 = Session::open(&phone2);
        assert_eq!(
            bring_in(&mut s2, &phone2, &name, &bytes, None).unwrap(),
            "Added 1 note. Settings brought in"
        );
        assert_eq!(s2.kept.0.settings.sort, notes::views::Sort::Za);
        assert!(s2.exists(&phone2, "Work/Plan.md"));
        assert_eq!(
            bring_in(&mut s2, &phone2, "Shopping.md", b"- [ ] milk", None).unwrap(),
            "Added the note Shopping"
        );
        assert!(bring_in(&mut s2, &phone2, "x.bin", &[0xff, 0xfe, 0], None).is_err());
        assert!(whats_stored(&mut s2, &phone2).contains("2 notes"));
        let j = settings_json(&s.kept);
        assert_eq!(j["plenty_notes"]["sort"], "za");
        assert_eq!(folder_name("content://x/tree/primary%3ANotes"), "Notes");
        assert!(set_backup(
            &mut s.kept,
            "every",
            &plenty_ui::settings::Value::Text("DAILY".into())
        ));
        assert!(s.kept.0.settings.daily);
        assert!(due(&s.kept, true, 10 * 86_400_000));
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_000, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        s.new_note(&phone, "", "Kept", "kept").unwrap();
        let old = s.new_note(&phone, "", "Old", "old").unwrap();
        let gone = s.delete(&phone, std::slice::from_ref(&old)).unwrap();
        assert_eq!(s.bin(&phone).len(), 1);
        let at = jiff::civil::date(2026, 12, 15).at(9, 30, 0, 0);
        let (name, bytes) = backup(&s, &phone, at).unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let phone2 = Fake::new(2_000, d2.path().to_path_buf());
        let mut s2 = Session::open(&phone2);
        bring_in(&mut s2, &phone2, &name, &bytes, None).unwrap();
        let bin = s2.bin(&phone2);
        assert_eq!(bin.len(), 1, "the binned note is back in the bin");
        assert_eq!(bin[0].0, gone[0]);
        assert!(s2.exists(&phone2, "Kept.md"));
        assert!(!s2.exists(&phone2, &old), "and not among the notes");
    }
}
