//! The app's running state: what's kept, the notes folder in use, the notes opened with their passwords, and the
//! changes people make, each with everything that follows it (old versions, made dates, pins, sharing, locks, a sync
//! soon). The takeover of 0.20.4 happens on the first open after the update.
//!
//! The session owns no phone: each call that reaches the notes folder or the clock is handed one, so one session
//! serves the screens, the widgets and background work alike (kept once for the process, behind a lock).
//!
//! ```
//! use notes_logic::{fake::Fake, session::Session};
//! let d = tempfile::tempdir().unwrap();
//! let phone = Fake::new(1_000, d.path().to_path_buf());
//! let mut s = Session::open(&phone);
//! let p = s.new_note(&phone, "", "Shopping", "- [ ] milk").unwrap();
//! assert_eq!(p, "Shopping.md");
//! assert_eq!(s.notes(&phone).unwrap()[0].title(), "Shopping");
//! ```

use std::io;
use std::path::PathBuf;

use notes::history::History;
use notes::lock::OpenNotes;
use notes::names::{file_name, folder_of};
use notes::shares::Place;
use notes::store::{Note, NotesFolder};
use notes::sync::shared_moved;
use notes::templates::Template;
use plenty_crypto::notelock;
use plenty_store::tree::{DirTree, Tree};

use crate::keep::Kept;
use crate::phone::{jobs, Phone};

/// The running app.
pub struct Session {
    /// What's kept.
    pub kept: Kept,
    /// Notes opened a moment ago.
    pub open: OpenNotes,
    /// "Couldn't read the notes folder. Pick it again in Settings." when the picked folder can't be written.
    pub folder_problem: Option<String>,
    /// This open took 0.20.4's state over.
    pub took_over: bool,
    offs_seen: i32,
    dir: PathBuf,
}

/// The notes folder inside the app (`files/Notes`).
pub fn inside(phone: &dyn Phone) -> PathBuf {
    phone
        .app_dir()
        .join("files")
        .join(notes::takeover::NOTES_DIR)
}

/// What a note shows besides its text: whose it is, whether it can be changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    /// Someone else's, view only.
    pub view_only: bool,
    /// Someone else's (or the household's): their name.
    pub owner: Option<String>,
    /// Shared (the person's own, with the household or people).
    pub shared: bool,
    /// Kept on this phone only.
    pub local: bool,
}

impl Session {
    /// Opens the app: what's kept, or (the first open after 0.20.4, or a new install) the takeover, saved at once.
    pub fn open(phone: &dyn Phone) -> Session {
        let dir = phone.app_dir();
        let (kept, took_over) = match Kept::load(&dir) {
            Some(k) => (k, false),
            None => {
                let mut k = Kept(notes::takeover::read(&dir), Default::default());
                crate::keep::take_shared(&mut k, &dir);
                if k.save(&dir).is_err() {
                    phone.log("notes: the kept file couldn't be written");
                }
                (k, true)
            }
        };
        let folder_problem = match kept.0.folder.as_deref() {
            Some(a) if !phone.can_write(a) => Some(notes::words::w("notes_cant_read")),
            _ => None,
        };
        Session {
            kept,
            open: OpenNotes::default(),
            folder_problem,
            took_over,
            offs_seen: phone.screen_offs(),
            dir,
        }
    }

