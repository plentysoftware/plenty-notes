//! Plenty Notes in Rust (design handover 1.1.0): the screens wired to Notes' logic (`notes-logic`), the engine
//! (`notes`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`). The session is shared with the
//! shell's hooks (`kept`); the phone is reached only through [`AppPhone`].
//!
//! - this file: the phone, what's on screen, Settings, the dialogs, Plenty Connect, App lock and the start;
//! - [`screens`]: Notes (selecting, Sort by and Show as), Folders, Tags;
//! - [`note`]: a note (writing, the formatting row, formatted, find, the ⋮ menu, photos and files, Start from,
//!   locked, view only, a file from another app), Old versions and one old version, Export and Print;
//! - [`files`]: Your data's files (Choose what to export and import, Bring in notes, Transfer between devices),
//!   Backups, the Notes folder and Templates pages;
//! - [`othersync`]: Sync with another device and through a folder.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use notes::views::Chip as NoteChip;
use notes_logic::phone::{jobs, Phone};
use notes_logic::session::Session;
use notes_logic::{fill, pages, w, ACCENT, BAR};
use plenty_ui::region::Region;
use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to Notes' lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(NotesWindow, app_icon);
plenty_ui::colour_glue!(NotesWindow, 6);
plenty_ui::lock_glue!(NotesWindow);

#[cfg(target_os = "android")]
mod android;
mod files;
pub mod kept;
mod note;
mod othersync;
mod screens;

/// Notes' own icons (`ui/icons`): the tabs, a template, the folder, old versions.
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "tab-notes" => Some(include_bytes!("../ui/icons/tab-notes.svg")),
        "tab-folders" => Some(include_bytes!("../ui/icons/tab-folders.svg")),
        "tab-tags" => Some(include_bytes!("../ui/icons/tab-tags.svg")),
        "template" => Some(include_bytes!("../ui/icons/template.svg")),
        "old-versions" => Some(include_bytes!("../ui/icons/old-versions.svg")),
        "new-folder" => Some(include_bytes!("../ui/icons/new-folder.svg")),
        _ => None,
    }
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A file picked or handed in: its bytes, its name and its type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    /// What's in it.
    pub bytes: Vec<u8>,
    /// Its name ("statement.csv"), or "".
    pub name: String,
    /// Its type, or "".
    pub mime: String,
}

/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;
/// Files picked, or none.
pub type GotFiles = Box<dyn FnOnce(Vec<Picked>) + Send>;

/// What the screens need from the phone besides what Notes' logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Is this app genuine? (About): Some(true) signed with the Plenty app key, Some(false) not, None unknown.
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// Opens a link (the privacy policy, feedback, Help, a link in a note).
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`app`, `accessibility`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// The first day of the week from the phone's calendar.
    fn first_day(&self, _country: Option<&str>) -> Option<i32> {
        None
    }
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// Whether the phone shows the 24-hour clock (None: not known).
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// Android's version, for feedback.
    fn android(&self) -> String {
        String::new()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Opens a file with another app (a photo or file in a note).
    fn open_file(&self, _name: &str, _mime: &str, _bytes: &[u8]) -> Result<(), String> {
        Err(w("nf_no_app"))
    }
    /// Prints a PDF through Android's print service.
    fn print_pdf(&self, _title: &str, _pdf: &[u8]) -> Result<(), String> {
        Err(w("nx_no_print"))
    }
    /// Saves a file where the person picks; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Opens files the person picks, of this type (several when `many`).
    fn pick_files(&self, _mime: &str, _many: bool, then: GotFiles) {
        then(Vec::new());
    }
    /// A photo from the phone's camera app (Take a photo): its bytes.
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// Android's fingerprint prompt for App lock: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`camera`).
    fn ask(&self, _permission: &str) {}
    /// Whether the camera is allowed.
    fn camera_allowed(&self) -> bool {
        false
    }
    /// Asks the home screen to place a widget (its class); false when it can't.
    fn add_widget(&self, _class: &str) -> bool {
        false
    }
    /// Asks to add the Quick Settings tile; false when it can't.
    fn add_tile(&self) -> bool {
        false
    }
    /// Android handed the open app a new intent (a shortcut, a share) since this was last asked: where it asks to
    /// open (or None for a plain open). None when nothing new came.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// Files another app handed in with the opening (shared or opened with), read with the limit.
    fn handed(&self) -> Vec<Picked> {
        Vec::new()
    }
    /// Text another app shared.
    fn handed_text(&self) -> Option<String> {
        None
    }
    /// The subject another app gave with what it shared (a shared note's title, as 0.20.4).
    fn handed_subject(&self) -> Option<String> {
        None
    }
    /// The backup password is set.
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Sets (or with None clears) the backup password.
    fn set_backup_password(&self, _password: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// A backup into a picked folder: the newest `keep` stay.
    fn backup_into(
        &self,
        _tree: &str,
        _bytes: &[u8],
        _name: &str,
        _local: &str,
        _keep: usize,
    ) -> Result<(), String> {
        Err(w("plenty_backups_nowhere"))
    }
    /// A picked folder's name as its provider gives it.
    fn folder_label(&self, _tree: &str) -> Option<String> {
        None
    }
    /// This phone's Wi-Fi address and the app's package, for sending over the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// This phone's name ("Pixel 9a").
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// Another Plenty app on this phone that's joined: its package and what it says.
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        None
    }
    /// A join link for Notes from another joined Plenty app on this phone.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Other ways to sync's place; None on a computer.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with your other devices and the folder, away from the screen.
    fn other_sync(
        &self,
        _listen_ms: i64,
        _manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        then(plenty_sync::phone::runner::Ran::default());
    }
    /// Pairs with another device.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        then(Err(plenty_sync::phone::runner::PairProblem::NoWifi));
    }
    /// Pairings in Notes' sister apps on this phone that this one hasn't got.
    fn pair_offers(
        &self,
        _mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The other Plenty apps here that use the pairing `id`.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Stops syncing through the folder.
    fn stop_folder(&self) {}
    /// Another app's name on the screen, from its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
    /// Sets the widget a note was picked for (the widget's setup finished).
    fn widget_set(&self, _widget: i32) {}
}

