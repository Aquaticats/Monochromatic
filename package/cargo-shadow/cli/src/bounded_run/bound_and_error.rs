//! What:
//! What one bounded call is allowed and how it fails:
//! the bound it must finish within,
//! the name of what it runs and the command that runs it again,
//! and the error that says which of those was not met.
//! Why:
//! The owner's rule is that nothing waits forever,
//! so every call carries the time it may take,
//! and a failure after the program started must never read as an ordinary error:
//! `NotQuiescent` is the case a caller must not roll back under.
//! Split out of `bounded_run.rs`;
//! the two types are re-exported from there,
//! so their paths are unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bounded_run_bound_and_error.ts: interface Bound, type RunError
//! ```

/// What:
/// `use std::io;` imports the standard library's input/output module so this file can name it unqualified.
/// Why:
/// One variant of the error carries the I/O failure that ended the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an I/O failure is an ordinary thrown Error in TS
/// ```
use std::io;
/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// The bound is a span,
/// and the error names it when the call ran past it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// The bound of one run and the words an error uses.
#[derive(Clone, Debug)]
pub struct Bound {
    /// The longest the child may run.
    pub limit: Duration,
    /// What is running,
    /// for the error.
    pub what: String,
    /// The command to run again,
    /// for the error.
    pub rerun: String,
}

/// How a call's bound and the run's own stop of what it started become the deadline the
/// service manager is given for that call's scope.
impl Bound {
    /// What:
    /// `pub fn scope_runtime_max(&self) -> Duration` is the longest the scope of this call may stay active,
    /// as the manager counts it from the moment the scope was made.
    /// Why:
    /// The manager ends a scope that is still active then,
    /// so a scope a killed run or a lost notification left empty cannot live for ever;
    /// and a run that ends inside its own bound still ends first,
    /// because the deadline lies after the bound by the wait the run gives its own stop
    /// (`REAP_BOUND` for the killed child,
    /// `QUIESCE_BOUND` for the group to become empty).
    /// Both are the waits already spent at the end of every call,
    /// so no number is typed here and a change to either wait moves the deadline with it.
    /// What it is not:
    /// a bound on the stop.
    /// A stop whose members are all in an uninterruptible disk wait goes on past `QUIESCE_BOUND` to
    /// `STALL_CEILING` from its own start,
    /// which is 300 s and greater than the two waits this deadline adds (5 s each),
    /// so the manager's deadline can pass in the middle of that wait.
    /// Nothing is lost when it does:
    /// the deadline signals members this run has already killed,
    /// and the run's own refusal at the ceiling is what a person reads.
    /// `Duration::MAX` saturates instead of panicking,
    /// and the launcher clamps the property to what the manager's parser holds
    /// (`control_group.rs`):
    /// a call with no finite bound of its own today,
    /// and one added later gets the manager's largest deadline rather than none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scopeRuntimeMax(): number  // milliseconds
    /// ```
    pub fn scope_runtime_max(&self) -> Duration {
        // What:     `self.limit.saturating_add(REAP_BOUND).saturating_add(QUIESCE_BOUND)` adds the two waits.
        // Why:      A span that does not fit saturates rather than panicking, so the total stays a `Duration`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.limit + REAP_BOUND + QUIESCE_BOUND;
        // ```
        return self
            .limit
            .saturating_add(super::REAP_BOUND)
            .saturating_add(super::QUIESCE_BOUND);
    }
}

