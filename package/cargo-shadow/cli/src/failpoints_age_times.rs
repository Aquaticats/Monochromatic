//! What:
//! The test-only switch that states a file's three times:
//! when it was last read,
//! when its contents were last written,
//! and when it last changed.
//! Why:
//! A fixture cannot give a file an old status-change time,
//! and setting an access time with `touch` or `utimensat` moves the status-change time to now,
//! so the cases that tell one day from two cannot be built by dating files backwards
//! (`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-its-age.md`:
//! "A fixture cannot give a file an old status-change time").
//! A control states the three times instead,
//! and the reader reads them from here,
//! which is the seam the age rule's cases need.
//! It sits in a file of its own because `src/failpoints.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // age-times.failpoints.ts (test builds only)
//! export function stateTheTimes(path: string, times: FileTimes): void
//! export function statedTimes(path: string): FileTimes | undefined
//! export function forgetStatedTimes(): void
//! ```

/// The cell a stated list is kept in,
/// for the thread that armed it.
use std::cell::RefCell;
/// The path a statement names.
use std::path::{
    Path,
    PathBuf,
};

/// The three times one statement states.
use crate::lean_identity::FileTimes;

thread_local! {
    /// Every path this thread has stated times for,
    /// in the order they were stated,
    /// so a later statement of the same path replaces the earlier one.
    static STATED: RefCell<Vec<(PathBuf, FileTimes)>> = const { RefCell::new(Vec::new()) };
}

/// What:
/// `pub(crate) fn state_the_times(path: &Path, times: FileTimes)` makes every later read of exactly this path on this thread answer
/// these three times.
/// Why:
/// The age rule weighs an access time against a status-change time,
/// and a control that wants the access time older than the bar and the status-change time inside it cannot make that state with
/// real files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stateTheTimes(path: string, times: FileTimes): void
/// ```
pub(crate) fn state_the_times(
    path: &Path,
    times: FileTimes,
) {
    STATED.with(|slot| {
        let mut stated = slot.borrow_mut();
        stated.retain(|(named, _times)| return named != path);
        stated.push((path.to_path_buf(), times));
    });
}

/// What:
/// `pub(crate) fn stated_times(path: &Path) -> Option<FileTimes>` is the times a control stated for this path,
/// and `None` when it stated none.
/// Why:
/// A path no control stated is read from the file system,
/// so a test that states one unit's times still reads every other file's real ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function statedTimes(path: string): FileTimes | undefined
/// ```
pub(crate) fn stated_times(path: &Path) -> Option<FileTimes> {
    return STATED.with(|slot| {
        let stated = slot.borrow();
        return stated
            .iter()
            .find(|(named, _times)| return named == path)
            .map(|(_named, times)| return *times);
    });
}

/// What:
/// `pub(crate) fn forget_stated_times()` drops every statement this thread made.
/// Why:
/// A control that measures the same tree twice has to be able to take its own statement back,
/// or the second arm measures the first one's times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forgetStatedTimes(): void
/// ```
pub(crate) fn forget_stated_times() {
    STATED.with(|slot| {
        slot.borrow_mut().clear();
    });
}
