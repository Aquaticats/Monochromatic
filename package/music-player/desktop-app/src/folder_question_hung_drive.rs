//! A test's stand-in for a drive that does not answer.
//!
//! What:
//! a test registers a folder as hung;
//! every question about it waits on its own thread until the test lets go.
//! Why:
//! the running player meets this on a sleeping disk or a lost network share,
//! which a test cannot mount.

/// The hung folders.
use std::collections::HashMap;
/// Folder paths.
use std::path::{Path, PathBuf};
/// A shared count and a bell the waiting threads sleep on.
use std::sync::{Arc, Condvar, Mutex};
/// The bound that keeps a failing test from hanging for ever.
use std::time::Duration;

/// Longest a question waits.
/// A command that wrongly waits for the drive takes this long,
/// which the tests' own bound of a few seconds then reports.
pub(crate) const LONGEST_HANG: Duration = Duration::from_secs(20);

/// What a test and the threads share about one hung folder.
#[derive(Default)]
struct State {
    /// Whether the drive answers again.
    released: Mutex<bool>,
    /// Rung on release.
    /// `Condvar` is the standard library's "sleep until told" object.
    bell: Condvar,
    /// How many questions reached the drive.
    arrivals: Mutex<usize>,
    /// How many sweeps reached the drive to read listings.
    listing_reads: Mutex<usize>,
}

/// The folders that are hung now.
static HUNG: Mutex<Option<HashMap<PathBuf, Arc<State>>>> = Mutex::new(None);

/// One hung folder,
/// answering again when dropped.
pub(crate) struct HungDrive {
    /// The folder.
    root: PathBuf,
    /// Shared with the waiting threads.
    state: Arc<State>,
}

/// Hanging and releasing one folder.
impl HungDrive {
    /// Stop answering about `root`.
    pub(crate) fn hang(root: &Path) -> HungDrive {
        let state: Arc<State> = Arc::new(State::default());
        let mut hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
        hung.get_or_insert_with(HashMap::new).insert(root.to_path_buf(), Arc::clone(&state));
        return HungDrive { root: root.to_path_buf(), state };
    }

    /// Answer again.
    pub(crate) fn release(&self) {
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released) = true;
        self.state.bell.notify_all();
    }

    /// How many sweeps have reached this folder to read listings.
    pub(crate) fn listing_reads(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.listing_reads);
    }

    /// How many questions have reached this folder,
    /// each on a thread of its own.
    pub(crate) fn arrivals(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.arrivals);
    }
}

/// A test that ends releases its threads.
impl Drop for HungDrive {
    /// Release the waiting threads and forget the folder.
    fn drop(&mut self) {
        self.release();
        let mut hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
        if let Some(map) = hung.as_mut() {
            map.remove(&self.root);
        }
    }
}

/// The state of `root` when it is hung.
fn state_of(root: &Path) -> Option<Arc<State>> {
    let hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
    return hung.as_ref().and_then(|map| return map.get(root).cloned());
}

/// Whether `root` is hung,
/// so that a test build's commands return without waiting for it.
pub(crate) fn is_hung(root: &Path) -> bool {
    return state_of(root).is_some();
}

/// Wait as a question about `root` would on that drive.
pub(crate) fn wait_for(root: &Path) {
    let Some(state) = state_of(root) else {
        return;
    };
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.arrivals) += 1;
    sleep_until_released(&state);
}

/// Wait as a sweep reading listings in `folder` would on that drive.
pub(crate) fn wait_for_listing(folder: &Path) {
    let Some(state) = state_of(folder) else {
        return;
    };
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.listing_reads) += 1;
    sleep_until_released(&state);
}

/// Sleep until the test lets the drive answer.
fn sleep_until_released(state: &State) {
    let released = crate::mutex_poison_recovery::lock_recovering_from_poison(&state.released);
    let _waited = state.bell.wait_timeout_while(released, LONGEST_HANG, |done| return !*done);
}
