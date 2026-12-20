//! Notes' own Settings pages (handover §7) and what Plenty Core's shared pages need from Notes: the main page in
//! the family order (Plenty Connect, Other ways to sync; Your data, Backups, Recycle bin; **Notes**: Notes folder,
//! Templates; Permissions; Look and feel with Make it yours's Widgets first; Privacy and security with Locked notes
//! and Photos and files in notes; Help, Send feedback, About, Plenty Software). Notifications are hidden (Notes has
//! none, §4 #14).

use notes::templates::Template;
use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};

use crate::keep::Kept;
use crate::w;

/// The Notes folder page.
pub const FOLDER: &str = "nt_notes_folder";
/// The Templates page.
pub const TEMPLATES: &str = "nt_templates";

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_launcher_name"),
        description: w("ns_desc"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("nsl_notes")),
            vec![
                make::opens(&w("ns_folder"), "tab-folders", FOLDER),
                make::opens(&w("tpl_title"), "template", TEMPLATES),
            ],
        )],
        notifications: false,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-notes#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: vec![
            make::action(&w("nt_add_new_widget"), None, "widget_new", None, false),
            make::action(&w("nt_add_note_widget"), None, "widget_note", None, false),
            make::action(
                &w("nt_add_pinned_widget"),
                None,
                "widget_pinned",
                None,
                false,
            ),
            make::action(
                &w("nt_add_tile"),
                Some(&w("nt_add_tile_info")),
                "add_tile",
                None,
                false,
            ),
            make::note(&w("wg_settings_note")),
        ],
        bottom_bar: true,
        // Notes' file can be locked with a password and carries the Plenty Connect details
        export: Default::default(),
    }
}

