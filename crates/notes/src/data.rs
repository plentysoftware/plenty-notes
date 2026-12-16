//! Your data for Plenty Notes (0.20.4's `NotesData`): every note in one .zip laid out the same as the notes folder
//! (folders kept, each folder's photos and files in its `.attachments`, templates in `.templates`, the bin in
//! `.trash` with its notes' photos and files in `.trash/.files/<when>`), for Choose what to export, backups and
//! Transfer between devices; one folder's .zip for Send a copy; and bringing notes in (a .zip from any of those or
//! another notes app, a `.md` or `.txt`, a note sent with Send once). Bringing in adds next to the person's notes; a
//! note with the same name is kept twice, but a bin photo already there isn't brought in again. Old .zip files come
//! in, and new ones open in 0.20.4: the layout is the same.
//!
//! ```
//! use notes::data::{file_entry, Part};
//! assert_eq!(file_entry("Recipes/.attachments/my photo.jpg").as_deref(), Some("Recipes/.attachments/my-photo.jpg"));
//! assert_eq!(file_entry("../.attachments/x"), None);
//! assert_eq!(Part::from_id("bin"), Some(Part::Bin));
//! ```

use std::io::{self, Read, Seek, Write};

use crate::files::{self, MAX_FILE};
use crate::made::MadeDates;
use crate::names::{file_name, is_note, safe_path, take16, trashed_at, trim, BIN_FILES, TRASH};
use crate::store::{NotesFolder, MAX_NOTE};
use crate::templates::{self, DIR as TEMPLATES};
use crate::text::{linked, ATTACHMENTS};
use crate::words::{count, fill, w};

/// The settings file in .zip files from before 0.20.0 (now the family's own settings file).
pub const SETTINGS_FILE: &str = "plenty-notes-settings.json";
/// The most a .zip may bring in altogether (500 MB): a broken or booby-trapped file can't fill the phone.
pub const MAX_ALL: u64 = 500 * 1024 * 1024;
/// The most notes one .zip may bring in.
pub const MAX_NOTES: usize = 50_000;

/// What a .zip can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Notes and folders.
    Notes,
    /// Photos and files in notes.
    Files,
    /// Templates.
    Templates,
    /// The recycle bin.
    Bin,
    /// The settings file (only in files from before 0.20.0).
    Settings,
}

impl Part {
    /// Its id in Choose what to export.
    pub fn id(self) -> &'static str {
        match self {
            Part::Notes => "notes",
            Part::Files => "files",
            Part::Templates => "templates",
            Part::Bin => "bin",
            Part::Settings => "settings",
        }
    }

    /// From its id.
    pub fn from_id(id: &str) -> Option<Part> {
        [
            Part::Notes,
            Part::Files,
            Part::Templates,
            Part::Bin,
            Part::Settings,
        ]
        .into_iter()
        .find(|p| p.id() == id)
    }

    /// Its tick box's words.
    pub fn title(self) -> String {
        w(match self {
            Part::Notes => "nd_part_notes",
            Part::Files => "nd_part_files",
            Part::Templates => "nd_part_templates",
            Part::Bin | Part::Settings => "nd_part_bin",
        })
    }
}

/// The parts Choose what to export offers (the family adds Settings and Plenty Connect details).
pub const CHOOSABLE: [Part; 4] = [Part::Notes, Part::Files, Part::Templates, Part::Bin];
/// What a backup and Transfer between devices hold (the bin too, as `.trash`).
pub const EVERYTHING: [Part; 4] = [Part::Notes, Part::Files, Part::Templates, Part::Bin];

fn zerr(e: zip::result::ZipError) -> io::Error {
    io::Error::other(e.to_string())
}

fn options() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true)
}

struct Writer<W: Write + Seek> {
    zip: zip::ZipWriter<W>,
}

impl<W: Write + Seek> Writer<W> {
    fn bytes(&mut self, name: &str, data: &[u8]) -> io::Result<()> {
        self.zip.start_file(name, options()).map_err(zerr)?;
        self.zip.write_all(data)
    }

