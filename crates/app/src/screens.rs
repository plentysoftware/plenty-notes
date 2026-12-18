//! The tabs (handover §5.1 to §5.4): Notes (Pinned, then Recent or Others, as a list, a compact list or a grid of
//! cards; the chips; search; Sort by and Show as), selecting (hold a note: Pin, Move to folder, Delete, ⋮), Folders
//! (the folder card, each folder with its count and sharing; hold one for its menu) and Tags. The + makes a new
//! note in the chosen folder (hold it for the templates), a new folder or note on Folders.

use std::cell::RefCell;
use std::rc::Rc;

use notes::store::Note;
use notes::views::{self, Chip as NoteChip, Sort, View};
use notes_logic::{count, fill, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    ask_text, grouped, menu, note, on, say, say_undo, strings, AppPhone, GroupRow, NCard, NPair,
    NRow, NotesWindow, Ui,
};

pub(crate) fn words(win: &NotesWindow) {
    win.set_search_hint(w("notes_search").into());
}

/// The words for whose a note or folder is and how it's shared: "Shared", "Emily's", "Shared by Emily · view
/// only", "This phone only".
pub(crate) fn share_line(st: &Ui, phone: &dyn AppPhone, path: &str) -> String {
    let client = phone.client();
    let me = client.as_ref().and_then(|c| c.person_id());
    let names = |p: &str| -> String {
        client
            .as_ref()
            .map(|c| c.people())
            .unwrap_or_default()
            .into_iter()
            .find(|(id, _)| id == p)
            .map(|(_, n)| n)
            .unwrap_or_default()
    };
    let standing = st.t().standing(path, me.as_deref(), &names);
    if let Some(o) = standing.owner {
        if standing.view_only {
            fill("nt_shared_by_view", &[&o])
        } else {
            fill("nt_theirs_short", &[&o])
        }
    } else if standing.local {
        w("nt_phone_only")
    } else if standing.shared {
        w("nt_shared_short")
    } else {
        String::new()
    }
}

fn card(st: &Ui, phone: &dyn AppPhone, n: &Note, selected: bool) -> NCard {
    let mut meta: Vec<String> = Vec::new();
    if !n.folder().is_empty() {
        meta.push(n.folder().to_string());
    }
    let share = share_line(st, phone, &n.path);
    if !share.is_empty() {
        meta.push(share);
    }
    meta.push(st.changed_words(phone, n.modified));
    let meta = meta.join(" · ");
    let preview = if n.locked {
        w("nl_locked_short")
    } else {
        shown_preview(&n.preview)
    };
    let ticks = views::tick_pill(n).unwrap_or_default();
    NCard {
        title: n.title().into(),
        spoken: format!("{}, {preview}, {meta}", n.title()).into(),
        preview: preview.into(),
        tags: strings(n.tags.iter().map(|t| format!("#{t}")).collect()),
        ticks: ticks.into(),
        meta: meta.into(),
        locked: n.locked,
        selected,
    }
}

/// A preview as the screen draws it: Slint's fonts on Android have no ☐ or ☑ (they show as empty boxes), so
/// they're □ and ✓; a link shows its words only.
pub(crate) fn shown_preview(p: &str) -> String {
    let p = p.replace('☐', "□").replace('☑', "✓");
    let mut out = String::with_capacity(p.len());
    let mut rest = p.as_str();
    while let Some(open) = rest.find('[') {
        let (before, from) = rest.split_at(open);
        out.push_str(before);
        let link = from.find("](").and_then(|mid| {
            let words = from.get(1..mid)?;
            let end = from.get(mid..)?.find(')')? + mid;
            (!words.contains('[')).then_some((words, end))
        });
        match link {
            Some((words, end)) => {
                out.push_str(words);
                rest = from.get(end + 1..).unwrap_or("");
            }
            None => {
                out.push('[');
                rest = from.get(1..).unwrap_or("");
            }
        }
    }
    out.push_str(rest);
    out
}

/// A grid card's preview: half as wide, so about half as long (Slint's text gives a wrapped preview its full
/// height, past the card's three lines).
const GRID_PREVIEW: usize = 70;

