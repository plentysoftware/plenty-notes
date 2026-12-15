//! Locked notes in the app: the sealing is Plenty Core's ([`plenty_crypto::notelock`], 0.20.4's format exactly);
//! here are the notes opened a moment ago (only in memory, never written anywhere), so going from the note to its
//! formatted view or a photo in it doesn't ask again. They're forgotten 5 minutes after their last use, when the
//! screen turns off, and when the app's own lock locks.
//!
//! ```
//! use notes::lock::{OpenNotes, OPEN_FOR};
//! use plenty_crypto::notelock::key_with;
//! let mut open = OpenNotes::default();
//! open.remember("a.md", key_with("password1", &[1; 16], 100_000), 1_000);
//! assert!(open.remembered("a.md", 1_000 + OPEN_FOR).is_some());
//! assert!(open.remembered("a.md", 1_000 + 2 * OPEN_FOR + 1).is_none());
//! ```

use std::collections::HashMap;

use plenty_crypto::notelock::{self, NoteKey};

use crate::words::{fill, w};

/// How long an opened note stays open after its last use (5 minutes).
pub const OPEN_FOR: i64 = 5 * 60 * 1000;

/// The notice at the top of a locked note's file, for anyone opening it elsewhere.
pub fn notice() -> String {
    w("nl_notice")
}

/// Why a password can't lock a note, in words; None when it can.
pub fn password_problem(password: &str, again: &str) -> Option<String> {
    if password.chars().count() < notelock::MIN_LENGTH {
        return Some(fill("nl_too_short", &[&notelock::MIN_LENGTH.to_string()]));
    }
    if password != again {
        return Some(w("nl_mismatch"));
    }
    None
}

/// Notes opened a moment ago, by path.
#[derive(Debug, Default)]
pub struct OpenNotes(HashMap<String, (NoteKey, i64)>);

impl OpenNotes {
    /// A note was opened (or locked) with this key.
    pub fn remember(&mut self, path: &str, key: NoteKey, now: i64) {
        self.0.insert(path.into(), (key, now));
    }

    /// The key of a note opened in the last 5 minutes (each use starts the 5 minutes again).
    pub fn remembered(&mut self, path: &str, now: i64) -> Option<NoteKey> {
        let (key, at) = self.0.get(path)?;
        if now - at > OPEN_FOR {
            self.0.remove(path);
            return None;
        }
        let key = key.clone();
        self.0.insert(path.into(), (key.clone(), now));
        Some(key)
    }

    /// A note renamed or moved: still open at its new place.
    pub fn moved(&mut self, from: &str, to: &str) {
        if let Some(k) = self.0.remove(from) {
            self.0.insert(to.into(), k);
        }
    }

    /// Closes one note (Close it now; its password changed on another device).
    pub fn forget(&mut self, path: &str) {
        self.0.remove(path);
    }

    /// Closes every note (the screen turned off; Close open locked notes; the app's lock locked).
    pub fn forget_all(&mut self) {
        self.0.clear();
    }

    /// How many are open.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether none is open.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_crypto::notelock::key_with;

    #[test]
    fn open_notes_close_by_themselves() {
        let key = key_with("password1", &[1; 16], 100_000);
        let mut o = OpenNotes::default();
        o.remember("a.md", key.clone(), 1000);
        assert!(o.remembered("a.md", 1000 + OPEN_FOR - 1).is_some());
        o.moved("a.md", "b.md");
        assert!(o.remembered("a.md", 2000).is_none());
        assert!(o.remembered("b.md", 2000).is_some());
        assert!(o.remembered("b.md", 2000 + OPEN_FOR + 1).is_none());
        o.remember("c.md", key, 0);
        o.forget_all();
        assert!(o.is_empty());
        assert_eq!(
            password_problem("12345", "12345").unwrap(),
            "At least 6 characters"
        );
        assert_eq!(
            password_problem("123456", "123457").unwrap(),
            "The two passwords aren't the same"
        );
        assert!(password_problem("123456", "123456").is_none());
        assert!(notice().starts_with("🔒 This note is locked"));
    }
}
