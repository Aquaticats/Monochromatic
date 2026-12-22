//! Concrete bindings of the ZFS doctor driver over the shared guest operations.

use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::{
    host,
    recipe,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};
use git_policy_cli_container_tests::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_wrapper_snapshot;
use std::cell::RefCell;
use std::fs::{
    Permissions,
    create_dir_all,
    remove_dir_all,
    remove_file,
    set_permissions,
    symlink_metadata,
};
use std::os::unix::fs::PermissionsExt;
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
