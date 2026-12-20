//! One round with Plenty Connect (collection `notes`, protocol v1, 0.20.4's `NotesSync`):
//!
//! 0. **Restore** (before the round, [`Restore`] through Plenty Core): the person's own notes, shared folders and
//!    templates from an old install (a reinstall, a new phone) come back here first, as 0.20.4's did.
//! 1. **Down:** what changed on the server for the person: the household's notes, everyone else's notes and
//!    folders shared with them (a folder as "Recipes · Emily", a note on its own in "From Emily", the household's in
//!    Household), and changes someone made to one of the person's own shared notes. A note of theirs changed here
//!    since is kept (it goes up below); a view-only one is put back as the server has it.
//! 2. **Up, theirs:** their notes changed or deleted here, and new notes put in their folders or Household.
//! 3. **Up, the person's own:** shared folders, notes (with their photos and files, sent by hash once each) and
//!    templates (always private), only what changed since it last went up; notes deleted here are taken off.
//!    Notes kept on this phone only never go. Locked notes go sealed.
//!
//! The network is reached only through [`Server`] (plenty-sync's client on the phone, a fake in tests).

use std::collections::BTreeMap;

use notes::names::{file_name, folder_id_of, folder_of, id_of, template_id_of, title_of};
use notes::store::NotesFolder;
use notes::sync::{self as rules, FileRef, NoteRecord, SharedHere, HOUSEHOLD, NOTES};
use serde_json::{json, Value};

use crate::phone::Phone;
use crate::session::Session;

/// The server, as a round needs it.
pub trait Server {
    /// A signed call. An error's text starts with its code when the server gave one.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Sends a file (`/api/v1/files`): its hash as the server names it.
    fn upload(&self, bytes: &[u8], mime: &str) -> Result<String, String>;
    /// Fetches a file by its hash.
    fn download(&self, hash: &str) -> Result<Vec<u8>, String>;
    /// This device's id on the server.
    fn device(&self) -> Option<String>;
    /// The person's id.
    fn person(&self) -> Option<String>;
    /// A person's name from their id.
    fn name_of(&self, _person: &str) -> String {
        String::new()
    }
    /// What the server says about itself (`hello`).
    fn hello(&self) -> Option<Value> {
        None
    }
}

/// Changes asked for in one page.
pub const PAGE: usize = 1000;
/// The most pages one round takes.
pub const MAX_PAGES: usize = 50;
/// Changes in one send.
pub const BATCH: usize = 200;

fn hash(v: &str) -> String {
    rules::text_hash(v)
}

/// A record's name, for "Not synced: “…”".
fn name(data: Option<&Value>, fallback: &str) -> String {
    rules::name_of(data, fallback)
}

/// The photos and files of a note going up: each sent once (by its SHA-256), the rest named.
fn files_up(
    s: &mut Session,
    phone: &dyn Phone,
    server: &dyn Server,
    path: &str,
    text: &str,
) -> Vec<FileRef> {
    let t = s.tree(phone);
    let files = crate::devices::files_of(s, t.as_ref(), path, text);
    let mut out = Vec::new();
    for f in files {
        if !s.kept.0.sent_files.contains(&f.hash) {
            let Ok(bytes) = plenty_store::tree::read_all(
                t.as_ref(),
                &notes::files::path_of(path, &f.name),
                notes::files::MAX_FILE,
            ) else {
                continue;
            };
            match server.upload(&bytes, &f.kind) {
                Ok(h) if h == f.hash => s.kept.0.sent_files.push(f.hash.clone()),
                _ => continue,
            }
        }
        out.push(f);
    }
    out
}

/// A note's files from the server, put next to it here (ones already here are left as they are).
fn files_down(s: &mut Session, phone: &dyn Phone, server: &dyn Server, path: &str, data: &Value) {
    let t = s.tree(phone);
    for f in rules::files_of(data) {
        let p = notes::files::path_of(path, &f.name);
        if t.info(&p).is_some() {
            continue;
        }
        if let Ok(bytes) = server.download(&f.hash) {
            if bytes.len() as u64 <= notes::files::MAX_FILE
                && plenty_store::tree::write_all(t.as_ref(), &p, &bytes).is_ok()
                && !s.kept.0.sent_files.contains(&f.hash)
            {
                s.kept.0.sent_files.push(f.hash.clone());
            }
        }
    }
}

fn find<'a>(shared: &'a [SharedHere], id: &str) -> Option<&'a SharedHere> {
    shared.iter().find(|x| x.id == id)
}

fn put(shared: &mut Vec<SharedHere>, s: SharedHere) {
    shared.retain(|x| x.id != s.id);
    shared.push(s);
}