/// Shows a QR code to scan (pairing), with Done to close it.
fn show_code(win: &NotesWindow, title: &str, link: &str, hint: &str) {
    win.set_so_title(title.into());
    let qr = plenty_ui::qr::rgba(link, 6);
    win.set_so_has_code(qr.is_some());
    if let Some((wd, ht, px)) = qr {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(w("plenty_sync_pair_title").into());
    win.set_so_line(hint.into());
    win.set_so_another(w("plenty_done").into());
    win.set_so_done(w("cancel").into());
    win.set_dialog(13);
}

/// A note open on screen.
#[derive(Debug, Clone, Default)]
pub(crate) struct Open {
    /// Where it is ("" for a file from another app, not in the notes).
    pub(crate) path: String,
    /// The title as it was when opened (a change renames the file).
    pub(crate) title: String,
    /// The text as last saved.
    pub(crate) saved: String,
    /// A template being changed.
    pub(crate) template: bool,
    /// New: Start from shows until something is typed.
    pub(crate) new: bool,
    /// View only (someone else's).
    pub(crate) view_only: bool,
    /// Locked with a password, and not open now.
    pub(crate) locked: bool,
    /// Locked with a password (open or not).
    pub(crate) sealed: bool,
    /// A file from another app: its name (Add to my notes).
    pub(crate) outside: Option<String>,
    /// The folder a new note goes in.
    pub(crate) folder: String,
    /// Find's matches (byte offsets) and the one picked.
    pub(crate) found: Vec<(usize, usize)>,
    pub(crate) at: usize,
    /// The photos and files shown as tiles, by name.
    pub(crate) tiles: Vec<String>,
    /// Where Back goes (0 the tabs, 1 Settings › Templates).
    pub(crate) back: i32,
}

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    /// Is this app genuine? (About), asked once at the start.
    genuine: Option<bool>,
    pub(crate) k: Arc<Mutex<Session>>,
    pub(crate) nav: Nav,
    /// Notes' search, its chip and the chips shown.
    pub(crate) query: String,
    pub(crate) chip: NoteChip,
    pub(crate) chips: Vec<NoteChip>,
    /// Notes' cards as shown (pinned, then the rest) by path, and what's selected.
    pub(crate) shown_pinned: Vec<String>,
    pub(crate) shown_rest: Vec<String>,
    pub(crate) selected: Vec<String>,
    /// Folders' and Tags' rows as shown.
    pub(crate) folder_rows: Vec<String>,
    pub(crate) tag_rows: Vec<String>,
    /// The bin's names Undo brings back.
    pub(crate) undo: Option<Vec<String>>,
    pub(crate) note: Option<Open>,
    /// Old versions as shown, and the one open.
    pub(crate) versions: Vec<notes::history::Version>,
    pub(crate) version: Option<usize>,
    /// A choice dialog open for something of Notes': what, and its values.
    pub(crate) choosing: Option<(String, Vec<String>)>,
    /// What the confirm dialog does.
    pub(crate) confirming: Option<String>,
    /// What the text dialog is for.
    pub(crate) text_for: String,
    /// What the menu is for, and its items' values.
    pub(crate) menu_for: String,
    pub(crate) menu_values: Vec<String>,
    /// The share sheet open: what it's for (a note's path, or a folder's key) and its choices.
    pub(crate) sharing: Option<(String, plenty_ui::share::Sheet)>,
    /// The parts dialog: export or import, each part's on, and a file waiting to come in.
    pub(crate) parts_for: String,
    pub(crate) parts: Vec<bool>,
    pub(crate) waiting: Option<Picked>,
    /// A widget whose note is being picked.
    pub(crate) widget_setup: Option<i32>,
    pub(crate) country: String,
    pub(crate) ss_back: i32,
    pub(crate) join_link: Option<plenty_sync::link::JoinLink>,
    pub(crate) pass_for: String,
    pub(crate) sync_now: SyncNow,
    pub(crate) welcome: Option<(String, plenty_sync::family::Status)>,
    pub(crate) first_day: std::cell::Cell<Option<i32>>,
}

impl Ui {
    pub(crate) fn t(&self) -> std::sync::MutexGuard<'_, Session> {
        kept::lock(&self.k)
    }

    pub(crate) fn region(&self, phone: &dyn AppPhone) -> Region {
        let r = Region::new(
            self.t().kept.1.shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        );
        let day = if r.follows_phone() {
            phone.first_day(None)
        } else {
            phone.first_day(Some(r.country()))
        };
        let r = r.with_phone_first_day(day);
        self.first_day.set(Some(r.defaults().first_day));
        r
    }

    /// Today's date, time and weekday, as a template fills them in.
    pub(crate) fn when(&self, phone: &dyn AppPhone) -> (String, String, String) {
        let r = self.region(phone);
        notes_logic::when(
            phone.now(),
            &phone.zone(),
            &r.date_format(),
            r.use_24_hour(),
        )
    }

    /// When something changed, as a card says it.
    pub(crate) fn changed_words(&self, phone: &dyn AppPhone, at: i64) -> String {
        let r = self.region(phone);
        notes_logic::when_changed(
            at,
            phone.now(),
            &phone.zone(),
            &r.date_format(),
            r.use_24_hour(),
        )
    }

    pub(crate) fn joined(phone: &dyn AppPhone) -> bool {
        phone.client().is_some_and(|c| c.is_joined())
    }

    fn ctx(&self) -> Ctx {
        let size = notes_logic::data::size_words(self.t().versions_size());
        let k = self.t();
        Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: today(),
            licence: "GPL-3.0-only".into(),
            credits: pages::credits(),
            internet: true,
            your_data: pages::your_data(&size),
            lock: (k.kept.1.lock.on, k.kept.1.lock.after_ms),
            online: pages::online(),
            phone_first_day: self.first_day.get(),
            privacy: privacy_now(self.genuine),
        }
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The phone's time zone name, noted at start (`run`): jiff's own "system" zone is UTC on Android.
static ZONE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn today() -> (i32, u32, u32) {
    let tz = ZONE
        .get()
        .and_then(|z| jiff::tz::TimeZone::get(z).ok())
        .unwrap_or_else(jiff::tz::TimeZone::system);
    let d = jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(tz).date())
        .unwrap_or_default();
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

/// A message at the foot (no Undo).
pub(crate) fn say(win: &NotesWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_can_undo(false);
        win.set_message(t.into());
    }
}

/// A message with Undo: the bin's names it brings back.
pub(crate) fn say_undo(win: &NotesWindow, st: &mut Ui, text: &str, names: Vec<String>) {
    st.undo = Some(names);
    win.set_can_undo(true);
    win.set_message(text.into());
}

/// Opens a menu of (words, value, red) for `what`.
pub(crate) fn menu(win: &NotesWindow, st: &mut Ui, what: &str, items: Vec<(String, String, bool)>) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, _, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v, _)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu(1);
}

/// One row of a grouped menu: (group, first in its group, words, line, ticked, red, value).
pub(crate) type GroupRow = (String, bool, String, String, bool, bool, String);

