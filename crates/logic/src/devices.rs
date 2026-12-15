//! Sync with another device and Sync through a folder for Notes (0.20.4's `NotesPhoneSync`), through Plenty Core's
//! runner (`plenty_sync::phone::runner`): the person's own notes, shared folders and templates, with their photos
//! and files (each named by its place in the notes folder, sent by its SHA-256). Records are 0.20.4's
//! (`notes::phonesync`), so a 0.20.4 phone and this one keep each other in step. Notes shared with the person, the
//! household's and ones kept on this phone only never go; a locked note goes sealed. A note too big for one page
//! stays here and is named on the Other ways to sync page.

use std::io::Read;
use std::sync::{Mutex, MutexGuard};

use notes::phonesync::{self as rules, FOLDER, NOTE, TEMPLATE};
use notes::store::NotesFolder;
use notes::sync::FileRef as NoteFile;
use plenty_store::tree::Tree;
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};

use crate::phone::Phone;
use crate::session::Session;

/// The collection, as other phones know it.
pub const COLLECTION: &str = notes::sync::NOTES;
/// The app's key.
pub const APP: &str = crate::APP;
/// The background job that syncs with your other devices and the folder.
pub const JOB: &str = crate::phone::jobs::OTHER;

/// A file's SHA-256 (base64url), known again by its size and when it changed (`known_hashes`, 0.20.4's
/// `m_<path>`), else read once.
pub fn hash_of(s: &mut Session, t: &dyn Tree, path: &str) -> Option<String> {
    let e = t.info(path)?;
    let seen = format!("{}:{}:", e.size, e.modified);
    if let Some(h) = s
        .kept
        .0
        .known_hashes
        .get(path)
        .and_then(|v| v.strip_prefix(&seen))
    {
        return Some(h.to_string());
    }
    let mut r = t.read(path).ok()?;
    let mut hasher = <sha2::Sha256 as sha2::Digest>::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = r.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        sha2::Digest::update(&mut hasher, buf.get(..n)?);
    }
    let h = plenty_crypto::encoding::b64u(&sha2::Digest::finalize(hasher));
    s.kept
        .0
        .known_hashes
        .insert(path.to_string(), format!("{seen}{h}"));
    Some(h)
}

/// A note's (or template's) photos and files as a record names them, each hashed.
pub fn files_of(s: &mut Session, t: &dyn Tree, path: &str, text: &str) -> Vec<NoteFile> {
    let mut out = Vec::new();
    for name in notes::text::linked(text) {
        let p = notes::files::path_of(path, &name);
        let Some(info) = t.info(&p) else { continue };
        if info.size == 0 || info.size > notes::files::MAX_FILE {
            continue;
        }
        let Some(hash) = hash_of(s, t, &p) else {
            continue;
        };
        out.push(NoteFile {
            kind: notes::files::mime(&name).to_string(),
            name,
            hash,
            size: info.size,
        });
    }
    out
}

/// Notes' records for the runner.
pub struct NotesRecords<'a, P: Phone + Sync> {
    session: &'a Mutex<Session>,
    phone: &'a P,
    changed: Mutex<bool>,
}

impl<'a, P: Phone + Sync> NotesRecords<'a, P> {
    /// Notes' records now.
    pub fn new(session: &'a Mutex<Session>, phone: &'a P) -> NotesRecords<'a, P> {
        NotesRecords {
            session,
            phone,
            changed: Mutex::new(false),
        }
    }

    fn s(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(o) => o,
        _ => Map::new(),
    }
}

