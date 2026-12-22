//! What:
//!  The removal-lineage driver's `run` step:
//!  push the wrapper snapshot,
//!  start and await the detached crate build,
//!  start the detached arm script,
//!  catch its refusal,
//!  pull and judge the arm log,
//!  then report its own step refusal if the log showed no red arm.
//! Why:
//!  The build refusal stops the run,
//!  while an arm script refusal is held beside the pulled log so the log's
//!  missing lines and the step's own failure are reported in the captured order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function run({ chosen }): Promise<void> { ... }
//! ```

// What: The shared program runner, captured error and chosen guest record.
// Why: The work step uses the shared supervisor, refusal and guest types.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ProgramRunner } from './guest-execution-program-runner.ts';
// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

// What: The shared host command, completion, shared-folder and step helpers.
// Why: Every host interaction remains delegated to the existing guest operations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pushWorktreeSnapshot } from '../bin/mvm-guest-host-command.ts';
// import { startDetachedGuestScript } from '../bin/mvm-guest-detached-script-the-guest-log-files.ts';
// import { awaitDetachedGuestScript } from '../bin/mvm-guest-detached-script.ts';
// import { pullGuestLog } from '../bin/mvm-guest-detached-script-the-guest-log-files.ts';
// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    ensure_guest_shared_folder,
    execution_backend_words_of,
};
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
};
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

// What: The shared arm log checks and this group's script and driver values.
// Why: The run step uses one script text, one marker table and one log reader.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ARM_LOG, SKIP_WORD, armScript, buildScript } from './removal-lineage-proof-guest-arm-scripts.ts';
// import { holdsLineStartingWith } from '../bin/mvm-guest-arm-log.ts';
// import { requireTheArmsLines } from './removal-lineage-proof-guest-arms-fixture.ts';
// ```
use crate::check_guest_removal_lineage_arm_log::require_the_arms_lines;
use crate::check_guest_removal_lineage_arm_scripts::{
    ARM_LOG,
    SKIP_WORD,
    arm_script,
    build_script,
};
use crate::check_guest_removal_lineage_driver::{
    ARM_FINISH_MARGIN_MS,
    ARM_SHELL_LOG,
    ARM_TIMEOUT_MS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    HOST_PULL_ARM_LOG,
};
use git_policy_cli_container_tests::guest_script_arm_log::holds_line_starting_with;

// What: Interior mutability so several closures share one mutable runner.
// Why: The shared start, ensure, required and quiet helpers each borrow the runner.
//
// In TS you'd write (pseudocode):
// ```ts
// const runner = ...;
// ```
use std::cell::RefCell;
use std::path::Path;

