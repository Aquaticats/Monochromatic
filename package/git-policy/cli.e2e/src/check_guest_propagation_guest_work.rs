//! What:
//!  The propagation guest driver's build and arm work inside the guest.
//! Why:
//!  Both scripts run detached over the shared guest operations,
//!  and the whole-run lifecycle calls the same two work functions.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::{
    detached_step,
    pull_log,
};
use crate::check_guest_adoption_fixture::ARM_TIMEOUT_MILLISECONDS;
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
use crate::check_guest_propagation_scripts::{
    build_script,
    run_script,
};
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::run_quiet_step_command;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::GuestQuietCommandRequest;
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
