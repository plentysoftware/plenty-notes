//! Plenty Notes' app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (widgets, the
//! tile, background work, files handed in) all use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, [`fake`] in tests).
//! - [`keep`]: what's kept beside the notes folder (`files/plenty-notes/notes-app.json`), and the takeover of 0.20.4
//!   into it (its settings files and own files read once, never changed).
//! - [`session`]: the running app: the notes folder in use (inside the app, or picked while it can still be
//!   written), the changes people make with everything that follows them, locked notes opened and closing by
//!   themselves, old versions, templates, folders.
//! - [`connect`]: one round with Plenty Connect (0.20.4's `NotesSync`): what's shared with the person comes down,
//!   their own notes, shared folders and templates go up with their photos and files.
//! - [`devices`]: Sync with another device and through a folder (Plenty Core's runner, 0.20.4's records).
//! - [`data`]: Your data (Choose what to export and import, Bring in notes, Transfer between devices), Backups, the
//!   settings file, What's stored.
//! - [`pages`]: Notes' Settings pages (Notes folder, Templates, Permissions, Privacy) and the main page's parts.
//! - [`widgets`]: the three widgets, the Quick Settings tile and the icon's two shortcuts.
//! - [`print`]: a note as a PDF (Export › PDF, Print).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod connect;
pub mod data;
pub mod devices;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod print;
pub mod session;
pub mod widgets;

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
pub const VERSION: &str = "0.22.1";

/// A word: Notes' own (the engine's words), else Plenty Core's.
pub fn w(key: &str) -> String {
    if notes::words::has(key) {
        notes::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    notes::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` or `key#other`).
pub fn count(key: &str, n: i64) -> String {
    notes::words::count(key, n)
}

/// Whether a word is there (Notes' own or Plenty Core's), for the tests that check every word asked for.
pub fn has_word(key: &str) -> bool {
    notes::words::has(key) || notes::words::has(&format!("{key}#one")) || plenty_ui::words::has(key)
}

/// Today's date, time and weekday on the phone, as a template fills them in (`{{date}}`, `{{time}}`,
/// `{{weekday}}`): the date as Format writes it (`date_format`, Plenty Core's), the time in 12 or 24 hours.
pub fn when(now_ms: i64, zone: &str, date_format: &str, h24: bool) -> (String, String, String) {
    let tz = jiff::tz::TimeZone::get(zone).unwrap_or(jiff::tz::TimeZone::UTC);
    let z = jiff::Timestamp::from_millisecond(now_ms)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(tz);
    let d = z.date();
    let date = plenty_ui::settings::show_date(
        date_format,
        (i32::from(d.year()), d.month() as u32, d.day() as u32),
    );
    let (h, m) = (z.hour(), z.minute());
    let time = if h24 {
        format!("{h:02}:{m:02}")
    } else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        format!("{h12}:{m:02} {}", if h < 12 { "am" } else { "pm" })
    };
    let weekday = match d.weekday() {
        jiff::civil::Weekday::Monday => "Monday",
        jiff::civil::Weekday::Tuesday => "Tuesday",
        jiff::civil::Weekday::Wednesday => "Wednesday",
        jiff::civil::Weekday::Thursday => "Thursday",
        jiff::civil::Weekday::Friday => "Friday",
        jiff::civil::Weekday::Saturday => "Saturday",
        jiff::civil::Weekday::Sunday => "Sunday",
    };
    (date, time, weekday.to_string())
}

/// When a note changed, as a card says it: "9:40 am" today, "Yesterday", the weekday within a week, else the date.
pub fn when_changed(at: i64, now_ms: i64, zone: &str, date_format: &str, h24: bool) -> String {
    let tz = jiff::tz::TimeZone::get(zone).unwrap_or(jiff::tz::TimeZone::UTC);
    let at_z = jiff::Timestamp::from_millisecond(at)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone());
    let now_z = jiff::Timestamp::from_millisecond(now_ms)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(tz);
    let days = (now_z.date() - at_z.date()).get_days();
    let (d, t, wd) = when(at, zone, date_format, h24);
    match days {
        0 => t,
        1 => w("plenty_core_yesterday"),
        2..=6 => wd,
        _ => d,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn templates_and_cards_say_when() {
        // 15 December 2026, 9:05 am in Brisbane
        let at = 1_797_289_500_000;
        let (d, t, wd) = super::when(at, "Australia/Brisbane", "dd/MM/yyyy", false);
        assert_eq!(
            (d.as_str(), t.as_str(), wd.as_str()),
            ("15/12/2026", "9:05 am", "Tuesday")
        );
        assert_eq!(
            super::when(at, "Australia/Brisbane", "dd/MM/yyyy", true).1,
            "09:05"
        );
        let day = 86_400_000;
        assert_eq!(
            super::when_changed(at, at + 60_000, "Australia/Brisbane", "dd/MM/yyyy", false),
            "9:05 am"
        );
        assert_eq!(
            super::when_changed(at - 3 * day, at, "Australia/Brisbane", "dd/MM/yyyy", false),
            "Saturday"
        );
        assert_eq!(
            super::when_changed(at - 30 * day, at, "Australia/Brisbane", "dd/MM/yyyy", false),
            "15/11/2026"
        );
    }
}