/// Opens the grouped menu (the note's ⋮, Sort by and Show as) for `what`.
pub(crate) fn grouped(win: &NotesWindow, st: &mut Ui, what: &str, rows: Vec<GroupRow>) {
    let m: Vec<GroupedItem> = rows
        .iter()
        .map(|(g, first, t, line, ticked, danger, _)| GroupedItem {
            group: g.clone().into(),
            first: *first,
            title: t.clone().into(),
            line: line.clone().into(),
            ticked: *ticked,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = rows.into_iter().map(|r| r.6).collect();
    win.set_grouped_items(ModelRc::new(VecModel::from(m)));
    win.set_menu(2);
}

/// A choice dialog of (value, words) for `what`, with `now` chosen.
pub(crate) fn choose(
    win: &NotesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &NotesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_danger(danger);
    win.set_dialog(5);
}

/// A line of words asked for in a Plenty dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &NotesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    label: &str,
    now: &str,
    main: &str,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(body.into());
    win.set_text_label(label.into());
    win.set_text_hint(SharedString::new());
    win.set_text_text(now.into());
    win.set_text_problem(SharedString::new());
    win.set_text_main(main.into());
    win.set_text_cancel(w("cancel").into());
    win.set_dialog(22);
}

/// A picture as Slint shows it.
pub(crate) fn picture_image(bytes: &[u8], max_side: u32) -> Option<slint::Image> {
    let p = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side,
            upright: true,
        },
    )
    .ok()?;
    let rgba = p.to_rgba();
    let buf =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, p.width, p.height);
    Some(slint::Image::from_rgba8(buf))
}

// ---------------------------------------------------------------- Settings

fn allowed(phone: &dyn AppPhone) -> pages::Allowed {
    pages::Allowed {
        camera: phone.camera_allowed(),
    }
}

/// The pages Notes fills, or None for Plenty Core to build.
fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    if let Some(p) = pages::page(id, allowed(phone)) {
        return Some(p);
    }
    if let Some(p) = othersync::page(st, phone, id) {
        return Some(p);
    }
    if let Some(p) = files::page(st, phone, id) {
        return Some(p);
    }
    let s = st.t();
    match id {
        ids::PRIVACY => Some(pages::privacy(&s.kept, &pages::online())),
        ids::BACKUPS => Some(notes_logic::data::backups_page(
            &s.kept,
            phone.has_backup_password(),
            joined,
            phone.now(),
        )),
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: None,
                    note: None,
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: s.kept.1.last_sync,
                    now: phone.now(),
                    last_problem: s.kept.1.sync_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: s.kept.1.sync_minutes,
                    kinds: pages::kinds(&s.kept),
                    stays_here: Vec::new(),
                    welcome_back: welcome,
                },
            ))
        }
        _ => None,
    }
}

pub(crate) fn show_settings(win: &NotesWindow, st: &Ui, phone: &dyn AppPhone) {
    let _ = st.region(phone);
    let cx = st.ctx();
    let (page, ic) = {
        let s = st.t().kept.1.shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                w("app_home_name")
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

fn show_bin(win: &NotesWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let r = st.region(phone);
    let offset = jiff::tz::TimeZone::get(&phone.zone())
        .unwrap_or(jiff::tz::TimeZone::UTC)
        .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
        .seconds()
        / 60;
    let s = st.t();
    let items: Vec<BinItem> = s
        .bin(phone)
        .iter()
        .map(|(name, at)| {
            let (title, folder) = notes::bin::row(name);
            BinItem {
                title: if folder.is_empty() {
                    title
                } else {
                    format!("{title} · {folder}")
                }
                .into(),
                line: plenty_ui::bin::line(
                    *at,
                    now,
                    i64::from(offset),
                    &r.date_format(),
                    r.use_24_hour(),
                )
                .into(),
            }
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(s.kept.1.shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

fn apply_look(win: &NotesWindow, st: &Ui) {
    let s = st.t();
    let c = &s.kept.1.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    win.set_long_messages(c.long_messages);
    win.set_tab_labels(c.tab_labels == 0);
}

/// A Settings value: What this app sends, Plenty Connect's or Backups' choices, Notes' own, or a shared one.
fn set_value(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    if let Some(kind) = row.and_then(Row::sends_kind) {
        let mut s = st.t();
        let on = matches!(v, Value::Bool(true));
        if kind == "settings" {
            s.kept.1.send_settings = on;
        } else {
            s.kept.1.send_notes = on;
            if on {
                s.kept.1.since = 0;
            }
        }
        s.save_kept(phone);
        phone.run_job(jobs::SYNC, true);
        return;
    }
    {
        let mut s = st.t();
        let mut done = true;
        match (key, v) {
            ("sync_minutes", Value::Int(m)) => {
                s.kept.1.sync_minutes = *m;
                phone.every(jobs::SYNC, *m);
            }
            ("unlock_timeout_duration_ms", Value::Int(ms)) => s.kept.1.lock.after_ms = (*ms).max(0),
            _ => done = notes_logic::data::set_backup(&mut s.kept, key, v),
        }
        if done {
            if key == "every" {
                phone.every(
                    jobs::BACKUP,
                    if matches!(v, Value::Text(t) if t == "OFF") {
                        0
                    } else {
                        360
                    },
                );
            }
            s.save_kept(phone);
            return;
        }
    }
    if key == "plenty_backup_password" {
        if matches!(v, Value::Bool(true)) {
            st.pass_for = "backup_password".into();
            ask_password(
                win,
                &w("plenty_backup_password"),
                &w("plenty_backup_password_info"),
                &w("ok"),
            );
        } else {
            let _ = phone.set_backup_password(None);
        }
        return;
    }
    let mine = {
        let mut s = st.t();
        let m = pages::set(&mut s.kept, key, v);
        if m {
            s.save_kept(phone);
        }
        m
    };
    if mine {
        return;
    }
    let changed = {
        let mut s = st.t();
        let c = s.kept.1.shared.set(key, v);
        if c && key == "plenty_secure_screen" {
            s.kept.1.shared.screenshots_asked = true;
        }
        if c {
            s.save_kept(phone);
        }
        c
    };
    if changed {
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.t().kept.1.shared.hide_screens);
        }
        if key == "plenty_offline"
            || key == "plenty_proxy"
            || key.starts_with("plenty_share")
            || key == "plenty_plain_names"
        {
            let problem = apply_outside(&st.t().kept.1.shared);
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
    }
}

thread_local! {
    /// Files handed back from a picker, for `file_in`.
    static FILE_IN: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
}

/// Hands files back to the screen's thread, then `file_in(tag)` takes them.
pub(crate) fn hand_in(win: &slint::Weak<NotesWindow>, tag: &str, got: Vec<Picked>) {
    let w3 = win.clone();
    let tag = tag.to_string();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(win) = w3.upgrade() {
            FILE_IN.with(|f| *f.borrow_mut() = got);
            win.invoke_file_in(tag.into());
        }
    });
}

/// The files handed back for `file_in`.
pub(crate) fn taken_in() -> Vec<Picked> {
    FILE_IN.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

pub(crate) fn ask_password(win: &NotesWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

/// The local time for a backup's name.
pub(crate) fn local_now(phone: &dyn Phone) -> jiff::civil::DateTime {
    let tz = jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC);
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz).datetime())
        .unwrap_or_default()
}

/// Writes a backup into a folder: (folder, bytes, name, local time, how many to keep).
pub type BackupInto<'a> = dyn Fn(&str, &[u8], &str, &str, usize) -> Result<(), String> + 'a;

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

/// Back up now (and the scheduled one): to the folder, and a copy on Plenty Connect when that's on (48 MB at most,
/// or any size where the server says `backup-any-size`; a bigger one stays in the folder only).
pub fn back_up(
    phone: &dyn Phone,
    client: Option<Arc<plenty_sync::Client>>,
    into: &BackupInto<'_>,
    k: &Arc<Mutex<Session>>,
) -> Result<(), String> {
    let local = local_now(phone);
    let (made, folder, keep, to_connect) = {
        let s = kept::lock(k);
        (
            notes_logic::data::backup(&s, phone, local),
            s.kept.0.backup_folder.clone(),
            notes_logic::data::keep(&s.kept),
            s.kept.0.settings.to_connect,
        )
    };
    let (name, bytes) = made?;
    let client = client.filter(|c| c.is_joined());
    if folder.is_none() && !(to_connect && client.is_some()) {
        return Err(w("nb_nowhere"));
    }
    let stamp = format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        local.year(),
        local.month(),
        local.day(),
        local.hour(),
        local.minute()
    );
    let mut result = Ok(());
    if let Some(tree) = &folder {
        result = into(tree, &bytes, &name, &stamp, keep);
    }
    if let (true, Some(c)) = (to_connect, client) {
        let any_size = c
            .hello()
            .ok()
            .and_then(|h| h.get("features").cloned())
            .and_then(|f| f.as_array().cloned())
            .is_some_and(|f| f.iter().any(|x| x.as_str() == Some("backup-any-size")));
        if !any_size && bytes.len() > notes_logic::data::CONNECT_MAX {
            if folder.is_none() {
                result = Err(w("nb_too_big_for_server"));
            }
        } else if let Err(e) = c.upload(
            &format!("/api/v1/backups?app=notes&name={name}"),
            &bytes,
            "application/zip",
        ) {
            if result.is_ok() && folder.is_none() {
                result = Err(e.message);
            }
        }
    }
    let mut s = kept::lock(k);
    notes_logic::data::noted(&mut s.kept, &result, phone.now());
    s.save_kept(phone);
    result
}

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &NotesWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// A join link scanned or pasted: the join screen, with the household's name fetched away from the screen.
fn start_join(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(link) = plenty_sync::link::JoinLink::parse(text.trim()) else {
        say(win, Some(w("plenty_connect_bad_link")));
        return;
    };
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

/// Joins with the link, then the first sync runs.
fn join(
    win: &NotesWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let state = match result {
                    Ok(house) => {
                        win.invoke_synced();
                        plenty_ui::join::State::Joined { house }
                    }
                    Err(e) => plenty_ui::join::State::Failed(e),
                };
                if first_open {
                    win.set_screen(7);
                }
                show_join(&win, &shown_link, None, &state);
            }
        });
    });
}

