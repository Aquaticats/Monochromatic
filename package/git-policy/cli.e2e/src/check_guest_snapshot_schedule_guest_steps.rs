//! What:
//!  The prepare,
//!  build and arm steps of the guest snapshot schedule driver.
//! Why:
//!  Prepare runs the recipe and the Sanoid install script,
//!  build pushes a worktree snapshot and runs the crate build script,
//!  and arm runs the coverage test inside the guest and judges its markers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function prepare({ chosen }) { ... }
//! async function build({ chosen }) { ... }
//! async function arm({ chosen }) { ... }
//! ```

/// Import the shared guest host command helpers.
/// What:
///     `recipe` runs one ZFS guest recipe step,
///     `push_worktree_snapshot` replaces the snapshot folder,
///     packs the wrapper tree and pushes the archive;
///     the sibling `host` runs one logged command.
/// Why:
///     These shared helpers own the command arrays and snapshot entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot, recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::{
    push_worktree_snapshot,
    recipe,
};
/// Import the program runner trait.
/// What:
///     `ProgramRunner` starts every guest step command;
///     the sibling `SupervisorProgramRunner` is its production implementation.
/// Why:
///     Every step here takes the injectable runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the arm log helper functions.
/// What:
///     `holds_line_starting_with` finds a line beginning with `SKIP`,
///     and `require_markers` refuses the first missing claim marker;
///     the sibling `missing_markers` returns the whole missing list.
/// Why:
///     A returned test binary that skipped or printed fewer claims is a failed run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
/// Import the chosen guest and refusal records.
/// What:
///     `GuestChosen` names the guest and log folder,
///     and `GuestScriptRefusal` carries a typed refusal;
///     the sibling `GuestFacts` is built inside by the environment helper.
/// Why:
///     The steps return the shared refusal channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every step answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The prepare,
///     build and arm steps report a refused command,
///     a skipping binary or a missing claim marker as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the arm log lacks CLAIM-1');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the fixed driver constants and script builders.
/// What:
///     The constants name the log files,
///     time bounds,
///     skip word,
///     green markers and scripts;
///     the sibling templates in other drivers carry different bounds.
/// Why:
///     Each step sends one exact script and timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './constants';
/// ```
use crate::check_guest_snapshot_schedule_constants::{
    ARM_LOG,
    ARM_TIMEOUT_MS,
    CRATE_BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    GREEN_MARKERS,
    SANOID_INSTALL_LOG,
    SANOID_INSTALL_TIMEOUT_MS,
    SKIP_WORD,
    arm_script,
    build_script,
    green_markers_owned,
    prepare_script,
};
/// Import the borrowed run context.
/// What:
///     `CheckGuestSnapshotScheduleRunContext` carries the backend,
///     package root and host environment;
///     the sibling stdout record is only needed by the arm step.
/// Why:
///     Each step reads its backend and environment from one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // backend, packageRoot and process.env are module-level.
/// ```
use crate::check_guest_snapshot_schedule_context::CheckGuestSnapshotScheduleRunContext;
/// Import the environment helpers that build provider-aware words and run one guest script.
/// What:
///     `backend_words_for_run` reads a virtual provider record when needed,
///     `facts_of_chosen` builds the host facts,
///     and `run_guest_script_with_provider_words` builds the hostname check,
///     runs `mvm exec`,
/// checks status and reads the log;
///     the sibling `run_guest_script` ignores the provider record.
/// Why:
///     Every script step needs the provider-aware command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guest } from './mvm-guest-script.ts';
/// ```
use crate::check_guest_snapshot_schedule_environment::{
    backend_words_for_run,
    facts_of_chosen,
    run_guest_script_with_provider_words,
};
/// Import the shared stdout writer used by the arm claim line.
/// What:
///     `CheckGuestSnapshotScheduleStdout` lets the arm step and lifecycle reporter share one ordered output stream;
///     the sibling `&mut dyn Write` cannot be borrowed twice.
/// Why:
///     The arm prints its claim count on success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(`sanoid coverage arm passed ${GREEN_MARKERS.length} claim(s)\n`);
/// ```
use crate::check_guest_snapshot_schedule_stdout::CheckGuestSnapshotScheduleStdout;

