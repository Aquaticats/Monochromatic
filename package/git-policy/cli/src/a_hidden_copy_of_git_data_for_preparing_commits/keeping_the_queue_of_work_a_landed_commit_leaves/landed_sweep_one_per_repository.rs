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
pub(crate) static RUNNING_LANDED_SWEEPS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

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
pub(crate) struct LandedSweepIsRunning {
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
pub(crate) fn begin_a_landed_sweep(repository: &Path) -> Option<LandedSweepIsRunning> {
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

/// What:
///  Whether a landed sweep of `repository` is alive in this process now.
/// Why:
///  The queue leaves a pending sweep where it is while one is running,
///  without claiming it and without spending a try.
///
/// What:
///  One landed sweep left waiting in `pending`,
///  with the reason the look did not take it.
/// Why:
///  The sweep waits without a claim and without a try,
///  and the journal says why it stayed queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandedSweepWaiting = { id: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LandedSweepWaiting {
    /// The record's id.
    pub(crate) id: String,
    /// Why the look left it pending.
    pub(crate) reason: String,
}

/// What:
///  The waiting record when the pending item `id` is a landed sweep that must wait,
///  or nothing when this look may claim it.
/// Why:
///  One sweep runs per repository at a time,
///  and a sweep that finds another one running keeps the lane free and spends no try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitingLandedSweep(id, workDir, claimsSweeps, claimedSweep) // LandedSweepWaiting | undefined
/// ```
pub(crate) fn waiting_landed_sweep(
    id: &str,
    work_dir: &Path,
    claims_sweeps: bool,
    claimed_sweep: bool,
) -> Option<LandedSweepWaiting> {
    let is_sweep: bool = claims_sweeps
        && id.starts_with(
            format!(
                "{}-",
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::LandedSweep.name()
            )
            .as_str(),
        );
    if !is_sweep {
        return None;
    }
    let repository: Option<&Path> = work_dir.parent().and_then(Path::parent);
    let running: bool = match repository {
        Some(directory) => a_landed_sweep_is_running(directory),
        None => false,
    };
    if !running && !claimed_sweep {
        return None;
    }
    return Some(LandedSweepWaiting {
        id: String::from(id),
        reason: String::from("another landed sweep of this repository is running"),
    });
}

pub(crate) fn a_landed_sweep_is_running(repository: &Path) -> bool {
    let running: std::sync::MutexGuard<'_, Vec<PathBuf>> = RUNNING_LANDED_SWEEPS
        .lock()
        .expect("the landed sweep registry");
    return running
        .iter()
        .any(|known| return known.as_path() == repository);
}