/// Every record here, and the names of notes too big for a page.
pub fn records_of(s: &mut Session, phone: &dyn Phone) -> (Records, Vec<String>) {
    let mut out = Vec::new();
    let mut too_big = Vec::new();
    let all = s.notes(phone).unwrap_or_default();
    let t = s.tree(phone);
    let f = NotesFolder::new(t.as_ref());
    let folders = f.folders().unwrap_or_default();
    let shared_folders = s.kept.0.shares.shared_folders();
    for folder in &folders {
        if notes::sync::is_theirs(&s.kept.0.shared, folder) {
            continue;
        }
        let local = rules::folder_id(folder);
        let key = notes::names::folder_key(folder);
        if s.kept.0.shares.is_local(&key) {
            out.push((local, obj(rules::local_record("folder", folder))));
            continue;
        }
        let share = shared_folders
            .contains(folder)
            .then(|| s.kept.0.shares.share_of(&key).to_string());
        let home = s
            .kept
            .0
            .home
            .get(&rules::home::folder_key_of(folder))
            .cloned();
        out.push((
            local,
            obj(rules::folder_record(
                folder,
                share.as_deref(),
                home.as_deref(),
            )),
        ));
    }
    for n in &all {
        if notes::sync::is_theirs(&s.kept.0.shared, &n.path) {
            continue;
        }
        let local = rules::note_id(&n.path);
        if s.kept.0.shares.is_local(&n.path) {
            out.push((local, obj(rules::local_record("note", &n.path))));
            continue;
        }
        let text = f.read(&n.path);
        let files = files_of(s, t.as_ref(), &n.path, &text);
        let share = s.kept.0.shares.share_of(&n.path).to_string();
        let share = notes::shares::is_shared(Some(&share)).then_some(share);
        let home = s.kept.0.home.get(&rules::home::note_key(&n.path)).cloned();
        let rec = rules::note_record(
            &n.path,
            &text,
            s.pinned(&n.path),
            share.as_deref(),
            home.as_deref(),
            &files,
        );
        if rules::too_big(
            &rec,
            text.chars().count(),
            plenty_sync::phone::wire::PAGE_BYTES,
        ) {
            too_big.push(n.title().to_string());
            out.push((local, obj(rules::local_record("note", &n.path))));
            continue;
        }
        out.push((local, obj(rec)));
    }
    for tp in notes::templates::list(t.as_ref()).unwrap_or_default() {
        let text = f.read(&tp.path);
        let files = files_of(s, t.as_ref(), &tp.path, &text);
        let home = s
            .kept
            .0
            .home
            .get(&rules::home::template_key(&tp.path))
            .cloned();
        out.push((
            rules::template_id(&tp.path),
            obj(rules::template_record(
                &tp.path,
                &text,
                home.as_deref(),
                &files,
            )),
        ));
    }
    (out, too_big)
}

fn file_refs(data: &Map<String, Value>) -> Vec<FileRef> {
    let Some(path) = data.get("path").and_then(Value::as_str) else {
        return Vec::new();
    };
    notes::sync::files_of(&Value::Object(data.clone()))
        .into_iter()
        .map(|f| FileRef {
            name: notes::files::path_of(path, &f.name),
            hash: f.hash,
            size: i64::try_from(f.size).unwrap_or(-1),
        })
        .collect()
}

