//! Photos and files in notes, where and how 0.20.4 keeps them: each sits next to its note in `.attachments` in the
//! note's folder, linked the ordinary Markdown way (`![photo](.attachments/photo-20261206-093000.jpg)`), so other
//! Markdown apps and computers still show it. Photos are made smaller and saved again as JPEG (which leaves out
//! where and with what phone they were taken); other files go in as they are. In a locked note they're sealed with
//! the note's key (`PNLOCK1`).
//!
//! ```
//! use notes::files::{path_of, markdown, safe_name};
//! assert_eq!(path_of("Recipes/Pasta.md", "p.jpg"), "Recipes/.attachments/p.jpg");
//! assert_eq!(markdown("p.jpg"), "![p](.attachments/p.jpg)");
//! assert_eq!(markdown("plan.pdf"), "[📎 plan.pdf](.attachments/plan.pdf)");
//! assert_eq!(safe_name("My (big) plan #2.pdf"), "My-big-plan-2.pdf");
//! ```

use std::io;

use plenty_crypto::notelock::{self, NoteKey};
use plenty_store::tree::{self, Tree};
use plenty_ui::picture::{self, Format, Read};

use crate::names::{take16, BIN_FILES};
use crate::text::{linked, ATTACHMENTS};

/// The biggest file a note can hold (50 MB).
pub const MAX_FILE: u64 = 50 * 1024 * 1024;
/// Files up to this go to Plenty Connect in one go; bigger ones in pieces.
pub const SMALL: u64 = 8_000_000;
/// The longest side a photo keeps.
pub const MAX_SIDE: u32 = 2560;
/// The JPEG quality photos are saved at.
pub const QUALITY: u8 = 85;

const IMAGE: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "heic", "heif", "avif",
];

fn ext_of(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default()
}

/// Where a note's file is, from the top of the notes folder.
pub fn path_of(note_path: &str, name: &str) -> String {
    tree::join(&dir_of(note_path), name)
}

/// The `.attachments` folder of a note's folder.
pub fn dir_of(note_path: &str) -> String {
    tree::join(tree::parent(note_path), ATTACHMENTS)
}

/// Whether a file is a picture, by its name.
pub fn is_image(name: &str) -> bool {
    IMAGE.contains(&ext_of(name).as_str())
}

/// A file's kind, by its name (what Android's list gives for the common ones; anything else is plain bytes).
pub fn mime(name: &str) -> &'static str {
    match ext_of(name).as_str() {
        "md" => "text/markdown",
        "txt" => "text/plain",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/x-ms-bmp",
        "heic" => "image/heic",
        "heif" => "image/heif",
        "avif" => "image/avif",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "csv" => "text/comma-separated-values",
        "html" | "htm" => "text/html",
        "json" => "application/json",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "wav" => "audio/x-wav",
        "mp4" => "video/mp4",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "odt" => "application/vnd.oasis.opendocument.text",
        _ => "application/octet-stream",
    }
}

/// How a file is written into a note: a picture for a photo, a link with 📎 for anything else.
pub fn markdown(name: &str) -> String {
    if is_image(name) {
        let base = name.rsplit_once('.').map(|(b, _)| b).unwrap_or(name);
        format!("![{base}]({ATTACHMENTS}/{name})")
    } else {
        format!("[📎 {name}]({ATTACHMENTS}/{name})")
    }
}

/// A file name that's safe everywhere and fits a Markdown link: spaces, slashes, brackets and `#` `%` become `-`,
/// no `-` right before the dot, none at the ends, at most 80 long; "file" when nothing is left.
pub fn safe_name(name: &str) -> String {
    let bad = |c: char| c.is_whitespace() || "\\/:*?\"<>|()[]#%".contains(c);
    let mut out = String::new();
    let mut in_bad = false;
    for c in crate::names::trim(name).chars() {
        if bad(c) {
            if !in_bad {
                out.push('-');
            }
            in_bad = true;
        } else {
            out.push(c);
            in_bad = false;
        }
    }
    // "-+\." → "."
    while let Some(i) = out.find("-.") {
        let start = out
            .get(..i)
            .map(|s| s.trim_end_matches('-').len())
            .unwrap_or(i);
        out.replace_range(start..i + 1, "");
    }
    let t = out.trim_matches(['-', '.']);
    let cut = take16(t, 80);
    if cut.is_empty() {
        "file".into()
    } else {
        cut.to_string()
    }
}

