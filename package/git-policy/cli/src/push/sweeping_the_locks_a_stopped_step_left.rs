//! What:
//!  The lock files one watched Git step can leave,
//!  taken before the step starts and swept once a stop has ended it,
//!  and the note of the child that step starts,
//!  which the program's own record of started children writes,
//!  as two values a caller outside this folder hands the watch.
//! Why:
//!  The lock folder and the record of started children are in the program,
//!  above the watcher library,
//!  so the watcher cannot name either
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  the after-stop action and the note of a started child).
//! A caller that builds these values and hands them over never names the lock folder or the record itself,
//!  which is what keeps a stop's sweep where it runs today,
//!  inside the watch's task,
//!  and the note where it is written today,
//!  between the child's start and the publication of its number.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const after = SweepTheLocks.beforeStart(command); // one value, no ledger named outside
//! const note = new TheNoteOfAStartedChild(); // one value, no record named outside
//! ```

/// The ledger of one watched step,
/// and the record of the children this process started.
use crate::lock::lock_holder_records::note_child_started;
use crate::lock::stopped_git_locks::LockLedger;
/// The values a caller hands the watch,
/// and what each of them does.
use crate::push::child_watch_clock_marks_and_stopping::AfterTheStop;
use crate::push::child_watch_clock_marks_and_stopping::NoteTheChildStarted;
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

/// What:
///  The program's record of the children this process started,
///  as the value a watched run writes its note through.
/// Why:
///   The record is the program's,
///  above the watcher library,
///  and the run is the one thing that knows the number of the child it started;
///  a value the caller hands in writes the note without the run naming the record,
///  so the library still stands alone
///  and the note keeps its place before the child's number can reach a client that ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheNoteOfAStartedChild implements NoteTheChildStarted { noteTheChildStarted(pid: number) { noteChildStarted(pid); } }
/// ```
pub(crate) struct TheNoteOfAStartedChild;

/// What:
///  The note a watched run writes for the child it started.
/// Why:
///   The record explains a lock a killed Git left behind,
///  and the run alone knows the number that record names.
impl NoteTheChildStarted for TheNoteOfAStartedChild {
    /// Add the line for `pid` to the remembered repository's record of what this process started.
    fn note_the_child_started(
        &self,
        pid: u32,
    ) {
        note_child_started(pid);
    }
}

/// The sweeper's controls stay out of the release executable.
#[cfg(test)]
#[path = "sweeping_the_locks_a_stopped_step_left_tests.rs"]
mod tests;
