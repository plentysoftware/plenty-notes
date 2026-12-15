//! The lists on the three tabs, by 0.20.4's rules: the chips (All, Pinned, each top-level folder, a #tag or a
//! sub-folder when one is picked), the search (every word of every note, locked ones by title only, `#ta` finds
//! tags starting "ta", folder names), the five sorts, the Pinned and Recent / Others sections, the empty words, and
//! the Folders and Tags tabs' counts.
//!
//! ```
//! use notes::views::{Sort, View};
//! assert_eq!(Sort::from_key("az"), Sort::Az);
//! assert_eq!(Sort::from_key("nonsense"), Sort::Recent);
//! assert_eq!(View::from_key("grid"), View::Grid);
//! ```

use crate::store::Note;
use crate::words::{fill, w};

/// The sort (setting `sort`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// Recently changed (`recent`, the first).
    Recent,
    /// Changed, oldest first (`oldest`).
    Oldest,
    /// Date made, newest first (`made`).
    Made,
    /// Title, A to Z (`az`).
    Az,
    /// Title, Z to A (`za`).
    Za,
}

impl Sort {
    /// Every sort, in the picker's order.
    pub const ALL: [Sort; 5] = [Sort::Recent, Sort::Oldest, Sort::Made, Sort::Az, Sort::Za];

    /// Its setting value.
    pub fn key(self) -> &'static str {
        match self {
            Sort::Recent => "recent",
            Sort::Oldest => "oldest",
            Sort::Made => "made",
            Sort::Az => "az",
            Sort::Za => "za",
        }
    }

    /// From the setting (anything else is Recently changed).
    pub fn from_key(k: &str) -> Sort {
        Sort::ALL
            .into_iter()
            .find(|s| s.key() == k)
            .unwrap_or(Sort::Recent)
    }

    /// Its words in the picker.
    pub fn words(self) -> String {
        w(match self {
            Sort::Recent => "nt_sort_recent",
            Sort::Oldest => "nt_sort_oldest",
            Sort::Made => "nt_sort_made",
            Sort::Az => "nt_sort_az",
            Sort::Za => "nt_sort_za",
        })
    }
}

/// How the notes show (setting `view`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// List (`list`, the first).
    List,
    /// Compact list, titles only (`compact`).
    Compact,
    /// Grid of cards, two columns (`grid`).
    Grid,
}

impl View {
    /// Every view, in the picker's order.
    pub const ALL: [View; 3] = [View::List, View::Compact, View::Grid];

    /// Its setting value.
    pub fn key(self) -> &'static str {
        match self {
            View::List => "list",
            View::Compact => "compact",
            View::Grid => "grid",
        }
    }

    /// From the setting (anything else is List).
    pub fn from_key(k: &str) -> View {
        View::ALL
            .into_iter()
            .find(|v| v.key() == k)
            .unwrap_or(View::List)
    }

    /// Its words in the picker.
    pub fn words(self) -> String {
        w(match self {
            View::List => "nt_view_list",
            View::Compact => "nt_view_compact",
            View::Grid => "nt_view_grid",
        })
    }
}

/// The chip picked on Notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chip {
    /// All.
    All,
    /// Pinned.
    Pinned,
    /// A #tag (without the #).
    Tag(String),
    /// A folder (and the folders in it).
    Folder(String),
}

impl Chip {
    /// The folder a new note goes in with this chip ("" unless a folder is picked).
    pub fn new_note_folder(&self) -> &str {
        match self {
            Chip::Folder(f) => f,
            _ => "",
        }
    }

    /// A new note's text with this chip: the #tag, two lines down, when a tag is picked.
    pub fn new_note_text(&self) -> Option<String> {
        match self {
            Chip::Tag(t) => Some(format!("\n\n#{t}")),
            _ => None,
        }
    }
}

/// The chips across the top: All, Pinned, the picked #tag, each top-level folder, then a picked sub-folder (by its
/// own name). Each `(chip, words)`.
pub fn chips(folders: &[String], picked: &Chip) -> Vec<(Chip, String)> {
    let mut out = vec![
        (Chip::All, w("notes_all")),
        (Chip::Pinned, w("notes_pinned")),
    ];
    if let Chip::Tag(t) = picked {
        out.push((picked.clone(), format!("#{t}")));
    }
    out.extend(
        folders
            .iter()
            .filter(|f| !f.contains('/'))
            .map(|f| (Chip::Folder(f.clone()), f.clone())),
    );
    if let Chip::Folder(f) = picked {
        if f.contains('/') {
            out.push((picked.clone(), plenty_store::tree::name(f).to_string()));
        }
    }
    out
}

/// A picked chip that's gone (its folder deleted) goes back to All.
pub fn still_there(picked: Chip, folders: &[String]) -> Chip {
    match &picked {
        Chip::Folder(f) if !folders.contains(f) => Chip::All,
        _ => picked,
    }
}

