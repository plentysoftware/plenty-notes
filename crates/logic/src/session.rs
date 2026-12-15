//! The app's running state: what's kept, the notes folder in use, the notes opened with their passwords, and the
//! changes people make, each with everything that follows it (old versions, made dates, pins, sharing, locks, a sync
//! soon). The takeover of 0.20.4 happens on the first open after the update.
//!
//! ```
//! use notes_logic::{fake::Fake, session::Session};
//! let d = tempfile::tempdir().unwrap();
//! let phone = Fake::new(1_000, d.path().to_path_buf());
//! let mut s = Session::open(&phone);
//! let p = s.new_note("", "Shopping", "- [ ] milk").unwrap();
//! assert_eq!(p, "Shopping.md");
//! assert_eq!(s.notes().unwrap()[0].title(), "Shopping");
//! ```

use std::io;
use std::path::PathBuf;

use notes::history::History;
use notes::lock::OpenNotes;
use notes::names::{file_name, folder_of};
use notes::store::{Note, NotesFolder};
use notes::sync::shared_moved;
use plenty_crypto::notelock;
use plenty_store::tree::{DirTree, Tree};

use crate::keep::Kept;
use crate::phone::{jobs, Phone};

/// The running app.
pub struct Session<'p> {
    phone: &'p dyn Phone,
    /// What's kept.
    pub kept: Kept,
    /// Notes opened a moment ago.
    pub open: OpenNotes,
    tree: Box<dyn Tree + 'p>,
    history: DirTree,
    /// "Couldn't read the notes folder. Pick it again in Settings." when the picked folder can't be written.
    pub folder_problem: Option<String>,
    /// This open took 0.20.4's state over.
    pub took_over: bool,
    offs_seen: i32,
}

/// The notes folder inside the app (`files/Notes`).
pub fn inside(phone: &dyn Phone) -> PathBuf {
    phone
        .app_dir()
        .join("files")
        .join(notes::takeover::NOTES_DIR)
}

impl<'p> Session<'p> {
    /// Opens the app: what's kept, or (the first open after 0.20.4, or a new install) the takeover, saved at once.
    pub fn open(phone: &'p dyn Phone) -> Session<'p> {
        let dir = phone.app_dir();
        let (kept, took_over) = match Kept::load(&dir) {
            Some(k) => (k, false),
            None => {
                let k = Kept(notes::takeover::read(&dir));
                if k.save(&dir).is_err() {
                    phone.log("notes: the kept file couldn't be written");
                }
                (k, true)
            }
        };
        let (tree, folder_problem) = Session::folder_for(phone, kept.0.folder.as_deref());
        let history = DirTree::new(&dir.join("files").join(notes::takeover::HISTORY_DIR));
        Session {
            phone,
            kept,
            open: OpenNotes::default(),
            tree,
            history,
            folder_problem,
            took_over,
            offs_seen: phone.screen_offs(),
        }
    }

    /// The tree for the folder in the settings: the picked one when it can still be written, else the one inside
    /// the app with the words to pick it again.
    fn folder_for(
        phone: &'p dyn Phone,
        picked: Option<&str>,
    ) -> (Box<dyn Tree + 'p>, Option<String>) {
        if let Some(a) = picked {
            if phone.can_write(a) {
                if let Some(t) = phone.picked(a) {
                    return (t, None);
                }
            }
            return (
                Box::new(DirTree::new(&inside(phone))),
                Some(notes::words::w("notes_cant_read")),
            );
        }
        (Box::new(DirTree::new(&inside(phone))), None)
    }

    /// The notes folder.
    pub fn folder(&self) -> NotesFolder<'_> {
        NotesFolder::new(self.tree.as_ref())
    }

