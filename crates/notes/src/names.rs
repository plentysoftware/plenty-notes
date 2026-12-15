//! Names and places, exactly as 0.20.4 makes them: a note's title is its file's name; file names from titles; free
//! names ("Shopping 2.md"); paths from outside made safe; the bin's file names; and the ids Plenty Connect and Sync
//! with another device know each note, folder and template by (from the path's hash, so the same note at the same
//! place is one note everywhere).
//!
//! Lengths count as Java counts them (UTF-16 units), so a cut falls where 0.20.4's did.
//!
//! ```
//! use notes::names::{file_name, title_of, id_of};
//! assert_eq!(file_name("Shopping: Friday"), "Shopping  Friday.md");
//! assert_eq!(title_of("Recipes/Pasta.md"), "Pasta");
//! assert_eq!(id_of("Pasta.md").len(), 32);
//! ```

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

/// The recycle bin's folder in the notes folder.
pub const TRASH: &str = ".trash";
/// Where the bin keeps the photos and files of notes in it (`.trash/.files/<when it was deleted>`).
pub const BIN_FILES: &str = ".trash/.files";
/// In a bin file's name, between the folders of where it was (a `/` can't be in a file name).
pub const TRASH_SLASH: &str = " ⁄ ";
/// A note with no title is saved as this.
pub const UNTITLED: &str = "Untitled";

/// The first `n` UTF-16 units of `s` (never splitting a letter: one that would cross the line is left out).
pub fn take16(s: &str, n: usize) -> &str {
    let mut used = 0;
    for (i, c) in s.char_indices() {
        used += c.len_utf16();
        if used > n {
            return s.get(..i).unwrap_or(s);
        }
    }
    s
}

/// How long `s` is as Java counts (UTF-16 units).
pub fn len16(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// Kotlin's `trim()`: whitespace off both ends (Java's `isWhitespace`, close to Rust's).
pub fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace())
}

/// Whether a file is a note: `.md` or `.txt`, any case.
pub fn is_note(name: &str) -> bool {
    let l = name.to_lowercase();
    l.ends_with(".md") || l.ends_with(".txt")
}

/// A note's title: its file's name without the folders, `.md` or `.txt` (each taken off once, as 0.20.4).
pub fn title_of(path: &str) -> &str {
    let name = plenty_store::tree::name(path);
    let name = name.strip_suffix(".md").unwrap_or(name);
    name.strip_suffix(".txt").unwrap_or(name)
}

/// The folder a note is in (`""` at the top).
pub fn folder_of(path: &str) -> &str {
    plenty_store::tree::parent(path)
}

