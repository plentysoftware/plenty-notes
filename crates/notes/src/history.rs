//! Old versions of a note (0.20.4's `NoteHistory`). Two places keep them: this phone (a copy as the note was, at most
//! every 10 minutes while writing, 50 per note, 30 days, in `files/note_history/<the note's id>/<ms>.md`, where
//! nothing else can read them) and Plenty Connect (every version it's sent, 30 days). A locked note's versions are
//! locked too, as they're its text.
//!
//! ```
//! use notes::history::{History, EVERY};
//! use plenty_store::tree::DirTree;
//! let d = tempfile::tempdir().unwrap();
//! let t = DirTree::new(d.path());
//! let h = History::new(&t);
//! h.keep("a.md", "first", 1_000, false).unwrap();
//! h.keep("a.md", "second", 1_000 + EVERY - 1, false).unwrap(); // too soon
//! assert_eq!(h.on_phone("a.md", 2_000).unwrap().len(), 1);
//! ```

use std::io;

use plenty_store::tree::{self, read_to_string, write_all, Tree};

use crate::names::id_of;
use crate::words::{fill, w};

/// The folder in the app's files.
pub const DIR: &str = "note_history";
/// At most one copy this often while writing (10 minutes).
pub const EVERY: i64 = 10 * 60 * 1000;
/// Copies kept per note.
pub const KEEP: usize = 50;
/// Days a copy is kept.
pub const DAYS: i64 = 30;

/// One old version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// When it was saved (ms).
    pub at: i64,
    /// Its text.
    pub text: String,
    /// Who changed it: None for this phone; `web` for the Plenty Connect page; another device's id.
    pub by: Option<String>,
    /// From Plenty Connect.
    pub from_server: bool,
    /// Who that was (Plenty Connect 0.20.0 and later).
    pub by_name: Option<String>,
    /// On which device.
    pub device_name: Option<String>,
}

/// Old versions on this phone, in a tree over `files/note_history`.
pub struct History<'a> {
    tree: &'a dyn Tree,
}

fn at_of(name: &str) -> Option<i64> {
    name.strip_suffix(".md").and_then(|n| n.parse().ok())
}

