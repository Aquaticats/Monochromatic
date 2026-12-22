//! What:
//!  The four slot-state guest steps and the `all` lifecycle.
//! Why:
//!  The TypeScript driver's `run` step copies the wrapper snapshot,
//!  creates the shared folder,
//!  pushes the archive,
//!  builds the arm detached,
//!  runs the arm,
//!  pulls the arm log and checks every marker line.
//!  The `all` step keeps its own destruction order,
//!  including its lines when creation failed or destruction refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await create(chosen);
//! await prepare(chosen);
//! await run(chosen);
//! await destroy(chosen);
//! ```

use crate::check_guest_slot_move_backend::{
    CheckGuestSlotMoveEnvironment,
    backend_words_for,
};
use crate::check_guest_slot_move_build::build_detached;
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
use crate::check_guest_slot_move_guest::run_guest_script_with_words;
use crate::check_guest_slot_move_markers::{
    ARM_LOG_NAME,
    ARM_TIMEOUT_MS,
    arm_script,
    require_pulled_markers,
};
use crate::check_guest_slot_move_output::{
    CheckGuestSlotMoveOutput,
    destroy_also_failed_line,
    kept_guest_line,
    no_guest_destroyed_line,
};
use crate::check_guest_slot_move_snapshot::prepare_wrapper_snapshot;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::{
    host,
    recipe,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// What:
///  The host log name for packing the snapshot archive.
/// Why:
///  The driver names the one log its tar call writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'host-package.log'
/// ```
const HOST_PACKAGE_LOG: &str = "host-package.log";

/// What:
///  The host log name for pushing the subject archive.
/// Why:
///  A failed push keeps its output in this log's `.failed` copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'guest-push.log'
/// ```
const GUEST_PUSH_LOG: &str = "guest-push.log";

/// What:
///  The host log name for the arm script run.
/// Why:
///  The guest's own output and the host refusal both name this log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'guest-slot-state.log'
/// ```
const ARM_RUN_LOG: &str = "guest-slot-state.log";

/// What:
///  The host log name for pulling the arm's log back.
/// Why:
///  A failed pull keeps its output in this log's `.failed` copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'host-pull-slot-state.log'
/// ```
const ARM_PULL_LOG: &str = "host-pull-slot-state.log";

/// What:
///  The archive name the snapshot tar call creates.
/// Why:
///  The guest's build script unpacks this file from the shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'subject.tar.gz'
/// ```
const SUBJECT_TARBALL: &str = "subject.tar.gz";

/// What:
///  Run one step of the ZFS binding's guest recipe for the chosen guest.
/// Why:
///  Create,
///  prepare and destroy share the shared recipe operation and its argv order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step });
/// ```
fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    step: &str,
) -> Result<(), CheckGuestSlotMoveError> {
    let facts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    return match recipe(runner, &facts, step, &[], backend) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(CheckGuestSlotMoveError::from(refusal)),
    };
}

/// What:
///  Run the `create` step with the shared recipe operation.
/// Why:
///  The recipe owns the guest's creation and its virtual-machine words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step: 'create' });
/// ```
pub fn create_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
) -> Result<(), CheckGuestSlotMoveError> {
    return run_recipe_step(runner, backend, chosen, "create");
}

/// What:
///  Run the `prepare` step with the shared recipe operation.
/// Why:
///  The recipe owns OpenZFS and the Rust toolchain inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step: 'prepare' });
/// ```
pub fn prepare_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
) -> Result<(), CheckGuestSlotMoveError> {
    return run_recipe_step(runner, backend, chosen, "prepare");
}

/// What:
///  Run the `destroy` step with the shared recipe operation.
/// Why:
///  The recipe takes the throwaway guest away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step: 'destroy' });
/// ```
pub fn destroy_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
) -> Result<(), CheckGuestSlotMoveError> {
    return run_recipe_step(runner, backend, chosen, "destroy");
}

