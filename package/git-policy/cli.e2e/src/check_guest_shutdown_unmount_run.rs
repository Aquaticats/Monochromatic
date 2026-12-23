//! What:
//!  The shutdown-unmount driver's run step:
//!  its pool script,
//!  its detached scripts,
//!  its snapshot push and its pulled arm-log checks.
//! Why:
//!  This is the run half of `package/git-policy/cli/e2e/shutdown-unmount-guest.ts`,
//!  using the shared guest,
//!  script,
//!  completion,
//!  pull and arm-log operations.
//!  No real shutdown,
//!  mount,
//!  guest,
//!  VM or container service is contacted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function run({ chosen }) {
//!   await pushWorktreeSnapshot({ chosen });
//!   await guest({ chosen, script: poolScript(), log: 'guest-pool.log', timeoutMilliseconds: POOL_TIMEOUT_MS });
//!   await startDetachedGuestScript({ chosen, script: buildScript(), log: BUILD_LOG, timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'none' });
//!   await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
//!   await startDetachedGuestScript({ chosen, script: armScript({ name: chosen.name }), log: 'shutdown-unmount-arm-shell.log', timeoutMilliseconds: ARM_TIMEOUT_MS, nameCheck: 'none' });
//!   await awaitDetachedGuestScript({ chosen, log: 'shutdown-unmount-arm-shell.log', finishTimeoutMilliseconds: ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS });
//!   const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
//!   if (holdsLineStartingWith({ text: pulled, word: SKIP_WORD })) throw new GuestDriverError('the pulled arm log holds a SKIPPED line, so the arm did not run');
//!   requireMarkers({ text: pulled, markers: EXPECTED_MARKERS, subject: 'the pulled arm log', because: 'the guest ran the arm without performing it' });
//! }
//! ```

/// Import the backend type.
/// What:
///     `GuestBackend` owns the selected backend's `mvm` words,
///     root words and shared folder.
/// Why:
///     The snapshot push,
///     guest script and detached scripts all name the run's one backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;

/// Import the shared guest-script hooks.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once,
///     `run_guest_script` runs one script inside the guest and returns its log,
///     and `execution_backend_words_of` converts the backend record to the smaller script words.
/// Why:
///     The pool script and detached pushes bind to those shared step operations rather than rebuilding their commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// await ensureTheGuestSharedFolder({ chosen, backend });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    ensure_guest_shared_folder,
    execution_backend_words_of,
    run_guest_script,
};

/// Import the shared completion hook with the real `mvm` readers.
/// What:
///     `complete_detached_with_runner` waits for a detached script's status line,
///     pulls its log and refuses empty,
///     unfinished or nonzero endings.
/// Why:
///     The build and arm scripts are both awaited through this one shared state machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;

/// Import the shared snapshot push operation.
/// What:
///     `push_worktree_snapshot` copies the wrapper snapshot,
///     archives it and pushes it into the guest through the shared supervisor.
/// Why:
///     The run step copies the package-shaped snapshot before any guest command begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushWorktreeSnapshot({ chosen });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;

/// Import the injectable program runner.
/// What:
///     `ProgramRunner` is the shared boundary every step command runs through.
/// Why:
///     The run step owns no process call of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// Import the shared step and quiet command helpers.
/// What:
///     `run_required_step_command` and `run_quiet_step_command` start one step through a runner,
///     and `run_step_command` returns its status for the pull's absence probe.
/// Why:
///     The detached-script and pull closures use those shared command helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runRequiredStepCommand(request);
/// await runQuietStepCommand(request);
/// await runStepCommand(request);
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
};

/// Import the guest facts record.
/// What:
///     `GuestFacts` carries the guest name and log folder.
/// Why:
///     The snapshot push and the run body receive the smaller facts record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestFacts = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;

/// Import the arm-log questions.
/// What:
///     `holds_line_starting_with` checks for the skip word at a line start,
///     and `require_markers` refuses the first missing arm marker.
/// Why:
///     The pulled arm log is judged here so a returning or partial arm cannot pass as a completed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (holdsLineStartingWith({ text: pulled, word: SKIP_WORD })) throw new GuestDriverError(...);
/// requireMarkers({ text: pulled, markers, subject, because });
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};

