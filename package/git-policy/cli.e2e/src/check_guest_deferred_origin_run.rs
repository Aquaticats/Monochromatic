//! What:
//!  The snapshot,
//!  push,
//!  guest-script,
//!  pull and marker-check steps of the deferred-origin guest driver.
//! Why:
//!  The TypeScript driver's `run` step removes and fills a snapshot folder,
//!  packs and pushes it,
//!  makes a shared folder where a backend mounts none,
//!  builds and runs the guest arm,
//!  pulls its log and refuses missing evidence.
//!  This module keeps that exact order over the shared host and script operations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function run(chosen) {
//!   // remove/mkdir/copy snapshot, host tar, ensure shared folder, host mvm push,
//!   // guest build, guest arm, host mvm pull, read log, check markers and SKIPPED
//! }
//! ```

/// Import `Path` and `PathBuf` for the snapshot folder.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one (siblings `String` are text and lose path handling).
/// Why:
///     Snapshot removal,
/// creation and copying work on filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the filesystem and permission calls the snapshot setup uses.
/// What:
///     `symlink_metadata` inspects without following links,
/// `remove_dir_all` and `remove_file` remove the old entry,
/// and `set_permissions` states the owner-only mode (sibling `metadata` follows links).
/// Why:
///     The old snapshot is replaced whoever wrote it and the new folder is `0700` regardless of this process's umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, rm } from 'node:fs/promises';
/// ```
use std::fs::{
    Permissions,
    create_dir_all,
    remove_dir_all,
    remove_file,
    set_permissions,
    symlink_metadata,
};
/// Import the Unix extension trait that turns an integer into permission bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` makes a `Permissions` value from an octal mode number;
///     `Permissions` itself carries the mode only through this trait on Unix.
/// Why:
///     `make_snapshot_directory` calls `Permissions::from_mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(context, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the guest runner seam and the shared host command operations.
/// What:
///     `ProgramRunner` runs typed step requests;
/// `host` runs one logged host command and `recipe` runs one ZFS guest recipe step.
/// Why:
///     Every command of this driver runs through the shared runner and logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { host, recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::{
    host,
    recipe,
};
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     `run_recipe_step` and `run_deferred_origin_arm` are generic in `Runner: ProgramRunner` so tests drive them against a
///     recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// Import the shared guest facts and log folder records.
/// What:
///     `GuestFacts` holds the guest name and log folder (sibling `GuestLogFolder` holds only the log folder).
/// Why:
///     Host commands and recipe steps take those smaller records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts, GuestLogFolder } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};

/// Import the shared bounds and folder mode.
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` bounds one host command and `FOLDER_MODE` is
///     the owner-only mode a folder receives (siblings `RECIPE_STEP_TIMEOUT_MS`
///     and `LOG_FILE_MODE` bound recipe steps and logs).
/// Why:
///     The driver uses the same bounds and mode as the TypeScript driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE, HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};

/// Import the chosen guest record,
/// refusal type and shared-folder state.
/// What:
///     `GuestChosen` names the guest and log folder;
/// `PreparedGuests` marks the guests already prepared;
/// `GuestScriptRefusal` is the typed refusal.
/// Why:
///     One run names its guest by the same record at every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// import { ensureTheGuestSharedFolder } from './mvm-guest-shared-folder.ts';
/// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and the folder its logs go in,
///     the two values every command and log path is built from.
/// Why:
///     Each function here takes one `GuestChosen` to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every step here answers `Result<_, GuestScriptRefusal>`,
///     so a refused host command,
///     missing log or pull failure reaches the caller with its class and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already asked for,
///     so a later push skips preparing it again.
/// Why:
///     `run_deferred_origin_arm` receives a borrowed preparation state and hands it to the shared shared-folder
///     operation,
///     keeping one state for the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import the pulled-log questions and Node path join.
/// What:
///     `missing_markers` lists absent markers in order,
///     `holds_line_starting_with` tests a line's first word,
/// and `join_posix` joins host paths like Node's `join`.
/// Why:
///     A pulled log is the guest's own unbounded text;
/// one linear scan checks its markers and skip line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith } from './mvm-guest-arm-log.ts';
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    missing_markers,
};
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses repeated slashes,
///     the way Node's `path.join` does for host paths.
/// Why:
///     `run_deferred_origin_arm` builds the snapshot folder,
///     the archive and the pulled log paths with it so they match what the TypeScript driver named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(chosen.logDir, 'snapshot');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import the shared wrapper snapshot copy.
/// What:
///     `copy_wrapper_snapshot` copies the wrapper and its linked path crates
///     with verbatim relative links (sibling `wrapper_snapshot_entries` only lists entries).
/// Why:
///     The guest archive must hold the same repository-shaped source tree the other snapshot harnesses copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyWrapperSnapshot } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_wrapper_snapshot;

/// Import this driver's script text and shared guest script execution.
/// What:
///     `build_script` and `arm_script` build the two guest scripts;
///     `run_guest_script_with_provider` runs one script with the provider-aware hostname rule.
/// Why:
///     The scripts and execution order are the driver's own fixed behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, armScript } from './check-guest-deferred-origin-script-text.ts';
/// import { runGuestScriptWithProvider } from './check-guest-deferred-origin-environment.ts';
/// ```
use crate::check_guest_deferred_origin_environment::{
    DeferredOriginEnvironment,
    run_guest_script_with_provider,
};
/// Import the driver's script text and script bounds.
/// What:
///     `build_script` and `arm_script(hostname)` build the two guest scripts;
///     `ARM_TIMEOUT_MS` and `CRATE_BUILD_TIMEOUT_MS` bound the arm and the guest's crate build;
///     `EXPECTED_MARKERS` are the markers the pulled arm log must hold.
/// Why:
///     `run_deferred_origin_arm` runs the build script under its build bound and the arm script under its arm bound,
///     and `verify_pulled_arm_log` checks the pulled log against those markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MS, CRATE_BUILD_TIMEOUT_MS, EXPECTED_MARKERS, armScript, buildScript } from './check-guest-deferred-origin-script-text.ts';
/// ```
use crate::check_guest_deferred_origin_script_text::{
    ARM_TIMEOUT_MS,
    CRATE_BUILD_TIMEOUT_MS,
    EXPECTED_MARKERS,
    arm_script,
    build_script,
};

