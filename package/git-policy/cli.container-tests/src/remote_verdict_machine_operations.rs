//! Typed integration points for the rented-machine steps whose own modules are concurrent with this port:
//! scripts,
//! pins,
//! machine creation,
//! fetch,
//! snapshot push,
//! destroy,
//! interrupt notice,
//! and the in-machine runner.

/// Import the borrowed path type the evidence directory is handed in as.
use std::path::Path;

/// Import the guest facts record naming the guest and log folder a machine operation works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import which machines a destroy call ends.
use crate::remote_machine_destroy::DestroyChoice;
/// Import what starts the build of the gate's program.
use crate::remote_ready_program_thread::StartsProgramBuild;
/// Import the checks call that runs beside a gate:
/// what is asked for and what answers.
use crate::remote_verdict_checks_machine::{
    ChecksMachineRequest,
    RunningChecks,
};
/// Import the gate's refusal type every operation answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the fetched commit record that a gate script checks out inside the machine.
use crate::rented_commit_source::RentedFetchedCommit;
/// Import the guest backend record that spells the machine's `mvm` words.
use git_policy_rented_try::guest_options_backend::GuestBackend;

/// One host command request built by a gate step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCommandRequest {
    /// The program word.
    pub command: String,
    /// The argument words,
    /// each whole.
    pub args: Vec<String>,
    /// The bound in milliseconds.
    pub timeout_milliseconds: i64,
}

/// One host command answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCommandAnswer {
    /// The exit status,
    /// or minus one when the command never ran to exit.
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
    /// Deadline every Rust check is given.
    pub checks_deadline_seconds: f64,
    /// Commit the machine checks out,
    /// when it fetches instead of pushing.
    pub fetched_commit: Option<&'request RentedFetchedCommit>,
    /// Where the machine finds the program built here,
    /// absent when it builds its own.
    pub ready_program: Option<&'request str>,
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

/// What happened when a gate call tried to destroy its machine.
/// Why:
///  A gone machine costs nothing while an unproved destroy may still bill,
///  so the call must tell the two apart to choose its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateMachineDestroy = { kind: 'destroyed' } | { kind: 'already-gone' } | { kind: 'failed'; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateMachineDestroy {
    /// What:
    ///  `Destroyed` means this call ended the machine.
    /// Why:
    ///  No machine remains to bill and the call keeps its own verdict.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'destroyed' };
    /// ```
    Destroyed,
    /// What:
    ///  `AlreadyGone` means the listing before the destroy named no machine of the call's name.
    /// Why:
    ///  A spot machine the provider took back costs nothing,
    ///  so it counts as destroyed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'already-gone' };
    /// ```
    AlreadyGone,
    /// What:
    ///  `Failed` names why the machine could not be proved gone.
    /// Why:
    ///  The call prints that the machine may still be billed and how to destroy it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'failed'; reason: string };
    /// ```
    Failed {
        /// What:
        ///  `reason` is the listing or destroy sentence that left the machine unproved gone.
        /// Why:
        ///  A person reads why the machine may still stand.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly reason: string;
        /// ```
        reason: String,
    },
}

/// A live interrupt watch;
/// dropping it takes the watch away.
pub trait RemoteGateWatch {
    /// From here an interrupt destroys the call's machine before it ends the call,
    /// unless the call keeps its machine.
    fn destroy_on_interrupt(
        &self,
        keep_machine: bool,
    );
    /// From here an interrupt ends the checks call of this process group
    /// and destroys the machine of this name too.
    fn end_the_checks_on_interrupt(
        &self,
        checks_machine: &str,
        process_group: Option<i32>,
    );
}

/// Typed machine and preparation operations the gate's run module calls.
pub trait RemoteGateMachineOperations: StartsProgramBuild {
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
    /// Build the gate script that leaves the package's checks to another machine.
    fn gate_script_without_checks(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError>;
    /// Build the checks script of a call that runs beside a gate,
    /// which runs the checks as the gate's script does and names its commit.
    fn checks_script_beside_a_gate(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError>;
    /// Start the checks call on a second machine,
    /// or say why none starts.
    fn start_the_checks_machine(
        &self,
        request: &ChecksMachineRequest,
    ) -> Result<Box<dyn RunningChecks>, String>;
    /// Make the second machine,
    /// with the gate machine allowed to stand beside it.
    fn make_the_checks_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
        gate_machine: &str,
    ) -> Result<bool, RemoteVerdictError>;
    /// Run one script inside the machine and answer its status.
    fn run_in_the_machine(
        &self,
        request: &RunInMachineRequest<'_>,
    ) -> Result<i32, RemoteVerdictError>;
    /// Run one host command without a shell.
    fn host_command(
        &self,
        request: &HostCommandRequest,
    ) -> HostCommandAnswer;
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
    /// Prepare one machine once,
    /// beginning the fetch of the call's commit beside the preparation when it has one.
    fn prepare_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        fetched: Option<&RentedFetchedCommit>,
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
    /// End the machines a destroy call selected:
    /// the named gate machine and its checks machine,
    /// or every machine of the prefix.
    fn destroy_the_machines_of_the_round(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        choice: &DestroyChoice,
    ) -> Result<i32, RemoteVerdictError>;
    /// Destroy the one machine this gate call drove and say whether it is gone.
    fn destroy_the_gate_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<GateMachineDestroy, RemoteVerdictError>;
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
