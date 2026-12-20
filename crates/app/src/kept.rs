//! The session, once for the whole process: the screens, the widgets, the tile, files handed in and the background
//! jobs all share one behind a lock, so a change in one is never lost to another. A hook that changes something
//! asks the open screen (if any) to show it again.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use notes_logic::connect::{self, Server};
use notes_logic::phone::Phone;
use notes_logic::session::Session;
use plenty_sync::Client;
use serde_json::Value;

static KEPT: OnceLock<Arc<Mutex<Session>>> = OnceLock::new();

/// The process's session, opened (and taken over from 0.20.4) the first time.
pub fn kept(phone: &dyn Phone) -> Arc<Mutex<Session>> {
    KEPT.get_or_init(|| Arc::new(Mutex::new(Session::open(phone))))
        .clone()
}

/// Locks it (a lock poisoned by a crash elsewhere is still used: what's in it is whole).
pub fn lock(k: &Mutex<Session>) -> MutexGuard<'_, Session> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// The open screen's way of showing what a hook changed (set by `run`).
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Something changed away from the screen: show it again, if the app is open.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Some(f) = h.borrow().as_ref() {
                f();
            }
        });
    });
}

/// plenty-sync's client as a round's server.
pub struct ClientServer<'a>(pub &'a Client);

impl Server for ClientServer<'_> {
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        self.0
            .call(method, path, body)
            .map_err(|e| format!("{}: {}", e.code, e.message))
    }
    fn upload(&self, bytes: &[u8], mime: &str) -> Result<String, String> {
        let v = self
            .0
            .upload("/api/v1/files", bytes, mime)
            .map_err(|e| e.message)?;
        Ok(v.get("hash")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_default())
    }
    fn download(&self, hash: &str) -> Result<Vec<u8>, String> {
        self.0
            .download(&format!("/api/v1/files/{hash}"))
            .map_err(|e| e.message)
    }
    fn device(&self) -> Option<String> {
        self.0.device_id()
    }
    fn person(&self) -> Option<String> {
        self.0.person_id()
    }
    fn name_of(&self, person: &str) -> String {
        self.0
            .people()
            .into_iter()
            .find(|(id, _)| id == person)
            .map(|(_, n)| n)
            .unwrap_or_default()
    }
    fn hello(&self) -> Option<Value> {
        self.0.hello().ok()
    }
}

/// Notes' settings as the settings copy on Plenty Connect sees them.
struct SettingsCopy(Arc<Mutex<Session>>);

impl plenty_sync::settings_copy::SettingsFile for SettingsCopy {
    fn settings_json(&self) -> Value {
        notes_logic::data::settings_json(&lock(&self.0).kept)
    }
    fn take_copy(&self, settings: &Value) {
        let mut s = lock(&self.0);
        notes_logic::data::take_settings(&mut s.kept, settings);
    }
}

/// One whole sync with Plenty Connect: the round, the settings copy, then the widgets. The problem in words, if
/// any.
pub fn sync(phone: &dyn Phone, client: &Client, k: &Arc<Mutex<Session>>) -> Option<String> {
    if !client.is_joined() {
        return None;
    }
    let result = {
        let mut s = lock(k);
        // your own notes back after a reinstall or on a new phone, before anything is sent (0.20.4's restore step)
        let needed = client.restore_needed(&connect::Restore::default());
        if let Some(prefix) = client.prefix().filter(|_| needed) {
            let r = connect::Restore::new(&mut s, phone, &prefix);
            match client.restore(&r) {
                Ok(got) if got.restored > 0 || got.failed > 0 => phone.log(&format!(
                    "restore: {} back, {} not",
                    got.restored, got.failed
                )),
                Ok(_) => {}
                Err(e) => phone.log(&format!("restore: stopped ({})", e.message)),
            }
            r.apply(&mut s, phone, &ClientServer(client));
        }
        connect::round(&mut s, phone, &ClientServer(client))
    };
    if result.is_ok() && lock(k).kept.1.send_settings {
        let copy = SettingsCopy(k.clone());
        let _ = client.settings_copy(&copy);
    }
    let mut s = lock(k);
    let problem = result.unwrap_or_else(Some);
    s.kept.1.sync_problem.clone_from(&problem);
    s.save_kept(phone);
    drop(s);
    phone.widgets_changed();
    problem
}
