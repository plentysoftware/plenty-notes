//! Plenty Notes' engine: the rules and data, with no screens and no phone calls. It keeps 0.20.4's facts exactly:
//! notes are plain Markdown files in a folder (any [`plenty_store::tree::Tree`]), their titles are their file names,
//! photos and files sit in `.attachments` next to them, the bin is `.trash`, templates are `.templates`; the locked
//! note line (Plenty Core's `notelock`), old versions, made dates, sharing, Plenty Connect's and Sync with another
//! device's record shapes and ids, the .zip layout, the settings keys and the words.
//!
//! ```
//! use notes::names::file_name;
//! use notes::text::tags;
//! assert_eq!(file_name("Trip: Bali"), "Trip  Bali.md");
//! assert_eq!(tags("pack #travel"), ["travel"]);
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use flate2 as _;

pub mod backup;
pub mod bin;
pub mod data;
pub mod export;
pub mod files;
pub mod history;
pub mod lock;
pub mod made;
pub mod names;
pub mod phonesync;
pub mod settings;
pub mod shares;
pub mod store;
pub mod sync;
pub mod takeover;
pub mod templates;
pub mod text;
pub mod views;
pub mod words;

/// The engine's sources, so a test can check every word they ask for is there.
#[cfg(test)]
pub(crate) const SOURCES: &[&str] = &[
    include_str!("bin.rs"),
    include_str!("data.rs"),
    include_str!("files.rs"),
    include_str!("history.rs"),
    include_str!("lock.rs"),
    include_str!("names.rs"),
    include_str!("phonesync.rs"),
    include_str!("shares.rs"),
    include_str!("store.rs"),
    include_str!("sync.rs"),
    include_str!("templates.rs"),
    include_str!("text.rs"),
    include_str!("views.rs"),
    include_str!("export.rs"),
    include_str!("settings.rs"),
];
