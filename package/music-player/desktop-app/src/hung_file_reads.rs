//! A test's stand-in for a drive whose song reads do not answer.
//!
//! What:
//! a test registers one file path as hung;
//! its read-ahead reader waits in `read_at` until the test lets go.
//! Why:
//! the running player meets this on a hanging FUSE share,
//! which a test cannot mount.

use std::collections::HashMap;
use std::io::Error;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
use std::time::Duration;

/// Longest a hung read waits before it fails the test instead of hanging it.
const LONGEST_HANG: Duration = Duration::from_secs(20);

/// What the test and the reading thread share about a hung file.
#[derive(Default)]
pub(crate) struct State {
    /// Whether reads answer again.
    released: Mutex<bool>,
    /// Rung on release.
    bell: Condvar,
    /// How many reads reached the drive.
    arrivals: Mutex<usize>,
    /// Offset from which reads hang.
    hang_from: u64,
}

/// The hung files.
static HUNG: Mutex<Option<HashMap<PathBuf, Arc<State>>>> = Mutex::new(None);

/// One hung file,
/// answering again when released or dropped.
pub(crate) struct HungFileRead {
    /// The file path.
    path: PathBuf,
    /// Shared with the reading thread.
    state: Arc<State>,
}

/// Hanging and releasing one file.
impl HungFileRead {
    /// Stop answering reads of `path`.
    pub(crate) fn hang(path: &Path) -> HungFileRead {
        return Self::hang_from(path, 0);
    }

    /// Stop answering reads of `path` at `offset` and beyond.
    pub(crate) fn hang_from(
        path: &Path,
        offset: u64,
    ) -> HungFileRead {
        let state: Arc<State> = Arc::new(State {
            hang_from: offset,
            ..State::default()
        });
        let mut hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
        eprintln!("HUNG-HANG path={} state={:p}", path.display(), Arc::as_ptr(&state));
        hung.get_or_insert_with(HashMap::new)
            .insert(path.to_path_buf(), Arc::clone(&state));
        return HungFileRead {
            path: path.to_path_buf(),
            state,
        };
    }

    /// Answer reads again.
    pub(crate) fn release(&self) {
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released) = true;
        self.state.bell.notify_all();
    }

    /// How many reads have reached this file.
    pub(crate) fn arrivals(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.arrivals);
    }
}

/// A test that ends releases its reads.
impl Drop for HungFileRead {
    /// Release the waiting reads and forget the file.
    fn drop(&mut self) {
        self.release();
        let mut hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
        if let Some(map) = hung.as_mut() {
            map.remove(&self.path);
        }
    }
}

/// The hung state of `path`,
/// when it is hung.
pub(crate) fn state_of(path: &Path) -> Option<Arc<State>> {
    let hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
    return hung.as_ref().and_then(|map| return map.get(path).cloned());
}

/// Wait as a read of the hung file would.
impl State {
    /// Count one arrival and wait until the test releases the file.
    fn wait_for_the_read(&self) {
        eprintln!("HUNG-READ-WAIT state={:p}", self as *const State);
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.arrivals) += 1;
        let released = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.released);
        let _waited = self
            .bell
            .wait_timeout_while(released, LONGEST_HANG, |done| return !*done);
    }
}

/// A real file whose reads wait for the test.
pub(crate) struct HungReadDrive {
    /// The real file behind its open count.
    inner: crate::files_on_the_drive::Counted<std::fs::File>,
    /// Shared with the test.
    state: Arc<State>,
}

/// Making the hung drive.
impl HungReadDrive {
    /// Wrap the counted file `inner`,
    /// waiting on `state` at every read.
    pub(crate) fn new(
        inner: crate::files_on_the_drive::Counted<std::fs::File>,
        state: Arc<State>,
    ) -> HungReadDrive {
        return HungReadDrive {
            inner,
            state,
        };
    }
}

/// Reading and stamping through the real file after the hung wait.
impl monochromatic_file_read_ahead::Drive for HungReadDrive {
    /// Asks the real file.
    fn stamp(&mut self) -> std::io::Result<monochromatic_file_read_ahead::Stamp> {
        return monochromatic_file_read_ahead::Drive::stamp(&mut self.inner);
    }

    /// Waits for the test,
    /// then reads the real file.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        if offset >= self.state.hang_from {
            self.state.wait_for_the_read();
            if !*crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released) {
                return Err(Error::other("the read was never let go"));
            }
        }
        return monochromatic_file_read_ahead::Drive::read_at(&mut self.inner, offset, into);
    }
}