fn grid_card(mut c: NCard) -> NCard {
    if c.preview.chars().count() > GRID_PREVIEW {
        let cut: String = c.preview.chars().take(GRID_PREVIEW).collect();
        let cut = cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut);
        c.preview = format!("{}…", cut.trim_end()).into();
    }
    c
}

fn pairs(cards: &[NCard]) -> Vec<NPair> {
    cards
        .chunks(2)
        .enumerate()
        .map(|(i, c)| {
            let left = c.first().cloned().map(grid_card).unwrap_or_default();
            let right = c.get(1).cloned().map(grid_card);
            NPair {
                left,
                two: right.is_some(),
                right: right.unwrap_or_default(),
                li: (i * 2) as i32,
                ri: (i * 2 + 1) as i32,
            }
        })
        .collect()
}

fn show_notes(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.t().notes(phone).unwrap_or_default();
    let folders = st.t().folders(phone);
    let (pinned, sort, view) = {
        let s = st.t();
        (
            s.kept.0.settings.pinned.clone(),
            s.kept.0.settings.sort,
            s.kept.0.settings.view,
        )
    };
    st.chip = views::still_there(st.chip.clone(), &folders);
    let chips = views::chips(&folders, &st.chip);
    win.set_chips(strings(chips.iter().map(|(_, n)| n.clone()).collect()));
    win.set_chip(chips.iter().position(|(c, _)| *c == st.chip).unwrap_or(0) as i32);
    st.chips = chips.into_iter().map(|(c, _)| c).collect();
    let l = views::listing(&all, &pinned, &st.chip, &st.query, sort);
    st.shown_pinned = l.pinned.iter().map(|n| n.path.clone()).collect();
    st.shown_rest = l.rest.iter().map(|n| n.path.clone()).collect();
    let p: Vec<NCard> = l
        .pinned
        .iter()
        .map(|n| card(st, phone, n, st.selected.contains(&n.path)))
        .collect();
    let r: Vec<NCard> = l
        .rest
        .iter()
        .map(|n| card(st, phone, n, st.selected.contains(&n.path)))
        .collect();
    win.set_pinned_label(
        if p.is_empty() {
            String::new()
        } else {
            w("nt_pinned_label")
        }
        .into(),
    );
    win.set_rest_label(l.rest_label.unwrap_or_default().into());
    win.set_pinned_pairs(ModelRc::new(VecModel::from(pairs(&p))));
    win.set_rest_pairs(ModelRc::new(VecModel::from(pairs(&r))));
    win.set_pinned(ModelRc::new(VecModel::from(p)));
    win.set_rest(ModelRc::new(VecModel::from(r)));
    win.set_view(match view {
        View::List => 0,
        View::Compact => 1,
        View::Grid => 2,
    });
    win.set_nothing(l.empty.unwrap_or_default().into());
}

/// Folders and Tags' rows.
fn show_folders(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.t().notes(phone).unwrap_or_default();
    let folders = st.t().folders(phone);
    let place = {
        let s = st.t();
        s.kept.0.folder.as_deref().map(|a| {
            phone
                .folder_label(a)
                .unwrap_or_else(|| notes_logic::data::folder_name(a))
        })
    };
    win.set_f_info(
        match &place {
            Some(n) => fill("nt_folder_info", &[n]),
            None => w("nt_folder_info_app"),
        }
        .into(),
    );
    win.set_f_change(w("nt_change_folder").into());
    win.set_f_label(w("nt_folders_label").into());
    let counts = views::folder_counts(&all, &folders);
    st.folder_rows = counts.iter().map(|(f, _)| f.clone()).collect();
    let rows: Vec<NRow> = counts
        .iter()
        .map(|(f, n)| {
            let name = if f.is_empty() {
                w("nt_top_folder")
            } else {
                plenty_store::tree::name(f).to_string()
            };
            let line = if f.is_empty() {
                String::new()
            } else {
                folder_line(st, phone, f)
            };
            NRow {
                spoken: fill("nt_folder_description", &[&name, &n.to_string()]).into(),
                name: name.into(),
                count: n.to_string().into(),
                line: line.into(),
                depth: if f.is_empty() {
                    0
                } else {
                    f.matches('/').count() as i32
                },
            }
        })
        .collect();
    win.set_f_rows(ModelRc::new(VecModel::from(rows)));
}

