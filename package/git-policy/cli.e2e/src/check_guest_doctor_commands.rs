//! Concrete bindings of the ZFS doctor driver over the shared guest operations.

/// Import the shared detached-script completion.
/// What:
///     `complete_detached_with_runner` waits for one detached guest script's status line through the runner and pulls its
///     log into the chosen folder.
/// Why:
///     `complete_detached_doctor_script` is a call to it,
///     so the doctor's long script is awaited and pulled the same way the shared helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { completeDetachedWithRunner } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// Import the shared shared-folder preparation.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once and records the guest in `PreparedGuests`,
///     so later pushes do not ask again.
/// Why:
///     The doctor's snapshot push and its detached script starter both prepare the folder through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTheGuestSharedFolder } from './mvm-guest-shared-folder.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the two shared host command operations.
/// What:
///     `host(runner, logFolder, program, args, log, timeout)` runs one logged host command;
///     `recipe(runner, facts, step, extraWords, backend)` runs one ZFS guest recipe step.
/// Why:
///     `build_doctor_snapshot` logs its `tar` and `mvm push` host commands through the first,
///     and `run_recipe_step` runs a recipe step through the second.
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
///     `ProgramRunner` is the trait a runner implements to run one step with both streams in its log and one host query.
/// Why:
///     Every binding here is generic in `Runner: ProgramRunner`,
///     so tests drive them with a scripted runner and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the two shared step runners the detached script starter calls.
/// What:
///     `run_required_step_command` runs one step request and returns its status or a refusal;
///     `run_quiet_step_command` runs one whose output a run does not read.
/// Why:
///     `start_detached_doctor_script` passes both closures to `start_detached_guest_script`,
///     one for the required step and one for the quiet step.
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
///     its `mvm` argument words,
///     its hostname rule and the account its root words run as.
/// Why:
///     Each binding here takes the resolved backend to build its host commands and recipe steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared folder mode and host command bound.
/// What:
///     `FOLDER_MODE` is the octal mode `0o700` a folder the driver creates is given;
///     `HOST_COMMAND_TIMEOUT_MS` is the milliseconds one host command may take.
/// Why:
///     `build_doctor_snapshot` sets its snapshot folder to that mode and gives its `tar` and `mvm push` commands that
///     bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE, HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};
/// Import the guest facts records the shared operations take.
/// What:
///     `GuestFacts` holds the guest name and log folder;
///     `GuestLogFolder` holds only the log folder,
///     which the `host` helper needs.
/// Why:
///     `facts_of_chosen` builds the first from the chosen guest,
///     and `build_doctor_snapshot` builds the second for its host commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts, GuestLogFolder } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     `start_detached_doctor_script` and `complete_detached_doctor_script` take those words to build and name the detached
///     script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder,
///     the two values every command and log path is built from.
/// Why:
///     Every binding here takes one `GuestChosen` to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared detached guest script starter.
/// What:
///     `start_detached_guest_script` builds a detached script's command line,
///     makes the guest's shared folder through the closures it is given,
///     starts it and writes its log.
/// Why:
///     `start_detached_doctor_script` wraps it with the driver's runner and prepared state,
///     so the doctor's long build and arm scripts start the shared way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses repeated slashes,
///     the way Node's `path.join` does.
/// Why:
///     `build_doctor_snapshot` builds the snapshot folder and archive paths with it so they match the TypeScript driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(chosen.logDir, 'snapshot');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the typed refusal every guest helper returns.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every binding here answers `Result<_, GuestScriptRefusal>`,
///     so a refused host command,
///     recipe step or script reaches the caller with its class and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('mvm push exited 1; see guest-push.log');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the choice of whether a guest script's name check runs.
/// What:
///     `GuestNameCheck` says whether the started script checks the guest's hostname before it runs its words.
/// Why:
///     `start_detached_doctor_script` passes the caller's choice through to the shared detached starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestNameCheck } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so a later push skips preparing it again.
/// Why:
///     `build_doctor_snapshot` and `start_detached_doctor_script` pass a borrowed preparation state to the shared folder
///     operation,
///     keeping one state for the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the two request records the detached script starter's closures take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     `start_detached_doctor_script` writes one closure over each record type to hand to the shared starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import the shared wrapper snapshot copy.
/// What:
///     `copy_wrapper_snapshot(packageRoot, context, extra)` copies the wrapper package and the crates it links into the
///     snapshot folder with the relative links they stand at.
/// Why:
///     `build_doctor_snapshot` copies the repository-shaped source tree the guest builds from with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyWrapperSnapshot } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_wrapper_snapshot;
/// Import the shared mutable cell the detached starter's closures borrow through.
/// What:
///     `RefCell` lets a value be borrowed mutably through a shared reference,
///     checking the borrow at run time instead of compile time (its sync sibling is `Mutex` or `RwLock`).
/// Why:
///     `start_detached_doctor_script` hands three closures to the shared starter,
///     and each needs the same runner and prepared state mutably at call time;
///     the cell is what lets all three share them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runnerCell = { current: runner };
/// ```
use std::cell::RefCell;
/// Import the filesystem calls the snapshot setup uses.
/// What:
///     `symlink_metadata` inspects a path without following a link,
///     `remove_dir_all` and `remove_file` remove the old entry by its kind,
///     `create_dir_all` makes the snapshot folder and its parents,
///     `set_permissions` sets the owner-only mode and `Permissions` carries it.
/// Why:
///     `remove_old_snapshot` and `build_doctor_snapshot` replace an old snapshot and make a fresh owner-only folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync, mkdirSync, chmodSync, rmSync } from 'node:fs';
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
///     `PermissionsExt` is the trait whose `from_mode` makes a `Permissions` value out of an octal mode number.
/// Why:
///     `build_doctor_snapshot` needs `Permissions::from_mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(context, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the bindings take the package root borrowed and build owned snapshot paths.
/// Why:
///     `build_doctor_snapshot` builds an owned `PathBuf` for the snapshot folder and passes borrowed paths to the
///     filesystem calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Build the shared host facts record from a chosen guest.
pub fn facts_of_chosen(chosen: &GuestChosen) -> GuestFacts {
    return GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
}

