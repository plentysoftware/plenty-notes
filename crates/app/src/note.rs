//! A note (handover §5.5 to §5.9): the title typed at the top, the folder line, writing with the formatting row
//! (saved by itself 1.5 seconds after typing stops, and on leaving), the formatted view (ticks, links, photos in
//! place), Find, the grouped ⋮ (Details and word count, Old versions, Lock, Move to folder, Share and where it's
//! kept, Save as template, Send once, Export, Print, Delete), photos and files as tiles, Start from for a new note,
//! locked notes (always out of screenshots), view-only notes, a file from another app, Old versions and one old
//! version.

use std::cell::RefCell;
use std::rc::Rc;

use notes::names::{folder_of, title_of};
use notes_logic::{count, fill, w};
use plenty_crypto::notelock;
use plenty_ui::markdown::{self, Block, Marker, Tool};
use slint::{ComponentHandle, ModelRc, SharedString, StyledText, VecModel};

use crate::{
    ask_text, confirm, grouped, hand_in, menu, on, picture_image, say, say_undo, screens, strings,
    with_camera, AppPhone, GroupRow, MdBlock, NDetail, NStart, NStartRow, NTile, NVersion,
    NotesWindow, Open, Picked, Ui,
};

pub(crate) fn words(win: &NotesWindow) {
    win.set_n_title_hint(w("notes_title_hint").into());
    win.set_n_text_hint(w("notes_text_hint").into());
    win.set_n_start_label(w("tpl_start_from").into());
    win.set_n_tools(strings(Tool::ALL.iter().map(|t| w(t.words())).collect()));
    win.set_n_tools_label(w("nt_formatting").into());
    win.set_n_find_hint(w("ne_find_hint").into());
    win.set_n_find_previous(w("ne_find_previous").into());
    win.set_n_find_next(w("ne_find_next").into());
    win.set_n_find_close_label(w("ne_find_close").into());
    win.set_n_lock_title(w("nl_locked_title").into());
    win.set_n_lock_body(w("nl_locked_body").into());
    win.set_n_lock_label(w("nl_password").into());
    win.set_n_lock_forgot(w("nl_forgot").into());
    win.set_n_lock_closes(w("nt_lock_closes").into());
    win.set_v_title(w("nh_title").into());
    win.set_v_footer(w("nt_versions_footer").into());
    win.set_v_empty(w("nh_none").into());
    win.set_o_put_back(w("nh_put_back").into());
    win.set_o_note(w("nt_put_back_note").into());
    win.set_lk_label(w("nl_password").into());
    win.set_lk_again_label(w("nl_password_again").into());
    win.set_tb_title(w("notes_tool_table").into());
    win.set_tb_columns_label(w("ne_table_columns").into());
    win.set_tb_rows_label(w("ne_table_rows").into());
    win.set_tb_main(w("ne_table_add").into());
    win.set_dt_title(w("ne_details").into());
}

fn styled(inline: &str) -> StyledText {
    StyledText::from_markdown(inline)
        .unwrap_or_else(|_| StyledText::from_plain_text(&markdown::unmark(inline)))
}

/// The formatted view's blocks, photos in the note loaded (web ones never).
pub(crate) fn blocks_of(st: &Ui, phone: &dyn AppPhone, path: &str, text: &str) -> Vec<MdBlock> {
    markdown::blocks(text)
        .iter()
        .map(|b| {
            let mut m = MdBlock::default();
            match b {
                Block::Heading { level, inline } => {
                    m.kind = 0;
                    m.level = i32::from(*level);
                    // headings in bold, as the design (StyledText has no weight of its own)
                    m.text = if inline.trim().is_empty() {
                        styled(inline)
                    } else {
                        styled(&format!("**{}**", inline.trim()))
                    };
                    m.plain = markdown::unmark(inline).into();
                }
                Block::Paragraph { inline } => {
                    m.kind = 1;
                    m.text = styled(inline);
                    m.plain = markdown::unmark(inline).into();
                }
                Block::Item {
                    depth,
                    marker,
                    inline,
                } => {
                    m.kind = 2;
                    m.depth = i32::from(*depth);
                    let ticked = matches!(marker, Marker::Check(true));
                    m.marker = match marker {
                        Marker::Bullet => "•".into(),
                        Marker::Number(n) => format!("{n}.").into(),
                        Marker::Check(_) => SharedString::new(),
                    };
                    m.checked = ticked;
                    m.text = styled(&if ticked {
                        format!("~~{inline}~~")
                    } else {
                        inline.clone()
                    });
                    m.plain = markdown::unmark(inline).into();
                }
                Block::Quote { inline } => {
                    m.kind = 3;
                    m.text = styled(inline);
                    m.plain = markdown::unmark(inline).into();
                }
                Block::Code { text } => {
                    m.kind = 4;
                    m.plain = text.as_str().into();
                }
                Block::Rule => m.kind = 5,
                Block::Row { head, cells } => {
                    m.kind = 6;
                    m.head = *head;
                    m.cells = ModelRc::new(VecModel::from(
                        cells
                            .iter()
                            .map(|c| {
                                if *head {
                                    styled(&format!("**{c}**"))
                                } else {
                                    styled(c)
                                }
                            })
                            .collect::<Vec<_>>(),
                    ));
                }
                Block::Picture { alt, src, web } => {
                    m.kind = 7;
                    m.alt = alt.as_str().into();
                    if !web && !path.is_empty() {
                        let name = src.rsplit('/').next().unwrap_or(src);
                        if let Some(img) = st
                            .t()
                            .file(phone, path, name)
                            .and_then(|b| picture_image(&b, 1600))
                        {
                            m.picture = img;
                            m.has_picture = true;
                        }
                    }
                }
            }
            m
        })
        .collect()
}

/// The folder line: "Work · Shared with the household", or the template's words.
fn folder_line(st: &Ui, phone: &dyn AppPhone, o: &Open) -> String {
    if o.template {
        return w("tpl_editing");
    }
    if o.outside.is_some() {
        return w("ne_outside_banner");
    }
    let folder = if o.path.is_empty() {
        o.folder.clone()
    } else {
        folder_of(&o.path).to_string()
    };
    let mut parts = vec![if folder.is_empty() {
        w("nt_top_folder")
    } else {
        folder
    }];
    if !o.path.is_empty() {
        let share = screens::share_line(st, phone, &o.path);
        if !share.is_empty() {
            parts.push(share);
        }
    }
    parts.join(" · ")
}

fn tiles(st: &Ui, phone: &dyn AppPhone, path: &str, text: &str) -> (Vec<String>, Vec<NTile>) {
    let names = notes::text::linked(text);
    let shown = names
        .iter()
        .map(|n| {
            let thumb = if notes::files::is_image(n) && !path.is_empty() {
                st.t()
                    .file(phone, path, n)
                    .and_then(|b| picture_image(&b, 192))
            } else {
                None
            };
            NTile {
                name: n.as_str().into(),
                has_thumb: thumb.is_some(),
                thumb: thumb.unwrap_or_default(),
                spoken: fill("nf_tile", &[n]).into(),
            }
        })
        .collect();
    (names, shown)
}

