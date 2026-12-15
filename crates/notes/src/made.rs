//! When each note was made (`files/notes_made.json`, 0.20.4's `NoteTimes`): a file only knows when it last changed,
//! so the first time a note is seen or written is kept here by its path, and goes with it when it's renamed. Only
//! notes that are here are kept. The file is one JSON object, path → milliseconds.
//!
//! ```
//! use notes::made::MadeDates;
//! let mut m = MadeDates::from_json(r#"{"a.md": 5}"#);
//! assert!(m.learn(&[("a.md".into(), 9), ("b.md".into(), 7)]));
//! assert_eq!((m.get("a.md"), m.get("b.md")), (Some(5), Some(7)));
//! ```

use std::collections::BTreeMap;

/// The file's name in the app's files.
pub const FILE: &str = "notes_made.json";

/// Made dates by path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MadeDates(BTreeMap<String, i64>);

impl MadeDates {
    /// Read from the file's text (anything unreadable is empty, as 0.20.4).
    pub fn from_json(text: &str) -> MadeDates {
        let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        MadeDates(
            v.as_object()
                .map(|o| {
                    o.iter()
                        .map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default(),
        )
    }

    /// The file's text.
    pub fn to_json(&self) -> String {
        serde_json::Value::Object(
            self.0
                .iter()
                .map(|(k, v)| (k.clone(), serde_json::Value::from(*v)))
                .collect(),
        )
        .to_string()
    }

    /// When a note was made, if known.
    pub fn get(&self, path: &str) -> Option<i64> {
        self.0.get(path).copied()
    }

    /// The notes seen in the list, each `(path, last changed)`: new ones get when they last changed, gone ones are
    /// forgotten. Whether anything changed (then save it).
    pub fn learn(&mut self, seen: &[(String, i64)]) -> bool {
        let mut changed = false;
        for (p, t) in seen {
            if !self.0.contains_key(p) {
                self.0.insert(p.clone(), *t);
                changed = true;
            }
        }
        let before = self.0.len();
        self.0.retain(|k, _| seen.iter().any(|(p, _)| p == k));
        changed || self.0.len() != before
    }

    /// A note written here: made now, unless known. Whether it changed.
    pub fn made(&mut self, path: &str, now: i64) -> bool {
        if self.0.contains_key(path) {
            return false;
        }
        self.0.insert(path.into(), now);
        true
    }

    /// A note renamed or moved: its date goes with it.
    pub fn moved(&mut self, from: &str, to: &str) {
        if let Some(t) = self.0.remove(from) {
            self.0.insert(to.into(), t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn made_dates_follow_notes() {
        let mut m = MadeDates::from_json("not json");
        assert_eq!(m, MadeDates::default());
        assert!(m.made("a.md", 3));
        assert!(!m.made("a.md", 4));
        m.moved("a.md", "b.md");
        assert_eq!(m.get("b.md"), Some(3));
        assert!(m.learn(&[]));
        assert_eq!(m.get("b.md"), None);
        m.made("x.md", 1);
        assert_eq!(MadeDates::from_json(&m.to_json()), m);
        assert!(!m.learn(&[("x.md".into(), 9)]));
    }
}
