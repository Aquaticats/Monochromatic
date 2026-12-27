//! A test's stand-in for a drive whose song reads do not answer.
//!
//! What:
//! a test registers one file path as hung;
//! its read-ahead reader waits in `read_at` until the test lets go.
//! Why:
//! the running player meets this on a hanging FUSE share,
//! which a test cannot mount.

/// What:
///     `HashMap` is a hash table mapping keys to values;
///     sibling `BTreeMap` keeps keys sorted,
///     which this lookup by path does not need.
/// Why:
///     `HUNG` maps each hung `PathBuf` to its shared `State` so a read can find its file in one
///     lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new Map<string, State>()
/// ```
use std::collections::HashMap;
/// What:
///     `Error` is the standard I/O error value;
///     `Error::other` builds one with a plain message.
/// Why:
///     A hung read that the test never releases ends with `Error::other("the read was never let go")`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new Error('the read was never let go')
/// ```
use std::io::Error;
/// What:
///     `Path` is a borrowed filesystem path (sibling `PathBuf` is the owned,
///     growable form).
/// Why:
///     `hang`,
///     `hang_from` and `state_of` take `&Path` from the caller,
///     while `HungFileRead`
///     stores an owned `PathBuf` that outlives the caller's borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // both are string in Node
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Arc` shares one `State` between the test and the reading thread (sibling `Rc` is
///     single-threaded);
///     `Condvar` wakes the waiting read when the test releases the file;
///     `Mutex` protects the shared flags and counter.
/// Why:
///     The reading thread blocks in `Condvar::wait_timeout_while` until `release` sets the flag
///     and notifies it,
///     and both threads read the same state under the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared object plus a condition variable, like Atomics.wait with a timeout
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// What:
///     `Duration` is a span of time,
///     here built from seconds;
///     sibling `Instant` is a point on a
///     clock.
/// Why:
///     `LONGEST_HANG` bounds the wait in `wait_timeout_while` so a forgotten release fails the
///     test instead of hanging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // 600_000 milliseconds
/// ```
use std::time::Duration;

/// Longest a hung read waits,
/// so that a test that ended without releasing it leaves no thread behind for ever.
/// It is twice the limit the tests wait under:
/// a call that wrongly waits for the read is still held when the test gives up,
/// so the drive never lets go just in time for a broken player.
const LONGEST_HANG: Duration =
    Duration::from_secs(2 * monochromatic_waiting_in_tests::A_HANG.as_secs());

/// What the test and the reading thread share about a hung file.
#[derive(Default)]
pub(crate) struct State {
    /// Whether reads answer again.
    released: Mutex<bool>,
    /// Rung on release.
    bell: Condvar,
    /// How many reads reached the drive.
    arrivals: Mutex<usize>,
    /// How many reads wait in the drive now.
    waiting: Mutex<usize>,
    /// Offset from which reads hang.
    hang_from: u64,
    /// Offset before which reads hang.
    hang_until: u64,
    /// Whether a hung read answers `WouldBlock` instead of waiting.
    refusing: bool,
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
        return Self::hang_between(path, 0, u64::MAX);
    }

    /// Stop answering reads of `path` at `offset` and beyond.
    pub(crate) fn hang_from(
        path: &Path,
        offset: u64,
    ) -> HungFileRead {
        return Self::hang_between(path, offset, u64::MAX);
    }

    /// Stop answering reads of `path` at `offset` and before `until`.
    pub(crate) fn hang_between(
        path: &Path,
        offset: u64,
        until: u64,
    ) -> HungFileRead {
        return Self::between(path, offset, until, false);
    }

    /// Refuse reads of `path` at `offset` and before `until` with `WouldBlock`
    /// until released,
    /// so the reading thread can still answer a later piece another reader waits for.
    pub(crate) fn refuse_between(
        path: &Path,
        offset: u64,
        until: u64,
    ) -> HungFileRead {
        return Self::between(path, offset, until, true);
    }

    /// Registers the hung file between two offsets.
    fn between(
        path: &Path,
        offset: u64,
        until: u64,
        refusing: bool,
    ) -> HungFileRead {
        let state: Arc<State> = Arc::new(State {
            hang_from: offset,
            hang_until: until,
            refusing,
            ..State::default()
        });
        let mut hung = crate::mutex_poison_recovery::lock_recovering_from_poison(&HUNG);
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

    /// How many reads the drive still holds closed.
    pub(crate) fn waiting(&self) -> usize {
        return *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.waiting);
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
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.waiting) += 1;
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.arrivals) += 1;
        let released = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.released);
        let waited = self
            .bell
            .wait_timeout_while(released, LONGEST_HANG, |done| return !*done);
        drop(waited);
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.waiting) -= 1;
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
        if offset >= self.state.hang_from && offset < self.state.hang_until {
            let released =
                *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released);
            if !released {
                if self.state.refusing {
                    return Err(Error::new(
                        std::io::ErrorKind::WouldBlock,
                        "the read waits for the room",
                    ));
                }
                self.state.wait_for_the_read();
                if !*crate::mutex_poison_recovery::lock_recovering_from_poison(&self.state.released)
                {
                    return Err(Error::other("the read was never let go"));
                }
            }
        }
        return monochromatic_file_read_ahead::Drive::read_at(&mut self.inner, offset, into);
    }
}
