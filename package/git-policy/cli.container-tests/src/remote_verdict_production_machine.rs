//! Production machine operations:
//! real host commands through the shared supervisor,
//! real random tokens,
//! and the current Rust adapters of the rented gate machine modules.

/// Import `RefCell` so the operations' runner and output closures can be lent mutably through shared references.
use std::cell::RefCell;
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
/// Import the create step that reuses or makes the round's machine and reports its lines.
use crate::remote_machine_create::make_the_machine_when_none_is_listed;
/// Import the destroy steps and the outcome record that tell a destroyed machine from one already gone.
use crate::remote_machine_destroy::{
    MachineDestroyOutcome,
    destroy_one_machine,
    destroy_the_machines_of_the_round,
};
/// Import the writer that prints the machine's own lines to this call's standard output.
use crate::remote_machine_peak_memory::write_to_this_call;
/// Import the real bounded program runner and its trait that every machine command runs through.
use crate::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner,
    RemoteMachineProgramRunner,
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
    checks_script_of,
    gate_script_of,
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
/// Import the token source that makes the call token and the copy token.
use crate::remote_verdict_production_process::RandomTokens;
/// Import the interrupt watch installer the announce method returns.
use crate::remote_verification_machine_interrupt_watch::install_machine_interrupt_watch;
/// Import the fetched commit record the fetch step receives.
use crate::rented_commit_source::RentedFetchedCommit;
/// Import the conversions from machine failures to the gate refusal and the whole-second deadline check.
use crate::remote_verification_machine_binding_helpers::{
    create_failure_to_verdict,
    machine_failure_to_verdict,
    snapshot_failure_to_verdict,
    whole_seconds_of,
};
/// Import the JavaScript-compatible trimmer so the kernel release loses the whitespace the guest command prints.
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// The production machine operations of the rented gate command.
pub struct SystemMachineOperations {
    /// The token source that names each call's logs and snapshot copies.
    tokens: RandomTokens,
    /// The real program runner,
    /// behind a cell so the shared-reference methods can borrow it mutably.
    runner: RefCell<CliRemoteMachineProgramRunner>,
    /// The sink the machine steps write their progress lines to.
    report: RefCell<Box<dyn FnMut(&str)>>,
    /// The sink the in-machine script's output is streamed to.
    write: RefCell<Box<dyn FnMut(&str)>>,
}

/// Builds the production operations around a fresh runner and fresh outputs.
impl Default for SystemMachineOperations {
    /// What:
    ///  `fn default` builds the same operations `new` builds.
    /// Why:
    ///  callers and tests construct the operations through the standard `Default` trait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SystemMachineOperations();
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// Builds the production operations and lends one helper that runs a host command through the real runner.
impl SystemMachineOperations {
    /// Build the production operations with a fresh token counter.
    pub fn new() -> Self {
        return Self::with_runner_and_outputs(
            CliRemoteMachineProgramRunner::new(),
            Box::new(|line: &str| eprintln!("{line}")),
            Box::new(|text: &str| write_to_this_call(text)),
        );
    }

    /// Build the operations over one runner and its line and stream outputs.
    pub fn with_runner_and_outputs(
        runner: CliRemoteMachineProgramRunner,
        report: Box<dyn FnMut(&str)>,
        write: Box<dyn FnMut(&str)>,
    ) -> Self {
        return Self {
            tokens: RandomTokens::default(),
            runner: RefCell::new(runner),
            report: RefCell::new(report),
            write: RefCell::new(write),
        };
    }

    /// What:
    ///  `fn run_host` lends the runner mutably for one call and runs the request's command under its bound.
    /// Why:
    ///  the operations borrow the runner behind a shared reference,
    ///  so every host command runs through this one helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runHost(request: HostCommandRequest): HostCommandAnswer { return runner.runCommand(request.command, request.args, request.timeoutMilliseconds); }
    /// ```
    fn run_host(&self, request: &HostCommandRequest) -> HostCommandAnswer {
        let runner_cell = &self.runner;
        let mut runner = runner_cell.borrow_mut();
        let outcome = runner.run_command(
            request.command.as_str(),
            request.args.as_slice(),
            request.timeout_milliseconds,
        );
        return HostCommandAnswer {
            status: outcome.status,
            stdout: outcome.stdout,
            stderr: outcome.stderr,
        };
    }
}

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
        return Ok(gate_script_of(
            request.archive_path,
            deadline,
            request.fetched_commit,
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
        let runner_cell = &self.runner;
        let report_cell = &self.report;
        let mut runner = runner_cell.borrow_mut();
        let mut report = |line: &str| {
            let mut sink = report_cell.borrow_mut();
            sink(line);
        };
        let result = make_the_machine_when_none_is_listed(
            &mut *runner,
            chosen,
            backend,
            Some(create_words),
            &mut report,
        );
        return result.map_err(create_failure_to_verdict);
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
