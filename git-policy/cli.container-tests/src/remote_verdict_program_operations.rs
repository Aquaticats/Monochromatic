//! Typed integration points for the gate program's podman,
//! image,
//! syscall profile,
//! Clippy toolchain and PID-namespace control operations.

/// Import the borrowed path type the evidence and crate directories are handed in as.
use std::path::Path;

/// Import the gate's refusal type every operation answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the type of a stage that runs on a thread of its own.
///
/// What:
///     `StageJob` is a closure that may be moved to another thread and answers how its stage ended.
/// Why:
///     Two of the operations hand one out instead of running the stage while the caller waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StageJob } from './remote-verdict-stages.ts';
/// ```
use crate::remote_verdict_stages::StageJob;
/// Import the record of a command's status and captured output.
use crate::remote_verification_program_command::ProgramCommandOutcome;

/// What pulling the base image reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulledBase {
    /// The CachyOS image reference the pull used.
    pub cachyos_image: String,
}

/// The seccomp profile arguments and the lines to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyscallProfile {
    /// The `podman run` arguments.
    pub arguments: Vec<String>,
    /// The lines the gate prints.
    pub lines: Vec<String>,
}

/// What building the test image came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuiltImage {
    /// The build wrote an image with this ID.
    Built {
        /// The image ID every later container runs from.
        image: String,
    },
    /// The build ended nonzero.
    Failed {
        /// What the gate prints about it:
        /// the stage,
        /// the status,
        /// the lines around the first error and where the whole output stands.
        message: String,
    },
}

/// The locked Clippy toolchain and its mounted sysroot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClippyToolchain {
    /// The dated toolchain name.
    pub toolchain: String,
    /// The sysroot directory mounted read-only.
    pub sysroot: String,
}

/// One command the gate program starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramCommandRequest {
    /// The program word,
    /// `podman` or another.
    pub program: String,
    /// The argument words,
    /// each whole.
    pub args: Vec<String>,
    /// The optional bound in milliseconds.
    pub deadline_milliseconds: Option<i64>,
    /// Whether both streams are captured.
    pub capture: bool,
    /// Whether a nonzero exit is returned as evidence.
    pub allow_failure: bool,
}

/// The complete container bounds the gate program passes to podman.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramContainerBounds {
    /// Complete `podman run` arguments for the suite.
    pub suite: Vec<String>,
    /// Complete `podman run` arguments for Clippy.
    pub clippy: Vec<String>,
    /// The memory bound among the suite's arguments,
    /// as podman reads it.
    pub suite_memory: String,
    /// The memory bound among Clippy's arguments,
    /// as podman reads it.
    pub clippy_memory: String,
}

/// Typed operations the gate program calls.
pub trait RemoteGateProgramOperations {
    /// The four PID-namespace controls as one stage:
    /// status zero only when all passed,
    /// with their verdict lines as its output.
    fn pid_namespace_controls_job(&self) -> StageJob;
    /// One container started by this request,
    /// as a stage that keeps what the container wrote.
    fn container_job(
        &self,
        request: ProgramCommandRequest,
    ) -> StageJob;
    /// The memory this machine holds in bytes,
    /// `None` when it cannot be read.
    fn machine_memory_bytes(&self) -> Option<u64>;
    /// The disk-weight arguments this machine's containers carry.
    fn disk_weight_arguments(&self) -> Vec<String>;
    /// Build the two containers' bounds from the gate's measured limits.
    fn container_bounds(
        &self,
        include_disk_weight: bool,
        syscall_profile: &SyscallProfile,
    ) -> ProgramContainerBounds;
    /// Pull the CachyOS base image this machine's CPU runs.
    fn pull_the_base(&self) -> Result<PulledBase, RemoteVerdictError>;
    /// Derive the seccomp profile the containers carry.
    fn syscall_profile(
        &self,
        evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError>;
    /// Ensure the derived base image exists and answer its ID.
    fn ensure_the_base(
        &self,
        pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError>;
    /// Build the test image and answer its ID or failure.
    fn build_the_test_image(
        &self,
        base: &str,
        context: &Path,
        test_image: &str,
    ) -> Result<BuiltImage, RemoteVerdictError>;
    /// Read the repository's locked Rust toolchain and sysroot.
    fn gate_clippy_toolchain(
        &self,
        crate_directory: &Path,
    ) -> Result<ClippyToolchain, RemoteVerdictError>;
    /// Run one command directly without a shell.
    fn run_command(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<i32, RemoteVerdictError>;
    /// Run one command and answer its status with what it printed.
    fn run_command_for_answer(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<ProgramCommandOutcome, RemoteVerdictError>;
    /// Say whether the test image still exists after every container stage ran.
    fn image_still_exists(
        &self,
        image: &str,
    ) -> Result<bool, RemoteVerdictError>;
}