// ---------------------------------------------------------------- start

macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
    static AFTER_CAMERA: AfterCamera = const { RefCell::new(None) };
}

/// A step that needs the camera.
pub(crate) type CameraStep = Box<dyn FnOnce(&dyn AppPhone)>;
type AfterCamera = RefCell<Option<CameraStep>>;

/// Runs `go` with the camera: now when it's allowed; otherwise Android asks first (with its reason), and `go` runs
/// when the person comes back having allowed it.
pub(crate) fn with_camera(phone: &dyn AppPhone, go: CameraStep) {
    if phone.camera_allowed() {
        go(phone);
        return;
    }
    AFTER_CAMERA.with(|a| *a.borrow_mut() = Some(go));
    phone.ask("camera");
}

/// Back in front: the camera step that waited for Android's answer, when the camera was allowed.
fn camera_answered(phone: &dyn AppPhone) {
    let Some(go) = AFTER_CAMERA.with(|a| a.borrow_mut().take()) else {
        return;
    };
    if phone.camera_allowed() {
        go(phone);
    }
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Some(f) = l.borrow().as_ref() {
            f(back);
        }
    });
}

/// Where Android's app-settings button opens the app.
pub const SETTINGS_PLACE: &str = "settings";
/// Where a `plentyconnect://join` link opens the app: this, then the link.
pub const JOIN_PLACE: &str = "join_link:";
/// Where files shared or opened from another app open it.
pub const HANDED_PLACE: &str = "handed";

/// Where the app was asked to open: `new` (the widget, the tile, the shortcut), `search` (the shortcut), a note
/// (`note:<path>`, a widget), a widget's setup, files handed in, `settings`.
fn open_at(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    use notes_logic::widgets::{NEW, NOTE, SEARCH};
    if let Some(id) = plenty_shell::widget::setting_up(place) {
        screens::pick_for_widget(win, st, phone, id);
        return;
    }
    if let Some(path) = place.strip_prefix(NOTE) {
        if st.t().exists(phone, path) {
            note::open(win, st, phone, path, 0);
        }
        return;
    }
    match place {
        NEW => {
            screens::go_tab(win, st, phone, 0);
            note::new_note(win, st, phone, "", None);
        }
        SEARCH => {
            screens::go_tab(win, st, phone, 0);
            win.set_main_search(SharedString::new());
            // once the Notes screen is drawn, the cursor goes into its search box (the keyboard comes up)
            let weak = win.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(300), move || {
                if let Some(win) = weak.upgrade() {
                    win.set_main_search_focus(win.get_main_search_focus() + 1);
                }
            });
        }
        HANDED_PLACE => note::handed(win, st, phone),
        SETTINGS_PLACE => {
            st.nav = Nav::default();
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        _ => {}
    }
}

