//! What:
//!  How long each stretch of a commit's preparation held no Git child,
//!  and how much of it a Git child took,
//!  by name,
//!  kept until the commit's timing record takes the figures.
//! Why:
//!   The preparation is the largest bucket the wrapper owns outright:
//!  21.7 percent of the uncovered time of 866 commits,
//!  median 332 ms,
//!  p99 11 884 ms
//!  (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
//!  "The preparation's private policy index and its in-process work").
//!  The record named Git steps and phases,
//!  not the in-process stretches between them,
//!  so no reading could say which stretch spends the milliseconds.
//!  Each stretch is measured from one clock read at each seam to the next,
//!  and the Git steps that ran inside it are taken out of it,
//!  because those are recorded apart and a stretch that holds one is not waiting.
//!  The time of those children is kept beside the stretch's own,
//!  under the stretch's name,
//!  because a stretch a child dominated otherwise reads as nothing at all:
//!  the shadow ref snapshot of one commit of 2026-11-12 took 13.9 s inside `git for-each-ref`
//!  and its stretch stated 2 ms.
//!  A name is one of a fixed set compiled into the wrapper,
//!  never a path,
//!  a message or an option value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parts: { name: string; ms: number }[] = [];
//! const clock = beginPartClock('layout');
//! // ... work ...
//! clock.next('capture');
//! export const drainPrepareParts = () => parts.splice(0);
//! ```

/// The shape of one stretch of a preparation,
/// which this file keeps a list of.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::PreparePart;
/// The Git steps a stretch holds,
/// whose time is recorded apart from the stretch.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::transaction_step_durations::step_time_between;
/// A lock around the shared list.
use std::sync::Mutex;
/// A moment and a span of time.
use std::time::{
    Duration,
    Instant,
};

/// The most stretches one record lists.
///
/// Measured on the shapes of the code rather than on a run:
/// one preparation marks about fifteen seams,
/// and a commit prepares at most `LANDING_ATTEMPTS` (3) times,
/// 45 stretches,
/// so 64 is the next power of two above it,
/// about 40 bytes an entry and under 3 KiB of a one mebibyte timing file.
/// The record states how many went unlisted,
/// so a longer run is counted,
/// not lost silently.
pub const MAX_PREPARE_PARTS: usize = 64;

/// Lock kept:
///  the stretches of this process since a record last took them,
///  in the order they ended.
///  Each seam of a preparation pushes under it and the timing record takes under it,
///  nothing else runs under it:
///  no Git process,
///  no file and no other lock,
///  and the same pattern `reading_what_a_commit_would_save/building_the_private_index_keeping_the_timing_figures_and_making_the_message/commit_index_builds.rs` keeps.
static PARTS: Mutex<Vec<PreparePart>> = Mutex::new(Vec::new());

/// Lock kept:
///  how many stretches came after the list was full,
///  counted under the same rule as `PARTS`:
///  one number the seam adds to and the record takes,
///  with no Git process,
///  no file and no other lock under it.
static DROPPED: Mutex<usize> = Mutex::new(0);

/// What:
///  Keeps one stretch of a preparation.
/// Why:
///   Every seam of every preparation reports here,
///  whether the preparation went on to land or stopped where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notePreparePart('layout', 12, 480);
/// ```
pub fn note_prepare_part(
    name: &str,
    took: Duration,
    children: Duration,
) {
    // A poisoned lock means another thread panicked while holding it; the list is still a list of stretches.
    let mut parts = PARTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if parts.len() >= MAX_PREPARE_PARTS {
        let mut dropped = DROPPED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *dropped += 1;
        return;
    }
    parts.push(PreparePart {
        name: String::from(name),
        took,
        children,
    });
}

/// What:
///  Every stretch kept and the number that did not fit,
/// in the order they ended;
/// the list is emptied.
/// Why:
///   One record takes the stretches of the command it describes;
/// the next command starts from nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { parts, dropped } = drainPrepareParts();
/// ```
pub fn drain_prepare_parts() -> (Vec<PreparePart>, usize) {
    let mut parts = PARTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let taken: Vec<PreparePart> = std::mem::take(&mut *parts);
    let mut dropped = DROPPED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let lost: usize = std::mem::take(&mut *dropped);
    return (taken, lost);
}

/// What:
///  The stretch of a preparation that is running,
///  marked at each seam,
///  and kept when it ends.
/// Why:
///   The marks are the seams of the preparation,
/// one line each,
/// so a stretch is
///  named by the block it covers rather than by a timer every call leaves.
///  A preparation that leaves early,
///  on a stop or a failure,
///  keeps the stretch it was in when it left,
///  because the value keeps it as it goes out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using clock = beginPartClock('layout'); clock.next('capture');
/// ```
#[derive(Debug)]
pub struct PreparePartClock {
    /// Where the running stretch began.
    began: Instant,
    /// What the preparation is doing in the running stretch.
    name: &'static str,
}

impl PreparePartClock {
    /// Starts measuring,
    /// with the name of the stretch that is about to run.
    pub fn begin(name: &'static str) -> Self {
        return Self {
            began: Instant::now(),
            name,
        };
    }

    /// Ends the running stretch and starts the next one,
    /// named `name`.
    pub fn next(
        &mut self,
        name: &'static str,
    ) {
        self.close();
        self.name = name;
    }

    /// Ends the running stretch,
    /// keeping what it spent without a Git child and what those children took.
    fn close(&mut self) {
        let ended: Instant = Instant::now();
        let whole: Duration = ended.saturating_duration_since(self.began);
        let children: Duration = step_time_between(self.began, ended);
        note_prepare_part(self.name, whole.saturating_sub(children), children);
        self.began = ended;
    }
}

impl Drop for PreparePartClock {
    /// Ends the stretch the preparation was in,
    /// however the preparation left it.
    fn drop(&mut self) {
        self.close();
    }
}

/// The list,
/// its bound and its record are controlled in the test module.
#[cfg(test)]
#[path = "commit_prepare_part_durations_tests.rs"]
mod tests;