/// Why a bounded run did not produce output.
#[derive(Debug)]
pub enum RunError {
    /// The child could not be started or a system call failed.
    Io(
        /// The system error.
        io::Error,
    ),
    /// The bound passed;
    /// the child and everything it started were stopped.
    TimedOut {
        /// What was running.
        what: String,
        /// The bound.
        limit: Duration,
        /// The command to run again.
        rerun: String,
    },
    /// Something the child started could not be stopped or shown to be gone.
    NotQuiescent {
        /// What was running.
        what: String,
        /// What the stop could not show:
        /// how long it waited and what it was waiting for,
        /// with the state of every member that was left (issue 6528).
        shortfall: String,
    },
    /// The output could not be read to its end.
    IncompleteOutput {
        /// What was running.
        what: String,
    },
    /// The input could not be delivered to the end.
    IncompleteInput {
        /// What was running.
        what: String,
    },
    /// The route to a delegated control group was asked for and answered a path no scope can be made under while a job stands
    /// on the slice:
    /// the call stops rather than waiting for another unit's stop,
    /// before it runs the command it was asked to check,
    /// so no lockfile is changed.
    /// What it does not say:
    /// that nothing was asked of the manager.
    /// The discovery's own `systemctl --user start <slice>` was asked before this refusal,
    /// and the job it queued can still stand on the slice (`Low 1` of the alpha.19 read).
    RouteRefused {
        /// Why the route was refused,
        /// in the discovery's own words.
        reason: String,
    },
    /// One attempt at a run met a host whose scopes take no `RuntimeMaxSec=`,
    /// which is every systemd before 244:
    /// the launcher answered that refusal instead of becoming the program,
    /// so nothing of that attempt is the run's output.
    /// What answers it:
    /// the run itself,
    /// which keeps the refusal for the rest of the process and runs the command once more in a process group of its own,
    /// with one line naming the missing capability (`crate::bounded_run_deadline_refusal`).
    /// So this value says which attempt failed,
    /// and a caller of `output_within` sees it only if it asks one attempt by itself.
    TheDeadlineWasRefused {
        /// The missing capability,
        /// in words that name the property and quote the host's own answer.
        reason: String,
    },
}

/// The opening of the words a refused route leaves.
/// Why:
/// The words travel to a caller as text,
/// and one caller must stop the command for this failure where every other failure of a
/// cargo call only adds `--locked` (the install step).
/// The opening is what that caller recognises,
/// so it is written once here and beside the reading of it (`install_error`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUTE_REFUSED_OPENING = 'no delegated control group can be had now: '
/// ```
pub const ROUTE_REFUSED_OPENING: &str = "no delegated control group can be had now: ";

/// How the error reads to a person.
impl std::fmt::Display for RunError {
    /// What:
    /// `fn fmt(&self, formatter)` writes the error with what was running and what it means for the files.
    /// Why:
    /// The texts say only what is established:
    /// the command may have changed files before it was stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            RunError::Io(error) => write!(formatter, "{error}"),
            RunError::TimedOut {
                what,
                limit,
                rerun,
            } => write!(
                formatter,
                "{what} did not finish within {limit:?}; it and every process it started were stopped. It may have changed files before it was stopped; this tool did not restore or remove anything because of that. Run {rerun} again when it can finish"
            ),
            RunError::NotQuiescent {
                what,
                shortfall,
            } => write!(
                formatter,
                "{what} started a process that could not be stopped or shown to be gone, so files it may still write cannot be trusted; {shortfall}; this tool changed no file because of that"
            ),
            RunError::IncompleteOutput {
                what,
            } => write!(
                formatter,
                "the output of {what} could not be read to its end; the partial output was discarded"
            ),
            RunError::IncompleteInput {
                what,
            } => write!(
                formatter,
                "{what} did not take all of its input, so its answer is not trusted"
            ),
            RunError::RouteRefused {
                reason,
            } => write!(
                formatter,
                "{ROUTE_REFUSED_OPENING}{reason}; this call ran none of your command and left the lockfiles as it found them"
            ),
            // What:     `RunError::TheDeadlineWasRefused { reason }` writes the missing capability and the one fact a person needs
            //           about their command: it did not run.
            // Why:      The words are read only where one attempt is reported by itself, and a person reading them must not think
            //           a program of theirs ran inside a scope that was refused.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'TheDeadlineWasRefused': return `${reason}; none of your command ran in that scope`
            // ```
            RunError::TheDeadlineWasRefused {
                reason,
            } => write!(
                formatter,
                "a scope carrying this run's deadline was refused, so none of the command ran in it: {reason}"
            ),
        };
    }
}