    /// Old versions on this phone.
    pub fn history(&self) -> History<'_> {
        History::new(&self.history)
    }

    fn save_kept(&self) {
        if self.kept.save(&self.phone.app_dir()).is_err() {
            self.phone.log("notes: the kept file couldn't be written");
        }
    }

    fn changed(&self) {
        self.save_kept();
        self.phone.widgets_changed();
        self.phone.run_job(jobs::SYNC, true);
    }

    /// The person picked a folder for notes (None: back to the one inside the app). Notes made before stay where
    /// they were.
    pub fn set_folder(&mut self, address: Option<String>) {
        self.kept.0.folder = address;
        let (tree, problem) = Session::folder_for(self.phone, self.kept.0.folder.as_deref());
        self.tree = tree;
        self.folder_problem = problem;
        self.save_kept();
    }

    /// Every note, learning made dates for new ones (saved when they changed).
    pub fn notes(&mut self) -> io::Result<Vec<Note>> {
        let all = self.folder().all(&self.kept.0.made)?;
        let seen: Vec<(String, i64)> = all.iter().map(|n| (n.path.clone(), n.modified)).collect();
        if self.kept.0.made.learn(&seen) {
            self.save_kept();
        }
        self.folder().all(&self.kept.0.made)
    }

    /// The first open: the five starter templates, once.
    pub fn start_templates(&mut self) -> io::Result<()> {
        if self.kept.0.templates_started {
            return Ok(());
        }
        notes::templates::start(&self.folder())?;
        self.kept.0.templates_started = true;
        self.save_kept();
        Ok(())
    }

    /// A new note in a folder ("" at the top) with a title ("Untitled" when empty) and text; its path.
    pub fn new_note(&mut self, folder: &str, title: &str, text: &str) -> io::Result<String> {
        let f = self.folder();
        let path = f.unique(&plenty_store::tree::join(folder, &file_name(title)));
        f.write(&path, text)?;
        self.kept.0.made.made(&path, self.phone.now());
        self.changed();
        Ok(path)
    }

    /// Saves a note's text (writing stopped for 1.5 seconds, or leaving it): what it said until now is kept as an
    /// old version (at most every 10 minutes). A locked note is saved sealed with its key.
    pub fn save(&mut self, path: &str, text: &str) -> io::Result<()> {
        let f = self.folder();
        let before = f.read(path);
        let now = self.phone.now();
        let out = match self.open.remembered(path, now) {
            Some(k) if notelock::is_locked(&before) => {
                notelock::seal(text, &k, &notes::lock::notice())
                    .map_err(|e| io::Error::other(e.to_string()))?
            }
            _ => text.to_string(),
        };
        if out == before {
            return Ok(());
        }
        self.history().keep(path, &before, now, false)?;
        self.folder().write(path, &out)?;
        self.kept.0.made.made(path, now);
        self.changed();
        Ok(())
    }

    /// Renames or moves a note; its new path. Its photos and files, pin, sharing, made date, old versions and open
    /// lock go with it.
    pub fn move_note(&mut self, from: &str, to: &str) -> io::Result<String> {
        let got = self.folder().move_note(from, to)?;
        let t = &mut self.kept.0;
        t.settings.moved(from, &got);
        t.shares.moved(from, &got);
        t.made.moved(from, &got);
        shared_moved(&mut t.shared, from, &got, false);
        self.open.moved(from, &got);
        self.history().moved(from, &got)?;
        self.changed();
        Ok(got)
    }

    /// Pins or unpins notes (selecting, or the note's Pin).
    pub fn pin(&mut self, paths: &[String], on: bool) {
        for p in paths {
            self.kept.0.settings.pin(p, on);
        }
        self.changed();
    }

    /// Deletes notes to the bin with their photos and files ("Moved to the bin · Undo"); the bin's names, for Undo.
    pub fn delete(&mut self, paths: &[String]) -> io::Result<Vec<String>> {
        let now = self.phone.now();
        let mut names = Vec::new();
        for p in paths {
            names.push(self.folder().trash(p, now, &self.kept.0.made)?);
            self.kept.0.settings.pin(p, false);
            self.open.forget(p);
        }
        self.changed();
        Ok(names)
    }

    /// Brings notes back from the bin (Undo, or Bring it back); where each went.
    pub fn bring_back(&mut self, names: &[String]) -> io::Result<Vec<String>> {
        let shared = self.kept.0.shared.clone();
        let mut out = Vec::new();
        for n in names {
            out.push(
                self.folder()
                    .restore(n, &|f| notes::sync::can_add_to(&shared, f))?,
            );
        }
        self.changed();
        Ok(out)
    }

    /// Opens a locked note with its password: its text, the key kept for 5 minutes. Slow on purpose.
    pub fn unlock(&mut self, path: &str, password: &str) -> Result<String, String> {
        let text = self.folder().read(path);
        let key = notelock::key_for(&text, password).map_err(|_| notes::words::w("nl_wrong"))?;
        let open = notelock::open(&text, &key).map_err(|_| notes::words::w("nl_wrong"))?;
        self.open.remember(path, key, self.phone.now());
        Ok(open)
    }

    /// Locks a note with a new password (and its photos and files with it). Slow on purpose.
    pub fn lock(&mut self, path: &str, password: &str, again: &str) -> Result<(), String> {
        if let Some(p) = notes::lock::password_problem(password, again) {
            return Err(p);
        }
        let f = self.folder();
        let text = f.read(path);
        let key = notelock::new_key(password);
        let sealed =
            notelock::seal(&text, &key, &notes::lock::notice()).map_err(|e| e.to_string())?;
        for name in notes::text::linked(&text) {
            if let Ok(Some(bytes)) = notes::files::read(self.tree.as_ref(), path, &name, None) {
                let s = notelock::seal_bytes(&bytes, &key).map_err(|e| e.to_string())?;
                plenty_store::tree::write_all(
                    self.tree.as_ref(),
                    &notes::files::path_of(path, &name),
                    &s,
                )
                .map_err(|e| e.to_string())?;
            }
        }
        f.write(path, &sealed).map_err(|e| e.to_string())?;
        self.open.remember(path, key, self.phone.now());
        self.changed();
        Ok(())
    }

    /// Whether a note's folder takes new notes (not someone else's view-only folder).
    pub fn can_add_to(&self, folder: &str) -> bool {
        notes::sync::can_add_to(&self.kept.0.shared, folder)
    }

    /// Call when the app comes back or every so often: open locked notes close when the screen has turned off.
    pub fn check_screen(&mut self) {
        let now = self.phone.screen_offs();
        if now != self.offs_seen {
            self.offs_seen = now;
            self.open.forget_all();
        }
    }

    /// The folder of a note (for its folder line).
    pub fn folder_line(path: &str) -> &str {
        folder_of(path)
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
        s.start_templates().unwrap();
        assert_eq!(notes::templates::list(s.folder().tree()).unwrap().len(), 5);
        let p = s.new_note("Work", "Plan", "one").unwrap();
        assert_eq!(p, "Work/Plan.md");
        assert!(d.path().join("files/Notes/Work/Plan.md").exists());
        phone.now.set(30 * MIN);
        s.save(&p, "two").unwrap();
        assert_eq!(s.history().on_phone(&p, 30 * MIN).unwrap()[0].text, "one");
        s.pin(std::slice::from_ref(&p), true);
        let q = s.move_note(&p, "Home/Plan.md").unwrap();
        assert_eq!(s.kept.0.settings.pinned, ["Home/Plan.md"]);
        assert_eq!(s.history().on_phone(&q, 30 * MIN).unwrap().len(), 1);
        let names = s.delete(std::slice::from_ref(&q)).unwrap();
        assert!(s.kept.0.settings.pinned.is_empty());
        assert!(s.notes().unwrap().is_empty());
        assert_eq!(s.bring_back(&names).unwrap(), ["Home/Plan.md"]);
        assert!(phone.jobs.borrow().iter().all(|j| j == jobs::SYNC));
        assert!(phone.widgets.get() > 0);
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
        s.set_folder(Some("content://tree/notes".into()));
        s.new_note("", "Here", "x").unwrap();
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
            .new_note("", "Bank", "PIN hint ![p](.attachments/p.jpg)")
            .unwrap();
        plenty_store::tree::write_all(s.folder().tree(), ".attachments/p.jpg", b"photo").unwrap();
        assert_eq!(
            s.lock(&p, "short", "short").unwrap_err(),
            "At least 6 characters"
        );
        s.lock(&p, "password1", "password1").unwrap();
        let raw = s.folder().read(&p);
        assert!(notelock::is_locked(&raw) && !raw.contains("PIN"));
        let photo =
            plenty_store::tree::read_all(s.folder().tree(), ".attachments/p.jpg", 999).unwrap();
        assert!(notelock::is_sealed_bytes(&photo));
        // still open: saving seals it again with the same key
        s.save(&p, "PIN hint changed").unwrap();
        assert!(notelock::is_locked(&s.folder().read(&p)));
        phone.offs.set(1);
        s.check_screen();
        assert!(s.open.is_empty());
        assert_eq!(
            s.unlock(&p, "wrong pass").unwrap_err(),
            "That isn't the password"
        );
        assert_eq!(s.unlock(&p, "password1").unwrap(), "PIN hint changed");
    }

    #[test]
    fn the_takeover_of_0_20_4_leaves_the_notes_folder_as_it_was() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path();
        let w = |rel: &str, text: &str| {
            let p = a.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        w(
            "shared_prefs/plenty_notes.xml",
            r#"<map><string name="sort">az</string><set name="pinned"><string>Work/Plan.md</string></set><boolean name="templates_started" value="true" /></map>"#,
        );
        w("files/Notes/Work/Plan.md", "# Plan\r\n- [x] done #work");
        w("files/Notes/Work/.attachments/p.jpg", "JPEG");
        w("files/Notes/.trash/1700000000000 Old.md", "old");
        let id = notes::names::id_of("Work/Plan.md");
        w(
            &format!("files/note_history/{id}/1700000000000.md"),
            "an old version",
        );
        w(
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
        assert_eq!(s.kept.0.settings.sort, notes::views::Sort::Az);
        assert_eq!(s.kept.0.settings.pinned, ["Work/Plan.md"]);
        let all = s.notes().unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].created, 1_600_000_000_000);
        assert_eq!(all[0].tags, ["work"]);
        assert_eq!(
            s.history()
                .on_phone("Work/Plan.md", 1_700_000_100_000)
                .unwrap()[0]
                .text,
            "an old version"
        );
        // starters aren't made again
        s.start_templates().unwrap();
        assert!(notes::templates::list(s.folder().tree())
            .unwrap()
            .is_empty());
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
