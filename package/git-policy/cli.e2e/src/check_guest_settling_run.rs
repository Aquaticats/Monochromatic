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
/// shared folder and script text modules own every command array and refusal.
/// Why:
///     The run step composes them without duplicating their behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from './mvm-guest-host-command.ts';
/// import { awaitDetachedGuestScript, pullGuestLog } from './mvm-guest-detached-script.ts';
/// ```
/// Import the shared detached-script completion.
/// What:
///     `complete_detached_with_runner` waits for one detached script's status line through the runner and pulls its log.
/// Why:
///     The run step waits that way for the guest build and for the arm shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// Import the shared shared-folder preparation.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once and records the guest in `PreparedGuests`.
/// Why:
///     `SettlingStepHandle` calls it through the closure the detached start receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen, backend });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the shared snapshot push.
/// What:
///     `push_worktree_snapshot(runner, backend, facts, packageRoot)` archives the package folder and pushes it into the
///     guest's shared folder.
/// Why:
///     The run step pushes the snapshot the guest build unpacks before either detached script starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushWorktreeSnapshot({ chosen });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The run step and its two handle types are generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared step runners the closure handles call.
/// What:
///     `run_required_step_command` and `run_quiet_step_command` wrap the runner with their log and failure behaviour.
/// Why:
///     `SettlingStepHandle`'s `run_required` and `run_quiet` call them through the detached start's closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The run step takes the resolved backend to build its script words and shared-folder command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the guest facts record the snapshot push takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     The run step builds one from the chosen guest for the shared push helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared pulled-log scans.
/// What:
///     `holds_line_starting_with` tests a line's first word,
///     and `require_markers` refuses a log naming the first marker it lacks.
/// Why:
///     The run step refuses a pulled arm log with a `SKIPPED` line and requires every expected marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     The run step builds one from the backend and passes it to the detached start and pull helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The run step takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared guest-log pull.
/// What:
///     `pull_guest_log(chosen, file, log, words, runStep, runQuiet)` copies one guest log and probes an absent pull.
/// Why:
///     The run step pulls the arm log through it to judge its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullGuestLog } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
/// Import the shared detached guest script starter.
/// What:
///     `start_detached_guest_script` writes and pushes a detached script's files,
///     prepares the share through the callbacks and starts the launcher.
/// Why:
///     The run step starts its build and arm scripts detached through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the typed refusal the run step and its handles answer with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every helper here answers it,
///     so a refused command,
///     script or missing marker keeps its class and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled arm log holds a SKIPPED line, so the arm did not run');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the choice of whether a started script's hostname check runs.
/// What:
///     `GuestNameCheck::None` puts no hostname check in either script file.
/// Why:
///     Both settling-command detached scripts carry no hostname check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameCheck: 'none'
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     The run step hands its caller's preparation state to the detached start and pull helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the two request records the runner closures take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     The run step's handles take one type each to hand the shared start and pull helpers their closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// Import this driver's scripts,
/// constants and backend record.
/// What:
///     The build and arm scripts,
/// log names,
/// markers and backend hostname are the driver's own fixed text.
/// Why:
///     The run step supplies them to the shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_scripts.ts'
/// ```
use crate::check_guest_settling_backend::CheckGuestSettlingBackend;
/// Import this driver's script builders,
/// markers,
/// logs and bounds.
/// What:
///     `build_script()` and `arm_script(hostname)` are the two guest scripts;
///     `expected_markers()` answers the arm's expected marker lines;
///     `BUILD_LOG`,
///     `ARM_SHELL_LOG`,
///     `ARM_LOG` and `HOST_PULL_ARM_LOG` are the four logs;
///     `CRATE_BUILD_TIMEOUT_MS` and `ARM_TIMEOUT_MS` are the two bounds and the finish margins extend the host waits;
///     and `SKIP_WORD` is the returning-test word.
/// Why:
///     The run step starts those scripts with those names and bounds and judges their logs from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_FINISH_MARGIN_MS, ARM_LOG, ARM_SHELL_LOG, ARM_TIMEOUT_MS, BUILD_FINISH_MARGIN_MS, BUILD_LOG, CRATE_BUILD_TIMEOUT_MS, HOST_PULL_ARM_LOG, SKIP_WORD, armScript, buildScript, expectedMarkers } from './check-guest-settling-scripts.ts';
/// ```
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
///     `RefCell` gives interior mutable access while each closure keeps an immutable capture.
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

/// What:
///     `impl<'runner, Runner: ProgramRunner> SettlingStepHandle<'runner, Runner>` gives the shared handle its three closure
///     methods:
///     `ensure_shared_folder`,
///     `run_required` and `run_quiet`,
///     each borrowing the runner and preparation cell for one call.
/// Why:
///     The shared detached start takes those three closures over one runner,
///     and the handler lets them borrow it one at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SettlingStepHandle { ensureSharedFolder(...) {} runRequired(req) {} runQuiet(req) {} }
/// ```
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

/// What:
///     `impl<'runner, Runner: ProgramRunner> SettlingRunStepHandle<'runner, Runner>` gives the pull handle its two closure
///     methods `run_step` and `run_quiet`,
///     each borrowing the runner cell for one call.
/// Why:
///     `pull_guest_log` takes a logged command closure and a quiet probe closure,
///     and both borrow the one runner borrowed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SettlingRunStepHandle { runStep(req) {} runQuiet(req) {} }
/// ```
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