/// Shows the open note.
fn show(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(o) = st.note.clone() else { return };
    win.set_n_folder_line(folder_line(st, phone, &o).into());
    let taps = !o.view_only && !o.template && o.outside.is_none() && !o.locked;
    // "Tap to move the note" only where a tap moves it (not a template, a view-only note or a locked one)
    win.set_n_folder_spoken(
        if o.path.is_empty() || !taps {
            folder_line(st, phone, &o)
        } else {
            fill("notes_move_from", &[&folder_line(st, phone, &o)])
        }
        .into(),
    );
    win.set_n_folder_taps(taps);
    win.set_n_pinned(!o.path.is_empty() && st.t().pinned(&o.path));
    win.set_n_has_pin(!o.template && o.outside.is_none() && !o.path.is_empty());
    win.set_n_has_menu(o.outside.is_none());
    win.set_n_read_only(o.view_only || o.outside.is_some());
    win.set_n_locked(o.locked);
    win.set_n_lock_password(SharedString::new());
    win.set_n_lock_problem(SharedString::new());
    win.set_n_lock_button(w("nl_unlock").into());
    if o.outside.is_some() {
        win.set_n_banner(w("ne_outside_body").into());
        win.set_n_banner_button(w("ne_add_to_notes").into());
    } else if o.view_only {
        win.set_n_banner(w("notes_view_only").into());
        win.set_n_banner_button(SharedString::new());
    } else {
        win.set_n_banner(SharedString::new());
        win.set_n_banner_button(SharedString::new());
    }
    let starts: Vec<String> = if o.new && !o.template {
        let mut v: Vec<String> = st.t().templates(phone).iter().map(|t| t.shown()).collect();
        v.push(w("tpl_manage"));
        v
    } else {
        Vec::new()
    };
    // in rows that fit the width (the room is read from the window, in rem, so large text is counted)
    let rows: Vec<NStartRow> =
        notes_logic::chip_rows(&starts, win.get_n_start_room(), win.get_n_start_pad())
            .into_iter()
            .map(|r| NStartRow {
                chips: ModelRc::new(VecModel::from(
                    r.into_iter()
                        .map(|i| NStart {
                            label: starts.get(i).cloned().unwrap_or_default().into(),
                            i: i32::try_from(i).unwrap_or(0),
                        })
                        .collect::<Vec<_>>(),
                )),
            })
            .collect();
    win.set_n_start_rows(ModelRc::new(VecModel::from(rows)));
    win.set_n_start_from(strings(starts));
    let text = win.get_n_text().to_string();
    let (names, shown) = if o.locked {
        (Vec::new(), Vec::new())
    } else {
        tiles(st, phone, &o.path, &text)
    };
    win.set_n_tiles(ModelRc::new(VecModel::from(shown)));
    if let Some(n) = st.note.as_mut() {
        n.tiles = names;
    }
    if win.get_n_formatted() && !o.locked {
        win.set_n_blocks(ModelRc::new(VecModel::from(blocks_of(
            st, phone, &o.path, &text,
        ))));
    }
    // a locked note is always out of screenshots while it's on screen, open or not (Standard §12)
    phone.keep_out_of_screenshots(o.sealed);
}

/// Opens a note (`back`: 0 the tabs, 1 Settings).
pub(crate) fn open(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str, back: i32) {
    let raw = st.t().read(phone, path);
    let sealed = notelock::is_locked(&raw);
    let text = if sealed {
        st.t().opened(phone, path)
    } else {
        Some(raw)
    };
    let client = phone.client();
    let me = client.as_ref().and_then(|c| c.person_id());
    let standing = st.t().standing(path, me.as_deref(), &|_| String::new());
    let template = notes::templates::is_template(path);
    st.note = Some(Open {
        path: path.to_string(),
        title: title_of(path).to_string(),
        saved: text.clone().unwrap_or_default(),
        template,
        new: false,
        view_only: standing.view_only,
        locked: text.is_none(),
        sealed,
        outside: None,
        folder: folder_of(path).to_string(),
        found: Vec::new(),
        at: 0,
        tiles: Vec::new(),
        back,
    });
    win.set_n_title(title_of(path).into());
    win.set_n_text(text.unwrap_or_default().into());
    win.set_n_dirty(false);
    win.set_n_finding(false);
    win.set_n_formatted(false);
    show(win, st, phone);
    win.set_screen(3);
}

/// A new note in a folder, with text to start with (a #tag); made in the folder once something's typed.
pub(crate) fn new_note(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    folder: &str,
    text: Option<String>,
) {
    st.note = Some(Open {
        new: true,
        folder: folder.to_string(),
        ..Open::default()
    });
    win.set_n_title(SharedString::new());
    win.set_n_text(text.unwrap_or_default().into());
    win.set_n_dirty(false);
    win.set_n_finding(false);
    win.set_n_formatted(false);
    show(win, st, phone);
    win.set_screen(3);
}

/// Saves what's on screen: the text (sealed again when locked), and the title as the file's name.
pub(crate) fn save_now(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(mut o) = st.note.clone() else { return };
    if o.outside.is_some() || o.view_only || o.locked {
        return;
    }
    let title: String = win
        .get_n_title()
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string();
    let text = win.get_n_text().to_string();
    if o.path.is_empty() {
        if title.is_empty() && text.trim().is_empty() {
            return;
        }
        let made = st.t().new_note(phone, &o.folder, &title, &text);
        match made {
            Ok(p) => {
                o.title = title_of(&p).to_string();
                // a name already taken gets " 2": the box says so, or each save renamed it again (the Pixel check)
                if !title.is_empty() && o.title != title {
                    win.set_n_title(o.title.as_str().into());
                }
                o.path = p;
                o.saved = text;
                o.new = false;
                st.note = Some(o);
                show(win, st, phone);
            }
            Err(_) => say(win, Some(w("notes_cant_save"))),
        }
        return;
    }
    if text != o.saved {
        let r = st.t().save(phone, &o.path, &text);
        match r {
            Ok(()) => o.saved = text,
            Err(e) => {
                let words = e.to_string();
                say(
                    win,
                    Some(if words == w("nf_locked_meanwhile") {
                        words
                    } else {
                        w("notes_cant_save")
                    }),
                );
            }
        }
    }
    if !title.is_empty() && title != o.title {
        let r = st.t().rename(phone, &o.path, &title);
        if let Ok(p) = r {
            o.title = title_of(&p).to_string();
            o.path = p;
            if o.title != title {
                win.set_n_title(o.title.as_str().into());
            }
        }
    }
    o.new = false;
    st.note = Some(o);
}

/// Leaving the note: saved, out of screenshots no more, back where it came from.
pub(crate) fn back(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    save_now(win, st, phone);
    phone.keep_out_of_screenshots(false);
    let to = st.note.take().map(|o| o.back).unwrap_or(0);
    win.set_n_finding(false);
    if to == 1 {
        crate::show_settings(win, st, phone);
        win.set_screen(1);
    } else {
        screens::show_main(win, st, phone);
        win.set_screen(0);
    }
}

/// The app is left: what's typed is saved.
pub(crate) fn leaving(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if win.get_screen() == 3 {
        save_now(win, st, phone);
    }
}

/// The app came back: a locked note that closed meanwhile (5 minutes away, or the screen turned off) asks again.
pub(crate) fn came_back(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.t().check_screen(phone);
    relock_if_closed(win, st, phone);
}