/// Runs the app in `win`, opened at `opened_at`.
pub fn run(win: &NotesWindow, phone: Rc<dyn AppPhone>, opened_at: Option<String>) {
    phone.log("start");
    let _ = ZONE.set(phone.zone());
    let k = kept::kept(phone.as_ref());
    let st = Rc::new(RefCell::new(Ui {
        genuine: phone.genuine(),
        k: k.clone(),
        nav: Nav::default(),
        query: String::new(),
        chip: NoteChip::All,
        chips: Vec::new(),
        shown_pinned: Vec::new(),
        shown_rest: Vec::new(),
        selected: Vec::new(),
        folder_rows: Vec::new(),
        tag_rows: Vec::new(),
        undo: None,
        note: None,
        versions: Vec::new(),
        version: None,
        choosing: None,
        confirming: None,
        text_for: String::new(),
        menu_for: String::new(),
        menu_values: Vec::new(),
        sharing: None,
        parts_for: String::new(),
        parts: Vec::new(),
        waiting: None,
        widget_setup: None,
        country: phone.country(),
        ss_back: 0,
        join_link: None,
        pass_for: String::new(),
        sync_now: SyncNow::Idle,
        welcome: None,
        first_day: std::cell::Cell::new(None),
    }));
    // offline mode, the proxy, What this app sent and the sharing switches, from the start
    let _ = apply_outside(&st.borrow().t().kept.1.shared);
    {
        let mut s = kept::lock(&k);
        s.tidy(phone.as_ref());
        let _ = s.bin(phone.as_ref());
    }
    phone.widgets_changed();
    phone.set_shortcuts(&notes_logic::widgets::shortcuts());
    let first = !kept::lock(&k).kept.1.welcomed;
    {
        let s = st.borrow();
        apply_look(win, &s);
        if Ui::joined(phone.as_ref()) {
            phone.every(jobs::SYNC, s.t().kept.1.sync_minutes);
            phone.run_job(jobs::SYNC, true);
        }
        if s.t().kept.1.backup_every != "OFF" {
            phone.every(jobs::BACKUP, 360);
        }
    }
    words(win);
    phone.watch_screenshots();
    if st.borrow().t().kept.1.shared.hide_screens {
        phone.secure_screen(true);
    }
    welcome_words(win);
    if first {
        let here = phone.joined_here().filter(|_| !Ui::joined(phone.as_ref()));
        if let Some((pkg, status)) = here {
            let jh = plenty_ui::first_open::JoinedHere {
                app: phone
                    .app_label(&pkg)
                    .unwrap_or_else(|| "Plenty Connect".into()),
                house: status.house.clone().unwrap_or_default(),
                person: status.person.clone(),
            };
            let syncs = vec![w("ns_sync_notes"), w("nt_syncs_settings")];
            let uc = plenty_ui::first_open::use_connect(&jh, &w("app_home_name"), &syncs);
            win.set_fo_title(uc.title.into());
            win.set_fo_body(uc.body.into());
            win.set_fo_tagline(SharedString::new());
            win.set_fo_main(uc.main.into());
            win.set_fo_second(uc.second.into());
            win.set_fo_card_title(uc.card_title.into());
            win.set_fo_card_lines(strings(uc.card_lines));
            st.borrow_mut().welcome = Some((pkg, status));
            win.set_screen(8);
        } else {
            win.set_screen(2);
        }
    } else {
        let mut s = st.borrow_mut();
        screens::go_tab(win, &mut s, phone.as_ref(), 0);
    }
    wire(win, &st, &phone);
    othersync::set_screen(win, &st, &phone);
    othersync::schedule(phone.as_ref(), st.borrow().t().kept.1.sync_minutes);
    handle_opened(
        win,
        &mut st.borrow_mut(),
        phone.as_ref(),
        opened_at.as_deref(),
        first,
    );
    let lock = st.borrow().t().kept.1.lock.clone();
    if lock.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

/// First open's one screen (handover §5.10).
fn welcome_words(win: &NotesWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_launcher_name"), &w("nt_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(SharedString::new());
    win.set_fo_main(fo.main.into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

/// First open is done: the starter templates, then Notes.
pub(crate) fn welcomed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    {
        let mut s = st.t();
        s.kept.1.welcomed = true;
        let _ = s.start_templates(phone);
        s.save_kept(phone);
    }
    screens::go_tab(win, st, phone, 0);
}

/// What the app was opened with: a join link or a place (`open_at`).
fn handle_opened(
    win: &NotesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    opened_at: Option<&str>,
    first: bool,
) {
    if let Some(link) = opened_at.and_then(|p| p.strip_prefix(JOIN_PLACE)) {
        start_join(win, st, phone, link);
    } else if !first {
        if let Some(place) = opened_at {
            open_at(win, st, phone, place);
        }
    }
}

/// Back in front with something new from Android (a shortcut or a share while Notes was open): handled as at
/// start.
fn opened_again(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let first = !s.t().kept.1.welcomed;
    handle_opened(win, &mut s, phone.as_ref(), opened.as_deref(), first);
}

fn words(win: &NotesWindow) {
    win.set_w_settings(w("notes_settings").into());
    win.set_w_more(w("nt_more_options").into());
    win.set_w_back(w("plenty_core_back").into());
    win.set_w_close(w("plenty_core_close").into());
    win.set_w_use(w("plenty_sync_offer_use").into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_delete(w("notes_delete").into());
    win.set_w_pin(w("notes_pin").into());
    win.set_w_unpin(w("notes_unpin").into());
    win.set_w_move(w("notes_move").into());
    win.set_w_sort(w("nt_sort").into());
    win.set_w_stop_selecting(w("nt_stop_selecting").into());
    win.set_w_find(w("ne_find").into());
    win.set_w_show_formatted(w("notes_preview").into());
    win.set_w_edit(w("notes_edit").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(
        fill(
            "plenty_core_screenshots_blocked_body",
            &[&w("app_launcher_name")],
        )
        .into(),
    );
    win.set_ss_question(
        fill(
            "plenty_core_screenshots_allow_title",
            &[&w("app_launcher_name")],
        )
        .into(),
    );
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
    let icon = |name: &str| {
        app_icon(name)
            .or_else(|| plenty_ui::icons::svg(name))
            .and_then(|b| slint::Image::load_from_svg_data(b).ok())
            .unwrap_or_default()
    };
    let tabs: Vec<Tab> = [
        ("nt_tab_notes", "tab-notes"),
        ("nt_tab_folders", "tab-folders"),
        ("nt_tab_tags", "tab-tags"),
    ]
    .iter()
    .map(|(k, i)| Tab {
        label: w(k).into(),
        icon: icon(i),
        action: false,
    })
    .collect();
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
    screens::words(win);
    note::words(win);
}

/// Shows whatever's on screen again (after a hook, a sync, coming back).
pub(crate) fn refresh(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 => screens::show_main(win, st, phone),
        1 => show_settings(win, st, phone),
        3 => note::outside_changed(win, st, phone),
        5 => show_bin(win, st, phone),
        _ => {}
    }
}

fn wire(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    screens::wire(win, st, phone);
    note::wire(win, st, phone);
    files::wire(win, st, phone);
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        kept::on_hooked(Box::new(move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st2.try_borrow_mut() else {
                return;
            };
            if s.sync_now == SyncNow::Syncing {
                let problem = s.t().kept.1.sync_problem.clone();
                s.sync_now = match problem {
                    Some(p) => SyncNow::Failed(p),
                    None => SyncNow::Synced,
                };
            }
            if win.get_dialog() == 0 && win.get_menu() == 0 {
                refresh(&win, &mut s, phone2.as_ref());
            }
        }));
    }
}

/// Send once: words in a QR code; too big, over the Wi-Fi; else Android's share sheet.
pub(crate) fn send_once(win: &NotesWindow, phone: &dyn AppPhone, title: &str, text: &str) {
    let nearby = phone.nearby();
    let body = text.to_string();
    let t2 = title.to_string();
    let plan = plenty_ui::send_once::plan(title, text, move || {
        let (host, package) = nearby?;
        let (offer, sender) =
            plenty_backup::lan::send(&host, &package, &t2, body.into_bytes()).ok()?;
        std::thread::spawn(move || {
            let _ = sender.join();
        });
        Some(offer.link())
    });
    win.set_so_title(plan.title.into());
    win.set_so_has_code(plan.qr.is_some());
    if let Some((wd, ht, px)) = plan.qr.as_deref().and_then(|q| plenty_ui::qr::rgba(q, 6)) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(plan.qr_label.into());
    win.set_so_line(plan.line.into());
    win.set_so_another(plan.another_way.into());
    win.set_so_done(plan.done.into());
    win.set_dialog(13);
}

fn wire_dialogs(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        if d == 13 {
            othersync::code_closed();
        }
        if d == 5 {
            let was = st.borrow_mut().confirming.take();
            othersync::cancelled(was.as_deref());
        }
        if d == 1 {
            st.borrow_mut().choosing = None;
        }
        win.set_dialog(0);
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = st.borrow_mut();
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
            return;
        };
        if !screens::menu_picked(&win, &mut s, phone.as_ref(), &what, &v)
            && !files::menu_picked(&win, &mut s, phone.as_ref(), &what, &v)
        {
            note::menu_picked(&win, &mut s, phone.as_ref(), &what, &v);
        }
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = st.borrow_mut();
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            if !othersync::chose(&win, &mut s, phone.as_ref(), &what, &v) {
                note::chose(&win, &mut s, phone.as_ref(), &what, &v);
            }
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = st.borrow_mut();
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let was = st.borrow_mut().confirming.take();
        othersync::cancelled(was.as_deref());
    });
    on!(win, st, phone, on_text_done, |text| {
        let mut s = st.borrow_mut();
        let what = std::mem::take(&mut s.text_for);
        if what == "join" {
            win.set_dialog(0);
            start_join(&win, &mut s, phone.as_ref(), &text);
            return;
        }
        // a dialog with a problem stays open, its words kept for the next try
        if !screens::text_done(&win, &mut s, phone.as_ref(), &what, &text)
            && !files::text_done(&win, &mut s, phone.as_ref(), &what, &text)
            && !note::text_done(&win, &mut s, phone.as_ref(), &what, &text)
        {
            win.set_dialog(0);
        } else if win.get_dialog() == 22 && !win.get_text_problem().is_empty() {
            s.text_for = what;
        }
    });
    on!(win, st, phone, on_text_cancelled, || {
        st.borrow_mut().text_for.clear();
    });
    on!(win, st, phone, on_so_another_way, || {
        othersync::code_closed();
        win.set_dialog(0);
    });
    on!(win, st, phone, on_so_closed, || {
        othersync::code_closed();
    });
    on!(win, st, phone, on_pw_done, |text| {
        let mut s = st.borrow_mut();
        let what = s.pass_for.clone();
        if what == "folder_pw" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            othersync::folder_password(&win, &s, phone.as_ref(), &text);
        } else if what == "backup_password" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            let r = phone.set_backup_password(Some(&text));
            say(
                &win,
                Some(r.map(|_| w("plenty_settings_saved")).unwrap_or_else(|e| e)),
            );
            show_settings(&win, &s, phone.as_ref());
        } else if let Some(kind) = what.strip_prefix("copy:") {
            win.set_dialog(0);
            files::take_copy(
                &win,
                &s,
                phone.as_ref(),
                kind,
                Some(text.to_string()).filter(|p| !p.is_empty()),
            );
        } else if what == "locked_zip" {
            win.set_dialog(0);
            files::opened_locked(&win, &mut s, phone.as_ref(), &text);
        } else {
            note::password_done(&win, &mut s, phone.as_ref(), &what, &text);
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {
        let s = st.borrow();
        if let Some(kind) = s.pass_for.strip_prefix("copy:").map(str::to_string) {
            files::take_copy(&win, &s, phone.as_ref(), &kind, None);
        }
    });
}

