//! Production machine operations:
//! real host commands through the shared supervisor,
//! real random tokens,
//! and the current Rust adapters of the rented gate machine modules.

/// Import the record that names one machine.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the create that may leave one named machine standing.
use crate::remote_machine_create::{
    make_the_machine_after_a_listing,
    make_the_machine_beside,
};
/// Import the writer that prints the machine's own lines to this call's standard output.
use crate::remote_machine_peak_memory::write_to_this_call;
/// Import the refusal a create returns and its reading as a verdict.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the machine operations record its request and answer types that the host command helper reads.
use crate::remote_verdict_machine_operations::{
    HostCommandAnswer,
    HostCommandRequest,
};
/// Import the token source that makes the call token and the copy token.
use crate::remote_verdict_production_process::RandomTokens;
/// Import the reading of a create's refusal as a verdict.
use crate::remote_verification_machine_binding_helpers::create_failure_to_verdict;
/// Import the count that makes an interrupt wait for a create.
use crate::remote_verification_machine_interrupt_watch::a_create_in_flight;
/// Import the records a create names.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the real bounded program runner and its trait that every machine command runs through.
use git_policy_rented_try::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner,
    RemoteMachineProgramRunner,
};
/// Import `RefCell` so the operations' runner and output closures can be lent mutably through shared references.
use std::cell::RefCell;
/// Declares the gate machine operations implemented for this production record.
#[path = "remote_verdict_gate_machine_operations.rs"]
mod gate_machine_operations;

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
    fn run_host(
        &self,
        request: &HostCommandRequest,
    ) -> HostCommandAnswer {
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

/// The create of one machine,
/// with the gate machine it may stand beside.
impl SystemMachineOperations {
    /// Make the machine when none of the round's prefix is listed but the one beside it.
    pub(crate) fn make_beside(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
        beside: Option<&str>,
    ) -> Result<bool, RemoteVerdictError> {
        let runner_cell = &self.runner;
        let report_cell = &self.report;
        let mut runner = runner_cell.borrow_mut();
        let mut report = |line: &str| {
            let mut sink = report_cell.borrow_mut();
            sink(line);
        };
        // An interrupt that comes now waits for the create to end before it destroys,
        // or the machine could appear after the destroy.
        let _creating = a_create_in_flight();
        let result = make_the_machine_beside(
            &mut *runner,
            chosen,
            backend,
            Some(create_words),
            beside,
            &mut report,
        );
        return result.map_err(create_failure_to_verdict);
    }

    /// Create the checks machine after the gate's own listing,
    /// without listing the prefix again.
    pub(crate) fn make_beside_after_a_listing(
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
        // An interrupt that comes now waits for the create to end before it destroys,
        // or the machine could appear after the destroy.
        let _creating = a_create_in_flight();
        let result = make_the_machine_after_a_listing(
            &mut *runner,
            chosen,
            backend,
            Some(create_words),
            &mut report,
        );
        return result.map_err(create_failure_to_verdict);
    }
}