fn relock_if_closed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if win.get_screen() != 3 {
        return;
    }
    let Some(o) = st.note.clone() else { return };
    if o.sealed && !o.locked && st.t().opened(phone, &o.path).is_none() {
        if let Some(n) = st.note.as_mut() {
            n.locked = true;
        }
        win.set_n_text(SharedString::new());
        win.set_n_dirty(false);
        show(win, st, phone);
    }
}

/// Something changed away from the screen (a sync): the open note shows it, unless it's being typed.
pub(crate) fn outside_changed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    relock_if_closed(win, st, phone);
    let Some(o) = st.note.clone() else { return };
    if o.path.is_empty() || o.locked || o.sealed || win.get_n_dirty() {
        return;
    }
    if !st.t().exists(phone, &o.path) {
        return;
    }
    let now = st.t().read(phone, &o.path);
    if now != o.saved && win.get_n_text().as_str() == o.saved {
        win.set_n_text(now.clone().into());
        if let Some(n) = st.note.as_mut() {
            n.saved = now;
        }
        show(win, st, phone);
    }
}

/// Files shared or opened from another app: a `.md` or `.txt` opened is read here first (Add to my notes); shared
/// text, photos and PDFs become a new note.
pub(crate) fn handed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let files = phone.handed();
    let text = phone.handed_text();
    if let [one] = files.as_slice() {
        let lower = one.name.to_lowercase();
        if lower.ends_with(".md") || lower.ends_with(".txt") || lower.ends_with(".markdown") {
            let Ok(body) = String::from_utf8(one.bytes.clone()) else {
                say(win, Some(w("ne_not_text")));
                return;
            };
            st.note = Some(Open {
                outside: Some(one.name.clone()),
                saved: body.clone(),
                ..Open::default()
            });
            let title = one
                .name
                .rsplit_once('.')
                .map(|(b, _)| b)
                .unwrap_or(&one.name);
            win.set_n_title(title.into());
            win.set_n_text(body.into());
            win.set_n_dirty(false);
            win.set_n_finding(false);
            win.set_n_formatted(true);
            show(win, st, phone);
            win.set_screen(3);
            return;
        }
    }
    if files.is_empty() && text.is_none() {
        return;
    }
    screens::go_tab(win, st, phone, 0);
    new_note(win, st, phone, "", text);
    // the subject it came with is the title, as 0.20.4 (a title can't hold `/`)
    if let Some(subject) = phone.handed_subject() {
        win.set_n_title(subject.replace('/', "-").into());
        win.set_n_dirty(true);
    }
    if !files.is_empty() {
        save_now_forced(win, st, phone);
        add_files(win, st, phone, files);
    }
}

/// Makes the new note's file now (photos and files need a place next to it).
fn save_now_forced(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.note.as_ref().is_some_and(|o| o.path.is_empty()) && win.get_n_title().is_empty() {
        win.set_n_title(w("notes_untitled").into());
    }
    save_now(win, st, phone);
}

/// Photos and files into the open note, each at the cursor, then saved.
fn add_files(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, files: Vec<Picked>) {
    save_now_forced(win, st, phone);
    let Some(path) = st
        .note
        .as_ref()
        .map(|o| o.path.clone())
        .filter(|p| !p.is_empty())
    else {
        return;
    };
    let stamp = {
        let d = crate::local_now(phone);
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            d.year(),
            d.month(),
            d.day(),
            d.hour(),
            d.minute(),
            d.second()
        )
    };
    let mut text = win.get_n_text().to_string();
    let mut at = usize::try_from(win.get_n_cursor())
        .unwrap_or(text.len())
        .min(text.len());
    let mut n = 0;
    for f in files {
        let name = if f.name.is_empty() {
            "file".to_string()
        } else {
            f.name.clone()
        };
        let (bytes, name) = notes::files::prepare(f.bytes, &f.mime, &name, &stamp);
        let added = st.t().add_file(phone, &path, &name, &bytes);
        match added {
            Ok(a) => {
                let e = markdown::insert_block(&text, at, &a.markdown);
                text = e.text;
                at = e.end;
                n += 1;
            }
            Err(e) => say(win, Some(e)),
        }
    }
    if n > 0 {
        win.set_n_text(text.into());
        save_now(win, st, phone);
        show(win, st, phone);
    }
}

/// A file or photos handed back for the note.
pub(crate) fn file_in(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    if handed_back(win, st, phone, tag) {
        return;
    }
    if tag == "attach:" {
        let files = crate::taken_in();
        add_files(win, st, phone, files);
    }
}

fn attach_menu(win: &NotesWindow, st: &mut Ui) {
    menu(
        win,
        st,
        "attach",
        vec![
            (w("nf_camera"), "camera".into(), false),
            (w("nf_photos"), "photos".into(), false),
            (w("nf_file"), "file".into(), false),
        ],
    );
}

/// Who made an old version, as the design: "You, on Pixel 9a" for this phone's own copies, a capital first.
fn who_line(phone: &dyn AppPhone, v: &notes::history::Version, my_name: Option<&str>) -> String {
    let device = phone.device_name();
    let line = if !v.from_server && !device.trim().is_empty() {
        fill("nh_you_on", &[&device])
    } else {
        notes::history::who(v, my_name)
    };
    let mut c = line.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => line,
    }
}

/// The note's ⋮ in groups (§5.7): items hide where they don't apply.
fn note_menu(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(o) = st.note.clone() else { return };
    let theirs = !o.path.is_empty() && notes::sync::is_theirs(&st.t().kept.0.shared, &o.path);
    let g = String::new();
    let mut rows: Vec<GroupRow> = Vec::new();
    let mut push = |first: bool, key: &str, value: &str, danger: bool| {
        rows.push((
            g.clone(),
            first,
            w(key),
            String::new(),
            false,
            danger,
            value.to_string(),
        ));
    };
    if o.template {
        push(true, "ne_details", "details", false);
        push(true, "tpl_delete", "delete_template", true);
        grouped(win, st, "note", rows);
        return;
    }
    push(true, "ne_details", "details", false);
    push(false, "nh_title", "versions", false);
    if !o.view_only {
        if o.sealed {
            push(true, "nl_options", "lock_options", false);
        } else {
            push(true, "nl_lock", "lock", false);
        }
    }
    let mut first = true;
    if !o.view_only {
        push(first, "notes_move", "move", false);
        first = false;
    }
    if !theirs {
        push(first, "nt_share_menu", "share", false);
        first = false;
    }
    if !o.sealed {
        push(first, "tpl_save_as", "save_template", false);
    }
    let mut first = true;
    if !o.sealed {
        push(first, "notes_send_once_menu", "send_once", false);
        first = false;
    }
    push(first, "nx_export", "export", false);
    push(false, "nx_print", "print", false);
    if !o.view_only {
        push(true, "notes_delete", "delete", true);
    }
    let _ = phone;
    grouped(win, st, "note", rows);
}

/// The open note's path, made if it's new; None (with words) when there's nothing to make it from.
fn path_now(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) -> Option<String> {
    save_now(win, st, phone);
    let p = st
        .note
        .as_ref()
        .map(|o| o.path.clone())
        .filter(|p| !p.is_empty());
    if p.is_none() {
        say(win, Some(w("notes_write_first")));
    }
    p
}

