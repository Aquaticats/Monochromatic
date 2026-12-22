//! What:
//!  One slot-state guest driver command:
//!  backend resolution,
//!  log folder,
//!  step dispatch and final line.
//! Why:
//!  The TypeScript resolves its backend before it makes the log folder,
//!  creates the log folder before it validates the step word,
//!  runs one of five steps and prints a finished line only after success.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! const step = steps[chosen.step]; if (step === undefined) throw new Error(...);
//! await step(chosen);
//! console.log(`git-policy slot-state guest: step '${chosen.step}' finished; logs in ${chosen.logDir}`);
//! ```

use crate::check_guest_slot_move_backend::{
    CheckGuestSlotMoveEnvironment,
    resolve_backend,
};
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
use crate::check_guest_slot_move_output::{
    CheckGuestSlotMoveOutput,
    step_finished_line,
};
use crate::check_guest_slot_move_run::{
    all_step,
    create_step,
    destroy_step,
    prepare_step,
    run_step,
};
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_chosen_of;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::fs::{
    Permissions,
    create_dir,
    metadata,
    set_permissions,
};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// What:
///  The five step words the driver dispatches and names in its unknown-step refusal.
/// Why:
///  One list keeps the accepted steps and the refusal's order in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, run, destroy, all };
/// ```
pub const STEP_WORDS: [&str; 5] = ["create", "prepare", "run", "destroy", "all"];

/// What:
///  One parsed driver invocation.
/// Why:
///  The binary and a caller hand the shared options and the backend flag together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { options: GuestDriverOptions; backendFlagWord?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestSlotMoveRequest {
    /// The step word and shared driver flags.
    pub options: GuestDriverOptions,
    /// The `--backend` word the command line gave,
    /// absent when it gave none.
    pub backend_flag_word: Option<String>,
}

/// What:
///  Make the log folder and any missing parents with owner-only permissions.
/// Why:
///  The TypeScript `mkdir` creates nested folders with its mode and leaves existing folders alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn ensure_log_directory(path: &Path) -> Result<(), CheckGuestSlotMoveError> {
    match metadata(path) {
        Ok(found) => {
            if found.is_dir() {
                return Ok(());
            }
            return Err(CheckGuestSlotMoveError::plain(format!(
                "EEXIST: file already exists, mkdir '{}'",
                path.to_string_lossy()
            )));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        ensure_log_directory(parent)?;
    }
    if let Err(error) = create_dir(path)
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    if let Err(error) = set_permissions(path, Permissions::from_mode(FOLDER_MODE)) {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    return Ok(());
}

/// What:
///  Run one slot-state driver request and print its finished line on success.
/// Why:
///  This is the reusable body the runnable CLI calls with its parsed options and real runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// console.log(...);
/// ```
pub fn run_check_guest_slot_move<Runner: ProgramRunner, Output: CheckGuestSlotMoveOutput>(
    request: &CheckGuestSlotMoveRequest,
    environment: &CheckGuestSlotMoveEnvironment,
    runner: &mut Runner,
    output: &mut Output,
) -> Result<(), CheckGuestSlotMoveError> {
    let backend = resolve_backend(
        request.backend_flag_word.as_deref(),
        environment.backend_env_word.as_deref(),
    )?;
    ensure_log_directory(Path::new(request.options.log_dir.as_str()))?;
    let chosen: GuestChosen = guest_cli_chosen_of(&request.options);
    let step: &str = request.options.step.as_str();
    let result: Result<(), CheckGuestSlotMoveError> = match step {
        "create" => create_step(runner, &backend, &chosen),
        "prepare" => prepare_step(runner, &backend, &chosen),
        "run" => {
            let mut prepared: PreparedGuests = PreparedGuests::new();
            run_step(runner, &backend, environment, &chosen, &mut prepared)
        }
        "destroy" => destroy_step(runner, &backend, &chosen),
        "all" => all_step(
            runner,
            &backend,
            environment,
            &chosen,
            request.options.keep_guest,
            output,
        ),
        other => Err(CheckGuestSlotMoveError::plain(format!(
            "unknown step '{other}'; use {}",
            STEP_WORDS.join(", ")
        ))),
    };
    result?;
    output.stdout_line(
        step_finished_line(step, request.options.log_dir.as_str()).as_str(),
    );
    return Ok(());
}