/// Import the script backend words and chosen guest records.
/// What:
///     `GuestScriptBackendWords` carries the backend's script words,
///     and `GuestChosen` names the guest and its log folder.
/// Why:
///     The shared detached-script and pull helpers take those smaller typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder,
///     the pair the shared script helpers take.
/// Why:
///     The run's steps build one from the parsed options to name their guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestChosen = { name: string; logDir: string };
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the detached guest log pull helper and its request records.
/// What:
///     `pull_guest_log` copies one guest log with an absence probe,
///     and the request records are the typed commands the runner accepts.
/// Why:
///     The run step pulls the arm log directly after the arm's detached completion and applies its own marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
/// Import the two request records the detached start's callbacks take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     The run's steps write one closure over each record type to hand to the shared detached start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// Import the shared detached guest script starter.
/// What:
///     `start_detached_guest_script` writes and pushes a detached script's files,
///     prepares the share through the callbacks it is given and starts the launcher.
/// Why:
///     The run's build and arm steps start their long scripts detached through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none' });
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the detached-script start helper and its name-check choice.
/// What:
///     `start_detached_guest_script` writes and pushes the script files,
///     starts the launcher and refuses a failed start,
///     and `GuestNameCheck` chooses where its name check stands.
/// Why:
///     Both the build and arm scripts start detached with no name check,
///     as the TypeScript driver does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none' });
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;

/// Import the prepared-guests state for the shared-folder step.
/// What:
///     `PreparedGuests` remembers which guest names had their shared folder made in this process.
/// Why:
///     The two detached-script pushes of one run make the shared folder once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import the shared guest refusal record.
/// What:
///     `GuestScriptRefusal` carries the refusal class name and exact sentence.
/// Why:
///     The run step reports the captured refusal kind and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the TypeScript script constants and builders.
/// What:
///     The constants,
///     pool and arm scripts live in the sibling scripts module.
/// Why:
///     The run step uses the same log names,
///     markers,
///     pool and arm scripts the captured module exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG, BUILD_LOG, EXPECTED_MARKERS, SKIP_WORD, armScript, buildScript } from './shutdown-unmount-guest-scripts.ts';
/// ```
use crate::check_guest_shutdown_unmount_scripts::{
    ARM_LOG,
    BUILD_LOG,
    EXPECTED_MARKERS,
    OPENZFS_PREFIX,
    POOL,
    POOL_IMAGE_FOLDER,
    SKIP_WORD,
    arm_script,
    build_script,
};

/// Import owned cell wrappers for the two closures of one runner call.
/// What:
///     `RefCell` lets the start and pull closures borrow the one mutable runner in turn,
///     where each closure is called separately.
/// Why:
///     Rust cannot lend one mutable runner to several simultaneous closures,
///     but each closure runs to completion before the next starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner = sharedRunner;
/// const ensure = () => runner;
/// const runStep = () => runner;
/// ```
use std::cell::RefCell;

/// Import the borrowed package path type.
/// What:
///     `Path` borrows the package folder the snapshot push copies from.
/// Why:
///     A test can hand a disposable package-shaped tree without touching the checkout's sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// What:
///  Milliseconds the guest's crate build may take.
/// Why:
///  The reference driver bounds a hanging build well past the measured twenty-four to thirty-eight minute build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 5_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 5_400_000;

/// What:
///  Milliseconds the guest arm may take.
/// Why:
///  The arm runs one nextest filterset and the driver bounds it at twenty minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 1_200_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 1_200_000;

/// What:
///  Milliseconds the host waits past the build's bound for its status line.
/// Why:
///  The guest's own timeout fires first and needs time to write the line the host reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FINISH_MARGIN_MS = 180_000;
/// ```
pub const BUILD_FINISH_MARGIN_MS: i64 = 180_000;

/// What:
///  Milliseconds the host waits past the arm's bound for its status line.
/// Why:
///  The guest's own timeout fires first and needs time to write the line the host reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_FINISH_MARGIN_MS = 120_000;
/// ```
pub const ARM_FINISH_MARGIN_MS: i64 = 120_000;

