//! Where each note and folder is kept and who it's shared with (0.20.4's `plenty_note_shares`): every note is on the
//! person's account unless they say otherwise; a folder or a single note can be shared with the household or some
//! people (each can change or only view), or kept on this phone only. A folder's sharing covers everything in it,
//! folders inside included. Folders are written with a `/` on the end. Kept as `shares` (a JSON object, path →
//! share, only shared ones) and `local` (a set of paths).
//!
//! ```
//! use notes::shares::{Shares, Place};
//! let mut s = Shares::default();
//! s.set("Work/", "household", Place::Family);
//! assert_eq!(s.shared_folder_of("Work/Plans/a.md").as_deref(), Some("Work"));
//! assert_eq!(s.effective("Work/a.md"), "household");
//! s.set("Diary.md", "private", Place::Device);
//! assert!(s.is_local("Diary.md"));
//! ```

use std::collections::{BTreeMap, BTreeSet};

use plenty_model::share::Share;

use crate::names::folder_key;

/// The settings file's name (`shared_prefs/plenty_note_shares.xml`).
pub const PREFS: &str = "plenty_note_shares";
/// Not shared.
pub const PRIVATE: &str = "private";

/// Where a note or folder is kept (the share sheet's three places).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// This phone only (never sent, not backed up to the server).
    Device,
    /// On the person's account (Plenty Connect), shared with nobody.
    Account,
    /// Shared with the household or some people.
    Family,
}

/// Whether a share string shares with anyone.
pub fn is_shared(share: Option<&str>) -> bool {
    Share::parse(share).is_shared()
}

/// Every note's and folder's sharing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shares {
    shares: BTreeMap<String, String>,
    local: BTreeSet<String>,
}

fn parent_dir(path: &str) -> &str {
    path.rsplit_once('/').map(|(p, _)| p).unwrap_or("")
}

impl Shares {
    /// From the settings: `shares` (JSON text) and `local`.
    pub fn from_prefs(shares: Option<&str>, local: &[String]) -> Shares {
        let v: serde_json::Value = serde_json::from_str(shares.unwrap_or("{}")).unwrap_or_default();
        Shares {
            shares: v
                .as_object()
                .map(|o| {
                    o.iter()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                        .collect()
                })
                .unwrap_or_default(),
            local: local.iter().cloned().collect(),
        }
    }

    /// For the settings: `shares` as JSON text (only shared ones), and `local`.
    pub fn to_prefs(&self) -> (String, Vec<String>) {
        let o: serde_json::Map<String, serde_json::Value> = self
            .shares
            .iter()
            .filter(|(_, v)| v.as_str() != PRIVATE)
            .map(|(k, v)| (k.clone(), serde_json::Value::from(v.as_str())))
            .collect();
        (
            serde_json::Value::Object(o).to_string(),
            self.local.iter().cloned().collect(),
        )
    }

    /// A note's or folder's own sharing (`private` when it has none).
    pub fn share_of(&self, key: &str) -> &str {
        self.shares.get(key).map(String::as_str).unwrap_or(PRIVATE)
    }

    /// The folders (no `/` on the end) shared with someone.
    pub fn shared_folders(&self) -> Vec<String> {
        self.shares
            .iter()
            .filter(|(k, v)| k.ends_with('/') && is_shared(Some(v)))
            .map(|(k, _)| k.trim_end_matches('/').to_string())
            .collect()
    }

    /// The nearest folder around a path that's shared.
    pub fn shared_folder_of(&self, path: &str) -> Option<String> {
        let mut dir = parent_dir(path);
        while !dir.is_empty() {
            if is_shared(self.shares.get(&folder_key(dir)).map(String::as_str)) {
                return Some(dir.to_string());
            }
            dir = parent_dir(dir);
        }
        None
    }

    /// The sharing a note really has: its folder's when it's in a shared folder, otherwise its own.
    pub fn effective(&self, note_path: &str) -> String {
        match self.shared_folder_of(note_path) {
            Some(f) => self.share_of(&folder_key(&f)).to_string(),
            None => self.share_of(note_path).to_string(),
        }
    }

    /// Kept on this phone only: itself, or a folder it's in.
    pub fn is_local(&self, path: &str) -> bool {
        if self.local.is_empty() {
            return false;
        }
        if self.local.contains(path) || self.local.contains(&folder_key(path)) {
            return true;
        }
        let mut dir = parent_dir(path);
        while !dir.is_empty() {
            if self.local.contains(&folder_key(dir)) {
                return true;
            }
            dir = parent_dir(dir);
        }
        false
    }

    /// Where a note (or folder key) is kept.
    pub fn place(&self, key: &str) -> Place {
        if self.is_local(key.trim_end_matches('/')) {
            Place::Device
        } else if is_shared(Some(self.share_of(key))) {
            Place::Family
        } else {
            Place::Account
        }
    }

    /// Sets where a note or folder is kept and its sharing.
    pub fn set(&mut self, key: &str, share: &str, place: Place) {
        if place == Place::Device {
            self.local.insert(key.into());
            self.shares.remove(key);
        } else {
            self.local.remove(key);
            if is_shared(Some(share)) {
                self.shares.insert(key.into(), share.into());
            } else {
                self.shares.remove(key);
            }
        }
    }

    /// A note renamed or moved: its sharing goes with it.
    pub fn moved(&mut self, from: &str, to: &str) {
        if from == to {
            return;
        }
        if let Some(s) = self.shares.remove(from) {
            self.shares.insert(to.into(), s);
        }
        if self.local.remove(from) {
            self.local.insert(to.into());
        }
    }

    /// A folder renamed or moved: its sharing and that of everything in it goes with it.
    pub fn folder_moved(&mut self, from: &str, to: &str) {
        let (f, t) = (folder_key(from), folder_key(to));
        if f == t {
            return;
        }
        let swap = |k: &String| match k.strip_prefix(&f) {
            Some(rest) => format!("{t}{rest}"),
            None => k.clone(),
        };
        self.shares = self
            .shares
            .iter()
            .map(|(k, v)| (swap(k), v.clone()))
            .collect();
        self.local = self.local.iter().map(swap).collect();
    }

    /// Left the server: everything stays, shared with nobody (this phone only stays).
    pub fn forget_shares(&mut self) {
        self.shares.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_follows_notes_and_folders() {
        let mut s = Shares::from_prefs(
            Some(r#"{"Work/":"household","a.md":"private","b.md":"people:per_alice0001=view"}"#),
            &["Diary/".into()],
        );
        assert_eq!(s.shared_folders(), ["Work"]);
        assert!(s.is_local("Diary/Deep/x.md"));
        assert!(s.is_local("Diary"));
        assert!(!s.is_local("Work/x.md"));
        assert_eq!(s.place("Work/"), Place::Family);
        assert_eq!(s.place("Diary/"), Place::Device);
        assert_eq!(s.place("c.md"), Place::Account);
        s.folder_moved("Work", "Job");
        assert_eq!(s.effective("Job/Plans/x.md"), "household");
        s.moved("b.md", "c.md");
        assert_eq!(s.share_of("b.md"), PRIVATE);
        s.set("Job/", "private", Place::Account);
        assert!(s.shared_folders().is_empty());
        let (json, local) = s.to_prefs();
        assert!(!json.contains("private"));
        assert_eq!(
            Shares::from_prefs(Some(&json), &local).to_prefs(),
            (json, local)
        );
        s.forget_shares();
        assert!(s.is_local("Diary/x.md"));
        assert_eq!(Shares::from_prefs(Some("not json"), &[]), Shares::default());
    }
}