/// One change from the server.
fn handle(
    s: &mut Session,
    phone: &dyn Phone,
    server: &dyn Server,
    ch: &Value,
    prefix: Option<&str>,
    me: Option<&str>,
) {
    let id = ch.get("id").and_then(Value::as_str).unwrap_or("");
    let owner = ch.get("owner").and_then(Value::as_str).unwrap_or("");
    let share = ch.get("share").and_then(Value::as_str).unwrap_or("");
    let rev = ch.get("rev").and_then(Value::as_i64).unwrap_or(0);
    let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
    let data = ch.get("data").filter(|d| d.is_object());
    let mut shared = s.kept.0.shared.clone();
    let known = find(&shared, id).cloned();
    let mut in_your_folder: Option<String> = None;
    if Some(owner) == me && known.is_none() {
        let Some(prefix) = prefix else { return };
        if id.starts_with(prefix) {
            // one of the person's own from this phone: only a change someone else made comes down
            their_change_to_yours(s, phone, server, id, prefix, deleted, data);
            return;
        }
        let folder = data.and_then(|d| d.get("folder")).and_then(Value::as_str);
        let their_path = data.and_then(|d| d.get("path")).and_then(Value::as_str);
        if id.starts_with(rules::NEW_IN_THEIRS) {
            let in_theirs =
                folder.is_some_and(|f| find(&shared, f).is_some_and(|x| x.kind == "folder"));
            let household = data
                .and_then(|d| d.get("household"))
                .and_then(Value::as_bool)
                == Some(true);
            if deleted || data.is_none() || (!in_theirs && !household) {
                return;
            }
        } else {
            // a note someone added to one of the person's shared folders: it goes in that folder here
            match (folder, their_path) {
                (Some(f), Some(p)) if !deleted && f.starts_with(prefix) => {
                    in_your_folder = Some(folder_of(p).to_string());
                }
                _ => return,
            }
        }
    }
    let t = s.tree(phone);
    let f = NotesFolder::new(t.as_ref());
    let Some(d) = data.filter(|_| !deleted) else {
        if let Some(k) = known {
            if k.kind == "folder" {
                let _ = f.delete_folder_if_empty(&k.path, &s.kept.0.made);
            } else if f.exists(&k.path) && hash(&f.read(&k.path)) == k.hash {
                let _ = t.remove(&k.path);
                let dir = folder_of(&k.path);
                if !dir.is_empty() && dir != HOUSEHOLD {
                    let _ = f.delete_folder_if_empty(dir, &s.kept.0.made);
                }
            }
            shared.retain(|x| x.id != id);
            s.kept.0.shared = shared;
        }
        return;
    };
    let can_edit = plenty_ui::share::can_edit(Some(share), Some(owner), me);
    let view = !can_edit && !(owner == "household" && s.kept.0.admin);
    let names = |p: &str| server.name_of(p);
    let owner_name = rules::owner_name(owner, &names);
    let mine: Vec<String> = f
        .folders()
        .unwrap_or_default()
        .into_iter()
        .filter(|x| !rules::is_theirs(&shared, x))
        .collect();
    if d.get("kind").and_then(Value::as_str) == Some("folder") {
        let n = file_name(d.get("name").and_then(Value::as_str).unwrap_or("Folder"));
        let n = n.strip_suffix(".md").unwrap_or(&n).to_string();
        let wanted = rules::their_folder(&n, &owner_name, &mine);
        let mut dir = known
            .as_ref()
            .map(|k| k.path.clone())
            .unwrap_or_else(|| wanted.clone());
        if let Some(k) = &known {
            if k.path != wanted
                && !mine.contains(&wanted)
                && f.rename_folder(&k.path, &wanted, &s.kept.0.made).is_ok()
            {
                dir = wanted;
            }
        }
        let _ = f.make_folder(&dir);
        put(
            &mut shared,
            SharedHere {
                id: id.into(),
                path: dir,
                rev,
                hash: String::new(),
                view,
                owner: owner.into(),
                share: share.into(),
                kind: "folder".into(),
                folder: None,
                data: d.to_string(),
            },
        );
        s.kept.0.shared = shared;
        return;
    }
    let text = d
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let title = d
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            d.get("path")
                .and_then(Value::as_str)
                .map(|p| title_of(p).to_string())
        })
        .unwrap_or_else(|| "Note".into());
    let folder_id = d.get("folder").and_then(Value::as_str).map(str::to_string);
    let parent = folder_id
        .as_deref()
        .and_then(|fid| find(&shared, fid))
        .filter(|x| x.kind == "folder")
        .cloned();
    let household = d.get("household").and_then(Value::as_bool) == Some(true);
    let dir = if let Some(y) = in_your_folder {
        y
    } else if let Some(p) = &parent {
        let top: Value = serde_json::from_str(&p.data).unwrap_or_default();
        let top = top.get("path").and_then(Value::as_str).unwrap_or("");
        let theirs = d.get("path").and_then(Value::as_str).unwrap_or("");
        let sub = theirs
            .strip_prefix(&format!("{top}/"))
            .map(folder_of)
            .filter(|_| !top.is_empty())
            .and_then(|x| notes::names::safe_path(Some(x), false))
            .unwrap_or_default();
        if sub.is_empty() {
            p.path.clone()
        } else {
            format!("{}/{sub}", p.path)
        }
    } else if owner == "household"
        || (household && known.as_ref().is_none_or(|k| rules::is_household(&k.path)))
        || known.as_ref().is_some_and(|k| rules::is_household(&k.path))
    {
        HOUSEHOLD.to_string()
    } else {
        rules::from_folder(&owner_name)
    };
    let wanted = plenty_store::tree::join(&dir, &file_name(&title));
    let local_changed = known
        .as_ref()
        .is_some_and(|k| f.exists(&k.path) && hash(&f.read(&k.path)) != k.hash);
    if local_changed && !view {
        return;
    }
    let same = (known.is_none()
        && f.exists(&wanted)
        && !shared.iter().any(|x| x.path == wanted)
        && f.read(&wanted).trim_end() == text.trim_end())
    .then(|| wanted.clone());
    let mut path = known
        .as_ref()
        .map(|k| k.path.clone())
        .or(same)
        .unwrap_or_else(|| f.unique(&wanted));
    if let Some(k) = &known {
        if wanted != k.path {
            if f.exists(&k.path) {
                let _ = t.remove(&k.path);
            }
            path = f.unique(&wanted);
        }
    }
    if f.write(&path, &text).is_err() {
        return;
    }
    drop(t);
    files_down(s, phone, server, &path, d);
    put(
        &mut shared,
        SharedHere {
            id: id.into(),
            path,
            rev,
            hash: hash(&text),
            view,
            owner: owner.into(),
            share: share.into(),
            kind: "note".into(),
            folder: folder_id,
            data: d.to_string(),
        },
    );
    s.kept.0.shared = shared;
}