/// What:
///  Milliseconds the guest's own pool step may take.
/// Why:
///  The file-backed pool is made before the detached build starts,
///  under this one bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL_TIMEOUT_MS = 600_000;
/// ```
pub const POOL_TIMEOUT_MS: i64 = 600_000;

/// What:
///  The log name the pool guest script writes.
/// Why:
///  The pool step runs as a logged `mvm exec` command and the name is pinned by the captured run cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'guest-pool.log'
/// ```
const POOL_LOG: &str = "guest-pool.log";

/// What:
///  The log name of the detached arm shell script's launcher output.
/// Why:
///  Both the detached start and its completion name this logical log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'shutdown-unmount-arm-shell.log'
/// ```
const ARM_SHELL_LOG: &str = "shutdown-unmount-arm-shell.log";

/// What:
///  The host log name of the final arm-log pull.
/// Why:
///  The captured run cases record this exact log file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'host-pull-arm.log'
/// ```
const HOST_PULL_ARM_LOG: &str = "host-pull-arm.log";

/// What:
///  The guest script that makes the file-backed pool before the arm runs.
/// Why:
///  The arm makes its own datasets and clones,
///  so this step only makes the pool and never places a dataset at a mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function poolScript(): string {
///   return [
///     'set -eu',
///     `mkdir --parents ${POOL_IMAGE_FOLDER}`,
///     `if ! ${OPENZFS_PREFIX}/sbin/zpool list -H -o name ${POOL} > /dev/null 2>&1; then`,
///     `  truncate --size 1G ${POOL_IMAGE_FOLDER}/pool.img`,
///     `  ${OPENZFS_PREFIX}/sbin/zpool create -f -O mountpoint=none ${POOL} ${POOL_IMAGE_FOLDER}/pool.img`,
///     'fi',
///   ].join('\n');
/// }
/// ```
pub fn pool_script() -> String {
    // Build the pool script lines in the captured order.
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("mkdir --parents {POOL_IMAGE_FOLDER}"),
        format!("if ! {OPENZFS_PREFIX}/sbin/zpool list -H -o name {POOL} > /dev/null 2>&1; then"),
        format!("  truncate --size 1G {POOL_IMAGE_FOLDER}/pool.img"),
        format!(
            "  {OPENZFS_PREFIX}/sbin/zpool create -f -O mountpoint=none {POOL} {POOL_IMAGE_FOLDER}/pool.img"
        ),
        String::from("fi"),
    ];
    return lines.join("\n");
}

/// What:
///  Start one detached guest script with the shared-folder and launcher operations.
/// Why:
///  Both script files are written and pushed through the one runner,
///  and the launcher's status decides whether the step file started at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'none', backend, ensure, runRequired, runQuiet });
/// ```
fn start_detached_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    prepared: &mut PreparedGuests,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<(), GuestScriptRefusal> {
    // Derive the smaller backend words record the shared script helpers take.
    let backend_words: GuestScriptBackendWords = execution_backend_words_of(backend);
    // Share the one runner and prepared state between the three closures.
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(prepared);
    let ensure = |call_chosen: &GuestChosen, _call_words: &GuestScriptBackendWords| {
        let mut runner_borrow = runner_cell.borrow_mut();
        let mut prepared_borrow = prepared_cell.borrow_mut();
        return ensure_guest_shared_folder(
            &mut **runner_borrow,
            &mut **prepared_borrow,
            backend,
            call_chosen,
        );
    };
    let run_required = |request: &GuestStepCommandRequest| {
        let mut runner_borrow = runner_cell.borrow_mut();
        return run_required_step_command(&mut **runner_borrow, request);
    };
    let run_quiet = |request: &GuestQuietCommandRequest| {
        let mut runner_borrow = runner_cell.borrow_mut();
        return run_quiet_step_command(&mut **runner_borrow, request);
    };
    return start_detached_guest_script(
        chosen,
        script,
        log,
        timeout_milliseconds,
        GuestNameCheck::None,
        &backend_words,
        ensure,
        run_required,
        run_quiet,
    );
}

