//! What:
//!  Completion of a detached guest script through the run's real `mvm` last-line and pull readers.
//! Why:
//!  The completion state machine is shared and pure;
//!  this seam wires its two readers to one injectable program runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
//! ```

/// Import the seam that wires the shared detached-completion state machine to one program runner.
use crate::guest_execution_guest_cli_hooks::complete_detached_guest_script;
/// Import the injectable runner trait whose logged,
/// quiet and host methods the two reader closures share here.
use crate::guest_execution_program_runner::ProgramRunner;
/// Import the backend words record that tells whether the shared folder is mounted for this backend.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest record naming the guest,
/// log folder and backend a detached run belongs to.
use crate::guest_script_chosen_run::GuestChosen;
/// Import both real readers:
/// one asks the guest for its log's last line,
/// the other pulls the log out of the guest.
use crate::guest_script_detached_log_files::{
    last_line_from_the_guest,
    pull_guest_log,
};
/// Import the guest driver refusal type the completion step answers on failure.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the three request records the runner handle's methods pass through to the runner.
use git_policy_rented_try::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import the wall clock the last-line reader stamps a missing-machine answer with.
use crate::remote_branch_options::system_now_milliseconds;

/// A shared mutable runner behind interior mutability for two reader closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner; const lastLine = () => runner; const pull = () => runner;
/// ```
struct RunnerHandle<'runner, Runner: ProgramRunner> {
    /// The borrowed runner,
    /// mutably available to each call.
    inner: std::cell::RefCell<&'runner mut Runner>,
}

/// Hands the one borrowed runner to the completion closure through interior mutability,
/// so both readers can lend it to a call alone.
impl<'runner, Runner: ProgramRunner> RunnerHandle<'runner, Runner> {
    /// Run one logged step through the runner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runner.runStep(request);
    /// ```
    fn run_step(
        &self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Borrow the runner for this call alone.
        // Why: The two reader closures share one handle without borrowing each other.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await this.runner.runStep(request);
        // ```
        let mut borrowed = self.inner.borrow_mut();
        return borrowed.run_step(request);
    }

    /// Run one quiet step through the runner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runner.runQuiet(request);
    /// ```
    fn run_quiet(
        &self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Borrow the runner for this call alone.
        // Why: The file-hold probe runs through the same runner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await this.runner.runQuiet(request);
        // ```
        let mut borrowed = self.inner.borrow_mut();
        return borrowed.run_quiet(request);
    }

    /// Run one host query through the runner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runner.runHost(request);
    /// ```
    fn run_host(
        &self,
        request: &GuestHostCommandRequest,
    ) -> Result<crate::guest_execution_program_runner::GuestHostCommandOutcome, GuestScriptRefusal>
    {
        // Borrow the runner for this call alone.
        // Why: The last-line reader asks the guest through a host command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await this.runner.runHost(request);
        // ```
        let mut borrowed = self.inner.borrow_mut();
        return borrowed.run_host(request);
    }
}

/// Complete one detached guest script through the run's real `mvm` readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
/// ```
pub fn complete_detached_with_runner<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    log: &str,
    finish_timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // Build the real last-line and pull readers over one shared runner handle.
    // Why: Completion can ask the guest for its last line and pull its log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine: lastLineFromTheGuest, pull: pullGuestLog });
    // ```
    let handle = RunnerHandle {
        inner: std::cell::RefCell::new(runner),
    };
    let last_line = |call_chosen: &GuestChosen, file: &str| {
        // Ask the guest for the log's last line through one host query.
        // Why: The tail command runs over `mvm exec` and reads stdout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await lastLineFromTheGuest({ chosen: callChosen, file, backend });
        // ```
        let mut now = system_now_milliseconds;
        return last_line_from_the_guest(
            call_chosen,
            file,
            backend_words,
            |request: &GuestHostCommandRequest| return handle.run_host(request),
            &mut now,
        );
    };
    let pull = |call_chosen: &GuestChosen, file: &str, pull_log: &str| {
        // Pull the log with `mvm pull` and probe the guest if the copy failed.
        // Why: A log the guest never wrote answers empty text, while a failed copy refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await pullGuestLog({ chosen: callChosen, file, log: pullLog, backend });
        // ```
        return pull_guest_log(
            call_chosen,
            file,
            pull_log,
            backend_words,
            |request: &GuestStepCommandRequest| return handle.run_step(request),
            |request: &GuestQuietCommandRequest| return handle.run_quiet(request),
        );
    };
    return complete_detached_guest_script(
        chosen,
        log,
        finish_timeout_milliseconds,
        last_line,
        pull,
    );
}
