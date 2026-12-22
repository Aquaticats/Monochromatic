//! What:
//!  Snapshot host commands over the injected rented machine runner.
//! Why:
//!  The worktree snapshot helper asks for tar,
//!  shared-folder preparation and mvm push through one typed seam.
//!  Production binds that seam to the same program runner a rented machine
//!  call already uses,
//!  while tests inject recorded answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runHostCommand({ chosen, command, args, log });
//! await ensureTheGuestSharedFolder({ chosen, backend });
//! ```

use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_script_backend_words::GuestScriptBackendWords;
use crate::guest_script_chosen_run::GuestChosen;
use crate::guest_script_refusal::GuestScriptRefusal;
use crate::guest_script_shared_folder::{
    PreparedGuests,
    SHARED_FOLDER_LOG,
    ensure_the_guest_shared_folder,
    shared_folder_answer,
    shared_folder_command_argument_words,
};
use crate::guest_script_step_ending::{
    GuestStepCommandRequest,
    run_required_step_command,
};
use crate::remote_machine_program_runner::{
    RemoteMachineProgramRunner,
    run_step_command_with_runner,
};
use crate::remote_prepare_snapshot_host::SnapshotHostCommands;

/// The host-command seam that runs through one injected program runner.
pub struct RunnerSnapshotHosts<'a, R: RemoteMachineProgramRunner> {
    runner: &'a mut R,
    prepared: &'a mut PreparedGuests,
}

impl<'a, R: RemoteMachineProgramRunner> RunnerSnapshotHosts<'a, R> {
    /// Build the seam over one runner and its shared-folder state.
    pub fn new(
        runner: &'a mut R,
        prepared: &'a mut PreparedGuests,
    ) -> Self {
        return Self {
            runner,
            prepared,
        };
    }
}

impl<R: RemoteMachineProgramRunner> SnapshotHostCommands for RunnerSnapshotHosts<'_, R> {
    fn ensure_shared_folder(
        &mut self,
        chosen: &GuestChosen,
        backend: &GuestScriptBackendWords,
    ) -> Result<(), GuestScriptRefusal> {
        let mut failure: Option<GuestScriptRefusal> = None;
        let runner: &mut R = &mut *self.runner;
        let outcome: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
            self.prepared,
            backend,
            chosen.name.as_str(),
            |command| {
                let argument_words: Vec<String> =
                    shared_folder_command_argument_words(backend, chosen.name.as_str(), command);
                let request: GuestStepCommandRequest = GuestStepCommandRequest {
                    log_directory: chosen.log_dir.clone(),
                    program: String::from("mvm"),
                    argument_words,
                    log: String::from(SHARED_FOLDER_LOG),
                    timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
                };
                return match run_step_command_with_runner(runner, &request) {
                    Ok(status) => status,
                    Err(refusal) => {
                        failure = Some(refusal);
                        return -1;
                    }
                };
            },
            || return shared_folder_answer(chosen),
        );
        if let Some(refusal) = failure {
            return Err(refusal);
        }
        return outcome;
    }

    fn host_command(
        &mut self,
        chosen: &GuestChosen,
        command: &str,
        args: &[String],
        log: &str,
        timeout_milliseconds: Option<u64>,
    ) -> Result<(), GuestScriptRefusal> {
        let timeout: i64 = match timeout_milliseconds {
            Some(milliseconds) => i64::try_from(milliseconds).unwrap_or(i64::MAX),
            None => HOST_COMMAND_TIMEOUT_MS,
        };
        let runner: &mut R = &mut *self.runner;
        return run_required_step_command(
            chosen.log_dir.as_str(),
            command,
            args,
            log,
            timeout,
            |request| return run_step_command_with_runner(runner, request),
        );
    }
}
