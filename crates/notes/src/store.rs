//! The notes folder (any [`Tree`]: the picked folder, or `files/Notes` inside the app): notes, folders, moving and
//! renaming, the bin, by 0.20.4's rules. Hidden things (a name starting with `.`) are never notes or folders.
//! Pins, sharing, made dates and old versions are kept beside it, so a move here hands back what moved and the app
//! moves those too.
//!
//! ```
//! use notes::store::NotesFolder;
//! use notes::made::MadeDates;
//! use plenty_store::tree::DirTree;
//! let d = tempfile::tempdir().unwrap();
//! let t = DirTree::new(d.path());
//! let f = NotesFolder::new(&t);
//! f.write("Work/Plan.md", "# Plan\n- [ ] ring #bank").unwrap();
//! let all = f.all(&MadeDates::default()).unwrap();
//! assert_eq!(all[0].title(), "Plan");
//! assert_eq!(all[0].tags, ["bank"]);
//! assert_eq!(f.folders().unwrap(), ["Work"]);
//! ```

use std::io;

use plenty_store::tree::{self, read_start, read_to_string, write_all, Tree};

use crate::files;
use crate::made::MadeDates;
use crate::names::{self, is_note, take16, trash_name, trashed_at, trashed_path, TRASH};
use crate::text::{self, SEARCH_READ};

/// The biggest note read whole (5 MB, as 0.20.4's .zip limit; a note is text).
pub const MAX_NOTE: u64 = 5 * 1024 * 1024;

/// A note: one `.md` (or `.txt`) file. `path` is from the top of the notes folder ("Recipes/Pasta.md").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Where it is.
    pub path: String,
    /// When it last changed (ms).
    pub modified: i64,
    /// Its card's preview (empty when locked).
    pub preview: String,
    /// Its #tags (none when locked).
    pub tags: Vec<String>,
    /// Ticked checkboxes.
    pub ticked: usize,
    /// All checkboxes.
    pub boxes: usize,
    /// Locked with a password of its own: no preview, tags or search inside.
    pub locked: bool,
    /// Photos and files it links to.
    pub files: usize,
    /// When it was made (first seen here, for notes from before 0.9).
    pub created: i64,
    /// Its text in lower case, for search (empty when locked).
    pub search: String,
}

impl Note {
    /// Its title: the file's name.
    pub fn title(&self) -> &str {
        names::title_of(&self.path)
    }

    /// The folder it's in (`""` at the top).
    pub fn folder(&self) -> &str {
        names::folder_of(&self.path)
    }

    /// A note from its text (the first 200,000 characters do).
    pub fn of(path: &str, modified: i64, text: &str, made: Option<i64>) -> Note {
        let created = made.unwrap_or(modified);
        if plenty_crypto::notelock::is_locked(text) {
            return Note {
                path: path.into(),
                modified,
                preview: String::new(),
                tags: Vec::new(),
                ticked: 0,
                boxes: 0,
                locked: true,
                files: 0,
                created,
                search: String::new(),
            };
        }
        let (ticked, boxes) = text::boxes(text);
        Note {
            path: path.into(),
            modified,
            preview: text::preview(text),
            tags: text::tags(text),
            ticked,
            boxes,
            locked: false,
            files: text::linked(text).len(),
            created,
            search: text.to_lowercase(),
        }
    }
}

/// The notes folder.
pub struct NotesFolder<'a> {
    tree: &'a dyn Tree,
}

fn hidden(name: &str) -> bool {
    name.starts_with('.')
}

impl<'a> NotesFolder<'a> {
    /// The notes folder in this tree.
    pub fn new(tree: &'a dyn Tree) -> NotesFolder<'a> {
        NotesFolder { tree }
    }

    /// The tree underneath.
    pub fn tree(&self) -> &'a dyn Tree {
        self.tree
    }

    /// Every note, at any depth (hidden folders left out).
    pub fn all(&self, made: &MadeDates) -> io::Result<Vec<Note>> {
        let mut out = Vec::new();
        self.walk("", &mut out, made)?;
        Ok(out)
    }

