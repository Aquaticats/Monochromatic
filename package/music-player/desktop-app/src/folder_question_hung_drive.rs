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
use std::path::{
    Path,
    PathBuf,
};
/// A shared count and a bell the waiting threads sleep on.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// The bound that keeps a failing test from hanging for ever.
use std::time::Duration;

/// Longest a question waits,
/// so that a test that ended without releasing it leaves no thread behind for ever.
/// It is twice the limit the tests wait under:
/// a command that wrongly waits for the drive is still held when the test gives up,
/// so the drive never lets go just in time for a broken player.
pub(crate) const LONGEST_HANG: Duration =
    Duration::from_secs(2 * monochromatic_waiting_in_tests::A_HANG.as_secs());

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
    /// How many questions and listing reads wait in the drive now.
    waiting: Mutex<usize>,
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
        hung.get_or_insert_with(HashMap::new)
            .insert(root.to_path_buf(), Arc::clone(&state));
        return HungDrive {
            root: root.to_path_buf(),
            state,
        };
    }

    /// Answer again.
    pub(crate) fn release(&self) {
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released) = true;
        self.state.bell.notify_all();
    }

    /// How many sweeps have reached this folder to read listings.
    pub(crate) fn listing_reads(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(
            &self.state.listing_reads,
        );
    }

    /// How many questions have reached this folder,
    /// each on a thread of its own.
    pub(crate) fn arrivals(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.arrivals);
    }

    /// How many questions or listing reads the drive still holds closed.
    pub(crate) fn waiting(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.waiting);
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
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.waiting) += 1;
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.arrivals) += 1;
    sleep_until_released(&state);
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.waiting) -= 1;
}

/// Wait as a sweep reading listings in `folder` would on that drive.
pub(crate) fn wait_for_listing(folder: &Path) {
    let Some(state) = state_of(folder) else {
        return;
    };
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.waiting) += 1;
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.listing_reads) += 1;
    sleep_until_released(&state);
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.waiting) -= 1;
}

/// The slow drives:
/// the folder,
/// how long each listing below it takes,
/// and the one folder below it that is not answered until the test lets go.
static SLOW: Mutex<Vec<(PathBuf, Duration, PathBuf, Arc<State>)>> = Mutex::new(Vec::new());

/// A drive that answers each listing after a fixed time,
/// as a distant share does,
/// and holds the listing of one folder back;
/// that one answers when this is dropped.
pub(crate) struct SlowDrive {
    /// The folder the drive holds.
    root: PathBuf,
    /// Shared with the waiting thread.
    state: Arc<State>,
}

/// Making a drive slow.
impl SlowDrive {
    /// Answer every listing of `root` and below after `after`,
    /// and the listing of `held` only when the drive is dropped.
    pub(crate) fn new(
        root: &Path,
        after: Duration,
        held: &Path,
    ) -> SlowDrive {
        let state: Arc<State> = Arc::new(State::default());
        let mut slow = crate::mutex_poison_recovery::lock_recovering_from_poison(&SLOW);
        slow.push((
            root.to_path_buf(),
            after,
            held.to_path_buf(),
            Arc::clone(&state),
        ));
        return SlowDrive {
            root: root.to_path_buf(),
            state,
        };
    }
}

/// A test that ends releases its thread.
impl Drop for SlowDrive {
    /// Answer the held listing and forget the drive.
    fn drop(&mut self) {
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released) = true;
        self.state.bell.notify_all();
        let mut slow = crate::mutex_poison_recovery::lock_recovering_from_poison(&SLOW);
        slow.retain(|drive| return drive.0 != self.root);
    }
}

/// Take the time a listing of `folder` takes on a slow drive;
/// no time at all on any other.
pub(crate) fn take_the_time_of_a_listing(folder: &Path) {
    let drive: Option<(Duration, bool, Arc<State>)> =
        crate::mutex_poison_recovery::lock_recovering_from_poison(&SLOW)
            .iter()
            .find(|drive| return folder.starts_with(&drive.0))
            .map(|drive| return (drive.1, drive.2 == folder, Arc::clone(&drive.3)));
    let Some((after, held, state)) = drive else {
        return;
    };
    std::thread::sleep(after);
    if held {
        sleep_until_released(&state);
    }
}

/// Listing gates that hold one folder's listing after its entries are read.
static AFTER_LISTING: Mutex<Option<HashMap<PathBuf, Arc<State>>>> = Mutex::new(None);

/// One folder whose listing is held after its entries are read,
/// answering again when released or dropped.
pub(crate) struct ListingGate {
    /// The folder held.
    folder: PathBuf,
    /// Shared with the waiting thread.
    state: Arc<State>,
}

/// Holding and releasing one folder's listing.
impl ListingGate {
    /// Hold every listing of `folder` after its entries are read.
    pub(crate) fn hold_after_listing(folder: &Path) -> ListingGate {
        let state: Arc<State> = Arc::new(State::default());
        let mut gates = crate::mutex_poison_recovery::lock_recovering_from_poison(&AFTER_LISTING);
        gates
            .get_or_insert_with(HashMap::new)
            .insert(folder.to_path_buf(), Arc::clone(&state));
        return ListingGate {
            folder: folder.to_path_buf(),
            state,
        };
    }

    /// Wait until the listing reached the gate,
    /// and say how many times it did.
    pub(crate) fn wait_until_held(&self) -> usize {
        let arrivals =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.arrivals);
        let arrived = self
            .state
            .bell
            .wait_timeout_while(arrivals, LONGEST_HANG, |count| return *count == 0)
            .unwrap_or_else(|error| return error.into_inner())
            .0;
        return *arrived;
    }

    /// Let the listing answer.
    pub(crate) fn release(&self) {
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released) = true;
        self.state.bell.notify_all();
    }
}

/// A test that ends releases its thread and forgets the folder.
impl Drop for ListingGate {
    /// Release the waiting thread.
    fn drop(&mut self) {
        self.release();
        let mut gates = crate::mutex_poison_recovery::lock_recovering_from_poison(&AFTER_LISTING);
        if let Some(map) = gates.as_mut() {
            map.remove(&self.folder);
        }
    }
}

/// Wait after one folder's listing was read,
/// when a test holds it.
pub(crate) fn wait_after_listing(folder: &Path) {
    let state: Option<Arc<State>> =
        crate::mutex_poison_recovery::lock_recovering_from_poison(&AFTER_LISTING)
            .as_ref()
            .and_then(|map| return map.get(folder).cloned());
    let Some(state) = state else {
        return;
    };
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.arrivals) += 1;
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.waiting) += 1;
    state.bell.notify_all();
    sleep_until_released(&state);
    *crate::mutex_poison_recovery::lock_recovering_from_poison(&state.waiting) -= 1;
}

/// Sleep until the test lets the drive answer.
fn sleep_until_released(state: &State) {
    let released = crate::mutex_poison_recovery::lock_recovering_from_poison(&state.released);
    let _waited = state
        .bell
        .wait_timeout_while(released, LONGEST_HANG, |done| return !*done);
}
