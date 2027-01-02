//! What:
//!  Snapshot host commands over the injected rented machine runner.
//! Why:
//!  The worktree snapshot helper asks for tar,
//!  shared-folder preparation and mvm push through one typed seam.
//!  Production binds that seam to the same program runner a rented machine call already uses,
//!  while tests inject recorded answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runHostCommand({ chosen, command, args, log });
//! await ensureTheGuestSharedFolder({ chosen, backend });
//! ```

/// Import the default host command bound the host command runs under when none is given.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the chosen guest record naming the guest and host log folder every command addresses.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the shared-folder state,
/// log name and preparation helpers the ensure_shared_folder method runs.
use crate::guest_script_shared_folder::{
    PreparedGuests,
    SHARED_FOLDER_LOG,
    ensure_the_guest_shared_folder,
    shared_folder_answer,
    shared_folder_command_argument_words,
};
/// Import the host-command seam trait this struct implements for the snapshot push.
use crate::remote_prepare_snapshot_host::SnapshotHostCommands;
/// Import the backend words record naming the guest's shared folder and push destination.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// Import the guest driver refusal type the seam's commands answer on failure.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the step request record and the required-step runner used for the folder-making command.
use git_policy_rented_try::guest_script_step_ending::{
    GuestStepCommandRequest,
    run_required_step_command,
};
/// Import the injected runner trait and the helper that runs one step request through it.
use git_policy_rented_try::remote_machine_program_runner::{
    RemoteMachineProgramRunner,
    run_step_command_with_runner,
};

/// The host-command seam that runs through one injected program runner.
pub struct RunnerSnapshotHosts<'a, R: RemoteMachineProgramRunner> {
    /// The injected program runner every host command of the push runs through.
    runner: &'a mut R,
    /// The guests this process already prepared the shared folder for,
    /// shared with the other hooks.
    prepared: &'a mut PreparedGuests,
}

/// Builds the host-command seam over one runner and its shared-folder state.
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

/// Runs the shared-folder preparation and host commands of the snapshot push through the injected runner.
impl<R: RemoteMachineProgramRunner> SnapshotHostCommands for RunnerSnapshotHosts<'_, R> {
    /// What:
    ///  `fn ensure_shared_folder` prepares the guest's shared folder once through the shared-folder helper,
    ///  passing a command closure that runs `mvm` through the injected runner.
    /// Why:
    ///  the push needs the folder before any file is pushed,
    ///  and a failed runner start must surface as a refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await ensureTheGuestSharedFolder(prepared, backend, chosen.name, run, () => sharedFolderAnswer(chosen));
    /// ```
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

    /// What:
    ///  `fn host_command` runs one required host command through the injected runner with the given timeout or the host command bound.
    /// Why:
    ///  the push's host commands keep the captured log and timeout behavior while tests replay the runner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await hostCommand({ chosen, command, args, log, timeoutMilliseconds });
    /// ```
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
