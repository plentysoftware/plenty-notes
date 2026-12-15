//! What Notes' logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell
//! (`files::DocTree` for a picked folder, `screen::off_count`, `screen::secure_while`, `widget`, `background`); in
//! tests, [`crate::fake`] answers and remembers what was asked. Everything has a harmless default.

use std::path::PathBuf;

use plenty_store::tree::Tree;

/// The phone, as Notes' logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String {
        "UTC".into()
    }
    /// The app's own folder (Android's `filesDir`'s parent: `files/`, `shared_prefs/`).
    fn app_dir(&self) -> PathBuf;
    /// A folder the person picked, by its address, as a tree (None when it can't be reached).
    fn picked(&self, _address: &str) -> Option<Box<dyn Tree + '_>> {
        None
    }
    /// Whether this app may still write to a picked folder (its kept permission, the folder there).
    fn can_write(&self, _address: &str) -> bool {
        false
    }
    /// How many times the screen has turned off (only goes up).
    fn screen_offs(&self) -> i32 {
        0
    }
    /// Keeps the screen out of screenshots while a locked note shows, whatever the setting.
    fn keep_out_of_screenshots(&self, _on: bool) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// Runs a background job soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job in `secs` seconds.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every `minutes` (0: stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self, _list: &[plenty_shell::shortcut::Shortcut]) {}
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync (soon after a change, and every so often).
    pub const SYNC: &str = "sync";
    /// Sync with another device and through a folder.
    pub const OTHER: &str = "other_sync";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Drawing the widgets again.
    pub const WIDGETS: &str = "widgets";
}