/// Someone the person shared a note with changed it: it comes down, unless it was changed here since it went up.
fn their_change_to_yours(
    s: &mut Session,
    phone: &dyn Phone,
    server: &dyn Server,
    id: &str,
    prefix: &str,
    deleted: bool,
    data: Option<&Value>,
) {
    let Some(was) = s.kept.0.sent.get(id).cloned() else {
        return;
    };
    let all = s.notes(phone).unwrap_or_default();
    let Some(note) = all
        .iter()
        .find(|n| format!("{prefix}{}", id_of(&n.path)) == id)
    else {
        return;
    };
    let path = note.path.clone();
    let local = s.read(phone, &path);
    if hash(&local) != was {
        return;
    }
    match data.filter(|_| !deleted) {
        None => {
            let _ = s.delete(phone, std::slice::from_ref(&path));
            s.kept.0.sent.remove(id);
        }
        Some(d) => {
            let Some(text) = d.get("text").and_then(Value::as_str) else {
                return;
            };
            if text == local {
                return;
            }
            let _ = notes::history::History::new(&s.history_tree()).keep(
                &path,
                &local,
                phone.now(),
                true,
            );
            {
                let t = s.tree(phone);
                let _ = NotesFolder::new(t.as_ref()).write(&path, text);
            }
            files_down(s, phone, server, &path, d);
            s.kept.0.sent.insert(id.into(), hash(text));
        }
    }
}

/// Sends changes; each result's answer, in order.
fn send(server: &dyn Server, changes: &[Value]) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for batch in changes.chunks(BATCH) {
        let answer = server.call(
            "POST",
            "/api/v1/sync",
            Some(&json!({"lastWins": true, "changes": batch})),
        )?;
        let results = answer
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for i in 0..batch.len() {
            out.push(results.get(i).cloned().unwrap_or(Value::Null));
        }
    }
    Ok(out)
}

fn problem_of(r: &Value) -> Option<(String, String)> {
    if r.get("ok").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let code = r
        .get("error")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let words = r
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| crate::w("nt_not_kept"));
    Some((code, words))
}

/// Their notes changed or deleted here, and new notes put in their folders or Household, go up.
fn theirs_up(
    s: &mut Session,
    phone: &dyn Phone,
    server: &dyn Server,
    not_kept: &mut Vec<(String, String, String)>,
) -> Result<bool, String> {
    let mut shared = s.kept.0.shared.clone();
    let mut changes = Vec::new();
    let mut order: Vec<(String, bool)> = Vec::new();
    let mut reset = false;
    let notes_here = shared
        .iter()
        .filter(|x| x.kind == "note")
        .cloned()
        .collect::<Vec<_>>();
    for x in notes_here {
        if !s.exists(phone, &x.path) {
            if !x.view {
                changes.push(json!({"c": NOTES, "id": x.id, "base": x.rev, "deleted": true}));
                order.push((x.id.clone(), true));
            }
            continue;
        }
        let text = s.read(phone, &x.path);
        if hash(&text) == x.hash {
            continue;
        }
        if x.view {
            reset = true;
            continue;
        }
        let files = files_up(s, phone, server, &x.path, &text);
        let theirs: Option<Value> = serde_json::from_str(&x.data).ok();
        let mut c = json!({"c": NOTES, "id": x.id, "base": x.rev,
            "data": rules::their_note(&x.path, &text, theirs.as_ref(), &files)});
        if x.owner == "household" {
            if let Some(o) = c.as_object_mut() {
                o.insert("owner".into(), "household".into());
            }
        }
        changes.push(c);
        order.push((x.id.clone(), false));
    }
    let known: Vec<String> = shared
        .iter()
        .filter(|x| x.kind == "note")
        .map(|x| x.path.clone())
        .collect();
    let folders: Vec<SharedHere> = shared
        .iter()
        .filter(|x| x.kind == "folder")
        .cloned()
        .collect();
    let fresh: Vec<String> = s
        .notes(phone)
        .unwrap_or_default()
        .into_iter()
        .filter(|n| !known.contains(&n.path) && rules::is_theirs(&shared, &n.path))
        .map(|n| n.path)
        .collect();
    for (i, path) in fresh.into_iter().enumerate() {
        let folder = folders
            .iter()
            .find(|f| path.starts_with(&format!("{}/", f.path)))
            .cloned();
        if folder.as_ref().is_some_and(|f| f.view) {
            continue;
        }
        let id = format!(
            "{}{}",
            rules::NEW_IN_THEIRS,
            id_of(&format!("{path}{}{i}", phone.now()))
                .get(..16)
                .unwrap_or("0")
        );
        let text = s.read(phone, &path);
        let files = files_up(s, phone, server, &path, &text);
        let data = match &folder {
            Some(f) => {
                let top: Value = serde_json::from_str(&f.data).unwrap_or_default();
                let top = top
                    .get("path")
                    .and_then(Value::as_str)
                    .unwrap_or(&f.path)
                    .to_string();
                let their_path = format!("{top}{}", path.strip_prefix(&f.path).unwrap_or(&path));
                let mut d = rules::their_note(
                    &their_path,
                    &text,
                    Some(&json!({"path": their_path})),
                    &files,
                );
                if let Some(o) = d.as_object_mut() {
                    o.insert("folder".into(), f.id.clone().into());
                }
                d
            }
            None => rules::their_note(&path, &text, None, &files),
        };
        let mut c = json!({"c": NOTES, "id": id, "data": data});
        if folder.is_none() {
            if let Some(o) = c.as_object_mut() {
                o.insert("owner".into(), "household".into());
                o.insert("share".into(), "household".into());
            }
        }
        changes.push(c);
        order.push((id.clone(), false));
        put(
            &mut shared,
            SharedHere {
                id,
                path,
                rev: 0,
                hash: String::new(),
                view: false,
                owner: folder
                    .as_ref()
                    .map(|f| f.owner.clone())
                    .unwrap_or_else(|| "household".into()),
                share: folder
                    .as_ref()
                    .map(|f| f.share.clone())
                    .unwrap_or_else(|| "household".into()),
                kind: "note".into(),
                folder: folder.map(|f| f.id),
                data: data.to_string(),
            },
        );
    }
    if !changes.is_empty() {
        let results = send(server, &changes)?;
        for ((id, was_delete), (r, c)) in order.iter().zip(results.iter().zip(changes.iter())) {
            let Some(x) = find(&shared, id).cloned() else {
                continue;
            };
            match problem_of(r) {
                None if *was_delete => shared.retain(|y| &y.id != id),
                None => {
                    let text = s.read(phone, &x.path);
                    put(
                        &mut shared,
                        SharedHere {
                            rev: r.get("rev").and_then(Value::as_i64).unwrap_or(x.rev),
                            hash: hash(&text),
                            owner: r
                                .get("owner")
                                .and_then(Value::as_str)
                                .map(str::to_string)
                                .unwrap_or(x.owner.clone()),
                            share: r
                                .get("share")
                                .and_then(Value::as_str)
                                .map(str::to_string)
                                .unwrap_or(x.share.clone()),
                            data: c
                                .get("data")
                                .map(Value::to_string)
                                .unwrap_or(x.data.clone()),
                            ..x
                        },
                    );
                }
                Some((code, words)) => {
                    if x.rev == 0 {
                        shared.retain(|y| &y.id != id);
                    } else {
                        put(
                            &mut shared,
                            SharedHere {
                                hash: String::new(),
                                ..x.clone()
                            },
                        );
                    }
                    reset = true;
                    if !rules::QUIET.contains(&code.as_str()) {
                        not_kept.push((name(c.get("data"), title_of(&x.path)), code, words));
                    }
                }
            }
        }
    }
    s.kept.0.shared = shared;
    Ok(reset)
}

