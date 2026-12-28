//! Production gate program operations:
//! the gate program's image,
//! seccomp profile,
//! Clippy toolchain,
//! PID-namespace control,
//! command and shared container-bound operations.
//! The layer adapters call the existing Rust port modules and return typed refusals.

/// Import the borrowed path type the crate directory,
/// evidence directory and context path are handed in as.
use std::path::Path;

/// Import the disk-weight options record and the process-wide disk-weight arguments getter.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::{
    DiskWeightOptions,
    disk_weight_arguments_for_process,
};

/// Import the full pulled base record the later derived base step needs.
use crate::remote_prepare_gate_images_pull::PulledCachyos;
/// Import the gate's refusal type every operation answers with.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the reader of the machine's memory total.
///
/// What:
///     `memory_total_bytes_of` finds the `MemTotal` line of `/proc/meminfo`'s text.
/// Why:
///     The file is read here and parsed by a function a test can call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryTotalBytesOf } from './remote-verdict-memory.ts';
/// ```
use crate::remote_verdict_memory::memory_total_bytes_of;
/// Import the bounds builder that turns the include flag and syscall profile into the two containers' arguments.
use crate::remote_verdict_program_bounds::container_bounds_of;
/// Import the program operations trait and its request and answer records that this module implements.
use crate::remote_verdict_program_operations::{
    BuiltImage,
    ClippyToolchain,
    ProgramCommandRequest,
    ProgramContainerBounds,
    PulledBase,
    RemoteGateProgramOperations,
    SyscallProfile,
};
/// Import the type of a stage that runs on a thread of its own.
///
/// What:
///     `StageJob` is a closure that may be moved to another thread.
/// Why:
///     Two operations here hand one out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StageJob } from './remote-verdict-stages.ts';
/// ```
use crate::remote_verdict_stages::StageJob;
/// Import the record of a command's status and captured output.
use crate::remote_verification_program_command::ProgramCommandOutcome;
/// Import the shared production layer record that runs the image,
/// profile,
/// toolchain and command steps.
use crate::remote_verification_program_layers::RemoteVerificationProgramLayers;

/// The production gate program operations.
pub struct SystemProgramOperations {
    /// The shared production layers every operation delegates to.
    layers: RemoteVerificationProgramLayers,
}

/// Builds the operations around the production layers or given ones,
/// and remembers the last pulled base record.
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
    pub fn remember_pulled(
        &self,
        pulled: PulledCachyos,
    ) {
        self.layers.remember_pulled(pulled);
    }

    /// Clone the last pulled base record,
    /// when a pull has run.
    pub fn pulled_record(&self) -> Option<PulledCachyos> {
        return self.layers.pulled_record();
    }
}

/// Builds the production gate program operations over the shared production layers.
impl Default for SystemProgramOperations {
    /// What:
    ///  `fn default` builds the same operations `new` builds.
    /// Why:
    ///  callers and tests construct the operations through the standard `Default` trait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SystemProgramOperations();
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// Runs every gate program operation through the shared production layers and answers typed refusals.
impl RemoteGateProgramOperations for SystemProgramOperations {
    /// What:
    ///  `fn pid_namespace_controls_job` hands out the four PID-namespace controls as a stage of the shared layers.
    /// Why:
    ///  they need only the prepared machine,
    ///  so they run while the test image is built.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.pidNamespaceControlsJob();
    /// ```
    fn pid_namespace_controls_job(&self) -> StageJob {
        return self.layers.pid_namespace_controls_job();
    }

    /// What:
    ///  `fn container_job` hands out one container as a stage that keeps its output.
    /// Why:
    ///  the suite and Clippy run beside each other and each is printed in one piece.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.containerJob(request);
    /// ```
    fn container_job(
        &self,
        request: ProgramCommandRequest,
    ) -> StageJob {
        return self.layers.container_job(request);
    }

    /// What:
    ///  `fn machine_memory_bytes` reads the memory this machine holds from `/proc/meminfo`;
    ///  `ok()` turns a failed read into `None`,
    ///  and `and_then` runs the parser only on a read that worked.
    /// Why:
    ///  two containers run at once only where both their bounds fit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memoryTotalBytesOf(readFileSync('/proc/meminfo', 'utf8'));
    /// ```
    fn machine_memory_bytes(&self) -> Option<u64> {
        return std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|text| return memory_total_bytes_of(text.as_str()));
    }

