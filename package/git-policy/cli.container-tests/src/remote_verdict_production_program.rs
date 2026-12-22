//! Production gate program operations:
//! the gate program's image,
//! seccomp profile,
//! Clippy toolchain,
//! PID-namespace control,
//! command and shared container-bound operations.
//! The layer adapters call the existing Rust port modules and return typed refusals.

use std::path::Path;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::{
    DiskWeightOptions,
    disk_weight_arguments_for_process,
};

use crate::remote_prepare_gate_images_pull::PulledCachyos;
use crate::remote_verdict_error::RemoteVerdictError;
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
use crate::remote_verification_program_layers::RemoteVerificationProgramLayers;

/// The production gate program operations.
pub struct SystemProgramOperations {
    layers: RemoteVerificationProgramLayers,
}

impl SystemProgramOperations {
    /// Build the production program operations from the shared production layers.
    pub fn new() -> Self {
        return Self {
            layers: RemoteVerificationProgramLayers::production(),
        };
    }

    /// Build the operations around explicit injectable production layers.
    pub fn with_layers(layers: RemoteVerificationProgramLayers) -> Self {
        return Self {
            layers,
        };
    }

    /// Remember the full pulled base record for the later derived base step.
    pub fn remember_pulled(&self, pulled: PulledCachyos) {
        self.layers.remember_pulled(pulled);
    }

    /// Clone the last pulled base record,
    /// when a pull has run.
    pub fn pulled_record(&self) -> Option<PulledCachyos> {
        return self.layers.pulled_record();
    }
}

impl Default for SystemProgramOperations {
    fn default() -> Self {
        return Self::new();
    }
}

impl RemoteGateProgramOperations for SystemProgramOperations {
    fn pid_namespace_controls(&self) -> Result<i32, RemoteVerdictError> {
        return self.layers.pid_namespace_controls();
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
        return self.layers.pull_the_base();
    }

    fn syscall_profile(
        &self,
        evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError> {
        return self.layers.syscall_profile(evidence_directory);
    }

    fn ensure_the_base(
        &self,
        pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError> {
        return self.layers.ensure_the_base(pulled);
    }

    fn build_the_test_image(
        &self,
        base: &str,
        context: &Path,
        test_image: &str,
    ) -> Result<BuiltImage, RemoteVerdictError> {
        return self
            .layers
            .build_the_test_image(base, context, test_image);
    }

    fn gate_clippy_toolchain(
        &self,
        crate_directory: &Path,
    ) -> Result<ClippyToolchain, RemoteVerdictError> {
        return self.layers.gate_clippy_toolchain(crate_directory);
    }

    fn run_command(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<i32, RemoteVerdictError> {
        return self.layers.run_command(request);
    }
}