/// A name not taken in the note's folder's files (any case): "photo.jpg", "photo-2.jpg"…
pub fn free(t: &dyn Tree, note_path: &str, name: &str) -> io::Result<String> {
    let taken: Vec<String> = t
        .list(&dir_of(note_path))?
        .into_iter()
        .filter(|e| !e.dir)
        .map(|e| e.name.to_lowercase())
        .collect();
    if !taken.contains(&name.to_lowercase()) {
        return Ok(name.to_string());
    }
    let (base, ext) = match name.rsplit_once('.') {
        Some((b, e)) if !e.is_empty() => (b, format!(".{e}")),
        _ => (name, String::new()),
    };
    let mut n = 2;
    loop {
        let c = format!("{base}-{n}{ext}");
        if !taken.contains(&c.to_lowercase()) {
            return Ok(c);
        }
        n += 1;
    }
}

/// A file added to a note: its name in the folder and how it's written in the note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    /// Its name in `.attachments`.
    pub name: String,
    /// The Markdown to put in the note.
    pub markdown: String,
}

/// Why a file couldn't go in a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddProblem {
    /// Bigger than 50 MB.
    TooBig,
    /// It couldn't be read or written.
    Unreadable(String),
}

impl AddProblem {
    /// What to tell the person.
    pub fn words(&self) -> String {
        match self {
            AddProblem::TooBig => {
                crate::words::fill("nf_too_big", &[&(MAX_FILE / 1024 / 1024).to_string()])
            }
            AddProblem::Unreadable(_) => crate::words::w("nf_cant_read"),
        }
    }
}

/// Saves `bytes` as the file `wanted` (made safe and free) next to the note, sealed with the note's key when it's
/// locked.
pub fn save(
    t: &dyn Tree,
    note_path: &str,
    wanted: &str,
    bytes: &[u8],
    key: Option<&NoteKey>,
) -> Result<Added, AddProblem> {
    if bytes.len() as u64 > MAX_FILE {
        return Err(AddProblem::TooBig);
    }
    let bad = |e: io::Error| AddProblem::Unreadable(e.to_string());
    let name = free(t, note_path, &safe_name(wanted)).map_err(bad)?;
    let out = match key {
        Some(k) => {
            notelock::seal_bytes(bytes, k).map_err(|e| AddProblem::Unreadable(e.to_string()))?
        }
        None => bytes.to_vec(),
    };
    tree::write_all(t, &path_of(note_path, &name), &out).map_err(bad)?;
    Ok(Added {
        markdown: markdown(&name),
        name,
    })
}

/// A photo or file coming into a note, ready to save: a photo made smaller and saved again as JPEG at 85 (which
/// drops where and with what phone it was taken), turned upright first; moving pictures (GIF), WebP under 4 MB and
/// PNG under 3 MB that already fit stay exactly as they are, as does anything that isn't a picture Plenty can read.
/// `stamp` is the time as `yyyyMMdd-HHmmss`, for a camera's own name ("IMG_…", "PXL_…", "image…", "file", digits),
/// which becomes `photo-<stamp>.jpg`.
pub fn prepare(bytes: Vec<u8>, kind: &str, original: &str, stamp: &str) -> (Vec<u8>, String) {
    let ext = ext_of(original);
    let photo = kind.starts_with("image/") || is_image(original);
    if !photo {
        return (bytes, safe_name(original));
    }
    let keep = (bytes, safe_name(original));
    if kind == "image/gif" || ext == "gif" {
        return keep;
    }
    if (kind == "image/webp" || ext == "webp") && keep.0.len() < 4 * 1024 * 1024 {
        return keep;
    }
    let Ok((w, h)) = picture::size_of(&keep.0) else {
        return keep;
    };
    let png =
        kind == "image/png" || ext == "png" || picture::format_of(&keep.0) == Some(Format::Png);
    if png && keep.0.len() < 3 * 1024 * 1024 && w.max(h) <= MAX_SIDE {
        return keep;
    }
    let read = Read {
        max_side: MAX_SIDE,
        upright: true,
    };
    let Ok(jpeg) = picture::decode(&keep.0, &read).and_then(|p| p.to_jpeg(QUALITY)) else {
        return keep;
    };
    let lower = original.to_lowercase();
    let digits = {
        let stem = original.split_once('.').map(|(s, _)| s).unwrap_or(original);
        !stem.is_empty() && stem.chars().all(|c| c.is_ascii_digit())
    };
    let camera = lower.starts_with("img")
        || lower.starts_with("pxl")
        || lower.starts_with("image")
        || original == "file"
        || digits;
    let base = if camera {
        format!("photo-{stamp}")
    } else {
        safe_name(
            original
                .rsplit_once('.')
                .map(|(b, _)| b)
                .unwrap_or(original),
        )
    };
    (jpeg, format!("{base}.jpg"))
}