/// Import the standard `Write` trait bound for the stdout record.
/// What:
///     `Write` is the trait the shared stdout writer wraps;
///     the sibling `BufRead` covers input instead.
/// Why:
///     The arm step writes one success line through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// What:
///  Run the prepare step for one chosen guest.
///  `runner` starts the recipe and guest script commands,
///  `context` and `chosen` are borrowed for the step,
///  and the guest's install log text is discarded on success.
/// Why:
///  Preparing installs OpenZFS,
///  Rust and both Sanoid releases inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepare({ chosen }) { await recipe({ chosen, step: 'prepare' }); await guest({ chosen, script, log: 'guest-sanoid-install.log', timeoutMilliseconds: 600_000 }); }
/// ```
pub fn run_check_guest_snapshot_schedule_prepare_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    context: &CheckGuestSnapshotScheduleRunContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    // What: `facts` names the guest and log folder for the recipe step.
    // Why: The shared recipe helper takes `GuestFacts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts = facts_of_chosen(chosen);
    // What: Run the recipe's prepare step first.
    // Why: OpenZFS, Rust and nextest must exist before the install script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen: facts, step: 'prepare' });
    // ```
    recipe(runner, &facts, "prepare", &[], context.backend)?;
    // What: `words` are the provider-aware backend words for this guest.
    // Why: The install script checks the guest's own hostname first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let words = backend_words_for_run(context.backend, chosen.name.as_str(), context.environment);
    // What: `script` is the exact Sanoid install script.
    // Why: The guest runs this one script through `mvm exec`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let script: String = prepare_script();
    // What: Run the script and drop the returned log text.
    // Why: The driver only checks the `mvm exec` status here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await guest({ chosen, script, log: 'guest-sanoid-install.log', timeoutMilliseconds: 600_000 });
    // ```
    let _install_log: String = run_guest_script_with_provider_words(
        runner,
        &words,
        chosen,
        script.as_str(),
        SANOID_INSTALL_LOG,
        SANOID_INSTALL_TIMEOUT_MS,
    )?;
    return Ok(());
}

/// What:
///  Run the build step for one chosen guest.
///  `runner` starts the snapshot host commands and the guest build script,
///  `context` supplies the backend,
///  package root and environment,
///  and `chosen` names the guest and logs.
/// Why:
///  The guest builds the wrapper test binary from a snapshot of this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function build({ chosen }) { await pushWorktreeSnapshot({ chosen }); await guest({ chosen, script, log: 'guest-crate-build.log', timeoutMilliseconds: 2_400_000 }); }
/// ```
pub fn run_check_guest_snapshot_schedule_build_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    context: &CheckGuestSnapshotScheduleRunContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    // What: `facts` holds the guest name and log folder.
    // Why: Snapshot and script helpers name the same guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts = facts_of_chosen(chosen);
    // What: Replace the snapshot folder, pack it and push it into the guest.
    // Why: The guest unpacks `/root/subject.tar.gz` in its build script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await pushWorktreeSnapshot({ chosen: facts });
    // ```
    push_worktree_snapshot(runner, context.backend, &facts, context.package_root)?;
    // What: `words` are the provider-aware backend words for this guest.
    // Why: The build script also checks the guest's hostname first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let words = backend_words_for_run(context.backend, chosen.name.as_str(), context.environment);
    // What: `script` is the exact crate build script.
    // Why: The guest runs this one script through `mvm exec`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let script: String = build_script();
    // What: Run the script and drop the returned log text.
    // Why: The driver only checks the `mvm exec` status here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await guest({ chosen, script, log: 'guest-crate-build.log', timeoutMilliseconds: 2_400_000 });
    // ```
    let _build_log: String = run_guest_script_with_provider_words(
        runner,
        &words,
        chosen,
        script.as_str(),
        CRATE_BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS,
    )?;
    return Ok(());
}

