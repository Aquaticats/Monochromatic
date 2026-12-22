//! Production gate program operations: real container bounds from the shared
//! mutation engine, real commands through the shared supervisor, and clear
//! refusals for concurrent image, profile and control helpers.

use std::path::Path;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::{
    DiskWeightOptions,
    disk_weight_arguments_for_process,
};

use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::remote_verdict_error::RemoteVerdictError;
use crate::remote_verdict_production_process::run_watched_host;
use crate::remote_verdict_program_bounds::container_bounds_of;
use crate::remote_verdict_program_operations::{
    BuiltImage,
    ClippyToolchain,
    ProgramCommandRequest,
    ProgramContainerBounds,
    PulledBase,
    RemoteGateProgramOperations,
    SyscallProfile,
};

/// The production gate program operations.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemProgramOperations;

impl SystemProgramOperations {
    /// Build the production program operations.
    pub fn new() -> Self {
        return Self;
    }
}

impl RemoteGateProgramOperations for SystemProgramOperations {
    fn pid_namespace_controls(&self) -> Result<i32, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "the four PID-namespace controls",
        ));
    }

    fn disk_weight_arguments(&self) -> Vec<String> {
        return disk_weight_arguments_for_process();
    }

    fn container_bounds(
        &self,
        include_disk_weight: bool,
        syscall_profile: &SyscallProfile,
    ) -> ProgramContainerBounds {
        let mut options: DiskWeightOptions<'_> = DiskWeightOptions::default();
        return container_bounds_of(include_disk_weight, syscall_profile, &mut options);
    }

    fn pull_the_base(&self) -> Result<PulledBase, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "pulling the CachyOS base image",
        ));
    }

    fn syscall_profile(
        &self,
        _evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "deriving the gate containers' seccomp profile",
        ));
    }

    fn ensure_the_base(
        &self,
        _pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "building the derived base image",
        ));
    }

    fn build_the_test_image(
        &self,
        _base: &str,
        _context: &Path,
        _test_image: &str,
    ) -> Result<BuiltImage, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "building the gate test image",
        ));
    }

    fn gate_clippy_toolchain(
        &self,
        _crate_directory: &Path,
    ) -> Result<ClippyToolchain, RemoteVerdictError> {
        return Err(RemoteVerdictError::missing_integration(
            "reading the locked Clippy toolchain and sysroot",
        ));
    }

    fn run_command(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<i32, RemoteVerdictError> {
        let deadline: i64 = request
            .deadline_milliseconds
            .unwrap_or(HOST_COMMAND_TIMEOUT_MS);
        match run_watched_host(request.program.as_str(), request.args.as_slice(), deadline) {
            Ok(output) => return Ok(output.status.code().unwrap_or(-1)),
            Err(error) => return Err(RemoteVerdictError::plain(error.to_string())),
        }
    }
}