/// Run one ZFS guest recipe step through the shared recipe helper.
pub fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    step: &str,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = facts_of_chosen(chosen);
    let extra_words: Vec<String> = Vec::new();
    return recipe(runner, &facts, step, extra_words.as_slice(), backend);
}

/// Remove an old snapshot path or ignore its absence.
fn remove_old_snapshot(context: &Path) -> Result<(), GuestScriptRefusal> {
    let found = match symlink_metadata(context) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    let removed: std::io::Result<()> = if found.is_dir() {
        remove_dir_all(context)
    } else {
        remove_file(context)
    };
    return match removed {
        Ok(()) => Ok(()),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}

/// Build the doctor snapshot archive and push it into the guest.
pub fn build_doctor_snapshot<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    let context_text: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from("snapshot"),
    ]);
    let context: PathBuf = PathBuf::from(context_text.as_str());
    remove_old_snapshot(context.as_path())?;
    if let Err(error) = create_dir_all(context.as_path()) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if let Err(error) = set_permissions(context.as_path(), Permissions::from_mode(FOLDER_MODE)) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if let Err(error) = copy_wrapper_snapshot(package_root, context.as_path(), &[]) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let tarball: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from("subject.tar.gz"),
    ]);
    let tar_words: Vec<String> = vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        tarball.clone(),
        String::from("--exclude=target"),
        String::from("--exclude=node_modules"),
        String::from("--directory"),
        context_text,
        String::from("."),
    ];
    host(
        runner,
        &log_folder,
        "tar",
        tar_words.as_slice(),
        "host-package.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    ensure_guest_shared_folder(runner, prepared, backend, chosen)?;
    let mut push_words: Vec<String> = backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(tarball);
    push_words.push(backend.push_destination_of("subject.tar.gz"));
    return host(
        runner,
        &log_folder,
        "mvm",
        push_words.as_slice(),
        "guest-push.log",
        HOST_COMMAND_TIMEOUT_MS,
    );
}

/// Start one detached doctor script through a runner and shared folder state.
pub fn start_detached_doctor_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    name_check: GuestNameCheck,
) -> Result<(), GuestScriptRefusal> {
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(prepared);
    return start_detached_guest_script(
        chosen,
        script,
        log,
        timeout_milliseconds,
        name_check,
        words,
        |call_chosen: &GuestChosen, _call_words: &GuestScriptBackendWords| {
            let mut borrowed_runner = runner_cell.borrow_mut();
            let mut borrowed_prepared = prepared_cell.borrow_mut();
            return ensure_guest_shared_folder(
                &mut **borrowed_runner,
                &mut **borrowed_prepared,
                backend,
                call_chosen,
            );
        },
        |request: &GuestStepCommandRequest| {
            let mut borrowed_runner = runner_cell.borrow_mut();
            return run_required_step_command(&mut **borrowed_runner, request);
        },
        |request: &GuestQuietCommandRequest| {
            let mut borrowed_runner = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **borrowed_runner, request);
        },
    );
}

/// Wait for one detached doctor script and pull its log.
pub fn complete_detached_doctor_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    log: &str,
    finish_timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    return complete_detached_with_runner(
        runner,
        words,
        chosen,
        log,
        finish_timeout_milliseconds,
    );
}