/// What:
///  Pull one guest log into the run's log folder through the shared pull helper.
/// Why:
///  The pull distinguishes an absent guest log from a failed copy,
///  and the arm's pull happens outside the completion state machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await pullGuestLog({ chosen, file, log, backend });
/// ```
fn pull_log_with_runner<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend_words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    file: &str,
    log: &str,
) -> Result<String, GuestScriptRefusal> {
    // Share the one runner between the pull step and its absence probe.
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let run_step = |request: &GuestStepCommandRequest| {
        let mut runner_borrow = runner_cell.borrow_mut();
        return run_step_command(&mut **runner_borrow, request);
    };
    let run_quiet = |request: &GuestQuietCommandRequest| {
        let mut runner_borrow = runner_cell.borrow_mut();
        return run_quiet_step_command(&mut **runner_borrow, request);
    };
    return pull_guest_log(chosen, file, log, backend_words, run_step, run_quiet);
}

/// What:
///  Push the snapshot,
///  make the pool,
///  build the crate,
///  run the arm and judge its pulled log.
/// Why:
///  The run performs those steps in the captured order,
///  stopping at the first refusal and rejecting a skipped or incomplete arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run({ chosen }) {
///   await pushWorktreeSnapshot({ chosen });
///   await guest({ chosen, script: poolScript(), log: 'guest-pool.log', timeoutMilliseconds: POOL_TIMEOUT_MS });
///   await startDetachedGuestScript({ chosen, script: buildScript(), log: BUILD_LOG, timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'none' });
///   await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
///   await startDetachedGuestScript({ chosen, script: armScript({ name: chosen.name }), log: 'shutdown-unmount-arm-shell.log', timeoutMilliseconds: ARM_TIMEOUT_MS, nameCheck: 'none' });
///   await awaitDetachedGuestScript({ chosen, log: 'shutdown-unmount-arm-shell.log', finishTimeoutMilliseconds: ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS });
///   const pulled = await pullGuestLog({ chosen, file: ARM_LOG, log: 'host-pull-arm.log' });
///   if (holdsLineStartingWith({ text: pulled, word: SKIP_WORD })) throw new GuestDriverError('the pulled arm log holds a SKIPPED line, so the arm did not run');
///   requireMarkers({ text: pulled, markers: EXPECTED_MARKERS, subject: 'the pulled arm log', because: 'the guest ran the arm without performing it' });
/// }
/// ```
pub fn run<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Push the disposable snapshot before the guest commands begin.
    push_worktree_snapshot(runner, backend, chosen, package_root)?;
    // Convert the facts into the smaller chosen record used by the script helpers.
    let chosen_run: GuestChosen = GuestChosen {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    let backend_words: GuestScriptBackendWords = execution_backend_words_of(backend);
    // Run the pool script in the guest and read its log through the shared guest call.
    run_guest_script(
        runner,
        backend,
        &chosen_run,
        pool_script().as_str(),
        POOL_LOG,
        POOL_TIMEOUT_MS,
    )?;
    // Keep one shared-folder preparation state for the two detached scripts.
    let mut prepared: PreparedGuests = PreparedGuests::new();
    // Start the crate build detached and wait for its status line and log.
    start_detached_script(
        runner,
        backend,
        &chosen_run,
        &mut prepared,
        build_script().as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS,
    )?;
    complete_detached_with_runner(
        runner,
        &backend_words,
        &chosen_run,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
    )?;
    // Start the arm shell detached and wait for its status line and log.
    start_detached_script(
        runner,
        backend,
        &chosen_run,
        &mut prepared,
        arm_script(chosen.name.as_str()).as_str(),
        ARM_SHELL_LOG,
        ARM_TIMEOUT_MS,
    )?;
    complete_detached_with_runner(
        runner,
        &backend_words,
        &chosen_run,
        ARM_SHELL_LOG,
        ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
    )?;
    // Pull the arm's own log and reject a skipped or incomplete arm.
    let pulled: String = pull_log_with_runner(
        runner,
        &backend_words,
        &chosen_run,
        ARM_LOG,
        HOST_PULL_ARM_LOG,
    )?;
    if holds_line_starting_with(pulled.as_str(), SKIP_WORD) {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled arm log holds a SKIPPED line, so the arm did not run",
        )));
    }
    let markers: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    return require_markers(
        pulled.as_str(),
        markers.as_slice(),
        "the pulled arm log",
        "the guest ran the arm without performing it",
    );
}
