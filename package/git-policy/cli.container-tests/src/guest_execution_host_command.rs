//! What:
//!  The host side of a guest run:
//!  a logged required command,
//!  one ZFS binding recipe step,
//!  and the checkout snapshot pushed into the guest.
//! Why:
//!  The TypeScript module `mvm-guest-host-command.ts` gives every driver one host command shape,
//!  one recipe step wrapper and one snapshot push.
//!  The command runner is injected so tests replay answers while production uses the shared supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await host({ chosen, command: 'mvm', args: [...], log: 'host-mvm-list.log' });
//! await recipe({ chosen, step: 'prepare', backend });
//! await pushWorktreeSnapshot({ chosen });
//! ```

// Import the runner seam and the bounded step helpers.
// Why: Host commands and recipe steps all run through the same injectable runner.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runRequiredStepCommand, runVisibleStepCommand } from './mvm-guest-step-command.ts';
// ```
use crate::guest_execution_program_runner::ProgramRunner;

// Import the step helper functions over the runner.
// Why: They build the typed requests and preserve the captured refusals.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runRequiredStepCommand } from './mvm-guest-step-command.ts';
// ```
use crate::guest_execution_step_commands::{
    run_required_step_command,
    run_visible_step_command,
};

// Import the recipe request builders and failure sentence.
// Why: The recipe's argument order and refusal wording are already captured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { guestRecipePath, recipeStepRequest, recipeWords, recipeFailure } from './mvm-guest-recipe-step.ts';
// ```
use crate::guest_options_recipe_step::{
    guest_recipe_argument_words_for,
    guest_recipe_path,
    guest_recipe_step_failure,
    recipe_step_request_for_chosen,
};

// Import the backend record, guest facts and log-folder models.
// Why: They are the existing typed models every host helper reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestBackend } from './mvm-guest-backend.ts';
// import type { GuestFacts, GuestLogFolder } from './mvm-guest-guest-facts.ts';
// ```
use crate::guest_options_backend::GuestBackend;
use crate::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};

// Import the bounds each host command uses.
// Why: A logged step has one bound and a recipe step has its own longer bound.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HOST_COMMAND_TIMEOUT_MS, RECIPE_STEP_TIMEOUT_MS } from './mvm-guest-bounds.ts';
// ```
use crate::guest_options_bounds::{
    HOST_COMMAND_TIMEOUT_MS,
    RECIPE_STEP_TIMEOUT_MS,
};

// Import the quiet request and step request models.
// Why: They are the typed commands the runner accepts.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestQuietCommandRequest, GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
// ```
use crate::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

// Import the guest driver refusal type.
// Why: A failed required step or recipe step returns that refusal.
//
// In TS you'd write (pseudocode):
// ```ts
// throw new GuestDriverError(message);
// ```
use crate::guest_script_refusal::GuestScriptRefusal;

// Import the Node-compatible log path join.
// Why: Log names are joined with the captured POSIX rules.
//
// In TS you'd write (pseudocode):
// ```ts
// import { join } from 'node:path';
// ```
use crate::guest_script_host_paths::join_posix;

// Import the existing snapshot entry list and tree copy helper.
// Why: The snapshot list is owned by the snapshot module and must not be repeated here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { copyWrapperSnapshot } from './native-wrapper-snapshot.ts';
// ```
use crate::fuzz_options_copy_entry::copy_tree;
use crate::fuzz_options_snapshot::wrapper_snapshot_entries;

// Import filesystem removal, creation and permissions.
// Why: The snapshot folder is replaced and given its owner-only mode.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mkdir, rm } from 'node:fs/promises';
// ```
use std::fs::{
    Permissions,
    create_dir_all,
    remove_dir_all,
    remove_file,
    set_permissions,
    symlink_metadata,
};

// Import the Unix permission mode constructor.
// Why: The snapshot folder mode is set explicitly, independent of the umask.
//
// In TS you'd write (pseudocode):
// ```ts
// mkdir(context, { recursive: true, mode: FOLDER_MODE });
// ```
use std::os::unix::fs::PermissionsExt;

// Import `Path` and `PathBuf` for the snapshot folders.
// Why: The snapshot list and copy helper operate on filesystem paths.
//
// In TS you'd write (pseudocode):
// ```ts
// import { join } from 'node:path';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// Run one host command whose whole output goes to its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await host({ chosen, command, args, log, timeoutMilliseconds });
/// ```
pub fn host<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestLogFolder,
    command: &str,
    args: &[String],
    log: &str,
    timeout_milliseconds: i64,
) -> Result<(), GuestScriptRefusal> {
    // Build the existing required-step request and run it through the injected runner.
    // Why: Its log, kept failed output and refusal come from the shared step model.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runRequiredStepCommand({ logDirectory: chosen.logDir, program: command, argumentWords: args, log, timeoutMilliseconds });
    // ```
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: command.to_owned(),
        argument_words: args.to_vec(),
        log: log.to_owned(),
        timeout_milliseconds,
    };
    return run_required_step_command(runner, &request);
}

