//! What:
//!  The right of one landed sweep to run for a repository,
//!  held while its thread is alive.
//! Why:
//!   When the service stops waiting for a sweep,
//!  the thread stops at its next worktree,
//!  and until it has stopped another try may not start a second one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const running = new Set<string>();
//! function begin(repository) { if (running.has(repository)) return undefined; running.add(repository); return { drop: () => running.delete(repository) }; }
//! ```

/// Import the borrowed and the owned path.
/// What:
///  `Path` is a borrowed path and `PathBuf` its owned sibling.
/// Why:
///  The registry keys its entries by the repository's Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared lock.
/// What:
///  `Mutex` lets threads share one value and change it one at a time.
/// Why:
///  The service may try a sweep of one repository from more than one round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a mutex guards a value in async code.
/// ```
use std::sync::Mutex;

/// The repositories whose landed sweep thread is still alive.
pub(super) static RUNNING_LANDED_SWEEPS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// What:
///  The right of one landed sweep to be the only one of its repository.
/// Why:
///  It is given back when the sweep thread ends,
///  a panic included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LandedSweepIsRunning { #repository; drop() { remove(#repository) } }
/// ```
pub(super) struct LandedSweepIsRunning {
    /// The repository the sweep belongs to.
    repository: PathBuf,
}

/// Give the right back when the sweep thread ends.
impl Drop for LandedSweepIsRunning {
    fn drop(&mut self) {
        let mut running: std::sync::MutexGuard<'_, Vec<PathBuf>> = RUNNING_LANDED_SWEEPS
            .lock()
            .expect("the landed sweep registry");
        running.retain(|known| return known.as_path() != self.repository.as_path());
    }
}

/// What:
///  Take the right to run one landed sweep of `repository`,
///  or nothing when one is already alive.
/// Why:
///  A second thread for the same repository never starts beside the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function begin(repository): LandedSweepIsRunning | undefined
/// ```
pub(super) fn begin_a_landed_sweep(repository: &Path) -> Option<LandedSweepIsRunning> {
    let mut running: std::sync::MutexGuard<'_, Vec<PathBuf>> = RUNNING_LANDED_SWEEPS
        .lock()
        .expect("the landed sweep registry");
    if running
        .iter()
        .any(|known| return known.as_path() == repository)
    {
        return None;
    }
    running.push(repository.to_path_buf());
    return Some(LandedSweepIsRunning {
        repository: repository.to_path_buf(),
    });
}
