//! What:
//!  The propagation guest driver's build and arm work inside the guest.
//! Why:
//!  Both scripts run detached over the shared guest operations,
//!  and the whole-run lifecycle calls the same two work functions.

/// Import the resolved backend target record.
/// What:
///     `AdoptionGuestTarget` pairs a `GuestBackend` with the guest-name words and hostname rule.
/// Why:
///     Every function here takes one to build its `mvm` words and shared-folder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the detached-step and log-pull helpers of the adoption driver.
/// What:
///     `detached_step` starts a long guest script detached and waits for its status line;
///     `pull_log(runner, target, chosen, guestFile, hostLog)` pulls one guest log into the host log folder and answers
///     its text.
/// Why:
///     `build_in_guest` and `run_arm` start their scripts through the first,
///     and `run_arm` pulls its marker log through the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, pullLog } from './detached-step.ts';
/// ```
use crate::check_guest_adoption_detached::{
    detached_step,
    pull_log,
};
/// Import the arm's own bound.
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` is the milliseconds one guest arm may take,
///     shared with the adoption fixture.
/// Why:
///     `run_arm` runs its detached arm script under that bound and adds the finish margin for the host wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MILLISECONDS } from './adoption-guest-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::ARM_TIMEOUT_MILLISECONDS;
/// Import the propagation driver's log names,
/// bounds and expected marker list.
/// What:
///     `BUILD_LOG` and `ARM_RUN_LOG` are the guest logs `build_in_guest` and `run_arm` clear before each start;
///     `ARM_LOG` is the arm's own marker log and `PULL_ARM_LOG` the host's copy of it;
///     `BUILD_TIMEOUT_MILLISECONDS`,
///     `BUILD_FINISH_TIMEOUT_MILLISECONDS`,
///     `ARM_FINISH_TIMEOUT_MILLISECONDS` bound those waits;
///     and `expected_markers` answers the arm's expected marker lines as owned strings.
/// Why:
///     Each step names its logs and bounds from these constants,
///     and `run_arm` requires the markers through that function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_FINISH_TIMEOUT_MILLISECONDS, ARM_LOG, ARM_RUN_LOG, BUILD_FINISH_TIMEOUT_MILLISECONDS, BUILD_LOG, BUILD_TIMEOUT_MILLISECONDS, PULL_ARM_LOG, expectedMarkers } from './check-guest-propagation-fixture.ts';
/// ```
use crate::check_guest_propagation_fixture::{
    ARM_FINISH_TIMEOUT_MILLISECONDS,
    ARM_LOG,
    ARM_RUN_LOG,
    BUILD_FINISH_TIMEOUT_MILLISECONDS,
    BUILD_LOG,
    BUILD_TIMEOUT_MILLISECONDS,
    PULL_ARM_LOG,
    expected_markers,
};
/// Import the two guest script builders.
/// What:
///     `build_script()` answers the shell text that builds the crate's library tests;
///     `run_script(hostname)` answers the arm script for the name the guest gives itself.
/// Why:
///     `build_in_guest` runs the first detached and `run_arm` starts the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, runScript } from './check-guest-propagation-scripts.ts';
/// ```
use crate::check_guest_propagation_scripts::{
    build_script,
    run_script,
};
/// Import the shared snapshot push.
/// What:
///     `push_worktree_snapshot(runner, backend, facts, packageRoot)` archives the package folder and pushes it into the
///     guest's shared folder.
/// Why:
///     `build_in_guest` pushes the snapshot the guest build unpacks before its detached build.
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
///     Every function here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the quiet step runner.
/// What:
///     `run_quiet_step_command(runner, request)` runs one step whose output a run does not read and answers its status.
/// Why:
///     `clear_the_old_log` removes the old guest log through it and ignores that status,
///     as the captured driver did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runQuietStepCommand({ program: 'mvm', argumentWords: words, timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::run_quiet_step_command;
/// Import the bound one host command may take.
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the milliseconds one host command may take.
/// Why:
///     `clear_the_old_log` runs its quiet `rm` guest command under that bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts record the snapshot push takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     `build_in_guest` builds one from the chosen guest for the shared push helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared pulled-log marker check.
/// What:
///     `require_markers(text, markers, subject, because)` refuses with a sentence naming the first marker the log lacks,
///     its subject and the reason a missing marker matters.
/// Why:
///     `run_arm` requires every expected marker in the pulled arm log,
///     so an arm that returned without performing its phases refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     Every function here takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every function here answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The three functions answer `Result<_, GuestScriptRefusal>`,
///     so a refused command,
///     script or missing marker keeps its class and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled propagation-arm log lacks ...; the guest ran the arm without performing it');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     `build_in_guest` and `run_arm` pass their caller's preparation state to the detached step and pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the quiet command request record.
/// What:
///     `GuestQuietCommandRequest` holds a host program,
///     its argument words and its bound,
///     for a command whose output a run does not read.
/// Why:
///     `clear_the_old_log` packages its quiet `rm` command into that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { program: 'mvm', argumentWords: words, timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS };
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestQuietCommandRequest;
/// Import the borrowed filesystem path type.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     `build_in_guest` borrows the package root to push the snapshot.
/// Why:
///     The package root is only read to push the snapshot,
///     so it is borrowed for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// Remove one old log from the guest's shared folder without reading its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runQuietStepCommand({ program: 'mvm', argumentWords: [...backend.mvmArgumentWords, 'exec', chosen.name, '--', 'rm', '--force', `/mnt/shared/${log}`], timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
/// ```
pub fn clear_the_old_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    log: &str,
) -> Result<(), GuestScriptRefusal> {
    // Copy the backend selection words and append the quiet removal command.
    // Why: The propagation driver clears its own log without the backend's
    // root words and ignores a nonzero removal status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [...guestBackend().mvmArgumentWords, 'exec', chosen.name, '--', 'rm', '--force', `/mnt/shared/${log}`];
    // ```
    let mut words: Vec<String> = target.backend.mvm_argument_words.clone();
    words.push(String::from("exec"));
    words.push(chosen.name.clone());
    words.push(String::from("--"));
    words.push(String::from("rm"));
    words.push(String::from("--force"));
    words.push(target.words.shared_file_path(log));
    // Build the quiet request with the shared host-command bound.
    // Why: The stand-in command prints nothing a run reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { program: 'mvm', argumentWords: words, timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS };
    // ```
    let request: GuestQuietCommandRequest = GuestQuietCommandRequest {
        program: String::from("mvm"),
        argument_words: words,
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    };
    // Run the quiet command and discard its status.
    // Why: The TypeScript clear helper awaits the status without judging it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runQuietStepCommand(request);
    // ```
    let _status: i32 = run_quiet_step_command(runner, &request)?;
    return Ok(());
}