/// What:
///  Run the `run` step:
///  snapshot,
///  push,
///  build,
///  arm and check its pulled markers.
/// Why:
///  Every command must keep the driver's order and each log name the driver names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(context, { recursive: true, force: true });
/// await mkdir(context, { recursive: true, mode: FOLDER_MODE });
/// await copyWrapperSnapshot({ context });
/// await host({ chosen, command: 'tar', args: [...], log: 'host-package.log' });
/// await ensureTheGuestSharedFolder({ chosen });
/// await host({ chosen, command: 'mvm', args: [...], log: 'guest-push.log' });
/// await buildDetached({ chosen });
/// await guest({ chosen, script: arm, log: 'guest-slot-state.log', timeoutMilliseconds: ARM_TIMEOUT_MS * 2 });
/// await host({ chosen, command: 'mvm', args: [... pull ...], log: 'host-pull-slot-state.log' });
/// // read pulledPath and require EXPECTED_MARKERS
/// ```
pub fn run_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    environment: &CheckGuestSlotMoveEnvironment,
    chosen: &GuestChosen,
    prepared: &mut PreparedGuests,
) -> Result<(), CheckGuestSlotMoveError> {
    let records_directory = environment.records_directory();
    let words = backend_words_for(backend, chosen.name.as_str(), records_directory.as_path());
    let context: String =
        prepare_wrapper_snapshot(environment.package_root.as_path(), chosen.log_dir.as_str())?;
    let tarball: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from(SUBJECT_TARBALL),
    ]);
    let log_folder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let tar_words: Vec<String> = vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        tarball.clone(),
        String::from("--exclude=target"),
        String::from("--directory"),
        context,
        String::from("."),
    ];
    if let Err(refusal) = host(
        runner,
        &log_folder,
        "tar",
        tar_words.as_slice(),
        HOST_PACKAGE_LOG,
        HOST_COMMAND_TIMEOUT_MS,
    ) {
        return Err(CheckGuestSlotMoveError::from(refusal));
    }
    if let Err(refusal) = ensure_guest_shared_folder(runner, prepared, backend, chosen) {
        return Err(CheckGuestSlotMoveError::from(refusal));
    }
    let mut push_words: Vec<String> = backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(tarball);
    push_words.push(backend.push_destination_of(SUBJECT_TARBALL));
    if let Err(refusal) = host(
        runner,
        &log_folder,
        "mvm",
        push_words.as_slice(),
        GUEST_PUSH_LOG,
        HOST_COMMAND_TIMEOUT_MS,
    ) {
        return Err(CheckGuestSlotMoveError::from(refusal));
    }
    let _build_log: String = build_detached(runner, backend, &words, chosen, prepared)?;
    let script: String = arm_script(chosen.name.as_str(), &words);
    let _arm_output: String = run_guest_script_with_words(
        runner,
        &words,
        chosen,
        script.as_str(),
        ARM_RUN_LOG,
        ARM_TIMEOUT_MS * 2,
    )?;
    let pulled_path: String = join_posix(&[
        chosen.log_dir.clone(),
        ARM_LOG_NAME.to_owned(),
    ]);
    let mut pull_words: Vec<String> = backend.mvm_argument_words.clone();
    pull_words.push(String::from("pull"));
    pull_words.push(chosen.name.clone());
    pull_words.push(format!("{}/{}", backend.guest_shared_folder, ARM_LOG_NAME));
    pull_words.push(pulled_path.clone());
    if let Err(refusal) = host(
        runner,
        &log_folder,
        "mvm",
        pull_words.as_slice(),
        ARM_PULL_LOG,
        HOST_COMMAND_TIMEOUT_MS,
    ) {
        return Err(CheckGuestSlotMoveError::from(refusal));
    }
    let pulled: String = match std::fs::read_to_string(pulled_path.as_str()) {
        Ok(text) => text,
        Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
    };
    require_pulled_markers(pulled.as_str())?;
    return Ok(());
}

/// What:
///  How the create,
///  prepare and run stretch of an `all` run ended.
/// Why:
///  Destruction must run after a refused stretch and the first failure must be reported afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestWorkEnding = { kind: 'ended' } | { kind: 'failed'; error: Error };
/// ```
enum GuestWorkEnding {
    /// The stretch ran to its end.
    Ended,
    /// The stretch refused and kept the failure to report after destruction.
    Failed(CheckGuestSlotMoveError),
}

/// What:
///  Create,
///  prepare,
///  run and destroy,
///  keeping or reporting the guest as the flags ask.
/// Why:
///  The TypeScript `all` step prints the keep line,
///  prints the no-guest-destroyed line only when destruction was asked,
///  and reports a destruction failure beside the first failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = await guestWork({ chosen, made });
/// if (keepGuest && made.created) console.log(...);
/// else if (!keepGuest && made.created) await destroyedAfter({ chosen, holdsAFailure: ending.kind === 'failed' });
/// else if (!keepGuest) console.error(...);
/// if (ending.kind === 'failed') throw ending.error;
/// ```
pub fn all_step<Runner: ProgramRunner, Output: CheckGuestSlotMoveOutput>(
    runner: &mut Runner,
    backend: &GuestBackend,
    environment: &CheckGuestSlotMoveEnvironment,
    chosen: &GuestChosen,
    keep_guest: bool,
    output: &mut Output,
) -> Result<(), CheckGuestSlotMoveError> {
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut made_created: bool = false;
    let work = {
        let created = &mut made_created;
        let mut attempt = |call_runner: &mut Runner| -> Result<(), CheckGuestSlotMoveError> {
            create_step(call_runner, backend, chosen)?;
            *created = true;
            prepare_step(call_runner, backend, chosen)?;
            return run_step(call_runner, backend, environment, chosen, &mut prepared);
        };
        attempt(runner)
    };
    let ending = match work {
        Ok(()) => GuestWorkEnding::Ended,
        Err(error) => GuestWorkEnding::Failed(error),
    };
    if keep_guest && made_created {
        output.stdout_line(kept_guest_line(chosen.name.as_str()).as_str());
    } else if !keep_guest && made_created {
        let holds_failure: bool = matches!(ending, GuestWorkEnding::Failed(_));
        if let Err(destruction) = destroy_step(runner, backend, chosen) {
            if holds_failure {
                output.stderr_line(
                    destroy_also_failed_line(chosen.name.as_str(), &destruction).as_str(),
                );
            } else {
                return Err(destruction);
            }
        }
    } else if !keep_guest {
        output.stderr_line(no_guest_destroyed_line(chosen.name.as_str()).as_str());
    }
    return match ending {
        GuestWorkEnding::Ended => Ok(()),
        GuestWorkEnding::Failed(error) => Err(error),
    };
}
