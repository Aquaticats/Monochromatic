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
/// Import the waiter that reads a detached script's last status line.
///
/// What:
///     `complete_detached_with_runner` waits for a detached script through the injected runner
///     and reads its completion status from its hosted status line;
///     its sibling polling the guest by hand would repeat the shared waiting rules.
/// Why:
///     `await_detached` hands its wait and status reading to this shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { completeDetachedWithRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// Import the shared helper that makes the guest's shared folder once.
///
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder through `PreparedGuests`;
///     its sibling writing the folder command here would repeat the shared rules.
/// Why:
///     `start_detached` passes it as the shared-folder callback of the starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureGuestSharedFolder } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the snapshot pusher that copies the checkout into the guest.
///
/// What:
///     `push_worktree_snapshot` archives the worktree at the package folder and hands it to the guest's shared folder;
///     its sibling running a host copy would need the guest's filesystem present on the host.
/// Why:
///     the run step builds the pushed checkout inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
/// Import the injectable process boundary the step commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the run step untestable without a guest.
/// Why:
///     every helper here takes a runner and borrows it into the shared callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the visible,
/// required and quiet step command wrappers.
///
/// What:
///     `run_step_command` runs one logged step command and refuses a nonzero exit,
///     `run_required_step_command` runs one that must succeed and keeps its output on failure,
///     and `run_quiet_step_command` runs one whose output stays off the terminal;
///     their sibling calling the process directly would skip the shared step logs.
/// Why:
///     the push,
///     launcher and pull callbacks hand their commands to these wrappers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   runQuietStepCommand, runRequiredStepCommand, runStepCommand,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
};
/// Import the resolved backend record this run drives.
///
/// What:
///     `GuestBackend` holds the chosen backend's record;
///     its sibling the smaller script words record carries no backend record for the shared folder step.
/// Why:
///     the shared folder callback reads the backend record from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the record of a guest's name and log folder.
///
/// What:
///     `GuestFacts` holds the guest's `mvm` name and the host log folder its commands write to;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the snapshot push reads the guest facts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the two checks the pulled arm log is judged by.
///
/// What:
///     `holds_line_starting_with` says whether any line starts with a given word,
///     and `require_markers` refuses a log that lacks an expected line;
///     their sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the pulled arm log must hold its markers and must not hold a `SKIPPED` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
/// Import the smaller backend-words record the script helpers consume.
///
/// What:
///     `GuestScriptBackendWords` holds the `mvm` argument words,
///     the guest shared folder and the hostname rule of the chosen backend;
///     its sibling the full `GuestBackend` carries record fields the scripts never read.
/// Why:
///     the detached starters and waiters here read the backend words from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptBackendWords } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     every script helper and the snapshot push read the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared helper that pulls one guest log and reads its host copy.
///
/// What:
///     `pull_guest_log` runs the `mvm pull` step and reads the pulled file;
///     its sibling running `mvm pull` here would repeat the hold probe and step logging.
/// Why:
///     `pull_log` binds the shared puller to this file's runner callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullGuestLog } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
/// Import the shared starter of one detached guest script.
///
/// What:
///     `start_detached_guest_script` writes the script into the guest's shared folder and starts it detached;
///     its sibling waiting for the script here would hold the host command open.
/// Why:
///     `start_detached` hands the shared starter its runner callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the refusal type these steps answer on a failed step or a bad log.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the helpers' errors and the step's own refusals leave in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the choice of which guest script name check the starter runs.
///
/// What:
///     `GuestNameCheck` names the check the starter runs on the guest's script name (`None`,
///     `Launcher`);
///     its sibling a boolean flag would not name which check is chosen.
/// Why:
///     the detached build and arm scripts start with the `None` check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestNameCheck } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the shared-folder preparation state the detached starter hands on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each step would re-create the folder.
/// Why:
///     the detached starter makes the guest's shared folder only once through this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the request records the sharing step commands take.
///
/// What:
///     `GuestQuietCommandRequest` holds one command's program,
///     argument words and timeout for a quiet run,
///     and `GuestStepCommandRequest` the same for a logged required run;
///     their sibling loose arguments would lose the logged step record.
/// Why:
///     the closures handed to the shared helpers receive these request records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestQuietCommandRequest, GuestStepCommandRequest } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import the interior-mutability cell that lets several closures share one runner.
///
/// What:
///     `RefCell` is Rust's checked borrowed-value holder whose borrow is resolved at run time instead of compile time;
///     its sibling `&mut Runner` would refuse a second borrow while the first closure still holds it.
/// Why:
///     the shared helpers call back several times with one runner borrowed through this cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner: Runner = ...; // one mutable binding the callbacks close over
/// ```
use std::cell::RefCell;
/// Import the borrowed filesystem path type for the package folder.
///
/// What:
///     `Path` is a borrowed filesystem path whose owned sibling is `PathBuf`;
///     its sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the snapshot push only lends the package folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import this driver's script timings,
/// log names and expected markers.
/// What:
///     `ARM_FINISH_MARGIN_MS` and `BUILD_FINISH_MARGIN_MS` are the host's extra waits,
///     `ARM_LOG`,
/// `ARM_PULL_LOG`,
/// `ARM_SHELL_LOG` and `BUILD_LOG` are the log file names,
///     `ARM_TIMEOUT_MS` and `CRATE_BUILD_TIMEOUT_MS` the step bounds,
///     `SKIP_WORD` the word a skipped arm prints,
///     `arm_script` and `build_script` build the two guest scripts,
///     and `expected_markers` the lines the arm log must hold;
///     their sibling literals here would drift from the script helpers.
/// Why:
///     the run step starts both scripts,
///     pulls those logs and judges the arm log by those markers.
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