/// The person's own shared folders, notes and templates go up: only what changed; deleted ones are taken off.
fn own_up(
    s: &mut Session,
    phone: &dyn Phone,
    server: &dyn Server,
    prefix: &str,
    not_kept: &mut Vec<(String, String, String)>,
) -> Result<(), String> {
    let shared = s.kept.0.shared.clone();
    let all = s.notes(phone).unwrap_or_default();
    let folders = s.folders(phone);
    let mut records: Vec<(String, Value, String, bool)> = Vec::new();
    let mut folder_ids: BTreeMap<String, String> = BTreeMap::new();
    for f in s.kept.0.shares.shared_folders() {
        let key = notes::names::folder_key(&f);
        if !folders.contains(&f) || rules::is_theirs(&shared, &f) || s.kept.0.shares.is_local(&key)
        {
            continue;
        }
        let id = folder_id_of(&f);
        folder_ids.insert(f.clone(), id.clone());
        let share = s.kept.0.shares.share_of(&key).to_string();
        records.push((id, rules::folder_record(&f), share, false));
    }
    for n in &all {
        if rules::is_theirs(&shared, &n.path) || s.kept.0.shares.is_local(&n.path) {
            continue;
        }
        let id = id_of(&n.path);
        let in_folder = s
            .kept
            .0
            .shares
            .shared_folder_of(&n.path)
            .filter(|f| folder_ids.contains_key(f));
        let text = s.read(phone, &n.path);
        let files = files_up(s, phone, server, &n.path, &text);
        let had = s.kept.0.had_files.contains(&id);
        if !files.is_empty() && !had {
            s.kept.0.had_files.push(id.clone());
        }
        let folder_ref = in_folder
            .as_ref()
            .map(|f| format!("{prefix}{}", folder_id_of(f)));
        let rec = NoteRecord {
            path: &n.path,
            text: &text,
            tags: &n.tags,
            pinned: s.pinned(&n.path),
            modified: n.modified,
            locked: n.locked,
            files: &files,
            had_files: had,
            folder: folder_ref.as_deref(),
        }
        .to_json();
        let share = match &in_folder {
            Some(f) => s
                .kept
                .0
                .shares
                .share_of(&notes::names::folder_key(f))
                .to_string(),
            None => s.kept.0.shares.share_of(&n.path).to_string(),
        };
        records.push((id, rec, share, true));
    }
    for tp in s.templates(phone) {
        let id = template_id_of(&tp.path);
        let text = s.read(phone, &tp.path);
        let files = files_up(s, phone, server, &tp.path, &text);
        let had = s.kept.0.had_files.contains(&id);
        if !files.is_empty() && !had {
            s.kept.0.had_files.push(id.clone());
        }
        records.push((
            id,
            rules::template_record(&tp.name, &tp.path, &text, &files, had),
            notes::shares::PRIVATE.to_string(),
            false,
        ));
    }
    let mut changes = Vec::new();
    let mut order: Vec<(String, Option<String>, bool, Option<Value>)> = Vec::new();
    for (id, data, share, is_note) in &records {
        let sid = format!("{prefix}{id}");
        let h = hash(&format!("{share}\n{data}"));
        if s.kept.1.pushed.get(&sid) == Some(&h) {
            continue;
        }
        changes
            .push(json!({"c": NOTES, "id": sid, "share": share, "deleted": false, "data": data}));
        order.push((sid, Some(h), *is_note, Some(data.clone())));
    }
    let here: Vec<String> = records
        .iter()
        .map(|(id, ..)| format!("{prefix}{id}"))
        .collect();
    let gone: Vec<String> = s
        .kept
        .1
        .pushed
        .keys()
        .filter(|k| k.starts_with(prefix) && !here.contains(k))
        .cloned()
        .collect();
    for sid in gone {
        changes.push(json!({"c": NOTES, "id": sid, "deleted": true}));
        order.push((sid, None, false, None));
    }
    if changes.is_empty() {
        return Ok(());
    }
    let results = send(server, &changes)?;
    for ((sid, h, is_note, data), r) in order.into_iter().zip(results.iter()) {
        let conflict = r.get("conflict").and_then(Value::as_bool) == Some(true);
        match (problem_of(r), h) {
            (None, Some(h)) => {
                s.kept.1.pushed.insert(sid.clone(), h);
                if is_note {
                    let text = data
                        .as_ref()
                        .and_then(|d| d.get("text"))
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    s.kept.0.sent.insert(sid, hash(text));
                }
            }
            (None, None) => {
                s.kept.1.pushed.remove(&sid);
                s.kept.0.sent.remove(&sid);
            }
            (Some(_), None) if conflict => {
                s.kept.1.pushed.remove(&sid);
            }
            (Some((code, words)), _) => {
                if !rules::QUIET.contains(&code.as_str()) {
                    not_kept.push((name(data.as_ref(), &sid), code, words));
                }
            }
        }
    }
    Ok(())
}