fn confirmed(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if othersync::confirmed(win, st, phone, what)
        || screens::confirmed(win, st, phone, what)
        || note::confirmed(win, st, phone, what)
        || files::confirmed(win, st, phone, what)
    {
        return;
    }
    match what {
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let k = st.k.clone();
            let weak = win.as_weak();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(
                            r.as_ref()
                                .map(|_| w("plenty_connect_left_keep"))
                                .unwrap_or_else(|e| e.clone())
                                .into(),
                        );
                        if r.is_ok() {
                            let _ = &k;
                            win.invoke_file_in("left:".into());
                        }
                        win.invoke_tick();
                    }
                });
            });
            phone.every(jobs::SYNC, 0);
        }
        "bin_off" => {
            let mut s = st.t();
            s.kept.1.shared.use_bin = false;
            s.save_kept(phone);
            drop(s);
            show_bin(win, st, phone);
        }
        "empty_bin" => {
            let _ = st.t().empty_bin(phone);
            show_bin(win, st, phone);
        }
        "" => {}
        other => {
            let app = st.ctx().app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn do_action(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(w("plenty_crash_copied")));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger);
        }
        Do::ResetSettings => {
            {
                let mut s = st.t();
                let keep_lock = s.kept.1.lock.clone();
                s.kept.1.shared = plenty_ui::shared::Shared::default();
                s.kept.1.lock = keep_lock;
                s.kept.0.settings.sort = notes::views::Sort::Recent;
                s.kept.0.settings.view = notes::views::View::List;
                s.save_kept(phone);
            }
            apply_look(win, st);
            phone.secure_screen(st.t().kept.1.shared.hide_screens);
            show_settings(win, st, phone);
        }
    }
}

