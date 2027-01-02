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

/// Import the injectable runner trait:
/// host commands,
/// recipe steps and the snapshot push all run through it.
use crate::guest_execution_program_runner::ProgramRunner;

/// Import the two step helpers:
/// one refuses on a nonzero exit,
/// the other only records the outcome.
use crate::guest_execution_step_commands::{
    run_required_step_command,
    run_visible_step_command,
};

/// Import the recipe path,
/// argument words,
/// request builder and failure sentence so one recipe step is built the captured way.
use crate::guest_options_recipe_step::{
    guest_recipe_argument_words_for,
    guest_recipe_path,
    guest_recipe_step_failure,
    recipe_step_request_for_chosen,
};

/// Import the backend record:
/// a recipe step names the backend it prepares for.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the guest facts and log folder records each host helper reads its guest name,
/// timeout and log directory from.
use crate::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};

/// Import the two captured bounds and the shared owner-only folder mode:
/// a logged host command's bound,
/// a recipe step's longer one and the folder mode a snapshot folder receives.
use crate::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
    RECIPE_STEP_TIMEOUT_MS,
};

/// Import the shared folder preparation the doctor snapshot push runs before its push.
use crate::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the chosen guest record that names the guest whose shared folder is prepared.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the prepared-guests state that remembers which guests had their shared folder made.
use crate::guest_script_shared_folder::PreparedGuests;

/// Import the quiet and logged step request records the runner accepts.
use git_policy_rented_try::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// Import the guest driver refusal type a failed required or recipe step answers with.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;

/// Import the POSIX path join so log names are joined the captured way.
use git_policy_rented_try::guest_script_host_paths::join_posix;

/// Import the shared wrapper snapshot copy so every snapshot copies the one entry list.
use crate::source_snapshot_wrapper::copy_wrapper_snapshot;

/// Import the filesystem calls that replace the snapshot folder and its owner-only mode.
use std::fs::{
    Permissions,
    create_dir_all,
    remove_dir_all,
    remove_file,
    set_permissions,
    symlink_metadata,
};

/// Import the permission-mode constructor so the snapshot folder mode is set independent of the umask.
use std::os::unix::fs::PermissionsExt;

/// Import both path types:
/// the borrowed path reads a snapshot entry's metadata,
/// while the owned path builds the snapshot folders.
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
pub fn remove_old_snapshot(context: &Path) -> Result<(), GuestScriptRefusal> {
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

/// Replace one snapshot folder with a fresh owner-only folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(context, { recursive: true, force: true });
/// await mkdir(context, { recursive: true, mode: FOLDER_MODE });
/// ```
pub fn prepare_snapshot_folder(context: &Path) -> Result<(), GuestScriptRefusal> {
    // Remove any old entry, then make the folder and force its owner-only mode.
    // Why: Every guest snapshot starts empty and private to its owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // removeOldSnapshot(context);
    // createDirAll(context);
    // setPermissions(context, FOLDER_MODE);
    // ```
    remove_old_snapshot(context)?;
    if let Err(error) = create_dir_all(context) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if let Err(error) = set_permissions(context, Permissions::from_mode(FOLDER_MODE)) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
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
    return push_worktree_snapshot_through(runner, backend, chosen, package_root, None);
}

/// Push this checkout into a guest after making the guest's shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen, backend });
/// await pushWorktreeSnapshot({ chosen });
/// ```
pub fn push_worktree_snapshot_with_shared_folder<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    package_root: &Path,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    return push_worktree_snapshot_through(
        runner,
        backend,
        &facts,
        package_root,
        Some((prepared, chosen)),
    );
}

/// Replace the snapshot folder,
/// copy the wrapper snapshot,
/// pack it and push it,
/// optionally making the guest's shared folder between the archive and the push.
fn push_worktree_snapshot_through<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestFacts,
    package_root: &Path,
    shared_folder: Option<(&mut PreparedGuests, &GuestChosen)>,
) -> Result<(), GuestScriptRefusal> {
    // Replace the snapshot folder, copy the wrapper snapshot, pack it and push it.
    // Why: The archive is the tree the guest builds from and sits beside the run's logs.
    let context_text: String = join_posix(&[chosen.log_dir.clone(), String::from("snapshot")]);
    let context: PathBuf = PathBuf::from(context_text.as_str());
    prepare_snapshot_folder(context.as_path())?;
    if let Err(error) = copy_wrapper_snapshot(package_root, context.as_path(), &[]) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let tarball: String = join_posix(&[chosen.log_dir.clone(), String::from("subject.tar.gz")]);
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
    if let Some((prepared, chosen_guest)) = shared_folder {
        ensure_guest_shared_folder(runner, prepared, backend, chosen_guest)?;
    }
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
        None => {
            return Err(GuestScriptRefusal::plain(String::from(
                "the package folder above this crate could not be found",
            )));
        }
    };
    return push_worktree_snapshot(runner, backend, chosen, package_root);
}
