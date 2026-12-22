//! What:
//!  The settling-command driver's run step:
//!  push the wrapper snapshot,
//!  build in the guest,
//!  run the arm,
//!  pull its log and judge it.
//! Why:
//!  This is the TypeScript driver's `run` body over the shared guest execution
//!  helpers and the injected program runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await pushWorktreeSnapshot({ chosen });
//! await startDetachedGuestScript({ ... });
//! await awaitDetachedGuestScript({ ... });
//! const pulled = await pullGuestLog({ ... });
//! requireMarkers({ text: pulled, markers: EXPECTED_MARKERS, ... });
//! ```

/// Import the shared guest execution and script helpers.
/// What:
///     The host command,
/// completion,
/// pull,
/// step command,
/// shared folder and
///     script text modules own every command array and refusal.
/// Why:
///     The run step composes them without duplicating their behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from './mvm-guest-host-command.ts';
/// import { awaitDetachedGuestScript, pullGuestLog } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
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

/// Import this driver's scripts,
/// constants and backend record.
/// What:
///     The build and arm scripts,
/// log names,
/// markers and backend hostname are
///     the driver's own fixed text.
/// Why:
///     The run step supplies them to the shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_scripts.ts'
/// ```
use crate::check_guest_settling_backend::CheckGuestSettlingBackend;
use crate::check_guest_settling_scripts::{
    ARM_FINISH_MARGIN_MS,
    ARM_LOG,
    ARM_SHELL_LOG,
    ARM_TIMEOUT_MS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    HOST_PULL_ARM_LOG,
    SKIP_WORD,
    arm_script,
    build_script,
    expected_markers,
};

/// Import `RefCell` for sharing one mutable runner across helper closures.
/// What:
///     `RefCell` gives interior mutable access while each closure keeps an
///     immutable capture.
/// Why:
///     Start and pull helpers take two or three closures over one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // one runner object shared by the closures
/// ```
use std::cell::RefCell;

/// Import `Path` for the checkout's package root.
/// What:
///     `Path` borrows the package root passed to the snapshot push.
/// Why:
///     The snapshot helper reads every wrapper crate below that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// A shared runner handle for the detached-script push and launch closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = ...; const ensure = () => runner.runStep(...);
/// ```
struct SettlingStepHandle<'runner, Runner: ProgramRunner> {
    /// The runner borrowed for one helper call at a time.
    runner: RefCell<&'runner mut Runner>,
    /// The shared-folder preparation state.
    prepared: RefCell<&'runner mut PreparedGuests>,
}

impl<'runner, Runner: ProgramRunner> SettlingStepHandle<'runner, Runner> {
    /// Make the guest shared folder once,
    /// as the backend needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await ensureTheGuestSharedFolder({ chosen, backend });
    /// ```
    fn ensure_shared_folder(
        &self,
        backend: &GuestBackend,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // Borrow the runner and preparation state for this one ensure call.
        // Why: Both shared helpers are needed by the folder maker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await ensureTheGuestSharedFolder({ chosen, backend });
        // ```
        let mut runner = self.runner.borrow_mut();
        let mut prepared = self.prepared.borrow_mut();
        return ensure_guest_shared_folder(&mut **runner, &mut **prepared, backend, chosen);
    }

    /// Run one required step command through the shared refusal helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runRequiredStepCommand(request);
    /// ```
    fn run_required(
        &self,
        request: &GuestStepCommandRequest,
    ) -> Result<(), GuestScriptRefusal> {
        // Borrow the runner for one required step.
        // Why: A failed push keeps its output beside the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runRequiredStepCommand(request);
        // ```
        let mut runner = self.runner.borrow_mut();
        return run_required_step_command(&mut **runner, request);
    }

    /// Run one quiet step command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runQuietStepCommand(request);
    /// ```
    fn run_quiet(
        &self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Borrow the runner for one launcher command.
        // Why: The launcher prints nothing a run reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await runQuietStepCommand(request);
        // ```
        let mut runner = self.runner.borrow_mut();
        return run_quiet_step_command(&mut **runner, request);
    }
}

/// A shared runner handle for the direct arm-log pull closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = ...;
/// ```
struct SettlingRunStepHandle<'runner, Runner: ProgramRunner> {
    /// The runner borrowed for one pull or probe call at a time.
    runner: RefCell<&'runner mut Runner>,
}

impl<'runner, Runner: ProgramRunner> SettlingRunStepHandle<'runner, Runner> {
    /// Run one logged step command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runStepCommand(request);
    /// ```
    fn run_step(
        &self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Borrow the runner for one pull command.
        // Why: A failed pull writes its own log before the probe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await runStepCommand(request);
        // ```
        let mut runner = self.runner.borrow_mut();
        return runner.run_step(request);
    }