/// A safe file name from a title: characters file systems refuse become spaces, trimmed, at most 80 long,
/// "Untitled" when nothing is left, then `.md`.
pub fn file_name(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| {
            if "\\/:*?\"<>|\n\r\t".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let cut = take16(trim(&clean), 80);
    format!("{}.md", if cut.is_empty() { UNTITLED } else { cut })
}

/// A free name for `path` where `taken` says what's there: itself, else "Shopping 2.md", "Shopping 3.md"… (the end
/// after the path's last dot is kept; a path with no dot gets `.md`).
pub fn unique(path: &str, taken: &dyn Fn(&str) -> bool) -> String {
    if !taken(path) {
        return path.to_string();
    }
    let ext = match path.rsplit_once('.') {
        Some((_, e)) => format!(".{e}"),
        None => ".md".to_string(),
    };
    let base = path.strip_suffix(ext.as_str()).unwrap_or(path);
    let mut n = 2;
    loop {
        let p = format!("{base} {n}{ext}");
        if !taken(&p) {
            return p;
        }
        n += 1;
    }
}

/// A path from the server, another phone or a .zip made safe for the notes folder: characters some folders can't
/// hold become spaces, empty parts go, and nothing hidden (`.trash`), `.`, `..` or longer than 120 is taken. A note
/// must end in `.md` or `.txt`. None when nothing usable is left.
///
/// ```
/// use notes::names::safe_path;
/// assert_eq!(safe_path(Some("Work//Plan?.md"), true).as_deref(), Some("Work/Plan .md"));
/// assert_eq!(safe_path(Some("../x.md"), true), None);
/// assert_eq!(safe_path(Some(".trash/x.md"), true), None);
/// assert_eq!(safe_path(Some("Work"), true), None);
/// assert_eq!(safe_path(Some("Work"), false).as_deref(), Some("Work"));
/// ```
pub fn safe_path(path: Option<&str>, note: bool) -> Option<String> {
    let parts: Vec<String> = path
        .unwrap_or("")
        .split('/')
        .map(|p| {
            let s: String = p
                .chars()
                .map(|c| {
                    if "\\:*?\"<>|\n\r\t".contains(c) || (c as u32) < 32 {
                        ' '
                    } else {
                        c
                    }
                })
                .collect();
            trim(&s).to_string()
        })
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty()
        || parts
            .iter()
            .any(|p| p == "." || p == ".." || p.starts_with('.') || len16(p) > 120)
    {
        return None;
    }
    let p = parts.join("/");
    if note && !is_note(&p) {
        return None;
    }
    Some(p)
}

/// A bin file's name: when it was deleted, then where it was ("1700000000000 Recipes ⁄ Pasta.md"). Too long for a
/// folder (over 200), just the note's own name, cut to 150 (it goes back to the top).
pub fn trash_name(at: i64, path: &str) -> String {
    let full = format!("{at} {}", path.replace('/', TRASH_SLASH));
    if len16(&full) <= 200 {
        full
    } else {
        format!("{at} {}", take16(plenty_store::tree::name(path), 150))
    }
}

/// When a note in the bin was deleted, from its file's name (None for a name that doesn't start with a number).
pub fn trashed_at(trashed: &str) -> Option<i64> {
    trashed.split(' ').next().and_then(|n| n.parse().ok())
}

/// Where a note in the bin was. Bins from before 0.9 knew only the name: those go back to the top.
pub fn trashed_path(trashed: &str) -> String {
    let after = trashed.split_once(' ').map(|(_, a)| a).unwrap_or(trashed);
    let parts: Vec<&str> = after
        .split(TRASH_SLASH)
        .map(trim)
        .filter(|p| !p.is_empty() && *p != "." && *p != ".." && !p.starts_with('.'))
        .collect();
    let joined = if parts.is_empty() {
        "Untitled.md".to_string()
    } else {
        parts.join("/")
    };
    if is_note(&joined) {
        joined
    } else {
        format!("{joined}.md")
    }
}

/// A folder as a key in the sharing list and the folder ids: with one `/` on the end.
pub fn folder_key(folder: &str) -> String {
    format!("{}/", folder.trim_end_matches('/'))
}

/// A note's id on Plenty Connect (after the phone's prefix), from its path: the SHA-256's base64url, 32 long.
pub fn id_of(path: &str) -> String {
    let h = URL_SAFE_NO_PAD.encode(Sha256::digest(path.as_bytes()));
    h.get(..32).unwrap_or(&h).to_string()
}

/// A folder's id on Plenty Connect: `f` and 31 of its key's hash.
pub fn folder_id_of(folder: &str) -> String {
    format!("f{}", take16(&id_of(&folder_key(folder)), 31))
}

/// A template's id on Plenty Connect: `t` and 31 of its path's hash.
pub fn template_id_of(path: &str) -> String {
    format!("t{}", take16(&id_of(path), 31))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_from_titles() {
        assert_eq!(file_name(""), "Untitled.md");
        assert_eq!(file_name("  \n "), "Untitled.md");
        assert_eq!(file_name("a/b\\c"), "a b c.md");
        assert_eq!(
            file_name(&"x".repeat(100)),
            format!("{}.md", "x".repeat(80))
        );
        // an emoji is two units, as in Java
        assert_eq!(len16(&file_name(&"🙂".repeat(50))), 80 + 3);
        assert_eq!(title_of("a.txt"), "a");
        assert_eq!(title_of("a.md.txt"), "a.md");
        assert_eq!(folder_of("a/b/c.md"), "a/b");
    }

    #[test]
    fn free_names() {
        let here = ["Shopping.md", "Shopping 2.md", "Work/Plan.txt"];
        let taken = |p: &str| here.contains(&p);
        assert_eq!(unique("Shopping.md", &taken), "Shopping 3.md");
        assert_eq!(unique("Other.md", &taken), "Other.md");
        assert_eq!(unique("Work/Plan.txt", &taken), "Work/Plan 2.txt");
    }

    #[test]
    fn bin_names_both_ways() {
        let n = trash_name(1_700_000_000_000, "Recipes/Dinner/Pasta.md");
        assert_eq!(n, "1700000000000 Recipes ⁄ Dinner ⁄ Pasta.md");
        assert_eq!(trashed_path(&n), "Recipes/Dinner/Pasta.md");
        assert_eq!(trashed_at(&n), Some(1_700_000_000_000));
        // too long: just the name, back at the top
        let long = format!("{}/Pasta.md", "f".repeat(250));
        assert_eq!(trash_name(5, &long), "5 Pasta.md");
        // older bins, and names that try to reach out
        assert_eq!(trashed_path("1 Pasta"), "Pasta.md");
        assert_eq!(trashed_path("1 .. ⁄ .hidden ⁄ x.md"), "x.md");
        assert_eq!(trashed_path("nothing"), "nothing.md");
        assert_eq!(trashed_path("1 "), "Untitled.md");
    }

    #[test]
    fn ids_from_paths() {
        // SHA-256("Pasta.md") in base64url, 32 long
        let full = URL_SAFE_NO_PAD.encode(Sha256::digest(b"Pasta.md"));
        assert_eq!(id_of("Pasta.md"), full[..32]);
        assert_eq!(folder_key("Work"), "Work/");
        assert_eq!(folder_key("Work//"), "Work/");
        assert_eq!(folder_id_of("Work"), format!("f{}", &id_of("Work/")[..31]));
        assert_eq!(template_id_of(".templates/To do.md").len(), 32);
        assert!(template_id_of(".templates/To do.md").starts_with('t'));
    }
}
