//! The detached arm steps the ZFS step 21 guest driver runs.
//! Why:
//!  The tool install,
//!  archive build,
//!  pool and arms operations each start a detached script and judge its log or status,
//!  and they share the driver's prepared-folder state.
//!  Splitting them here keeps each Rust source file below the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { installTheTools } from './step-21-arms/guest-tools.ts';
//! import { buildInGuest } from './step-21-arms/crate-build.ts';
//! import { layThePool, runTheArms } from './step-21-arms/arms.ts';
//! ```
use crate::check_guest_zfs_step_21_arms::{
    build_guest_script,
    install_the_tools_script,
    lay_the_pool_script,
    run_the_arms_script,
};
use crate::check_guest_zfs_step_21_commands::{
    backend_words_for,
    complete_detached,
    pull_log,
    push_host_file,
    sha256_of_file,
    start_detached,
    write_owner_only_file,
};
use crate::check_guest_zfs_step_21_constants::{
    ARM_LOG,
    ARM_STEP_LOG,
    ARM_TIMEOUT_MILLISECONDS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    EXPECTED_MARKERS,
    FINISH_MARGIN_MILLISECONDS,
    POOL_LOG,
    POOL_TIMEOUT_MILLISECONDS,
    STAMP_NAME,
    TOOLS_LOG,
    TOOLS_TIMEOUT_MILLISECONDS,
};
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::path::Path;

const TAIL_LINE_COUNT: usize = 20;
/// Install the Node tools inside the guest.
/// What:
///  `install_tools` starts the tool script detached and waits for its status line.
/// Why:
///  The pnpm arm needs a real Node and pnpm inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await installTheTools({ chosen });
/// ```
pub fn install_tools<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    provider_records_directory: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Build the script words record including any virtual provider rule.
    // Why: Detached scripts use the same backend word lists as every host command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backendWords = executionBackendWordsOf(backend);
    // ```
    let words = backend_words_for(backend, chosen, provider_records_directory);
    // Start the detached tool install script with its guest-name check.
    // Why: The guest must answer its hostname before the install script runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script: installTheTools, log: toolsLog, timeoutMilliseconds: toolsTimeoutMilliseconds, nameCheck: 'step', backend });
    // ```
    start_detached(
        runner,
        prepared,
        backend,
        &words,
        chosen,
        install_the_tools_script().as_str(),
        TOOLS_LOG,
        TOOLS_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Step,
    )?;
    // Wait for the script's status line and pull its log.
    // Why: A refused or silent tool install must fail before the build starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await awaitDetachedGuestScript({ chosen, log: toolsLog, finishTimeoutMilliseconds: toolsTimeoutMilliseconds + finishMarginMilliseconds });
    // ```
    complete_detached(
        runner,
        &words,
        chosen,
        TOOLS_LOG,
        TOOLS_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    )?;
    // The tool step has no answer to return beyond success.
    // Why: The caller proceeds to the build step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Push this checkout and build the test target inside the guest.