/// A folder's sharing line: "Shared with the household · can change", "Shared by Emily · view only", "This phone
/// only".
pub(crate) fn folder_line(st: &Ui, phone: &dyn AppPhone, folder: &str) -> String {
    let theirs = share_line(st, phone, &format!("{folder}/x.md"));
    let s = st.t();
    let key = notes::names::folder_key(folder);
    if notes::sync::is_theirs(&s.kept.0.shared, folder) {
        return theirs;
    }
    if s.kept.0.shares.is_local(&key) {
        return w("nt_phone_only");
    }
    let share = s.kept.0.shares.share_of(&key).to_string();
    if notes::shares::is_shared(Some(&share)) {
        let client = phone.client();
        let people = client.as_ref().map(|c| c.people()).unwrap_or_default();
        plenty_ui::share::label(Some(&share), |id| {
            people.iter().find(|(p, _)| p == id).map(|(_, n)| n.clone())
        })
    } else {
        String::new()
    }
}

fn show_tags(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.t().notes(phone).unwrap_or_default();
    let counts = views::tag_counts(&all);
    st.tag_rows = counts.iter().map(|(t, _)| t.clone()).collect();
    let rows: Vec<NRow> = counts
        .iter()
        .map(|(t, n)| NRow {
            name: format!("#{t}").into(),
            count: n.to_string().into(),
            line: SharedString::new(),
            depth: 0,
            spoken: views::tag_spoken(t, *n).into(),
        })
        .collect();
    win.set_t_rows(ModelRc::new(VecModel::from(rows)));
    win.set_nothing(
        if counts.is_empty() {
            w("nt_no_tags")
        } else {
            String::new()
        }
        .into(),
    );
}

/// Shows the tab that's open.
pub(crate) fn show_main(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let tab = win.get_tab();
    win.set_problem(st.t().folder_problem.clone().unwrap_or_default().into());
    let picking = st.widget_setup.is_some();
    win.set_main_title(
        if picking {
            w("wg_pick_title")
        } else {
            w(match tab {
                1 => "nt_tab_folders",
                2 => "nt_tab_tags",
                _ => "nt_tab_notes",
            })
        }
        .into(),
    );
    win.set_add_holds(tab == 0);
    win.set_add_label(
        w(match tab {
            0 => "nt_new_tooltip",
            1 => "nt_new_folder_or_note",
            _ => "notes_new",
        })
        .into(),
    );
    let icon = if tab == 1 {
        crate::app_icon("new-folder")
    } else {
        plenty_ui::icons::svg("plus")
    };
    if let Some(i) = icon.and_then(|b| slint::Image::load_from_svg_data(b).ok()) {
        win.set_add_icon(i);
    }
    match tab {
        1 => show_folders(win, st, phone),
        2 => show_tags(win, st, phone),
        _ => show_notes(win, st, phone),
    }
    show_selecting(win, st, phone);
}

fn show_selecting(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let on = !st.selected.is_empty();
    win.set_selecting(on);
    if !on {
        return;
    }
    let s = st.t();
    win.set_select_count(count("nt_selected", st.selected.len() as i64).into());
    win.set_select_pinned(st.selected.iter().all(|p| s.pinned(p)));
    let view_only = st
        .selected
        .iter()
        .any(|p| notes::sync::view_only(&s.kept.0.shared, p));
    win.set_select_can_change(!view_only);
    let _ = phone;
}

/// Opens a tab (0 Notes, 1 Folders, 2 Tags).
pub(crate) fn go_tab(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, tab: i32) {
    st.selected.clear();
    win.set_tab(tab);
    win.set_screen(0);
    show_main(win, st, phone);
}

/// A widget being set up: the next note tapped is the one it shows.
pub(crate) fn pick_for_widget(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, id: i32) {
    st.widget_setup = Some(id);
    go_tab(win, st, phone, 0);
    say(win, Some(w("wg_pick_title")));
}

fn tapped_path(st: &Ui, pinned: bool, i: i32) -> Option<String> {
    let list = if pinned {
        &st.shown_pinned
    } else {
        &st.shown_rest
    };
    usize::try_from(i).ok().and_then(|i| list.get(i)).cloned()
}

fn toggle(st: &mut Ui, path: String) {
    if let Some(at) = st.selected.iter().position(|p| *p == path) {
        st.selected.remove(at);
    } else {
        st.selected.push(path);
    }
}