    fn copy(&mut self, f: &NotesFolder<'_>, path: &str, name: &str) -> io::Result<()> {
        let Ok(mut r) = f.tree().read(path) else {
            return Ok(());
        };
        self.zip.start_file(name, options()).map_err(zerr)?;
        io::copy(&mut r, &mut self.zip).map(|_| ())
    }

    fn note(
        &mut self,
        f: &NotesFolder<'_>,
        path: &str,
        name: &str,
        with_files: bool,
        strip: &str,
    ) -> io::Result<()> {
        let text = f.read(path);
        self.bytes(name, text.as_bytes())?;
        if with_files {
            for file in linked(&text) {
                let p = files::path_of(path, &file);
                if f.exists(&p) {
                    self.copy(f, &p, p.strip_prefix(strip).unwrap_or(&p))?;
                }
            }
        }
        Ok(())
    }
}

/// The parts picked, written as they're made (a backup with many photos is never all in memory). `extra` are the
/// family's own files (settings, Plenty Connect details), added as they are.
pub fn zip_to<W: Write + Seek>(
    f: &NotesFolder<'_>,
    made: &MadeDates,
    parts: &[Part],
    extra: &[(String, Vec<u8>)],
    out: W,
) -> io::Result<W> {
    let mut z = Writer {
        zip: zip::ZipWriter::new(out),
    };
    let with_files = parts.contains(&Part::Files);
    if parts.contains(&Part::Notes) {
        let all = f.all(made)?;
        for n in &all {
            z.note(f, &n.path, &n.path, with_files, "")?;
        }
        // empty folders too
        for folder in f.folders()? {
            let prefix = format!("{folder}/");
            if !all
                .iter()
                .any(|n| n.folder() == folder || n.folder().starts_with(&prefix))
            {
                z.zip.add_directory(prefix, options()).map_err(zerr)?;
            }
        }
    }
    if parts.contains(&Part::Templates) {
        for t in templates::list(f.tree())? {
            z.note(f, &t.path, &t.path, with_files, "")?;
        }
    }
    if parts.contains(&Part::Bin) {
        let mut when = Vec::new();
        for e in f.tree().list(TRASH)?.into_iter().filter(|e| !e.dir) {
            let p = format!("{TRASH}/{}", e.name);
            z.copy(f, &p, &p)?;
            if let Some(at) = trashed_at(&e.name) {
                when.push(at);
            }
        }
        // the photos and files of the notes in the bin, once each (two bin notes can share one deleted-at)
        when.sort_unstable();
        when.dedup();
        for at in when {
            let dir = format!("{BIN_FILES}/{at}");
            for e in f.tree().list(&dir)?.into_iter().filter(|e| !e.dir) {
                let p = format!("{dir}/{}", e.name);
                z.copy(f, &p, &p)?;
            }
        }
    }
    for (name, data) in extra {
        z.bytes(name, data)?;
    }
    z.zip.finish().map_err(zerr)
}

/// One folder's notes (and the folders in it) with their photos and files, for Send a copy: paths start at the
/// folder itself ("Recipes/Pasta.md" for "Recipes"; "Dinner/Soup.md" for "Recipes/Dinner").
pub fn folder_zip<W: Write + Seek>(
    f: &NotesFolder<'_>,
    made: &MadeDates,
    folder: &str,
    out: W,
) -> io::Result<W> {
    let top = match folder.rsplit_once('/') {
        Some((p, _)) => format!("{p}/"),
        None => String::new(),
    };
    let mut z = Writer {
        zip: zip::ZipWriter::new(out),
    };
    let prefix = format!("{folder}/");
    for n in f
        .all(made)?
        .into_iter()
        .filter(|n| n.folder() == folder || n.folder().starts_with(&prefix))
    {
        let name = n.path.strip_prefix(&top).unwrap_or(&n.path).to_string();
        z.note(f, &n.path, &name, true, &top)?;
    }
    z.zip.finish().map_err(zerr)
}