impl<P: Phone + Sync> SyncStore for NotesRecords<'_, P> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        if collection != COLLECTION {
            return Ok(Vec::new());
        }
        let mut s = self.s();
        let (recs, too_big) = records_of(&mut s, self.phone);
        let list = rules::too_big_list(&too_big);
        if s.kept.0.too_big != list {
            s.kept.0.too_big = list;
            s.save_kept(self.phone);
        }
        Ok(recs)
    }

    fn include(&self, _c: &str, local: &str, data: &Map<String, Value>) -> bool {
        rules::include(local, &Value::Object(data.clone()))
    }

    fn shared_id_of(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> Option<String> {
        rules::sync_id_of(local)
    }

    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        if collection != COLLECTION {
            return Ok(None);
        }
        let kind = data.get("kind").and_then(Value::as_str).unwrap_or("note");
        let raw = data.get("path").and_then(Value::as_str);
        let mut s = self.s();
        let phone: &dyn Phone = self.phone;
        match kind {
            "folder" => {
                let Some(path) = notes::names::safe_path(raw, false) else {
                    return Ok(None);
                };
                {
                    let t = s.tree(phone);
                    NotesFolder::new(t.as_ref())
                        .make_folder(&path)
                        .map_err(|e| e.to_string())?;
                }
                if let Some(share) = data.get("share").and_then(Value::as_str) {
                    let key = notes::names::folder_key(&path);
                    let place = s.kept.0.shares.place(&key);
                    s.kept.0.shares.set(&key, share, place);
                }
                s.save_kept(phone);
                self.mark();
                Ok(Some(rules::folder_id(&path)))
            }
            "template" => {
                let Some(path) = raw.filter(|p| rules::sendable(&rules::template_id(p))) else {
                    return Ok(None);
                };
                let text = data.get("text").and_then(Value::as_str).unwrap_or("");
                {
                    let t = s.tree(phone);
                    NotesFolder::new(t.as_ref())
                        .write(path, text)
                        .map_err(|e| e.to_string())?;
                }
                self.mark();
                Ok(Some(rules::template_id(path)))
            }
            _ => {
                let Some(path) = notes::names::safe_path(raw, true) else {
                    return Ok(None);
                };
                // the note moved on the other device: it moves here too
                if let Some(old) = local.and_then(|l| l.strip_prefix(NOTE)) {
                    if old != path && s.exists(phone, old) {
                        s.move_note(phone, old, &path).map_err(|e| e.to_string())?;
                    }
                }
                let text = data.get("text").and_then(Value::as_str).unwrap_or("");
                let before = s.read(phone, &path);
                if before != text {
                    if !before.is_empty() {
                        let _ = notes::history::History::new(&s.history_tree()).keep(
                            &path,
                            &before,
                            phone.now(),
                            true,
                        );
                    }
                    let t = s.tree(phone);
                    NotesFolder::new(t.as_ref())
                        .write(&path, text)
                        .map_err(|e| e.to_string())?;
                }
                let pinned = data.get("pinned").and_then(Value::as_bool) == Some(true);
                s.kept.0.settings.pin(&path, pinned);
                s.kept.0.made.made(&path, phone.now());
                s.save_kept(phone);
                self.mark();
                Ok(Some(rules::note_id(&path)))
            }
        }
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        if collection != COLLECTION {
            return Ok(());
        }
        let mut s = self.s();
        let phone: &dyn Phone = self.phone;
        if let Some(p) = local.strip_prefix(NOTE) {
            if s.exists(phone, p) {
                s.delete(phone, &[p.to_string()])
                    .map_err(|e| e.to_string())?;
                self.mark();
            }
        } else if let Some(p) = local.strip_prefix(TEMPLATE) {
            if s.exists(phone, p) {
                s.delete_template(phone, p).map_err(|e| e.to_string())?;
                self.mark();
            }
        } else if let Some(p) = local.strip_prefix(FOLDER) {
            if s.delete_folder(phone, p).unwrap_or(false) {
                self.mark();
            }
        }
        Ok(())
    }

    fn files(&self, _collection: &str, data: &Map<String, Value>) -> Vec<FileRef> {
        file_refs(data)
    }

    fn open_file(&self, _collection: &str, file: &FileRef) -> Option<Box<dyn Read>> {
        if !plenty_store::tree::safe(&file.name) {
            return None;
        }
        let s = self.s();
        let t = s.tree(self.phone);
        let bytes =
            plenty_store::tree::read_all(t.as_ref(), &file.name, notes::files::MAX_FILE).ok()?;
        Some(Box::new(std::io::Cursor::new(bytes)))
    }

    fn save_file(&self, _collection: &str, file: &FileRef, path: &std::path::Path) -> bool {
        if !plenty_store::tree::safe(&file.name)
            || !file.name.contains("/.attachments/") && !file.name.starts_with(".attachments/")
        {
            return false;
        }
        let s = self.s();
        let t = s.tree(self.phone);
        if t.info(&file.name).is_some() {
            return true;
        }
        let Ok(mut src) = std::fs::File::open(path) else {
            return false;
        };
        let ok = t
            .write(&file.name)
            .and_then(|mut w| std::io::copy(&mut src, &mut w).map(|_| ()))
            .is_ok();
        if ok {
            self.mark();
        }
        ok
    }
}

