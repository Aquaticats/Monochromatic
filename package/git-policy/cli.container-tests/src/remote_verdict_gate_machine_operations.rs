//! What:
//!  The gate machine operations of the production machine record,
//!  each run through the real runner,
//!  the token source and the failure mappings.
//! Why:
//!  Keeping this trait implementation beside the record leaves each file inside the code-line budget,
//!  while callers still reach the record and its operations through `remote_verdict_production_machine`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // SystemMachineOperations implements RemoteGateMachineOperations
//! ```

/// Import the borrowed path type the snapshot root is handed to the push as.
use std::path::Path;

/// Import the helper that renders the snapshot root path as text for the push.
use crate::fuzz_options_paths::path_text;
/// Import the backend-words builder that turns the guest backend into the words the snapshot push takes.
use crate::guest_execution_guest_cli_hooks::execution_backend_words_of;
/// Import the guest backend record every machine operation receives.
use crate::guest_options_backend::GuestBackend;
/// Import the host command bound the kernel-release query runs under.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts record naming the guest and log folder every operation works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the chosen guest record the snapshot push takes as guest and log folder.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the checks call that runs beside a gate:
/// what is asked for and what answers.
use crate::remote_verdict_checks_machine::{
    ChecksMachineRequest,
    RunningChecks,
};
/// Import the child process that is that call in production.
use crate::remote_verdict_checks_process::start_this_program_as_the_checks_call;
/// Import the destroy steps and the outcome record that tell a destroyed machine from one already gone.
use crate::remote_machine_destroy::{
    MachineDestroyOutcome,
    destroy_one_machine,
    destroy_the_machines_of_the_round,
};
/// Import the three in-machine steps the operations run,
/// each under a local name beside the trait method.
use crate::remote_machine_steps::{
    fetch_the_commit_in_the_machine as fetch_commit_step,
    prepare_the_machine_with_script,
    run_in_the_machine as run_machine_script,
};
/// Import the builder of the gate preparation script the preparation step runs.
use crate::remote_prepare_gate_prepare_script::gate_preparation_script_of;
/// Import the builders of the gate and checks scripts the run step runs inside the machine.
use crate::remote_prepare_gate_scripts::{
    checks_script_beside_a_gate_of,
    checks_script_of,
    gate_script_with,
};
/// Import the build of the gate's program in a thread of this process.
use crate::remote_ready_program_thread::{
    RunningProgramBuild,
    start_the_program_build_here,
};
/// Import the gate snapshot push step,
/// kept under a local name beside the trait method.
use crate::remote_prepare_gate_snapshot::push_the_gate_snapshot as push_snapshot;
/// Import the reader of the repository's rented machine pins that spell the preparation script.
use crate::remote_prepare_machine_pins::repository_rented_machine_pins;
/// Import the builder of the preparation script for the machine's pinned tools.
use crate::remote_prepare_prepare_script::prepare_script_of;
/// Import the gate's refusal type every operation answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the machine operations trait and its request and answer records that this module implements.
use crate::remote_verdict_machine_operations::{
    GateMachineDestroy,
    GateScriptRequest,
    HostCommandAnswer,
    HostCommandRequest,
    RemoteGateMachineOperations,
    RemoteGateWatch,
    RunInMachineRequest,
};
/// Import the interrupt watch installer the announce method returns.
use crate::remote_verification_machine_interrupt_watch::{
    install_machine_interrupt_watch,
};
/// Import the fetched commit record the fetch step receives.
use crate::rented_commit_source::RentedFetchedCommit;
/// Import the conversions from machine failures to the gate refusal and the whole-second deadline check.
use crate::remote_verification_machine_binding_helpers::{
    machine_failure_to_verdict,
    snapshot_failure_to_verdict,
    whole_seconds_of,
};
/// Import the JavaScript-compatible trimmer so the kernel release loses the whitespace the guest command prints.
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the production machine record this module implements operations for.
use super::SystemMachineOperations;