fn details(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(o) = st.note.clone() else { return };
    let text = win.get_n_text().to_string();
    let c = notes::text::counts(&text);
    let info = if o.path.is_empty() {
        None
    } else {
        st.t().tree(phone).info(&o.path)
    };
    let note = if o.path.is_empty() {
        None
    } else {
        st.t().note(phone, &o.path)
    };
    let mut lines = vec![
        (w("nd_words"), c.words.to_string()),
        (w("nd_characters"), c.characters.to_string()),
        (w("nd_no_spaces"), c.no_spaces.to_string()),
        (w("nd_lines"), c.lines.to_string()),
        (w("nd_reading"), count("nd_minutes", c.minutes as i64)),
        (
            w("nd_boxes"),
            fill("nt_boxes", &[&c.ticked.to_string(), &c.boxes.to_string()]),
        ),
        (w("nd_files"), c.files.to_string()),
    ];
    if let Some(i) = &info {
        lines.push((w("nd_size"), notes_logic::data::size_words(i.size)));
    }
    if let Some(n) = &note {
        lines.push((w("nd_made"), st.changed_words(phone, n.created)));
        lines.push((w("nd_changed"), st.changed_words(phone, n.modified)));
    }
    let folder = folder_of(&o.path);
    lines.push((
        w("nd_folder"),
        if folder.is_empty() {
            w("nt_top_folder")
        } else {
            folder.to_string()
        },
    ));
    let local = !o.path.is_empty() && st.t().kept.0.shares.is_local(&o.path);
    lines.push((
        w("nd_kept"),
        w(if local || !crate::Ui::joined(phone) {
            "nd_this_phone"
        } else {
            "nd_account"
        }),
    ));
    if o.sealed {
        lines.push((w("nd_lock"), w("nd_locked")));
    }
    if !o.path.is_empty() {
        lines.push((w("nd_file"), o.path.clone()));
    }
    win.set_dt_lines(ModelRc::new(VecModel::from(
        lines
            .into_iter()
            .map(|(l, v)| NDetail {
                label: l.into(),
                value: v.into(),
            })
            .collect::<Vec<_>>(),
    )));
    win.set_dialog(17);
}

/// Opens the share sheet for notes (by path) or a folder (by its key, `Work/`).
pub(crate) fn open_share(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, keys: Vec<String>) {
    let Some(first) = keys.first().cloned() else {
        return;
    };
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    let people = client.as_ref().map(|c| c.people()).unwrap_or_default();
    let (share, place) = {
        let s = st.t();
        let share = s.kept.0.shares.share_of(&first).to_string();
        let place = match s.kept.0.shares.place(&first) {
            notes::shares::Place::Device => plenty_ui::share::Place::Device,
            notes::shares::Place::Account => plenty_ui::share::Place::Account,
            notes::shares::Place::Family => plenty_ui::share::Place::Family,
        };
        (share, place)
    };
    let sheet = plenty_ui::share::Sheet::new(Some(&share), place, &people, joined, true, true);
    st.sharing = Some((keys.join("\n"), sheet));
    win.set_sh_title(w("nt_share_menu").into());
    win.set_sh_done(w("plenty_share_done").into());
    win.set_sh_off(w("plenty_share_off").into());
    win.set_sh_view(w("plenty_share_view").into());
    win.set_sh_edit(w("plenty_share_edit").into());
    win.set_sh_rights_info(w("plenty_share_rights_info").into());
    show_share(win, st);
    win.set_dialog(18);
}

fn show_share(win: &NotesWindow, st: &Ui) {
    let Some((_, sheet)) = &st.sharing else {
        return;
    };
    let places: Vec<crate::SharePlace> = sheet
        .place_rows()
        .into_iter()
        .map(|p| crate::SharePlace {
            title: p.title.into(),
            info: p.info.into(),
            on: p.on,
            warn: p.warn,
        })
        .collect();
    win.set_sh_places(ModelRc::new(VecModel::from(places)));
    win.set_sh_family_note(sheet.family_note().unwrap_or_default().into());
    let people: Vec<crate::SharePerson> = sheet
        .people_rows()
        .into_iter()
        .map(|p| crate::SharePerson {
            name: p.name.into(),
            sub: p.sub.into(),
            right: p.right,
            allow_off: p.allow_off,
        })
        .collect();
    win.set_sh_people(ModelRc::new(VecModel::from(people)));
}

/// The open note moved to a folder (Move to folder, or a new folder made for it).
pub(crate) fn moved_to(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, folder: &str) {
    let Some(path) = path_now(win, st, phone) else {
        return;
    };
    let moved = screens::move_to(win, st, phone, &[path], folder);
    if let (Some(n), Some(p)) = (st.note.as_mut(), moved.first()) {
        n.path.clone_from(p);
        n.folder = folder.to_string();
    }
    show(win, st, phone);
}

fn export_menu(win: &NotesWindow, st: &mut Ui) {
    let item = |f: notes::export::Format, key: &str| {
        let (t, line) = f.words();
        (String::new(), false, t, line, false, false, key.to_string())
    };
    let mut rows = vec![
        item(notes::export::Format::Markdown, "md"),
        item(notes::export::Format::Pdf, "pdf"),
        item(notes::export::Format::Text, "txt"),
    ];
    if let Some(r) = rows.first_mut() {
        r.1 = true;
    }
    grouped(win, st, "export", rows);
}

/// The note as a file (Export): (name, type, bytes).
fn export_file(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    format: &str,
) -> Option<(String, String, Vec<u8>)> {
    let o = st.note.clone()?;
    let title = title_of(&o.path).to_string();
    let text = win.get_n_text().to_string();
    let path = o.path.clone();
    let k = st.k.clone();
    let file = |name: &str| kept::lock(&k).file(phone, &path, name);
    if format == "pdf" {
        return match notes_logic::print::pdf(&title, &text, &file) {
            Ok(b) => Some((
                notes::export::out_name(&title, "pdf"),
                "application/pdf".into(),
                b,
            )),
            Err(e) => {
                say(win, Some(e));
                None
            }
        };
    }
    let f = if format == "txt" {
        notes::export::Format::Text
    } else {
        notes::export::Format::Markdown
    };
    match notes::export::make(f, &title, &text, &file) {
        Ok(out) => Some((out.name, out.mime.to_string(), out.bytes)),
        Err(_) => {
            say(win, Some(w("nx_cant_make")));
            None
        }
    }
}

fn export_to(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, format: &str, to: &str) {
    let Some((name, mime, bytes)) = export_file(win, st, phone, format) else {
        return;
    };
    if to == "send" {
        if let Err(e) = phone.share_files(&[(name, mime, bytes)]) {
            say(win, Some(e));
        }
    } else {
        crate::files::save_then_say(win, phone, &name, &mime, bytes, &w("nx_saved"));
    }
}

fn print(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((_, _, pdf)) = export_file(win, st, phone, "pdf") else {
        return;
    };
    let title = st
        .note
        .as_ref()
        .map(|o| title_of(&o.path).to_string())
        .unwrap_or_default();
    if let Err(e) = phone.print_pdf(&title, &pdf) {
        say(win, Some(e));
    }
}