/// A new note on Notes: in the chosen folder chip (with its #tag when a tag is chosen).
fn new_from_tab(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let folder = st.chip.new_note_folder().to_string();
    if !folder.is_empty() && !st.t().can_add_to(&folder) {
        say(win, Some(fill("nt_cant_add_view_only", &[&folder])));
        return;
    }
    let text = st.chip.new_note_text();
    note::new_note(win, st, phone, &folder, text);
}

/// The templates (hold +): each, then Templates….
fn templates_menu(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, folder: &str) {
    let list = st.t().templates(phone);
    let mut items: Vec<(String, String, bool)> = list
        .iter()
        .enumerate()
        .map(|(i, t)| (t.shown(), format!("{i}"), false))
        .collect();
    items.push((w("tpl_manage"), "manage".into(), false));
    menu(win, st, &format!("tpl_new:{folder}"), items);
}

/// The folders to move to, for `what` (`move_selected`, `move_note`).
pub(crate) fn folders_menu(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    let folders = st.t().folders(phone);
    let s = st.t();
    let mut items = vec![(w("notes_no_folder"), String::new(), false)];
    items.extend(
        folders
            .into_iter()
            .filter(|f| s.can_add_to(f))
            .map(|f| (f.clone(), f, false)),
    );
    items.push((w("notes_new_folder"), "\u{0}new".into(), false));
    drop(s);
    menu(win, st, what, items);
}

/// Moves the selected notes (or the open one) to a folder.
pub(crate) fn move_to(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    paths: &[String],
    folder: &str,
) -> Vec<String> {
    let r = st.t().move_to(phone, paths, folder);
    match r {
        Ok(p) => p,
        Err(_) => {
            say(win, Some(w("notes_cant_save")));
            paths.to_vec()
        }
    }
}

