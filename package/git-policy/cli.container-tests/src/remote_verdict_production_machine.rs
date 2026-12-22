//! Production machine operations: real host commands through the shared
//! supervisor, real random tokens, and clear refusals for the helpers whose
//! own Rust modules are concurrent.

use std::path::Path;

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_verdict_error::RemoteVerdictError;
use crate::remote_verdict_machine_operations::{
    GateScriptRequest,
    HostCommandAnswer,
    HostCommandRequest,
    RemoteGateMachineOperations,
    RemoteGateWatch,
    RunInMachineRequest,
};
use crate::remote_verdict_production_process::{
    RandomTokens,
    run_watched_host,
};
use crate::rented_commit_source::RentedFetchedCommit;
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// The production machine operations of the rented gate command.
pub struct SystemMachineOperations {
    tokens: RandomTokens,
}

impl Default for SystemMachineOperations {
    fn default() -> Self {
        return Self::new();
    }
}

impl SystemMachineOperations {
    /// Build the production operations with a fresh token counter.
    pub fn new() -> Self {
        return Self {
            tokens: RandomTokens::default(),
        };
    }

    fn run_host(&self, request: &HostCommandRequest) -> HostCommandAnswer {
        match run_watched_host(
            request.command.as_str(),
            request.args.as_slice(),
            request.timeout_milliseconds,
        ) {
            Ok(output) => {
                return HostCommandAnswer {
                    status: output.status.code().unwrap_or(-1),
                    stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
                    stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
                };
            }
            Err(_error) => {
                return HostCommandAnswer {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                };
            }
        }
    }
}

impl RemoteGateMachineOperations for SystemMachineOperations {
    fn gate_preparation_script(&self) -> Result<String, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "gate preparation pins and script",
        ));
    }

    fn gate_script(
        &self,
        _request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "the gate script builder",
        ));
    }

    fn checks_script(
        &self,
        _request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "the checks script builder",
        ));
    }

    fn run_in_the_machine(
        &self,
        _request: &RunInMachineRequest<'_>,
    ) -> Result<i32, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "running a script inside the machine and following its log",
        ));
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
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _create_words: &[String],
    ) -> Result<bool, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "making a rented machine when none of the round is listed",
        ));
    }

    fn prepare_the_machine(
        &self,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
    ) -> Result<(), RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "the shared rented-machine preparation",
        ));
    }

    fn fetch_the_commit_in_the_machine(
        &self,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _fetched: &RentedFetchedCommit,
        _call_token: &str,
    ) -> Result<bool, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "fetching a commit inside the machine",
        ));
    }

    fn push_the_gate_snapshot(
        &self,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _root: &Path,
    ) -> Result<(), RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "pushing the gate snapshot",
        ));
    }

    fn destroy_the_machines_of_the_round(
        &self,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
    ) -> Result<i32, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "destroying every machine of the round's prefix",
        ));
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
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
    ) -> Result<Box<dyn RemoteGateWatch>, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "the interrupt notice naming the standing machine",
        ));
    }
}
