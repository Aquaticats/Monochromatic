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
/// What:
///  `install_the_tools_script` and `build_guest_script` build the tool install and archive build scripts,
///  `lay_the_pool_script` builds the pool script,
///  and `run_the_arms_script` builds the arm script for one guest hostname.
/// Why:
///  the four step functions below each hand one of these exact script texts to a detached start,
///  so the guest runs the captured lines unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildGuestScript, installTheToolsScript, layThePoolScript, runTheArmsScript } from './check-guest-zfs-step-21-arms.ts';
/// ```
use crate::check_guest_zfs_step_21_arms::{
    build_guest_script,
    install_the_tools_script,
    lay_the_pool_script,
    run_the_arms_script,
};
/// What:
///  These seven helpers are the driver's binding to the shared guest commands:
///  `backend_words_for` derives the script backend words for one guest,
///  `start_detached` writes and launches a detached script,
///  `complete_detached` waits for its status line and pulls its log,
///  `pull_log` pulls one guest log,
///  `write_owner_only_file` writes a file only its owner can read,
///  `push_host_file` pushes one host file into the guest,
///  and `sha256_of_file` hashes a host file.
///  Their sibling `log_path` in the same module joins a log folder and log name.
/// Why:
///  the four step functions below start their scripts,
///  wait for them and move the build stamp through exactly these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { backendWordsFor, completeDetached, pullLog, pushHostFile, sha256OfFile, startDetached, writeOwnerOnlyFile } from './check-guest-zfs-step-21-commands.ts';
/// ```
use crate::check_guest_zfs_step_21_commands::{
    backend_words_for,
    complete_detached,
    pull_log,
    push_host_file,
    sha256_of_file,
    start_detached,
    write_owner_only_file,
};
/// What:
///  These constants are the step 21 driver's names,
///  bounds and markers:
///  `ARM_LOG` and `ARM_STEP_LOG` the arm log and the arm launcher log,
///  `BUILD_LOG` the build log,
///  `POOL_LOG` the pool log,
///  `TOOLS_LOG` the tool install log,
///  `STAMP_NAME` the digest stamp file,
///  `EXPECTED_MARKERS` the lines a passing arm log holds,
///  `ARM_TIMEOUT_MILLISECONDS`,
///  `CRATE_BUILD_TIMEOUT_MILLISECONDS`,
///  `POOL_TIMEOUT_MILLISECONDS` and `TOOLS_TIMEOUT_MILLISECONDS` the four step bounds,
///  and `FINISH_MARGIN_MILLISECONDS` the extra host wait past each bound.
///  Their sibling `is_known_step` in the same module answers the step-word check.
/// Why:
///  every start and every wait below passes its log name and its bound from these declarations,
///  and the marker check reads the expected list from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG, ARM_STEP_LOG, ARM_TIMEOUT_MILLISECONDS, BUILD_LOG, CRATE_BUILD_TIMEOUT_MILLISECONDS, EXPECTED_MARKERS, FINISH_MARGIN_MILLISECONDS, POOL_LOG, POOL_TIMEOUT_MILLISECONDS, STAMP_NAME, TOOLS_LOG, TOOLS_TIMEOUT_MILLISECONDS } from './check-guest-zfs-step-21-constants.ts';
/// ```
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
/// What:
///  `push_worktree_snapshot` packs this checkout into one archive and pushes it into the guest,
///  ready for the guest to build.
///  Its sibling `push_worktree_snapshot_in_checkout` resolves the package folder itself.
/// Why:
///  `build_in_guest` below pushes the exact tree it was given as the archive the guest builds from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-host-command';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  the step functions below are generic over it so a test can drive the tools,
///  build,
///  pool and arm steps without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `GuestBackend` is one backend record:
///  the backend kind,
///  its `mvm` argument words,
///  its hostname form,
///  root words and shared folder.
///  Its sibling `GuestScriptBackendWords` is the narrower words record the script helpers read.
/// Why:
///  every step function below takes the resolved backend to derive its script words
///  and to read the guest's hostname.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-backend';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// What:
///  `HOST_COMMAND_TIMEOUT_MS` is the bound a plain host command may take.
///  Its sibling `FOLDER_MODE` in the same module is the owner-only folder mode.
/// Why:
///  the stamp push below is one host command,
///  so it is bounded by this shared value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-bounds';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// What:
///  `GuestFacts` is the guest's `mvm` name and its host log folder as one small record.
///  Its sibling `GuestChosen` carries the same two values inside the chosen-run record.
/// Why:
///  `build_in_guest` below builds this narrower record from the chosen guest before it pushes the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-guest-facts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// What:
///  `require_markers` refuses a pulled log that lacks any marker an arm prints,
///  and `holds_line_starting_with` says whether any line begins with one word.
///  Its sibling `missing_markers` in the same module only lists what a text lacks.
/// Why:
///  the arm judgement below requires every expected marker on the pulled log and refuses a log holding a `SKIP` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-arm-log';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  every step function below names the guest and its log folder through this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `join_posix` joins path parts with Node's POSIX `node:path` rules.
///  Its sibling `basename_posix` takes the last component alone.
/// Why:
///  `build_in_guest` below names the archive and the stamp inside the chosen log folder with this joiner,
///  as the TypeScript driver did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinPosix } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-host-paths';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every step function below answers this failure type,
///  and the arm judgement returns its plain kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// What:
///  `GuestNameCheck` says which of a detached script's two files carries the check
///  that the guest name matches:
///  `Launcher`,
///  `Step` or `None`.
/// Why:
///  every detached start below passes `GuestNameCheck::Step`,
///  so the step file itself refuses to run in another guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestNameCheck } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-script-text';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// What:
///  `PreparedGuests` records the guests a process has already prepared its shared folder for,
///  so the folder-making command runs once per guest name.
/// Why:
///  every step function below hands the caller's record to its detached start,
///  keeping that one command shared across tools,
///  build,
///  pool and arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-shared-folder';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the package folder and the provider records folder are borrowed from the caller
///  for the snapshot push and the backend word lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;

/// How many trailing lines of a pulled arm log a failed arm refusal quotes.
/// What:
///  `TAIL_LINE_COUNT` is the unsigned count `20` (siblings `u32` and `i64` would need casts),
///  and `log_tail` below keeps the last that many newline-separated parts.
/// Why:
///  a failed arms run quotes only the end of its log so one refusal stays readable inside the error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAIL_LINE_COUNT = 20;
/// ```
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
    let archive_path: String =
        join_posix(&[chosen.log_dir.clone(), String::from("subject.tar.gz")]);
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
    let stamp_path: String = join_posix(&[chosen.log_dir.clone(), STAMP_NAME.to_owned()]);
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
    let pulled: String = pull_log(runner, &words, chosen, ARM_LOG, pull_log_name.as_str())?;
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
    lay_the_pool(
        runner,
        prepared,
        backend,
        chosen,
        provider_records_directory,
    )?;
    // Run the arms and return their pulled log.
    // Why: The arm markers prove the arms performed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runTheArms({ chosen });
    // ```
    return run_the_arms(
        runner,
        prepared,
        backend,
        chosen,
        provider_records_directory,
    );
}