/// The crates About thanks (handover §4 #16, §10). None of Fossify's, Markwon's or commonmark-java's code is in
/// the rewrite.
pub fn credits() -> Vec<String> {
    [
        "Slint (GPL-3.0)",
        "pulldown-cmark (MIT)",
        "aes-gcm, pbkdf2 and sha2, RustCrypto (MIT or Apache-2.0)",
        "image (MIT or Apache-2.0)",
        "pdf-writer (MIT or Apache-2.0)",
        "zip (MIT)",
        "flate2 (MIT or Apache-2.0)",
        "jiff (MIT or Unlicense)",
        "serde_json (MIT or Apache-2.0)",
        "regex (MIT or Apache-2.0)",
        "base64 (MIT or Apache-2.0)",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What the phone allows, for Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// The camera.
    pub camera: bool,
}

/// The Notes folder page (§7.2): where notes are kept, Pick a folder, Go back to the folder inside Notes.
pub fn folder_page(k: &Kept, folder_name: Option<&str>, problem: Option<&str>) -> Page {
    let place = match (&k.0.folder, folder_name) {
        (Some(_), Some(n)) => n.to_string(),
        (Some(a), None) => crate::data::folder_name(a),
        (None, _) => w("ns_in_app"),
    };
    let mut rows = Vec::new();
    if let Some(p) = problem {
        rows.push(make::note(p));
    }
    rows.push(Row::Address {
        label: w("nt_kept_in"),
        value: place,
    });
    rows.push(make::action(
        &w("ns_pick_folder"),
        Some(&w("ns_pick_folder_info")),
        "pick_notes_folder",
        None,
        false,
    ));
    if k.0.folder.is_some() {
        rows.push(make::action(
            &w("ns_use_app_folder"),
            None,
            "inside_notes_folder",
            None,
            false,
        ));
    }
    rows.push(make::note(&w("ns_folder_note")));
    make::page(
        FOLDER,
        &w("ns_folder"),
        &w("ns_folder_desc"),
        vec![make::section(None, rows)],
    )
}

/// The Templates page (§7.3): New template, then each template by name ("(date)" for `{{date}}`); a template row
/// is the action `template`, told apart by its place (the first template is row 0 of the second section).
pub fn templates_page(list: &[Template]) -> Page {
    let mut sections = vec![make::section(
        None,
        vec![Row::Action {
            title: w("tpl_new"),
            info: None,
            id: "new_template",
            value: None,
            danger: false,
            icon: Some("plus"),
        }],
    )];
    let rows: Vec<Row> = if list.is_empty() {
        vec![make::note(&w("tpl_none"))]
    } else {
        list.iter()
            .map(|t| make::action(&t.shown(), None, "template", None, false))
            .collect()
    };
    sections.push(make::section(Some(&w("nt_your_templates")), rows));
    sections.push(make::section(
        None,
        vec![make::note(&w("nt_templates_note"))],
    ));
    make::page(
        TEMPLATES,
        &w("tpl_title"),
        &w("nt_templates_line"),
        sections,
    )
}

/// One of Notes' own pages, or Permissions.
pub fn page(id: &str, a: Allowed) -> Option<Page> {
    match id {
        plenty_ui::settings::ids::PERMISSIONS => Some(plenty_ui::settings::permissions_grouped(
            &[NeedGroup {
                label: w("app_home_name"),
                needs: vec![Need {
                    id: "camera",
                    title: w("plenty_perm_camera"),
                    why: w("nt_camera_reason"),
                    allowed: a.camera,
                }],
            }],
            None,
        )),
        _ => None,
    }
}

/// Your data's own part (§7.4): Bring in notes, Old versions on this phone.
pub fn your_data(versions_size: &str) -> Vec<Section> {
    vec![
        make::section(
            Some(&w("nd_from_other_apps")),
            vec![make::action(
                &w("nd_bring_in"),
                Some(&w("nd_bring_in_info")),
                "bring_in",
                None,
                false,
            )],
        ),
        make::section(
            Some(&w("nh_on_phone")),
            vec![
                make::note(&w("nh_on_phone_info")),
                make::action(
                    &w("nh_clear"),
                    Some(&w("nh_clear_info")),
                    "clear_versions",
                    Some(versions_size),
                    true,
                ),
            ],
        ),
    ]
}

/// Privacy and security: Plenty Core's page, then **Locked notes** and **Photos and files in notes** (§7.4).
pub fn privacy(k: &Kept, online: &[Row]) -> Page {
    let mut p = plenty_ui::settings::privacy(
        k.1.lock.on,
        k.1.lock.after_ms,
        k.1.shared.hide_screens,
        online,
    );
    p.sections.push(Section {
        label: Some(w("nl_section")),
        rows: vec![
            make::note(&w("nl_section_note")),
            make::action(
                &w("nl_close_all"),
                Some(&w("nl_close_all_info")),
                "close_locked",
                None,
                false,
            ),
        ],
    });
    p.sections.push(Section {
        label: Some(w("ns_privacy_files")),
        rows: vec![make::note(&w("ns_privacy_files_note"))],
    });
    p
}

/// Privacy's Going online rows: the one address Notes can reach.
pub fn online() -> Vec<Row> {
    vec![make::note(&w("nt_online_connect"))]
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    vec![
        ("notes".into(), w("ns_sync_notes"), k.1.send_notes),
        ("settings".into(), w("nt_syncs_settings"), k.1.send_settings),
    ]
}

/// Sets one of Notes' own settings from a page. False when it isn't Notes'.
pub fn set(k: &mut Kept, key: &str, v: &Value) -> bool {
    match (key, v) {
        ("sort" | "view", Value::Text(t)) => k.0.settings.set_text(key, t),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

    #[test]
    fn settings_card_is_short_and_has_no_full_stop() {
        let d = app().description;
        assert!(!d.trim_end().ends_with('.'), "{d}");
        assert!(!d.contains("Plenty "), "{d}");
    }

    #[test]
    fn the_main_page_and_own_pages() {
        let main = plenty_ui::settings::main(&app());
        let t = titles(&main);
        let at = |x: &str| t.iter().position(|y| y == x).unwrap();
        assert!(at("Recycle bin") < at("Notes folder"));
        assert!(at("Notes folder") < at("Templates"));
        assert!(!t.iter().any(|x| x == "Notifications"));
        let k = Kept::default();
        let f = titles(&folder_page(&k, None, None));
        assert!(f.iter().any(|x| x == "Pick a folder"));
        assert!(!f.iter().any(|x| x == "Go back to the folder inside Notes"));
        let list = vec![Template {
            name: "Journal {{date}}".into(),
            path: ".templates/Journal {{date}}.md".into(),
        }];
        let tp = templates_page(&list);
        assert_eq!(tp.sections[1].rows[0].title(), "Journal (date)");
        let pv = titles(&privacy(&k, &online()));
        assert!(pv.iter().any(|x| x == "Close open locked notes"));
    }
}
