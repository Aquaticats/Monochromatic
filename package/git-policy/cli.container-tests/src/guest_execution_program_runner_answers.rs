//! What:
//!  The host-query outcome record,
//!  its older answer conversion and the status and refusal mapping of one grouped step wait.
//! Why:
//!  Keeping these records and mappings beside the runner leaves each file inside the code-line budget,
//!  while callers still reach the outcome record through `guest_execution_program_runner`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type GateCommandOutcome = ...; function statusOfGroupedWait(waited, step, timeoutMilliseconds) { ... }
//! ```

/// Import the older answer record and the deadline refusal sentence.
use git_policy_rented_try::guest_script_step_ending::{
    GuestHostCommandAnswer,
    timeout_refusal,
};
/// Import the refusal used by every guest step helper.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the bounded wait result record.
use crate::guest_execution_program_runner_wait::StepEnd;
/// Import how a finished child ended.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome;

/// What:
///  What one host query printed,
///  how it ended and whether its bound stopped it.
///  `String` owns the two stream texts because the command's files are gone
///  after the wait,
///  and `Option<String>` keeps the absent start problem distinct.
/// Why:
///  `answerOfHostCommand` tells a failed start,
///  a failed exit and a timeout apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestHostCommandOutcome {
    /// The exit code,
    /// or minus one when signaled,
    /// timed out or never started.
    pub status: i32,
    /// What the command wrote to standard output.
    pub stdout: String,
    /// What the command wrote to standard error.
    pub stderr: String,
    /// Whether its bound stopped it instead of it ending by itself.
    pub timed_out: bool,
    /// Why it never ran when it never did.
    pub problem: Option<String>,
}

/// Converts the full host command outcome into the older answer record that carries only the status and standard output.
impl GuestHostCommandOutcome {
    /// The older answer record carrying only the status and standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ({ status: outcome.status, stdout: outcome.stdout });
    /// ```
    pub fn as_host_answer(&self) -> GuestHostCommandAnswer {
        // Copy the two fields the existing host-answer model carries.
        // Why: Existing detached log helpers take that smaller record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status: outcome.status, stdout: outcome.stdout };
        // ```
        return GuestHostCommandAnswer {
            status: self.status,
            stdout: self.stdout.clone(),
        };
    }
}

/// What:
///  One host command that could not be prepared or started,
///  in the outcome shape.
/// Why:
///  `answerOfHostCommand` reports a refused start as a problem rather than a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ status: -1, stdout: '', stderr: '', timedOut: false, problem });
/// ```
pub(super) fn host_problem_outcome(problem: String) -> GuestHostCommandOutcome {
    // Fill the answer with no streams and the start problem sentence.
    // Why: A caller telling a failed start from a timeout reads `problem`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: -1, stdout: '', stderr: '', timedOut: false, problem };
    // ```
    return GuestHostCommandOutcome {
        status: -1,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: false,
        problem: Some(problem),
    };
}

/// What:
///  The status or refusal of one grouped step wait.
/// Why:
///  A signal answers minus one,
///  an exit keeps its status,
///  a refused start is a plain refusal and an expired deadline is a `GuestDriverError` naming the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (outcome.kind === 'stopped') throw new GuestDriverError(deadline.refusal);
/// return outcome.status;
/// ```
pub(super) fn status_of_grouped_wait(
    waited: Result<StepEnd, std::io::Error>,
    step: &str,
    timeout_milliseconds: i64,
) -> Result<i32, GuestScriptRefusal> {
    // Match the wait's ending into the caller's status or refusal.
    // Why: A timeout must say the deadline expired instead of sharing signal minus one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return waited === 'timed-out' ? throwDeadline() : waited.status;
    // ```
    return match waited {
        Ok(StepEnd::Ended(ChildOutcome::Exited(code))) => Ok(code),
        Ok(StepEnd::Ended(ChildOutcome::Signaled(_signal))) => Ok(-1),
        Ok(StepEnd::TimedOut) => Err(GuestScriptRefusal::guest_driver(timeout_refusal(
            step,
            timeout_milliseconds,
        ))),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}
