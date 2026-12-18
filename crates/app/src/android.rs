//! On Android: the app's start, the shell's hooks (the three widgets, background jobs, the family door) and the
//! phone's side of [`notes_logic::phone::Phone`] and [`crate::AppPhone`], all through Plenty Core's shell: a
//! picked notes folder as `files::DocTree`, the screen turning off (`screen::off_count`), a locked note kept out of
//! screenshots (`screen::secure_while`), printing (`print`), files handed in (`inbound`).

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use notes_logic::phone::{jobs, Phone};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_store::tree::Tree;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::kept;
use crate::{NotesWindow, Picked};

/// The most read from one file picked or handed in (a photo or file in a note is 50 MB at most; a backup with
/// photos can be bigger).
const MAX_FILE: u64 = 500 * 1024 * 1024;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made (`plenty-connect-notes`), the same install and phone group as 0.20.4, so a joined phone stays joined
/// (Plenty Core's takeover reads 0.20.4's join details once).
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                let left = plenty_store::takeover::read_left(dir, &["plenty_connect"]);
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(notes_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: notes_logic::APP.into(),
                version: notes_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as Notes' screens and hooks ask of it.
struct Android<'a>(&'a ShellPhone);
use Android as Hook;

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        now()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn app_dir(&self) -> PathBuf {
        self.0
            .files()
            .and_then(|f| f.parent().map(PathBuf::from))
            .unwrap_or_default()
    }
    fn picked(&self, address: &str) -> Option<Box<dyn Tree + '_>> {
        Some(Box::new(plenty_shell::files::DocTree::new(self.0, address)))
    }
    fn can_write(&self, address: &str) -> bool {
        plenty_shell::files::DocTree::new(self.0, address).can_write()
    }
    fn screen_offs(&self) -> i32 {
        plenty_shell::screen::off_count(self.0)
    }
    fn keep_out_of_screenshots(&self, on: bool) {
        let _ = plenty_shell::screen::secure_while(self.0, on);
    }
    fn widgets_changed(&self) {
        // drawn by a background job, never here: drawing asks the widget hook, which reads what's kept
        let _ = plenty_shell::background::schedule(
            self.0,
            jobs::WIDGETS,
            plenty_shell::background::When::Once(0),
            false,
        );
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &format!("{job}_every"),
                plenty_shell::background::When::Every(minutes.max(15)),
                job == jobs::SYNC,
            );
        }
    }
    fn set_shortcuts(&self, list: &[plenty_shell::shortcut::Shortcut]) {
        let _ = plenty_shell::shortcut::set(self.0, list);
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    bytes: &[u8],
    name: &str,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    plenty_backup::schedule::run(
        bytes,
        "notes",
        name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// A picked file, read with the limit.
fn read_picked(p: &ShellPhone, address: &str) -> Option<Picked> {
    let bytes = plenty_shell::files::read(p, address).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    let name = plenty_shell::files::display_name(p, address)
        .unwrap_or_else(|| plenty_shell::inbound::name_from_address(address));
    let mime = notes::files::mime(&name).to_string();
    Some(Picked { bytes, mime, name })
}

fn write_shared(p: &ShellPhone, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = plenty_shell::files::shared_file(p, name)
        .ok_or_else(|| notes_logic::w("plenty_move_failed"))?;
    std::fs::write(&path, bytes).map_err(|_| notes_logic::w("plenty_move_failed"))?;
    Ok(path)
}

impl crate::AppPhone for Android<'static> {
    fn genuine(&self) -> Option<bool> {
        match plenty_privacy::genuine::verdict(&plenty_shell::signer::digests(self.0)) {
            plenty_privacy::genuine::Genuine::Yes => Some(true),
            plenty_privacy::genuine::Genuine::NotOurs => Some(false),
            plenty_privacy::genuine::Genuine::Unknown => None,
        }
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn first_day(&self, country: Option<&str>) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, country)
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Notes", text);
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            paths.push((write_shared(self.0, name, bytes)?, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &private_copies(self.0, paths), "Plenty Notes")
    }
    fn open_file(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
        let path = write_shared(self.0, name, bytes)?;
        plenty_shell::files::open_file(self.0, &path, mime).map_err(|_| notes_logic::w("nf_no_app"))
    }
    fn print_pdf(&self, title: &str, pdf: &[u8]) -> Result<(), String> {
        if !plenty_shell::print::available(self.0) {
            return Err(notes_logic::w("nx_no_print"));
        }
        let path = write_shared(self.0, &notes::export::out_name(title, "pdf"), pdf)?;
        plenty_shell::print::print(self.0, &path, title)
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn pick_files(&self, mime: &str, many: bool, then: crate::GotFiles) {
        let p = self.0;
        let mime_image = mime.starts_with("image/");
        // photos only through Android's photo picker (Plenty Core 0.32.0), never the file picker, whose Recents shows
        // people's own file names; the photo picker gives one photo at a time
        let pick = if mime_image {
            plenty_shell::files::Pick::Image
        } else if many {
            plenty_shell::files::Pick::OpenMany(mime.into())
        } else {
            plenty_shell::files::Pick::Open(mime.into())
        };
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            let addresses = if many && !mime_image {
                plenty_shell::files::many(got.as_deref())
            } else {
                got.into_iter().collect()
            };
            then(addresses.iter().filter_map(|a| read_picked(p, a)).collect());
        });
    }
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Photo, move |got| {
            let bytes = got.as_deref().and_then(|path| {
                let b = std::fs::read(path).ok();
                let _ = std::fs::remove_file(path);
                b
            });
            then(bytes.filter(|b| !b.is_empty() && b.len() as u64 <= MAX_FILE));
        });
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        if permission == "camera" {
            let _ = plenty_shell::permission::ask(self.0, &[plenty_shell::permission::CAMERA]);
        }
    }
    fn camera_allowed(&self) -> bool {
        plenty_shell::permission::has(self.0, plenty_shell::permission::CAMERA)
    }
    fn add_widget(&self, class: &str) -> bool {
        plenty_shell::widget::can_pin(self.0) && plenty_shell::widget::request_pin(self.0, class)
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn handed(&self) -> Vec<Picked> {
        plenty_shell::inbound::handed(self.0)
            .into_iter()
            .filter_map(|h| {
                let bytes = plenty_shell::inbound::read_handed(self.0, &h, MAX_FILE).ok()?;
                Some(Picked {
                    bytes,
                    mime: h.mime,
                    name: h.name,
                })
            })
            .collect()
    }
    fn handed_text(&self) -> Option<String> {
        plenty_shell::widget::opened_text(self.0)
    }
    fn handed_subject(&self) -> Option<String> {
        plenty_shell::widget::opened_subject(self.0)
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_into(
        &self,
        tree: &str,
        bytes: &[u8],
        name: &str,
        local: &str,
        keep: usize,
    ) -> Result<(), String> {
        backup_into(self.0, tree, bytes, name, local, keep)
    }
    fn folder_label(&self, tree: &str) -> Option<String> {
        plenty_shell::files::display_name(self.0, tree)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        plenty_shell::family::joined_here(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(&keep, notes_logic::APP, &name, &wifi, &text, &ask, &now),
                None => pair_show(
                    &keep,
                    notes_logic::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn stop_folder(&self) {
        if let Some(keep) = sync_keep(self.0) {
            let tree = keep.status().folder;
            let folder = tree
                .as_deref()
                .map(|t| plenty_shell::files::TreeFolder::new(self.0, t));
            plenty_sync::phone::runner::stop_folder(
                &keep,
                notes_logic::APP,
                folder
                    .as_ref()
                    .map(|f| f as &dyn plenty_sync::phone::folder::Folder),
            );
        }
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
    fn widget_set(&self, _widget: i32) {
        let _ = plenty_shell::widget::refresh_all(self.0);
        // back to the home screen with the new widget, as 0.20.4's picker closed
        plenty_shell::widget::done_setting_up(self.0);
    }
}

/// Other ways to sync's place (0.20.4's `<no-backup>/plenty_sync`), made once, 0.20.4's status taken over.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with your other devices and the folder, here and now.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return plenty_sync::phone::runner::Ran::default();
    };
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let name = plenty_shell::phone::device_name(p);
    let joined = client(p).is_some_and(|c| c.is_joined());
    let ran = notes_logic::devices::run(
        &phone, &k, &keep, &wifi, &open, &password, &name, joined, listen_ms, manual,
    );
    if ran.changed > 0 {
        kept::refresh_ui();
    }
    ran
}

fn backup_if_due(p: &ShellPhone, k: &Arc<std::sync::Mutex<notes_logic::session::Session>>) {
    let phone = Hook(p);
    let joined = client(p).is_some_and(|c| c.is_joined());
    let due = notes_logic::data::due(&kept::lock(k).kept, joined, now());
    if due {
        let _ = crate::back_up(
            &phone,
            client(p),
            &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
            k,
        );
    }
}

/// Notes' background jobs: a sync (Plenty Connect, then your other devices and the folder), a backup when one is
/// due, and drawing the widgets.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // offline mode, the proxy and What this app sent hold for a job run without the app open too
    crate::sent_dir(p.files());
    let _ = crate::apply_outside(&kept::lock(&kept::kept(&Hook(p))).kept.1.shared);
    let phone = Hook(p);
    let k = kept::kept(&phone);
    if job == jobs::WIDGETS {
        let _ = plenty_shell::widget::refresh_all(p);
        return true;
    }
    if job.starts_with(jobs::SYNC) {
        if let Some(c) = client(p).filter(|c| c.is_joined()) {
            kept::sync(&phone, &c, &k);
        }
        if sync_keep(p).is_some_and(|keep| keep.is_set_up(now())) {
            other_sync_here(p, plenty_sync::phone::runner::QUICK_MS, false);
        }
        backup_if_due(p, &k);
        let _ = plenty_shell::widget::refresh_all(p);
        kept::refresh_ui();
    } else if job.starts_with(jobs::BACKUP) {
        backup_if_due(p, &k);
    } else if job == notes_logic::devices::JOB {
        other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        if let Some(keep) = sync_keep(p) {
            let minutes = kept::lock(&k).kept.1.sync_minutes;
            notes_logic::devices::schedule(&phone, &keep, minutes);
        }
        kept::refresh_ui();
    }
    true
}

/// The three widgets, told apart by their class (0.20.4's names).
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    use notes_logic::widgets as wg;
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let class = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    let s = kept::lock(&k);
    let style = s.kept.1.shared.choices.widget_style;
    let titles_only = s.kept.1.lock.on;
    if class.ends_with("NewNoteWidget") {
        return Some(wg::new_widget(style));
    }
    if class.ends_with("PinnedWidget") {
        let pinned: Vec<notes::store::Note> = s
            .kept
            .0
            .settings
            .pinned
            .clone()
            .iter()
            .filter_map(|path| s.note(&phone, path))
            .collect();
        return Some(wg::pinned_widget(style, &pinned, titles_only));
    }
    let picked = s.kept.0.widgets.get(&widget).cloned();
    let note = picked.as_deref().and_then(|path| s.note(&phone, path));
    Some(wg::note_widget(
        &s.kept,
        style,
        widget,
        note.as_ref(),
        titles_only,
    ))
}

/// Notes' family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join or
/// leave.
struct NotesDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for NotesDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let k = kept::kept(&Hook(self.0));
        let s = kept::lock(&k);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: s.kept.1.last_sync,
            problem: s.kept.1.sync_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, resync: bool) {
        if resync {
            let phone = Hook(self.0);
            let k = kept::kept(&phone);
            let mut s = kept::lock(&k);
            s.kept.1.since = 0;
            s.kept.1.pushed.clear();
            s.save_kept(&phone);
        }
        Hook(self.0).run_job(jobs::SYNC, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        Hook(self.0).run_job(jobs::SYNC, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let phone = Hook(self.0);
        let k = kept::kept(&phone);
        let mut s = kept::lock(&k);
        notes_logic::connect::left(&mut s, &phone);
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        sync_keep(self.0)
            .map(|k| plenty_sync::phone::runner::pairings(&k, now()))
            .unwrap_or_default()
    }
    fn unpair(&self, id: &str) -> bool {
        sync_keep(self.0)
            .and_then(|k| k.remove_pair(id, true, now()))
            .is_some()
    }
    fn interval(&self, minutes: i32) {
        let phone = Hook(self.0);
        let k = kept::kept(&phone);
        let mut s = kept::lock(&k);
        s.kept.1.sync_minutes = i64::from(minutes);
        s.save_kept(&phone);
        Hook(self.0).every(jobs::SYNC, i64::from(minutes));
    }
}

/// Where the screen's intent asks the app to open (`crate::open_at`'s places, a join link, Settings, files handed
/// in), or None.
fn opened_place(phone: &ShellPhone) -> Option<String> {
    plenty_shell::widget::opened_at(phone, &[])
        .or_else(|| {
            plenty_shell::widget::opened_link(phone, "plentyconnect")
                .map(|l| format!("{}{l}", crate::JOIN_PLACE))
        })
        .or_else(|| {
            (plenty_shell::widget::opened_action(phone).as_deref()
                == Some(plenty_shell::widget::SETTINGS_ACTION))
            .then(|| crate::SETTINGS_PLACE.to_string())
        })
        .or_else(|| {
            let any = !plenty_shell::inbound::handed(phone).is_empty()
                || plenty_shell::widget::opened_text(phone).is_some();
            any.then(|| crate::HANDED_PLACE.to_string())
        })
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(NotesDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    crate::sent_dir(phone.files());
    // open locked notes close when the screen turns off
    let _ = plenty_shell::screen::listen_off(phone);
    let opened = opened_place(phone);
    if let Ok(w) = NotesWindow::new() {
        crate::run(&w, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

/// Notes shows no notifications (handover §9): nothing comes back from one.
fn notification_hook(_action: &str, _note: i32, _p: &ShellPhone) {}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
}

/// Share privately and plain file names (Privacy and security, both on to start): each file goes out as a copy with
/// the location and hidden details taken out, named plainly ("photo-1.jpg"). A file that can't be cleaned goes as it
/// is. With both off, the files go as they are.
fn private_copies(
    p: &ShellPhone,
    files: Vec<(std::path::PathBuf, String)>,
) -> Vec<(std::path::PathBuf, String)> {
    let (strip, plain) = crate::share_switches();
    if !strip && !plain {
        return files;
    }
    files
        .into_iter()
        .enumerate()
        .map(|(i, (path, mime))| {
            let original = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let n = u32::try_from(i + 1).unwrap_or(1);
            let name = plenty_privacy::names::shared_name(plain, &original, n);
            let Some(to) = plenty_shell::files::shared_file(p, &name) else {
                return (path, mime);
            };
            let done = if to == path {
                // already the shared copy: cleaned where it is
                !strip
                    || std::fs::read(&path)
                        .ok()
                        .and_then(|b| plenty_privacy::strip::strip_bytes(&b, &original).ok())
                        .is_some_and(|(clean, _)| std::fs::write(&path, clean).is_ok())
            } else if strip {
                plenty_privacy::strip::strip_file(&path, &to, &original).is_ok()
            } else {
                std::fs::copy(&path, &to).is_ok()
            };
            if done {
                (to, mime)
            } else {
                (path, mime)
            }
        })
        .collect()
}
