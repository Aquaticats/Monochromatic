//! What:
//!  The host-side commands that push a snapshot and the typed refusals they produce.
//! Why:
//!  Snapshot functions write the name list themselves and hand tar,
//!  the shared-folder preparation and mvm push to a runner that tests can stand in for.
//!  Captured from `native-rented-machine-worktree-snapshot.ts` and `native-rented-gate-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // host({ chosen, command, args, log, timeoutMilliseconds }), ensureTheGuestSharedFolder({ chosen, backend })
//! ```

/// What:
/// imports crate::gate_verdict_error::NativeGateError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::gate_verdict_error::NativeGateError;
/// What:
/// imports crate::guest_options_bounds::LOG_FILE_MODE.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::guest_options_bounds::LOG_FILE_MODE;
/// What:
/// imports crate::guest_script_chosen_run::GuestChosen.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::guest_script_chosen_run::GuestChosen;
/// What:
/// imports PreparedGuests,
/// ensure_the_guest_shared_folder,
/// shared_folder_answer,
/// shared_fol.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::guest_script_shared_folder::{
    PreparedGuests,
    ensure_the_guest_shared_folder,
    shared_folder_answer,
    shared_folder_command_argument_words,
};
/// What:
/// imports GateCommandOutcome,
/// GateCommandRequest,
/// GateCommandRunner,
/// PlainGateCommands.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
};
/// What:
/// imports git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// What:
/// imports git_policy_rented_try::guest_script_host_paths::join_posix.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// What:
/// imports git_policy_rented_try::guest_script_refusal::GuestScriptRefusal.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// What:
/// imports failed_step_refusal,
/// keep_the_failed_steps_output,
/// step_text_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_step_ending::{
    failed_step_refusal,
    keep_the_failed_steps_output,
    step_text_of,
};
/// What:
/// imports git_policy_rented_try::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;
/// What:
/// imports git_policy_rented_try::rented_commit_error::RentedMachineError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_error::RentedMachineError;
/// What:
/// imports std::fmt.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::fmt;
/// What:
/// imports std::fs::OpenOptions.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::fs::OpenOptions;
/// What:
/// imports std::io::Write.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::io::Write;
/// What:
/// imports std::os::unix::fs::OpenOptionsExt.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::os::unix::fs::OpenOptionsExt;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;

/// What:
///  `SnapshotHostCommands` runs the host-side steps a snapshot push needs.
/// Why:
///  Production starts tar and mvm,
///  while tests record the argument arrays and create their own logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface SnapshotHostCommands { ensureSharedFolder(chosen, backend): Promise<void>; hostCommand(chosen, command, args, log, timeoutMilliseconds?): Promise<void> }
/// ```
pub trait SnapshotHostCommands {
    /// Make the guest shared folder when the backend mounts none.
    fn ensure_shared_folder(
        &mut self,
        chosen: &GuestChosen,
        backend: &GuestScriptBackendWords,
    ) -> Result<(), GuestScriptRefusal>;
    /// Run one host command whose output lands in the named log.
    fn host_command(
        &mut self,
        chosen: &GuestChosen,
        command: &str,
        args: &[String],
        log: &str,
        timeout_milliseconds: Option<u64>,
    ) -> Result<(), GuestScriptRefusal>;
}