/// Run one step of the ZFS binding's guest recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step, extraArgumentWords, backend });
/// ```
pub fn recipe<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestFacts,
    step: &str,
    extra_argument_words: &[String],
    backend: &GuestBackend,
) -> Result<(), GuestScriptRefusal> {
    // Build the recipe request and its argument words, run visibly, and refuse nonzero.
    // Why: The recipe owns guest creation, preparation and destruction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runVisibleStepCommand({ program: 'node', argumentWords: [recipePath, step, ...], timeoutMilliseconds: RECIPE_STEP_TIMEOUT_MS });
    // if (status !== 0) throw new GuestDriverError(`the guest recipe's ${step} step exited ${status}`);
    // ```
    let request = recipe_step_request_for_chosen(step, extra_argument_words, chosen);
    let recipe_path: PathBuf = guest_recipe_path();
    let argument_words: Vec<String> =
        guest_recipe_argument_words_for(recipe_path.as_path(), &request, backend);
    let quiet_request: GuestQuietCommandRequest = GuestQuietCommandRequest {
        program: String::from("node"),
        argument_words,
        timeout_milliseconds: RECIPE_STEP_TIMEOUT_MS,
    };
    let status: i32 = run_visible_step_command(runner, &quiet_request)?;
    if status != 0 {
        let failure = guest_recipe_step_failure(step, status);
        return Err(GuestScriptRefusal::guest_driver(
            failure.message().to_owned(),
        ));
    }
    return Ok(());
}

/// Remove an old snapshot folder or file,
/// ignoring an absent path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(context, { recursive: true, force: true });
/// ```
fn remove_old_snapshot(context: &Path) -> Result<(), GuestScriptRefusal> {
    // Inspect the path first so a folder, a file and absence each have one branch.
    // Why: `rm --force --recursive` removes either shape and ignores absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rm(context, { recursive: true, force: true });
    // ```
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

/// Copy every wrapper snapshot entry into one build context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyWrapperSnapshot({ context });
/// ```
fn copy_the_wrapper_snapshot(
    package_root: &Path,
    context: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Attempt every entry and count failures, as the captured copy does.
    // Why: One missing crate entry must not hide another missing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copySnapshotEntries({ context, entries: wrapperSnapshotEntries({ context }) });
    // ```
    let entries = wrapper_snapshot_entries(package_root, context);
    let mut failed_entries: usize = 0;
    for entry in entries {
        if copy_tree(&entry.from, &entry.to, true).is_err() {
            failed_entries = failed_entries.saturating_add(1);
        }
    }
    if failed_entries > 0 {
        return Err(GuestScriptRefusal::plain(format!(
            "Copying {failed_entries} snapshot entries into {} failed.",
            context.to_string_lossy()
        )));
    }
    return Ok(());
}

/// Push this checkout into a guest as one archive,
/// ready for the guest to build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushWorktreeSnapshot({ chosen });
/// ```
pub fn push_worktree_snapshot<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    // Replace the snapshot folder, copy the wrapper snapshot, pack it and push it.
    // Why: The archive is the tree the guest builds from and sits beside the run's logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = join(chosen.logDir, 'snapshot');
    // await rm(context, { recursive: true, force: true });
    // await mkdir(context, { recursive: true, mode: FOLDER_MODE });
    // await copyWrapperSnapshot({ context });
    // const tarball = join(chosen.logDir, 'subject.tar.gz');
    // await host({ chosen, command: 'tar', args: ['--create', '--gzip', '--file', tarball, '--exclude=target', '--directory', context, '.'], log: 'host-package.log' });
    // await host({ chosen, command: 'mvm', args: [...backend.mvmArgumentWords, 'push', chosen.name, tarball, backend.pushDestinationOf('subject.tar.gz')], log: 'guest-push.log' });
    // ```
    let context_text: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from("snapshot"),
    ]);
    let context: PathBuf = PathBuf::from(context_text.as_str());
    remove_old_snapshot(context.as_path())?;
    if let Err(error) = create_dir_all(context.as_path()) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if let Err(error) = set_permissions(context.as_path(), Permissions::from_mode(0o700)) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    copy_the_wrapper_snapshot(package_root, context.as_path())?;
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
        String::from("--directory"),
        context_text.clone(),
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

/// Push this checkout using the repository root above this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushWorktreeSnapshot({ chosen });
/// ```
pub fn push_worktree_snapshot_in_checkout<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
) -> Result<(), GuestScriptRefusal> {
    // Resolve the package folder from this crate's manifest and run the snapshot push.
    // Why: A production run never depends on the directory it started in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package_root: &Path = match manifest_dir.ancestors().nth(2) {
        Some(found) => found,
        None => return Err(GuestScriptRefusal::plain(String::from(
            "the package folder above this crate could not be found",
        ))),
    };
    return push_worktree_snapshot(runner, backend, chosen, package_root);
}