/// A menu's item picked for the note.
pub(crate) fn menu_picked(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    match what {
        "attach" => {
            let weak = win.as_weak();
            match v {
                "camera" => with_camera(
                    phone,
                    Box::new(move |phone: &dyn AppPhone| {
                        phone.take_photo(Box::new(move |got| {
                            if let Some(bytes) = got {
                                hand_in(
                                    &weak,
                                    "attach:",
                                    vec![Picked {
                                        bytes,
                                        name: "IMG.jpg".into(),
                                        mime: "image/jpeg".into(),
                                    }],
                                );
                            }
                        }));
                    }),
                ),
                "photos" => phone.pick_files(
                    "image/*",
                    true,
                    Box::new(move |got| {
                        if !got.is_empty() {
                            hand_in(&weak, "attach:", got);
                        }
                    }),
                ),
                _ => phone.pick_files(
                    "*/*",
                    true,
                    Box::new(move |got| {
                        if !got.is_empty() {
                            hand_in(&weak, "attach:", got);
                        }
                    }),
                ),
            }
        }
        "note" => note_action(win, st, phone, v),
        "export" => {
            let locked = st.note.as_ref().is_some_and(|o| o.sealed);
            let format = v.to_string();
            menu(
                win,
                st,
                &format!("export_to:{format}:{}", if locked { "1" } else { "0" }),
                vec![
                    (w("nx_save_to_folder"), "save".into(), false),
                    (w("nx_send_to_app"), "send".into(), false),
                ],
            );
        }
        "lock_options" => match v {
            "close" => {
                if let Some(p) = st.note.as_ref().map(|o| o.path.clone()) {
                    st.t().close_now(&p);
                    relock_if_closed(win, st, phone);
                }
            }
            "change" => {
                win.set_lk_title(w("nl_change").into());
                win.set_lk_body(SharedString::new());
                win.set_lk_main(w("nl_change").into());
                win.set_lk_one(SharedString::new());
                win.set_lk_two(SharedString::new());
                win.set_lk_problem(SharedString::new());
                st.pass_for = "change_password".into();
                win.set_dialog(15);
            }
            "remove" => confirm(
                win,
                st,
                "remove_lock",
                &w("nl_remove"),
                &w("nl_remove_info"),
                &w("nl_remove"),
                &w("cancel"),
                true,
            ),
            _ => {}
        },
        "move_note" => {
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
                return;
            }
            moved_to(win, st, phone, v);
        }
        "tile" => {
            let Some((at, act)) = v.split_once(':') else {
                return;
            };
            let Some(name) = at
                .parse::<usize>()
                .ok()
                .and_then(|i| st.note.as_ref()?.tiles.get(i).cloned())
            else {
                return;
            };
            tile_action(win, st, phone, &name, act);
        }
        "start" => {}
        _ => {
            if let Some(rest) = what.strip_prefix("export_to:") {
                let (format, locked) = rest.split_once(':').unwrap_or((rest, "0"));
                if locked == "1" {
                    let (body, button) = notes::export::locked_warning();
                    confirm(
                        win,
                        st,
                        &format!("export_anyway:{format}:{v}"),
                        &w("nx_export"),
                        &body,
                        &button,
                        &w("cancel"),
                        false,
                    );
                } else {
                    export_to(win, st, phone, format, v);
                }
            }
        }
    }
}

fn tile_action(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, name: &str, act: &str) {
    let Some(path) = st.note.as_ref().map(|o| o.path.clone()) else {
        return;
    };
    if act == "remove" {
        confirm(
            win,
            st,
            &format!("remove_file:{name}"),
            &w("nf_remove"),
            &fill("nf_remove_confirm", &[name]),
            &w("nf_remove"),
            &w("cancel"),
            true,
        );
        return;
    }
    let Some(bytes) = st.t().file(phone, &path, name) else {
        say(win, Some(w("nf_missing")));
        return;
    };
    let mime = notes::files::mime(name);
    match act {
        "send" => {
            if let Err(e) = phone.share_files(&[(name.to_string(), mime.to_string(), bytes)]) {
                say(win, Some(e));
            }
        }
        "save" => crate::files::save_then_say(win, phone, name, mime, bytes, &w("nx_saved")),
        _ => {
            if let Err(e) = phone.open_file(name, mime, &bytes) {
                say(win, Some(e));
            }
        }
    }
}

fn note_action(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, v: &str) {
    match v {
        "details" => details(win, st, phone),
        "versions" => {
            if let Some(p) = path_now(win, st, phone) {
                open_versions(win, st, phone, &p);
            }
        }
        "lock" => {
            if path_now(win, st, phone).is_none() {
                return;
            }
            win.set_lk_title(w("nl_lock").into());
            win.set_lk_body(w("nl_lock_body").into());
            win.set_lk_main(w("nl_lock_button").into());
            win.set_lk_one(SharedString::new());
            win.set_lk_two(SharedString::new());
            win.set_lk_problem(SharedString::new());
            st.pass_for = "lock".into();
            win.set_dialog(15);
        }
        "lock_options" => menu(
            win,
            st,
            "lock_options",
            vec![
                (w("nl_lock_now"), "close".into(), false),
                (w("nl_change"), "change".into(), false),
                (w("nl_remove"), "remove".into(), true),
            ],
        ),
        "move" => screens::folders_menu(win, st, phone, "move_note"),
        "share" => {
            if let Some(p) = path_now(win, st, phone) {
                open_share(win, st, phone, vec![p]);
            }
        }
        "save_template" => ask_text(
            win,
            st,
            "save_template",
            &w("tpl_save_as"),
            &w("tpl_save_note"),
            &w("tpl_name_hint"),
            &win.get_n_title(),
            &w("nt_done"),
        ),
        "send_once" => {
            let title = win.get_n_title().to_string();
            let text = win.get_n_text().to_string();
            crate::send_once(win, phone, &title, &text);
        }
        "export" => {
            if path_now(win, st, phone).is_some() {
                export_menu(win, st);
            }
        }
        "print" => {
            if path_now(win, st, phone).is_some() {
                print(win, st, phone);
            }
        }
        "delete" => {
            let Some(p) = path_now(win, st, phone) else {
                return;
            };
            phone.keep_out_of_screenshots(false);
            let r = st.t().delete(phone, std::slice::from_ref(&p));
            st.note = None;
            screens::show_main(win, st, phone);
            win.set_screen(0);
            match r {
                Ok(names) => say_undo(win, st, &w("nt_moved_to_bin"), names),
                Err(_) => say(win, Some(w("notes_cant_save"))),
            }
        }
        "delete_template" => {
            let name = win.get_n_title().to_string();
            confirm(
                win,
                st,
                "delete_template",
                &w("tpl_delete"),
                &fill("tpl_delete_confirm", &[&name]),
                &w("tpl_delete"),
                &w("cancel"),
                true,
            );
        }
        _ => {}
    }
}

/// A choice made for the note (none now).
pub(crate) fn chose(
    _win: &NotesWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
    _v: &str,
) {
}

