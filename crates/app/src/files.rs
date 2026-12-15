//! Your data's files (handover §7.4): Choose what to export and import (each part a switch), Bring in notes (`.md`,
//! `.txt`, `.zip`), Transfer between devices (everything, locked with a password when one's given; to a file, the
//! share sheet or over the Wi-Fi), Delete old versions on this phone, What's stored; Backups (a folder, Back up
//! now); the Notes folder page (Pick a folder, the folder inside Plenty Notes) and the Templates page (New template,
//! each template's New note from it, Change it, Rename, Delete).

use std::cell::RefCell;
use std::rc::Rc;

use notes::data::Part;
use notes_logic::{fill, pages, w};
use plenty_ui::settings::Page;
use plenty_ui::shared::Nav;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::{
    ask_password, ask_text, confirm, hand_in, kept, menu, note, on, say, show_settings, strings,
    AppPhone, NotesWindow, Picked, Ui,
};

/// The Notes folder and Templates pages, or None.
pub(crate) fn page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    match id {
        pages::FOLDER => {
            let s = st.t();
            let label = s
                .kept
                .0
                .folder
                .as_deref()
                .and_then(|a| phone.folder_label(a));
            Some(pages::folder_page(
                &s.kept,
                label.as_deref(),
                s.folder_problem.as_deref(),
            ))
        }
        pages::TEMPLATES => Some(pages::templates_page(&st.t().templates(phone))),
        _ => None,
    }
}

/// Opens Settings at a page of Notes'.
fn open_page(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    st.nav = Nav::default();
    st.nav.open(id);
    show_settings(win, st, phone);
    win.set_screen(1);
}

/// Settings › Templates.
pub(crate) fn open_templates(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    open_page(win, st, phone, pages::TEMPLATES);
}

/// Settings › Notes folder (Folders' Change folder).
pub(crate) fn open_folder_page(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    open_page(win, st, phone, pages::FOLDER);
}

/// Saves a file where the person picks, then says `said`.
pub(crate) fn save_then_say(
    win: &NotesWindow,
    phone: &dyn AppPhone,
    name: &str,
    mime: &str,
    bytes: Vec<u8>,
    said: &str,
) {
    let w3 = win.as_weak();
    let said = said.to_string();
    phone.save_file(
        name,
        mime,
        bytes,
        Box::new(move |ok| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.set_can_undo(false);
                    win.set_message(if ok { said } else { w("nx_cant_save") }.into());
                }
            });
        }),
    );
}

fn pick_into(win: &NotesWindow, phone: &dyn AppPhone, tag: &'static str, many: bool) {
    let weak = win.as_weak();
    phone.pick_files(
        "*/*",
        many,
        Box::new(move |got| {
            if !got.is_empty() {
                hand_in(&weak, tag, got);
            }
        }),
    );
}

/// The parts dialog: Choose what to export or import.
fn parts_dialog(win: &NotesWindow, st: &mut Ui, what: &str) {
    let mut labels: Vec<String> = notes::data::CHOOSABLE.iter().map(|p| p.title()).collect();
    let mut lines: Vec<String> = notes::data::CHOOSABLE
        .iter()
        .map(|p| {
            if *p == Part::Files {
                w("nd_part_files_info")
            } else {
                String::new()
            }
        })
        .collect();
    labels.push(w("nt_part_settings"));
    lines.push(String::new());
    st.parts_for = what.to_string();
    st.parts = vec![true, true, true, false, true];
    win.set_pt_title(
        w(if what == "export" {
            "plenty_data_choose_export"
        } else {
            "plenty_data_choose_import"
        })
        .into(),
    );
    win.set_pt_main(
        w(if what == "export" {
            "nx_export"
        } else {
            "nt_bring_in_button"
        })
        .into(),
    );
    win.set_pt_labels(strings(labels));
    win.set_pt_lines(strings(lines));
    win.set_pt_on(ModelRc::new(VecModel::from(st.parts.clone())));
    win.set_dialog(19);
}

fn chosen_parts(st: &Ui) -> (Vec<Part>, bool) {
    let parts = notes::data::CHOOSABLE
        .iter()
        .enumerate()
        .filter(|(i, _)| st.parts.get(*i).copied().unwrap_or(false))
        .map(|(_, p)| *p)
        .collect();
    (parts, st.parts.get(4).copied().unwrap_or(false))
}