/// Whether a note matches the search (the box's words, trimmed, any case).
pub fn matches(n: &Note, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    n.title().to_lowercase().contains(&q)
        || n.search.contains(&q)
        || q.strip_prefix('#')
            .is_some_and(|t| n.tags.iter().any(|tag| tag.starts_with(t)))
        || n.folder().to_lowercase().contains(&q)
}

fn in_chip(n: &Note, chip: &Chip, pinned: &[String]) -> bool {
    match chip {
        Chip::All => true,
        Chip::Pinned => pinned.contains(&n.path),
        Chip::Tag(t) => n.tags.contains(t),
        Chip::Folder(f) => n.folder() == f || n.folder().starts_with(&format!("{f}/")),
    }
}

/// Notes sorted.
pub fn sorted(mut notes: Vec<Note>, sort: Sort) -> Vec<Note> {
    match sort {
        Sort::Az => notes.sort_by_key(|n| n.title().to_lowercase()),
        Sort::Za => notes.sort_by_key(|n| std::cmp::Reverse(n.title().to_lowercase())),
        Sort::Oldest => notes.sort_by_key(|n| n.modified),
        Sort::Made => notes.sort_by_key(|n| std::cmp::Reverse(n.created)),
        Sort::Recent => notes.sort_by_key(|n| std::cmp::Reverse(n.modified)),
    }
    notes
}

/// The Notes tab's list: the Pinned section (unless the Pinned chip is picked), then Recent (sorted by changed) or
/// Others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    /// Pinned notes shown first (empty with the Pinned chip, where every note is pinned).
    pub pinned: Vec<Note>,
    /// The rest (with the Pinned chip: the pinned ones).
    pub rest: Vec<Note>,
    /// The rest's label ("Recent" or "Others"), when there are pinned ones above.
    pub rest_label: Option<String>,
    /// The words when nothing shows.
    pub empty: Option<String>,
}

/// The Notes tab's list for a chip, a search and a sort.
pub fn listing(all: &[Note], pinned: &[String], chip: &Chip, query: &str, sort: Sort) -> Listing {
    let shown = sorted(
        all.iter()
            .filter(|n| in_chip(n, chip, pinned) && matches(n, query))
            .cloned()
            .collect(),
        sort,
    );
    let (pins, rest): (Vec<Note>, Vec<Note>) =
        shown.into_iter().partition(|n| pinned.contains(&n.path));
    let (pinned_part, rest_part) = if *chip == Chip::Pinned {
        (Vec::new(), pins)
    } else {
        (pins, rest)
    };
    let rest_label = (!pinned_part.is_empty() && !rest_part.is_empty()).then(|| {
        w(if sort == Sort::Recent {
            "nt_recent_label"
        } else {
            "nt_others_label"
        })
    });
    let empty = (pinned_part.is_empty() && rest_part.is_empty()).then(|| {
        if !query.trim().is_empty() {
            w("notes_nothing_found")
        } else if *chip == Chip::Pinned {
            w("nt_no_pinned")
        } else if *chip != Chip::All && !all.is_empty() {
            w("nt_none_here")
        } else {
            w("notes_empty")
        }
    });
    Listing {
        pinned: pinned_part,
        rest: rest_part,
        rest_label,
        empty,
    }
}

