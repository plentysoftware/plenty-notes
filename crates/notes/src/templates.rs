//! Templates for new notes: ordinary `.md` files in `.templates` at the top of the notes folder, so they go wherever
//! the notes go. A template's name is the new note's title; `{{date}}`, `{{time}}` and `{{weekday}}` in the name or
//! text are filled in when it's used, and its photos and files are copied into each note made from it. The five
//! starters are made once (`templates_started`); deleting them all doesn't bring them back.
//!
//! ```
//! use notes::templates::{fill_with, shown};
//! assert_eq!(fill_with("Journal {{ Date }} {{weekday}}", "15/12/2026", "9:40 am", "Tuesday"), "Journal 15/12/2026 Tuesday");
//! assert_eq!(shown("Journal {{date}}"), "Journal (date)");
//! ```

use std::io;

use plenty_store::tree::{self, Tree};

use crate::files;
use crate::names::{file_name, is_note, title_of};
use crate::store::NotesFolder;
use crate::text::{linked, ATTACHMENTS};
use crate::words::w;

/// The templates' folder.
pub const DIR: &str = ".templates";
/// The setting saying the starters were made (this phone's own).
pub const STARTED: &str = "templates_started";

/// One template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// Its name (the file's, without `.md`).
    pub name: String,
    /// Its path (`.templates/Journal {{date}}.md`).
    pub path: String,
}

impl Template {
    /// The name as people read it: "Journal {{date}}" shows as "Journal (date)".
    pub fn shown(&self) -> String {
        shown(&self.name)
    }
}

