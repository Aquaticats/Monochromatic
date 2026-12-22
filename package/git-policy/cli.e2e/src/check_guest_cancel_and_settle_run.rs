//! What:
//!  The `run` step of the guest cancel-and-settle driver.
//! Why:
//!  The step pushes the wrapper snapshot,
//!  starts the detached build and arm scripts,
//!  waits and pulls their logs,
//!  and judges the arms' markers and skip lines.
//!  Shared guest execution and script helpers own every command and refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function run({ chosen }) { ... }
//! ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::cell::RefCell;
use std::path::Path;

use crate::check_guest_cancel_and_settle_scripts::{
    ARM_FINISH_MARGIN_MS,
    ARM_LOG,
    ARM_PULL_LOG,
    ARM_SHELL_LOG,
    ARM_TIMEOUT_MS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    SKIP_WORD,
    arm_script,
    build_script,
    expected_markers,
};

/// Start one detached guest script through the shared starters and shared-folder hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none' });
/// ```
fn start_detached<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<(), GuestScriptRefusal> {
    // Share the one runner and prepared-guest state across the three callbacks.
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(prepared);
    return start_detached_guest_script(
        chosen,
        script,
        log,
        timeout_milliseconds,
        GuestNameCheck::None,
        backend_words,
        |ensure_chosen: &GuestChosen, _words: &GuestScriptBackendWords| {
            // Make the shared folder once through the shared folder command hook.
            let mut runner_borrow = runner_cell.borrow_mut();
            let mut prepared_borrow = prepared_cell.borrow_mut();
            return ensure_guest_shared_folder(
                &mut **runner_borrow,
                &mut **prepared_borrow,
                backend,
                ensure_chosen,
            );
        },
        |request: &GuestStepCommandRequest| {
            // Run one required push step and keep its failed output.
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_required_step_command(&mut **runner_borrow, request);
        },
        |request: &GuestQuietCommandRequest| {
            // Run the detached launcher quietly and answer its status.
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **runner_borrow, request);
        },
    );
}

/// Pull one guest log and read its host copy through the shared pull helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pullGuestLog({ chosen, file, log, backend });
/// ```
fn pull_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    file: &str,
    log: &str,
) -> Result<String, GuestScriptRefusal> {
    // Share the runner across the pull step and the file-hold probe.
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    return pull_guest_log(
        chosen,
        file,
        log,
        backend_words,
        |request: &GuestStepCommandRequest| {
            // Run the logged pull step through the shared step command wrapper.
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_step_command(&mut **runner_borrow, request);
        },
        |request: &GuestQuietCommandRequest| {
            // Run the quiet file-hold probe through the shared quiet wrapper.
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **runner_borrow, request);
        },
    );
}

/// Wait for a detached script,
/// pull its log and judge its ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
/// ```
fn await_detached<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    log: &str,
    finish_timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // Use the shared completion seam over the real last-line and pull readers.
    return complete_detached_with_runner(
        runner,
        backend_words,
        chosen,
        log,
        finish_timeout_milliseconds,
    );
}

/// Push the snapshot,
/// run both detached scripts and check the pulled arm log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run({ chosen });
/// ```
pub fn run_guest_commands<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Push the repository-shaped snapshot the guest's build unpacks.
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    push_worktree_snapshot(runner, backend, &facts, package_root)?;
    // Build the library in the guest through the detached build script.
    let build_text: String = build_script();
    start_detached(
        runner,
        prepared,
        backend,
        backend_words,
        chosen,
        build_text.as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS,
    )?;
    let _build_log: String = await_detached(
        runner,
        backend_words,
        chosen,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
    )?;
    // Run the four arms inside the guest under its hostname.
    let hostname: String = backend_words.hostname_of(chosen.name.as_str());
    let arm_text: String = arm_script(hostname.as_str());
    start_detached(
        runner,
        prepared,
        backend,
        backend_words,
        chosen,
        arm_text.as_str(),
        ARM_SHELL_LOG,
        ARM_TIMEOUT_MS,
    )?;
    // Wait for the arm shell script and pull the arm log even on failure.
    let shell_result: Result<String, GuestScriptRefusal> = await_detached(
        runner,
        backend_words,
        chosen,
        ARM_SHELL_LOG,
        ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
    );
    if let Err(await_error) = shell_result {
        // A failed arm's own log is evidence, so the pull happens before rethrowing.
        let _pulled_on_failure: String =
            pull_log(runner, backend_words, chosen, ARM_LOG, ARM_PULL_LOG)?;
        return Err(await_error);
    }
    let pulled: String = pull_log(runner, backend_words, chosen, ARM_LOG, ARM_PULL_LOG)?;
    let markers: Vec<String> = expected_markers();
    require_markers(
        pulled.as_str(),
        markers.as_slice(),
        "the pulled arm log",
        "the guest ran an arm without performing it",
    )?;
    if holds_line_starting_with(pulled.as_str(), SKIP_WORD) {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled arm log holds a SKIPPED line, so an arm did not run",
        )));
    }
    return Ok(());
}