/// A line of words given for the note; false when it isn't the note's.
pub(crate) fn text_done(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> bool {
    if what == "save_template" {
        let name = text.trim();
        if name.is_empty() {
            return false;
        }
        let body = win.get_n_text().to_string();
        let r = st.t().save_template(phone, name, &body);
        win.set_dialog(0);
        say(
            win,
            Some(match r {
                Ok(_) => fill("tpl_saved", &[name]),
                Err(_) => w("notes_cant_save"),
            }),
        );
        return true;
    }
    false
}

/// A confirm's yes for the note; false when it isn't the note's.
pub(crate) fn confirmed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) -> bool {
    if let Some(name) = what.strip_prefix("remove_file:") {
        let Some(path) = st.note.as_ref().map(|o| o.path.clone()) else {
            return true;
        };
        let text = win.get_n_text().to_string();
        let r = st.t().remove_file(phone, &path, name, &text);
        if let Ok(t) = r {
            win.set_n_text(t.into());
            save_now(win, st, phone);
            show(win, st, phone);
        }
        return true;
    }
    if let Some(rest) = what.strip_prefix("export_anyway:") {
        let (format, to) = rest.split_once(':').unwrap_or((rest, "save"));
        export_to(win, st, phone, format, to);
        return true;
    }
    match what {
        "remove_lock" => {
            let Some(path) = st.note.as_ref().map(|o| o.path.clone()) else {
                return true;
            };
            let r = st.t().remove_lock(phone, &path);
            match r {
                Ok(text) => {
                    if let Some(n) = st.note.as_mut() {
                        n.sealed = false;
                        n.saved.clone_from(&text);
                    }
                    win.set_n_text(text.into());
                    say(win, Some(w("nl_removed")));
                    show(win, st, phone);
                }
                Err(e) => say(win, Some(e)),
            }
            true
        }
        "delete_template" => {
            let Some(path) = st.note.as_ref().map(|o| o.path.clone()) else {
                return true;
            };
            let r = st.t().delete_template(phone, &path);
            st.note = None;
            say(
                win,
                Some(if r.is_ok() {
                    w("tpl_deleted")
                } else {
                    w("notes_cant_save")
                }),
            );
            crate::files::open_templates(win, st, phone);
            true
        }
        _ => false,
    }
}

/// A password typed in the plain password dialog for the note (none now).
pub(crate) fn password_done(
    _win: &NotesWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
    _text: &str,
) {
}

// ---------------------------------------------------------------- old versions

fn version_kept(v: &notes::history::Version) -> String {
    w(if v.from_server {
        "nt_kept_connect"
    } else {
        "nt_kept_phone"
    })
}

fn day_heading(st: &Ui, phone: &dyn AppPhone, at: i64) -> String {
    let words = st.changed_words(phone, at);
    if words.contains(':') {
        w("nt_today")
    } else {
        words
    }
}

fn time_of(st: &Ui, phone: &dyn AppPhone, at: i64) -> String {
    let r = st.region(phone);
    notes_logic::when(at, &phone.zone(), &r.date_format(), r.use_24_hour()).1
}

fn show_versions(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let my_name = phone.client().and_then(|c| c.person_name());
    let mut last = String::new();
    let items: Vec<NVersion> = st
        .versions
        .iter()
        .map(|v| {
            let heading = day_heading(st, phone, v.at);
            let shown = if heading == last {
                String::new()
            } else {
                heading.clone()
            };
            last = heading;
            let preview = if notelock::is_locked(&v.text) {
                w("nl_locked_short")
            } else {
                screens::shown_preview(&notes::text::preview(&v.text))
            };
            NVersion {
                heading: shown.into(),
                time: time_of(st, phone, v.at).into(),
                who: who_line(phone, v, my_name.as_deref()).into(),
                kept: version_kept(v).into(),
                preview: preview.into(),
            }
        })
        .collect();
    win.set_v_items(ModelRc::new(VecModel::from(items)));
}

/// Old versions (§5.9): this phone's at once, Plenty Connect's when it answers.
pub(crate) fn open_versions(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, path: &str) {
    let got = st.t().versions(phone, path);
    st.versions = got;
    win.set_v_note(title_of(path).into());
    show_versions(win, st, phone);
    win.set_screen(4);
    let Some(c) = phone.client().filter(|c| c.is_joined()) else {
        win.set_v_status(SharedString::new());
        return;
    };
    win.set_v_status(w("nh_looking").into());
    let k = st.k.clone();
    let weak = win.as_weak();
    let path = path.to_string();
    std::thread::spawn(move || {
        let got = {
            let s = kept::lock(&k);
            notes_logic::connect::versions(&kept::ClientServer(c.as_ref()), &s, &path)
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.invoke_file_in(
                    match &got {
                        Ok(_) => "versions_ok:".to_string(),
                        Err(e) => format!("versions_problem:{e}"),
                    }
                    .into(),
                );
                SERVER_VERSIONS.with(|v| *v.borrow_mut() = got.unwrap_or_default());
                win.invoke_file_in("versions_in:".into());
            }
        });
    });
}

thread_local! {
    static SERVER_VERSIONS: RefCell<Vec<notes::history::Version>> = const { RefCell::new(Vec::new()) };
}

/// Plenty Connect's versions came back.
pub(crate) fn versions_in(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) -> bool {
    if let Some(p) = tag.strip_prefix("versions_problem:") {
        win.set_v_status(fill("nh_server_problem", &[p]).into());
        return true;
    }
    if tag == "versions_ok:" {
        win.set_v_status(SharedString::new());
        return true;
    }
    if tag == "versions_in:" {
        let server = SERVER_VERSIONS.with(|v| std::mem::take(&mut *v.borrow_mut()));
        let local = std::mem::take(&mut st.versions);
        st.versions = notes::history::merged(local, server);
        if win.get_screen() == 4 {
            show_versions(win, st, phone);
        }
        return true;
    }
    false
}

pub(crate) fn versions_back(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_screen(3);
    show(win, st, phone);
}

fn open_version(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let Some(v) = st.versions.get(i).cloned() else {
        return;
    };
    st.version = Some(i);
    let path = st.note.as_ref().map(|o| o.path.clone()).unwrap_or_default();
    let my_name = phone.client().and_then(|c| c.person_name());
    win.set_o_title(
        format!(
            "{}, {}",
            day_heading(st, phone, v.at),
            time_of(st, phone, v.at)
        )
        .into(),
    );
    let text = if notelock::is_locked(&v.text) {
        let key = st.t().open.remembered(&path, phone.now());
        key.and_then(|k| notelock::open(&v.text, &k).ok())
    } else {
        Some(v.text.clone())
    };
    match text {
        Some(t) => {
            win.set_o_who(
                format!(
                    "{} · {}",
                    who_line(phone, &v, my_name.as_deref()),
                    version_kept(&v)
                )
                .into(),
            );
            win.set_o_blocks(ModelRc::new(VecModel::from(blocks_of(
                st, phone, &path, &t,
            ))));
            win.set_o_can_put_back(true);
        }
        None => {
            win.set_o_who(w("nh_locked_other").into());
            win.set_o_blocks(ModelRc::new(VecModel::from(Vec::<MdBlock>::new())));
            win.set_o_can_put_back(false);
        }
    }
    win.set_screen(6);
}