/// A file in a note, opened (with the note's key when it's locked). None when it isn't there.
pub fn read(
    t: &dyn Tree,
    note_path: &str,
    name: &str,
    key: Option<&NoteKey>,
) -> io::Result<Option<Vec<u8>>> {
    let p = path_of(note_path, name);
    if t.info(&p).is_none() {
        return Ok(None);
    }
    let bytes = tree::read_all(t, &p, MAX_FILE + 64)?;
    Ok(Some(match key {
        Some(k) => notelock::open_bytes(&bytes, k)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?,
        None => bytes,
    }))
}

/// Takes a file out of a note (the editor takes its link out of the text).
pub fn remove(t: &dyn Tree, note_path: &str, name: &str) -> io::Result<()> {
    t.remove(&path_of(note_path, name))
}

/// Moves a file within the tree, copying where a rename isn't possible.
fn carry(t: &dyn Tree, from: &str, to: &str) -> io::Result<()> {
    t.rename(from, to)
}

/// A note moved to another folder: its files go with it. The note's text, with a link changed where a file had to
/// get a new name (one of the same name was already there).
pub fn moved(t: &dyn Tree, from: &str, to: &str, text: &str) -> io::Result<String> {
    if tree::parent(from) == tree::parent(to) {
        return Ok(text.to_string());
    }
    let mut out = text.to_string();
    for name in linked(text) {
        let src = path_of(from, &name);
        if t.info(&src).is_none() {
            continue;
        }
        let new_name = free(t, to, &name)?;
        carry(t, &src, &path_of(to, &new_name))?;
        if new_name != name {
            out = out.replace(
                &format!("{ATTACHMENTS}/{name}"),
                &format!("{ATTACHMENTS}/{new_name}"),
            );
        }
    }
    Ok(out)
}

/// A note went to the bin (deleted at `at`): its files go with it to `.trash/.files/<at>`, unless another note in
/// its folder links the same file. `others` are the texts of the other notes in that folder.
pub fn to_bin(t: &dyn Tree, path: &str, text: &str, at: i64, others: &[String]) -> io::Result<()> {
    let used: Vec<String> = others.iter().flat_map(|o| linked(o)).collect();
    for name in linked(text) {
        if used.contains(&name) {
            continue;
        }
        let src = path_of(path, &name);
        if t.info(&src).is_none() {
            continue;
        }
        carry(t, &src, &format!("{BIN_FILES}/{at}/{name}"))?;
    }
    Ok(())
}

/// A note came back from the bin to `path`: its files go back next to it. Its text, with links fixed where a file
/// had to get a new name.
pub fn from_bin(t: &dyn Tree, at: i64, path: &str, text: &str) -> io::Result<String> {
    let dir = format!("{BIN_FILES}/{at}");
    let mut out = text.to_string();
    for e in t.list(&dir)?.into_iter().filter(|e| !e.dir) {
        let new_name = free(t, path, &e.name)?;
        carry(t, &format!("{dir}/{}", e.name), &path_of(path, &new_name))?;
        if new_name != e.name {
            out = out.replace(
                &format!("{ATTACHMENTS}/{}", e.name),
                &format!("{ATTACHMENTS}/{new_name}"),
            );
        }
    }
    t.remove_dir(&dir)?;
    Ok(out)
}

/// A note gone from the bin for good: its files go too.
pub fn drop_from_bin(t: &dyn Tree, at: i64) -> io::Result<()> {
    t.remove_dir(&format!("{BIN_FILES}/{at}"))
}

