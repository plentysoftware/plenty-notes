//! A pretend phone for tests: a clock that can be moved, the app's folder, a picked folder, and what was asked of it.
//! Everything in it can be shared between threads, as the phone-to-phone runner asks.

use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard};

use plenty_store::tree::{DirTree, Tree};

use crate::phone::Phone;

/// A number that can be changed through a shared reference.
#[derive(Debug, Default)]
pub struct Num(AtomicI64);

impl Num {
    /// A number.
    pub fn new(n: i64) -> Num {
        Num(AtomicI64::new(n))
    }
    /// What it is.
    pub fn get(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
    /// Changes it.
    pub fn set(&self, n: i64) {
        self.0.store(n, Ordering::SeqCst);
    }
}

/// Jobs asked for.
#[derive(Debug, Default)]
pub struct Jobs(Mutex<Vec<String>>);

impl Jobs {
    /// The list.
    pub fn borrow(&self) -> MutexGuard<'_, Vec<String>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The pretend phone.
pub struct Fake {
    /// Now (ms).
    pub now: Num,
    /// The app's folder.
    pub dir: PathBuf,
    /// A picked folder: its address and where it is on disk; writable or not.
    pub picked: Option<(String, PathBuf, bool)>,
    /// Times the screen turned off.
    pub offs: Num,
    /// Out of screenshots now (1) or not (0).
    pub secure: Num,
    /// Jobs asked for.
    pub jobs: Jobs,
    /// Times the widgets were drawn again.
    pub widgets: Num,
}

impl Fake {
    /// A phone at `now` with `dir` as its app folder.
    pub fn new(now: i64, dir: PathBuf) -> Fake {
        Fake {
            now: Num::new(now),
            dir,
            picked: None,
            offs: Num::new(0),
            secure: Num::new(0),
            jobs: Jobs::default(),
            widgets: Num::new(0),
        }
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn app_dir(&self) -> PathBuf {
        self.dir.clone()
    }
    fn picked(&self, address: &str) -> Option<Box<dyn Tree + '_>> {
        match &self.picked {
            Some((a, p, _)) if a == address => Some(Box::new(DirTree::new(p))),
            _ => None,
        }
    }
    fn can_write(&self, address: &str) -> bool {
        matches!(&self.picked, Some((a, _, true)) if a == address)
    }
    fn screen_offs(&self) -> i32 {
        i32::try_from(self.offs.get()).unwrap_or(0)
    }
    fn keep_out_of_screenshots(&self, on: bool) {
        self.secure.set(i64::from(on));
    }
    fn widgets_changed(&self) {
        self.widgets.set(self.widgets.get() + 1);
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow().push(job.into());
    }
}