/// Brings a file in; what to say.
fn bring_in(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    f: Picked,
    only: Option<&[Part]>,
) {
    if plenty_crypto::locked::is_locked(&f.bytes) {
        st.waiting = Some(f);
        st.pass_for = "locked_zip".into();
        ask_password(
            win,
            &w("plenty_protect_title"),
            &w("nt_locked_zip"),
            &w("ok"),
        );
        return;
    }
    let r = notes_logic::data::bring_in(&mut st.t(), phone, &f.name, &f.bytes, only);
    say(win, Some(r.unwrap_or_else(|e| e)));
}

/// A locked .zip's password given.
pub(crate) fn opened_locked(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, password: &str) {
    let Some(f) = st.waiting.take() else { return };
    match plenty_crypto::locked::unlock(&f.bytes, password) {
        Ok(bytes) => bring_in(win, st, phone, Picked { bytes, ..f }, None),
        Err(_) => say(win, Some(w("nl_wrong"))),
    }
}

/// Transfer between devices' copy: to a file, or through the share sheet; locked when a password was given.
pub(crate) fn take_copy(
    win: &NotesWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    kind: &str,
    password: Option<String>,
) {
    let made = notes_logic::data::backup(&st.t(), phone, crate::local_now(phone));
    let Ok((mut name, plain)) = made else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let bytes = match password {
        Some(p) => match plenty_crypto::locked::lock(&p, &plain, plenty_crypto::locked::ROUNDS) {
            Ok(b) => {
                name.push_str(".locked");
                b
            }
            Err(_) => {
                say(win, Some(w("plenty_move_failed")));
                return;
            }
        },
        None => plain,
    };
    if kind == "move_share" {
        if let Err(e) = phone.share_files(&[(name, "application/zip".into(), bytes)]) {
            say(win, Some(e));
        }
    } else {
        save_then_say(
            win,
            phone,
            &name,
            "application/zip",
            bytes,
            &w("plenty_settings_saved"),
        );
    }
}

/// A code scanned in Transfer between devices: a whole copy over the Wi-Fi.
pub(crate) fn received_code(win: &NotesWindow, _st: &mut Ui, _phone: &dyn AppPhone, code: &str) {
    let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
        say(win, Some(w("plenty_move_not_understood")));
        return;
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let mut got = Vec::new();
        match plenty_backup::lan::receive(&offer, &mut got) {
            Ok(()) => hand_in(
                &weak,
                "import:",
                vec![Picked {
                    bytes: got,
                    ..Picked::default()
                }],
            ),
            Err(e) => {
                let words = e.to_string();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(words.into());
                    }
                });
            }
        }
    });
}