/// Push the snapshot and run both detached guest scripts for this run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run({ chosen }): Promise<void>;
/// ```
pub fn run_guest_removal_lineage_work<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    hostname: &str,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Push the checkout archive before any guest script is written.
    // Why: The guest build unpacks `/mnt/shared/subject.tar.gz` that this push creates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await pushWorktreeSnapshot({ chosen });
    // ```
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    push_worktree_snapshot(runner, backend, &facts, package_root)?;
    // Derive the smaller backend words record used by script helpers.
    // Why: Detached start, completion and pull take that shared record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = backend;
    // ```
    let words: GuestScriptBackendWords = execution_backend_words_of(backend);
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(prepared);
    // Start the detached crate build with no name check.
    // Why: The driver names the guest on every mvm command and the build runs as root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script: buildScript(), log: 'removal-lineage-build.log', timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'none' });
    // ```
    {
        // Borrow the shared cells in each callback so one runner serves every command.
        // Why: startDetachedGuestScript accepts three separate closures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // startDetachedGuestScript({ ... });
        // ```
        let build_script_text: String = build_script();
        let ensure = |guest: &GuestChosen,
                      _backend_words: &GuestScriptBackendWords|
         -> Result<(), GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            let mut prepared_borrow = prepared_cell.borrow_mut();
            return ensure_guest_shared_folder(
                &mut **runner_borrow,
                &mut **prepared_borrow,
                backend,
                guest,
            );
        };
        let run_required = |request: &GuestStepCommandRequest| -> Result<(), GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_required_step_command(&mut **runner_borrow, request);
        };
        let run_quiet = |request: &GuestQuietCommandRequest| -> Result<i32, GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **runner_borrow, request);
        };
        start_detached_guest_script(
            chosen,
            build_script_text.as_str(),
            BUILD_LOG,
            CRATE_BUILD_TIMEOUT_MS,
            GuestNameCheck::None,
            &words,
            ensure,
            run_required,
            run_quiet,
        )?;
    }
    // Wait for the build status line and pull its log; a failure stops the run here.
    // Why: The arm script cannot be built until this detached build has ended zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await awaitDetachedGuestScript({ chosen, log: 'removal-lineage-build.log', finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
    // ```
    {
        let mut runner_borrow = runner_cell.borrow_mut();
        let _built: String = complete_detached_with_runner(
            &mut **runner_borrow,
            &words,
            chosen,
            BUILD_LOG,
            CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
        )?;
    }
    // Start the detached arm script with the guest hostname baked into its data.
    // Why: The arms compare their hostname and the script exports the backend's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script: armScript({ name: hostname }), log: 'removal-lineage-arm-shell.log', timeoutMilliseconds: ARM_TIMEOUT_MS, nameCheck: 'none' });
    // ```
    {
        let arm_script_text: String = arm_script(hostname);
        let ensure = |guest: &GuestChosen,
                      _backend_words: &GuestScriptBackendWords|
         -> Result<(), GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            let mut prepared_borrow = prepared_cell.borrow_mut();
            return ensure_guest_shared_folder(
                &mut **runner_borrow,
                &mut **prepared_borrow,
                backend,
                guest,
            );
        };
        let run_required = |request: &GuestStepCommandRequest| -> Result<(), GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_required_step_command(&mut **runner_borrow, request);
        };
        let run_quiet = |request: &GuestQuietCommandRequest| -> Result<i32, GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **runner_borrow, request);
        };
        start_detached_guest_script(
            chosen,
            arm_script_text.as_str(),
            ARM_SHELL_LOG,
            ARM_TIMEOUT_MS,
            GuestNameCheck::None,
            &words,
            ensure,
            run_required,
            run_quiet,
        )?;
    }
    // Wait for the arm shell script and keep its refusal without returning yet.
    // Why: The pulled arm log decides which refusal a person reads first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepRefusals = await theArmsStepRefusals({ chosen });
    // ```
    let step_end: Result<String, GuestScriptRefusal> = {
        let mut runner_borrow = runner_cell.borrow_mut();
        complete_detached_with_runner(
            &mut **runner_borrow,
            &words,
            chosen,
            ARM_SHELL_LOG,
            ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
        )
    };
    // Pull the arm's own log beside the shell log.
    // Why: The arm markers and nextest statuses live in this file, not the shell capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
    // ```
    let pulled: String = {
        let pull_step = |request: &GuestStepCommandRequest| -> Result<i32, GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_step_command(&mut **runner_borrow, request);
        };
        let pull_quiet = |request: &GuestQuietCommandRequest| -> Result<i32, GuestScriptRefusal> {
            let mut runner_borrow = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **runner_borrow, request);
        };
        pull_guest_log(
            chosen,
            ARM_LOG,
            HOST_PULL_ARM_LOG,
            &words,
            pull_step,
            pull_quiet,
        )?
    };
    // Refuse a log holding the skip word before reading any arm line.
    // Why: A test binary that returned without running is its own defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holdsLineStartingWith({ text: pulled, word: SKIP_WORD })) throw new GuestDriverError('the pulled arm log holds a SKIPPED line, so the arm did not run');
    // ```
    if holds_line_starting_with(pulled.as_str(), SKIP_WORD) {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled arm log holds a SKIPPED line, so the arm did not run",
        )));
    }
    // Read the arm markers and nextest statuses, refusing any red arm.
    // Why: This refusal names every missing or failed arm before a step refusal is thrown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // requireTheArmsLines({ log: pulled });
    // ```
    require_the_arms_lines(pulled.as_str())?;
    // Throw the held arm-step refusal only after the log itself passed.
    // Why: A red arm log explains the failure before a bare step status does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [stepRefusal] = stepRefusals;
    // if (stepRefusal !== undefined) throw stepRefusal;
    // ```
    return match step_end {
        Ok(_output) => Ok(()),
        Err(refusal) => Err(refusal),
    };
}