/// A note's file in a .zip ("Recipes/.attachments/photo.jpg"), made safe; None when it isn't one. Its folder is an
/// ordinary one, or `.templates` at the top.
pub fn file_entry(raw: &str) -> Option<String> {
    let parts: Vec<&str> = raw.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 || parts.get(parts.len() - 2) != Some(&ATTACHMENTS) {
        return None;
    }
    let name = files::safe_name(parts.last()?);
    let folders = parts.get(..parts.len() - 2)?;
    if folders
        .iter()
        .any(|p| *p == "." || *p == ".." || (p.starts_with('.') && *p != TEMPLATES))
    {
        return None;
    }
    if folders.iter().skip(1).any(|p| p.starts_with('.')) {
        return None;
    }
    let mut all: Vec<String> = folders.iter().map(|s| s.to_string()).collect();
    all.push(ATTACHMENTS.into());
    all.push(name);
    Some(all.join("/"))
}

/// A bin note's file in a .zip (`.trash/.files/<when>/photo.jpg`), checked safe; None when it isn't one. Its name is
/// kept as it is, since the note in the bin links it by that name.
///
/// ```
/// use notes::data::bin_file_entry;
/// assert_eq!(bin_file_entry(".trash/.files/77/photo.jpg").as_deref(), Some(".trash/.files/77/photo.jpg"));
/// assert_eq!(bin_file_entry(".trash/.files/77/../x.jpg"), None);
/// assert_eq!(bin_file_entry(".trash/.files/x7/photo.jpg"), None);
/// ```
pub fn bin_file_entry(raw: &str) -> Option<String> {
    let rest = raw.strip_prefix(&format!("{BIN_FILES}/"))?;
    let (at, name) = rest.split_once('/')?;
    let at_ok = at.parse::<i64>().ok().map(|n| n.to_string()).as_deref() == Some(at);
    let name_ok = !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0'])
        && name.trim() == name;
    (at_ok && name_ok).then(|| format!("{BIN_FILES}/{at}/{name}"))
}

/// What a .zip brought in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Imported {
    /// Notes added.
    pub notes: usize,
    /// Templates added.
    pub templates: usize,
    /// An old settings file's text, for the app to apply (only when everything was brought in).
    pub settings: Option<String>,
    /// Where each note went (`from` → `to`, renamed when its name was taken).
    pub added: Vec<(String, String)>,
}

impl Imported {
    /// What's said: "Added 3 notes. Added 1 template. Settings brought in".
    pub fn words(&self) -> String {
        let mut out = vec![count("nt_imported", self.notes as i64)];
        if self.templates > 0 {
            out.push(count("tpl_imported", self.templates as i64));
        }
        if self.settings.is_some() {
            out.push(w("nd_settings_imported"));
        }
        out.join(". ")
    }
}

/// Why a file couldn't come in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotNotes;

impl NotNotes {
    /// "That file isn't notes Plenty Notes can read."
    pub fn words(&self) -> String {
        w("nt_import_unknown")
    }
}

/// Whether bytes start as a .zip does.
pub fn is_zip(head: &[u8]) -> bool {
    head.starts_with(b"PK")
}

