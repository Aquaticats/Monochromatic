//! Production machine operations:
//! real host commands through the shared
//! supervisor,
//! real random tokens,
//! and the current Rust adapters of the
//! rented gate machine modules.

use std::cell::RefCell;
use std::path::Path;

use crate::fuzz_options_paths::path_text;
use crate::guest_execution_guest_cli_hooks::execution_backend_words_of;
use crate::guest_options_backend::GuestBackend;
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_options_guest_facts::GuestFacts;
use crate::guest_script_chosen_run::GuestChosen;
use crate::remote_machine_create::make_the_machine_when_none_is_listed;
use crate::remote_machine_destroy::{
    MachineDestroyOutcome,
    destroy_one_machine,
    destroy_the_machines_of_the_round,
};
use crate::remote_machine_peak_memory::write_to_this_call;
use crate::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner,
    RemoteMachineProgramRunner,
};
use crate::remote_machine_steps::{
    fetch_the_commit_in_the_machine as fetch_commit_step,
    prepare_the_machine_with_script,
    run_in_the_machine as run_machine_script,
};
use crate::remote_prepare_gate_prepare_script::gate_preparation_script_of;
use crate::remote_prepare_gate_scripts::{
    checks_script_of,
    gate_script_of,
};
use crate::remote_prepare_gate_snapshot::push_the_gate_snapshot as push_snapshot;
use crate::remote_prepare_machine_pins::repository_rented_machine_pins;
use crate::remote_prepare_prepare_script::prepare_script_of;
use crate::remote_verdict_error::RemoteVerdictError;
use crate::remote_verdict_machine_operations::{
    GateMachineDestroy,
    GateScriptRequest,
    HostCommandAnswer,
    HostCommandRequest,
    RemoteGateMachineOperations,
    RemoteGateWatch,
    RunInMachineRequest,
};
use crate::remote_verdict_production_process::RandomTokens;
use crate::remote_verification_machine_interrupt_watch::install_machine_interrupt_watch;
use crate::rented_commit_source::RentedFetchedCommit;
use crate::remote_verification_machine_binding_helpers::{
    create_failure_to_verdict,
    machine_failure_to_verdict,
    snapshot_failure_to_verdict,
    whole_seconds_of,
};
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// The production machine operations of the rented gate command.
pub struct SystemMachineOperations {
    tokens: RandomTokens,
    runner: RefCell<CliRemoteMachineProgramRunner>,
    report: RefCell<Box<dyn FnMut(&str)>>,
    write: RefCell<Box<dyn FnMut(&str)>>,
}

impl Default for SystemMachineOperations {
    fn default() -> Self {
        return Self::new();
    }
}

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

impl RemoteGateMachineOperations for SystemMachineOperations {
    fn gate_preparation_script(&self) -> Result<String, RemoteVerdictError> {
        let pins = repository_rented_machine_pins()
            .map_err(|error| return RemoteVerdictError::rented_machine(error.message()))?;
        return Ok(gate_preparation_script_of(&pins));
    }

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

    fn host_command(&self, request: &HostCommandRequest) -> HostCommandAnswer {
        return self.run_host(request);
    }

    fn new_copy_token(&self) -> String {
        return self.tokens.uuid_token();
    }

    fn new_call_token(&self) -> String {
        return self.tokens.hex_token();
    }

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

    fn announce_the_machine_on_interrupt(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<Box<dyn RemoteGateWatch>, RemoteVerdictError> {
        let watch = install_machine_interrupt_watch(chosen, backend);
        return Ok(Box::new(watch));
    }
}