/// What:
///  Run the arm step for one chosen guest and print its claim count on success.
///  `runner` starts the guest arm script,
///  `context` supplies the backend and environment,
///  `chosen` names the guest and log folder,
///  `stdout` receives the success line.
/// Why:
///  The arm's printed markers prove every Sanoid claim ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function arm({ chosen }) {
///   const pulled = await guest({ chosen, script, log: 'guest-arm.log', timeoutMilliseconds: 1_200_000 });
///   if (holdsLineStartingWith({ text: pulled, word: 'SKIP' })) throw new GuestDriverError('the arm printed SKIP inside the guest: its variables did not reach it');
///   requireMarkers({ text: pulled, markers: GREEN_MARKERS, subject: "the arm's own output", because: 'the arm printed fewer claims than it must' });
///   process.stdout.write(`sanoid coverage arm passed ${GREEN_MARKERS.length} claim(s)\n`);
/// }
/// ```
pub fn run_check_guest_snapshot_schedule_arm_step<Runner: ProgramRunner, Writer: Write>(
    runner: &mut Runner,
    context: &CheckGuestSnapshotScheduleRunContext<'_>,
    chosen: &GuestChosen,
    stdout: &CheckGuestSnapshotScheduleStdout<'_, Writer>,
) -> Result<(), GuestScriptRefusal> {
    // What: `words` are the provider-aware backend words for this guest.
    // Why: The arm script exports this backend's hostname in the guest variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let words = backend_words_for_run(context.backend, chosen.name.as_str(), context.environment);
    // What: `hostname` is the guest's hostname under this backend.
    // Why: The arm's marker check names the guest it runs in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // backend.hostnameOf(chosen.name);
    // ```
    let hostname: String = words.hostname_of(chosen.name.as_str());
    // What: `script` is the exact arm script for this guest hostname.
    // Why: The guest runs this one script through `mvm exec`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let script: String = arm_script(hostname.as_str());
    // What: `pulled` is the log text the guest printed and the host pulled.
    // Why: The driver judges the arm from this text and not the exit status alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await guest({ chosen, script, log: 'guest-arm.log', timeoutMilliseconds: 1_200_000 });
    // ```
    let pulled: String = run_guest_script_with_provider_words(
        runner,
        &words,
        chosen,
        script.as_str(),
        ARM_LOG,
        ARM_TIMEOUT_MS,
    )?;
    // What: Check whether a line starts with the skip word.
    // Why: A test binary that skipped exits zero without measuring anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holdsLineStartingWith({ text: pulled, word: SKIP_WORD })) throw new GuestDriverError(...);
    // ```
    if holds_line_starting_with(pulled.as_str(), SKIP_WORD) {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the arm printed SKIP inside the guest: its variables did not reach it",
        )));
    }
    // What: `markers` owns the expected claim lines for the shared checker.
    // Why: `require_markers` takes a slice of owned strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers = GREEN_MARKERS;
    // ```
    let markers: Vec<String> = green_markers_owned();
    // What: Refuse the first missing marker in listed order.
    // Why: A missing claim means the arm did not perform what it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // requireMarkers({ text: pulled, markers, subject: "the arm's own output", because: 'the arm printed fewer claims than it must' });
    // ```
    require_markers(
        pulled.as_str(),
        markers.as_slice(),
        "the arm's own output",
        "the arm printed fewer claims than it must",
    )?;
    // What: `claim_line` reports how many claims the arm printed.
    // Why: A person watching the run sees the arm passed its marker check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = `sanoid coverage arm passed ${GREEN_MARKERS.length} claim(s)\n`;
    // ```
    let claim_line: String = format!(
        "sanoid coverage arm passed {} claim(s)\n",
        GREEN_MARKERS.len()
    );
    // What: Write the success line to standard output.
    // Why: The whole run's output includes the arm's passed line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write(line);
    // ```
    stdout.write_text(claim_line.as_str())?;
    return Ok(());
}