/// Notes' side of one sync with your other devices and the folder (Plenty Core's runner), away from the screen.
/// Afterwards, if anything changed here: the widgets, and Plenty Connect told.
#[allow(clippy::too_many_arguments)]
pub fn run<'f, P: Phone + Sync>(
    phone: &P,
    session: &Mutex<Session>,
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    joined: bool,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let now = phone.now();
    let store = NotesRecords::new(session, phone);
    let app = App {
        app: APP,
        name,
        collections: vec![COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: true,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    if ran.changed > 0 || store.did_change() {
        phone.widgets_changed();
        if joined {
            phone.run_job(crate::phone::jobs::SYNC, true);
        }
    }
    phone.log(&format!("other sync: {} changed", ran.changed));
    ran
}

/// The next background round, at the next whole interval on the clock (so paired devices meet), if anything is
/// set up.
pub fn schedule(phone: &dyn Phone, keep: &plenty_sync::phone::keep::Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = plenty_sync::phone::runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(JOB, ms / 1000);
    }
}

/// The too-big words for the Other ways to sync page, when a device is paired.
pub fn too_big_words(s: &Session, paired: bool) -> Option<String> {
    rules::too_big_words(&s.kept.0.too_big, paired)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn notes_and_their_files_go_to_the_other_device() {
        let a_dir = tempfile::tempdir().unwrap();
        let b_dir = tempfile::tempdir().unwrap();
        let fa = Fake::new(1_000, a_dir.path().to_path_buf());
        let fb = Fake::new(2_000, b_dir.path().to_path_buf());
        let mut a = Session::open(&fa);
        let p = a
            .new_note(&fa, "Work", "Plan", "x ![p](.attachments/p.jpg)")
            .unwrap();
        plenty_store::tree::write_all(a.tree(&fa).as_ref(), "Work/.attachments/p.jpg", b"JPEG")
            .unwrap();
        a.pin(&fa, std::slice::from_ref(&p), true);
        a.save_template(&fa, "Mine", "t").unwrap();
        let mut here = a.new_note(&fa, "", "Secret", "only here").unwrap();
        a.set_share(
            &fa,
            &here,
            notes::shares::PRIVATE,
            notes::shares::Place::Device,
        );
        here.clear();
        let a = Mutex::new(a);
        let b = Mutex::new(Session::open(&fb));
        let ra = NotesRecords::new(&a, &fa);
        let rb = NotesRecords::new(&b, &fb);
        let recs = ra.records(COLLECTION).unwrap();
        let sent: Vec<_> = recs
            .iter()
            .filter(|(l, d)| ra.include(COLLECTION, l, d))
            .collect();
        assert!(sent.iter().any(|(l, _)| l == "n/Work/Plan.md"));
        assert!(!sent.iter().any(|(l, _)| l == "n/Secret.md"));
        for (l, d) in &sent {
            assert_eq!(
                rb.write(COLLECTION, Some(l), d).unwrap().as_deref(),
                Some(l.as_str())
            );
        }
        let (_, data) = recs.iter().find(|(l, _)| l == "n/Work/Plan.md").unwrap();
        let files = ra.files(COLLECTION, data);
        assert_eq!(files[0].name, "Work/.attachments/p.jpg");
        let mut bytes = Vec::new();
        ra.open_file(COLLECTION, &files[0])
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        let tmp = b_dir.path().join("part");
        std::fs::write(&tmp, &bytes).unwrap();
        assert!(rb.save_file(COLLECTION, &files[0], &tmp));
        let bs = b.lock().unwrap();
        assert!(bs.exists(&fb, "Work/Plan.md"));
        assert!(bs.pinned("Work/Plan.md"));
        assert_eq!(bs.templates(&fb).len(), 1);
        assert!(bs.tree(&fb).info("Work/.attachments/p.jpg").is_some());
        drop(bs);
        rb.delete(COLLECTION, "n/Work/Plan.md").unwrap();
        assert!(!b.lock().unwrap().exists(&fb, "Work/Plan.md"));
        assert!(rb.did_change());
    }
}