fn put_back(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(v) = st.version.and_then(|i| st.versions.get(i)).cloned() else {
        return;
    };
    let Some(path) = st.note.as_ref().map(|o| o.path.clone()) else {
        return;
    };
    let r = st.t().put_back(phone, &path, &v.text);
    match r {
        Ok(()) => {
            let raw = st.t().read(phone, &path);
            let text = if notelock::is_locked(&raw) {
                st.t().opened(phone, &path)
            } else {
                Some(raw)
            };
            if let Some(t) = text {
                win.set_n_text(t.clone().into());
                if let Some(n) = st.note.as_mut() {
                    n.saved = t;
                }
            }
            win.set_screen(3);
            show(win, st, phone);
            say(win, Some(w("nh_put_back_done")));
        }
        Err(e) => say(win, Some(e)),
    }
}

// ---------------------------------------------------------------- wiring

fn found_show(win: &NotesWindow, st: &Ui) {
    let Some(o) = &st.note else { return };
    win.set_n_find_count(
        if o.found.is_empty() && !win.get_n_find_query().is_empty() {
            w("ne_find_none")
        } else if o.found.is_empty() {
            String::new()
        } else {
            markdown::find_words(o.at, o.found.len())
        }
        .into(),
    );
    if let Some((a, b)) = o.found.get(o.at) {
        if !win.get_n_formatted() {
            win.set_n_sel_start(*a as i32);
            win.set_n_sel_end(*b as i32);
            win.set_n_sel_serial(win.get_n_sel_serial() + 1);
        }
    }
}

/// The nth box in the formatted view for block `i`.
fn box_number(text: &str, i: usize) -> Option<usize> {
    let blocks = markdown::blocks(text);
    if !matches!(
        blocks.get(i),
        Some(Block::Item {
            marker: Marker::Check(_),
            ..
        })
    ) {
        return None;
    }
    Some(
        blocks
            .iter()
            .take(i)
            .filter(|b| {
                matches!(
                    b,
                    Block::Item {
                        marker: Marker::Check(_),
                        ..
                    }
                )
            })
            .count(),
    )
}

