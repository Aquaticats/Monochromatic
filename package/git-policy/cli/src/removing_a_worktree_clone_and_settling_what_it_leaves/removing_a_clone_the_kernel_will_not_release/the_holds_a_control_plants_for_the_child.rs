//! What:
//!  What a control plants to hold a child of its own thread where a fault would hold it,
//!  and the reading of this process's threads a control takes at the line of the fork:
//!  the two cells a thread owns,
//!  the value that puts each of them back when it goes,
//!  and the files and numbers a control reads its own child by.
//! Why:
//!  A test build holds all of these and a release build holds none of them,
//!  so they are one subject of their own,
//!  and every item here keeps the `#[cfg(test)]` it carried
//!  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`).
//!  A held allocator lock or a slow flush cannot be produced on demand on this machine,
//!  so a control plants the wait such a fault would cost,
//!  and closing the writing end of its own pipe is what ends that wait.
//!  The module itself is declared behind `#[cfg(test)]`,
//!  so nothing of it reaches the release executable,
//!  and the two cells are read from `the_detached_child.rs`
//!  and `the_acts_the_child_makes.rs` under that same gate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const planted = theHoldAControlPlanted(); // undefined in a release build
//! ```

use std::os::fd::RawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

// What:
//  The hold a control plants where a held allocator lock or a slow flush to disk would stop the child
//  before it says which session it started:
//  the file the held child writes its own process number into,
//  the descriptor it waits on for bytes that have not come,
//  the writing end it closes so that the control's close is what ends its hold,
//  the longest it waits,
//  and whether it waits before the child takes the slot's claim over or after;
//  a release build holds none of it.
// Why:
//  The defect the parent's own bound answers is a child that says nothing because the claim's
//  takeover is stuck,
//  and a child that has taken the claim over and is slow to say so (issue 6899) is the same bound met a step later,
//  and a held allocator lock or a slow flush cannot be produced on demand on this machine,
//  so a control plants the wait that fault would cost and names where the child writes the number
//  the control ends it by.
//  The hold is a descriptor and not a clock because the fault it stands for ends when something else
//  moves: closing the writing end of the control's own pipe ends the hold at once,
//  which is the shape `the_parts_that_run_as_root_and_the_scans_they_make/the_mode_and_worker_that_run_the_probe_and_the_namespaces_they_scan/probe_worker.rs` holds a step with,
//  and a wait on a clock would be a pause no one else can end.
//  Nothing in the parent's own memory can tell the child to go on:
//  its copy was taken at the fork,
//  so the hold's end travels through the descriptor or the span.
// Gotcha:
//  The child inherits a copy of the whole descriptor table, the writing end included,
//  so the child closes that copy itself and the control's close is then the only one left:
//  without that, the pipe keeps a writer and the child waits out the whole span.
//  The child writes its number with the file calls this build always had,
//  which allocate,
//  and a child forked from a multi-threaded process may wait on a lock a thread of the parent held:
//  that is the fault this hold stands in for,
//  and a control that meets it reads the parent's own bound answering rather than the child's number.
//
// Why the hold is a `RefCell` and not a `Cell`:
//  the number and the span are not `Copy`,
//  and a `Cell` answers only what it can copy out.
//
// In TS you'd write (pseudocode):
// ```ts
// const planted = theHoldAControlPlanted(); // undefined in a release build
// if (planted !== undefined) {
//   write(planted[0], String(getpid()));
//   close(planted[2]);
//   waitForBytes(planted[1], planted[3]);
// }
// ```
#[cfg(test)]
thread_local! {
    /// The hold one control planted for this thread's child,
    /// or nothing.
    pub(super) static THE_HOLD_A_CONTROL_PLANTS: std::cell::RefCell<Option<APlantedHold>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///  One planted hold carries five facts.
///  The child reads the file it writes its own process number into first,
///  then the descriptor it waits on,
///  then the writing end it closes,
///  then the longest it waits,
///  and last whether it waits after it has taken the slot's claim over (`true`) or before (`false`).
/// Why:
///  One name is what the child destructures.
///  The five facts cannot drift apart between the control that plants them
///  and the child that waits on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APlantedHold = [numberFile: string, heldOn: number, release: number, span: number, afterTheClaim: boolean];
/// ```
#[cfg(test)]
type APlantedHold = (PathBuf, RawFd, RawFd, Duration, bool);

/// What:
///  The hold a control plants for the child of its own thread,
///  put back when this value goes.
/// Why:
///  A guard puts the hold back however the control ends,
///  so a failed assertion does not leave the next test's child held;
///  the hold travels across the fork,
///  and the number the held child writes is what the control ends it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planted = plantHold([numberFile, heldOn, release, span, afterTheClaim]); try { runTheControl() } finally { planted.restore() }
/// ```
#[cfg(test)]
pub(crate) struct AChildHeld {
    /// What the thread's hold was before this control planted one.
    before: Option<APlantedHold>,
}

/// What:
///  Hold this thread's next child until bytes reach `held_on` or `span` passes,
///  before it takes the slot's claim over (`after_the_claim` false)
///  or after it has taken it and before it says which session it started (`after_the_claim` true),
///  and have it write its own process number into `number_file` first.
/// Why:
///  A control of the parent's bound needs a child that says nothing for longer than that bound,
///  and it must own that child before it makes any assertion;
///  closing `release` is what lets the child go on,
///  so a control spends its own bound and never the span it planted.
///  A claim file that names the child while the command's bound runs out is the state issue 6899 is about,
///  and a control reaches it only by a child that has made the rename and then stands still:
///  the number file's existence is the news that the rename was made,
///  so a control reads the claim only once it holds that number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aChildHeld(span: number, numberFile: string, heldOn: number, release: number, afterTheClaim: boolean): AChildHeld;
/// ```
#[cfg(test)]
pub(crate) fn a_child_held(
    span: Duration,
    number_file: &Path,
    held_on: RawFd,
    release: RawFd,
    after_the_claim: bool,
) -> AChildHeld {
    return AChildHeld {
        before: THE_HOLD_A_CONTROL_PLANTS.with(|planted| {
            return planted.replace(Some((
                number_file.to_path_buf(),
                held_on,
                release,
                span,
                after_the_claim,
            )));
        }),
    };
}

#[cfg(test)]
impl Drop for AChildHeld {
    /// Put the thread's hold back,
    /// which is the only thing this value does.
    fn drop(&mut self) {
        THE_HOLD_A_CONTROL_PLANTS.with(|planted| {
            let _put_back: Option<APlantedHold> = planted.replace(self.before.clone());
        });
    }
}

// What:
//  The file a control's reading of this process's threads at the fork is written into,
//  or nothing.
// Why:
//  `fork(2)` says that after a fork in a multithreaded program the child may call only async-signal-safe
//  functions until it calls `execve(2)`,
//  so how many threads this process has at the line of the fork is the whole fact that hazard is read from,
//  and no release build answers it.
//  One cell is what the fork reads and what a release build leaves empty,
//  so the read costs a release nothing at all.
//  The cell is a thread's own,
//  because the fork is made on the thread that called `detach`
//  and a control plants its reading there.
//
// In TS you'd write (pseudocode):
// ```ts
// let theFileAReadingGoesIn: string | undefined; // undefined in every build a person runs
// ```
#[cfg(test)]
thread_local! {
    /// The file one control's reading of the threads at the fork goes into,
    /// or nothing.
    pub(super) static THE_FILE_A_READING_OF_THE_THREADS_GOES_IN: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///  A control's reading of this process's threads at the fork,
///  put back when this value goes.
/// Why:
///  A guard puts the cell back however the control ends,
///  so a failed assertion does not leave the next removal of this thread writing a reading nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = aControlReadsTheThreadsAtTheFork(file); try { runTheRemoval() } finally { reading.restore() }
/// ```
#[cfg(test)]
pub(crate) struct AReadingOfTheThreadsAtTheFork {
    /// What the thread's cell held before this control planted a file.
    before: Option<PathBuf>,
}

/// What:
///  Write this process's threads into `into` at the line of the fork,
///  until the returned value goes.
/// Why:
///  The count at that line is what `fork(2)` and this module's own doc are about,
///  and nothing outside the process can read it at that moment:
///  the reading is taken there by the code that forks,
///  so a control reads what the fork really saw rather than what a process had a moment before or after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aControlReadsTheThreadsAtTheFork(into: string): AReadingOfTheThreadsAtTheFork;
/// ```
#[cfg(test)]
pub(crate) fn a_control_reads_the_threads_at_the_fork(
    into: &Path
) -> AReadingOfTheThreadsAtTheFork {
    return AReadingOfTheThreadsAtTheFork {
        before: THE_FILE_A_READING_OF_THE_THREADS_GOES_IN.with(|file| {
            return file.replace(Some(into.to_path_buf()));
        }),
    };
}

#[cfg(test)]
impl Drop for AReadingOfTheThreadsAtTheFork {
    /// Put the thread's cell back,
    /// which is the only thing this value does.
    fn drop(&mut self) {
        THE_FILE_A_READING_OF_THE_THREADS_GOES_IN.with(|file| {
            let _put_back: Option<PathBuf> = file.replace(self.before.clone());
        });
    }
}