/// The pulled arm log's name inside the log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulledName = 'deferred-origin-arm.log';
/// ```
const PULLED_ARM_LOG_NAME: &str = "deferred-origin-arm.log";

/// Run one ZFS guest recipe step for this driver's guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step });
/// ```
pub fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &git_policy_cli_container_tests::guest_options_backend::GuestBackend,
    chosen: &GuestChosen,
    step: &str,
) -> Result<(), GuestScriptRefusal> {
    // What: Build the smaller facts record from the chosen guest.
    // Why:  The shared recipe function takes name and log folder as
    //       `GuestFacts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    // What: Run the recipe step visibly through the shared operation.
    // Why:  The recipe owns guest creation, preparation and destruction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen: facts, step });
    // ```
    let extra_words: Vec<String> = Vec::new();
    return recipe(runner, &facts, step, extra_words.as_slice(), backend);
}

/// Remove an old snapshot path and make the owner-only snapshot folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(context, { recursive: true, force: true });
/// await mkdir(context, { recursive: true, mode: FOLDER_MODE });
/// ```
fn make_empty_snapshot_folder(context: &Path) -> Result<(), GuestScriptRefusal> {
    // What: Inspect the old path without following a link.
    // Why:  Both a stale folder and a stale file are replaced by the `rm`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = lstatSync(context);
    // ```
    let found = match symlink_metadata(context) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // What: Create the fresh folder and stop before any removal.
            // Why:  An absent path already needs nothing removed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // absent: nothing to remove
            // ```
            return make_snapshot_directory(context);
        }
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    // What: Remove a folder tree or a file or link according to its type.
    // Why:  `rm` removes either shape and ignores absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // found.isDirectory() ? await rm(context, { recursive: true }) : await rm(context);
    // ```
    let removed: std::io::Result<()> = if found.is_dir() {
        remove_dir_all(context)
    } else {
        remove_file(context)
    };
    if let Err(error) = removed {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    // What: Make the fresh snapshot folder after the old one is gone.
    // Why:  The snapshot must start empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(context, { recursive: true, mode: FOLDER_MODE });
    // ```
    return make_snapshot_directory(context);
}

/// Create the snapshot folder and force its owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(context, { recursive: true, mode: FOLDER_MODE });
/// ```
fn make_snapshot_directory(context: &Path) -> Result<(), GuestScriptRefusal> {
    // What: Create the folder and any missing parents.
    // Why:  The log folder may not have held a snapshot before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(context, { recursive: true });
    // ```
    if let Err(error) = create_dir_all(context) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    // What: Set the folder's mode to the shared `FOLDER_MODE` (`0700`).
    // Why:  The snapshot is owner-only regardless of the process umask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(context, FOLDER_MODE);
    // ```
    let mode: u32 = FOLDER_MODE;
    if let Err(error) = set_permissions(context, Permissions::from_mode(mode)) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(());
}

