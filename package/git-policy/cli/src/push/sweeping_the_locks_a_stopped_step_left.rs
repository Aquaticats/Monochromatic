//! What:
//!  The lock files one watched Git step can leave,
//!  taken before the step starts and swept once a stop has ended it,
//!  as one value a caller outside this folder hands the watch.
//! Why:
//!  The lock folder is in the program,
//!  above the watcher library,
//!  so the watcher cannot name it
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  the after-stop action).
//! A caller that builds this value and hands it over never names the lock folder itself,
//!  which is what keeps a stop's sweep where it runs today,
//!  inside the watch's task.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const after = SweepTheLocks.beforeStart(command); // one value, no ledger named outside
//! ```

/// The ledger of one watched step.
use crate::running_the_real_git_program::clearing_leftover_reference_locks::locks_a_stopped_git_may_leave::LockLedger;
/// The value a caller hands the watch,
/// and what it runs.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::AfterTheStop;
/// A path to a file the sweep judges.
use std::path::PathBuf;
/// The command whose child may leave locks.
use std::process::Command;

/// What:
///  The reference locks the Git child of one step can leave when a stop ends it.
/// Why:
///   The ledger is taken before the child starts,
///  so a lock born earlier is never taken for this child's;
///  the value is handed to the watch,
///  which runs its sweep inside its own task,
///  on the blocking pool,
///  as it does today.
pub(crate) struct SweepTheLocks {
    /// The ledger of the command whose step is watched.
    ledger: LockLedger,
}

/// How the value is made.
impl SweepTheLocks {
    /// What:
    ///  The locks `command` can leave if a stop ends it,
    ///  taken before it starts.
    /// Why:
    ///   A lock taken before the child starts belongs to something else,
    ///  and sweeping it would judge a file this step never wrote.
    pub(crate) fn before_start(command: &Command) -> SweepTheLocks {
        return SweepTheLocks {
            ledger: LockLedger::before_start(command),
        };
    }
}

/// What:
///  The sweep a stopped step's caller asks for.
/// Why:
///   The watch runs it inside its own task once the child and the processes below it are gone,
///  which is the moment the sweep runs today.
/// What the watch runs once a stop has ended the step's child.
impl AfterTheStop for SweepTheLocks {
    /// Sweep the lock files the stopped step left.
    fn after_the_stop(&self) {
        let _swept: Vec<PathBuf> = self.ledger.sweep();
    }
}

/// The sweeper's controls stay out of the release executable.
#[cfg(test)]
#[path = "sweeping_the_locks_a_stopped_step_left_tests.rs"]
mod tests;
