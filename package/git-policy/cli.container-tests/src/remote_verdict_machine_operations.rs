//! Typed integration points for the rented-machine steps whose own modules
//! are concurrent with this port: scripts, pins, machine creation, fetch,
//! snapshot push, destroy, interrupt notice, and the in-machine runner.

use std::path::Path;

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_verdict_error::RemoteVerdictError;
use crate::rented_commit_source::RentedFetchedCommit;

/// One host command request built by a gate step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCommandRequest {
    /// The program word.
    pub command: String,
    /// The argument words, each whole.
    pub args: Vec<String>,
    /// The bound in milliseconds.
    pub timeout_milliseconds: i64,
}

/// One host command answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCommandAnswer {
    /// The exit status, or minus one when the command never ran to exit.
    pub status: i32,
    /// Standard output text.
    pub stdout: String,
    /// Standard error text.
    pub stderr: String,
}

/// The script inputs the gate or checks script builder needs.
#[derive(Debug, Clone, PartialEq)]
pub struct GateScriptRequest<'request> {
    /// Archive path inside the guest's shared folder.
    pub archive_path: &'request str,
    /// Deadline every TypeScript check is given.
    pub checks_deadline_seconds: f64,
    /// Commit the machine checks out, when it fetches instead of pushing.
    pub fetched_commit: Option<&'request RentedFetchedCommit>,
}

/// One script to run inside the machine.
#[derive(Debug, Clone, PartialEq)]
pub struct RunInMachineRequest<'request> {
    /// The machine the call drives.
    pub chosen: &'request GuestFacts,
    /// The resolved backend.
    pub backend: &'request GuestBackend,
    /// The script text.
    pub script: &'request str,
    /// The log name inside the shared folder.
    pub log: &'request str,
    /// The bound in milliseconds.
    pub timeout_milliseconds: i64,
}

/// A live interrupt watch; dropping it takes the watch away.
pub trait RemoteGateWatch {}

/// Typed machine and preparation operations the gate's run module calls.
pub trait RemoteGateMachineOperations {
    /// Read the pinned tool releases and build the gate preparation script.
    fn gate_preparation_script(&self) -> Result<String, RemoteVerdictError>;
    /// Build the whole gate script.
    fn gate_script(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError>;
    /// Build the checks-only script.
    fn checks_script(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError>;
    /// Run one script inside the machine and answer its status.
    fn run_in_the_machine(
        &self,
        request: &RunInMachineRequest<'_>,
    ) -> Result<i32, RemoteVerdictError>;
    /// Run one host command without a shell.
    fn host_command(&self, request: &HostCommandRequest) -> HostCommandAnswer;
    /// Make the unique token a pulled host copy name carries.
    fn new_copy_token(&self) -> String;
    /// Make the random word one call's logs carry.
    fn new_call_token(&self) -> String;
    /// Make the machine when no machine of the round's prefix is listed.
    fn make_the_machine_when_none_is_listed(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
    ) -> Result<bool, RemoteVerdictError>;
    /// Prepare one machine once.
    fn prepare_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<(), RemoteVerdictError>;
    /// Fetch one published commit in the machine.
    fn fetch_the_commit_in_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        fetched: &RentedFetchedCommit,
        call_token: &str,
    ) -> Result<bool, RemoteVerdictError>;
    /// Push the worktree snapshot into the machine.
    fn push_the_gate_snapshot(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        root: &Path,
    ) -> Result<(), RemoteVerdictError>;
    /// End every machine of the round's prefix.
    fn destroy_the_machines_of_the_round(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<i32, RemoteVerdictError>;
    /// Read the machine's kernel release.
    fn read_the_machines_kernel_release(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<String, RemoteVerdictError>;
    /// Watch interrupts and announce the standing machine.
    fn announce_the_machine_on_interrupt(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<Box<dyn RemoteGateWatch>, RemoteVerdictError>;
}