/// One whole round. The problem in words, if any (refused notes named: "Not synced: “Trip”. …").
pub fn round(
    s: &mut Session,
    phone: &dyn Phone,
    server: &dyn Server,
) -> Result<Option<String>, String> {
    if let Some(h) = server.hello() {
        let admin = h
            .get("you")
            .and_then(|y| y.get("person"))
            .and_then(|p| p.get("admin"))
            .and_then(Value::as_bool)
            == Some(true);
        s.kept.0.admin = admin;
    }
    let me = server.person();
    let prefix = server
        .device()
        .map(|d| format!("{}.", d.get(..12).unwrap_or(&d)));
    let mut not_kept = Vec::new();
    if s.kept.1.send_notes {
        // 1. down
        let mut since = s.kept.1.since;
        for _ in 0..MAX_PAGES {
            let answer = server.call(
                "GET",
                &format!("/api/v1/sync?c={NOTES}&since={since}&limit={PAGE}"),
                None,
            )?;
            for ch in answer
                .get("changes")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                handle(s, phone, server, ch, prefix.as_deref(), me.as_deref());
            }
            since = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
            s.kept.1.since = since;
            s.save_kept(phone);
            if answer.get("more").and_then(Value::as_bool) != Some(true) {
                break;
            }
        }
        // 2. up, theirs
        if theirs_up(s, phone, server, &mut not_kept)? {
            // a view-only note changed here (or a refusal): the server's copy comes back next time
            s.kept.1.since = 0;
        }
        // 3. up, the person's own
        if let Some(p) = &prefix {
            own_up(s, phone, server, p, &mut not_kept)?;
        }
    }
    s.kept.1.last_sync = phone.now();
    let problem = rules::not_kept_words(&not_kept);
    s.kept.1.sync_problem.clone_from(&problem);
    s.save_kept(phone);
    phone.widgets_changed();
    Ok(problem)
}

/// What a restored thing is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Note,
    Folder,
    Template,
}

/// One thing of the person's own planned to come back.
#[derive(Debug, Clone)]
struct Pending {
    /// The record's id on the server before the move (an old install's).
    from: String,
    /// Its id here, after this install's prefix.
    local: String,
    kind: Kind,
    path: String,
    text: String,
    data: Value,
    share: String,
    /// False when the same note is already here at the same place (nothing to write).
    write: bool,
    /// The server moved it onto this install's name.
    moved: bool,
}

/// What the restore plans, made before anything is written.
#[derive(Debug, Default)]
struct Plan {
    /// Each note's and template's text here, by path, with what's planned to come back.
    texts: BTreeMap<String, String>,
    pending: Vec<Pending>,
}

/// Your own notes, shared folders and templates back after a reinstall or on a new phone (0.20.4's restore step,
/// through Plenty Core's `Client::restore`, which runs before each sync and does nothing unless there's something
/// to take back). Each is planned here first ([`Restore::new`] looks at what's on the phone), moved on the server
/// onto this install's name by Core, and only then written ([`Restore::apply`]). A note already here at the same
/// place with the same text is the same note (nothing doubled); one with different text there is kept, and the
/// server's comes back next to it ("Shopping 2"), so nothing is lost. Nothing on the phone is changed or deleted;
/// notes kept on this phone only are left alone, and yours never go into Household or a folder someone shared.
#[derive(Debug, Default)]
pub struct Restore {
    prefix: String,
    here: std::collections::BTreeSet<String>,
    folders: Vec<String>,
    shared: Vec<SharedHere>,
    shares: notes::shares::Shares,
    plan: std::sync::Mutex<Plan>,
}

impl Restore {
    /// The restore for what's on the phone now; `prefix` is this install's (the client's `prefix()`).
    pub fn new(s: &mut Session, phone: &dyn Phone, prefix: &str) -> Restore {
        let all = s.notes(phone).unwrap_or_default();
        let templates = s.templates(phone);
        let folders = s.folders(phone);
        let mut here = std::collections::BTreeSet::new();
        let mut texts = BTreeMap::new();
        for n in &all {
            here.insert(id_of(&n.path));
            texts.insert(n.path.clone(), s.read(phone, &n.path));
        }
        for t in &templates {
            here.insert(template_id_of(&t.path));
            texts.insert(t.path.clone(), s.read(phone, &t.path));
        }
        for f in &folders {
            here.insert(folder_id_of(f));
        }
        Restore {
            prefix: prefix.to_string(),
            here,
            folders,
            shared: s.kept.0.shared.clone(),
            shares: s.kept.0.shares.clone(),
            plan: std::sync::Mutex::new(Plan {
                texts,
                pending: Vec::new(),
            }),
        }
    }

