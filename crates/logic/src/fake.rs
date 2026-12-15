//! A pretend phone for tests: a clock that can be moved, the app's folder, a picked folder, and what was asked of it.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use plenty_store::tree::{DirTree, Tree};

use crate::phone::Phone;

/// The pretend phone.
pub struct Fake {
    /// Now (ms).
    pub now: Cell<i64>,
    /// The app's folder.
    pub dir: PathBuf,
    /// A picked folder: its address and where it is on disk; writable or not.
    pub picked: Option<(String, PathBuf, bool)>,
    /// Times the screen turned off.
    pub offs: Cell<i32>,
    /// Out of screenshots now.
    pub secure: Cell<bool>,
    /// Jobs asked for.
    pub jobs: RefCell<Vec<String>>,
    /// Times the widgets were drawn again.
    pub widgets: Cell<usize>,
}

impl Fake {
    /// A phone at `now` with `dir` as its app folder.
    pub fn new(now: i64, dir: PathBuf) -> Fake {
        Fake {
            now: Cell::new(now),
            dir,
            picked: None,
            offs: Cell::new(0),
            secure: Cell::new(false),
            jobs: RefCell::new(Vec::new()),
            widgets: Cell::new(0),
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
        self.offs.get()
    }
    fn keep_out_of_screenshots(&self, on: bool) {
        self.secure.set(on);
    }
    fn widgets_changed(&self) {
        self.widgets.set(self.widgets.get() + 1);
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.into());
    }
}