fn settings_action(win: &NotesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, row: usize) {
    if id == plenty_ui::privacy::CLEAR_SENT {
        clear_sent();
        return;
    }
    if othersync::action(win, st, phone, id) || files::settings_action(win, st, phone, id, row) {
        return;
    }
    match id {
        "scan" | "move_scan" | "connect_scan" => {
            let w3 = win.as_weak();
            let scan_move = id == "move_scan";
            with_camera(
                phone,
                Box::new(move |phone: &dyn AppPhone| {
                    phone.scan_code(
                        &w(if scan_move {
                            "plenty_scan_receive_prompt"
                        } else {
                            "plenty_scan_join_prompt"
                        }),
                        Box::new(move |code| {
                            let Some(code) = code else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    win.invoke_file_in(
                                        format!(
                                            "{}{code}",
                                            if scan_move { "move:" } else { "join:" }
                                        )
                                        .into(),
                                    );
                                }
                            });
                        }),
                    );
                }),
            );
        }
        "paste" => ask_text(
            win,
            st,
            "join",
            &w("plenty_connect_paste"),
            "",
            &w("plenty_connect_paste"),
            "",
            &w("plenty_sync_offer_use"),
        ),
        "connect_this" => {
            if let Some((pkg, _)) = st.welcome.clone() {
                match phone.code_from(&pkg) {
                    Ok(link) => join(win, phone, link, None, false),
                    Err(e) => say(win, Some(e)),
                }
            }
        }
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(jobs::SYNC, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "widget_new" | "widget_note" | "widget_pinned" => {
            let class = match id {
                "widget_new" => notes_logic::widgets::NEW_CLASS,
                "widget_note" => notes_logic::widgets::NOTE_CLASS,
                _ => notes_logic::widgets::PINNED_CLASS,
            };
            if !phone.add_widget(class) {
                say(win, Some(w("wg_settings_note")));
            }
        }
        "add_tile" => {
            if !phone.add_tile() {
                say(win, Some(w("nt_add_tile_info")));
            }
        }
        "close_locked" => {
            st.t().close_all();
            say(win, Some(w("nl_closed_all")));
        }
        "camera" => {
            if phone.camera_allowed() {
                phone.open_system("app");
            } else {
                phone.ask("camera");
            }
        }
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lock = st.t().kept.1.lock.clone();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "bin" => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        other => {
            let app = st.ctx().app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn wire_settings(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_open_settings, || {
        let mut s = st.borrow_mut();
        s.nav = Nav::default();
        show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_settings_back, || {
        let mut s = st.borrow_mut();
        if s.nav.back() {
            show_settings(&win, &s, phone.as_ref());
        } else {
            screens::show_main(&win, &mut s, phone.as_ref());
            win.set_screen(0);
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = st.borrow_mut();
        s.nav.query = q.to_string();
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = st.borrow_mut();
        let cx = s.ctx();
        let row = {
            let sh = s.t().kept.1.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = st.borrow_mut();
        let cx = s.ctx();
        let row = {
            let sh = s.t().kept.1.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.t().kept.1.shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                // a template's row: its place in the list (the templates are the second section)
                let at = if id == "template" {
                    r as usize
                } else {
                    sec as usize
                };
                if !othersync::row_action(&win, &mut s, phone.as_ref(), &id, r as usize) {
                    settings_action(&win, &mut s, phone.as_ref(), &id, at)
                }
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): Notes' own answers
            Tapped::Move(m) => settings_action(&win, &mut s, phone.as_ref(), m.id(), sec as usize),
            // Help and About's links (Plenty Software, Help, the privacy policy)
            Tapped::Open(url) => phone.open_link(&url),
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let mut s = st2.borrow_mut();
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show_settings(&win, &s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let s = st.borrow();
        let name = s
            .t()
            .bin(phone.as_ref())
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .map(|b| b.0.clone());
        if let Some(name) = name {
            let r = s.t().bring_back(phone.as_ref(), &[name]);
            match r {
                Ok(paths) => say(&win, paths.first().map(|p| notes::bin::put_back_words(p))),
                Err(_) => say(&win, Some(w("plenty_bin_restore_failed"))),
            }
        }
        show_bin(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = st.borrow_mut();
        let n = s.t().bin(phone.as_ref()).len();
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &w("plenty_bin_empty"),
            &fill("nt_empty_bin_confirm", &[&n.to_string()]),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = st.borrow_mut();
        if on {
            let mut t = s.t();
            t.kept.1.shared.use_bin = true;
            t.save_kept(phone.as_ref());
            drop(t);
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = st.borrow();
        let parts = [notes::data::Part::Bin];
        let made = notes_logic::data::export(&s.t(), phone.as_ref(), &parts, false);
        match made {
            Ok(bytes) => files::save_then_say(
                &win,
                phone.as_ref(),
                "plenty-notes-bin.zip",
                "application/zip",
                bytes,
                &w("nx_saved"),
            ),
            Err(e) => say(&win, Some(e)),
        }
    });
    // a file or a code handed back from a picker
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = st.borrow_mut();
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("join:") {
            start_join(&win, &mut s, phone.as_ref(), code);
            return;
        }
        if tag == "left:" {
            notes_logic::connect::left(&mut s.t(), phone.as_ref());
            return;
        }
        if let Some(code) = tag.strip_prefix("move:").filter(|c| !c.is_empty()) {
            files::received_code(&win, &mut s, phone.as_ref(), code);
            return;
        }
        if files::file_in(&win, &mut s, phone.as_ref(), &tag) {
            return;
        }
        note::file_in(&win, &mut s, phone.as_ref(), &tag);
    });
}

fn wire_start(win: &NotesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = st.borrow_mut();
        welcomed(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.pick_files(
            "*/*",
            false,
            Box::new(move |got| {
                if !got.is_empty() {
                    hand_in(&w3, "first:", got);
                }
            }),
        );
    });
    on!(win, st, phone, on_fo_join, || {
        let mut s = st.borrow_mut();
        settings_action(&win, &mut s, phone.as_ref(), "scan", 0);
    });
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    on!(win, st, phone, on_uc_yes, || {
        let s = st.borrow();
        let Some((pkg, _)) = s.welcome.clone() else {
            return;
        };
        match phone.code_from(&pkg) {
            Ok(link) => {
                drop(s);
                st.borrow_mut().join_link = Some(link.clone());
                join(&win, phone.as_ref(), link, None, true);
            }
            Err(e) => {
                say(&win, Some(e));
                welcome_words(&win);
                win.set_screen(2);
            }
        }
    });
    on!(win, st, phone, on_uc_no, || {
        welcome_words(&win);
        win.set_screen(2);
    });
    on!(win, st, phone, on_join_back, || {
        let mut s = st.borrow_mut();
        let welcomed = s.t().kept.1.welcomed;
        if welcomed {
            s.nav = Nav::default();
            s.nav.open(ids::CONNECT);
            show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = st.borrow_mut();
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            let was_welcomed = s.t().kept.1.welcomed;
            if was_welcomed {
                s.nav = Nav::default();
                s.nav.open(ids::CONNECT);
                show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            } else {
                welcomed(&win, &mut s, phone.as_ref());
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    on!(win, st, phone, on_synced, || {
        let s = st.borrow();
        let m = s.t().kept.1.sync_minutes;
        phone.every(jobs::SYNC, m);
        phone.run_job(jobs::SYNC, true);
    });
    on!(win, st, phone, on_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            if win.get_menu() == 0 && win.get_dialog() == 0 {
                refresh(&win, &mut s, phone.as_ref());
            }
        }
    });
    // App lock
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || st_get.borrow().t().kept.1.lock.clone(),
            move |lock, outcome| {
                let s = st_put.borrow();
                {
                    let mut t = s.t();
                    t.kept.1.lock = lock;
                    t.save_kept(phone3.as_ref());
                }
                phone3.widgets_changed();
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lock = s.t().kept.1.lock.clone();
                    if !win.get_lock_shown() && lock.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                        return;
                    }
                    note::came_back(&win, &mut s, phone2.as_ref());
                    if win.get_dialog() == 0 && win.get_menu() == 0 {
                        refresh(&win, &mut s, phone2.as_ref());
                    }
                    drop(s);
                    camera_answered(phone2.as_ref());
                    opened_again(&win, &st_life, &phone2);
                } else {
                    // a focused box off a note (search, a dialog's) brought the keyboard back over nothing on return
                    if win.get_screen() != 3 {
                        win.invoke_release_focus();
                    }
                    note::leaving(&win, &mut s, phone2.as_ref());
                    if !win.get_lock_shown() {
                        let mut t = s.t();
                        t.kept.1.lock.left(now);
                        t.save_kept(phone2.as_ref());
                    }
                }
            }));
        });
    }
    on!(win, st, phone, on_check_screenshot, || {
        let ask = st.borrow().t().kept.1.shared.ask_about_screenshots();
        if !ask || !phone.screenshot_tried() {
            return;
        }
        st.borrow_mut().ss_back = win.get_screen();
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let s = st.borrow();
            let hide = {
                let mut t = s.t();
                t.kept.1.shared.answer_screenshots(allow);
                t.save_kept(phone.as_ref());
                t.kept.1.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
}

// ---------------------------------------------------------------- the privacy round

/// What this app sent's list, in the app's files folder (never synced or sent).
const SENT_FILE: &str = "privacy-sent.json";
static SENT_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// Share privately and plain file names, as last set (read where files are shared).
static SHARE_SWITCHES: std::sync::Mutex<(bool, bool)> = std::sync::Mutex::new((true, true));

/// Where What this app sent's list is kept: the app's files folder (from the phone, once).
pub(crate) fn sent_dir(dir: Option<std::path::PathBuf>) {
    if let Some(d) = dir {
        let _ = SENT_DIR.set(d);
    }
}

/// Offline mode and the proxy from the settings, What this app sent's recorder, and the sharing switches: at the
/// start, when they change, and before a background job. A proxy that can't be used is refused and said.
pub(crate) fn apply_outside(shared: &plenty_ui::shared::Shared) -> Option<String> {
    if let Ok(mut s) = SHARE_SWITCHES.lock() {
        *s = (shared.share_privately, shared.plain_names);
    }
    let problem = plenty_sync::outside::set(shared.offline, &shared.proxy)
        .err()
        .map(|e| e.to_string());
    plenty_sync::outside::set_recorder(SENT_DIR.get().map(|d| {
        let p = d.join(SENT_FILE);
        Box::new(move |address: &str| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
                .unwrap_or(0);
            let _ = plenty_privacy::sent::record_in(&p, address, now);
        }) as Box<dyn Fn(&str) + Send + Sync>
    }));
    problem
}

/// (Share privately, plain file names), as last set.
#[allow(dead_code)]
pub(crate) fn share_switches() -> (bool, bool) {
    SHARE_SWITCHES.lock().map(|s| *s).unwrap_or((true, true))
}

/// What this app sent's Clear this list.
fn clear_sent() {
    if let Some(d) = SENT_DIR.get() {
        let _ = std::fs::remove_file(d.join(SENT_FILE));
    }
}

/// The privacy round's pieces this app turns on (Plenty Core's docs/PRIVACY-ROUND.md), Is this app genuine? and
/// What this app sent: Notes goes online for Plenty Connect and a link's preview; it shares notes, photos and files.
fn privacy_now(genuine: Option<bool>) -> plenty_ui::privacy::Privacy {
    let sent = SENT_DIR
        .get()
        .map(|d| plenty_privacy::sent::SentLog::load(&d.join(SENT_FILE)).summary())
        .unwrap_or_default()
        .into_iter()
        .map(|x| plenty_ui::privacy::SentLine {
            host: x.host,
            times: x.times,
            last: x.last,
        })
        .collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
        .unwrap_or(0);
    let offset = jiff::Timestamp::from_millisecond(now)
        .ok()
        .and_then(|t| {
            zone_name()
                .and_then(|z| jiff::tz::TimeZone::get(&z).ok())
                .map(|tz| t.to_zoned(tz))
        })
        .map(|z| i64::from(z.offset().seconds()) * 1000)
        .unwrap_or(0);
    plenty_ui::privacy::Privacy {
        pieces: plenty_ui::privacy::Pieces {
            offline: true,
            proxy: true,
            sent: true,
            share_privately: true,
            plain_names: true,
            ..Default::default()
        },
        genuine,
        sent,
        now: (now, offset),
    }
}

#[allow(non_snake_case)]
fn zone_name() -> Option<String> {
    ZONE.get().cloned()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    /// Every word the app and its logic ask for by name is there (Notes' own, or Plenty Core's).
    #[test]
    fn every_word_asked_for_is_there() {
        let sources = [
            include_str!("lib.rs"),
            include_str!("screens.rs"),
            include_str!("note.rs"),
            include_str!("files.rs"),
            include_str!("othersync.rs"),
            include_str!("../../logic/src/connect.rs"),
            include_str!("../../logic/src/data.rs"),
            include_str!("../../logic/src/pages.rs"),
            include_str!("../../logic/src/widgets.rs"),
            include_str!("../../logic/src/session.rs"),
            include_str!("../../logic/src/devices.rs"),
        ];
        let mut missing = Vec::new();
        for s in sources {
            for call in ["w(\"", "fill(\"", "count(\""] {
                for (at, _) in s.match_indices(call) {
                    let before = s.get(..at).and_then(|b| b.chars().last());
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                        continue;
                    }
                    let part = s.get(at + call.len()..).unwrap_or("");
                    let key: String = part
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if !key.is_empty() && !notes_logic::has_word(&key) {
                        missing.push(key);
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "missing words: {missing:?}");
    }
}