    fn plan(&self) -> std::sync::MutexGuard<'_, Plan> {
        self.plan.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Where a note or template coming back goes: its own place when that's free or holds the same text, else a
    /// free name beside it. (path, whether to write it).
    fn place(plan: &Plan, wanted: &str, text: &str) -> (String, bool) {
        match plan.texts.get(wanted) {
            None => (wanted.to_string(), true),
            Some(here) if here.trim_end() == text.trim_end() => (wanted.to_string(), false),
            Some(_) => (
                notes::names::unique(wanted, &|p| plan.texts.contains_key(p)),
                true,
            ),
        }
    }

    /// After Core's restore: everything the server moved onto this install's name is written here (photos and
    /// files fetched by their hash), with its pin and sharing. How many came back.
    pub fn apply(self, s: &mut Session, phone: &dyn Phone, server: &dyn Server) -> usize {
        let plan = self.plan.into_inner().unwrap_or_else(|e| e.into_inner());
        let mut n = 0;
        for p in plan.pending.into_iter().filter(|p| p.moved) {
            if p.kind == Kind::Folder {
                {
                    let t = s.tree(phone);
                    let _ = NotesFolder::new(t.as_ref()).make_folder(&p.path);
                }
                let key = notes::names::folder_key(&p.path);
                if notes::shares::is_shared(Some(&p.share))
                    && s.kept.0.shares.share_of(&key) == notes::shares::PRIVATE
                {
                    s.kept
                        .0
                        .shares
                        .set(&key, &p.share, notes::shares::Place::Family);
                }
                n += 1;
                continue;
            }
            if p.write {
                let t = s.tree(phone);
                if NotesFolder::new(t.as_ref())
                    .write(&p.path, &p.text)
                    .is_err()
                {
                    phone.log("notes: a restored note couldn't be written");
                    continue;
                }
                if let Some(m) = p.data.get("modified").and_then(Value::as_i64) {
                    let _ = t.set_modified(&p.path, m);
                }
            }
            files_down(s, phone, server, &p.path, &p.data);
            if p.kind == Kind::Note {
                if p.data.get("pinned").and_then(Value::as_bool) == Some(true) {
                    s.kept.0.settings.pin(&p.path, true);
                }
                let in_folder = p.data.get("folder").is_some_and(Value::is_string)
                    && s.kept.0.shares.shared_folder_of(&p.path).is_some();
                if !in_folder
                    && notes::shares::is_shared(Some(&p.share))
                    && s.kept.0.shares.share_of(&p.path) == notes::shares::PRIVATE
                {
                    s.kept
                        .0
                        .shares
                        .set(&p.path, &p.share, notes::shares::Place::Family);
                }
            }
            n += 1;
        }
        s.save_kept(phone);
        if n > 0 {
            phone.widgets_changed();
        }
        n
    }
}

impl plenty_model::source::RestoreApp for Restore {
    fn restore_collections(&self) -> Vec<String> {
        vec![NOTES.to_string()]
    }

    fn is_here(&self, _record: &plenty_model::record::Record, local_id: &str) -> bool {
        self.here.contains(local_id)
    }

    fn restore(&self, record: &plenty_model::record::Record) -> Option<String> {
        let d = record.data.as_object()?;
        let kind = d.get("kind").and_then(Value::as_str);
        let mut plan = self.plan();
        let (kind, path, text, write, local) = match kind {
            Some("folder") => {
                let path = notes::names::safe_path(d.get("path").and_then(Value::as_str), false)?;
                if rules::is_theirs(&self.shared, &path) || self.shares.is_local(&path) {
                    return None;
                }
                let write = !self.folders.contains(&path);
                let local = folder_id_of(&path);
                (Kind::Folder, path, String::new(), write, local)
            }
            Some("template") => {
                let text = d.get("text").and_then(Value::as_str)?.to_string();
                let name = d
                    .get("path")
                    .and_then(Value::as_str)
                    .map(plenty_store::tree::name);
                let name = notes::names::safe_path(name, true)?;
                let wanted = plenty_store::tree::join(notes::templates::DIR, &name);
                let (path, write) = Self::place(&plan, &wanted, &text);
                let local = template_id_of(&path);
                (Kind::Template, path, text, write, local)
            }
            _ => {
                let text = d.get("text").and_then(Value::as_str)?.to_string();
                let title = d.get("title").and_then(Value::as_str).unwrap_or("Note");
                let mut wanted =
                    notes::names::safe_path(d.get("path").and_then(Value::as_str), true)
                        .unwrap_or_else(|| file_name(title));
                // never into Household or a folder someone shared with you: yours go at the top instead
                if rules::is_theirs(&self.shared, &wanted) {
                    wanted = plenty_store::tree::name(&wanted).to_string();
                }
                if self.shares.is_local(&wanted) {
                    return None;
                }
                let (path, write) = Self::place(&plan, &wanted, &text);
                let local = id_of(&path);
                (Kind::Note, path, text, write, local)
            }
        };
        if kind != Kind::Folder {
            plan.texts.insert(path.clone(), text.clone());
        }
        plan.pending.push(Pending {
            from: record.id.clone(),
            local: local.clone(),
            kind,
            path,
            text,
            data: record.data.clone(),
            share: record.share.clone(),
            write,
            moved: false,
        });
        Some(local)
    }

    fn moved(&self, _collection: &str, id: &str, _rev: i64) {
        let mut plan = self.plan();
        if let Some(p) = plan
            .pending
            .iter_mut()
            .find(|p| !p.moved && format!("{}{}", self.prefix, p.local) == id)
        {
            p.moved = true;
        }
    }