/// What:
///  `SnapshotPushError` keeps the refusal class and sentence a snapshot push can produce.
/// Why:
///  Git refusals are NativeGateError or RentedMachineError,
///  host step refusals are GuestDriverError,
///  and a list write failure is an I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotPushError = NativeGateError | RentedMachineError | GuestDriverError | Error;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotPushError {
    /// A Git query through the gate command runner refused.
    NativeGate {
        /// The gate error sentence.
        error: NativeGateError,
    },
    /// A snapshot entry or tracked path sat outside the worktree.
    RentedMachine {
        /// The rented machine error sentence.
        error: RentedMachineError,
    },
    /// A host command through the guest step runner refused.
    GuestScript {
        /// The guest driver refusal.
        refusal: GuestScriptRefusal,
    },
    /// Writing the list file or resolving a path failed.
    Io {
        /// The underlying I/O sentence.
        message: String,
    },
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl SnapshotPushError {
    /// What:
    ///  `name` returns the TypeScript error class name this variant stands for.
    /// Why:
    ///  Logs and fixtures compare the class name beside the sentence.
    pub fn name(&self) -> &'static str {
        return match self {
            SnapshotPushError::NativeGate {
                ..
            } => "NativeGateError",
            SnapshotPushError::RentedMachine {
                ..
            } => "RentedMachineError",
            SnapshotPushError::GuestScript {
                refusal,
            } => refusal.name(),
            SnapshotPushError::Io {
                ..
            } => "Error",
        };
    }

    /// What:
    ///  `message` borrows the refusal sentence.
    /// Why:
    ///  Callers print the sentence without taking ownership.
    pub fn message(&self) -> String {
        return match self {
            SnapshotPushError::NativeGate {
                error,
            } => error.message().to_owned(),
            SnapshotPushError::RentedMachine {
                error,
            } => error.message().to_owned(),
            SnapshotPushError::GuestScript {
                refusal,
            } => refusal.message().to_owned(),
            SnapshotPushError::Io {
                message,
            } => message.clone(),
        };
    }
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl fmt::Display for SnapshotPushError {
    /// Write the refusal sentence alone.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl std::error::Error for SnapshotPushError {}

/// What:
///  `write_snapshot_list` writes one name per line with the owner-only log mode.
/// Why:
///  tar reads the names from this file and the list holds machine-relative paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(listPath, `${names.join('\n')}\n`, { mode: LOG_FILE_MODE });
/// ```
pub fn write_snapshot_list(
    list_path: &Path,
    names: &[String],
) -> Result<(), SnapshotPushError> {
    let text: String = format!("{}\n", names.join("\n"));
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(LOG_FILE_MODE)
        .open(list_path)
    {
        Ok(opened) => opened,
        Err(error) => {
            return Err(SnapshotPushError::Io {
                message: error.to_string(),
            });
        }
    };
    if let Err(error) = file.write_all(text.as_bytes()) {
        return Err(SnapshotPushError::Io {
            message: error.to_string(),
        });
    }
    return Ok(());
}

/// What:
///  `write_host_log` writes one host command's captured streams to its log with the log mode.
/// Why:
///  A failed step keeps this call's output beside its log for a person to read.
fn write_host_log(
    chosen: &GuestChosen,
    log: &str,
    outcome: &GateCommandOutcome,
) -> Result<String, GuestScriptRefusal> {
    let path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(LOG_FILE_MODE)
        .open(path.as_str())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    let mut bytes: Vec<u8> = outcome.stdout.as_bytes().to_vec();
    bytes.extend_from_slice(outcome.stderr.as_bytes());
    file.write_all(bytes.as_slice())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    return Ok(path);
}

/// What:
///  `RealSnapshotHostCommands` runs real tar and mvm commands through the shared runner.
/// Why:
///  Production snapshot pushes need the installed programs and the shared folder made once.
pub struct RealSnapshotHostCommands {
    /// Shared plain command runner for tar and mvm.
    commands: PlainGateCommands,
    /// Guests whose shared folder was already prepared in this process.
    prepared: PreparedGuests,
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl RealSnapshotHostCommands {
    /// What:
    ///  `new` builds the production host command runner with clean shared-folder state.
    /// Why:
    ///  Each run prepares its guest's shared folder at most once.
    pub fn new() -> Self {
        return Self {
            commands: PlainGateCommands::new(),
            prepared: PreparedGuests::new(),
        };
    }
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl Default for RealSnapshotHostCommands {
    /// Build the production runner.
    fn default() -> Self {
        return Self::new();
    }
}

/// What:
///  `RealSnapshotHostCommands::ensure_shared_folder` runs the backend's folder command.
/// Why:
///  An ssh-reached guest has no mounted share,
///  so the folder is made once as root before the push.
impl SnapshotHostCommands for RealSnapshotHostCommands {
    /// Make the guest shared folder when the backend mounts none.
    fn ensure_shared_folder(
        &mut self,
        chosen: &GuestChosen,
        backend: &GuestScriptBackendWords,
    ) -> Result<(), GuestScriptRefusal> {
        let prepared: &mut PreparedGuests = &mut self.prepared;
        let commands: &mut PlainGateCommands = &mut self.commands;
        let chosen_for_run: &GuestChosen = chosen;
        let backend_for_run: &GuestScriptBackendWords = backend;
        let mut run = |command: &[String]| -> i32 {
            let args: Vec<String> = shared_folder_command_argument_words(
                backend_for_run,
                chosen_for_run.name.as_str(),
                command,
            );
            let request: GateCommandRequest<'_> = GateCommandRequest {
                program: "mvm",
                args: args.as_slice(),
                deadline_milliseconds: u64::try_from(HOST_COMMAND_TIMEOUT_MS).unwrap_or(0),
                working_directory: None,
                environment_additions: &[],
                environment_removals: &[],
            };
            let outcome: GateCommandOutcome = commands.run_gate(&request);
            let _ = write_host_log(chosen_for_run, "guest-shared-folder.log", &outcome);
            return outcome.status;
        };
        let mut said = || -> String {
            return shared_folder_answer(chosen);
        };
        ensure_the_guest_shared_folder(
            prepared,
            backend,
            chosen.name.as_str(),
            &mut run,
            &mut said,
        )?;
        return Ok(());
    }

    /// Run one host command and keep its output in the named log.
    fn host_command(
        &mut self,
        chosen: &GuestChosen,
        command: &str,
        args: &[String],
        log: &str,
        timeout_milliseconds: Option<u64>,
    ) -> Result<(), GuestScriptRefusal> {
        let deadline: u64 =
            timeout_milliseconds.unwrap_or(u64::try_from(HOST_COMMAND_TIMEOUT_MS).unwrap_or(0));
        let request: GateCommandRequest<'_> = GateCommandRequest {
            program: command,
            args,
            deadline_milliseconds: deadline,
            working_directory: None,
            environment_additions: &[],
            environment_removals: &[],
        };
        let outcome: GateCommandOutcome = self.commands.run_gate(&request);
        let _log_path: String = write_host_log(chosen, log, &outcome)?;
        if outcome.timed_out {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "{} was still running after {deadline} ms, the bound it is given, so it and everything it started were stopped.",
                step_text_of(command, args)
            )));
        }
        if let Some(problem) = outcome.problem.as_deref() {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "{} could not be run: {problem}",
                step_text_of(command, args)
            )));
        }
        if outcome.status != 0 {
            let failed = keep_the_failed_steps_output(chosen.log_dir.as_str(), log)
                .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
            let step: String = step_text_of(command, args);
            return Err(GuestScriptRefusal::guest_driver(failed_step_refusal(
                step.as_str(),
                outcome.status,
                log,
                &failed,
            )));
        }
        return Ok(());
    }
}
