//! Backups' names and which to keep (the schedule and the copy on Plenty Connect are Plenty Core's backups piece).
//! A backup is [`crate::data::EVERYTHING`] in one .zip named `plenty-notes-YYYY-MM-DD-HHmm.zip`, locked with the
//! backup password when one is set. Once a day, newest 7 kept (family answer 20; 0.20.4 kept 10).
//!
//! ```
//! use notes::backup::{file_name, is_backup};
//! let at = jiff::civil::date(2026, 12, 15).at(9, 5, 0, 0);
//! assert_eq!(file_name(at), "plenty-notes-2026-12-15-0905.zip");
//! assert!(is_backup("plenty-notes-2026-12-15-0905.zip.locked"));
//! ```

/// Each backup's name starts with this.
pub const PREFIX: &str = "plenty-notes-";
/// Backups kept in the folder (family answer 20).
pub const KEEP: usize = 7;

/// A backup's name at a local time.
pub fn file_name(at: jiff::civil::DateTime) -> String {
    format!("{PREFIX}{}.zip", at.strftime("%Y-%m-%d-%H%M"))
}

/// Whether a file in the backup folder is one of Notes' backups.
pub fn is_backup(name: &str) -> bool {
    name.starts_with(PREFIX)
}

/// The backups to delete from the folder: all but the newest `keep` (names sort by time).
pub fn to_drop(names: &[String], keep: usize) -> Vec<String> {
    let mut b: Vec<&String> = names.iter().filter(|n| is_backup(n)).collect();
    b.sort_by(|x, y| y.cmp(x));
    b.into_iter().skip(keep).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_seven_stay() {
        let names: Vec<String> = (1..=9)
            .map(|d| format!("plenty-notes-2026-12-0{d}-0900.zip"))
            .chain(["other.zip".to_string()])
            .collect();
        assert_eq!(
            to_drop(&names, KEEP),
            [
                "plenty-notes-2026-12-02-0900.zip",
                "plenty-notes-2026-12-01-0900.zip"
            ]
        );
        assert!(to_drop(&names[..3], KEEP).is_empty());
    }
}
