//! What:
//!  The short while a removal waits for a holder that may be passing,
//!  and the line that says it is waiting.
//! Why:
//!  A removal cancelled itself on a holder that was gone when the same command ran again (issue 7256),
//!  so a blocked removal asks again by itself before it cancels.
//!  The while is bounded and begins at the first block,
//!  once for the whole removal,
//!  so a holder that leaves and comes back cannot make it longer.
//!  A removal the commit service carries out does not wait:
//!  it keeps the worktree and comes back to it at a later sweep,
//!  and its queue holds other people's work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! while (blocked() && wait.anotherTry(slot, holders)) askAgain();
//! ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::RELEASE_WAIT;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use std::cell::Cell;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The pause between two tries:
///  the time the forced act gives the kernel to release a mount after its last holder left.
///  `const` with a `match` is settled while the program is built,
///  and `panic!` there stops the build.
/// Why:
///  A release the kernel defers is one of the passing blocks a removal meets,
///  and this is the package's own wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAUSE_BETWEEN_TRIES = RELEASE_WAIT ?? throwAtBuildTime();
/// ```
const PAUSE_BETWEEN_TRIES: Duration = match RELEASE_WAIT {
    Some(wait) => wait,
    None => panic!("the pause between two tries is the forced act's release wait"),
};

/// What:
///  Which command waits,
///  which only words the line that says so.
/// Why:
///  An add that waits cancels nothing,
///  so the removal's sentence would be untrue of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCommandThatWaits = 'removal' | 'add' | 'own-service' | 'chromapm-worker';
/// ```
#[derive(Clone, Copy)]
enum TheCommandThatWaits {
    /// A removal,
    /// which cancels once the while is over.
    Removal,
    /// An add that cannot yet throw away a copy it made,
    /// which finishes the worktree from that copy once the while is over.
    Add,
    /// A removal waiting for the wrapper's own commit service to finish its work,
    /// which refuses once the while is over.
    OwnService,
    /// A removal waiting for the worker chromapm started for the folder,
    /// which refuses once the while is over.
    ChromapmWorker,
    /// A typed removal waiting for another removal of the same slot to end,
    /// which refuses once the while is over.
    ClaimHolder,
}

/// The state of one command's wait.
pub struct TheWaitForAHolderToLeave {
    /// Which command waits.
    command: TheCommandThatWaits,
    /// How long after the first block a new try may still begin.
    span: Duration,
    /// How long one pause between two tries lasts.
    pause: Duration,
    /// How long after the first block the line saying what is waited for is said.
    notice_after: Duration,
    /// When the while ends,
    /// and nothing before the first block.
    ends: Cell<Option<Instant>>,
    /// When the first block was met,
    /// and nothing before it.
    began: Cell<Option<Instant>>,
    /// Whether the line saying what is waited for has been said.
    announced: Cell<bool>,
    /// A hook a control plants for the first try of the wait.
    #[cfg(test)]
    on_first_wait: Cell<Option<Box<dyn FnOnce() + Send>>>,
}

impl TheWaitForAHolderToLeave {
    /// A wait of `span` with tries `pause` apart.
    pub(crate) fn over(
        span: Duration,
        pause: Duration,
    ) -> TheWaitForAHolderToLeave {
        return TheWaitForAHolderToLeave {
            command: TheCommandThatWaits::Removal,
            span,
            pause,
            notice_after: Duration::ZERO,
            ends: Cell::new(None),
            began: Cell::new(None),
            announced: Cell::new(false),
            #[cfg(test)]
            on_first_wait: Cell::new(None),
        };
    }

    /// A removal's wait for the wrapper's own service,
    /// whose line saying what is waited for is said only after `notice_after`.
    /// Why:
    ///  A wait that outlasts the usual notice time says what it waits for,
    ///  and a relink that ends before it costs the person no line.
    pub(crate) fn for_the_own_service(
        span: Duration,
        pause: Duration,
        notice_after: Duration,
    ) -> TheWaitForAHolderToLeave {
        return TheWaitForAHolderToLeave {
            command: TheCommandThatWaits::OwnService,
            span,
            pause,
            notice_after,
            ends: Cell::new(None),
            began: Cell::new(None),
            announced: Cell::new(false),
            #[cfg(test)]
            on_first_wait: Cell::new(None),
        };
    }

    /// A removal's wait for the worker chromapm started for the folder,
    /// whose line saying what is waited for is said only after `notice_after`.
    /// Why:
    ///  The worker is detached outside the wrapper's commit service,
    ///  and a wait that outlasts the usual notice time says what it waits for.
    pub(crate) fn for_chromapm_worker(
        span: Duration,
        pause: Duration,
        notice_after: Duration,
    ) -> TheWaitForAHolderToLeave {
        return TheWaitForAHolderToLeave {
            command: TheCommandThatWaits::ChromapmWorker,
            span,
            pause,
            notice_after,
            ends: Cell::new(None),
            began: Cell::new(None),
            announced: Cell::new(false),
            #[cfg(test)]
            on_first_wait: Cell::new(None),
        };
    }

    /// A typed removal's wait for another removal of the same slot to end,
    /// whose line saying what is waited for is said only after `notice_after`.
    pub(crate) fn for_a_claim_holder(
        span: Duration,
        pause: Duration,
        notice_after: Duration,
    ) -> TheWaitForAHolderToLeave {
        return TheWaitForAHolderToLeave {
            command: TheCommandThatWaits::ClaimHolder,
            span,
            pause,
            notice_after,
            ends: Cell::new(None),
            began: Cell::new(None),
            announced: Cell::new(false),
            #[cfg(test)]
            on_first_wait: Cell::new(None),
        };
    }