impl<'a> History<'a> {
    /// The versions kept in this tree.
    pub fn new(tree: &'a dyn Tree) -> History<'a> {
        History { tree }
    }

    fn copies(&self, path: &str) -> io::Result<Vec<(i64, String)>> {
        let dir = id_of(path);
        let mut v: Vec<(i64, String)> = self
            .tree
            .list(&dir)?
            .into_iter()
            .filter(|e| !e.dir && e.name.ends_with(".md"))
            .map(|e| (at_of(&e.name).unwrap_or(0), tree::join(&dir, &e.name)))
            .collect();
        v.sort_by_key(|c| std::cmp::Reverse(c.0));
        Ok(v)
    }

    /// Before a note is saved with new text: what it said until now is kept, if the last copy is 10 minutes old (or
    /// `always`: a change from another device replacing this phone's) and says something else. Then only the newest
    /// 50 and the last 30 days stay.
    pub fn keep(&self, path: &str, before: &str, now: i64, always: bool) -> io::Result<()> {
        if before.trim().is_empty() {
            return Ok(());
        }
        let old = self.copies(path)?;
        if let Some((last_at, last)) = old.first() {
            if !always && now - last_at < EVERY {
                return Ok(());
            }
            if read_to_string(self.tree, last, crate::store::MAX_NOTE * 4).unwrap_or_default()
                == before
            {
                return Ok(());
            }
        }
        let name = tree::join(&id_of(path), &format!("{now}.md"));
        write_all(self.tree, &name, before.as_bytes())?;
        let cutoff = now - DAYS * 24 * 3_600_000;
        for (i, (at, p)) in old.iter().enumerate() {
            if i + 1 >= KEEP || *at < cutoff {
                self.tree.remove(p)?;
            }
        }
        Ok(())
    }

    /// The copies on this phone, newest first (older than 30 days before `now` are deleted here).
    pub fn on_phone(&self, path: &str, now: i64) -> io::Result<Vec<Version>> {
        let cutoff = now - DAYS * 24 * 3_600_000;
        let mut out = Vec::new();
        for (at, p) in self.copies(path)? {
            if at < cutoff {
                self.tree.remove(&p)?;
                continue;
            }
            out.push(Version {
                at,
                text: read_to_string(self.tree, &p, crate::store::MAX_NOTE * 4).unwrap_or_default(),
                by: None,
                from_server: false,
                by_name: None,
                device_name: None,
            });
        }
        Ok(out)
    }

    /// A note renamed or moved: its versions go with it (replacing any the new place had).
    pub fn moved(&self, from: &str, to: &str) -> io::Result<()> {
        let (a, b) = (id_of(from), id_of(to));
        if a == b || self.tree.list(&a)?.is_empty() {
            return Ok(());
        }
        self.tree.remove_dir(&b)?;
        for e in self.tree.list(&a)? {
            self.tree
                .rename(&tree::join(&a, &e.name), &tree::join(&b, &e.name))?;
        }
        self.tree.remove_dir(&a)
    }

    /// Everything kept on this phone, in bytes (What's stored; Delete old versions on this phone's line).
    pub fn size(&self) -> io::Result<u64> {
        let mut n = 0;
        for d in self.tree.list("")?.into_iter().filter(|e| e.dir) {
            n += self.tree.list(&d.name)?.iter().map(|e| e.size).sum::<u64>();
        }
        Ok(n)
    }

    /// Deletes every old version on this phone.
    pub fn clear(&self) -> io::Result<()> {
        for d in self.tree.list("")? {
            if d.dir {
                self.tree.remove_dir(&d.name)?;
            } else {
                self.tree.remove(&d.name)?;
            }
        }
        Ok(())
    }
}

fn short(v: Option<&serde_json::Value>) -> Option<String> {
    let s: String = v?.as_str()?.trim().chars().take(60).collect();
    (!s.is_empty()).then_some(s)
}

/// Plenty Connect's versions (`GET /api/v1/history/notes/<id>`'s answer), newest first as given. `me` is this
/// device's id: its own versions count as "this phone". Seconds are read as milliseconds' older form.
pub fn from_server(answer: &serde_json::Value, me: Option<&str>) -> Vec<Version> {
    let Some(list) = answer.get("versions").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|v| {
            let text = v.get("data")?.get("text")?.as_str()?.to_string();
            let saved = v.get("saved")?.as_i64()?;
            let by = v.get("by").and_then(|b| b.as_str()).map(str::to_string);
            Some(Version {
                at: if saved < 100_000_000_000 {
                    saved * 1000
                } else {
                    saved
                },
                text,
                by: by.filter(|b| Some(b.as_str()) != me),
                from_server: true,
                by_name: short(v.get("byName")),
                device_name: short(v.get("deviceName")),
            })
        })
        .collect()
}

/// Both together, newest first, the same text only once.
pub fn merged(local: Vec<Version>, server: Vec<Version>) -> Vec<Version> {
    let mut all: Vec<Version> = local.into_iter().chain(server).collect();
    all.sort_by_key(|v| std::cmp::Reverse(v.at));
    let mut seen: Vec<String> = Vec::new();
    all.retain(|v| {
        if seen.contains(&v.text) {
            false
        } else {
            seen.push(v.text.clone());
            true
        }
    });
    all
}