/// Brings in a .zip of notes: only the parts in `only` (None: all of it, the old settings file included).
pub fn import_zip<R: Read + Seek>(
    f: &NotesFolder<'_>,
    input: R,
    only: Option<&[Part]>,
) -> Result<Imported, NotNotes> {
    let wants = |p: Part| only.is_none_or(|o| o.contains(&p));
    let mut zip = zip::ZipArchive::new(input).map_err(|_| NotNotes)?;
    let mut got = Imported::default();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let Ok(mut e) = zip.by_index(i) else { continue };
        if e.is_dir() {
            continue;
        }
        let Ok(name) = e.name() else { continue };
        let raw = name.replace('\\', "/");
        let max = if is_note(&raw) { MAX_NOTE } else { MAX_FILE };
        let mut data = Vec::new();
        if (&mut e).take(max + 1).read_to_end(&mut data).is_err() || data.len() as u64 > max {
            continue;
        }
        total += data.len() as u64;
        if total > MAX_ALL || got.notes >= MAX_NOTES {
            break;
        }
        let text = || String::from_utf8_lossy(&data).into_owned();
        if raw == SETTINGS_FILE {
            if only.is_none() {
                got.settings = Some(text());
            }
        } else if let Some(path) = bin_file_entry(&raw) {
            // a photo already there (the same backup brought in again) isn't brought in twice
            if wants(Part::Bin) && !f.exists(&path) {
                let _ = plenty_store::tree::write_all(f.tree(), &path, &data);
            }
        } else if let Some(n) = raw.strip_prefix(&format!("{TRASH}/")) {
            if wants(Part::Bin) && !n.contains('/') && is_note(n) && !n.starts_with('.') {
                let p = f.unique(&format!("{TRASH}/{n}"));
                let _ = f.write(&p, &text());
            }
        } else if raw.starts_with(&format!("{TEMPLATES}/")) && is_note(&raw) {
            if !wants(Part::Templates) {
                continue;
            }
            let rest = raw.get(TEMPLATES.len() + 1..).unwrap_or("");
            let Some(n) = safe_path(Some(rest), true).filter(|n| !n.contains('/')) else {
                continue;
            };
            let p = f.unique(&format!("{TEMPLATES}/{n}"));
            if f.write(&p, &text()).is_ok() {
                got.templates += 1;
            }
        } else if let Some(path) = file_entry(&raw) {
            if wants(Part::Files) && !f.exists(&path) {
                let _ = plenty_store::tree::write_all(f.tree(), &path, &data);
            }
        } else {
            if !wants(Part::Notes) {
                continue;
            }
            let Some(path) = safe_path(Some(&raw), true) else {
                continue;
            };
            let target = f.unique(&path);
            if f.write(&target, &text()).is_ok() {
                got.added.push((path, target));
                got.notes += 1;
            }
        }
    }
    Ok(got)
}

/// A note as text (a `.md` or `.txt` file, shared text, Send once): "# Title" on its first line gives its title
/// (and is taken off), else the file's name, else the first 40 characters of its first line. Its path, or None for
/// empty text.
pub fn import_text(
    f: &NotesFolder<'_>,
    text: &str,
    name: Option<&str>,
) -> io::Result<Option<String>> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let first = text.split('\n').next().map(trim).unwrap_or("");
    let (title, body) = match first.strip_prefix("# ") {
        Some(t) => (
            trim(t).to_string(),
            text.split_once('\n')
                .map(|(_, b)| b.trim_start_matches('\n'))
                .unwrap_or("")
                .to_string(),
        ),
        None => (
            name.map(str::to_string)
                .unwrap_or_else(|| take16(first, 40).to_string()),
            text.to_string(),
        ),
    };
    let path = f.unique(&file_name(&title));
    f.write(&path, &body)?;
    Ok(Some(path))
}