/// Runs every gate machine operation through the real runner,
/// the token source and the failure mappings.
impl RemoteGateMachineOperations for SystemMachineOperations {
    /// What:
    ///  `fn gate_preparation_script` builds the gate preparation script from the repository's rented machine pins.
    /// Why:
    ///  the gate needs what a rented machine installs on top of the shared preparation,
    ///  and the pins say what that is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gatePreparationScriptOf(repositoryRentedMachinePins());
    /// ```
    fn gate_preparation_script(&self) -> Result<String, RemoteVerdictError> {
        let pins = repository_rented_machine_pins()
            .map_err(|error| return RemoteVerdictError::rented_machine(error.message()))?;
        return Ok(gate_preparation_script_of(&pins));
    }

    /// What:
    ///  `fn gate_script` checks the request's deadline is whole seconds and builds the whole-gate script for its archive path and commit.
    /// Why:
    ///  the gate call runs that one script inside the machine under the shared timeout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gateScriptOf(request.archivePath, wholeSecondsOf(request.checksDeadlineSeconds), request.fetchedCommit);
    /// ```
    fn gate_script(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let deadline: u64 = whole_seconds_of(request.checks_deadline_seconds)?;
        return Ok(gate_script_with(
            request.archive_path,
            Some(deadline),
            request.fetched_commit,
            request.ready_program,
        ));
    }

    /// What:
    ///  `fn checks_script` checks the request's deadline is whole seconds and builds the checks-only script for its archive path and commit.
    /// Why:
    ///  a checks call runs only the Rust checks inside the machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checksScriptOf(request.archivePath, wholeSecondsOf(request.checksDeadlineSeconds), request.fetchedCommit);
    /// ```
    fn checks_script(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let deadline: u64 = whole_seconds_of(request.checks_deadline_seconds)?;
        return Ok(checks_script_of(
            request.archive_path,
            deadline,
            request.fetched_commit,
        ));
    }

    /// What:
    ///  `fn run_in_the_machine` runs the request's script inside the guest through the real runner and streams its text to the write sink.
    /// Why:
    ///  every script the gate runs takes this one path with its log name and timeout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runInTheMachine(runner, chosen, script, log, timeoutMilliseconds, backend, false, write);
    /// ```
    fn gate_script_without_checks(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        // `Ok(...)` is the success value.
        return Ok(gate_script_with(
            request.archive_path,
            None,
            request.fetched_commit,
            request.ready_program,
        ));
    }

    /// Build the checks script of a call beside a gate.
    fn checks_script_beside_a_gate(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let deadline: u64 = whole_seconds_of(request.checks_deadline_seconds)?;
        return Ok(checks_script_beside_a_gate_of(
            request.archive_path,
            deadline,
            request.fetched_commit,
        ));
    }

    /// Start this program again as the checks call.
    fn start_the_checks_machine(
        &self,
        request: &ChecksMachineRequest,
    ) -> Result<Box<dyn RunningChecks>, String> {
        return start_this_program_as_the_checks_call(request);
    }