/// Read the pulled arm log and keep Node's missing-file sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(pulledPath, 'utf8');
/// ```
fn read_pulled_arm_log(path: &str) -> Result<String, GuestScriptRefusal> {
    // What: Read the whole pulled log as UTF-8 text.
    // Why:  The markers and skip line are judged from its whole text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readFile(path, 'utf8');
    // ```
    match std::fs::read_to_string(path) {
        Ok(text) => return Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // What: Build the `ENOENT` sentence Node's `readFile` throws.
            // Why:  The captured missing-log refusal keeps that exact text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`ENOENT: no such file or directory, open '${path}'`);
            // ```
            return Err(GuestScriptRefusal::plain(format!(
                "ENOENT: no such file or directory, open '{path}'"
            )));
        }
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    }
}

/// Refuse a pulled log that lacks a marker or holds a line beginning `SKIPPED`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const marker of EXPECTED_MARKERS) if (!pulled.includes(marker)) throw new Error(...);
/// if (holdsLineStartingWith({ text: pulled, word: 'SKIPPED' })) throw new Error(...);
/// ```
fn verify_pulled_arm_log(text: &str) -> Result<(), GuestScriptRefusal> {
    // What: Make an owned marker list for the shared missing-marker scan.
    // Why:  The shared scan takes owned marker strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers = [...EXPECTED_MARKERS];
    // ```
    let markers: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    // What: List every marker the text does not hold, in driver order.
    // Why:  The refusal names the first marker an arm did not print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = EXPECTED_MARKERS.filter(marker => !pulled.includes(marker));
    // ```
    let missing: Vec<String> = missing_markers(text, markers.as_slice());
    if let Some(first_missing) = missing.first() {
        // What: Refuse with the captured plain-Error sentence.
        // Why:  A returned arm is not a passing arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the pulled arm log lacks ${firstMissing}; the guest ran the arm without performing it`);
        // ```
        return Err(GuestScriptRefusal::plain(format!(
            "the pulled arm log lacks {first_missing}; the guest ran the arm without performing it"
        )));
    }
    // What: Check whether any line starts with `SKIPPED`.
    // Why:  A test binary that skipped prints that word at line start and exits
    //       zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holdsLineStartingWith({ text: pulled, word: 'SKIPPED' })) throw new Error(...);
    // ```
    if holds_line_starting_with(text, "SKIPPED") {
        return Err(GuestScriptRefusal::plain(String::from(
            "the pulled arm log holds a SKIPPED line, so the arm did not run",
        )));
    }
    return Ok(());
}