    /// The tree of the notes folder in use: the picked one while it can still be written, else the one inside the
    /// app.
    pub fn tree<'a>(&self, phone: &'a dyn Phone) -> Box<dyn Tree + 'a> {
        if self.folder_problem.is_none() {
            if let Some(a) = self.kept.0.folder.as_deref() {
                if let Some(t) = phone.picked(a) {
                    return t;
                }
            }
        }
        Box::new(DirTree::new(&inside(phone)))
    }

    /// Old versions on this phone.
    pub fn history_tree(&self) -> DirTree {
        DirTree::new(&self.dir.join("files").join(notes::takeover::HISTORY_DIR))
    }

    /// Saves what's kept.
    pub fn save_kept(&self, phone: &dyn Phone) {
        if self.kept.save(&self.dir).is_err() {
            phone.log("notes: the kept file couldn't be written");
        }
    }

    /// Something changed: kept, the widgets drawn again, a sync soon.
    pub fn changed(&self, phone: &dyn Phone) {
        self.save_kept(phone);
        phone.widgets_changed();
        phone.run_job(jobs::SYNC, true);
    }

    /// The person picked a folder for notes (None: back to the one inside the app). Notes made before stay where
    /// they were.
    pub fn set_folder(&mut self, phone: &dyn Phone, address: Option<String>) {
        self.folder_problem = match address.as_deref() {
            Some(a) if !phone.can_write(a) => Some(notes::words::w("notes_cant_read")),
            _ => None,
        };
        self.kept.0.folder = address;
        self.save_kept(phone);
        phone.widgets_changed();
    }

    /// Every note, learning made dates for new ones (saved when they changed).
    pub fn notes(&mut self, phone: &dyn Phone) -> io::Result<Vec<Note>> {
        let t = self.tree(phone);
        let f = NotesFolder::new(t.as_ref());
        let all = f.all(&self.kept.0.made)?;
        let seen: Vec<(String, i64)> = all.iter().map(|n| (n.path.clone(), n.modified)).collect();
        if self.kept.0.made.learn(&seen) {
            self.save_kept(phone);
            return f.all(&self.kept.0.made);
        }
        Ok(all)
    }

    /// The folders, nested ones as `Work/Plans`.
    pub fn folders(&self, phone: &dyn Phone) -> Vec<String> {
        let t = self.tree(phone);
        NotesFolder::new(t.as_ref()).folders().unwrap_or_default()
    }

    /// A note's text as it is in the folder (sealed, when locked).
    pub fn read(&self, phone: &dyn Phone, path: &str) -> String {
        let t = self.tree(phone);
        NotesFolder::new(t.as_ref()).read(path)
    }

    /// Whether a note is there.
    pub fn exists(&self, phone: &dyn Phone, path: &str) -> bool {
        let t = self.tree(phone);
        NotesFolder::new(t.as_ref()).exists(path)
    }

    /// One note's card, or None when it isn't there.
    pub fn note(&self, phone: &dyn Phone, path: &str) -> Option<Note> {
        let t = self.tree(phone);
        NotesFolder::new(t.as_ref()).note(path, &self.kept.0.made)
    }

    /// The first open: the five starter templates, once.
    pub fn start_templates(&mut self, phone: &dyn Phone) -> io::Result<()> {
        if self.kept.0.templates_started {
            return Ok(());
        }
        {
            let t = self.tree(phone);
            notes::templates::start(&NotesFolder::new(t.as_ref()))?;
        }
        self.kept.0.templates_started = true;
        self.save_kept(phone);
        Ok(())
    }

    /// A new note in a folder ("" at the top) with a title ("Untitled" when empty) and text; its path.
    pub fn new_note(
        &mut self,
        phone: &dyn Phone,
        folder: &str,
        title: &str,
        text: &str,
    ) -> io::Result<String> {
        let path = {
            let t = self.tree(phone);
            let f = NotesFolder::new(t.as_ref());
            let path = f.unique(&plenty_store::tree::join(folder, &file_name(title)));
            f.write(&path, text)?;
            path
        };
        self.kept.0.made.made(&path, phone.now());
        self.changed(phone);
        Ok(path)
    }

    /// Saves a note's text (writing stopped for 1.5 seconds, or leaving it): what it said until now is kept as an
    /// old version (at most every 10 minutes). A locked note is saved sealed with its key.
    pub fn save(&mut self, phone: &dyn Phone, path: &str, text: &str) -> io::Result<()> {
        let now = phone.now();
        let t = self.tree(phone);
        let f = NotesFolder::new(t.as_ref());
        let before = f.read(path);
        let out = match self.open.remembered(path, now) {
            Some(k) if notelock::is_locked(&before) => {
                notelock::seal(text, &k, &notes::lock::notice())
                    .map_err(|e| io::Error::other(e.to_string()))?
            }
            _ if notelock::is_locked(&before) => {
                // closed meanwhile: never written over with the open text
                return Err(io::Error::other(notes::words::w("nf_locked_meanwhile")));
            }
            _ => text.to_string(),
        };
        if out == before {
            return Ok(());
        }
        if !before.is_empty() {
            History::new(&self.history_tree()).keep(path, &before, now, false)?;
        }
        f.write(path, &out)?;
        drop(t);
        self.kept.0.made.made(path, now);
        self.changed(phone);
        Ok(())
    }

    /// Renames or moves a note; its new path. Its photos and files, pin, sharing, made date, old versions and open
    /// lock go with it.
    pub fn move_note(&mut self, phone: &dyn Phone, from: &str, to: &str) -> io::Result<String> {
        let got = {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref()).move_note(from, to)?
        };
        let k = &mut self.kept.0;
        k.settings.moved(from, &got);
        k.shares.moved(from, &got);
        k.made.moved(from, &got);
        shared_moved(&mut k.shared, from, &got, false);
        for p in k.widgets.values_mut() {
            if p == from {
                p.clone_from(&got);
            }
        }
        self.open.moved(from, &got);
        History::new(&self.history_tree()).moved(from, &got)?;
        self.changed(phone);
        Ok(got)
    }

    /// Renames a note (its title typed at the top of its page): its new path, in the same folder.
    pub fn rename(&mut self, phone: &dyn Phone, path: &str, title: &str) -> io::Result<String> {
        let wanted = plenty_store::tree::join(folder_of(path), &file_name(title));
        if wanted == path {
            return Ok(path.to_string());
        }
        self.move_note(phone, path, &wanted)
    }

    /// Moves notes to a folder ("" the top); their new paths.
    pub fn move_to(
        &mut self,
        phone: &dyn Phone,
        paths: &[String],
        folder: &str,
    ) -> io::Result<Vec<String>> {
        let mut out = Vec::new();
        for p in paths {
            let to = plenty_store::tree::join(folder, plenty_store::tree::name(p));
            out.push(if folder_of(p) == folder {
                p.clone()
            } else {
                self.move_note(phone, p, &to)?
            });
        }
        Ok(out)
    }

    /// Pins or unpins notes (selecting, or the note's Pin).
    pub fn pin(&mut self, phone: &dyn Phone, paths: &[String], on: bool) {
        for p in paths {
            self.kept.0.settings.pin(p, on);
        }
        self.changed(phone);
    }

    /// Whether a note is pinned.
    pub fn pinned(&self, path: &str) -> bool {
        self.kept.0.settings.pinned.iter().any(|p| p == path)
    }

    /// Deletes notes to the bin with their photos and files ("Moved to the bin · Undo"); the bin's names, for Undo.
    pub fn delete(&mut self, phone: &dyn Phone, paths: &[String]) -> io::Result<Vec<String>> {
        let now = phone.now();
        let mut names = Vec::new();
        {
            let t = self.tree(phone);
            let f = NotesFolder::new(t.as_ref());
            for p in paths {
                names.push(f.trash(p, now, &self.kept.0.made)?);
            }
        }
        for p in paths {
            self.kept.0.settings.pin(p, false);
            self.open.forget(p);
        }
        self.changed(phone);
        Ok(names)
    }

    /// The notes in the bin, newest first: (its name in the bin, when it was deleted). Ones over 30 days go.
    pub fn bin(&self, phone: &dyn Phone) -> Vec<(String, i64)> {
        let t = self.tree(phone);
        NotesFolder::new(t.as_ref())
            .trashed(phone.now())
            .unwrap_or_default()
    }

    /// Empties the bin (behind its question).
    pub fn empty_bin(&mut self, phone: &dyn Phone) -> io::Result<()> {
        {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref()).empty_trash()?;
        }
        self.changed(phone);
        Ok(())
    }

    /// Brings notes back from the bin (Undo, or Bring it back); where each went.
    pub fn bring_back(&mut self, phone: &dyn Phone, names: &[String]) -> io::Result<Vec<String>> {
        let shared = self.kept.0.shared.clone();
        let mut out = Vec::new();
        {
            let t = self.tree(phone);
            let f = NotesFolder::new(t.as_ref());
            for n in names {
                out.push(f.restore(n, &|d| notes::sync::can_add_to(&shared, d))?);
            }
        }
        self.changed(phone);
        Ok(out)
    }

    /// Opens a locked note with its password: its text, the key kept for 5 minutes. Slow on purpose.
    pub fn unlock(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        password: &str,
    ) -> Result<String, String> {
        let text = self.read(phone, path);
        let key = notelock::key_for(&text, password).map_err(|_| notes::words::w("nl_wrong"))?;
        let open = notelock::open(&text, &key).map_err(|_| notes::words::w("nl_wrong"))?;
        self.open.remember(path, key, phone.now());
        Ok(open)
    }

    /// A locked note's text, when it's open (None: it asks for its password).
    pub fn opened(&mut self, phone: &dyn Phone, path: &str) -> Option<String> {
        let key = self.open.remembered(path, phone.now())?;
        notelock::open(&self.read(phone, path), &key).ok()
    }

    fn seal_files(
        &self,
        phone: &dyn Phone,
        path: &str,
        text: &str,
        key: &notelock::NoteKey,
        old: Option<&notelock::NoteKey>,
    ) -> Result<(), String> {
        let t = self.tree(phone);
        for name in notes::text::linked(text) {
            if let Ok(Some(bytes)) = notes::files::read(t.as_ref(), path, &name, old) {
                let s = notelock::seal_bytes(&bytes, key).map_err(|e| e.to_string())?;
                plenty_store::tree::write_all(t.as_ref(), &notes::files::path_of(path, &name), &s)
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    /// Locks a note with a new password (and its photos and files with it). Slow on purpose.
    pub fn lock(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        password: &str,
        again: &str,
    ) -> Result<(), String> {
        if let Some(p) = notes::lock::password_problem(password, again) {
            return Err(p);
        }
        self.lock_with(phone, path, notelock::new_key(password))
    }

    /// Locks a note with a key already made from its new password (made away from the screen: it's slow).
    pub fn lock_with(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        key: notelock::NoteKey,
    ) -> Result<(), String> {
        let text = self.read(phone, path);
        if notelock::is_locked(&text) {
            return Err(notes::words::w("nl_locked_short"));
        }
        let sealed =
            notelock::seal(&text, &key, &notes::lock::notice()).map_err(|e| e.to_string())?;
        self.seal_files(phone, path, &text, &key, None)?;
        {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref())
                .write(path, &sealed)
                .map_err(|e| e.to_string())?;
        }
        self.open.remember(path, key, phone.now());
        self.changed(phone);
        Ok(())
    }

    /// Changes an open locked note's password (its photos and files sealed again with the new one).
    pub fn change_password(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        password: &str,
        again: &str,
    ) -> Result<(), String> {
        if let Some(p) = notes::lock::password_problem(password, again) {
            return Err(p);
        }
        self.change_with(phone, path, notelock::new_key(password))
    }

    /// Changes an open locked note's password to a key already made from the new one.
    pub fn change_with(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        key: notelock::NoteKey,
    ) -> Result<(), String> {
        let Some(old) = self.open.remembered(path, phone.now()) else {
            return Err(notes::words::w("nl_wrong"));
        };
        let raw = self.read(phone, path);
        let text = notelock::open(&raw, &old).map_err(|_| notes::words::w("nl_wrong"))?;
        let sealed =
            notelock::seal(&text, &key, &notes::lock::notice()).map_err(|e| e.to_string())?;
        self.seal_files(phone, path, &text, &key, Some(&old))?;
        {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref())
                .write(path, &sealed)
                .map_err(|e| e.to_string())?;
        }
        self.open.remember(path, key, phone.now());
        self.changed(phone);
        Ok(())
    }

    /// Opens a locked note with a key already made from its password: its text, the key kept for 5 minutes.
    pub fn unlock_with(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        key: notelock::NoteKey,
    ) -> Result<String, String> {
        let text = self.read(phone, path);
        let open = notelock::open(&text, &key).map_err(|_| notes::words::w("nl_wrong"))?;
        self.open.remember(path, key, phone.now());
        Ok(open)
    }

    /// Takes the lock off an open locked note: plain text again, and its photos and files too.
    pub fn remove_lock(&mut self, phone: &dyn Phone, path: &str) -> Result<String, String> {
        let Some(key) = self.open.remembered(path, phone.now()) else {
            return Err(notes::words::w("nl_wrong"));
        };
        let raw = self.read(phone, path);
        let text = notelock::open(&raw, &key).map_err(|_| notes::words::w("nl_wrong"))?;
        {
            let t = self.tree(phone);
            for name in notes::text::linked(&text) {
                if let Ok(Some(bytes)) = notes::files::read(t.as_ref(), path, &name, Some(&key)) {
                    plenty_store::tree::write_all(
                        t.as_ref(),
                        &notes::files::path_of(path, &name),
                        &bytes,
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            NotesFolder::new(t.as_ref())
                .write(path, &text)
                .map_err(|e| e.to_string())?;
        }
        self.open.forget(path);
        self.changed(phone);
        Ok(text)
    }

    /// Closes one open locked note now (Lock options › Close it now).
    pub fn close_now(&mut self, path: &str) {
        self.open.forget(path);
    }

    /// Closes every open locked note (Privacy and security › Close open locked notes).
    pub fn close_all(&mut self) {
        self.open.forget_all();
    }

    /// A photo or file of a note, opened (with the note's key when it's locked and open).
    pub fn file(&mut self, phone: &dyn Phone, path: &str, name: &str) -> Option<Vec<u8>> {
        let key = self.open.remembered(path, phone.now());
        let t = self.tree(phone);
        notes::files::read(t.as_ref(), path, name, key.as_ref())
            .ok()
            .flatten()
    }

    /// Adds a photo or file to a note (made ready by `notes::files::prepare`): the Markdown to put in its text.
    pub fn add_file(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<notes::files::Added, String> {
        let locked = notelock::is_locked(&self.read(phone, path));
        let key = self.open.remembered(path, phone.now());
        if locked && key.is_none() {
            return Err(notes::words::w("nf_locked_meanwhile"));
        }
        let t = self.tree(phone);
        notes::files::save(t.as_ref(), path, name, bytes, key.as_ref()).map_err(|e| e.words())
    }

    /// Takes a photo or file out of a note: the file is deleted (behind its question) and its link taken out of
    /// the text; the note's new text.
    pub fn remove_file(
        &mut self,
        phone: &dyn Phone,
        path: &str,
        name: &str,
        text: &str,
    ) -> io::Result<String> {
        {
            let t = self.tree(phone);
            notes::files::remove(t.as_ref(), path, name)?;
        }
        let link = format!("{}/{}", notes::text::ATTACHMENTS, name);
        let kept: Vec<&str> = text
            .split('\n')
            .filter(|l| !(l.contains(&link) && l.trim_start().starts_with(['!', '['])))
            .collect();
        Ok(kept.join("\n"))
    }

    /// Whether a note's folder takes new notes (not someone else's view-only folder).
    pub fn can_add_to(&self, folder: &str) -> bool {
        notes::sync::can_add_to(&self.kept.0.shared, folder)
    }

    /// A note's standing: someone else's (view only or not), shared, this phone only.
    pub fn standing(
        &self,
        path: &str,
        me: Option<&str>,
        name_of: &dyn Fn(&str) -> String,
    ) -> Standing {
        let k = &self.kept.0;
        Standing {
            view_only: notes::sync::view_only(&k.shared, path),
            owner: notes::sync::owner_of(&k.shared, path, me, name_of),
            shared: notes::shares::is_shared(Some(&k.shares.effective(path))),
            local: k.shares.is_local(path),
        }
    }

    /// Sets how a note (or a folder, by its key `Work/`) is shared and where it's kept.
    pub fn set_share(&mut self, phone: &dyn Phone, key: &str, share: &str, place: Place) {
        self.kept.0.shares.set(key, share, place);
        self.changed(phone);
    }

    /// A new folder (inside `parent`, "" at the top); its path.
    pub fn new_folder(
        &mut self,
        phone: &dyn Phone,
        parent: &str,
        name: &str,
    ) -> io::Result<String> {
        let clean = file_name(name);
        let clean = clean.strip_suffix(".md").unwrap_or(&clean);
        let path = plenty_store::tree::join(parent, clean);
        {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref()).make_folder(&path)?;
        }
        self.changed(phone);
        Ok(path)
    }

    /// Renames a folder: everything in it, pins, sharing, made dates and old versions follow; its new path.
    pub fn rename_folder(
        &mut self,
        phone: &dyn Phone,
        from: &str,
        name: &str,
    ) -> io::Result<String> {
        let clean = file_name(name);
        let clean = clean.strip_suffix(".md").unwrap_or(&clean).to_string();
        let to = plenty_store::tree::join(folder_of(from), &clean);
        if to == from {
            return Ok(to);
        }
        let moved = {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref()).rename_folder(from, &to, &self.kept.0.made)?
        };
        let history = self.history_tree();
        let k = &mut self.kept.0;
        for (p, np) in &moved {
            k.settings.moved(p, np);
            k.made.moved(p, np);
            self.open.moved(p, np);
            let _ = History::new(&history).moved(p, np);
        }
        k.shares.folder_moved(from, &to);
        shared_moved(&mut k.shared, from, &to, true);
        self.changed(phone);
        Ok(to)
    }

    /// Deletes an empty folder: true when it went ("Move or delete the notes in it first" otherwise).
    pub fn delete_folder(&mut self, phone: &dyn Phone, path: &str) -> io::Result<bool> {
        let gone = {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref()).delete_folder_if_empty(path, &self.kept.0.made)?
        };
        if gone {
            self.changed(phone);
        }
        Ok(gone)
    }

    /// The templates, by name.
    pub fn templates(&self, phone: &dyn Phone) -> Vec<Template> {
        let t = self.tree(phone);
        notes::templates::list(t.as_ref()).unwrap_or_default()
    }

    /// Saves text as a template (Save as template, New template); its path.
    pub fn save_template(
        &mut self,
        phone: &dyn Phone,
        name: &str,
        text: &str,
    ) -> io::Result<String> {
        let p = {
            let t = self.tree(phone);
            notes::templates::save(&NotesFolder::new(t.as_ref()), name, text)?
        };
        self.changed(phone);
        Ok(p)
    }

    /// Deletes a template for good (templates have no bin), with its photos and files.
    pub fn delete_template(&mut self, phone: &dyn Phone, path: &str) -> io::Result<()> {
        {
            let t = self.tree(phone);
            let text = NotesFolder::new(t.as_ref()).read(path);
            for name in notes::text::linked(&text) {
                let _ = notes::files::remove(t.as_ref(), path, &name);
            }
            t.remove(path)?;
        }
        self.changed(phone);
        Ok(())
    }

    /// A new note from a template, in a folder: its path. `date`, `time` and `weekday` as the region writes them.
    pub fn from_template(
        &mut self,
        phone: &dyn Phone,
        template: &Template,
        folder: &str,
        when: (&str, &str, &str),
    ) -> io::Result<String> {
        let (date, time, weekday) = when;
        let title = notes::templates::title(&template.name, date, time, weekday);
        let path = {
            let t = self.tree(phone);
            let f = NotesFolder::new(t.as_ref());
            let path = f.unique(&plenty_store::tree::join(folder, &file_name(&title)));
            let text = notes::templates::use_template(&f, template, &path, date, time, weekday)?;
            f.write(&path, &text)?;
            path
        };
        self.kept.0.made.made(&path, phone.now());
        self.changed(phone);
        Ok(path)
    }

    /// Old versions of a note on this phone, newest first.
    pub fn versions(&self, phone: &dyn Phone, path: &str) -> Vec<notes::history::Version> {
        History::new(&self.history_tree())
            .on_phone(path, phone.now())
            .unwrap_or_default()
    }

    /// Puts an old version back: the note as it is now is kept as an old version too. A version locked with
    /// another password can't come back while this one is open with its own.
    pub fn put_back(&mut self, phone: &dyn Phone, path: &str, text: &str) -> Result<(), String> {
        let now = phone.now();
        let before = self.read(phone, path);
        let out = if notelock::is_locked(text) {
            if notelock::is_locked(&before) {
                if let Some(k) = self.open.remembered(path, now) {
                    if notelock::open(text, &k).is_err() {
                        return Err(notes::words::w("nh_locked_other"));
                    }
                }
            }
            text.to_string()
        } else if notelock::is_locked(&before) {
            match self.open.remembered(path, now) {
                Some(k) => {
                    notelock::seal(text, &k, &notes::lock::notice()).map_err(|e| e.to_string())?
                }
                None => return Err(notes::words::w("nf_locked_meanwhile")),
            }
        } else {
            text.to_string()
        };
        History::new(&self.history_tree())
            .keep(path, &before, now, true)
            .map_err(|e| e.to_string())?;
        {
            let t = self.tree(phone);
            NotesFolder::new(t.as_ref())
                .write(path, &out)
                .map_err(|e| e.to_string())?;
        }
        self.changed(phone);
        Ok(())
    }

    /// The size of old versions kept on this phone (bytes).
    pub fn versions_size(&self) -> u64 {
        History::new(&self.history_tree()).size().unwrap_or(0)
    }

    /// Deletes every old version kept on this phone (Plenty Connect's aren't changed).
    pub fn clear_versions(&self) -> io::Result<()> {
        History::new(&self.history_tree()).clear()
    }

    /// Text handed in (shared from another app, a `.md` or `.txt` added) as a new note: its path.
    pub fn add_text(
        &mut self,
        phone: &dyn Phone,
        text: &str,
        name: Option<&str>,
    ) -> io::Result<Option<String>> {
        let p = {
            let t = self.tree(phone);
            notes::data::import_text(&NotesFolder::new(t.as_ref()), text, name)?
        };
        if let Some(p) = &p {
            self.kept.0.made.made(p, phone.now());
            self.changed(phone);
        }
        Ok(p)
    }

    /// Tidies photos and files no note links to any more (once a day).
    pub fn tidy(&mut self, phone: &dyn Phone) {
        let now = phone.now();
        if now - self.kept.0.tidied < 24 * 3_600_000 {
            return;
        }
        {
            let t = self.tree(phone);
            let f = NotesFolder::new(t.as_ref());
            let mut all: Vec<(String, String)> = f
                .all(&self.kept.0.made)
                .unwrap_or_default()
                .into_iter()
                .map(|n| {
                    let text = f.read(&n.path);
                    (n.path, text)
                })
                .collect();
            for tp in notes::templates::list(t.as_ref()).unwrap_or_default() {
                let text = f.read(&tp.path);
                all.push((tp.path, text));
            }
            // a locked note's links are sealed: its files can't be told from loose ones, so nothing is tidied
            if all.iter().any(|(_, text)| notelock::is_locked(text)) {
                return;
            }
            let folders = f.folders().unwrap_or_default();
            if notes::files::tidy(t.as_ref(), &all, &folders, now).is_err() {
                return;
            }
        }
        self.kept.0.tidied = now;
        self.save_kept(phone);
    }

    /// Call when the app comes back or every so often: open locked notes close when the screen has turned off.
    pub fn check_screen(&mut self, phone: &dyn Phone) -> bool {
        let now = phone.screen_offs();
        if now != self.offs_seen {
            self.offs_seen = now;
            let had = !self.open.is_empty();
            self.open.forget_all();
            return had;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const MIN: i64 = 60_000;

    #[test]
    fn writing_moving_and_the_bin() {
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(10 * MIN, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        assert!(s.took_over);
        s.start_templates(&phone).unwrap();
        assert_eq!(s.templates(&phone).len(), 5);
        let p = s.new_note(&phone, "Work", "Plan", "one").unwrap();
        assert_eq!(p, "Work/Plan.md");
        assert!(d.path().join("files/Notes/Work/Plan.md").exists());
        phone.now.set(30 * MIN);
        s.save(&phone, &p, "two").unwrap();
        assert_eq!(s.versions(&phone, &p)[0].text, "one");
        s.pin(&phone, std::slice::from_ref(&p), true);
        let q = s.move_note(&phone, &p, "Home/Plan.md").unwrap();
        assert_eq!(s.kept.0.settings.pinned, ["Home/Plan.md"]);
        assert_eq!(s.versions(&phone, &q).len(), 1);
        let r = s.rename(&phone, &q, "Big plan").unwrap();
        assert_eq!(r, "Home/Big plan.md");
        let names = s.delete(&phone, std::slice::from_ref(&r)).unwrap();
        assert!(s.kept.0.settings.pinned.is_empty());
        assert!(s.notes(&phone).unwrap().is_empty());
        assert_eq!(s.bin(&phone).len(), 1);
        assert_eq!(s.bring_back(&phone, &names).unwrap(), ["Home/Big plan.md"]);
        assert!(phone.jobs.borrow().iter().all(|j| j == jobs::SYNC));
        assert!(phone.widgets.get() > 0);
        // folders
        let f = s.new_folder(&phone, "", "Trips").unwrap();
        s.move_to(&phone, &["Home/Big plan.md".into()], &f).unwrap();
        assert!(!s.delete_folder(&phone, &f).unwrap());
        let g = s.rename_folder(&phone, &f, "Holidays").unwrap();
        assert!(s.exists(&phone, &format!("{g}/Big plan.md")));
        // templates
        let tpl = s
            .templates(&phone)
            .into_iter()
            .find(|t| t.name == "To do")
            .unwrap();
        let n = s
            .from_template(&phone, &tpl, "", ("15/12/2026", "9:00 am", "Tuesday"))
            .unwrap();
        assert_eq!(n, "To do.md");
        let saved = s.save_template(&phone, "Mine", "x").unwrap();
        s.delete_template(&phone, &saved).unwrap();
        assert_eq!(s.templates(&phone).len(), 5);
        // a second open keeps what was kept
        let again = Session::open(&phone);
        assert!(!again.took_over);
        assert!(again.kept.0.templates_started);
    }

    #[test]
    fn a_picked_folder_and_one_that_cant_be_written() {
        let d = tempfile::tempdir().unwrap();
        let picked = tempfile::tempdir().unwrap();
        let mut phone = Fake::new(0, d.path().to_path_buf());
        phone.picked = Some((
            "content://tree/notes".into(),
            picked.path().to_path_buf(),
            true,
        ));
        let mut s = Session::open(&phone);
        s.set_folder(&phone, Some("content://tree/notes".into()));
        s.new_note(&phone, "", "Here", "x").unwrap();
        assert!(picked.path().join("Here.md").exists());
        assert!(s.folder_problem.is_none());
        drop(s);
        phone.picked = Some((
            "content://tree/notes".into(),
            picked.path().to_path_buf(),
            false,
        ));
        let s = Session::open(&phone);
        assert_eq!(
            s.folder_problem.as_deref(),
            Some("Couldn't read the notes folder. Pick it again in Settings.")
        );
    }

    #[test]
    fn locked_notes_close_when_the_screen_turns_off() {
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(0, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        let p = s
            .new_note(&phone, "", "Bank", "PIN hint ![p](.attachments/p.jpg)")
            .unwrap();
        plenty_store::tree::write_all(s.tree(&phone).as_ref(), ".attachments/p.jpg", b"photo")
            .unwrap();
        assert_eq!(
            s.lock(&phone, &p, "short", "short").unwrap_err(),
            "At least 6 characters"
        );
        s.lock(&phone, &p, "password1", "password1").unwrap();
        let raw = s.read(&phone, &p);
        assert!(notelock::is_locked(&raw) && !raw.contains("PIN"));
        let photo =
            plenty_store::tree::read_all(s.tree(&phone).as_ref(), ".attachments/p.jpg", 999)
                .unwrap();
        assert!(notelock::is_sealed_bytes(&photo));
        assert_eq!(s.file(&phone, &p, "p.jpg").unwrap(), b"photo");
        // still open: saving seals it again with the same key
        s.save(&phone, &p, "PIN hint changed ![p](.attachments/p.jpg)")
            .unwrap();
        assert!(notelock::is_locked(&s.read(&phone, &p)));
        assert!(s
            .opened(&phone, &p)
            .unwrap()
            .starts_with("PIN hint changed"));
        phone.offs.set(1);
        assert!(s.check_screen(&phone));
        assert!(s.open.is_empty());
        assert!(s.save(&phone, &p, "never written").is_err());
        assert_eq!(
            s.unlock(&phone, &p, "wrong pass").unwrap_err(),
            "That isn't the password"
        );
        assert!(s
            .unlock(&phone, &p, "password1")
            .unwrap()
            .starts_with("PIN hint changed"));
        s.change_password(&phone, &p, "password2", "password2")
            .unwrap();
        s.close_now(&p);
        assert!(s.unlock(&phone, &p, "password1").is_err());
        s.unlock(&phone, &p, "password2").unwrap();
        let plain = s.remove_lock(&phone, &p).unwrap();
        assert!(plain.starts_with("PIN hint changed"));
        assert!(!notelock::is_locked(&s.read(&phone, &p)));
        let photo =
            plenty_store::tree::read_all(s.tree(&phone).as_ref(), ".attachments/p.jpg", 999)
                .unwrap();
        assert_eq!(photo, b"photo");
    }

    #[test]
    fn old_versions_come_back() {
        let d = tempfile::tempdir().unwrap();
        let phone = Fake::new(0, d.path().to_path_buf());
        let mut s = Session::open(&phone);
        let p = s.new_note(&phone, "", "Plan", "first").unwrap();
        phone.now.set(20 * MIN);
        s.save(&phone, &p, "second").unwrap();
        let v = s.versions(&phone, &p);
        assert_eq!(v[0].text, "first");
        phone.now.set(21 * MIN);
        s.put_back(&phone, &p, "first").unwrap();
        assert_eq!(s.read(&phone, &p), "first");
        assert!(s.versions(&phone, &p).iter().any(|v| v.text == "second"));
        assert!(s.versions_size() > 0);
        s.clear_versions().unwrap();
        assert!(s.versions(&phone, &p).is_empty());
    }

    #[test]
    fn the_takeover_of_0_20_4_leaves_the_notes_folder_as_it_was() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path();
        let put = |rel: &str, text: &str| {
            let p = a.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        put(
            "shared_prefs/plenty_notes.xml",
            r#"<map><string name="sort">az</string><set name="pinned"><string>Work/Plan.md</string></set><boolean name="templates_started" value="true" /></map>"#,
        );
        put(
            "shared_prefs/Prefs.xml",
            r#"<map><boolean name="plenty_secure_screen" value="false" /><boolean name="plenty_screenshots_asked" value="true" /></map>"#,
        );
        put("files/Notes/Work/Plan.md", "# Plan\r\n- [x] done #work");
        put("files/Notes/Work/.attachments/p.jpg", "JPEG");
        put("files/Notes/.trash/1700000000000 Old.md", "old");
        let id = notes::names::id_of("Work/Plan.md");
        put(
            &format!("files/note_history/{id}/1700000000000.md"),
            "an old version",
        );
        put(
            "files/notes_made.json",
            r#"{"Work/Plan.md": 1600000000000}"#,
        );
        let before: Vec<(String, Vec<u8>)> = [
            "Work/Plan.md",
            "Work/.attachments/p.jpg",
            ".trash/1700000000000 Old.md",
        ]
        .iter()
        .map(|p| {
            (
                p.to_string(),
                std::fs::read(a.join("files/Notes").join(p)).unwrap(),
            )
        })
        .collect();
        let phone = Fake::new(1_700_000_100_000, a.to_path_buf());
        let mut s = Session::open(&phone);
        assert!(s.took_over);
        assert!(
            s.kept.1.welcomed,
            "a phone that had 0.20.4 skips first open"
        );
        assert!(!s.kept.1.shared.hide_screens);
        assert_eq!(s.kept.0.settings.sort, notes::views::Sort::Az);
        assert_eq!(s.kept.0.settings.pinned, ["Work/Plan.md"]);
        let all = s.notes(&phone).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].created, 1_600_000_000_000);
        assert_eq!(all[0].tags, ["work"]);
        assert_eq!(s.versions(&phone, "Work/Plan.md")[0].text, "an old version");
        // starters aren't made again
        s.start_templates(&phone).unwrap();
        assert!(s.templates(&phone).is_empty());
        for (p, bytes) in before {
            assert_eq!(
                std::fs::read(a.join("files/Notes").join(&p)).unwrap(),
                bytes,
                "{p}"
            );
        }
        // 0.20.4's own files are only read
        assert!(a.join("shared_prefs/plenty_notes.xml").exists());
        assert!(Kept::path(a).exists());
    }
}
