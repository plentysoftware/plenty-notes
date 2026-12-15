//! Plenty Notes' app logic, with no screens: what the Slint app (`crates/app`, part 2 of the rewrite) and the
//! shell's hooks (widgets, the tile, files handed in) all use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, [`fake`] in tests).
//! - [`keep`]: what's kept beside the notes folder (`files/plenty-notes/notes-app.json`), and the takeover of 0.20.4
//!   into it (its settings files and own files read once, never changed).
//! - [`session`]: the running app: the notes folder in use (inside the app, or picked while it can still be
//!   written), the changes people make with everything that follows them, locked notes opened and closing by
//!   themselves.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod keep;
pub mod phone;
pub mod session;

pub mod fake;

/// The app colour (handover §3).
pub const BAR: u32 = 0x3D1F5C;
/// The accent.
pub const ACCENT: u32 = 0xF2B705;
/// The app's name in backups and the Keystore key (`notes`).
pub const APP: &str = "notes";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.notes";
/// The version.
pub const VERSION: &str = "0.21.0";