pub(crate) fn wire(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_n_back, || {
        let mut s = st.borrow_mut();
        back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_n_save, || {
        let mut s = st.borrow_mut();
        save_now(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_n_edited, || {});
    on!(win, st, phone, on_n_find, || {
        win.set_n_find_query(SharedString::new());
        win.set_n_find_count(SharedString::new());
        if let Some(o) = st.borrow_mut().note.as_mut() {
            o.found.clear();
            o.at = 0;
        }
        win.set_n_finding(true);
    });
    on!(win, st, phone, on_n_find_edited, |q| {
        let mut s = st.borrow_mut();
        let text = win.get_n_text().to_string();
        if let Some(o) = s.note.as_mut() {
            o.found = markdown::find(&text, &q);
            o.at = 0;
        }
        found_show(&win, &s);
    });
    on!(win, st, phone, on_n_find_step, |forward| {
        let mut s = st.borrow_mut();
        if let Some(o) = s.note.as_mut() {
            o.at = markdown::step(o.at, o.found.len(), forward);
        }
        found_show(&win, &s);
    });
    on!(win, st, phone, on_n_find_close, || {
        win.set_n_finding(false);
        if let Some(o) = st.borrow_mut().note.as_mut() {
            o.found.clear();
        }
    });
    on!(win, st, phone, on_n_show, |on| {
        let mut s = st.borrow_mut();
        save_now(&win, &mut s, phone.as_ref());
        win.set_n_formatted(on);
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_n_pin, || {
        let mut s = st.borrow_mut();
        let Some(p) = s
            .note
            .as_ref()
            .map(|o| o.path.clone())
            .filter(|p| !p.is_empty())
        else {
            return;
        };
        let on = !s.t().pinned(&p);
        s.t().pin(phone.as_ref(), &[p], on);
        say(
            &win,
            Some(w(if on {
                "notes_pinned_one"
            } else {
                "notes_unpinned"
            })),
        );
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_n_more, || {
        let mut s = st.borrow_mut();
        note_menu(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_n_folder_tapped, || {
        let mut s = st.borrow_mut();
        screens::folders_menu(&win, &mut s, phone.as_ref(), "move_note");
    });
    on!(win, st, phone, on_n_start, |i| {
        let mut s = st.borrow_mut();
        let list = s.t().templates(phone.as_ref());
        let Some(t) = usize::try_from(i).ok().and_then(|i| list.get(i)).cloned() else {
            // Templates…
            s.note = None;
            crate::files::open_templates(&win, &mut s, phone.as_ref());
            return;
        };
        let folder = s
            .note
            .as_ref()
            .map(|o| o.folder.clone())
            .unwrap_or_default();
        let when = s.when(phone.as_ref());
        let r = s
            .t()
            .from_template(phone.as_ref(), &t, &folder, (&when.0, &when.1, &when.2));
        match r {
            Ok(p) => open(&win, &mut s, phone.as_ref(), &p, 0),
            Err(_) => say(&win, Some(w("notes_cant_save"))),
        }
    });
    on!(win, st, phone, on_n_banner_tapped, || {
        let mut s = st.borrow_mut();
        let Some(o) = s.note.clone() else { return };
        if let Some(name) = o.outside {
            let text = win.get_n_text().to_string();
            let stem = name.rsplit_once('.').map(|(b, _)| b.to_string());
            let r = s.t().add_text(phone.as_ref(), &text, stem.as_deref());
            match r {
                Ok(Some(p)) => {
                    say(&win, Some(w("ne_added")));
                    open(&win, &mut s, phone.as_ref(), &p, 0);
                }
                _ => say(&win, Some(w("notes_cant_save"))),
            }
        }
    });
    on!(win, st, phone, on_n_tool, |i, anchor, cursor| {
        let mut s = st.borrow_mut();
        let Some(tool) = usize::try_from(i)
            .ok()
            .and_then(|i| Tool::ALL.get(i))
            .copied()
        else {
            return;
        };
        let text = win.get_n_text().to_string();
        let a = usize::try_from(anchor).unwrap_or(0).min(text.len());
        let c = usize::try_from(cursor).unwrap_or(0).min(text.len());
        let e = match tool {
            Tool::Attach => {
                attach_menu(&win, &mut s);
                return;
            }
            Tool::Table => {
                win.set_tb_columns("3".into());
                win.set_tb_rows("3".into());
                win.set_dialog(16);
                return;
            }
            t => markdown::apply(t, &text, a.min(c), a.max(c), &w("notes_link_text")),
        };
        win.set_n_text(e.text.into());
        win.set_n_sel_start(e.start as i32);
        win.set_n_sel_end(e.end as i32);
        win.set_n_sel_serial(win.get_n_sel_serial() + 1);
        win.set_n_dirty(true);
    });
    on!(win, st, phone, on_tb_done, |cols, rows| {
        let text = win.get_n_text().to_string();
        let cols = cols
            .trim()
            .parse::<usize>()
            .unwrap_or(3)
            .clamp(1, markdown::MAX_COLUMNS);
        let rows = rows
            .trim()
            .parse::<usize>()
            .unwrap_or(3)
            .clamp(1, markdown::MAX_ROWS);
        let at = usize::try_from(win.get_n_cursor())
            .unwrap_or(text.len())
            .min(text.len());
        let e = markdown::insert_block(
            &text,
            at,
            &markdown::table(cols, rows, &w("ne_table_heading")),
        );
        win.set_n_text(e.text.into());
        win.set_n_sel_start(e.start as i32);
        win.set_n_sel_end(e.end as i32);
        win.set_n_sel_serial(win.get_n_sel_serial() + 1);
        win.set_n_dirty(true);
    });
    on!(win, st, phone, on_n_link, |url| {
        phone.open_link(&url);
    });
    on!(win, st, phone, on_n_tick, |i| {
        let mut s = st.borrow_mut();
        let text = win.get_n_text().to_string();
        let Some(nth) = usize::try_from(i).ok().and_then(|i| box_number(&text, i)) else {
            return;
        };
        win.set_n_text(markdown::tick(&text, nth).into());
        save_now(&win, &mut s, phone.as_ref());
        show(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_n_picture, |i| {
        let mut s = st.borrow_mut();
        let text = win.get_n_text().to_string();
        let blocks = markdown::blocks(&text);
        if let Some(Block::Picture {
            src, web: false, ..
        }) = usize::try_from(i).ok().and_then(|i| blocks.get(i))
        {
            let name = src.rsplit('/').next().unwrap_or(src).to_string();
            tile_action(&win, &mut s, phone.as_ref(), &name, "open");
        }
    });
    on!(win, st, phone, on_n_tile_tapped, |i| {
        let mut s = st.borrow_mut();
        let Some(name) = usize::try_from(i)
            .ok()
            .and_then(|i| s.note.as_ref()?.tiles.get(i).cloned())
        else {
            return;
        };
        tile_action(&win, &mut s, phone.as_ref(), &name, "open");
    });
    on!(win, st, phone, on_n_tile_held, |i| {
        let mut s = st.borrow_mut();
        let read_only = s.note.as_ref().is_some_and(|o| o.view_only);
        let mut items = vec![
            (w("nf_open"), format!("{i}:open"), false),
            (w("nf_send"), format!("{i}:send"), false),
            (w("nf_save_copy"), format!("{i}:save"), false),
        ];
        if !read_only {
            items.push((w("nf_remove"), format!("{i}:remove"), true));
        }
        menu(&win, &mut s, "tile", items);
    });
    on!(win, st, phone, on_n_unlock, |password| {
        let s = st.borrow();
        let Some(path) = s.note.as_ref().map(|o| o.path.clone()) else {
            return;
        };
        let raw = s.t().read(phone.as_ref(), &path);
        drop(s);
        win.set_n_lock_button(w("nl_opening").into());
        win.set_n_lock_busy(true);
        win.set_n_lock_problem(SharedString::new());
        let weak = win.as_weak();
        let password = password.to_string();
        std::thread::spawn(move || {
            let key = notelock::key_for(&raw, &password).ok();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    KEY.with(|k| *k.borrow_mut() = key);
                    win.invoke_file_in("unlocked:".into());
                }
            });
        });
    });
    on!(win, st, phone, on_lk_done, |one, two| {
        let mut s = st.borrow_mut();
        if let Some(p) = notes::lock::password_problem(&one, &two) {
            win.set_lk_problem(p.into());
            return;
        }
        win.set_dialog(0);
        win.set_lk_one(SharedString::new());
        win.set_lk_two(SharedString::new());
        let what = std::mem::take(&mut s.pass_for);
        say(&win, Some(w("nl_locking")));
        let weak = win.as_weak();
        let password = one.to_string();
        std::thread::spawn(move || {
            let key = notelock::new_key(&password);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak.upgrade() {
                    KEY.with(|k| *k.borrow_mut() = Some(key));
                    win.invoke_file_in(format!("keyed:{what}").into());
                }
            });
        });
    });
    on!(win, st, phone, on_v_back, || {
        let mut s = st.borrow_mut();
        versions_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_tapped, |i| {
        let mut s = st.borrow_mut();
        open_version(
            &win,
            &mut s,
            phone.as_ref(),
            usize::try_from(i).unwrap_or(usize::MAX),
        );
    });
    on!(win, st, phone, on_o_back, || {
        win.set_screen(4);
    });
    on!(win, st, phone, on_o_put_back_tapped, || {
        let mut s = st.borrow_mut();
        put_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sh_place, |i| {
        let mut s = st.borrow_mut();
        if let Some((_, sheet)) = s.sharing.as_mut() {
            if let Some(p) = sheet
                .place_rows()
                .get(usize::try_from(i).unwrap_or(usize::MAX))
            {
                sheet.set_place(p.place);
            }
        }
        show_share(&win, &s);
    });
    on!(win, st, phone, on_sh_right, |i, r| {
        let mut s = st.borrow_mut();
        if let Some((_, sheet)) = s.sharing.as_mut() {
            sheet.set_right(usize::try_from(i).unwrap_or(usize::MAX), r);
        }
        show_share(&win, &s);
    });
    on!(win, st, phone, on_sh_finished, || {
        let mut s = st.borrow_mut();
        let Some((keys, sheet)) = s.sharing.take() else {
            return;
        };
        let (share, place) = sheet.result();
        let place = match place {
            plenty_ui::share::Place::Device => notes::shares::Place::Device,
            plenty_ui::share::Place::Account => notes::shares::Place::Account,
            plenty_ui::share::Place::Family => notes::shares::Place::Family,
        };
        for k in keys.split('\n') {
            s.t().set_share(phone.as_ref(), k, &share, place);
        }
        s.selected.clear();
        match win.get_screen() {
            3 => show(&win, &mut s, phone.as_ref()),
            _ => screens::show_main(&win, &mut s, phone.as_ref()),
        }
    });
}

thread_local! {
    /// A key made away from the screen (it's slow), handed back.
    static KEY: RefCell<Option<notelock::NoteKey>> = const { RefCell::new(None) };
}

/// Work handed back for the note: a key made, Plenty Connect's old versions.
pub(crate) fn handed_back(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) -> bool {
    if versions_in(win, st, phone, tag) {
        return true;
    }
    let Some(path) = st.note.as_ref().map(|o| o.path.clone()) else {
        return tag == "unlocked:" || tag.starts_with("keyed:");
    };
    if tag == "unlocked:" {
        win.set_n_lock_busy(false);
        win.set_n_lock_button(w("nl_unlock").into());
        let key = KEY.with(|k| k.borrow_mut().take());
        let r = match key {
            Some(k) => st.t().unlock_with(phone, &path, k),
            None => Err(w("nl_wrong")),
        };
        match r {
            Ok(text) => {
                if let Some(n) = st.note.as_mut() {
                    n.locked = false;
                    n.saved.clone_from(&text);
                }
                win.set_n_text(text.into());
                win.set_n_dirty(false);
                show(win, st, phone);
            }
            Err(e) => win.set_n_lock_problem(e.into()),
        }
        return true;
    }
    if let Some(what) = tag.strip_prefix("keyed:") {
        let Some(key) = KEY.with(|k| k.borrow_mut().take()) else {
            return true;
        };
        save_now(win, st, phone);
        let r = if what == "change_password" {
            st.t()
                .change_with(phone, &path, key)
                .map(|_| w("nl_changed"))
        } else {
            st.t()
                .lock_with(phone, &path, key)
                .map(|_| w("nl_locked_done"))
        };
        match r {
            Ok(words) => {
                if let Some(n) = st.note.as_mut() {
                    n.sealed = true;
                }
                say(win, Some(words));
                show(win, st, phone);
            }
            Err(e) => say(win, Some(e)),
        }
        return true;
    }
    false
}

use crate::kept;