    /// What:
    ///  `fn disk_weight_arguments` answers the disk-weight container arguments this machine's kernel supports.
    /// Why:
    ///  the gate's containers carry the disk weight only where the kernel can enforce it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// diskWeightArgumentsForProcess();
    /// ```
    fn disk_weight_arguments(&self) -> Vec<String> {
        return disk_weight_arguments_for_process();
    }

    /// What:
    ///  `fn image_still_exists` asks podman whether the image a later stage needs is still there.
    /// Why:
    ///  the gate proves in its own run that our podman's cleanup removed none of its stages' image.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.runCommand({ program: 'podman', args: ['image', 'exists', image], ... }) === 0;
    /// ```
    fn image_still_exists(
        &self,
        image: &str,
    ) -> Result<bool, RemoteVerdictError> {
        let status: i32 = self.layers.run_command(&ProgramCommandRequest {
            program: String::from("podman"),
            args: vec![
                String::from("image"),
                String::from("exists"),
                image.to_string(),
            ],
            deadline_milliseconds: None,
            capture: true,
            allow_failure: true,
        })?;
        return Ok(status == 0);
    }

    /// What:
    ///  `fn container_bounds` builds the two containers' full runtime bounds from the include flag and the syscall profile.
    /// Why:
    ///  the suite and Clippy containers share the gate's measured limits and profile arguments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// containerBoundsOf(includeDiskWeight, syscallProfile, new DiskWeightOptions());
    /// ```
    fn container_bounds(
        &self,
        include_disk_weight: bool,
        syscall_profile: &SyscallProfile,
    ) -> ProgramContainerBounds {
        let mut options: DiskWeightOptions<'_> = DiskWeightOptions::default();
        return container_bounds_of(include_disk_weight, syscall_profile, &mut options);
    }

    /// What:
    ///  `fn pull_the_base` pulls the CachyOS base image for this machine's CPU through the shared layers.
    /// Why:
    ///  the base is pulled before it is derived and the test image built on top of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.pullTheBase();
    /// ```
    fn pull_the_base(&self) -> Result<PulledBase, RemoteVerdictError> {
        return self.layers.pull_the_base();
    }

    /// What:
    ///  `fn syscall_profile` derives the seccomp profile for the given evidence directory and answers its arguments and printed lines.
    /// Why:
    ///  the gate containers mount the profile from the run's evidence folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.syscallProfile(evidenceDirectory);
    /// ```
    fn syscall_profile(
        &self,
        evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError> {
        return self.layers.syscall_profile(evidence_directory);
    }

    /// What:
    ///  `fn ensure_the_base` derives the gate's base image from the pulled base and answers its ID.
    /// Why:
    ///  the test image builds on that derived base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.ensureTheBase(pulled);
    /// ```
    fn ensure_the_base(
        &self,
        pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError> {
        return self.layers.ensure_the_base(pulled);
    }

    /// What:
    ///  `fn build_the_test_image` builds the test image from the base,
    ///  the context path and the image name and answers what the build came to.
    /// Why:
    ///  the gate containers run from the built test image.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.buildTheTestImage(base, context, testImage);
    /// ```
    fn build_the_test_image(
        &self,
        base: &str,
        context: &Path,
        test_image: &str,
    ) -> Result<BuiltImage, RemoteVerdictError> {
        return self.layers.build_the_test_image(base, context, test_image);
    }

    /// What:
    ///  `fn gate_clippy_toolchain` looks up the repository's locked Clippy toolchain and its mounted sysroot for the crate directory.
    /// Why:
    ///  the Clippy step runs under the locked toolchain,
    ///  never the host's default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.gateClippyToolchain(crateDirectory);
    /// ```
    fn gate_clippy_toolchain(
        &self,
        crate_directory: &Path,
    ) -> Result<ClippyToolchain, RemoteVerdictError> {
        return self.layers.gate_clippy_toolchain(crate_directory);
    }

    /// What:
    ///  `fn run_command` starts one program the request names under its bound through the shared layers and answers its exit status.
    /// Why:
    ///  the gate program's podman calls go through one bounded,
    ///  shell-free path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.runCommand(request);
    /// ```
    fn run_command(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<i32, RemoteVerdictError> {
        return self.layers.run_command(request);
    }

    /// What:
    ///  `fn run_command_for_answer` runs one command through the shared layers and answers its status and output.
    /// Why:
    ///  the gate reads what its test image's Git printed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// layers.runCommandForAnswer(request);
    /// ```
    fn run_command_for_answer(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<ProgramCommandOutcome, RemoteVerdictError> {
        return self.layers.run_command_for_answer(request);
    }
}