/// What's said after one note came in: "Added the note Shopping".
pub fn imported_one_words(path: &str) -> String {
    fill(
        "nt_imported_one",
        &[path.strip_suffix(".md").unwrap_or(path)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_store::tree::DirTree;
    use std::io::Cursor;

    fn folder() -> (tempfile::TempDir, DirTree) {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        (d, t)
    }

    fn names_in(bytes: &[u8]) -> Vec<String> {
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut v: Vec<String> = (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn everything_out_and_back_in() {
        let (_a, t) = folder();
        let f = NotesFolder::new(&t);
        let made = MadeDates::default();
        f.write("Top.md", "top").unwrap();
        f.write("Recipes/Pasta.md", "![p](.attachments/p.jpg)")
            .unwrap();
        f.write("Recipes/.attachments/p.jpg", "P").unwrap();
        f.write("Recipes/.attachments/unused.jpg", "U").unwrap();
        f.make_folder("Empty").unwrap();
        f.write(".templates/To do.md", "- [ ] ").unwrap();
        f.write(".trash/1 Old.md", "old").unwrap();
        let out = zip_to(
            &f,
            &made,
            &[Part::Notes, Part::Files, Part::Templates, Part::Bin],
            &[("plenty-settings.json".into(), b"{}".to_vec())],
            Cursor::new(Vec::new()),
        )
        .unwrap();
        let bytes = out.into_inner();
        assert_eq!(
            names_in(&bytes),
            [
                ".templates/To do.md",
                ".trash/1 Old.md",
                "Empty/",
                "Recipes/.attachments/p.jpg",
                "Recipes/Pasta.md",
                "Top.md",
                "plenty-settings.json"
            ]
        );
        // into another phone that already has a Top.md
        let (_b, t2) = folder();
        let g = NotesFolder::new(&t2);
        g.write("Top.md", "mine").unwrap();
        let got = import_zip(&g, Cursor::new(bytes.clone()), None).unwrap();
        assert_eq!((got.notes, got.templates), (2, 1));
        assert_eq!(g.read("Top 2.md"), "top");
        assert_eq!(g.read("Top.md"), "mine");
        assert_eq!(g.read("Recipes/.attachments/p.jpg"), "P");
        assert_eq!(g.read(".trash/1 Old.md"), "old");
        assert_eq!(got.words(), "Added 2 notes. Added 1 template");
        // only some parts
        let (_c, t3) = folder();
        let h = NotesFolder::new(&t3);
        let got = import_zip(&h, Cursor::new(bytes), Some(&[Part::Templates])).unwrap();
        assert_eq!((got.notes, got.templates), (0, 1));
        assert!(!h.exists("Top.md"));
        assert_eq!(
            import_zip(&h, Cursor::new(b"not a zip".to_vec()), None).unwrap_err(),
            NotNotes
        );
    }

    #[test]
    fn an_old_zip_with_its_settings_and_booby_traps() {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (n, d) in [
            ("plenty-notes-settings.json", "{\"sort\":\"az\"}"),
            ("../escape.md", "x"),
            (".trash/sub/x.md", "x"),
            ("Work\\Plan.md", "plan"),
            ("Work/.attachments/a b.png", "A"),
            ("notes.pdf", "not a note"),
            (".hidden/x.md", "x"),
            (".trash/.files/12/../../escape.jpg", "x"),
            (".trash/.files/not-a-time/x.jpg", "x"),
            (".trash/.files/12/.hidden.jpg", "x"),
        ] {
            z.start_file(n, options()).unwrap();
            z.write_all(d.as_bytes()).unwrap();
        }
        let bytes = z.finish().unwrap().into_inner();
        let (_a, t) = folder();
        let f = NotesFolder::new(&t);
        let got = import_zip(&f, Cursor::new(bytes), None).unwrap();
        assert_eq!(got.settings.as_deref(), Some("{\"sort\":\"az\"}"));
        assert_eq!(
            got.added,
            [("Work/Plan.md".to_string(), "Work/Plan.md".to_string())]
        );
        assert_eq!(got.words(), "Added 1 note. Settings brought in");
        assert_eq!(f.read("Work/.attachments/a-b.png"), "A");
        assert!(!f.exists("escape.md") && !f.exists(".trash/sub/x.md"));
        assert!(!f.exists("escape.jpg") && !f.exists(".trash/.files/not-a-time/x.jpg"));
        assert!(!f.exists(".trash/.files/12/.hidden.jpg"));
    }

    #[test]
    fn a_binned_notes_photo_comes_back_with_it() {
        let (_a, t) = folder();
        let f = NotesFolder::new(&t);
        let made = MadeDates::default();
        let day = 24 * 3_600_000_i64;
        f.write("Recipes/Pasta.md", "pasta ![p](.attachments/p.jpg)")
            .unwrap();
        f.write("Recipes/.attachments/p.jpg", "P").unwrap();
        let binned = f.trash("Recipes/Pasta.md", 40 * day, &made).unwrap();
        let photo = format!(".trash/.files/{}/p.jpg", 40 * day);
        assert_eq!(f.read(&photo), "P");
        // a backup, and Choose what to export with only the bin ticked: the photo goes too, once
        let choices: [&[Part]; 2] = [&EVERYTHING, &[Part::Bin]];
        for parts in choices {
            let bytes = zip_to(&f, &made, parts, &[], Cursor::new(Vec::new()))
                .unwrap()
                .into_inner();
            let bin: Vec<String> = names_in(&bytes)
                .into_iter()
                .filter(|n| n.starts_with(".trash/"))
                .collect();
            assert_eq!(bin, [photo.clone(), format!(".trash/{binned}")]);
            // restored into an empty store (twice: the photo isn't brought in twice)
            let (_b, t2) = folder();
            let g = NotesFolder::new(&t2);
            import_zip(&g, Cursor::new(bytes.clone()), None).unwrap();
            import_zip(&g, Cursor::new(bytes), Some(&[Part::Bin])).unwrap();
            let dir = format!(".trash/.files/{}", 40 * day);
            assert_eq!(g.tree().list(&dir).unwrap().len(), 1);
            assert_eq!(g.read(&photo), "P");
            // put back from the bin: the note shows its photo
            assert_eq!(g.restore(&binned, &|_| true).unwrap(), "Recipes/Pasta.md");
            assert_eq!(g.read("Recipes/Pasta.md"), "pasta ![p](.attachments/p.jpg)");
            assert_eq!(g.read("Recipes/.attachments/p.jpg"), "P");
            assert!(!g.exists(&photo));
        }
        // a .zip without the bin ticked brings no bin photos in
        let bytes = zip_to(&f, &made, &EVERYTHING, &[], Cursor::new(Vec::new()))
            .unwrap()
            .into_inner();
        let (_c, t3) = folder();
        let h = NotesFolder::new(&t3);
        import_zip(&h, Cursor::new(bytes), Some(&[Part::Notes, Part::Files])).unwrap();
        assert!(!h.exists(&photo));
    }

    #[test]
    fn a_folders_zip_starts_at_the_folder() {
        let (_a, t) = folder();
        let f = NotesFolder::new(&t);
        f.write("Recipes/Dinner/Soup.md", "![s](.attachments/s.jpg)")
            .unwrap();
        f.write("Recipes/Dinner/.attachments/s.jpg", "S").unwrap();
        f.write("Other.md", "o").unwrap();
        let out = folder_zip(
            &f,
            &MadeDates::default(),
            "Recipes/Dinner",
            Cursor::new(Vec::new()),
        )
        .unwrap();
        assert_eq!(
            names_in(&out.into_inner()),
            ["Dinner/.attachments/s.jpg", "Dinner/Soup.md"]
        );
    }

    #[test]
    fn single_notes_as_text() {
        let (_a, t) = folder();
        let f = NotesFolder::new(&t);
        assert_eq!(import_text(&f, "  \n", None).unwrap(), None);
        let p = import_text(&f, "# Shopping\n\n- milk", None)
            .unwrap()
            .unwrap();
        assert_eq!((p.as_str(), f.read(&p).as_str()), ("Shopping.md", "- milk"));
        let p = import_text(&f, "just words", Some("From file"))
            .unwrap()
            .unwrap();
        assert_eq!(p, "From file.md");
        let p = import_text(&f, &format!("{} more", "y".repeat(50)), None)
            .unwrap()
            .unwrap();
        assert_eq!(p, format!("{}.md", "y".repeat(40)));
        assert_eq!(imported_one_words("Shopping.md"), "Added the note Shopping");
        assert_eq!(
            file_entry(".templates/.attachments/m.png").as_deref(),
            Some(".templates/.attachments/m.png")
        );
        assert_eq!(file_entry("a/.x/.attachments/m.png"), None);
        assert!(is_zip(b"PK\x03\x04"));
    }
}