/// What:
///  `build_in_guest` pushes the snapshot,
///  stamps it with its SHA-256,
///  starts the detached build and waits for its status.
/// Why:
///  The arms need the test target compiled inside the guest's prepared toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildInGuest({ chosen });
/// ```
#[allow(clippy::too_many_arguments)]
pub fn build_in_guest<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    package_root: &Path,
    provider_records_directory: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Convert the chosen guest into the snapshot helper's facts record.
    // Why: The shared snapshot helper takes the smaller guest facts type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    // Pack and push the checkout snapshot.
    // Why: The guest builds from the exact tree this run has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await pushWorktreeSnapshot({ chosen: facts });
    // ```
    push_worktree_snapshot(runner, backend, &facts, package_root)?;
    // Join the pushed archive path inside the run's log folder.
    // Why: The digest reads the archive the tar command wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const archive = join(chosen.logDir, 'subject.tar.gz');
    // ```
    let archive_path: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from("subject.tar.gz"),
    ]);
    // Hash the pushed archive bytes.
    // Why: The guest waits for a stamp carrying this exact digest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = await digestOf(archive);
    // ```
    let digest: String = sha256_of_file(archive_path.as_str())?;
    // Join the stamp path inside the run's log folder.
    // Why: The stamp is written locally and pushed behind the archive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = join(chosen.logDir, stampName);
    // ```
    let stamp_path: String = join_posix(&[
        chosen.log_dir.clone(),
        STAMP_NAME.to_owned(),
    ]);
    // Write the two-space digest line with owner-only permissions.
    // Why: The guest's sha256sum check reads this exact line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(stamp, `${digest}  subject.tar.gz\n`, { mode: 0o600 });
    // ```
    let stamp_content: String = format!("{digest}  subject.tar.gz\n");
    write_owner_only_file(stamp_path.as_str(), stamp_content.as_str())?;
    // Push the stamp into the guest's shared folder.
    // Why: Its arrival dates the archive the build unpacks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await host({ chosen, command: 'mvm', args: [...backend.mvmArgumentWords, 'push', chosen.name, stamp, backend.pushDestinationOf(stampName)], log: 'guest-push-step-21-archive-stamp.log' });
    // ```
    push_host_file(
        runner,
        backend,
        chosen,
        stamp_path.as_str(),
        STAMP_NAME,
        "guest-push-step-21-archive-stamp.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // Build the script words record and detached build script.
    // Why: The guest disables stale archives and runs one Cargo job under its timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = ['set -eu', ...];
    // ```
    let words = backend_words_for(backend, chosen, provider_records_directory);
    let script: String = build_guest_script(digest.as_str());
    // Start the build script detached with the guest-name check.
    // Why: A long build outlives one command and reports its own status line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script, log: buildLog, timeoutMilliseconds: crateBuildTimeoutMilliseconds, nameCheck: 'step', backend });
    // ```
    start_detached(
        runner,
        prepared,
        backend,
        &words,
        chosen,
        script.as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Step,
    )?;
    // Wait for the build status line and pull its log.
    // Why: A failed build must report its own tail before the arms run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await awaitDetachedGuestScript({ chosen, log: buildLog, finishTimeoutMilliseconds: crateBuildTimeoutMilliseconds + finishMarginMilliseconds });
    // ```
    complete_detached(
        runner,
        &words,
        chosen,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    )?;
    // Report success after the guest's build ended zero.
    // Why: The caller starts the pool and arms next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Lay the file-backed pool in the guest.
/// What:
///  `lay_the_pool` starts the pool script detached and waits for its status.
/// Why:
///  The arms add datasets only after the pool exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await layThePool({ chosen });
/// ```
pub fn lay_the_pool<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    provider_records_directory: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Build the script words record for the detached pool script.
    // Why: The backend words select the guest in every `mvm` command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let words = backend_words_for(backend, chosen, provider_records_directory);
    // Start the pool script detached with the guest-name check.
    // Why: The pool lives only inside the throwaway guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script, log: poolLog, timeoutMilliseconds: poolTimeoutMilliseconds, nameCheck: 'step' });
    // ```
    start_detached(
        runner,
        prepared,
        backend,
        &words,
        chosen,
        lay_the_pool_script().as_str(),
        POOL_LOG,
        POOL_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Step,
    )?;
    // Wait for the pool script's status line and pull its log.
    // Why: A failed pool creation must stop before the arms start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await awaitDetachedGuestScript({ chosen, log: poolLog, finishTimeoutMilliseconds: poolTimeoutMilliseconds + finishMarginMilliseconds });
    // ```
    complete_detached(
        runner,
        &words,
        chosen,
        POOL_LOG,
        POOL_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    )?;
    // Report success after the pool script ended zero.
    // Why: The arms step runs next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// The last lines of a pulled arm log.
/// What:
///  `log_tail` splits on newlines and joins the last `TAIL_LINE_COUNT` parts (sibling whole text would exceed the refusal).
/// Why:
///  A failed arms run quotes the end of its log in the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').slice(-20).join('\n');
/// ```
fn log_tail(text: &str) -> String {
    // Collect every newline-separated part.
    // Why: JavaScript's slice keeps a trailing empty part after a final newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = text.split('\n');
    // ```
    let parts: Vec<&str> = text.split('\n').collect();
    // Compute the first kept part without underflowing.
    // Why: A short log keeps every part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = Math.max(0, parts.length - TAIL_LINES);
    // ```
    let start: usize = parts.len().saturating_sub(TAIL_LINE_COUNT);
    // Join the kept parts with newlines.
    // Why: The refusal prints those lines exactly as the guest wrote them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts.slice(start).join('\n');
    // ```
    return parts[start..].join("\n");
}

/// Run the arms in the built guest test target and judge its pulled log.
/// What:
///  `run_the_arms` starts the detached arm script,
///  waits for its own status,
///  pulls the arm log,
///  quotes a failed step's tail,
///  requires every marker and refuses a `SKIP` line.
///  The runner and records are borrowed;
/// the result carries the pulled log.
/// Why:
///  A suite that skipped its arms must fail instead of reporting green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log: armStepLog, ... });
/// const settled = await theStepSettled({ chosen });
/// const pulled = await pullGuestLog({ chosen, file: armLog, log: `host-pull-${armLog}` });
/// if (settled.refusal !== '') throw new Error(`${settled.refusal}; the arm log ends with:\n${theLogTail({ text: pulled })}`);
/// requireMarkers({ text: pulled, markers: expectedMarkers, subject: 'the pulled arm log', because: 'the guest ran the arms without performing them' });
/// if (holdsLineStartingWith({ text: pulled, word: 'SKIP' })) throw new Error('the pulled arm log holds a SKIP line, so the arms did not run');
/// return pulled;
/// ```
pub fn run_the_arms<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    provider_records_directory: &Path,
) -> Result<String, GuestScriptRefusal> {
    // Build the script words record.
    // Why: The detached arm script needs the backend selection and hostname rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let words = backend_words_for(backend, chosen, provider_records_directory);
    // Resolve the guest hostname the environment variable carries.
    // Why: The test target checks `CLI_GIT_ZFS_STEP21_GUEST` against this hostname.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostname = backend.hostnameOf(chosen.name);
    // ```
    let hostname: String = words.hostname_of(chosen.name.as_str());
    // Build the arm script for this hostname.
    // Why: The script exports the guest name and runs the filtered test target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [...].join('\n');
    // ```
    let script: String = run_the_arms_script(hostname.as_str());
    // Start the arm script detached with the guest-name check.
    // Why: The arm step copies its log back before testing its test status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script, log: armStepLog, timeoutMilliseconds: armTimeoutMilliseconds, nameCheck: 'step' });
    // ```
    start_detached(
        runner,
        prepared,
        backend,
        &words,
        chosen,
        script.as_str(),
        ARM_STEP_LOG,
        ARM_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Step,
    )?;
    // Wait for the arm step's own status line and keep a refusal as text.
    // Why: The arm log is pulled either way and quoted after a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ended = await awaitDetachedGuestScript({ chosen, log: armStepLog, ... }); } catch (caught) { refusal = caughtValueText(caught); }
    // ```
    let refusal: String = match complete_detached(
        runner,
        &words,
        chosen,
        ARM_STEP_LOG,
        ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    ) {
        // A zero-ending arm step contributes no refusal text.
        // Why: The pulled arm log is judged by its markers next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ended, refusal: '' };
        // ```
        Ok(_pulled) => String::new(),
        // A refused step stores its message for the combined failure.
        // Why: `caughtValueText` returns an Error's message without its class name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ended: '', refusal: caughtValueText(caught) };
        // ```
        Err(error) => error.message().to_owned(),
    };
    // Pull the arm log into the host log folder.
    // Why: Its markers and failure tail are the evidence of the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await pullGuestLog({ chosen, file: armLog, log: `host-pull-${armLog}` });
    // ```
    let pull_log_name: String = format!("host-pull-{ARM_LOG}");
    let pulled: String = pull_log(
        runner,
        &words,
        chosen,
        ARM_LOG,
        pull_log_name.as_str(),
    )?;
    // Refuse a step failure together with the arm log's tail.
    // Why: The guest's own account reaches a reader even when the step refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (settled.refusal !== '') throw new Error(`${settled.refusal}; the arm log ends with:\n${tail}`);
    // ```
    if !refusal.is_empty() {
        // Quote the last twenty lines of the pulled arm log.
        // Why: Those lines say which arm stopped the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tail = theLogTail({ text: pulled });
        // ```
        let tail: String = log_tail(pulled.as_str());
        // Return the combined plain Error refusal.
        // Why: The TypeScript throws `new Error(...)`, not `GuestDriverError`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${settled.refusal}; the arm log ends with:\n${tail}`);
        // ```
        return Err(GuestScriptRefusal::plain(format!(
            "{refusal}; the arm log ends with:\n{tail}"
        )));
    }
    // Build the owned marker list the shared checker takes.
    // Why: The shared checker compares exact strings and reports the first missing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers = expectedMarkers;
    // ```
    let markers: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    // Require every marker the arms print when they perform.
    // Why: A suite that returned without running must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // requireMarkers({ text: pulled, markers, subject: 'the pulled arm log', because: 'the guest ran the arms without performing them' });
    // ```
    require_markers(
        pulled.as_str(),
        markers.as_slice(),
        "the pulled arm log",
        "the guest ran the arms without performing them",
    )?;
    // Refuse a pulled log that starts any line with `SKIP`.
    // Why: The test binary prints that word when its variables did not reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holdsLineStartingWith({ text: pulled, word: 'SKIP' })) throw new Error('the pulled arm log holds a SKIP line, so the arms did not run');
    // ```
    if holds_line_starting_with(pulled.as_str(), "SKIP") {
        // Return the plain Error refusal with the captured sentence.
        // Why: The TypeScript throws a plain Error here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the pulled arm log holds a SKIP line, so the arms did not run');
        // ```
        return Err(GuestScriptRefusal::plain(String::from(
            "the pulled arm log holds a SKIP line, so the arms did not run",
        )));
    }
    // Return the pulled arm log after both judgements pass.
    // Why: The caller may show or keep the evidence of the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pulled;
    // ```
    return Ok(pulled);
}

/// Lay the pool and then run the arms.
/// What:
///  `run_the_pool_and_arms` calls pool then arms and returns their log text.
/// Why:
///  The `run` step performs both in that order in one guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await layThePool({ chosen });
/// await runTheArms({ chosen });
/// ```
pub fn run_the_pool_and_arms<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    provider_records_directory: &Path,
) -> Result<String, GuestScriptRefusal> {
    // Lay the file-backed pool first.
    // Why: The arm datasets stand on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await layThePool({ chosen });
    // ```
    lay_the_pool(runner, prepared, backend, chosen, provider_records_directory)?;
    // Run the arms and return their pulled log.
    // Why: The arm markers prove the arms performed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runTheArms({ chosen });
    // ```
    return run_the_arms(runner, prepared, backend, chosen, provider_records_directory);
}