    /// Create the checks machine with the gate machine left standing.
    fn make_the_checks_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
        gate_machine: &str,
    ) -> Result<bool, RemoteVerdictError> {
        return self.make_beside(chosen, backend, create_words, Some(gate_machine));
    }

    /// Start the script detached in the machine and follow its log.
    fn run_in_the_machine(
        &self,
        request: &RunInMachineRequest<'_>,
    ) -> Result<i32, RemoteVerdictError> {
        let runner_cell = &self.runner;
        let write_cell = &self.write;
        let mut runner = runner_cell.borrow_mut();
        let mut write = |text: &str| {
            let mut sink = write_cell.borrow_mut();
            sink(text);
        };
        let result = run_machine_script(
            &mut *runner,
            request.chosen,
            request.script,
            request.log,
            request.timeout_milliseconds,
            request.backend,
            false,
            &mut write,
        );
        return result.map_err(machine_failure_to_verdict);
    }

    /// What:
    ///  `fn host_command` runs one host command through the same runner the machine steps use and answers its status and streams.
    /// Why:
    ///  the listing and kernel queries take the one bounded,
    ///  shell-free path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.runHost(request);
    /// ```
    fn host_command(&self, request: &HostCommandRequest) -> HostCommandAnswer {
        return self.run_host(request);
    }

    /// Start building the gate's program here.
    fn start_the_program_build(
        &self,
        root: &Path,
        checked_commit: Option<&str>,
    ) -> Box<dyn RunningProgramBuild> {
        return start_the_program_build_here(
            root.to_path_buf(),
            checked_commit.map(String::from),
            self.tokens.hex_token().as_str(),
        );
    }

    /// What:
    ///  `fn new_copy_token` makes a fresh version 4 UUID text for one snapshot copy.
    /// Why:
    ///  each copy's scratch name must differ from every other call's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crypto.randomUUID();
    /// ```
    fn new_copy_token(&self) -> String {
        return self.tokens.uuid_token();
    }

    /// What:
    ///  `fn new_call_token` makes a fresh 128-bit hex token for one call's log names.
    /// Why:
    ///  two calls writing one shared folder never collide on a log name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crypto.randomBytes(16).toString('hex');
    /// ```
    fn new_call_token(&self) -> String {
        return self.tokens.hex_token();
    }

    /// What:
    ///  `fn make_the_machine_when_none_is_listed` creates the round's machine only when no machine of its prefix stands and reports each line.
    /// Why:
    ///  a machine left by an earlier step is reused rather than created twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await makeTheMachineWhenNoneIsListed(runner, chosen, backend, createWords, report);
    /// ```
    fn make_the_machine_when_none_is_listed(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
    ) -> Result<bool, RemoteVerdictError> {
        return self.make_beside(chosen, backend, create_words, None);
    }

    /// What:
    ///  `fn prepare_the_machine` runs the preparation script built from the repository's pins on the machine with a fresh call token.
    /// Why:
    ///  the machine must install and unpack the pinned tools before a gate runs there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await prepareTheMachineWithScript(runner, chosen, backend, newCallToken(), prepareScriptOf(pins), write);
    /// ```
    fn prepare_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<(), RemoteVerdictError> {
        let token: String = self.new_call_token();
        let pins = repository_rented_machine_pins()
            .map_err(|error| return RemoteVerdictError::rented_machine(error.message()))?;
        let script: String = prepare_script_of(&pins);
        let runner_cell = &self.runner;
        let write_cell = &self.write;
        let mut runner = runner_cell.borrow_mut();
        let mut write = |text: &str| {
            let mut sink = write_cell.borrow_mut();
            sink(text);
        };
        let result = prepare_the_machine_with_script(
            &mut *runner,
            chosen,
            backend,
            token.as_str(),
            script.as_str(),
            &mut write,
        );
        return result.map_err(machine_failure_to_verdict);
    }

    /// What:
    ///  `fn fetch_the_commit_in_the_machine` fetches one commit inside the guest under the call's token and answers whether the checkout changed.
    /// Why:
    ///  a call that names a commit expects the machine to build exactly that commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await fetchTheCommitInTheMachine(runner, chosen, backend, fetched, callToken, write);
    /// ```
    fn fetch_the_commit_in_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        fetched: &RentedFetchedCommit,
        call_token: &str,
    ) -> Result<bool, RemoteVerdictError> {
        let runner_cell = &self.runner;
        let write_cell = &self.write;
        let mut runner = runner_cell.borrow_mut();
        let mut write = |text: &str| {
            let mut sink = write_cell.borrow_mut();
            sink(text);
        };
        let result = fetch_commit_step(
            &mut *runner,
            chosen,
            backend,
            fetched,
            Some(call_token),
            &mut write,
        );
        return result.map_err(machine_failure_to_verdict);
    }

    /// What:
    ///  `fn push_the_gate_snapshot` copies the worktree snapshot at the root into the guest's shared folder through the backend words.
    /// Why:
    ///  the machine builds the snapshot this call pushed,
    ///  so the tree crosses before any script runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await pushTheGateSnapshot(guest, pathText(root), executionBackendWordsOf(backend));
    /// ```
    fn push_the_gate_snapshot(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        root: &Path,
    ) -> Result<(), RemoteVerdictError> {
        let guest = GuestChosen {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let backend_words = execution_backend_words_of(backend);
        let root_text: String = path_text(root);
        return push_snapshot(&guest, root_text.as_str(), &backend_words)
            .map_err(snapshot_failure_to_verdict);
    }

    /// What:
    ///  `fn destroy_the_machines_of_the_round` ends every machine of the round's prefix and answers the exit status the destroy step produced.
    /// Why:
    ///  a destroy call leaves no machine of that round standing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// destroyTheMachinesOfTheRound(runner, chosen, backend, report);
    /// ```
    fn destroy_the_machines_of_the_round(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<i32, RemoteVerdictError> {
        let runner_cell = &self.runner;
        let report_cell = &self.report;
        let mut runner = runner_cell.borrow_mut();
        let mut report = |line: &str| {
            let mut sink = report_cell.borrow_mut();
            sink(line);
        };
        let result = destroy_the_machines_of_the_round(
            &mut *runner,
            chosen,
            backend,
            &mut report,
        );
        return result.map_err(|error| return RemoteVerdictError::rented_machine(error.message()));
    }

    /// What:
    ///  `fn destroy_the_gate_machine` ends the one machine a gate call drove and maps the destroy outcome to the gate's own record.
    /// Why:
    ///  the call must tell a destroyed machine from one the provider already took back and from an unproved destroy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// destroyOneMachine(runner, chosen, backend);
    /// ```
    fn destroy_the_gate_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<GateMachineDestroy, RemoteVerdictError> {
        let runner_cell = &self.runner;
        let mut runner = runner_cell.borrow_mut();
        let outcome: MachineDestroyOutcome = destroy_one_machine(
            &mut *runner,
            chosen,
            backend,
        );
        return Ok(match outcome {
            MachineDestroyOutcome::Destroyed => GateMachineDestroy::Destroyed,
            MachineDestroyOutcome::AlreadyGone => GateMachineDestroy::AlreadyGone,
            MachineDestroyOutcome::Failed {
                reason,
            } => GateMachineDestroy::Failed {
                reason,
            },
        });
    }

    /// What:
    ///  `fn read_the_machines_kernel_release` asks the guest for `uname --kernel-release` and trims the answer.
    /// Why:
    ///  the call prints the kernel release beside the machine image it reports.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// trimJavascriptWhitespace(hostCommand({ command: 'mvm', args: [...backend.mvmArgumentWords, 'exec', chosen.name, '--', 'uname', '--kernel-release'], timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS }).stdout);
    /// ```
    fn read_the_machines_kernel_release(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<String, RemoteVerdictError> {
        let mut args: Vec<String> = backend.mvm_argument_words.clone();
        for word in [
            "exec",
            chosen.name.as_str(),
            "--",
            "uname",
            "--kernel-release",
        ] {
            args.push(word.to_string());
        }
        let answer: HostCommandAnswer = self.host_command(&HostCommandRequest {
            command: String::from("mvm"),
            args,
            timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
        });
        return Ok(trim_javascript_whitespace(answer.stdout.as_str()).to_string());
    }

    /// What:
    ///  `fn announce_the_machine_on_interrupt` installs the production interrupt watch for this machine and returns it as the gate's watch handle.
    /// Why:
    ///  a signal during the call must print the standing machine and its delete command and restore the handlers afterwards.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installMachineInterruptWatch(chosen, backend);
    /// ```
    fn announce_the_machine_on_interrupt(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<Box<dyn RemoteGateWatch>, RemoteVerdictError> {
        let watch = install_machine_interrupt_watch(chosen, backend);
        return Ok(Box::new(watch));
    }
}