    fn discard(&self, record: &plenty_model::record::Record, local_id: &str) {
        let mut plan = self.plan();
        if let Some(i) = plan
            .pending
            .iter()
            .position(|p| !p.moved && p.from == record.id && p.local == local_id)
        {
            let p = plan.pending.remove(i);
            if p.write && p.kind != Kind::Folder {
                plan.texts.remove(&p.path);
            }
        }
    }
}

/// Leaving Plenty Connect: what came from it stays as ordinary notes; what went up is forgotten, so a new server
/// gets everything.
pub fn left(s: &mut Session, phone: &dyn Phone) {
    s.kept.1.pushed.clear();
    s.kept.1.since = 0;
    s.kept.1.last_sync = 0;
    s.kept.1.sync_problem = None;
    s.kept.0.shared.clear();
    s.kept.0.sent.clear();
    s.kept.0.sent_files.clear();
    s.kept.0.shares.forget_shares();
    s.save_kept(phone);
}

/// The old versions Plenty Connect keeps of a note, with who made each (None when it isn't there).
pub fn versions(
    server: &dyn Server,
    s: &Session,
    path: &str,
) -> Result<Vec<notes::history::Version>, String> {
    let id = if let Some(x) = s
        .kept
        .0
        .shared
        .iter()
        .find(|x| x.kind == "note" && x.path == path)
    {
        x.id.clone()
    } else {
        let Some(d) = server.device() else {
            return Ok(Vec::new());
        };
        format!("{}.{}", d.get(..12).unwrap_or(&d), id_of(path))
    };
    let answer = server.call(
        "GET",
        &format!("/api/v1/records/{NOTES}/{id}/versions"),
        None,
    )?;
    Ok(notes::history::from_server(
        &answer,
        server.person().as_deref(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fs {
        sent: RefCell<Vec<Value>>,
        pull: RefCell<Vec<Value>>,
        files: RefCell<BTreeMap<String, Vec<u8>>>,
    }

    impl Server for Fs {
        fn call(&self, method: &str, _path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "GET" {
                let changes: Vec<Value> = self.pull.borrow_mut().drain(..).collect();
                return Ok(json!({"changes": changes, "until": 9, "more": false}));
            }
            let changes = body
                .and_then(|b| b.get("changes"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let results: Vec<Value> = changes
                .iter()
                .map(|_| json!({"ok": true, "rev": 3}))
                .collect();
            self.sent.borrow_mut().extend(changes);
            Ok(json!({"results": results}))
        }
        fn upload(&self, bytes: &[u8], _mime: &str) -> Result<String, String> {
            let h = plenty_crypto::encoding::b64u(&plenty_crypto::encoding::sha256(bytes));
            self.files.borrow_mut().insert(h.clone(), bytes.to_vec());
            Ok(h)
        }
        fn download(&self, hash: &str) -> Result<Vec<u8>, String> {
            self.files
                .borrow()
                .get(hash)
                .cloned()
                .ok_or_else(|| "gone".into())
        }
        fn device(&self) -> Option<String> {
            Some("dev123456789abc".into())
        }
        fn person(&self) -> Option<String> {
            Some("me".into())
        }
        fn name_of(&self, p: &str) -> String {
            if p == "emily" {
                "Emily".into()
            } else {
                String::new()
            }
        }
    }

    #[test]
    fn a_round_up_and_down() {
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_000, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        let p = s
            .new_note(&phone, "", "Trip", "pack ![m](.attachments/m.png)")
            .unwrap();
        plenty_store::tree::write_all(s.tree(&phone).as_ref(), ".attachments/m.png", b"PNG")
            .unwrap();
        let local = s.new_note(&phone, "", "Mine only", "x").unwrap();
        s.set_share(
            &phone,
            &local,
            notes::shares::PRIVATE,
            notes::shares::Place::Device,
        );
        let server = Fs::default();
        server.pull.borrow_mut().push(json!({
            "id": "emilydev.abc", "owner": "emily", "share": "people:me:view", "rev": 2,
            "data": {"title": "Recipes list", "path": "Recipes list.md", "text": "eggs"}
        }));
        assert_eq!(round(&mut s, &phone, &server).unwrap(), None);
        // theirs came down into "From Emily", view only
        assert!(s.exists(&phone, "From Emily/Recipes list.md"));
        assert!(notes::sync::view_only(
            &s.kept.0.shared,
            "From Emily/Recipes list.md"
        ));
        // the person's own went up with its photo, the phone-only one didn't
        let sent = server.sent.borrow().clone();
        assert_eq!(sent.len(), 1, "{sent:?}");
        assert_eq!(sent[0]["data"]["path"], "Trip.md");
        assert_eq!(sent[0]["data"]["files"][0]["name"], "m.png");
        assert_eq!(server.files.borrow().len(), 1);
        // nothing changed: nothing goes
        round(&mut s, &phone, &server).unwrap();
        assert_eq!(server.sent.borrow().len(), 1);
        // deleted here: taken off the server
        s.delete(&phone, std::slice::from_ref(&p)).unwrap();
        round(&mut s, &phone, &server).unwrap();
        let sent = server.sent.borrow().clone();
        assert_eq!(sent.last().unwrap()["deleted"], true);
        assert!(s.kept.1.pushed.is_empty());
        left(&mut s, &phone);
        assert!(s.kept.0.shared.is_empty());
    }

    fn record(id: &str, share: &str, data: Value) -> plenty_model::record::Record {
        serde_json::from_value(json!({
            "c": NOTES, "id": id, "rev": 4, "owner": "me", "share": share, "data": data
        }))
        .unwrap()
    }

    const NEW: &str = "dev_new00000.";

    /// NOTE-01: the person's own notes from an old install (a reinstall, a new phone) come back, as 0.20.4 did.
    #[test]
    fn your_own_notes_from_an_old_install_come_back() {
        use plenty_model::source::RestoreApp;
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_000, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        s.new_note(&phone, "", "Shopping", "milk").unwrap();
        let diary = s.new_note(&phone, "", "Diary", "mine").unwrap();
        s.set_share(
            &phone,
            &diary,
            notes::shares::PRIVATE,
            notes::shares::Place::Device,
        );
        let server = Fs::default();
        let png = plenty_crypto::encoding::b64u(&plenty_crypto::encoding::sha256(b"PNG"));
        server
            .files
            .borrow_mut()
            .insert(png.clone(), b"PNG".to_vec());
        let r = Restore::new(&mut s, &phone, NEW);
        let work = record(
            "dev_old00000.fwork",
            "household",
            json!({"kind": "folder", "name": "Work", "path": "Work"}),
        );
        let plan = record(
            "dev_old00000.plan",
            "household",
            json!({"title": "Plan", "path": "Work/Plan.md", "text": "the plan ![p](.attachments/p.png)",
                   "pinned": true, "modified": 5_000, "folder": "dev_new00000.fwork",
                   "files": [{"name": "p.png", "hash": png, "size": 3, "type": "image/png"}]}),
        );
        let same = record(
            "dev_old00000.same",
            "private",
            json!({"title": "Shopping", "path": "Shopping.md", "text": "milk\n"}),
        );
        let other = record(
            "dev_old00000.other",
            "private",
            json!({"title": "Shopping", "path": "Shopping.md", "text": "eggs"}),
        );
        let local = record(
            "dev_old00000.diary",
            "private",
            json!({"title": "Diary", "path": "Diary.md", "text": "old diary"}),
        );
        let house = record(
            "dev_old00000.house",
            "private",
            json!({"title": "Mine", "path": "Household/Mine.md", "text": "not theirs"}),
        );
        let template = record(
            "dev_old00000.tpl",
            "private",
            json!({"kind": "template", "name": "Week", "path": ".templates/Week.md", "text": "Mon"}),
        );
        let refused = record(
            "dev_old00000.refused",
            "private",
            json!({"title": "Refused", "path": "Refused.md", "text": "no"}),
        );
        // made again here (parents first), each with the id it takes after this install's prefix
        assert_eq!(r.restore(&work), Some(folder_id_of("Work")));
        assert_eq!(r.restore(&plan), Some(id_of("Work/Plan.md")));
        assert_eq!(r.restore(&same), Some(id_of("Shopping.md")));
        assert_eq!(r.restore(&other), Some(id_of("Shopping 2.md")));
        assert_eq!(r.restore(&local), None, "kept on this phone only");
        assert_eq!(r.restore(&house), Some(id_of("Mine.md")));
        assert_eq!(
            r.restore(&template),
            Some(template_id_of(".templates/Week.md"))
        );
        assert_eq!(r.restore(&refused), Some(id_of("Refused.md")));
        // nothing is written before the server has moved it onto this install's name
        assert!(!s.exists(&phone, "Work/Plan.md"));
        for id in [
            folder_id_of("Work"),
            id_of("Work/Plan.md"),
            id_of("Shopping.md"),
            id_of("Shopping 2.md"),
            id_of("Mine.md"),
            template_id_of(".templates/Week.md"),
        ] {
            r.moved(NOTES, &format!("{NEW}{id}"), 9);
        }
        r.discard(&refused, &id_of("Refused.md"));
        assert_eq!(r.apply(&mut s, &phone, &server), 6);
        assert_eq!(
            s.read(&phone, "Work/Plan.md"),
            "the plan ![p](.attachments/p.png)"
        );
        assert!(s.pinned("Work/Plan.md"));
        assert_eq!(s.kept.0.shares.effective("Work/Plan.md"), "household");
        assert_eq!(
            s.file(&phone, "Work/Plan.md", "p.png").as_deref(),
            Some(&b"PNG"[..])
        );
        // the same note isn't doubled; a different one at its place comes back beside it
        assert_eq!(s.read(&phone, "Shopping.md"), "milk");
        assert_eq!(s.read(&phone, "Shopping 2.md"), "eggs");
        // what's kept on this phone only is left alone; yours never go into Household
        assert_eq!(s.read(&phone, "Diary.md"), "mine");
        assert_eq!(s.read(&phone, "Mine.md"), "not theirs");
        assert!(!s.exists(&phone, "Household/Mine.md"));
        assert!(s.templates(&phone).iter().any(|t| t.name == "Week"));
        // the server said no to moving it: nothing of it here
        assert!(!s.exists(&phone, "Refused.md"));
    }

    /// NOTE-01: on the first sync after joining, what's already here counts as here (only what's missing comes back).
    #[test]
    fn what_is_here_already_is_known_to_the_restore() {
        use plenty_model::source::RestoreApp;
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_000, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        let p = s.new_note(&phone, "", "Trip", "pack").unwrap();
        let f = s.new_folder(&phone, "", "Work").unwrap();
        let r = Restore::new(&mut s, &phone, NEW);
        let any = record("dev_new00000.x", "private", json!({}));
        assert!(r.is_here(&any, &id_of(&p)));
        assert!(r.is_here(&any, &folder_id_of(&f)));
        assert!(!r.is_here(&any, &id_of("Gone.md")));
        assert_eq!(r.restore_collections(), vec![NOTES.to_string()]);
        // nothing moved: nothing written, nothing changed
        assert_eq!(r.apply(&mut s, &phone, &Fs::default()), 0);
        assert_eq!(s.read(&phone, &p), "pack");
    }
}