/// Files no note links to any more, older than 30 days before `now` (in each folder's `.attachments`, the top's
/// included): deleted, like the bin. `notes` are every note's path and text; `folders` every folder.
pub fn tidy(
    t: &dyn Tree,
    notes: &[(String, String)],
    folders: &[String],
    now: i64,
) -> io::Result<usize> {
    let cutoff = now - crate::bin::DAYS * 24 * 3_600_000;
    let used: Vec<String> = notes
        .iter()
        .flat_map(|(p, text)| linked(text).into_iter().map(move |n| path_of(p, &n)))
        .collect();
    let mut gone = 0;
    for f in std::iter::once(String::new()).chain(folders.iter().cloned()) {
        let dir = tree::join(&f, ATTACHMENTS);
        for e in t.list(&dir)?.into_iter().filter(|e| !e.dir) {
            let p = tree::join(&dir, &e.name);
            if !used.contains(&p) && e.modified > 0 && e.modified < cutoff {
                t.remove(&p)?;
                gone += 1;
            }
        }
    }
    Ok(gone)
}

/// A photo's words, read on the phone (Plenty Core's `plenty-ocr`; held for Declan's go, STATUS), put into the note
/// on the line under the photo's link (or at the end when the link isn't found), with an empty line before.
///
/// ```
/// use notes::files::text_under;
/// assert_eq!(text_under("a\n![r](.attachments/r.jpg)\nb", "r.jpg", "MILK 2.50"), "a\n![r](.attachments/r.jpg)\n\nMILK 2.50\nb");
/// ```
pub fn text_under(text: &str, name: &str, words: &str) -> String {
    let words = words.trim();
    if words.is_empty() {
        return text.to_string();
    }
    let link = format!("{ATTACHMENTS}/{name}");
    match text.find(&link) {
        Some(at) => {
            let end = text
                .get(at..)
                .and_then(|r| r.find('\n'))
                .map(|n| at + n)
                .unwrap_or(text.len());
            format!(
                "{}\n\n{words}{}",
                text.get(..end).unwrap_or(text),
                text.get(end..).unwrap_or("")
            )
        }
        None => format!("{}\n\n{words}", text.trim_end()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_store::tree::{read_all, write_all, DirTree};

    #[test]
    fn names_for_files() {
        assert_eq!(safe_name("  "), "file");
        assert_eq!(safe_name("a  b--.txt"), "a-b.txt");
        assert_eq!(safe_name("-.hidden-"), "hidden");
        assert_eq!(safe_name("x/y\\z:1.png"), "x-y-z-1.png");
        assert!(is_image("A.JPEG") && !is_image("a.pdf"));
        assert_eq!(mime("a.JPG"), "image/jpeg");
        assert_eq!(mime("a.unknown"), "application/octet-stream");
        assert_eq!(dir_of("a.md"), ".attachments");
    }

    #[test]
    fn files_go_with_their_note() {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        let a = save(&t, "Work/Plan.md", "photo.jpg", b"one", None).unwrap();
        assert_eq!(a.name, "photo.jpg");
        let b = save(&t, "Work/Other.md", "Photo.JPG", b"two", None).unwrap();
        assert_eq!(b.name, "Photo-2.JPG");
        // moving to a folder that already has a photo.jpg: renamed, and the link follows
        write_all(&t, "Home/.attachments/photo.jpg", b"old").unwrap();
        let text = format!("x {}", a.markdown);
        let moved_text = moved(&t, "Work/Plan.md", "Home/Plan.md", &text).unwrap();
        assert_eq!(moved_text, "x ![photo](.attachments/photo-2.jpg)");
        assert_eq!(
            read_all(&t, "Home/.attachments/photo-2.jpg", 9).unwrap(),
            b"one"
        );
        assert!(t.info("Work/.attachments/photo.jpg").is_none());
        // to the bin and back; a file another note uses stays
        let shared = format!("{} {}", markdown("photo-2.jpg"), markdown("photo.jpg"));
        to_bin(
            &t,
            "Home/Plan.md",
            &shared,
            77,
            &["![](.attachments/photo.jpg)".into()],
        )
        .unwrap();
        assert!(t.info(".trash/.files/77/photo-2.jpg").is_some());
        assert!(t.info("Home/.attachments/photo.jpg").is_some());
        let back = from_bin(&t, 77, "Home/Plan.md", &shared).unwrap();
        assert_eq!(back, shared);
        assert!(t.info(".trash/.files/77").is_none());
        assert_eq!(
            read(&t, "Home/Plan.md", "photo-2.jpg", None)
                .unwrap()
                .unwrap(),
            b"one"
        );
        assert!(read(&t, "Home/Plan.md", "nope.jpg", None)
            .unwrap()
            .is_none());
    }

    #[test]
    fn a_locked_notes_files_are_sealed() {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        let key = notelock::key_with("password1", &[3; 16], 100_000);
        save(&t, "a.md", "f.txt", b"secret file", Some(&key)).unwrap();
        let raw = read_all(&t, ".attachments/f.txt", 999).unwrap();
        assert!(notelock::is_sealed_bytes(&raw));
        assert_eq!(
            read(&t, "a.md", "f.txt", Some(&key)).unwrap().unwrap(),
            b"secret file"
        );
        assert_eq!(
            save(&t, "a.md", "big", &vec![0; MAX_FILE as usize + 1], None).unwrap_err(),
            AddProblem::TooBig
        );
        assert_eq!(
            AddProblem::TooBig.words(),
            "That file is too big for a note (the biggest is 50 MB)."
        );
    }

    #[test]
    fn photos_are_made_smaller_and_saved_again() {
        // a 3000 × 10 JPEG: saved again at 2560 across, named by the time for a camera's name
        let pic =
            plenty_ui::picture::Picture::from_argb(3000, 10, vec![0xFF33_6699; 30_000]).unwrap();
        let jpeg = pic.to_jpeg(95).unwrap();
        let (out, name) = prepare(
            jpeg,
            "image/jpeg",
            "PXL_20261206_093000.jpg",
            "20261206-093000",
        );
        assert_eq!(name, "photo-20261206-093000.jpg");
        assert_eq!(picture::size_of(&out).unwrap(), (2560, 8));
        // a small PNG that fits stays as it is, under its own name
        let png = plenty_ui::picture::Picture::from_argb(20, 20, vec![0x8000_FF00; 400])
            .unwrap()
            .to_png()
            .unwrap();
        let (same, n) = prepare(png.clone(), "image/png", "Map (old).png", "x");
        assert_eq!((same, n.as_str()), (png, "Map-old.png"));
        // a big PNG becomes a JPEG with its own name
        let wide = plenty_ui::picture::Picture::from_argb(3000, 4, vec![0xFF00_0000; 12_000])
            .unwrap()
            .to_png()
            .unwrap();
        let (_, n) = prepare(wide, "image/png", "Map.png", "x");
        assert_eq!(n, "Map.jpg");
        // not a picture, and a GIF: as they are
        assert_eq!(
            prepare(b"%PDF".to_vec(), "application/pdf", "a b.pdf", "x").1,
            "a-b.pdf"
        );
        assert_eq!(
            prepare(b"GIF89a".to_vec(), "image/gif", "x.gif", "x").0,
            b"GIF89a"
        );
        assert_eq!(
            prepare(b"junk".to_vec(), "image/jpeg", "1234.jpg", "x").1,
            "1234.jpg"
        );
    }

    #[test]
    fn words_read_from_a_photo() {
        assert_eq!(text_under("x", "r.jpg", "  "), "x");
        assert_eq!(text_under("x\n", "gone.jpg", "W"), "x\n\nW");
        assert_eq!(
            text_under("![r](.attachments/r.jpg)", "r.jpg", "W"),
            "![r](.attachments/r.jpg)\n\nW"
        );
    }

    #[test]
    fn unlinked_files_go_after_30_days() {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        write_all(&t, ".attachments/used.jpg", b"1").unwrap();
        write_all(&t, ".attachments/old.jpg", b"1").unwrap();
        write_all(&t, "W/.attachments/new.jpg", b"1").unwrap();
        let day = 24 * 3_600_000_i64;
        let now = 100 * day;
        t.set_modified(".attachments/used.jpg", day);
        t.set_modified(".attachments/old.jpg", day);
        t.set_modified("W/.attachments/new.jpg", now - day);
        let notes = vec![("a.md".to_string(), markdown("used.jpg"))];
        assert_eq!(tidy(&t, &notes, &["W".into()], now).unwrap(), 1);
        assert!(t.info(".attachments/old.jpg").is_none());
        assert!(t.info(".attachments/used.jpg").is_some());
    }
}
