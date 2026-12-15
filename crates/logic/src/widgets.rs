//! The three widgets (handover §5.11), the Quick Settings tile and the icon's two shortcuts, kept under 0.20.4's
//! names so every placed widget, the tile and pinned shortcuts keep working:
//!
//! - **New note** (`NewNoteWidget`): one tap to a new note.
//! - **A note** (`NoteWidget`): one note picked when it's placed ("Pick a note for the widget"); "Tap to pick a
//!   note"; "This note isn't there any more. Tap to pick another."; a locked one says "Locked. Open it in Plenty
//!   Notes.". Which note each shows is kept by widget id (0.20.4's `plenty_notes_widgets`, taken over).
//! - **Pinned notes** (`PinnedWidget`): the pinned notes and +.
//!
//! With App lock on, widgets show titles only. They follow Make it yours's Widget style.

use notes::store::Note;
use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_shell::widget::{Backdrop, WidgetRow, WidgetView};

use crate::keep::Kept;
use crate::w;

/// New note's class (0.20.4's).
pub const NEW_CLASS: &str = "org.plentysoftware.notes.NewNoteWidget";
/// A note's class.
pub const NOTE_CLASS: &str = "org.plentysoftware.notes.NoteWidget";
/// Pinned notes' class.
pub const PINNED_CLASS: &str = "org.plentysoftware.notes.PinnedWidget";
/// Where the app opens for a new note (the New note widget, the tile, the `new` shortcut).
pub const NEW: &str = "new";
/// Where the app opens for search (the `search` shortcut).
pub const SEARCH: &str = "search";
/// Where the app opens a note: this, then its path.
pub const NOTE: &str = "note:";
/// Where the app opens to pick a widget's note: Plenty Core's setup place, then the widget's id.
pub const SETUP: &str = "widget_setup:";

fn look(style: i32) -> (Backdrop, u32) {
    let backdrop = match style {
        1 => Backdrop::Light,
        2 => Backdrop::Dark,
        3 => Backdrop::SeeThrough,
        _ => Backdrop::App(crate::BAR),
    };
    (backdrop, backdrop.text())
}

/// New note: the pencil and "New note".
pub fn new_widget(style: i32) -> WidgetView {
    let (backdrop, ink) = look(style);
    WidgetView::new("nt_widget_new")
        .backdrop("widget_root", backdrop)
        .open("widget_root", NEW)
        .text("widget_title", &w("wg_new_name"))
        .text_colour("widget_title", ink)
        .tint("widget_icon", ink)
        .spoken("widget_root", &w("wg_new_description"))
}

/// A note: its title and first lines; `text` is the note's text (None when it isn't there), `id` the widget's.
pub fn note_widget(
    k: &Kept,
    style: i32,
    id: i32,
    note: Option<&Note>,
    titles_only: bool,
) -> WidgetView {
    let (backdrop, ink) = look(style);
    let v = WidgetView::new("nt_widget_note")
        .backdrop("widget_root", backdrop)
        .text_colour("widget_title", ink)
        .text_colour("widget_text", ink);
    let picked = k.0.widgets.get(&id);
    match (picked, note) {
        (None, _) => v
            .open("widget_root", &format!("{SETUP}{id}"))
            .text("widget_title", &w("wg_note_name"))
            .text("widget_text", &w("wg_pick")),
        (Some(_), None) => v
            .open("widget_root", &format!("{SETUP}{id}"))
            .text("widget_title", &w("wg_note_name"))
            .text("widget_text", &w("wg_gone")),
        (Some(p), Some(n)) => {
            let body = if n.locked {
                w("wg_locked")
            } else if titles_only {
                w("wg_private")
            } else {
                n.preview.clone()
            };
            v.open("widget_root", &format!("{NOTE}{p}"))
                .text("widget_title", n.title())
                .text("widget_text", &body)
        }
    }
}

/// Pinned notes: each pinned note (its title, and its first line unless App lock is on), and + for a new one.
pub fn pinned_widget(style: i32, pinned: &[Note], titles_only: bool) -> WidgetView {
    let (backdrop, ink) = look(style);
    let rows: Vec<WidgetRow> = pinned
        .iter()
        .map(|n| {
            let line = if n.locked {
                w("nl_locked_short")
            } else if titles_only {
                String::new()
            } else {
                n.preview.lines().next().unwrap_or("").to_string()
            };
            WidgetRow::new()
                .text("row_title", n.title())
                .text_colour("row_title", ink)
                .text("row_line", &line)
                .text_colour("row_line", ink)
                .shown("row_line", !line.is_empty())
                .open("row_root", &format!("{NOTE}{}", n.path))
        })
        .collect();
    WidgetView::new("nt_widget_pinned")
        .backdrop("widget_root", backdrop)
        .text("widget_title", &w("wg_pinned_title"))
        .text_colour("widget_title", ink)
        .open("widget_title", "")
        .open("widget_add", NEW)
        .spoken("widget_add", &w("notes_new"))
        .tint("widget_add", ink)
        .text("widget_empty", &w("nt_no_pinned_widget"))
        .text_colour("widget_empty", ink)
        .rows("widget_list", "nt_widget_pinned_row", rows)
        .empty("widget_list", "widget_empty")
}

/// The icon's shortcuts: New note (`new`) and Search notes (`search`), 0.20.4's ids.
pub fn shortcuts() -> Vec<Shortcut> {
    vec![
        Shortcut::new(NEW, &w("notes_new"), NEW).icon(ShortcutIcon::Drawable("nt_sc_new".into())),
        Shortcut::new(SEARCH, &w("nt_search_short"), SEARCH)
            .icon(ShortcutIcon::Drawable("nt_sc_search".into())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widgets_say_what_they_show() {
        let mut k = Kept::default();
        let v = note_widget(&k, 0, 7, None, false).encode().join("\n");
        assert!(v.contains("Tap to pick a note") && v.contains("widget_setup:7"));
        k.0.widgets.insert(7, "Plan.md".into());
        assert!(note_widget(&k, 0, 7, None, false)
            .encode()
            .join("\n")
            .contains("isn't there any more"));
        let n = Note::of("Plan.md", 1, "first line\nsecond", None);
        let shown = note_widget(&k, 1, 7, Some(&n), true).encode().join("\n");
        assert!(shown.contains("App lock is on") && shown.contains("note:Plan.md"));
        let p = pinned_widget(0, std::slice::from_ref(&n), false)
            .encode()
            .join("\n");
        assert!(p.contains("first line"));
        assert_eq!(shortcuts().len(), 2);
        assert!(new_widget(2).encode().join("\n").contains("New note"));
    }
}
