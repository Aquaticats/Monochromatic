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

/// Import the host facts record and the backend resolver.
/// What:
///     `CheckGuestSlotMoveEnvironment` holds the home,
///     backend word,
///     provider record override and package root;
///     `resolve_backend` resolves the backend from the `--backend` word and `MVM_BACKEND`.
/// Why:
///     The entry resolves the backend from the environment before it makes the log folder or validates the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CheckGuestSlotMoveEnvironment, resolveBackend } from './check-guest-slot-move-backend.ts';
/// ```
use crate::check_guest_slot_move_backend::{
    CheckGuestSlotMoveEnvironment,
    resolve_backend,
};
/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     The entry returns it for an unknown step or a refused step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
/// Import the output seam and the step-finished line builder.
/// What:
///     `CheckGuestSlotMoveOutput` is the trait a run writes its lines through,
///     and `step_finished_line` formats the final line naming the step and log folder.
/// Why:
///     The entry prints that line only after the step returns success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stepFinishedLine, type CheckGuestSlotMoveOutput } from './check-guest-slot-move-output.ts';
/// ```
use crate::check_guest_slot_move_output::{
    CheckGuestSlotMoveOutput,
    step_finished_line,
};
/// Import the five step functions.
/// What:
///     `create_step`,
///     `prepare_step`,
///     `run_step`,
///     `destroy_step` and `all_step` run the driver's steps.
/// Why:
///     The entry dispatches the parsed step word to one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allStep, createStep, destroyStep, prepareStep, runStep } from './check-guest-slot-move-run.ts';
/// ```
use crate::check_guest_slot_move_run::{
    all_step,
    create_step,
    destroy_step,
    prepare_step,
    run_step,
};
/// Import the shared conversion from options to chosen guest.
/// What:
///     `guest_cli_chosen_of(options)` copies the guest name and log folder into `GuestChosen`.
/// Why:
///     The entry derives that record once and hands it to the chosen step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCliChosenOf } from './mvm-guest-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_chosen_of;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The entry is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the mode bits the log folder is created with.
/// What:
///     `FOLDER_MODE` is the permission mode for folders the driver makes,
///     readable only by their owner.
/// Why:
///     The log folder holds guest logs and the wrapper snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     The entry reads the step word and log folder from the request's options and passes them to the steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The entry hands one to the chosen step
///     and the whole-run step set holds one for its run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     The entry starts an empty one for the chosen step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the filesystem calls that make and check the log folder.
/// What:
///     `Permissions` holds the folder's mode bits;
///     `create_dir` makes the folder,
///     `metadata` checks whether it already exists and `set_permissions` applies the mode to an existing folder.
/// Why:
///     The entry makes the log folder with the shared mode before it validates the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, mkdir, stat } from 'node:fs/promises';
/// ```
use std::fs::{
    Permissions,
    create_dir,
    metadata,
    set_permissions,
};
/// Import the Unix extension trait that states a permission's mode bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` builds a `Permissions` from mode bits.
/// Why:
///     The log folder check compares an existing folder's mode through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await stat(logDir)).mode & 0o777;
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path.
/// Why:
///     The log folder helper borrows the path it checks and chmods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // logDir as a path value
/// ```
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
