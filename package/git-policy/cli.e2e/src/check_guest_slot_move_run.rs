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

/// Import the host facts record and the backend-word lookup.
/// What:
///     `CheckGuestSlotMoveEnvironment` holds the home,
///     backend word,
///     provider record override and package root;
///     `backend_words_for` applies the virtual provider's hostname rule to the backend's words.
/// Why:
///     The run step reads the provider record folder and builds the words its guest script runs with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { backendWordsFor, type CheckGuestSlotMoveEnvironment } from './check-guest-slot-move-backend.ts';
/// ```
use crate::check_guest_slot_move_backend::{
    CheckGuestSlotMoveEnvironment,
    backend_words_for,
};
/// Import the detached crate-build start.
/// What:
///     `build_detached` pushes the crate-build script and waits for its status line and log.
/// Why:
///     The run step builds the arm target inside the guest through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildDetached } from './check-guest-slot-move-build.ts';
/// ```
use crate::check_guest_slot_move_build::build_detached;
/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     Every step function here answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
/// Import the guest command runner.
/// What:
///     `run_guest_script_with_words` runs one script through `mvm exec` with the chosen backend words and reads its log.
/// Why:
///     The run step runs its arm script through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestScriptWithWords } from './check-guest-slot-move-guest.ts';
/// ```
use crate::check_guest_slot_move_guest::run_guest_script_with_words;
/// Import the arm script builder,
/// its pulled log name,
/// the guest arm bound and the marker check.
/// What:
///     `ARM_LOG_NAME` is the pulled arm log;
///     `ARM_TIMEOUT_MS` the guest arm bound;
///     `arm_script(name, words)` builds the arm script and `require_pulled_markers(pulled)` refuses a log missing a marker.
/// Why:
///     The run step writes that script,
///     pulls that log,
///     runs it under that bound and checks every marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG_NAME, ARM_TIMEOUT_MS, armScript, requirePulledMarkers } from './check-guest-slot-move-markers.ts';
/// ```
use crate::check_guest_slot_move_markers::{
    ARM_LOG_NAME,
    ARM_TIMEOUT_MS,
    arm_script,
    require_pulled_markers,
};
/// Import the output seam and its three lines.
/// What:
///     `CheckGuestSlotMoveOutput` is the trait a run prints through;
///     `kept_guest_line` the keep line,
///     `no_guest_destroyed_line` the error when creation made no guest to destroy and `destroy_also_failed_line` the
///     second error when destruction refused.
/// Why:
///     The `all` step prints those lines through that seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyAlsoFailedLine, keptGuestLine, noGuestDestroyedLine, type CheckGuestSlotMoveOutput } from './check-guest-slot-move-output.ts';
/// ```
use crate::check_guest_slot_move_output::{
    CheckGuestSlotMoveOutput,
    destroy_also_failed_line,
    kept_guest_line,
    no_guest_destroyed_line,
};
/// Import the wrapper snapshot folder builder.
/// What:
///     `prepare_wrapper_snapshot(packageRoot, logDir)` replaces the snapshot folder with copies of the wrapper
///     entries and answers its path.
/// Why:
///     The run step pushes that folder into the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareWrapperSnapshot } from './check-guest-slot-move-snapshot.ts';
/// ```
use crate::check_guest_slot_move_snapshot::prepare_wrapper_snapshot;
/// Import the shared shared-folder preparation.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once and records the guest in `PreparedGuests`.
/// Why:
///     The run step readies the shared folder before the tar and push host commands run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen, backend });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the host tar and recipe helpers.
/// What:
///     `host` runs one host command with a log and bound;
///     `recipe` runs one named `mvm` guest recipe step.
/// Why:
///     The run step packs and pushes with `host` and the create,
///     prepare and destroy steps run through `recipe`.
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
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     Every step function here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     Every step takes the resolved backend to run its recipe step or build script words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the host command bound.
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the bound every logged host command gets,
///     in milliseconds.
/// Why:
///     The tar and push host commands run under that bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_COMMAND_TIMEOUT_MS = 600_000;
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts and log folder records.
/// What:
///     `GuestFacts` holds the guest's name and log folder;
///     `GuestLogFolder` holds just the log folder its host commands write into.
/// Why:
///     The steps convert the chosen guest into one of them for `host` and `recipe`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts, GuestLogFolder } from './mvm-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     Every step function takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path words with forward slashes for a path the guest or a POSIX log path reads.
/// Why:
///     The snapshot and push commands name guest paths joined that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinPosix } from './mvm-guest-host-paths.ts';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     Each step hands its caller's preparation state to the shared folder helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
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
    Failed(
        /// The first failure,
        /// reported after destruction finishes.
        CheckGuestSlotMoveError,
    ),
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