/// The Tags tab: each tag with how many notes have it, most-used first, then A to Z.
pub fn tag_counts(all: &[Note]) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for t in all.iter().flat_map(|n| n.tags.iter()) {
        match counts.iter_mut().find(|c| &c.0 == t) {
            Some(c) => c.1 += 1,
            None => counts.push((t.clone(), 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

/// The Folders tab: "Not in a folder" (`""`) then each folder, each with the notes directly in it.
pub fn folder_counts(all: &[Note], folders: &[String]) -> Vec<(String, usize)> {
    std::iter::once(String::new())
        .chain(folders.iter().cloned())
        .map(|f| {
            let n = all.iter().filter(|n| n.folder() == f).count();
            (f, n)
        })
        .collect()
}

/// A tag's words for a screen reader: "#home, 3 notes".
pub fn tag_spoken(tag: &str, n: usize) -> String {
    fill("nt_tag_description", &[tag, &n.to_string()])
}

/// A card's tick pill: "1/4", when it has checkboxes.
pub fn tick_pill(n: &Note) -> Option<String> {
    (n.boxes > 0).then(|| format!("{}/{}", n.ticked, n.boxes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(path: &str, text: &str, modified: i64, created: i64) -> Note {
        Note::of(path, modified, text, Some(created))
    }

    fn all() -> Vec<Note> {
        vec![
            note("b.md", "milk #home #Shopping", 3, 1),
            note("Work/a.md", "plan\n- [ ] x\n- [x] y", 1, 3),
            note("Work/Deep/c.md", "deep", 2, 2),
            note(
                "Locked.md",
                "<!-- plenty-lock v1 600000 AAAAAAAAAAAAAAAAAAAAAA AAAAAAAAAAAAAAAA AAAA -->",
                4,
                4,
            ),
        ]
    }

    fn paths(v: &[Note]) -> Vec<&str> {
        v.iter().map(|n| n.path.as_str()).collect()
    }

    #[test]
    fn chips_search_and_sorts() {
        let folders = vec!["Work".to_string(), "Work/Deep".to_string()];
        let c = chips(&folders, &Chip::Folder("Work/Deep".into()));
        let words: Vec<_> = c.iter().map(|x| x.1.as_str()).collect();
        assert_eq!(words, ["All", "Pinned", "Work", "Deep"]);
        assert_eq!(chips(&folders, &Chip::Tag("home".into()))[2].1, "#home");
        assert_eq!(
            still_there(Chip::Folder("Gone".into()), &folders),
            Chip::All
        );
        let a = all();
        let pinned = vec!["Work/a.md".to_string()];
        let l = listing(&a, &pinned, &Chip::All, "", Sort::Recent);
        assert_eq!(paths(&l.pinned), ["Work/a.md"]);
        assert_eq!(paths(&l.rest), ["Locked.md", "b.md", "Work/Deep/c.md"]);
        assert_eq!(l.rest_label.as_deref(), Some("Recent"));
        let l = listing(&a, &pinned, &Chip::All, "", Sort::Az);
        assert_eq!(l.rest_label.as_deref(), Some("Others"));
        assert_eq!(paths(&l.rest), ["b.md", "Work/Deep/c.md", "Locked.md"]);
        assert_eq!(
            paths(&sorted(a.clone(), Sort::Made)),
            ["Locked.md", "Work/a.md", "Work/Deep/c.md", "b.md"]
        );
        assert_eq!(paths(&sorted(a.clone(), Sort::Oldest))[0], "Work/a.md");
        assert_eq!(paths(&sorted(a.clone(), Sort::Za))[0], "Locked.md");
        // search: words, #tag starts, folders; a locked note by its title only
        assert_eq!(
            paths(&listing(&a, &[], &Chip::All, "MILK", Sort::Az).rest),
            ["b.md"]
        );
        assert_eq!(
            paths(&listing(&a, &[], &Chip::All, "#sho", Sort::Az).rest),
            ["b.md"]
        );
        assert_eq!(
            paths(&listing(&a, &[], &Chip::All, "deep", Sort::Az).rest),
            ["Work/Deep/c.md"]
        );
        assert_eq!(
            paths(&listing(&a, &[], &Chip::All, "lock", Sort::Az).rest),
            ["Locked.md"]
        );
        assert_eq!(
            paths(&listing(&a, &[], &Chip::All, "plenty-lock", Sort::Az).rest),
            Vec::<&str>::new()
        );
        assert_eq!(
            paths(&listing(&a, &[], &Chip::Folder("Work".into()), "", Sort::Az).rest),
            ["Work/a.md", "Work/Deep/c.md"]
        );
        assert_eq!(
            paths(&listing(&a, &pinned, &Chip::Pinned, "", Sort::Az).rest),
            ["Work/a.md"]
        );
        assert_eq!(
            paths(&listing(&a, &[], &Chip::Tag("home".into()), "", Sort::Az).rest),
            ["b.md"]
        );
    }

    #[test]
    fn empty_words() {
        let a = all();
        assert_eq!(
            listing(&[], &[], &Chip::All, "", Sort::Recent)
                .empty
                .unwrap(),
            "No notes yet. Tap + to write one."
        );
        assert_eq!(
            listing(&a, &[], &Chip::All, "zzz", Sort::Recent)
                .empty
                .unwrap(),
            "No notes match."
        );
        assert_eq!(
            listing(&a, &[], &Chip::Pinned, "", Sort::Recent)
                .empty
                .unwrap(),
            "No pinned notes. Select a note and tap Pin."
        );
        assert_eq!(
            listing(&a, &[], &Chip::Folder("Empty".into()), "", Sort::Recent)
                .empty
                .unwrap(),
            "No notes here yet. Tap + to write one."
        );
        assert!(listing(&a, &[], &Chip::All, "", Sort::Recent)
            .empty
            .is_none());
    }

    #[test]
    fn tabs_counts() {
        let mut a = all();
        a.push(note("x.md", "#home #away", 0, 0));
        assert_eq!(
            tag_counts(&a),
            [
                ("home".to_string(), 2),
                ("away".to_string(), 1),
                ("shopping".to_string(), 1)
            ]
        );
        assert_eq!(
            folder_counts(&a, &["Work".into()]),
            [(String::new(), 3), ("Work".to_string(), 1)]
        );
        assert_eq!(tag_spoken("home", 2), "#home, 2 notes");
        assert_eq!(tick_pill(&a[1]).as_deref(), Some("1/2"));
        assert_eq!(tick_pill(&a[0]), None);
        assert_eq!(
            Chip::Tag("home".into()).new_note_text().as_deref(),
            Some("\n\n#home")
        );
        assert_eq!(Chip::Folder("W".into()).new_note_folder(), "W");
        assert_eq!(Sort::Made.words(), "Date made, newest first");
        assert_eq!(View::Compact.words(), "Compact list (titles only)");
    }
}