/// A menu's item picked on the tabs; false when the menu isn't theirs.
pub(crate) fn menu_picked(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    if what == "sort" {
        {
            let mut s = st.t();
            if let Some(k) = v.strip_prefix("sort:") {
                s.kept.0.settings.sort = Sort::from_key(k);
            } else if let Some(k) = v.strip_prefix("view:") {
                s.kept.0.settings.view = View::from_key(k);
            }
            s.save_kept(phone);
        }
        show_main(win, st, phone);
        return true;
    }
    if let Some(folder) = what.strip_prefix("tpl_new:") {
        if v == "manage" {
            files::open_templates(win, st, phone);
            return true;
        }
        let list = st.t().templates(phone);
        if let Some(t) = v.parse::<usize>().ok().and_then(|i| list.get(i)) {
            let when = st.when(phone);
            let r = st
                .t()
                .from_template(phone, t, folder, (&when.0, &when.1, &when.2));
            match r {
                Ok(p) => note::open(win, st, phone, &p, 0),
                Err(_) => say(win, Some(w("notes_cant_save"))),
            }
        }
        return true;
    }
    if what == "move_selected" {
        if v == "\u{0}new" {
            ask_text(
                win,
                st,
                "new_folder_move:",
                &w("notes_new_folder"),
                "",
                &w("notes_folder_name"),
                "",
                &w("nt_done"),
            );
            return true;
        }
        let paths = std::mem::take(&mut st.selected);
        move_to(win, st, phone, &paths, v);
        show_main(win, st, phone);
        return true;
    }
    if what == "select_more" {
        match v {
            "share" => {
                let keys = st.selected.clone();
                note::open_share(win, st, phone, keys);
            }
            "send" => {
                let mut text = String::new();
                for p in &st.selected {
                    let open = st.t().read(phone, p);
                    if plenty_crypto::notelock::is_locked(&open) {
                        continue;
                    }
                    if !text.is_empty() {
                        text.push_str("\n\n");
                    }
                    text.push_str(&format!("# {}\n\n{open}", notes::names::title_of(p)));
                }
                let title = st
                    .selected
                    .first()
                    .map(|p| notes::names::title_of(p).to_string())
                    .unwrap_or_default();
                crate::send_once(win, phone, &title, &text);
            }
            _ => {}
        }
        return true;
    }
    if what == "add_folders" {
        match v {
            "folder" => ask_text(
                win,
                st,
                "new_folder:",
                &w("notes_new_folder"),
                "",
                &w("notes_folder_name"),
                "",
                &w("nt_done"),
            ),
            _ => note::new_note(win, st, phone, "", None),
        }
        return true;
    }
    if let Some(folder) = what.strip_prefix("folder:") {
        let folder = folder.to_string();
        match v {
            "note" => {
                if st.t().can_add_to(&folder) {
                    note::new_note(win, st, phone, &folder, None);
                } else {
                    say(win, Some(fill("nt_cant_add_view_only", &[&folder])));
                }
            }
            "inside" => ask_text(
                win,
                st,
                &format!("new_folder:{folder}"),
                &w("nt_new_folder_inside"),
                "",
                &w("notes_folder_name"),
                "",
                &w("nt_done"),
            ),
            "rename" => {
                let name = plenty_store::tree::name(&folder).to_string();
                ask_text(
                    win,
                    st,
                    &format!("rename_folder:{folder}"),
                    &w("nt_rename_folder"),
                    "",
                    &w("notes_folder_name"),
                    &name,
                    &w("nt_done"),
                );
            }
            "share" => note::open_share(win, st, phone, vec![notes::names::folder_key(&folder)]),
            "send" => {
                let made = {
                    let s = st.t();
                    let t = s.tree(phone);
                    notes::data::folder_zip(
                        &notes::store::NotesFolder::new(t.as_ref()),
                        &s.kept.0.made,
                        &folder,
                        std::io::Cursor::new(Vec::new()),
                    )
                    .map(std::io::Cursor::into_inner)
                };
                match made {
                    Ok(bytes) => {
                        let name = format!("{}.zip", plenty_store::tree::name(&folder));
                        if let Err(e) =
                            phone.share_files(&[(name, "application/zip".into(), bytes)])
                        {
                            say(win, Some(e));
                        }
                    }
                    Err(_) => say(win, Some(w("nx_cant_make"))),
                }
            }
            "delete" => {
                let r = st.t().delete_folder(phone, &folder);
                say(
                    win,
                    Some(match r {
                        Ok(true) => w("nt_folder_deleted"),
                        Ok(false) => w("nt_folder_not_empty"),
                        Err(_) => w("notes_cant_save"),
                    }),
                );
                show_main(win, st, phone);
            }
            _ => {}
        }
        return true;
    }
    false
}

/// A name typed on the tabs (a new folder, a folder renamed); false when it isn't theirs.
pub(crate) fn text_done(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    let name = text.trim();
    if let Some(parent) = what.strip_prefix("new_folder_move:") {
        if name.is_empty() {
            return false;
        }
        let made = st.t().new_folder(phone, parent, name);
        if let Ok(f) = made {
            let paths = std::mem::take(&mut st.selected);
            if paths.is_empty() {
                note::moved_to(win, st, phone, &f);
            } else {
                move_to(win, st, phone, &paths, &f);
            }
        }
        win.set_dialog(0);
        show_main(win, st, phone);
        return true;
    }
    if let Some(parent) = what.strip_prefix("new_folder:") {
        if name.is_empty() {
            return false;
        }
        if st.t().new_folder(phone, parent, name).is_err() {
            say(win, Some(w("notes_cant_save")));
        }
        win.set_dialog(0);
        show_main(win, st, phone);
        return true;
    }
    if let Some(folder) = what.strip_prefix("rename_folder:") {
        if name.is_empty() {
            return false;
        }
        if st.t().rename_folder(phone, folder, name).is_err() {
            say(win, Some(w("notes_cant_save")));
        }
        win.set_dialog(0);
        show_main(win, st, phone);
        return true;
    }
    false
}

/// A confirm's yes for the tabs; false when it isn't theirs.
pub(crate) fn confirmed(
    _win: &NotesWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
) -> bool {
    false
}

fn sort_menu(win: &NotesWindow, st: &mut Ui) {
    let (sort, view) = {
        let s = st.t();
        (s.kept.0.settings.sort, s.kept.0.settings.view)
    };
    let mut rows: Vec<GroupRow> = Sort::ALL
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                w("nt_sort_label"),
                i == 0,
                s.words(),
                String::new(),
                *s == sort,
                false,
                format!("sort:{}", s.key()),
            )
        })
        .collect();
    rows.extend(View::ALL.iter().enumerate().map(|(i, v)| {
        (
            w("nt_view_label"),
            i == 0,
            v.words(),
            String::new(),
            *v == view,
            false,
            format!("view:{}", v.key()),
        )
    }));
    grouped(win, st, "sort", rows);
}

