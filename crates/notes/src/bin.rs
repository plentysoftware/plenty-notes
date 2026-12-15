//! The recycle bin's rules (`.trash` in the notes folder; the moving in and out is [`crate::store`]): 30 days, then
//! gone for good, and the words on its page.
//!
//! ```
//! use notes::bin::{put_back_words, DAYS};
//! assert_eq!(DAYS, 30);
//! assert_eq!(put_back_words("Pasta.md"), "Note put back");
//! assert_eq!(put_back_words("Recipes/Pasta.md"), "Note put back in Recipes");
//! ```

use crate::names::{folder_of, title_of, trashed_path};
use crate::words::{fill, w};

/// How long a note stays in the bin.
pub const DAYS: i64 = 30;

/// What's said once a note is back: "Note put back", or "Note put back in Recipes".
pub fn put_back_words(path: &str) -> String {
    let folder = folder_of(path);
    if folder.is_empty() {
        w("nt_restored")
    } else {
        fill("nt_restored_in", &[folder])
    }
}

/// A note in the bin as its row shows it: its title, and the folder it goes back to (empty at the top).
pub fn row(trashed: &str) -> (String, String) {
    let was = trashed_path(trashed);
    (title_of(&was).to_string(), folder_of(&was).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows() {
        assert_eq!(
            row("1700000000000 Work ⁄ Plan.md"),
            ("Plan".to_string(), "Work".to_string())
        );
        assert_eq!(row("5 Plan.txt"), ("Plan".to_string(), String::new()));
    }
}