    /// Run one quiet step command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await runQuietStepCommand(request);
    /// ```
    fn run_quiet(
        &self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Borrow the runner for one file-hold probe.
        // Why: The probe status tells absence from a failed copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await runQuietStepCommand(request);
        // ```
        let mut runner = self.runner.borrow_mut();
        return run_quiet_step_command(&mut **runner, request);
    }
}

/// Start one detached guest script with shared-folder preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none' });
/// ```
fn start_settling_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    backend_record: &CheckGuestSettlingBackend,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<(), GuestScriptRefusal> {
    // Share the runner and preparation state across the three helper closures.
    // Why: Each push ensures the shared folder and starts the launcher.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none' });
    // ```
    let handle = SettlingStepHandle {
        runner: RefCell::new(runner),
        prepared: RefCell::new(prepared),
    };
    return start_detached_guest_script(
        chosen,
        script,
        log,
        timeout_milliseconds,
        GuestNameCheck::None,
        &backend_record.words,
        |call_chosen: &GuestChosen, _words: &GuestScriptBackendWords| {
            return handle.ensure_shared_folder(backend, call_chosen);
        },
        |request: &GuestStepCommandRequest| return handle.run_required(request),
        |request: &GuestQuietCommandRequest| return handle.run_quiet(request),
    );
}

/// Pull the arm's own log through the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
/// ```
fn pull_settling_arm_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend_record: &CheckGuestSettlingBackend,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    // Share the runner across pull and probe closures.
    // Why: A failed pull asks the guest whether it holds the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await pullGuestLog({ chosen, file: ARM_LOG, log: HOST_PULL_ARM_LOG });
    // ```
    let handle = SettlingRunStepHandle {
        runner: RefCell::new(runner),
    };
    return pull_guest_log(
        chosen,
        ARM_LOG,
        HOST_PULL_ARM_LOG,
        &backend_record.words,
        |request: &GuestStepCommandRequest| return handle.run_step(request),
        |request: &GuestQuietCommandRequest| return handle.run_quiet(request),
    );
}

/// Push the snapshot,
/// build the crate,
/// run the arm and judge its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run({ chosen });
/// ```
pub fn run_settling_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    backend_record: &CheckGuestSettlingBackend,
    chosen: &GuestChosen,
    package_root: &Path,
    prepared: &mut PreparedGuests,
) -> Result<(), GuestScriptRefusal> {
    // Push the wrapper snapshot into the guest's shared folder.
    // Why: The guest's build unpacks and builds that tarball.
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
    // Start and wait for the crate build script.
    // Why: The guest build runs detached under its own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script: build, log: BUILD_LOG, timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'none' });
    // await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
    // ```
    let build_text: String = build_script();
    start_settling_script(
        runner,
        prepared,
        backend,
        backend_record,
        chosen,
        build_text.as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS,
    )?;
    complete_detached_with_runner(
        runner,
        &backend_record.words,
        chosen,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
    )?;
    // Start and wait for the arm shell script.
    // Why: The arm script writes the arm log the host judges next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script: arm, log: ARM_SHELL_LOG, timeoutMilliseconds: ARM_TIMEOUT_MS, nameCheck: 'none' });
    // await awaitDetachedGuestScript({ chosen, log: ARM_SHELL_LOG, finishTimeoutMilliseconds: ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS });
    // ```
    let arm_text: String = arm_script(backend_record.hostname.as_str());
    start_settling_script(
        runner,
        prepared,
        backend,
        backend_record,
        chosen,
        arm_text.as_str(),
        ARM_SHELL_LOG,
        ARM_TIMEOUT_MS,
    )?;
    complete_detached_with_runner(
        runner,
        &backend_record.words,
        chosen,
        ARM_SHELL_LOG,
        ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
    )?;
    // Pull the arm's own test output log.
    // Why: The pulled log proves the arm performed every claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
    // ```
    let pulled: String = pull_settling_arm_log(runner, backend_record, chosen)?;
    // Refuse a log missing any expected marker.
    // Why: Missing markers mean the arm returned without performing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // requireMarkers({ text: pulled, markers: EXPECTED_MARKERS, subject: 'the pulled arm log', because: 'the guest ran the arm without performing it' });
    // ```
    let markers: Vec<String> = expected_markers();
    require_markers(
        pulled.as_str(),
        markers.as_slice(),
        "the pulled arm log",
        "the guest ran the arm without performing it",
    )?;
    // Refuse a log holding a line that starts with the skip word.
    // Why: A skipped arm is a run that measured nothing.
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
    return Ok(());
}