/// Run the deferred-origin check's arm in one prepared guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(context); await mkdir(context); await copyWrapperSnapshot({ context });
/// await host({ command: 'tar', ... }); await ensureTheGuestSharedFolder({ chosen });
/// await host({ command: 'mvm', args: [...push] });
/// await guest({ script: build, ... }); await guest({ script: arm, ... });
/// await host({ command: 'mvm', args: [...pull] });
/// await verifyPulledLog(await readFile(pulledPath, 'utf8'));
/// ```
pub fn run_deferred_origin_arm<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &git_policy_cli_container_tests::guest_options_backend::GuestBackend,
    chosen: &GuestChosen,
    package_root: &Path,
    environment: &DeferredOriginEnvironment,
    prepared: &mut PreparedGuests,
) -> Result<(), GuestScriptRefusal> {
    // What: Build the snapshot folder and archive paths with Node join rules.
    // Why:  Host commands and snapshots name the same paths the TS driver does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = join(chosen.logDir, 'snapshot');
    // const tarball = join(chosen.logDir, 'subject.tar.gz');
    // ```
    let context_text: String = join_posix(&[chosen.log_dir.clone(), String::from("snapshot")]);
    let context: PathBuf = PathBuf::from(context_text.as_str());
    let tarball: String = join_posix(&[chosen.log_dir.clone(), String::from("subject.tar.gz")]);
    // What: Replace the snapshot folder, copy the wrapper snapshot into it.
    // Why:  The guest builds from this repository-shaped copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await makeEmptySnapshotFolder(context);
    // await copyWrapperSnapshot({ context });
    // ```
    make_empty_snapshot_folder(context.as_path())?;
    if let Err(error) = copy_wrapper_snapshot(package_root, context.as_path(), &[]) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    // What: Build the `tar` argument array and its log folder record.
    // Why:  The archive holds the snapshot excluding build targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['--create', '--gzip', '--file', tarball, '--exclude=target', '--directory', context, '.'];
    // ```
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let tar_words: Vec<String> = vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        tarball.clone(),
        String::from("--exclude=target"),
        String::from("--directory"),
        context_text.clone(),
        String::from("."),
    ];
    // What: Run the host `tar` command with its 120-second bound.
    // Why:  A failed archive is kept in `host-package.log`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await host({ chosen, command: 'tar', args, log: 'host-package.log' });
    // ```
    host(
        runner,
        &log_folder,
        "tar",
        tar_words.as_slice(),
        "host-package.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // What: Make the guest's shared folder where the backend mounts none.
    // Why:  A backend reached over SSH pushes into `/mnt/shared`, which must
    //       exist before the archive lands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await ensureTheGuestSharedFolder({ chosen });
    // ```
    ensure_guest_shared_folder(runner, prepared, backend, chosen)?;
    // What: Build the `mvm push` argument array from the backend record.
    // Why:  The push destination depends on the backend's share mechanism.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const push = [...backend.mvmArgumentWords, 'push', chosen.name, tarball, backend.pushDestinationOf('subject.tar.gz')];
    // ```
    let mut push_words: Vec<String> = backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(tarball);
    push_words.push(backend.push_destination_of("subject.tar.gz"));
    // What: Push the archive with its bounded, logged host command.
    // Why:  A refused push is kept in `guest-push.log` with its failed copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await host({ chosen, command: 'mvm', args: push, log: 'guest-push.log' });
    // ```
    host(
        runner,
        &log_folder,
        "mvm",
        push_words.as_slice(),
        "guest-push.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // What: Build and run the guest script that compiles the crate's tests.
    // Why:  The arm needs the test binary inside the guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await guest({ chosen, script: buildScript(), log: 'guest-crate-build.log', timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS });
    // ```
    let build: String = build_script();
    let _build_log: String = run_guest_script_with_provider(
        runner,
        environment,
        backend,
        chosen,
        build.as_str(),
        "guest-crate-build.log",
        CRATE_BUILD_TIMEOUT_MS,
    )?;
    // What: Resolve the guest hostname through the backend's provider record
    // and build the arm script.
    // Why:  The exported guest variable names the hostname the guest answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostname = backend.hostnameOf(chosen.name);
    // const arm = armScript(hostname);
    // ```
    let words = environment.backend_words_for(backend, chosen.name.as_str());
    let hostname: String = words.hostname_of(chosen.name.as_str());
    let arm: String = arm_script(hostname.as_str());
    // What: Run the arm inside the guest under its own bound.
    // Why:  Its log is the evidence the marker checks judge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await guest({ chosen, script: arm, log: 'guest-deferred-origin.log', timeoutMilliseconds: ARM_TIMEOUT_MS });
    // ```
    let _arm_log: String = run_guest_script_with_provider(
        runner,
        environment,
        backend,
        chosen,
        arm.as_str(),
        "guest-deferred-origin.log",
        ARM_TIMEOUT_MS,
    )?;
    // What: Build the pulled log's host path and the `mvm pull` words.
    // Why:  The log leaves the guest's shared folder under its own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulledPath = join(chosen.logDir, 'deferred-origin-arm.log');
    // const pull = [...backend.mvmArgumentWords, 'pull', chosen.name, `${backend.guestSharedFolder}/deferred-origin-arm.log`, pulledPath];
    // ```
    let pulled_path: String =
        join_posix(&[chosen.log_dir.clone(), String::from(PULLED_ARM_LOG_NAME)]);
    let shared_log_path: String =
        format!("{}/{}", backend.guest_shared_folder, PULLED_ARM_LOG_NAME);
    let mut pull_words: Vec<String> = backend.mvm_argument_words.clone();
    pull_words.push(String::from("pull"));
    pull_words.push(chosen.name.clone());
    pull_words.push(shared_log_path);
    pull_words.push(pulled_path.clone());
    // What: Pull the arm log back into the host log folder.
    // Why:  The host judges the same lines the guest printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await host({ chosen, command: 'mvm', args: pull, log: 'host-pull-arm.log' });
    // ```
    host(
        runner,
        &log_folder,
        "mvm",
        pull_words.as_slice(),
        "host-pull-arm.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // What: Read the pulled log and require every marker and no `SKIPPED`
    // line.
    // Why:  A returned arm is a failed run, not a green suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await readFile(pulledPath, 'utf8');
    // verifyPulledArmLog(pulled);
    // ```
    let pulled: String = read_pulled_arm_log(pulled_path.as_str())?;
    return verify_pulled_arm_log(pulled.as_str());
}