    fn walk(&self, dir: &str, out: &mut Vec<Note>, made: &MadeDates) -> io::Result<()> {
        for e in self.tree.list(dir)? {
            if hidden(&e.name) {
                continue;
            }
            let p = tree::join(dir, &e.name);
            if e.dir {
                self.walk(&p, out, made)?;
            } else if is_note(&e.name) {
                // a note that can't be read shows empty, as 0.20.4
                let start = read_start(self.tree, &p, SEARCH_READ * 4).unwrap_or_default();
                let start = take16(&start, SEARCH_READ as usize);
                out.push(Note::of(&p, e.modified, start, made.get(&p)));
            }
        }
        Ok(())
    }

    /// Every folder, at any depth, sorted (hidden ones left out).
    pub fn folders(&self) -> io::Result<Vec<String>> {
        let mut out = Vec::new();
        let mut todo = vec![String::new()];
        while let Some(d) = todo.pop() {
            for e in self.tree.list(&d)? {
                if e.dir && !hidden(&e.name) {
                    let p = tree::join(&d, &e.name);
                    out.push(p.clone());
                    todo.push(p);
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// A note's text ("" when it isn't there).
    pub fn read(&self, path: &str) -> String {
        if self.tree.info(path).is_none() {
            return String::new();
        }
        read_to_string(self.tree, path, MAX_NOTE * 4).unwrap_or_default()
    }

    /// One note, read again (None when it isn't there).
    pub fn note(&self, path: &str, made: &MadeDates) -> Option<Note> {
        let e = self.tree.info(path).filter(|e| !e.dir)?;
        let text = self.read(path);
        Some(Note::of(
            path,
            e.modified,
            take16(&text, SEARCH_READ as usize),
            made.get(path),
        ))
    }

    /// Whether anything is at a path.
    pub fn exists(&self, path: &str) -> bool {
        self.tree.info(path).is_some()
    }

    /// Saves a note (or any text) at a path, making folders as needed. The app records it as made.
    pub fn write(&self, path: &str, text: &str) -> io::Result<()> {
        write_all(self.tree, path, text.as_bytes())
    }

    /// A free name like "Shopping.md", "Shopping 2.md"…
    pub fn unique(&self, path: &str) -> String {
        names::unique(path, &|p| self.exists(p))
    }

    /// Moves or renames a note with its photos and files; its new path (made free if taken). The app moves its pin,
    /// sharing, lock, made date and old versions with it.
    pub fn move_note(&self, from: &str, to: &str) -> io::Result<String> {
        if from == to {
            return Ok(from.into());
        }
        let target = self.unique(to);
        let text = files::moved(self.tree, from, &target, &self.read(from))?;
        self.write(&target, &text)?;
        self.tree.remove(from)?;
        Ok(target)
    }

    /// Makes a folder.
    pub fn make_folder(&self, path: &str) -> io::Result<()> {
        self.tree.make_dir(path)
    }

    /// Renames or moves a folder with everything in it (folders inside too, empty ones included): the notes moved,
    /// each `(from, to)`.
    pub fn rename_folder(
        &self,
        from: &str,
        to: &str,
        made: &MadeDates,
    ) -> io::Result<Vec<(String, String)>> {
        if from == to {
            return Ok(Vec::new());
        }
        let inside = |f: &str| f == from || f.starts_with(&format!("{from}/"));
        let mut moved = Vec::new();
        for n in self.all(made)?.into_iter().filter(|n| inside(n.folder())) {
            let rest = n.path.get(from.len()..).unwrap_or("");
            let target = format!("{to}{rest}");
            let got = self.move_note(&n.path, &target)?;
            moved.push((n.path, got));
        }
        for f in self.folders()?.into_iter().filter(|f| inside(f)) {
            let rest = f.get(from.len()..).unwrap_or("");
            self.make_folder(&format!("{to}{rest}"))?;
        }
        self.delete_folder_if_empty(from, made)?;
        Ok(moved)
    }

    /// Deletes a folder when no note is left in it at any depth; whether it went.
    pub fn delete_folder_if_empty(&self, path: &str, made: &MadeDates) -> io::Result<bool> {
        let prefix = format!("{path}/");
        if self
            .all(made)?
            .iter()
            .any(|n| n.folder() == path || n.folder().starts_with(&prefix))
        {
            return Ok(false);
        }
        self.tree.remove_dir(path)?;
        Ok(true)
    }

    /// Moves a note to the bin (`.trash`), deleted at `at`: its file there is named by when and where it was, and
    /// its photos and files go to `.trash/.files/<at>` (unless another note in its folder links them). The bin
    /// file's name.
    pub fn trash(&self, path: &str, at: i64, made: &MadeDates) -> io::Result<String> {
        let text = self.read(path);
        let name = trash_name(at, path);
        self.write(&tree::join(TRASH, &name), &text)?;
        let folder = names::folder_of(path).to_string();
        let others: Vec<String> = self
            .all(made)?
            .into_iter()
            .filter(|n| n.folder() == folder && n.path != path)
            .map(|n| self.read(&n.path))
            .collect();
        files::to_bin(self.tree, path, &text, at, &others)?;
        self.tree.remove(path)?;
        Ok(name)
    }

    /// The notes in the bin, newest first, each `(file name, when it was deleted)`. Ones older than 30 days before
    /// `now` are deleted for good here, with their files.
    pub fn trashed(&self, now: i64) -> io::Result<Vec<(String, i64)>> {
        let cutoff = now - crate::bin::DAYS * 24 * 3_600_000;
        let mut out = Vec::new();
        for e in self.tree.list(TRASH)?.into_iter().filter(|e| !e.dir) {
            let at = trashed_at(&e.name).unwrap_or(e.modified);
            if at < cutoff {
                self.tree.remove(&tree::join(TRASH, &e.name))?;
                files::drop_from_bin(self.tree, at)?;
            } else {
                out.push((e.name, at));
            }
        }
        out.sort_by_key(|e| std::cmp::Reverse(e.1));
        Ok(out)
    }

    /// The text of a note in the bin.
    pub fn read_trashed(&self, name: &str) -> String {
        self.read(&tree::join(TRASH, name))
    }

    /// Puts a note from the bin back where it was (its folder made again if gone); its path. `can_add_to` says
    /// whether a folder takes new notes (someone else's view-only folder doesn't: then it goes back to the top).
    pub fn restore(&self, name: &str, can_add_to: &dyn Fn(&str) -> bool) -> io::Result<String> {
        let bin_path = tree::join(TRASH, name);
        if self.tree.info(&bin_path).is_none() {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        }
        let text = self.read(&bin_path);
        let was = trashed_path(name);
        let folder = names::folder_of(&was);
        let wanted = if !folder.is_empty() && !can_add_to(folder) {
            plenty_store::tree::name(&was).to_string()
        } else {
            was.clone()
        };
        let path = self.unique(&wanted);
        let back = match trashed_at(name) {
            Some(at) => files::from_bin(self.tree, at, &path, &text)?,
            None => text,
        };
        self.write(&path, &back)?;
        self.tree.remove(&bin_path)?;
        Ok(path)
    }

    /// Empties the bin: every note in it and their files, for good.
    pub fn empty_trash(&self) -> io::Result<()> {
        for e in self.tree.list(TRASH)? {
            let p = tree::join(TRASH, &e.name);
            if e.dir {
                self.tree.remove_dir(&p)?;
            } else {
                self.tree.remove(&p)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_store::tree::DirTree;

    fn setup() -> (tempfile::TempDir, DirTree) {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        (d, t)
    }

    #[test]
    fn notes_folders_and_what_is_hidden() {
        let (_d, t) = setup();
        let f = NotesFolder::new(&t);
        f.write("a.md", "one").unwrap();
        f.write("Work/b.txt", "two").unwrap();
        f.write(
            "Work/Sub/c.md",
            "🔒 x\n\n<!-- plenty-lock v1 600000 AAAAAAAAAAAAAAAAAAAAAA AAAAAAAAAAAAAAAA AAAA -->\n",
        )
        .unwrap();
        f.write("Work/photo.jpg", "x").unwrap();
        f.write(".templates/T.md", "t").unwrap();
        f.write(".trash/1 x.md", "t").unwrap();
        f.write("Work/.attachments/p.md", "not a note").unwrap();
        let mut made = MadeDates::default();
        made.made("a.md", 5);
        let mut all = f.all(&made).unwrap();
        all.sort_by(|a, b| a.path.cmp(&b.path));
        let paths: Vec<_> = all.iter().map(|n| n.path.as_str()).collect();
        assert_eq!(paths, ["Work/Sub/c.md", "Work/b.txt", "a.md"]);
        assert!(all[0].locked && all[0].preview.is_empty() && all[0].search.is_empty());
        assert_eq!(all[2].created, 5);
        assert_eq!(all[1].title(), "b");
        assert_eq!(f.folders().unwrap(), ["Work", "Work/Sub"]);
        assert_eq!(f.read("missing.md"), "");
        assert_eq!(f.unique("a.md"), "a 2.md");
    }

    #[test]
    fn moving_notes_and_folders() {
        let (_d, t) = setup();
        let f = NotesFolder::new(&t);
        let made = MadeDates::default();
        f.write("Work/Plan.md", "![p](.attachments/p.jpg)").unwrap();
        f.write("Work/.attachments/p.jpg", "P").unwrap();
        f.write("Home/Plan.md", "home").unwrap();
        assert_eq!(
            f.move_note("Work/Plan.md", "Home/Plan.md").unwrap(),
            "Home/Plan 2.md"
        );
        assert!(f.exists("Home/.attachments/p.jpg"));
        f.write("Home/Deep/x.md", "x").unwrap();
        f.make_folder("Home/Empty").unwrap();
        let moved = f.rename_folder("Home", "House", &made).unwrap();
        assert_eq!(moved.len(), 3);
        let mut folders = f.folders().unwrap();
        folders.sort();
        assert_eq!(folders, ["House", "House/Deep", "House/Empty", "Work"]);
        assert!(f.exists("House/.attachments/p.jpg"));
        assert!(!f.delete_folder_if_empty("House", &made).unwrap());
        assert!(f.delete_folder_if_empty("House/Empty", &made).unwrap());
    }

    #[test]
    fn the_bin_puts_notes_back_where_they_were() {
        let (_d, t) = setup();
        let f = NotesFolder::new(&t);
        let made = MadeDates::default();
        let day = 24 * 3_600_000_i64;
        f.write("Recipes/Pasta.md", "pasta ![p](.attachments/p.jpg)")
            .unwrap();
        f.write("Recipes/.attachments/p.jpg", "P").unwrap();
        let name = f.trash("Recipes/Pasta.md", 40 * day, &made).unwrap();
        assert_eq!(name, format!("{} Recipes ⁄ Pasta.md", 40 * day));
        assert!(!f.exists("Recipes/Pasta.md"));
        assert!(!f.exists("Recipes/.attachments/p.jpg"));
        assert_eq!(f.trashed(41 * day).unwrap(), [(name.clone(), 40 * day)]);
        assert_eq!(f.read_trashed(&name), "pasta ![p](.attachments/p.jpg)");
        // the folder went; it's made again
        t.remove_dir("Recipes").unwrap();
        assert_eq!(f.restore(&name, &|_| true).unwrap(), "Recipes/Pasta.md");
        assert!(f.exists("Recipes/.attachments/p.jpg"));
        // a view-only folder: back at the top
        let name = f.trash("Recipes/Pasta.md", 40 * day, &made).unwrap();
        assert_eq!(f.restore(&name, &|_| false).unwrap(), "Pasta.md");
        // older than 30 days: gone for good, with its files
        f.write("Old.md", "x ![q](.attachments/q.jpg)").unwrap();
        f.write(".attachments/q.jpg", "Q").unwrap();
        f.trash("Old.md", day, &made).unwrap();
        assert!(f.trashed(40 * day).unwrap().is_empty());
        assert!(!f.exists(&format!(".trash/.files/{day}")));
        f.trash("Pasta.md", 40 * day, &made).unwrap();
        f.empty_trash().unwrap();
        assert!(f.trashed(40 * day).unwrap().is_empty());
        assert!(f.restore("nope", &|_| true).is_err());
    }
}