/// Push the worktree and build the crate's library tests in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function build({ chosen }) { await pushWorktreeSnapshot({ chosen }); await clearTheOldLog(...); await detachedStep(...); }
/// ```
pub fn build_in_guest<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Build the facts the snapshot push takes.
    // Why: The shared push helper uses the smaller name and log folder record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    // Push this checkout into the guest as the subject archive.
    // Why: The guest build unpacks the archive into its crate folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await pushWorktreeSnapshot({ chosen });
    // ```
    push_worktree_snapshot(runner, &target.backend, &facts, package_root)?;
    // Clear any earlier build log before starting this attempt's script.
    // Why: A stale DONE line would end the host wait before the new build runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await clearTheOldLog({ chosen, log: 'guest-crate-build.log' });
    // ```
    clear_the_old_log(runner, target, chosen, BUILD_LOG)?;
    // Prepare the build script text.
    // Why: The detached step quotes these exact bytes into its step file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let script: String = build_script();
    // Run the build detached and wait for its status line.
    // Why: The build outlives one `mvm exec` and reports its own end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await detachedStep({ chosen, script, log: 'guest-crate-build.log', timeoutMilliseconds: crateBuildTimeoutMilliseconds * BUILD_BOUNDS, finishTimeoutMilliseconds: ... + buildFinishMarginMilliseconds });
    // ```
    let _pulled: String = detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        BUILD_LOG,
        BUILD_TIMEOUT_MILLISECONDS,
        BUILD_FINISH_TIMEOUT_MILLISECONDS,
    )?;
    return Ok(());
}

/// Run the propagation arm in the guest and judge its pulled marker log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run({ chosen }) { await clearTheOldLog(...); await detachedStep(...); const pulled = await pullGuestLog(...); requireMarkers(...); }
/// ```
pub fn run_arm<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    // Clear any earlier arm log before starting this attempt's script.
    // Why: A stale DONE line would end the host wait before the arm runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await clearTheOldLog({ chosen, log: 'guest-propagation-arm.log' });
    // ```
    clear_the_old_log(runner, target, chosen, ARM_RUN_LOG)?;
    // Prepare the arm script text for the name the guest gives itself.
    // Why: The arm compares that name with the script's export line,
    // and Google Cloud's machines put `mvm-` before the chosen one,
    // so the arm skipped itself there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = runScript(target.words.hostnameOf(chosen.name));
    // ```
    let script: String = run_script(target.words.hostname_of(chosen.name.as_str()).as_str());
    // Run the arm detached and wait for its status line.
    // Why: The arm outlives one `mvm exec` and reports its own end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await detachedStep({ chosen, script, log: 'guest-propagation-arm.log', timeoutMilliseconds: armTimeoutMilliseconds, finishTimeoutMilliseconds: armTimeoutMilliseconds + finishMarginMilliseconds });
    // ```
    let _arm_log: String = detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        ARM_RUN_LOG,
        ARM_TIMEOUT_MILLISECONDS,
        ARM_FINISH_TIMEOUT_MILLISECONDS,
    )?;
    // Pull the arm's own marker log from the guest shared folder.
    // Why: The run step refuses a returning arm whose log lacks any marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await pullGuestLog({ chosen, file: 'propagation-arm.log', log: 'host-pull-propagation-arm.log' });
    // ```
    let pulled: String = pull_log(runner, target, chosen, ARM_LOG, PULL_ARM_LOG)?;
    // Require every expected marker in the pulled log.
    // Why: A green status alone does not prove the arm performed its phases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // requireMarkers({ text: pulled, markers: EXPECTED_MARKERS, subject: 'the pulled propagation-arm log', because: 'the guest ran the arm without performing it' });
    // ```
    require_markers(
        pulled.as_str(),
        expected_markers().as_slice(),
        "the pulled propagation-arm log",
        "the guest ran the arm without performing it",
    )?;
    return Ok(());
}