/// Settings rows of Notes' own; false when it isn't one. `row` is a template row's place.
pub(crate) fn settings_action(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "pick_notes_folder" => {
            let weak = win.as_weak();
            phone.pick_folder(Box::new(move |got| {
                let Some(a) = got else { return };
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.invoke_file_in(format!("notes_folder:{a}").into());
                    }
                });
            }));
        }
        "inside_notes_folder" => {
            st.t().set_folder(phone, None);
            say(win, Some(w("ns_folder_set")));
        }
        "new_template" => ask_text(
            win,
            st,
            "new_template",
            &w("tpl_new"),
            &w("tpl_save_note"),
            &w("tpl_name_hint"),
            "",
            &w("nt_done"),
        ),
        "template" => {
            let list = st.t().templates(phone);
            if let Some(t) = list.get(row) {
                menu(
                    win,
                    st,
                    &format!("template:{}", t.path),
                    vec![
                        (w("tpl_use"), "use".into(), false),
                        (w("tpl_edit"), "edit".into(), false),
                        (w("tpl_rename"), "rename".into(), false),
                        (w("tpl_delete"), "delete".into(), true),
                    ],
                );
            }
        }
        "choose_export" => parts_dialog(win, st, "export"),
        "choose_import" => pick_into(win, phone, "import_parts:", false),
        "move_from_file" => pick_into(win, phone, "import:", false),
        "bring_in" => pick_into(win, phone, "bring_in:", true),
        "clear_versions" => confirm(
            win,
            st,
            "clear_versions",
            &w("nh_clear"),
            &w("nh_clear_confirm"),
            &w("notes_delete"),
            &w("cancel"),
            true,
        ),
        "whats_stored" => {
            let body = notes_logic::data::whats_stored(&mut st.t(), phone);
            confirm(
                win,
                st,
                "",
                &w("plenty_whats_stored"),
                &body,
                &w("ok"),
                "",
                false,
            );
        }
        "move_save" | "move_share" => {
            st.pass_for = format!("copy:{id}");
            ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("ok"),
            );
            win.set_pw_cancel(w("plenty_protect_skip").into());
        }
        "move_nearby" => {
            let Some((host, package)) = phone.nearby() else {
                say(win, Some(w("plenty_move_no_wifi")));
                return true;
            };
            let Ok((_, bytes)) = notes_logic::data::backup(&st.t(), phone, crate::local_now(phone))
            else {
                return true;
            };
            match plenty_backup::lan::send(&host, &package, &w("app_launcher_name"), bytes) {
                Ok((offer, sender)) => {
                    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &px, wd, ht,
                        );
                        win.set_qr(slint::Image::from_rgba8(buf));
                    }
                    win.set_qr_title(w("plenty_move_nearby").into());
                    win.set_qr_label(w("plenty_move_nearby_qr").into());
                    win.set_qr_hint(
                        fill("plenty_move_nearby_hint", &[&w("app_launcher_name")]).into(),
                    );
                    win.set_dialog(9);
                    let w3 = win.as_weak();
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                if win.get_dialog() == 9 {
                                    win.set_dialog(0);
                                }
                                if sent {
                                    win.set_message(w("plenty_move_nearby_done").into());
                                }
                            }
                        });
                    });
                }
                Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
            }
        }
        "backup_folder" => {
            let k = st.k.clone();
            let w3 = win.as_weak();
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                {
                    let mut s = kept::lock(&k);
                    s.kept.0.backup_folder = Some(tree);
                    if s.kept.1.backup_every == "OFF" {
                        s.kept.1.backup_every = "DAILY".into();
                        s.kept.0.settings.daily = true;
                    }
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        win.invoke_file_in("kept:".into());
                    }
                });
            }));
            phone.every(notes_logic::phone::jobs::BACKUP, 360);
        }
        "backup_now" => {
            say(win, Some(w("nb_backing_up")));
            let r = crate::back_up(
                phone,
                phone.client(),
                &|t, b, n, l, keep| phone.backup_into(t, b, n, l, keep),
                &st.k,
            );
            say(win, Some(r.map(|_| w("nb_done")).unwrap_or_else(|e| e)));
        }
        _ => return false,
    }
    true
}

/// A name typed for Notes' pages; false when it isn't theirs.
pub(crate) fn text_done(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    let name = text.trim();
    if what == "new_template" {
        if name.is_empty() {
            return false;
        }
        win.set_dialog(0);
        let r = st.t().save_template(phone, name, "");
        match r {
            Ok(p) => note::open(win, st, phone, &p, 1),
            Err(_) => say(win, Some(w("notes_cant_save"))),
        }
        return true;
    }
    if let Some(path) = what.strip_prefix("rename_template:") {
        if name.is_empty() {
            return false;
        }
        win.set_dialog(0);
        let to = format!(
            "{}/{}",
            notes::templates::DIR,
            notes::names::file_name(name)
        );
        let r = st.t().move_note(phone, path, &to);
        if r.is_err() {
            say(win, Some(w("notes_cant_save")));
        }
        show_settings(win, st, phone);
        return true;
    }
    false
}

/// A confirm's yes for Notes' pages; false when it isn't theirs.
pub(crate) fn confirmed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    if what == "clear_versions" {
        let _ = st.t().clear_versions();
        show_settings(win, st, phone);
        return true;
    }
    if let Some(path) = what.strip_prefix("delete_template:") {
        let r = st.t().delete_template(phone, path);
        say(
            win,
            Some(if r.is_ok() {
                w("tpl_deleted")
            } else {
                w("notes_cant_save")
            }),
        );
        show_settings(win, st, phone);
        return true;
    }
    false
}