    /// How long this wait may last before it refuses.
    pub(crate) fn span(&self) -> Duration {
        return self.span;
    }

    /// Whether this wait has tried again after meeting a block.
    pub(crate) fn did_wait(&self) -> bool {
        return self.began.get().is_some();
    }

    /// Plant a hook a control runs once at the first try of this wait.
    #[cfg(test)]
    pub(crate) fn with_wait_hook(
        self,
        hook: Box<dyn FnOnce() + Send>,
    ) -> TheWaitForAHolderToLeave {
        self.on_first_wait.set(Some(hook));
        return self;
    }

    /// What:
    ///  The wait of a removal a person typed.
    ///  The while is the longest measured time a passing holder took to let go by itself on this host
    ///  (`LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT`,
    ///  measured on holders of a lock and not of a mount,
    ///  since no measurement of a mount holder exists).
    /// Why:
    ///  A number from a measurement,
    ///  and not one somebody liked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const wait = TheWaitForAHolderToLeave.forATypedRemoval();
    /// ```
    pub(crate) fn for_a_typed_removal() -> TheWaitForAHolderToLeave {
        return TheWaitForAHolderToLeave::over(
            LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT,
            PAUSE_BETWEEN_TRIES,
        );
    }

    /// What:
    ///  The wait of an add that cannot yet throw away a copy it made,
    ///  as long and as patient as a typed removal's.
    ///  `..` after the named field takes every other field from the removal's value.
    /// Why:
    ///  One limit serves both commands,
    ///  and only the line that says the command waits differs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const wait = { ...TheWaitForAHolderToLeave.forATypedRemoval(), command: 'add' };
    /// ```
    pub(crate) fn for_an_add() -> TheWaitForAHolderToLeave {
        return TheWaitForAHolderToLeave {
            command: TheCommandThatWaits::Add,
            ..TheWaitForAHolderToLeave::for_a_typed_removal()
        };
    }

    /// What:
    ///  Whether the blocked step may be tried again,
    ///  after one pause.
    ///  The first call starts the while and says what is waited for.
    ///  `Cell` lets a shared reference change the stored end,
    ///  as any TS field can.
    /// Why:
    ///  One end for the whole removal keeps a holder that comes back from making the wait longer.
    ///  A kill during the pause leaves what a kill between the handler's answer and the cancellation left:
    ///  no plan,
    ///  the clone at its slot and claims of a process that ended,
    ///  which the next removal takes over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (now() >= (ends ??= startAndSay())) return false;
    /// await sleep(Math.min(pause, ends - now()));
    /// return true;
    /// ```
    pub(crate) fn another_try(
        &self,
        slot: &str,
        blocked_by: &str,
    ) -> bool {
        let now: Instant = Instant::now();
        let ends: Instant = match self.ends.get() {
            Some(ends) => ends,
            None => {
                let ends: Instant = now + self.span;
                self.ends.set(Some(ends));
                self.began.set(Some(now));
                ends
            }
        };
        let began: Instant = self.began.get().unwrap_or(now);
        #[cfg(test)]
        if let Some(hook) = self.on_first_wait.take() {
            hook();
        }
        if !self.announced.get() && now >= began + self.notice_after {
            self.announced.set(true);
            // What: `match` answers the warning's name and sentence for each command, a `switch` that covers all.
            // Why:  a removal cancels when the while ends, an add does not, and the own service's removal refuses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [code, line] = command === 'removal' ? [...] : [...];
            // ```
            let (code, line): (&str, String) = match self.command {
                TheCommandThatWaits::Removal => (
                    "worktreeRemovalWaits",
                    format!(
                        "the removal of `{slot}` is blocked, and is trying again for up to {} s before it cancels. Blocked by:\n{blocked_by}",
                        self.span.as_secs()
                    ),
                ),
                TheCommandThatWaits::Add => (
                    "worktreeAddWaits",
                    format!(
                        "the add of `{slot}` cannot yet throw away a copy it made, and is trying again for up to {} s before it finishes the worktree from that copy. Blocked by:\n{blocked_by}",
                        self.span.as_secs()
                    ),
                ),
                TheCommandThatWaits::OwnService => (
                    "worktreeRemovalWaits",
                    format!(
                        "the removal of `{slot}` is still waiting for the wrapper's own commit service, which is {blocked_by}, and looks again every moment for up to {} s; after that it refuses and says the same command can be typed again",
                        self.span.as_secs()
                    ),
                ),
                TheCommandThatWaits::ChromapmWorker => (
                    "worktreeRemovalWaits",
                    format!(
                        "the removal of `{slot}` is still waiting for chromapm's worker in that folder, which is {blocked_by}, and looks again every moment for up to {} s; after that it refuses and says the same command can be typed again",
                        self.span.as_secs()
                    ),
                ),
                TheCommandThatWaits::ClaimHolder => (
                    "worktreeRemovalWaits",
                    format!(
                        "the removal of `{slot}` is waiting for a removal of the same slot to end: {blocked_by}, and looks again every moment for up to {} s; after that it refuses and says the same command can be typed again",
                        self.span.as_secs()
                    ),
                ),
            };
            warn(code, line.as_str());
        }
        if now >= ends {
            return false;
        }
        // What: the pause as a job of the async runtime, which this function waits for.
        // Why:  a sleeping clock would hold the thread, and a runtime that cannot run ends the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(Math.min(pause, ends - now));
        // ```
        let pause: Duration = self.pause.min(ends - now);
        return run_on_runtime(async move { tokio::time::sleep(pause).await }).is_ok();
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "waiting_for_a_holder_to_leave_tests.rs"]
mod tests;