pub(crate) fn wire(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_tab_chosen, |i| {
        let mut s = st.borrow_mut();
        go_tab(&win, &mut s, phone.as_ref(), i);
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = st.borrow_mut();
        s.query = q.to_string();
        if win.get_tab() != 0 && !q.is_empty() {
            win.set_tab(0);
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = st.borrow_mut();
        if let Some(c) = usize::try_from(i)
            .ok()
            .and_then(|i| s.chips.get(i))
            .cloned()
        {
            s.chip = c;
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sort_tapped, || {
        let mut s = st.borrow_mut();
        sort_menu(&win, &mut s);
    });
    on!(win, st, phone, on_add_tapped, || {
        let mut s = st.borrow_mut();
        match win.get_tab() {
            1 => menu(
                &win,
                &mut s,
                "add_folders",
                vec![
                    (w("notes_new_folder"), "folder".into(), false),
                    (w("notes_new"), "note".into(), false),
                ],
            ),
            _ => new_from_tab(&win, &mut s, phone.as_ref()),
        }
    });
    on!(win, st, phone, on_add_held, || {
        let mut s = st.borrow_mut();
        let folder = s.chip.new_note_folder().to_string();
        templates_menu(&win, &mut s, phone.as_ref(), &folder);
    });
    on!(win, st, phone, on_card_tapped, |pinned, i| {
        let mut s = st.borrow_mut();
        let Some(path) = tapped_path(&s, pinned, i) else {
            return;
        };
        if let Some(id) = s.widget_setup.take() {
            {
                let mut t = s.t();
                t.kept.0.widgets.insert(id, path);
                t.save_kept(phone.as_ref());
            }
            phone.widget_set(id);
            show_main(&win, &mut s, phone.as_ref());
            return;
        }
        if !s.selected.is_empty() {
            toggle(&mut s, path);
            show_main(&win, &mut s, phone.as_ref());
            return;
        }
        // two columns: the note open beside the list is put away first (saved, as Back does)
        if win.get_screen() == 3 {
            note::back(&win, &mut s, phone.as_ref());
            if win.get_screen() == 3 {
                return;
            }
        }
        note::open(&win, &mut s, phone.as_ref(), &path, 0);
        win.invoke_take_back_focus();
    });
    on!(win, st, phone, on_card_held, |pinned, i| {
        let mut s = st.borrow_mut();
        let Some(path) = tapped_path(&s, pinned, i) else {
            return;
        };
        toggle(&mut s, path);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_close, || {
        let mut s = st.borrow_mut();
        s.selected.clear();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_pin, || {
        let mut s = st.borrow_mut();
        let paths = s.selected.clone();
        let all_pinned = paths.iter().all(|p| s.t().pinned(p));
        s.t().pin(phone.as_ref(), &paths, !all_pinned);
        s.selected.clear();
        say(
            &win,
            Some(w(if all_pinned {
                "notes_unpinned"
            } else {
                "notes_pinned_one"
            })),
        );
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_move, || {
        let mut s = st.borrow_mut();
        folders_menu(&win, &mut s, phone.as_ref(), "move_selected");
    });
    on!(win, st, phone, on_select_delete, || {
        let mut s = st.borrow_mut();
        let paths = std::mem::take(&mut s.selected);
        let r = s.t().delete(phone.as_ref(), &paths);
        match r {
            Ok(names) => say_undo(&win, &mut s, &w("nt_moved_to_bin"), names),
            Err(_) => say(&win, Some(w("notes_cant_save"))),
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_more, || {
        let mut s = st.borrow_mut();
        let theirs = s
            .selected
            .iter()
            .any(|p| notes::sync::is_theirs(&s.t().kept.0.shared, p));
        let mut items = Vec::new();
        if !theirs {
            items.push((w("nt_share_menu"), "share".to_string(), false));
        }
        // locked notes are left out of Send once: with only those, there's nothing to send
        let locked: Vec<String> = s
            .t()
            .notes(phone.as_ref())
            .unwrap_or_default()
            .into_iter()
            .filter(|n| n.locked)
            .map(|n| n.path)
            .collect();
        let all_locked = s.selected.iter().all(|p| locked.contains(p));
        if !all_locked {
            items.push((w("notes_send_once_menu"), "send".to_string(), false));
        }
        menu(&win, &mut s, "select_more", items);
    });
    on!(win, st, phone, on_undo, || {
        let mut s = st.borrow_mut();
        win.set_message(SharedString::new());
        if let Some(names) = s.undo.take() {
            let _ = s.t().bring_back(phone.as_ref(), &names);
        }
        if win.get_screen() == 0 {
            show_main(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_f_change_tapped, || {
        let mut s = st.borrow_mut();
        files::open_folder_page(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_tapped, |i| {
        let mut s = st.borrow_mut();
        let Some(f) = usize::try_from(i)
            .ok()
            .and_then(|i| s.folder_rows.get(i))
            .cloned()
        else {
            return;
        };
        s.chip = if f.is_empty() {
            NoteChip::All
        } else {
            NoteChip::Folder(f)
        };
        go_tab(&win, &mut s, phone.as_ref(), 0);
    });
    on!(win, st, phone, on_f_held, |i| {
        let mut s = st.borrow_mut();
        let Some(f) = usize::try_from(i)
            .ok()
            .and_then(|i| s.folder_rows.get(i))
            .cloned()
        else {
            return;
        };
        if f.is_empty() {
            return;
        }
        let theirs = notes::sync::is_theirs(&s.t().kept.0.shared, &f);
        let can_add = s.t().can_add_to(&f);
        let mut items = Vec::new();
        if can_add {
            items.push((w("notes_new"), "note".to_string(), false));
            items.push((w("nt_new_folder_inside"), "inside".to_string(), false));
        }
        if !theirs {
            items.push((w("nt_rename_folder"), "rename".to_string(), false));
            items.push((w("nt_share_menu"), "share".to_string(), false));
        }
        items.push((w("nt_send_folder"), "send".to_string(), false));
        if !theirs {
            items.push((w("nt_delete_folder"), "delete".to_string(), true));
        }
        menu(&win, &mut s, &format!("folder:{f}"), items);
    });
    on!(win, st, phone, on_t_tapped, |i| {
        let mut s = st.borrow_mut();
        let Some(t) = usize::try_from(i)
            .ok()
            .and_then(|i| s.tag_rows.get(i))
            .cloned()
        else {
            return;
        };
        s.chip = NoteChip::Tag(t);
        go_tab(&win, &mut s, phone.as_ref(), 0);
    });
    on!(win, st, phone, on_screen_back, || {
        let mut s = st.borrow_mut();
        match win.get_screen() {
            3 => note::back(&win, &mut s, phone.as_ref()),
            4 => note::versions_back(&win, &mut s, phone.as_ref()),
            6 => win.set_screen(4),
            1 => {
                if s.nav.back() {
                    crate::show_settings(&win, &s, phone.as_ref());
                } else {
                    show_main(&win, &mut s, phone.as_ref());
                    win.set_screen(0);
                }
            }
            5 => {
                crate::show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            }
            7 => {
                // the join screen's own Back borrows the state itself: never while it's borrowed here
                drop(s);
                win.invoke_join_back();
            }
            8 => win.set_screen(2),
            _ => {
                show_main(&win, &mut s, phone.as_ref());
                win.set_screen(0);
            }
        }
    });
}

use crate::files;

#[cfg(test)]
mod tests {
    #[test]
    fn previews_are_drawn_with_letters_the_phone_has() {
        assert_eq!(
            super::shown_preview("☐ milk · ☑ bread · see [the plants](https://example.org) [x"),
            "□ milk · ✓ bread · see the plants [x"
        );
    }

    #[test]
    fn grid_cards_have_shorter_previews() {
        let c = super::NCard {
            preview: "word ".repeat(30).into(),
            ..Default::default()
        };
        let g = super::grid_card(c);
        assert!(g.preview.chars().count() <= super::GRID_PREVIEW + 1);
        assert!(g.preview.ends_with("word…"));
    }
}