/// A template's menu picked.
fn template_picked(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str, v: &str) {
    match v {
        "use" => {
            let list = st.t().templates(phone);
            if let Some(t) = list.iter().find(|t| t.path == path) {
                let when = st.when(phone);
                let r = st
                    .t()
                    .from_template(phone, t, "", (&when.0, &when.1, &when.2));
                match r {
                    Ok(p) => note::open(win, st, phone, &p, 0),
                    Err(_) => say(win, Some(w("notes_cant_save"))),
                }
            }
        }
        "edit" => note::open(win, st, phone, path, 1),
        "rename" => {
            let now = notes::names::title_of(path).to_string();
            ask_text(
                win,
                st,
                &format!("rename_template:{path}"),
                &w("tpl_rename"),
                "",
                &w("tpl_name_hint"),
                &now,
                &w("nt_done"),
            );
        }
        "delete" => {
            let shown = notes::templates::shown(notes::names::title_of(path));
            confirm(
                win,
                st,
                &format!("delete_template:{path}"),
                &w("tpl_delete"),
                &fill("tpl_delete_confirm", &[&shown]),
                &w("tpl_delete"),
                &w("cancel"),
                true,
            );
        }
        _ => {}
    }
}

/// Files and words handed back for Your data and Notes' pages; false when they aren't theirs.
pub(crate) fn file_in(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) -> bool {
    if let Some(a) = tag.strip_prefix("notes_folder:") {
        st.t().set_folder(phone, Some(a.to_string()));
        let problem = st.t().folder_problem.clone();
        say(win, Some(problem.unwrap_or_else(|| w("ns_folder_set"))));
        show_settings(win, st, phone);
        return true;
    }
    if tag == "kept:" {
        st.t().save_kept(phone);
        if win.get_screen() == 1 {
            show_settings(win, st, phone);
        }
        return true;
    }
    if let Some(rest) = tag.strip_prefix("template_menu:") {
        if let Some((path, v)) = rest.split_once('\n') {
            template_picked(win, st, phone, path, v);
        }
        return true;
    }
    let only_parts = tag == "import_parts:";
    match tag {
        "first:" | "import:" | "bring_in:" | "import_parts:" => {
            let files = crate::taken_in();
            if only_parts {
                st.waiting = files.into_iter().next();
                parts_dialog(win, st, "import");
                return true;
            }
            for f in files {
                bring_in(win, st, phone, f, None);
            }
            if tag == "first:" {
                crate::welcomed(win, st, phone);
            } else if win.get_screen() == 1 {
                show_settings(win, st, phone);
            }
            true
        }
        _ => false,
    }
}

pub(crate) fn wire(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_pt_toggled, |i, on| {
        let mut s = st.borrow_mut();
        if let Some(p) = usize::try_from(i).ok().and_then(|i| s.parts.get_mut(i)) {
            *p = on;
        }
    });
    on!(win, st, phone, on_pt_done, || {
        let mut s = st.borrow_mut();
        let (parts, with_settings) = chosen_parts(&s);
        if s.parts_for == "export" {
            let made = notes_logic::data::export(&s.t(), phone.as_ref(), &parts, with_settings);
            match made {
                Ok(bytes) => {
                    let d = crate::local_now(phone.as_ref());
                    let name = notes::backup::file_name(d);
                    save_then_say(
                        &win,
                        phone.as_ref(),
                        &name,
                        "application/zip",
                        bytes,
                        &w("nx_saved"),
                    );
                }
                Err(e) => say(&win, Some(e)),
            }
        } else if let Some(f) = s.waiting.take() {
            if with_settings && parts.len() == notes::data::CHOOSABLE.len() {
                // everything picked: brought in whole, the settings with it
                bring_in(&win, &mut s, phone.as_ref(), f, None);
            } else {
                bring_in(&win, &mut s, phone.as_ref(), f, Some(&parts));
            }
            show_settings(&win, &s, phone.as_ref());
        }
    });
}

/// A template's menu: routed here from the menu (its value), as the menus are the window's.
pub(crate) fn menu_picked(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    if let Some(path) = what.strip_prefix("template:") {
        template_picked(win, st, phone, path, v);
        return true;
    }
    false
}