/// Who made a version, in 0.20.4's words: "this phone", "the Plenty Connect page", "you, on Work phone", "Emily, on
/// Pixel 8", "Emily", or (an older server) "another phone". `my_name` is this person's name on the server.
pub fn who(v: &Version, my_name: Option<&str>) -> String {
    match (&v.by, &v.by_name, &v.device_name) {
        (None, _, _) => w("nh_this_phone"),
        _ if !v.from_server => w("nh_this_phone"),
        (Some(b), _, _) if b == "web" => w("nh_web"),
        (_, Some(n), Some(d)) if Some(n.as_str()) == my_name => fill("nh_you_on", &[d]),
        (_, Some(n), Some(d)) => fill("nh_by_on", &[n, d]),
        (_, Some(n), None) => n.clone(),
        _ => w("nh_other"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_store::tree::DirTree;
    use serde_json::json;

    const DAY: i64 = 24 * 3_600_000;

    #[test]
    fn copies_every_10_minutes_50_at_most_30_days() {
        let d = tempfile::tempdir().unwrap();
        let t = DirTree::new(d.path());
        let h = History::new(&t);
        h.keep("a.md", "  ", 0, false).unwrap();
        assert!(h.on_phone("a.md", 0).unwrap().is_empty());
        for i in 0..60 {
            h.keep("a.md", &format!("v{i}"), 40 * DAY + i * EVERY, false)
                .unwrap();
        }
        let v = h.on_phone("a.md", 40 * DAY + 60 * EVERY).unwrap();
        assert_eq!(v.len(), KEEP);
        assert_eq!(v[0].text, "v59");
        // the same text as the last copy isn't kept twice, even when always
        h.keep("a.md", "v59", 50 * DAY, true).unwrap();
        assert_eq!(h.on_phone("a.md", 50 * DAY).unwrap().len(), KEEP);
        // always: kept however soon
        h.keep("a.md", "theirs", 40 * DAY + 60 * EVERY + 1, true)
            .unwrap();
        assert_eq!(h.on_phone("a.md", 41 * DAY).unwrap()[0].text, "theirs");
        h.moved("a.md", "b.md").unwrap();
        assert!(h.on_phone("a.md", 41 * DAY).unwrap().is_empty());
        assert_eq!(h.on_phone("b.md", 41 * DAY).unwrap().len(), KEEP);
        assert!(h.size().unwrap() > 0);
        // past 30 days they go
        assert!(h.on_phone("b.md", 80 * DAY).unwrap().is_empty());
        h.clear().unwrap();
        assert_eq!(h.size().unwrap(), 0);
    }

    #[test]
    fn plenty_connects_versions_and_who_made_them() {
        let answer = json!({"versions": [
            {"data": {"text": "a"}, "saved": 1_700_000_000, "by": "dev-me"},
            {"data": {"text": "b"}, "saved": 1_700_000_000_500_i64, "by": "web"},
            {"data": {"text": "c"}, "saved": 1_600_000_000_000_i64, "by": "dev-2", "byName": " Emily ", "deviceName": "Pixel 8"},
            {"data": {"text": "d"}, "saved": 1_500_000_000_000_i64, "by": "dev-3", "byName": "Me", "deviceName": "Work phone"},
            {"data": {"text": "e"}, "saved": 1_400_000_000_000_i64, "by": "dev-4"},
            {"data": {}, "saved": 1}
        ]});
        let v = from_server(&answer, Some("dev-me"));
        assert_eq!(v.len(), 5);
        assert_eq!(v[0].at, 1_700_000_000_000);
        let words: Vec<String> = v.iter().map(|x| who(x, Some("Me"))).collect();
        assert_eq!(
            words,
            [
                "this phone",
                "the Plenty Connect page",
                "Emily, on Pixel 8",
                "you, on Work phone",
                "another phone"
            ]
        );
        let local = vec![Version {
            at: 1_800_000_000_000,
            text: "a".into(),
            by: None,
            from_server: false,
            by_name: None,
            device_name: None,
        }];
        let m = merged(local, v);
        assert_eq!(m.len(), 5);
        assert!(!m[0].from_server);
        assert!(from_server(&json!({}), None).is_empty());
    }
}