/// Each `{{ word }}` shown as `(word)`, lower case.
pub fn shown(name: &str) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(open) = rest.find("{{") {
        let (before, after) = rest.split_at(open);
        out.push_str(before);
        let inner = after.get(2..).unwrap_or("");
        match inner.find("}}") {
            Some(close) => {
                let word = inner.get(..close).unwrap_or("").trim();
                if !word.is_empty() && word.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    out.push('(');
                    out.push_str(&word.to_lowercase());
                    out.push(')');
                } else {
                    out.push_str(after.get(..close + 4).unwrap_or(after));
                }
                rest = inner.get(close + 2..).unwrap_or("");
            }
            None => {
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Whether a path is a template's.
pub fn is_template(path: &str) -> bool {
    path.starts_with(&format!("{DIR}/"))
}

/// Every template, by name (A to Z, any case).
pub fn list(t: &dyn Tree) -> io::Result<Vec<Template>> {
    let mut out: Vec<Template> = t
        .list(DIR)?
        .into_iter()
        .filter(|e| !e.dir && is_note(&e.name))
        .map(|e| Template {
            name: title_of(&e.name).to_string(),
            path: tree::join(DIR, &e.name),
        })
        .collect();
    out.sort_by_key(|t| t.name.to_lowercase());
    Ok(out)
}

/// The five starters (name, text), from 0.20.4's words.
pub fn starters() -> [(String, String); 5] {
    [
        (w("tpl_shopping_name"), w("tpl_shopping")),
        (w("tpl_meeting_name"), w("tpl_meeting")),
        (w("tpl_journal_name"), w("tpl_journal")),
        (w("tpl_todo_name"), w("tpl_todo")),
        (w("tpl_recipe_name"), w("tpl_recipe")),
    ]
}

/// The first time: the five starters, if there are no templates yet. The app then sets [`STARTED`].
pub fn start(f: &NotesFolder<'_>) -> io::Result<()> {
    if !list(f.tree())?.is_empty() {
        return Ok(());
    }
    for (name, text) in starters() {
        f.write(&tree::join(DIR, &file_name(&name)), &text)?;
    }
    Ok(())
}

/// Saves text as the template `name` (a free name if it's taken); its path.
pub fn save(f: &NotesFolder<'_>, name: &str, text: &str) -> io::Result<String> {
    let path = f.unique(&tree::join(DIR, &file_name(name)));
    f.write(&path, text)?;
    Ok(path)
}

fn fill_one(text: &str, word: &str, with: &str) -> String {
    let lower = text.to_lowercase();
    let mut out = String::new();
    let mut i = 0;
    while let Some(p) = lower.get(i..).and_then(|l| l.find("{{")) {
        let at = i + p;
        let inner_start = at + 2;
        let close = lower.get(inner_start..).and_then(|l| l.find("}}"));
        let matched = close.and_then(|c| {
            let inner = lower.get(inner_start..inner_start + c)?;
            (inner.trim_matches(|ch: char| ch.is_whitespace()) == word).then_some(c)
        });
        match matched {
            Some(c) => {
                out.push_str(text.get(i..at).unwrap_or(""));
                out.push_str(with);
                i = inner_start + c + 2;
            }
            None => {
                out.push_str(text.get(i..inner_start).unwrap_or(""));
                i = inner_start;
            }
        }
    }
    out.push_str(text.get(i..).unwrap_or(""));
    out
}

/// `{{date}}`, `{{time}}` and `{{weekday}}` (any case, spaces inside allowed) filled in with the words given.
pub fn fill_with(text: &str, date: &str, time: &str, weekday: &str) -> String {
    if !text.contains("{{") {
        return text.to_string();
    }
    let t = fill_one(text, "date", date);
    let t = fill_one(&t, "time", time);
    fill_one(&t, "weekday", weekday)
}

/// The title a note from a template starts with: its name filled in, with `/` as `-` (dates in a file name).
pub fn title(name: &str, date: &str, time: &str, weekday: &str) -> String {
    fill_with(name, date, time, weekday).replace('/', "-")
}

/// A new note's text from a template, filled in, with the template's photos and files copied next to the note at
/// `note_path` (links fixed where a file needed a new name).
pub fn use_template(
    f: &NotesFolder<'_>,
    template: &Template,
    note_path: &str,
    date: &str,
    time: &str,
    weekday: &str,
) -> io::Result<String> {
    let mut text = fill_with(&f.read(&template.path), date, time, weekday);
    for name in linked(&text) {
        let Some(bytes) = files::read(f.tree(), &template.path, &name, None)? else {
            continue;
        };
        let added = files::save(f.tree(), note_path, &name, &bytes, None)
            .map_err(|e| io::Error::other(e.words()))?;
        if added.name != name {
            text = text.replace(
                &format!("{ATTACHMENTS}/{name}"),
                &format!("{ATTACHMENTS}/{}", added.name),
            );
        }
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_store::tree::DirTree;

    #[test]
    fn starters_once_and_your_own() {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        let f = NotesFolder::new(&t);
        start(&f).unwrap();
        let all = list(&t).unwrap();
        let names: Vec<_> = all.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Journal {{date}}",
                "Meeting {{date}}",
                "Recipe",
                "Shopping list {{date}}",
                "To do"
            ]
        );
        assert!(f.read(".templates/To do.md").starts_with("## Today\n- [ ]"));
        assert_eq!(all[0].shown(), "Journal (date)");
        // they're only made when there are none
        t.remove(".templates/Recipe.md").unwrap();
        start(&f).unwrap();
        assert_eq!(list(&t).unwrap().len(), 4);
        assert_eq!(save(&f, "To do", "x").unwrap(), ".templates/To do 2.md");
        assert!(is_template(".templates/To do 2.md") && !is_template("To do.md"));
    }

    #[test]
    fn a_note_from_a_template_gets_its_files() {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        let f = NotesFolder::new(&t);
        f.write(
            ".templates/Trip {{date}}.md",
            "On {{weekday}} {{time}} ![m](.attachments/map.png) {{other}}",
        )
        .unwrap();
        f.write(".templates/.attachments/map.png", "MAP").unwrap();
        f.write("Travel/.attachments/map.png", "taken").unwrap();
        let tpl = &list(&t).unwrap()[0];
        assert_eq!(title(&tpl.name, "15/12/2026", "", ""), "Trip 15-12-2026");
        let text = use_template(
            &f,
            tpl,
            "Travel/Trip.md",
            "15/12/2026",
            "9:40 am",
            "Tuesday",
        )
        .unwrap();
        assert_eq!(
            text,
            "On Tuesday 9:40 am ![m](.attachments/map-2.png) {{other}}"
        );
        assert_eq!(f.read("Travel/.attachments/map-2.png"), "MAP");
        assert_eq!(shown("{{ x y }} {{"), "{{ x y }} {{");
    }
}
